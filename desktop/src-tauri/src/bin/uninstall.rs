//! Pure-Rust uninstaller helper for Numera Browser (packaged as `Uninstall Numera Browser.exe`).
//! Icon (`icons/icon.ico`) is embedded into all package targets by `build.rs` via `tauri-build`.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    fs, io,
    path::{Path, PathBuf},
};

const PRODUCT_NAME: &str = "Numera Browser";
const OWNED_FILES: &[&str] = &[
    "Numera Browser.exe",
    "numera.exe",
    "BUILD.json",
    "BUILD.sig",
    "FILES.json",
    "LICENSE",
    "PROVENANCE.json",
    "README.txt",
    "SIGNING.json",
];
const OWNED_DIRS: &[&str] = &["engine"];
#[cfg(windows)]
const OWNED_PROCESSES: &[&str] = &[
    "Numera Browser.exe",
    "numera-engine.exe",
    "numera-browser-runtime.exe",
    "Numera-Browser-cli.exe",
];

#[derive(Debug, Default, PartialEq, Eq)]
struct Options {
    build_info: bool,
    dry_run: bool,
    silent: bool,
    remove_data: bool,
    help: bool,
}

fn parse_args<I, S>(args: I) -> Result<Options, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut opts = Options::default();
    for raw in args {
        match raw.as_ref() {
            "--build-info" => opts.build_info = true,
            "--dry-run" => opts.dry_run = true,
            "--silent" | "--quiet" | "/S" | "/s" | "/quiet" | "/qn" => opts.silent = true,
            "--remove-data" => opts.remove_data = true,
            "--help" | "-h" | "/?" => opts.help = true,
            other => return Err(format!("Unknown option: {other}")),
        }
    }
    Ok(opts)
}

#[cfg(any(windows, test))]
fn is_valid_msi_product_code(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 38 || bytes[0] != b'{' || bytes[37] != b'}' {
        return false;
    }
    let dashes = [9, 14, 19, 24];
    for (idx, &b) in bytes.iter().enumerate().skip(1).take(36) {
        if dashes.contains(&idx) {
            if b != b'-' {
                return false;
            }
        } else if !b.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

fn portable_removal_plan(root: &Path, remove_data: bool) -> Vec<PathBuf> {
    let mut targets = Vec::new();
    for name in OWNED_FILES {
        let path = root.join(name);
        if path.is_file() || path.is_symlink() {
            targets.push(path);
        }
    }
    for name in OWNED_DIRS {
        let path = root.join(name);
        if path.is_dir() {
            targets.push(path);
        }
    }
    if remove_data {
        let data = root.join("data");
        if data.is_dir() {
            targets.push(data);
        }
    }
    targets
}

fn print_build_info() {
    let identity = serde_json::json!({
        "schema": 1,
        "owner": "KiaroSama",
        "product": PRODUCT_NAME,
        "version": env!("CARGO_PKG_VERSION"),
        "source_sha": env!("NUMERA_BUILD_SOURCE_SHA"),
        "generation": env!("NUMERA_BUILD_GENERATION").parse::<u64>().unwrap_or(0),
    });
    println!("{identity}");
}

#[cfg(windows)]
fn read_reg_string(key: windows_sys::Win32::System::Registry::HKEY, name: &str) -> Option<String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Registry::{RegQueryValueExW, REG_EXPAND_SZ, REG_SZ};

    let wide_name: Vec<u16> = std::ffi::OsStr::new(name)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut kind: u32 = 0;
    let mut size: u32 = 0;
    // SAFETY: Querying required buffer size with null output pointer.
    let rc = unsafe {
        RegQueryValueExW(
            key,
            wide_name.as_ptr(),
            std::ptr::null(),
            &mut kind,
            std::ptr::null_mut(),
            &mut size,
        )
    };
    if rc != 0 || size == 0 || size > 4096 || (kind != REG_SZ && kind != REG_EXPAND_SZ) {
        return None;
    }
    let mut buf = vec![0u16; (size as usize).div_ceil(2)];
    // SAFETY: buf is properly sized in bytes for RegQueryValueExW.
    let rc = unsafe {
        RegQueryValueExW(
            key,
            wide_name.as_ptr(),
            std::ptr::null(),
            &mut kind,
            buf.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if rc != 0 {
        return None;
    }
    let len = (size as usize / 2).min(buf.len());
    let slice = &buf[..len];
    let trimmed = slice
        .iter()
        .position(|&c| c == 0)
        .map_or(slice, |i| &slice[..i]);
    String::from_utf16(trimmed).ok()
}

#[cfg(windows)]
fn find_msi_product_code() -> Option<String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE,
        KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
    };

    const UNINSTALL_PATH: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
    let wide_path: Vec<u16> = std::ffi::OsStr::new(UNINSTALL_PATH)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let roots: &[(HKEY, u32)] = &[
        (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_64KEY),
        (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_32KEY),
        (HKEY_CURRENT_USER, KEY_READ),
    ];
    for &(hive, access) in roots {
        let mut parent: HKEY = std::ptr::null_mut();
        // SAFETY: wide_path is null-terminated UTF-16.
        if unsafe { RegOpenKeyExW(hive, wide_path.as_ptr(), 0, access, &mut parent) } != 0 {
            continue;
        }
        let mut index = 0u32;
        let mut found = None;
        loop {
            let mut name_buf = [0u16; 256];
            let mut name_len = name_buf.len() as u32;
            // SAFETY: name_buf and name_len are valid writable stack buffers.
            let rc = unsafe {
                RegEnumKeyExW(
                    parent,
                    index,
                    name_buf.as_mut_ptr(),
                    &mut name_len,
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            };
            if rc != 0 {
                break;
            }
            index += 1;
            let sub_name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
            if !is_valid_msi_product_code(&sub_name) {
                continue;
            }
            let wide_sub: Vec<u16> = name_buf[..name_len as usize]
                .iter()
                .copied()
                .chain(std::iter::once(0))
                .collect();
            let mut child: HKEY = std::ptr::null_mut();
            if unsafe { RegOpenKeyExW(parent, wide_sub.as_ptr(), 0, access, &mut child) } == 0 {
                let display = read_reg_string(child, "DisplayName");
                unsafe { RegCloseKey(child) };
                if display.as_deref() == Some(PRODUCT_NAME) {
                    found = Some(sub_name);
                    break;
                }
            }
        }
        unsafe { RegCloseKey(parent) };
        if found.is_some() {
            return found;
        }
    }
    None
}

#[cfg(not(windows))]
fn find_msi_product_code() -> Option<String> {
    None
}

#[cfg(windows)]
fn confirm_dialog(text: &str) -> bool {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, IDYES, MB_ICONQUESTION, MB_YESNO,
    };
    let title: Vec<u16> = std::ffi::OsStr::new("Uninstall Numera Browser")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let body: Vec<u16> = std::ffi::OsStr::new(text)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: title and body are null-terminated UTF-16 buffers.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            body.as_ptr(),
            title.as_ptr(),
            MB_YESNO | MB_ICONQUESTION,
        ) == IDYES
    }
}

