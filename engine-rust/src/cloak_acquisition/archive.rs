use super::vendor::{archive_name, controlled};
use super::*;

pub fn verified_manifest(
    metadata: &Metadata,
    manifest: &[u8],
    signature: &[u8],
) -> io::Result<String> {
    let key = STANDARD
        .decode(PUBLIC_KEY)
        .map_err(|_| refusal("Cloak vendor signing key is invalid"))?;
    let key = VerifyingKey::from_bytes(
        &key.try_into()
            .map_err(|_| refusal("Cloak vendor signing key is invalid"))?,
    )
    .map_err(|_| refusal("Cloak vendor signing key is invalid"))?;
    let signature = STANDARD
        .decode(signature.trim_ascii())
        .map_err(|_| refusal("Cloak browser signature verification failed"))?;
    let signature = Signature::from_slice(&signature)
        .map_err(|_| refusal("Cloak browser signature verification failed"))?;
    key.verify_strict(manifest, &signature)
        .map_err(|_| refusal("Cloak browser signature verification failed"))?;
    let text = std::str::from_utf8(manifest)
        .map_err(|_| refusal("Cloak signed checksum metadata is invalid"))?;
    if text
        .lines()
        .find_map(|line| line.trim().strip_prefix("version=").map(str::trim))
        != Some(metadata.version.as_str())
    {
        return Err(refusal(
            "Cloak signed browser version differs from the approved exact target",
        ));
    }
    let name = archive_name(metadata);
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let hash = parts.next()?;
            let filename = parts.next()?.trim_start_matches('*');
            (filename == name
                && hash.len() == 64
                && hash.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .then(|| hash.to_ascii_lowercase())
        })
        .next()
        .ok_or_else(|| refusal("Cloak signed checksum manifest omits the approved platform"))
}
pub(super) async fn download(
    request: reqwest::RequestBuilder,
    path: &Path,
    expected: &str,
    cancelled: &AtomicBool,
) -> io::Result<()> {
    controlled(
        async {
            let mut response = request
                .send()
                .await
                .and_then(reqwest::Response::error_for_status)
                .map_err(|_| refusal("Cloak approved browser download failed"))?;
            if response
                .content_length()
                .is_some_and(|size| size > 1024 * 1024 * 1024)
            {
                return Err(refusal("Cloak browser download exceeds its bound"));
            }
            let mut output = OpenOptions::new().write(true).create_new(true).open(path)?;
            let mut hash = Sha256::new();
            let mut size = 0u64;
            while let Some(chunk) = response
                .chunk()
                .await
                .map_err(|_| refusal("Cloak approved browser download failed"))?
            {
                size = size.saturating_add(chunk.len() as u64);
                if size > 1024 * 1024 * 1024 {
                    return Err(refusal("Cloak browser download exceeds its bound"));
                }
                output.write_all(&chunk)?;
                hash.update(&chunk);
            }
            output.sync_all()?;
            let actual: String = hash
                .finalize()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            if actual != expected {
                return Err(refusal("Cloak browser checksum verification failed"));
            }
            Ok(())
        },
        cancelled,
    )
    .await
}

fn member(root: &Path, name: &Path) -> io::Result<PathBuf> {
    let mut relative = PathBuf::new();
    for component in name.components() {
        match component {
            Component::Normal(part) => relative.push(part),
            Component::CurDir => {}
            Component::ParentDir => {
                if !relative.pop() {
                    return Err(refusal("Cloak archive path escapes its installation"));
                }
            }
            _ => return Err(refusal("Cloak archive has an absolute path")),
        }
    }
    Ok(root.join(relative))
}
pub(super) fn unpack(archive: &Path, root: &Path, cancelled: &AtomicBool) -> io::Result<()> {
    let mut expanded = 0u64;
    let mut count = 0usize;
    if archive
        .extension()
        .is_some_and(|extension| extension == "zip")
    {
        let mut zip = zip::ZipArchive::new(File::open(archive)?).map_err(io::Error::other)?;
        for index in 0..zip.len() {
            check_cancelled(cancelled)?;
            let mut file = zip.by_index(index).map_err(io::Error::other)?;
            count += 1;
            expanded = expanded.saturating_add(file.size());
            check_archive_bounds(count, expanded)?;
            if file
                .unix_mode()
                .is_some_and(|mode| mode & 0o170000 == 0o120000)
            {
                return Err(refusal("Cloak zip contains an unchecked link"));
            }
            let name = file.name().map_err(io::Error::other)?;
            let target = member(root, Path::new(name.as_ref()))?;
            if file.is_dir() {
                fs::create_dir_all(&target)?;
                continue;
            }
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut output = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(target)?;
            io::copy(&mut file, &mut output)?;
            output.sync_all()?;
        }
    } else {
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(File::open(archive)?));
        let mut links = Vec::new();
        for entry in tar.entries()? {
            check_cancelled(cancelled)?;
            let mut entry = entry?;
            count += 1;
            expanded = expanded.saturating_add(entry.size());
            check_archive_bounds(count, expanded)?;
            let target = member(root, &entry.path()?)?;
            let kind = entry.header().entry_type();
            if kind.is_dir() {
                fs::create_dir_all(&target)?;
            } else if kind.is_file() {
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut output = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&target)?;
                io::copy(&mut entry, &mut output)?;
                output.sync_all()?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    fs::set_permissions(
                        &target,
                        fs::Permissions::from_mode(entry.header().mode()? & 0o777),
                    )?;
                }
            } else if kind.is_symlink() || kind.is_hard_link() {
                let link = entry
                    .link_name()?
                    .ok_or_else(|| refusal("Cloak archive link target missing"))?
                    .into_owned();
                if kind.is_hard_link() {
                    links.push((target, link, true));
                } else {
                    links.push((target, link, false));
                }
            } else {
                return Err(refusal("Cloak archive contains a non-file resource"));
            }
        }
        for (target, link, hard) in links {
            let parent = target
                .parent()
                .ok_or_else(|| refusal("Cloak archive link parent missing"))?;
            fs::create_dir_all(parent)?;
            let base = if hard { root } else { parent };
            let relative = base
                .strip_prefix(root)
                .map_err(|_| refusal("Cloak archive link escapes its installation"))?
                .join(&link);
            let contained = member(root, &relative)?;
            if hard {
                fs::hard_link(contained, &target)?;
            } else {
                #[cfg(unix)]
                std::os::unix::fs::symlink(&link, &target)?;
                #[cfg(not(unix))]
                return Err(refusal(
                    "Cloak tar links require a native Unix installation host",
                ));
            }
        }
    }
    Ok(())
}
fn check_archive_bounds(count: usize, expanded: u64) -> io::Result<()> {
    if count > 100000 || expanded > 3 * 1024 * 1024 * 1024 {
        Err(refusal("Cloak extracted browser exceeds its bound"))
    } else {
        Ok(())
    }
}
pub(super) fn flatten(root: &Path) -> io::Result<()> {
    let entries = fs::read_dir(root)?.collect::<Result<Vec<_>, _>>()?;
    if entries.len() == 1
        && entries[0].file_type()?.is_dir()
        && !entries[0].file_name().to_string_lossy().ends_with(".app")
    {
        let inner = entries[0].path();
        for entry in fs::read_dir(&inner)? {
            let entry = entry?;
            fs::rename(entry.path(), root.join(entry.file_name()))?;
        }
        fs::remove_dir(inner)?;
    }
    Ok(())
}
