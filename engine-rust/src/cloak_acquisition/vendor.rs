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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

    static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

    struct TestDir(PathBuf);
    impl TestDir {
        fn new(label: &str) -> io::Result<Self> {
            let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-temp");
            fs::create_dir_all(&base)?;
            let dir = base.join(format!(
                "cloak-vendor-{label}-{}-{}",
                std::process::id(),
                TEST_SEQ.fetch_add(1, AtomicOrdering::Relaxed)
            ));
            fs::create_dir_all(&dir)?;
            Ok(Self(dir))
        }
    }
    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn platform_name() -> Option<&'static str> {
        match (std::env::consts::OS, std::env::consts::ARCH) {
            ("linux", "x86_64") => Some("linux-x64"),
            ("linux", "aarch64") => Some("linux-arm64"),
            ("macos", "x86_64") => Some("darwin-x64"),
            ("macos", "aarch64") => Some("darwin-arm64"),
            ("windows", "x86_64") => Some("windows-x64"),
            _ => None,
        }
    }

    #[test]
    fn native_vendor_metadata_covers_env_cache_key_and_preview()
    -> Result<(), Box<dyn std::error::Error>> {
        let Some(platform) = platform_name() else {
            return Ok(());
        };
        let dir = TestDir::new("meta")?;
        let at_root = NativeVendor::at_root(&dir.0);
        let _ = at_root.nonempty("CLOAKBROWSER_CACHE_DIR");

        // Missing home and no cache dir errors cleanly.
        let no_home = NativeVendor::with_environment(BTreeMap::new(), None);
        assert!(no_home.metadata().is_err());

        // Cache dir with no pinned version populates unavailable.
        let cache_only = NativeVendor::with_environment(
            BTreeMap::from([(
                "CLOAKBROWSER_CACHE_DIR".into(),
                dir.0.to_string_lossy().into_owned(),
            )]),
            None,
        );
        let m1 = cache_only.metadata()?;
        assert!(m1.unavailable.is_some());
        assert_eq!(m1.version, "0.0.0.0");
        assert!(archive_name(&m1).starts_with("cloakbrowser-"));

        // Explicit version without key populates unavailable.
        let ver_only = NativeVendor::with_environment(
            BTreeMap::from([
                (
                    "CLOAKBROWSER_CACHE_DIR".into(),
                    dir.0.to_string_lossy().into_owned(),
                ),
                ("CLOAKBROWSER_VERSION".into(), "146.0.7680.177".into()),
            ]),
            None,
        );
        let m2 = ver_only.metadata()?;
        assert!(m2.requested);
        assert!(m2.unavailable.is_some());

        // license.key + cached preview version + binary override + custom mirror.
        fs::write(dir.0.join("license.key"), "  test-license-key \n")?;
        fs::write(
            dir.0.join(format!("latest_pro_version_preview_{platform}")),
            "146.0.7680.177\n",
        )?;
        let full = NativeVendor::with_environment(
            BTreeMap::from([
                (
                    "CLOAKBROWSER_CACHE_DIR".into(),
                    dir.0.to_string_lossy().into_owned(),
                ),
                ("CLOAKBROWSER_RELEASE_CHANNEL".into(), "preview".into()),
                (
                    "CLOAKBROWSER_BINARY_PATH".into(),
                    dir.0.join("override.exe").to_string_lossy().into_owned(),
                ),
                (
                    "CLOAKBROWSER_DOWNLOAD_URL".into(),
                    "https://mirror.example/".into(),
                ),
            ]),
            None,
        );
        let m3 = full.metadata()?;
        assert_eq!(m3.version, "146.0.7680.177");
        assert_eq!(m3.license_key.as_deref(), Some("test-license-key"));
        assert!(m3.custom_mirror);
        assert!(m3.binary_override.is_some());
        assert!(m3.unavailable.is_none());

        // Default stable channel cached version file.
        fs::write(
            dir.0.join(format!("latest_pro_version_{platform}")),
            "146.0.7680.178\n",
        )?;
        let stable = NativeVendor::with_environment(
            BTreeMap::from([(
                "CLOAKBROWSER_CACHE_DIR".into(),
                dir.0.to_string_lossy().into_owned(),
            )]),
            None,
        );
        assert_eq!(stable.metadata()?.version, "146.0.7680.178");
        Ok(())
    }

    #[test]
    fn read_license_handles_missing_hash_mismatch_fresh_stale_and_expired()
    -> Result<(), Box<dyn std::error::Error>> {
        let Some(_) = platform_name() else {
            return Ok(());
        };
        let dir = TestDir::new("license")?;
        let vendor = NativeVendor::with_environment(
            BTreeMap::from([
                (
                    "CLOAKBROWSER_CACHE_DIR".into(),
                    dir.0.to_string_lossy().into_owned(),
                ),
                ("CLOAKBROWSER_VERSION".into(), "146.0.7680.177".into()),
            ]),
            None,
        );
        let meta = vendor.metadata()?;
        let cache_file = meta.cache.join(".license_cache");
        let now = timestamp()?;

        assert!(read_license(&meta, "k1", false).is_none());
        fs::write(
            &cache_file,
            serde_json::to_vec(&json!({
                "key_sha256": sha(b"other"),
                "valid": true,
                "plan": "pro",
                "validated_at": now
            }))?,
        )?;
        assert!(read_license(&meta, "k1", false).is_none());

        fs::write(
            &cache_file,
            serde_json::to_vec(&json!({
                "key_sha256": sha(b"k1"),
                "valid": true,
                "plan": "team",
                "expires": "2099-01-01T00:00:00Z",
                "validated_at": now
            }))?,
        )?;
        let fresh = read_license(&meta, "k1", false).ok_or("expected fresh license")?;
        assert!(fresh.valid);
        assert_eq!(fresh.plan, "team");

        fs::write(
            &cache_file,
            serde_json::to_vec(&json!({
                "key_sha256": sha(b"k1"),
                "valid": true,
                "plan": "solo",
                "validated_at": now - 90_000.0
            }))?,
        )?;
        assert!(read_license(&meta, "k1", false).is_none());
        let stale = read_license(&meta, "k1", true).ok_or("expected stale license")?;
        assert!(stale.valid);

        fs::write(
            &cache_file,
            serde_json::to_vec(&json!({
                "key_sha256": sha(b"k1"),
                "valid": true,
                "plan": "solo",
                "expires": "2020-01-01T00:00:00Z",
                "validated_at": now
            }))?,
        )?;
        let expired = read_license(&meta, "k1", false).ok_or("expected expired record")?;
        assert!(!expired.valid);
        Ok(())
    }

    #[test]
    fn vendor_offline_guards_client_and_controlled_cancel() -> Result<(), Box<dyn std::error::Error>>
    {
        let Some(_) = platform_name() else {
            return Ok(());
        };
        let dir = TestDir::new("guards")?;
        let vendor = NativeVendor::with_environment(
            BTreeMap::from([
                (
                    "CLOAKBROWSER_CACHE_DIR".into(),
                    dir.0.to_string_lossy().into_owned(),
                ),
                ("CLOAKBROWSER_VERSION".into(), "146.0.7680.177".into()),
            ]),
            None,
        );
        let meta = vendor.metadata()?;
        let cancelled = AtomicBool::new(false);
        assert!(vendor.ci_current_release(&meta, &cancelled)?.is_none());
        assert!(vendor.ensure_binary(&meta, &cancelled).is_err());

        // Pre-existing binary file short-circuits ensure_binary without network.
        if let Some(parent) = meta.binary.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&meta.binary, b"stub-binary")?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&meta.binary)?.permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&meta.binary, perms)?;
        }
        assert_eq!(vendor.ensure_binary(&meta, &cancelled)?, meta.binary);

        let _ = client(Duration::from_secs(5))?;
        let rt = runtime()?;
        let ok = rt.block_on(controlled(async { Ok::<_, io::Error>(42) }, &cancelled))?;
        assert_eq!(ok, 42);
        let pre_cancel = AtomicBool::new(true);
        let err = rt
            .block_on(controlled(
                async {
                    tokio::time::sleep(Duration::from_secs(2)).await;
                    Ok::<_, io::Error>(())
                },
                &pre_cancel,
            ))
            .err()
            .ok_or("expected cancel error")?;
        assert_eq!(err.kind(), io::ErrorKind::ConnectionAborted);
        Ok(())
    }
}