#[cfg(windows)]
fn notify_dialog(text: &str, error: bool) {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, MB_ICONERROR, MB_ICONINFORMATION, MB_OK,
    };
    let title: Vec<u16> = std::ffi::OsStr::new("Uninstall Numera Browser")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let body: Vec<u16> = std::ffi::OsStr::new(text)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let icon = if error {
        MB_ICONERROR
    } else {
        MB_ICONINFORMATION
    };
    // SAFETY: title and body are null-terminated UTF-16 buffers.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            body.as_ptr(),
            title.as_ptr(),
            MB_OK | icon,
        );
    }
}

#[cfg(windows)]
fn stop_owned_processes() {
    let mut cmd = std::process::Command::new("taskkill.exe");
    cmd.args(["/F", "/T"]);
    for proc_name in OWNED_PROCESSES {
        cmd.args(["/IM", proc_name]);
    }
    let _ = cmd.output();
}

#[cfg(not(windows))]
fn stop_owned_processes() {}

#[cfg(windows)]
fn launch_msi_uninstall(product_code: &str, silent: bool) -> io::Result<()> {
    if !is_valid_msi_product_code(product_code) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid MSI ProductCode",
        ));
    }
    let mut cmd = std::process::Command::new("msiexec.exe");
    cmd.args(["/x", product_code]);
    if silent {
        cmd.arg("/qn");
    }
    let status = cmd.status()?;
    if status.success() || status.code() == Some(3010) {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "msiexec exited with status {status}"
        )))
    }
}

#[cfg(not(windows))]
fn launch_msi_uninstall(_product_code: &str, _silent: bool) -> io::Result<()> {
    Err(io::Error::other(
        "MSI uninstall is only supported on Windows",
    ))
}

fn run_portable_uninstall(root: &Path, opts: &Options) -> io::Result<Vec<PathBuf>> {
    let targets = portable_removal_plan(root, opts.remove_data);
    if opts.dry_run {
        return Ok(targets);
    }
    stop_owned_processes();
    let mut removed = Vec::new();
    for path in targets {
        let meta = match fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        if meta.is_dir() {
            fs::remove_dir_all(&path)?;
        } else {
            fs::remove_file(&path)?;
        }
        removed.push(path);
    }
    Ok(removed)
}

