use super::archive::{download, flatten};
use super::*;

pub struct NativeVendor {
    environment: BTreeMap<String, String>,
    home: Option<PathBuf>,
}
impl NativeVendor {
    pub fn environment() -> Self {
        Self {
            environment: std::env::vars_os()
                .filter_map(|(key, value)| {
                    Some((key.into_string().ok()?, value.into_string().ok()?))
                })
                .collect(),
            home: std::env::home_dir(),
        }
    }
    pub fn at_root(root: &Path) -> Self {
        let mut vendor = Self::environment();
        if vendor.nonempty("CLOAKBROWSER_CACHE_DIR").is_none() {
            vendor.environment.insert(
                "CLOAKBROWSER_CACHE_DIR".into(),
                root.join("browser-cache/cloak")
                    .to_string_lossy()
                    .into_owned(),
            );
        }
        vendor
    }
    pub fn with_environment(environment: BTreeMap<String, String>, home: Option<PathBuf>) -> Self {
        Self { environment, home }
    }
    fn nonempty(&self, key: &str) -> Option<&str> {
        self.environment
            .get(key)
            .map(String::as_str)
            .filter(|value| !value.is_empty())
    }
}
impl Vendor for NativeVendor {
    fn metadata(&self) -> io::Result<Metadata> {
        let cache = match self.nonempty("CLOAKBROWSER_CACHE_DIR") {
            Some(path) => PathBuf::from(path),
            None => self
                .home
                .as_ref()
                .ok_or_else(|| refusal(METADATA_ERROR))?
                .join(".cloakbrowser"),
        };
        let platform = match (std::env::consts::OS, std::env::consts::ARCH) {
            ("linux", "x86_64") => "linux-x64",
            ("linux", "aarch64") => "linux-arm64",
            ("macos", "x86_64") => "darwin-x64",
            ("macos", "aarch64") => "darwin-arm64",
            ("windows", "x86_64") => "windows-x64",
            _ => return Err(refusal(METADATA_ERROR)),
        };
        let key = self
            .nonempty("CLOAKBROWSER_LICENSE_KEY")
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .or_else(|| {
                bounded(&cache.join("license.key"), 16384)
                    .ok()
                    .and_then(|bytes| String::from_utf8(bytes).ok())
                    .map(|value| value.trim().to_owned())
                    .filter(|value| !value.is_empty())
            });
        let requested = self
            .nonempty("CLOAKBROWSER_VERSION")
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let cached = || -> Option<String> {
            let prefix = if self
                .nonempty("CLOAKBROWSER_RELEASE_CHANNEL")
                .is_some_and(|value| value.trim().eq_ignore_ascii_case("preview"))
            {
                "latest_pro_version_preview"
            } else {
                "latest_pro_version"
            };
            let bytes = bounded(&cache.join(format!("{prefix}_{platform}")), 4096).ok()?;
            let value = String::from_utf8(bytes).ok()?.trim().to_owned();
            version(&value).ok()?;
            Some(value)
        };
        let pinned = requested.map(str::to_owned).or_else(cached);
        // 0.7.2 removed the unkeyed public browser and fixed default version.
        // An unavailable local offer never asks the vendor to resolve latest.
        let unavailable = if pinned.is_none() {
            Some("Cloak acquisition needs an explicit exact CLOAKBROWSER_VERSION; use the manual vendor route".into())
        } else if key.is_none() {
            Some(
                "CloakBrowser 0.7.2 requires a vendor license key; use the manual vendor route"
                    .into(),
            )
        } else {
            None
        };
        let version = pinned.unwrap_or_else(|| "0.0.0.0".into());
        self::version(&version)?;
        let directory = cache.join(format!("chromium-{version}-pro"));
        let binary = directory.join(if platform.starts_with("windows") {
            "chrome.exe"
        } else if platform.starts_with("darwin") {
            "Chromium.app/Contents/MacOS/Chromium"
        } else {
            "chrome"
        });
        Ok(Metadata {
            sdk: SDK_VERSION.into(),
            version,
            platform: platform.into(),
            cache,
            binary,
            license_key: key,
            requested: requested.is_some(),
            custom_mirror: self.nonempty("CLOAKBROWSER_DOWNLOAD_URL").is_some(),
            binary_override: self.nonempty("CLOAKBROWSER_BINARY_PATH").map(PathBuf::from),
            unavailable,
        })
    }
    fn license(
        &self,
        metadata: &Metadata,
        key: &str,
        cancelled: &AtomicBool,
    ) -> io::Result<Option<LicenseInfo>> {
        let cached = read_license(metadata, key, false);
        if cached.is_some() {
            return Ok(cached);
        }
        let result = runtime()?.block_on(async {
            let client = client(Duration::from_secs(10))?;
            let request = client
                .post(format!("{BASE}/api/license/validate"))
                .header("Content-Type", "application/json")
                .body(serde_json::to_vec(&json!({"license_key":key})).map_err(io::Error::other)?);
            let bytes = response_bytes(request, 65536, cancelled).await?;
            serde_json::from_slice::<Value>(&bytes).map_err(io::Error::other)
        });
        match result {
            Ok(data) => {
                let info = LicenseInfo {
                    valid: data["valid"] == true,
                    plan: data["plan"].as_str().unwrap_or("solo").into(),
                };
                if info.valid {
                    let content = json!({"key_sha256":sha(key.as_bytes()),"valid":true,"plan":info.plan,"expires":data["expires"],"validated_at":timestamp()?});
                    crate::storage::atomic::write_json(
                        &metadata.cache.join(".license_cache"),
                        &content,
                    )?;
                }
                Ok(Some(info))
            }
            Err(_) if cancelled.load(Ordering::Acquire) => {
                check_cancelled(cancelled)?;
                Ok(None)
            }
            Err(_) => Ok(read_license(metadata, key, true)),
        }
    }
    fn ci_current_release(
        &self,
        metadata: &Metadata,
        cancelled: &AtomicBool,
    ) -> io::Result<Option<String>> {
        if self.nonempty(CI_CURRENT_RELEASE_ENV) != Some("1") {
            return Ok(None);
        }
        runtime()?.block_on(async {
            let client = client(Duration::from_secs(10))?;
            let request = client
                .get(format!("{BASE}/api/download/version"))
                .header("X-Platform", &metadata.platform);
            let bytes = response_bytes(request, 65536, cancelled).await?;
            let document: Value = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
            let current = document["version"]
                .as_str()
                .ok_or_else(|| refusal("Cloak Stable version metadata is missing"))?;
            Ok(Some(version(current)?.into()))
        })
    }
    fn ensure_binary(&self, metadata: &Metadata, cancelled: &AtomicBool) -> io::Result<PathBuf> {
        if ready(&metadata.binary) {
            return Ok(metadata.binary.clone());
        }
        let key = metadata
            .license_key
            .as_deref()
            .ok_or_else(|| refusal(PINNED_LICENSE))?;
        no_links(&metadata.cache)?;
        fs::create_dir_all(&metadata.cache)?;
        let mut staging = Staging::new(&metadata.cache, ".cloak-acquisition-")?;
        let archive = staging
            .path()?
            .join(if metadata.platform.starts_with("windows") {
                "download.zip"
            } else {
                "download.tar.gz"
            });
        let base = format!("{BASE}/releases/pro/chromium-v{}", metadata.version);
        runtime()?.block_on(async {
            let client = client(Duration::from_secs(600))?;
            let manifest = response_bytes(
                client.get(format!("{base}/SHA256SUMS")),
                1024 * 1024,
                cancelled,
            )
            .await?;
            let signature = response_bytes(
                client.get(format!("{base}/SHA256SUMS.sig")),
                4096,
                cancelled,
            )
            .await?;
            let expected = verified_manifest(metadata, &manifest, &signature)?;
            let request = client
                .get(format!("{BASE}/api/download/{}", metadata.version))
                .bearer_auth(key)
                .header("X-Platform", &metadata.platform);
            download(request, &archive, &expected, cancelled).await
        })?;
        let payload = staging.path()?.join("payload");
        fs::create_dir(&payload)?;
        unpack(&archive, &payload, cancelled)?;
        flatten(&payload)?;
        let directory = metadata
            .cache
            .join(format!("chromium-{}-pro", metadata.version));
        no_links(&directory)?;
        let relative = metadata
            .binary
            .strip_prefix(&directory)
            .map_err(|_| refusal("vendor acquisition target escaped its cache"))?;
        let binary = payload.join(relative);
        if !binary.is_file() {
            return Err(refusal(
                "vendor acquisition did not produce the approved browser target",
            ));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut permissions = fs::metadata(&binary)?.permissions();
            permissions.set_mode(permissions.mode() | 0o755);
            fs::set_permissions(&binary, permissions)?;
        }
        check_cancelled(cancelled)?;
        let stale = if directory.exists() {
            if ready(&metadata.binary) {
                staging.cleanup()?;
                return Ok(metadata.binary.clone());
            }
            let old = staging.path()?.join("previous-incomplete");
            fs::rename(&directory, &old)?;
            Some(old)
        } else {
            None
        };
        if let Err(error) = fs::rename(&payload, &directory) {
            if let Some(old) = &stale {
                let _ = fs::rename(old, &directory);
            }
            return Err(io::Error::new(
                error.kind(),
                "Cloak browser installation could not be published",
            ));
        }
        // This selects an installed, signature-verified version. It records no
        // approval grant: every future acquisition still needs its exact offer.
        crate::storage::atomic::write_bytes(
            &metadata
                .cache
                .join(format!("latest_pro_version_{}", metadata.platform)),
            format!("{}\n", metadata.version).as_bytes(),
        )?;
        staging.cleanup()?;
        Ok(metadata.binary.clone())
    }
}

