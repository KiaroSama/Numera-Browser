//! Consent-bound, native Cloak acquisition. Reading an offer never requests a
//! provider, validates a license, creates a cache, or changes launch resources.
//! Vendor protocol: CloakBrowser 0.7.2, 1a145dbb90a26d6dd223c7642cb49fb9c850f22c.
use crate::storage::{
    archive_paths::Staging,
    locks::{SessionLease, resolved},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use ed25519_dalek::{Signature, VerifyingKey};
use serde::Serialize;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Component, Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub const SDK_VERSION: &str = "0.7.2";
pub const CI_CURRENT_RELEASE_ENV: &str = "NUMERA_CI_CLOAK_CURRENT_RELEASE";
const PINNED_LICENSE: &str =
    "this vendor license cannot honor an exact pinned acquisition; use the manual vendor route";
pub(super) const PROVIDER: &str = "CloakHQ/CloakBrowser";
pub(super) const BASE: &str = "https://cloakbrowser.dev";
const PUBLIC_KEY: &str = "MKFKwIhUcKWq5xTuNA0Ovg99njcDEcEJvmWYYhApvaU=";
const CONSENT: &str =
    "affirmative consent to the current exact Cloak acquisition offer is required";
const BUSY: &str = "a Cloak acquisition is already in progress for this vendor cache";
pub const METADATA_ERROR: &str = "Cloak browser metadata could not be read safely";

pub(super) fn refusal(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, message)
}
pub fn version(value: &str) -> io::Result<&str> {
    let parts: Vec<_> = value.split('.').collect();
    if ![4, 5].contains(&parts.len())
        || parts
            .iter()
            .any(|part| part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return Err(refusal("Cloak browser version metadata is invalid"));
    }
    Ok(value)
}
pub(super) fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Explicit local metadata and credential boundary. Credentials are never
/// serialized into an offer, helper argv, telemetry or public error.
#[derive(Clone)]
pub struct Metadata {
    pub sdk: String,
    pub version: String,
    pub platform: String,
    pub cache: PathBuf,
    pub binary: PathBuf,
    pub license_key: Option<String>,
    pub requested: bool,
    pub custom_mirror: bool,
    pub binary_override: Option<PathBuf>,
    pub unavailable: Option<String>,
}
#[derive(Clone, Debug)]
pub struct LicenseInfo {
    pub valid: bool,
    pub plan: String,
}

pub trait Vendor: Send + Sync {
    fn metadata(&self) -> io::Result<Metadata>;
    fn license(
        &self,
        metadata: &Metadata,
        key: &str,
        cancelled: &AtomicBool,
    ) -> io::Result<Option<LicenseInfo>>;
    /// A live CI job can accept the vendor's Stable channel only while it
    /// carries the same reviewed release as the current acquisition offer.
    fn ci_current_release(&self, _: &Metadata, _: &AtomicBool) -> io::Result<Option<String>> {
        Ok(None)
    }
    fn ensure_binary(&self, metadata: &Metadata, cancelled: &AtomicBool) -> io::Result<PathBuf>;
}

fn identity(metadata: &Metadata) -> io::Result<Value> {
    version(&metadata.version)?;
    Ok(
        json!({"engine":"cloak","sdk":metadata.sdk,"version":metadata.version,"platform":metadata.platform,"provider":PROVIDER,"keyed":metadata.license_key.is_some()}),
    )
}
fn offer_for(metadata: &Metadata) -> io::Result<Value> {
    let mut offer = identity(metadata)?;
    let sorted: BTreeMap<_, _> = offer
        .as_object()
        .ok_or_else(|| refusal(METADATA_ERROR))?
        .iter()
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    let mut bytes = Vec::new();
    sorted
        .serialize(&mut serde_json::Serializer::with_formatter(
            &mut bytes,
            crate::identity_script::SourceJson,
        ))
        .map_err(io::Error::other)?;
    let mut reason = metadata.unavailable.clone();
    if metadata.custom_mirror {
        reason = Some(
            "custom vendor mirrors are not supported by consent-controlled acquisition".into(),
        );
    } else if metadata.license_key.is_some() && !metadata.requested {
        reason = Some("keyed acquisition needs an explicit exact CLOAKBROWSER_VERSION; free-key latest-only downloads use the manual vendor route".into());
    }
    let installed = if let Some(binary) = &metadata.binary_override {
        let installed = binary.is_file();
        reason = Some(
            if installed {
                "an explicit browser override is user-managed; vendor acquisition is disabled"
            } else {
                "the explicit Cloak browser binary is missing; repair or remove its override"
            }
            .into(),
        );
        installed
    } else {
        metadata.binary.is_file()
    };
    let object = offer
        .as_object_mut()
        .ok_or_else(|| refusal(METADATA_ERROR))?;
    object.insert("offer_id".into(), sha(&bytes).into());
    object.insert("installed".into(), installed.into());
    object.insert("available".into(), reason.is_none().into());
    object.insert(
        "reason".into(),
        reason.map(Value::String).unwrap_or(Value::Null),
    );
    object.insert("notice".into(), "Vendor download, not a redistributed Numera binary; exact SDK compatibility is not certified.".into());
    Ok(offer)
}
pub fn unavailable_offer() -> Value {
    json!({"engine":"cloak","available":false,"installed":false,"reason":METADATA_ERROR,"offer_id":null})
}