fn main() {
    let opts = match parse_args(std::env::args().skip(1)) {
        Ok(opts) => opts,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(2);
        }
    };
    if opts.build_info {
        print_build_info();
        return;
    }
    if opts.help {
        println!(
            "Usage: Uninstall Numera Browser.exe [--dry-run] [--silent] [--remove-data] [--build-info]"
        );
        return;
    }

    let product_code = find_msi_product_code();
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf));

    if opts.dry_run {
        if let Some(code) = product_code {
            println!("mode=msi product_code={code} silent={}", opts.silent);
        } else if let Some(root) = exe_dir {
            let plan = portable_removal_plan(&root, opts.remove_data);
            println!(
                "mode=portable root={} remove_data={} items={}",
                root.display(),
                opts.remove_data,
                plan.len()
            );
            for item in plan {
                println!("{}", item.display());
            }
        }
        return;
    }

    if let Some(code) = product_code {
        if let Err(err) = launch_msi_uninstall(&code, opts.silent) {
            eprintln!("MSI uninstall failed: {err}");
            #[cfg(windows)]
            if !opts.silent {
                notify_dialog(&format!("Could not uninstall Numera Browser:\n{err}"), true);
            }
            std::process::exit(1);
        }
        return;
    }

    let Some(root) = exe_dir else {
        eprintln!("Could not determine installation directory.");
        std::process::exit(1);
    };
    #[cfg(windows)]
    if !opts.silent {
        let prompt = if opts.remove_data {
            "Remove Numera Browser and its local data folder from this directory?"
        } else {
            "Remove Numera Browser from this directory?\n\nYour profile data folder (data/) will be kept."
        };
        if !confirm_dialog(prompt) {
            return;
        }
    }
    match run_portable_uninstall(&root, &opts) {
        Ok(removed) => {
            println!(
                "Removed {} owned item(s). User data preserved: {}.",
                removed.len(),
                !opts.remove_data
            );
            #[cfg(windows)]
            if !opts.silent {
                let tail = if opts.remove_data {
                    "Local data was also removed."
                } else {
                    "Your data/ folder was kept."
                };
                notify_dialog(
                    &format!(
                        "Numera Browser was removed ({} items).\n{tail}\nYou may delete this uninstaller file.",
                        removed.len()
                    ),
                    false,
                );
            }
        }
        Err(err) => {
            eprintln!("Portable uninstall failed: {err}");
            #[cfg(windows)]
            if !opts.silent {
                notify_dialog(&format!("Uninstall could not finish:\n{err}"), true);
            }
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_msi_product_code_strictly() {
        assert!(is_valid_msi_product_code(
            "{12345678-9ABC-DEF0-1234-56789ABCDEF0}"
        ));
        for bad in [
            "",
            "12345678-9ABC-DEF0-1234-56789ABCDEF0",
            "{12345678-9ABC-DEF0-1234-56789ABCDEFG}",
            "{12345678-9ABC-DEF0-1234-56789ABCDEF0} /qn",
            "{123456789ABCDEF0123456789ABCDEF01234}",
        ] {
            assert!(!is_valid_msi_product_code(bad), "should reject {bad:?}");
        }
    }

    #[test]
    fn parses_cli_flags_and_rejects_unknown() {
        assert_eq!(
            parse_args(["--dry-run", "--silent", "--remove-data"]).unwrap(),
            Options {
                dry_run: true,
                silent: true,
                remove_data: true,
                ..Options::default()
            }
        );
        assert!(parse_args(["--build-info"]).unwrap().build_info);
        assert!(parse_args(["--bogus"]).is_err());
    }

    #[test]
    fn portable_plan_preserves_data_unless_requested() -> io::Result<()> {
        let base = std::env::temp_dir().join(format!(
            "numera-uninstall-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        fs::create_dir_all(base.join("engine"))?;
        fs::create_dir_all(base.join("data"))?;
        fs::write(base.join("Numera Browser.exe"), b"bin")?;
        fs::write(base.join("custom-user-note.txt"), b"keep")?;

        let keep_data = portable_removal_plan(&base, false);
        assert!(keep_data.contains(&base.join("Numera Browser.exe")));
        assert!(keep_data.contains(&base.join("engine")));
        assert!(!keep_data.contains(&base.join("data")));
        assert!(!keep_data.contains(&base.join("custom-user-note.txt")));

        let drop_data = portable_removal_plan(&base, true);
        assert!(drop_data.contains(&base.join("data")));

        let opts = Options {
            dry_run: false,
            silent: true,
            remove_data: false,
            ..Options::default()
        };
        run_portable_uninstall(&base, &opts)?;
        assert!(!base.join("Numera Browser.exe").exists());
        assert!(!base.join("engine").exists());
        assert!(base.join("data").is_dir());
        assert!(base.join("custom-user-note.txt").is_file());

        fs::remove_dir_all(&base)?;
        Ok(())
    }
}