fn timestamp() -> io::Result<f64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_secs_f64())
        .map_err(io::Error::other)
}
pub(super) fn read_license(metadata: &Metadata, key: &str, stale: bool) -> Option<LicenseInfo> {
    let value: Value =
        serde_json::from_slice(&bounded(&metadata.cache.join(".license_cache"), 65536).ok()?)
            .ok()?;
    if value["key_sha256"].as_str()? != sha(key.as_bytes()) {
        return None;
    }
    if !stale && timestamp().ok()? - value["validated_at"].as_f64()? > 86400.0 {
        return None;
    }
    let expired = value["expires"]
        .as_str()
        .and_then(|text| chrono::DateTime::parse_from_rfc3339(text).ok())
        .is_some_and(|date| (date.timestamp() as f64) < timestamp().unwrap_or(f64::INFINITY));
    Some(LicenseInfo {
        valid: value["valid"] == true && !expired,
        plan: value["plan"].as_str().unwrap_or("solo").into(),
    })
}
fn runtime() -> io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
}
pub(super) fn client(budget: Duration) -> io::Result<reqwest::Client> {
    crate::network::builder(budget)?
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(60))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() >= 10 || attempt.url().scheme() != "https" {
                attempt.stop()
            } else {
                attempt.follow()
            }
        }))
        .build()
        .map_err(|_| refusal("Cloak vendor connection could not be prepared"))
}
pub(super) async fn controlled<T>(
    future: impl std::future::Future<Output = io::Result<T>>,
    cancelled: &AtomicBool,
) -> io::Result<T> {
    tokio::pin!(future);
    loop {
        tokio::select! { result=&mut future=>return result, _=tokio::time::sleep(Duration::from_millis(25))=>check_cancelled(cancelled)? }
    }
}
pub(super) async fn response_bytes(
    request: reqwest::RequestBuilder,
    limit: usize,
    cancelled: &AtomicBool,
) -> io::Result<Vec<u8>> {
    controlled(
        async {
            let mut response = request
                .send()
                .await
                .and_then(reqwest::Response::error_for_status)
                .map_err(|_| refusal("Cloak vendor metadata is unavailable"))?;
            let mut bytes = Vec::new();
            while let Some(chunk) = response
                .chunk()
                .await
                .map_err(|_| refusal("Cloak vendor metadata is unavailable"))?
            {
                if chunk.len() > limit.saturating_sub(bytes.len()) {
                    return Err(refusal("Cloak vendor metadata exceeds its bound"));
                }
                bytes.extend_from_slice(&chunk);
            }
            Ok(bytes)
        },
        cancelled,
    )
    .await
}
pub(super) fn archive_name(metadata: &Metadata) -> String {
    format!(
        "cloakbrowser-{}{}",
        metadata.platform,
        if metadata.platform.starts_with("windows") {
            ".zip"
        } else {
            ".tar.gz"
        }
    )
}
