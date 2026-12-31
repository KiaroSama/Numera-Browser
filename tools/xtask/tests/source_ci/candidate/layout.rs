use super::*;

pub(super) fn layout_integrity() -> TestResult {
    use numera_xtask::{
        artifact_identity::BuildIdentity,
        product,
        resources::{self, FileRecord, Receipt, SourceOffer},
    };
    let temp = Temp::new("candidate layout with spaces")?;
    let tool_dir = temp.0.join("external bundler path with spaces");
    fs::create_dir(&tool_dir)?;
    let canonical = tool_dir.canonicalize()?;
    let compatible = product::desktop_tool_path(&tool_dir)?;
    assert!(compatible.is_absolute());
    assert_eq!(compatible.canonicalize()?, canonical);
    assert_eq!(product::desktop_tool_path(&canonical)?, compatible);
    assert!(product::desktop_tool_path(&tool_dir.join("missing")).is_err());
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        assert!(matches!(
            compatible.components().next(),
            Some(std::path::Component::Prefix(prefix))
                if matches!(prefix.kind(), std::path::Prefix::Disk(_) | std::path::Prefix::UNC(..))
        ));
        assert!(matches!(
            canonical.components().next(),
            Some(std::path::Component::Prefix(prefix))
                if matches!(prefix.kind(), std::path::Prefix::VerbatimDisk(_))
        ));
        // NT names with a trailing space have a different Win32 meaning.
        // They must be refused, never changed by blindly stripping \\?\.
        let ambiguous = canonical.join("trailing space ");
        fs::create_dir(&ambiguous)?;
        let error = product::desktop_tool_path(&ambiguous).expect_err("ambiguous Win32 path");
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
        assert!(error.to_string().contains("compatible with WiX"));
        fs::remove_dir(&ambiguous)?;
        let mut long = canonical.clone();
        while long.as_os_str().encode_wide().count() <= 280 {
            long.push("bounded-long-component");
        }
        fs::create_dir_all(&long)?;
        assert_eq!(
            product::desktop_tool_path(&long)
                .expect_err("long Win32 installer path")
                .kind(),
            std::io::ErrorKind::InvalidInput
        );
    }
    let runtime = temp.0.join("staged engine with spaces");
    let linux = product::desktop_bundle_resources("linux", &runtime, "Numera Browser")?;
    assert_eq!(linux["resources"], json!({}));
    assert_eq!(linux["linux"]["deb"]["depends"], json!(["libatomic1"]));
    assert!(linux["linux"]["appimage"].get("depends").is_none());
    for kind in ["appimage", "deb"] {
        assert_eq!(
            linux["linux"][kind]["files"],
            json!({"/usr/share/Numera Browser/engine":runtime})
        );
    }
    for platform in ["windows", "macos"] {
        let bundle = product::desktop_bundle_resources(platform, &runtime, "Numera Browser")?;
        assert_eq!(
            bundle["resources"][runtime.to_str().ok_or("Resource path not Unicode")?],
            "engine/"
        );
        assert!(bundle.get("linux").is_none());
    }
    for name in ["", ".", "..", "../escape", "x/y", "x\\y", "x\n"] {
        assert!(product::desktop_bundle_resources("linux", &runtime, name).is_err());
    }
    assert!(product::desktop_bundle_resources("unknown", &runtime, "Numera Browser").is_err());
    diagnostics::product_diagnostics(&temp)?;
    let resources = temp.0.join("resources");
    fs::create_dir(&resources)?;
    let mut files = Vec::new();
    let mut add = |name: String, bytes: Vec<u8>| -> TestResult {
        let path = resources.join(&name);
        fs::create_dir_all(path.parent().expect("parent"))?;
        fs::write(&path, &bytes)?;
        files.push(FileRecord {
            path: name,
            size: bytes.len() as u64,
            sha256: ci::sha(&bytes),
        });
        Ok(())
    };
    let node = if cfg!(windows) { "node.exe" } else { "node" };
    for backend in ["playwright", "patchright", "camoufox", "cloak"] {
        add(
            format!("drivers/{backend}/{node}"),
            b"inert vendor node".to_vec(),
        )?;
        add(
            format!("drivers/{backend}/package/cli.js"),
            b"inert vendor entry".to_vec(),
        )?;
        add(
            format!("drivers/{backend}/package/package.json"),
            serde_json::to_vec(&json!({"version":if backend=="camoufox"{"1.62.0"}else{"1.64.0"}}))?,
        )?;
    }
    let mut browser_manifest = json!({"camoufox":{"addons":[],"version":"158.0.1"}});
    for backend in ["playwright", "patchright", "camoufox"] {
        let bytes = format!("inert {backend} browser").into_bytes();
        let path = format!("{backend}/browser");
        browser_manifest[backend]["executable"] = json!(path);
        browser_manifest[backend]["sha256"] = json!(ci::sha(&bytes));
        add(format!("browsers/{path}"), bytes)?;
    }
    add(
        "browsers/manifest.json".into(),
        serde_json::to_vec(&browser_manifest)?,
    )?;
    add(
        "notices/VENDOR-LICENSES.txt".into(),
        b"full inert terms".to_vec(),
    )?;
    add(
        "sources/third-party/camoufox-source.zip".into(),
        b"inert corresponding source".to_vec(),
    )?;
    let receipt = Receipt {
        schema: 1,
        platform: std::env::consts::OS.into(),
        architecture: std::env::consts::ARCH.into(),
        files,
        source_offers: [
            "node",
            "playwright",
            "patchright",
            "camoufox",
            "chromium",
            "firefox",
        ]
        .into_iter()
        .map(|component| SourceOffer {
            component: component.into(),
            version: "1.0.0".into(),
            license: if component == "camoufox" {
                "MPL-2.0"
            } else {
                "fixture terms"
            }
            .into(),
            source_url: format!("https://example.invalid/source/{component}"),
            archive: (component == "camoufox")
                .then(|| "sources/third-party/camoufox-source.zip".into()),
        })
        .collect(),
    };
    fs::write(
        resources.join(resources::RECEIPT),
        serde_json::to_vec(&receipt)?,
    )?;
    let identity = BuildIdentity {
        source_sha: "a".repeat(40),
        generation: 42,
        platform: std::env::consts::OS.into(),
        architecture: std::env::consts::ARCH.into(),
    };
    diagnostics::boxed(Receipt::validate(&resources, &identity))?;
    let web = temp.0.join("web");
    fs::create_dir_all(web.join("_next"))?;
    fs::write(web.join("index.html"), b"inert dashboard")?;
    fs::write(web.join("_next/dashboard.wasm"), b"\0asm\x01\0\0\0")?;
    fs::write(
        web.join("ci-source.json"),
        serde_json::to_vec(
            &json!({"source_sha":identity.source_sha,"version":env!("CARGO_PKG_VERSION"),"runtime":"nextjs-static+rust-wasm32","source_dirty":false}),
        )?,
    )?;
    diagnostics::boxed(product::verify_dashboard(&web, &identity))?;
    let engine = temp.write("inert-engine", b"inert compiled artifact")?;
    let worker = temp.write("inert-worker", b"inert compiled SDK worker")?;
    let source = temp.write("source.zip", b"inert source fixture")?;
    let root = root();
    let inputs = product::StageInputs {
        root: &root,
        source: &source,
        dashboard: &web,
        vendor: Some((&resources, &receipt)),
        engine: &engine,
        browser: &worker,
        identity: &identity,
    };
    let output = temp.0.join("candidate with spaces");
    diagnostics::boxed(product::stage(&output, &inputs))?;
    let installed = output.join("engine");
    numera_core::installation::verify(&installed)?;
    let path = installed.join(format!(
        "numera-browser-runtime{}",
        std::env::consts::EXE_SUFFIX
    ));
    let original = fs::read(&path)?;
    for damage in ["changed", "missing", "extra"] {
        match damage {
            "changed" => fs::write(&path, b"changed")?,
            "missing" => fs::remove_file(&path)?,
            _ => fs::write(installed.join("unlisted.txt"), b"unlisted")?,
        };
        assert!(numera_core::installation::verify(&installed).is_err());
        if damage == "extra" {
            fs::remove_file(installed.join("unlisted.txt"))?;
        }
        fs::write(&path, &original)?;
    }
    numera_core::installation::verify(&installed)?;
    assert!(product::stage(&output, &inputs).is_err());
    fs::remove_file(web.join("index.html"))?;
    assert!(product::verify_dashboard(&web, &identity).is_err());
    Ok(())
}
