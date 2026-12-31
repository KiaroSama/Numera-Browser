//! Build the Rust application and generated third-party browser bindings.
use std::{
    env, fs,
    path::PathBuf,
    process::{Command, ExitCode},
};
fn run(command: &mut Command) -> Result<(), String> {
    let status = command.status().map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("command failed: {command:?}"))
    }
}
fn build_core_only() -> Result<(), String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let target = env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target"));
    let target = if target.is_absolute() {
        target
    } else {
        env::current_dir().map_err(|e| e.to_string())?.join(target)
    };
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    run(Command::new(cargo)
        .args([
            "build",
            "--locked",
            "--lib",
            "--release",
            "--target",
            "wasm32-unknown-unknown",
            "--manifest-path",
        ])
        .arg(root.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(&target))?;
    let pkg_dir = root
        .parent()
        .ok_or("missing repo root")?
        .join("web/src/core/pkg");
    if pkg_dir.exists() {
        fs::remove_dir_all(&pkg_dir).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(&pkg_dir).map_err(|e| e.to_string())?;
    run(Command::new("wasm-bindgen")
        .arg(target.join("wasm32-unknown-unknown/release/numera_dashboard.wasm"))
        .args(["--target", "web", "--out-name", "numera_core", "--out-dir"])
        .arg(&pkg_dir))?;
    println!("Rust WASM core built at {}", pkg_dir.display());
    Ok(())
}

fn build() -> Result<(), String> {
    if env::args().any(|a| a == "--core-only") {
        return build_core_only();
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let target = env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target"));
    let target = if target.is_absolute() {
        target
    } else {
        env::current_dir().map_err(|e| e.to_string())?.join(target)
    };
    let cargo = match env::var_os("CARGO") {
        Some(value) => {
            let path = PathBuf::from(&value);
            let allowed_name =
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| {
                        name.eq_ignore_ascii_case("cargo") || name.eq_ignore_ascii_case("cargo.exe")
                    });
            if !allowed_name || !path.is_file() {
                return Err("CARGO must point to an existing cargo executable".into());
            }
            value
        }
        None => "cargo".into(),
    };
    run(Command::new(cargo)
        .args([
            "build",
            "--locked",
            "--lib",
            "--release",
            "--target",
            "wasm32-unknown-unknown",
            "--manifest-path",
        ])
        .arg(root.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(&target))?;
    let out = root.join(".dist-rust-pending");
    if out.exists() {
        fs::remove_dir_all(&out).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(out.join("assets")).map_err(|e| e.to_string())?;
    run(Command::new("wasm-bindgen")
        .arg(target.join("wasm32-unknown-unknown/release/numera_dashboard.wasm"))
        .args([
            "--target",
            "web",
            "--no-typescript",
            "--out-name",
            "numera_dashboard",
            "--out-dir",
        ])
        .arg(out.join("assets")))?;
    for name in ["logo-512.png", "favicon.ico", "apple-touch-icon.png"] {
        fs::copy(root.join("public").join(name), out.join(name)).map_err(|e| e.to_string())?;
    }
    let fonts_out = out.join("assets/fonts");
    fs::create_dir_all(&fonts_out).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(root.join("public/fonts")).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.file_type().map_err(|e| e.to_string())?.is_file() {
            fs::copy(entry.path(), fonts_out.join(entry.file_name())).map_err(|e| e.to_string())?;
        }
    }
    for name in [
        "app.css",
        "v050.css",
        "gl-base.css",
        "gl-forms.css",
        "gl-controls.css",
        "gl-profiles.css",
        "gl-editor.css",
        "gl-modals.css",
        "gl-pages.css",
    ] {
        fs::copy(
            root.join("assets").join(name),
            out.join("assets").join(name),
        )
        .map_err(|e| e.to_string())?;
    }
    let source = fs::read_to_string(root.join("index.html")).map_err(|e| e.to_string())?;
    fs::write(out.join("index.html"), source).map_err(|e| e.to_string())?;
    let source_sha = env::var("GITHUB_SHA")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| {
            Command::new("git")
                .args(["rev-parse", "HEAD"])
                .current_dir(&root)
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        })
        .unwrap_or_else(|| "unknown".into());
    let dirty = Command::new("git")
        .args(["diff", "--quiet"])
        .current_dir(&root)
        .status()
        .map(|s| !s.success())
        .unwrap_or(true);
    fs::write(out.join("ci-source.json"),serde_json::to_vec_pretty(&serde_json::json!({"source_sha":source_sha,"version":env!("CARGO_PKG_VERSION"),"runtime":"rust-wasm32","source_dirty":dirty})).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let dist = root.join("dist");
    if dist.exists() {
        fs::remove_dir_all(&dist).map_err(|e| e.to_string())?;
    }
    fs::rename(&out, &dist).map_err(|e| e.to_string())?;
    println!("Rust dashboard built at {}", dist.display());
    Ok(())
}
fn main() -> ExitCode {
    match build() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