pub struct Acquisition {
    vendor: Arc<dyn Vendor>,
}
pub struct Launch {
    pub options: Map<String, Value>,
    pub environment: BTreeMap<String, String>,
}
pub fn selected_binary(root: &Path) -> io::Result<Launch> {
    Acquisition::native_at(root).launch_options()
}

/// Engines CLI seam shared with the actual parser and isolated source cases.
pub fn command(
    acquisition: &Acquisition,
    args: &Map<String, Value>,
    cancelled: &AtomicBool,
) -> io::Result<Option<Value>> {
    if args.get("command").and_then(Value::as_str) != Some("engines") {
        return Ok(None);
    }
    if args.get("cloak_offer") == Some(&Value::Bool(true)) {
        return Ok(Some(acquisition.offer()));
    }
    args.get("acquire_cloak")
        .and_then(Value::as_str)
        .map(|offer_id| {
            acquisition.acquire(
                offer_id,
                args.get("approve") == Some(&Value::Bool(true)),
                cancelled,
            )
        })
        .transpose()
}
impl Acquisition {
    pub fn new(vendor: Arc<dyn Vendor>) -> Self {
        Self { vendor }
    }
    pub fn native() -> Self {
        Self::new(Arc::new(NativeVendor::environment()))
    }
    pub fn native_at(root: &Path) -> Self {
        Self::new(Arc::new(NativeVendor::at_root(root)))
    }
    pub fn offer(&self) -> Value {
        self.vendor
            .metadata()
            .and_then(|metadata| offer_for(&metadata))
            .unwrap_or_else(|_| unavailable_offer())
    }
    pub fn acquire(
        &self,
        offer_id: &str,
        approved: bool,
        cancelled: &AtomicBool,
    ) -> io::Result<Value> {
        let current = self.offer();
        if !approved
            || current["available"] != true
            || current["offer_id"].as_str() != Some(offer_id)
        {
            return Err(refusal(CONSENT));
        }
        let metadata = self
            .vendor
            .metadata()
            .map_err(|_| refusal(METADATA_ERROR))?;
        no_links(&metadata.cache)?;
        let cache = resolved(&metadata.cache)?;
        let lease_path = SessionLease::path_for(&cache, "cloak-acquisition")?;
        let _lease = SessionLease::acquire(&lease_path).map_err(|error| {
            if error.kind() == io::ErrorKind::WouldBlock {
                io::Error::new(io::ErrorKind::WouldBlock, BUSY)
            } else {
                io::Error::new(
                    error.kind(),
                    "Cloak acquisition cache could not be locked safely",
                )
            }
        })?;
        // Metadata can change while waiting for the cache-wide process lease.
        let metadata = self
            .vendor
            .metadata()
            .map_err(|_| refusal(METADATA_ERROR))?;
        let current = offer_for(&metadata)?;
        if current["available"] != true
            || current["offer_id"].as_str() != Some(offer_id)
            || resolved(&metadata.cache)? != cache
        {
            return Err(refusal(
                "Cloak acquisition offer changed; review it before approving again",
            ));
        }
        check_cancelled(cancelled)?;
        if let Some(key) = &metadata.license_key {
            let license = self
                .vendor
                .license(&metadata, key, cancelled)?
                .filter(|license| license.valid)
                .ok_or_else(|| refusal(PINNED_LICENSE))?;
            if license.plan == "free" {
                let current = self
                    .vendor
                    .ci_current_release(&metadata, cancelled)?
                    .ok_or_else(|| refusal(PINNED_LICENSE))?;
                if current != metadata.version {
                    return Err(refusal("Cloak Stable differs from the approved CI version"));
                }
            }
        }
        let binary = self.vendor.ensure_binary(&metadata, cancelled)?;
        if resolved(&binary)? != resolved(&metadata.binary)? || !binary.is_file() {
            return Err(refusal(
                "vendor acquisition did not produce the approved browser target",
            ));
        }
        Ok(
            json!({"engine":"cloak","installed":true,"version":metadata.version,"offer_id":offer_id}),
        )
    }
    pub fn launch_options(&self) -> io::Result<Launch> {
        let metadata = self
            .vendor
            .metadata()
            .map_err(|_| refusal(METADATA_ERROR))?;
        let mut environment = BTreeMap::from([("CLOAKBROWSER_AUTO_UPDATE".into(), "false".into())]);
        if let Some(key) = &metadata.license_key {
            environment.insert("CLOAKBROWSER_LICENSE_KEY".into(), key.clone());
        }
        if let Some(binary) = metadata.binary_override {
            if !binary.is_file() {
                return Err(refusal("the explicit Cloak browser binary is missing"));
            }
            environment.insert("CLOAKBROWSER_BINARY_PATH".into(), path_text(&binary)?);
            return Ok(Launch {
                options: Map::new(),
                environment,
            });
        }
        version(&metadata.version)?;
        if !ready(&metadata.binary) {
            return Err(refusal(
                "Cloak browser acquisition requires explicit approval in Engines before first launch",
            ));
        }
        environment.insert(
            "CLOAKBROWSER_BINARY_PATH".into(),
            path_text(&metadata.binary)?,
        );
        Ok(Launch {
            options: Map::from_iter([("browser_version".into(), metadata.version.into())]),
            environment,
        })
    }
}

pub(super) fn path_text(path: &Path) -> io::Result<String> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| refusal(METADATA_ERROR))
}
pub(super) fn check_cancelled(cancelled: &AtomicBool) -> io::Result<()> {
    if cancelled.load(Ordering::Acquire) {
        Err(io::Error::new(
            io::ErrorKind::ConnectionAborted,
            "Cloak acquisition cancelled",
        ))
    } else {
        Ok(())
    }
}
pub(super) fn ready(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.is_file()
            && fs::metadata(path).is_ok_and(|metadata| metadata.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        path.is_file()
    }
}
pub(super) fn no_links(path: &Path) -> io::Result<()> {
    let mut current = PathBuf::new();
    for component in path.components() {
        current.push(component);
        if let Ok(metadata) = fs::symlink_metadata(&current) {
            #[cfg(windows)]
            let linked = {
                use std::os::windows::fs::MetadataExt;
                metadata.file_attributes() & 0x400 != 0
            };
            #[cfg(not(windows))]
            let linked = metadata.file_type().is_symlink();
            if linked {
                return Err(refusal("Cloak acquisition refuses symbolic-link resources"));
            }
        }
    }
    Ok(())
}
pub(super) fn bounded(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    no_links(path)?;
    let mut bytes = Vec::new();
    File::open(path)?.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(refusal(METADATA_ERROR));
    }
    Ok(bytes)
}

mod archive;
mod vendor;

use archive::unpack;
pub use archive::verified_manifest;
pub use vendor::NativeVendor;

#[cfg(feature = "test-support")]
#[doc(hidden)]
pub mod test_seams {
    use super::*;
    pub fn archive_name(metadata: &Metadata) -> String {
        vendor::archive_name(metadata)
    }
    pub fn unpack(archive: &Path, root: &Path, cancelled: &AtomicBool) -> io::Result<()> {
        archive::unpack(archive, root, cancelled)
    }
    pub fn flatten(root: &Path) -> io::Result<()> {
        archive::flatten(root)
    }
    pub async fn download(
        request: reqwest::RequestBuilder,
        path: &Path,
        expected: &str,
        cancelled: &AtomicBool,
    ) -> io::Result<()> {
        archive::download(request, path, expected, cancelled).await
    }
    pub async fn controlled<T>(
        future: impl std::future::Future<Output = io::Result<T>>,
        cancelled: &AtomicBool,
    ) -> io::Result<T> {
        vendor::controlled(future, cancelled).await
    }
    pub fn read_license(metadata: &Metadata, key: &str, stale: bool) -> Option<LicenseInfo> {
        vendor::read_license(metadata, key, stale)
    }
    pub fn vendor_client(budget: Duration) -> io::Result<reqwest::Client> {
        vendor::client(budget)
    }
    pub async fn response_bytes(
        request: reqwest::RequestBuilder,
        limit: usize,
        cancelled: &AtomicBool,
    ) -> io::Result<Vec<u8>> {
        vendor::response_bytes(request, limit, cancelled).await
    }
}
