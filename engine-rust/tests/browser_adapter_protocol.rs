use numera_core as core;
use numera_core::{
    browser::adapter::Adapter,
    models::Profile,
    ownership::{claims, ready::StartupFailed, registry::Registry},
};
use serde_json::{Map, Value, json};
#[allow(dead_code)]
#[path = "common/browser_fixture.rs"]
mod fixture;
use std::{
    path::Path,
    process::Command,
    time::{Duration, Instant},
};
#[path = "common/browser_logs.rs"]
mod browser_logs;
#[cfg(feature = "native-browser")]
#[path = "common/cloak.rs"]
mod cloak;
mod common;
#[path = "common/worker_claim.rs"]
mod worker_claim;

fn adapter_logs(root: &Path) -> std::io::Result<String> {
    let mut text = String::new();
    for entry in std::fs::read_dir(root.join("logs"))? {
        text.push_str(&std::fs::read_to_string(entry?.path())?);
    }
    Ok(text)
}

fn adapter(logs: &Path) -> std::io::Result<Command> {
    let native = std::env::var_os("NUMERA_BROWSER_RUNTIME")
        .or_else(|| option_env!("CARGO_BIN_EXE_numera-browser-runtime").map(Into::into))
        .ok_or_else(|| std::io::Error::other("Native Rust SDK runtime required"))?;
    let mut command = Command::new(native);
    command.env("NUMERA_ADAPTER_LOG_DIR", logs);
    Ok(command)
}
#[test]
fn actual_sdk_adapter_stays_inert_before_open_and_cleans_protocol_failure()
-> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "native-browser")]
    {
        cloak::verify()?;
        let document: serde_json::Value =
            serde_json::from_str(include_str!("fixtures/sdk-evaluation-values.json"))?;
        let cases = document["cases"]
            .as_array()
            .ok_or("SDK value cases missing")?;
        assert_eq!(cases.len(), 38);
        for case in cases {
            let result = numera_core::browser::sdk::values::decode(&case["raw"]);
            if case["ok"] == true {
                let result = result?;
                assert_eq!(result, case["value"], "SDK value {}", case["name"]);
                let envelope = serde_json::json!({"protocol":1,"id":1,"ok":true,"result":{"evaluated":true,"value":result}});
                let wire = numera_core::browser::sdk::values::encode(&envelope)?;
                assert!(wire.is_ascii());
                assert_eq!(
                    String::from_utf8(wire)?,
                    case["wire"].as_str().ok_or("Source wire missing")?,
                    "SDK encoding {}",
                    case["name"]
                );
            } else {
                assert!(
                    result.is_err(),
                    "Unrepresentable SDK value {} was accepted",
                    case["name"]
                );
            }
        }
        let valid = serde_json::Value::String("x".repeat(1_048_576 - 3));
        assert_eq!(
            numera_core::browser::sdk::values::encode(&valid)?.len(),
            1_048_575
        );
        let excessive = serde_json::Value::String("x".repeat(1_048_576 - 2));
        assert!(numera_core::browser::sdk::values::encode(&excessive).is_err());
        let mut shared = serde_json::json!({"a":[{"s":"x"}],"id":1});
        for id in 2..25 {
            shared = serde_json::json!({"a":[shared,{"ref":id-1}],"id":id});
        }
        assert!(
            numera_core::browser::sdk::values::decode(&shared).is_err(),
            "Reference expansion exceeded the frame budget"
        );
    }
    for invalid in [false, true] {
        let temporary = common::TempDirectory::new("browser-adapter-protocol")?;
        let root = temporary.path();
        let mut command = adapter(&root.join("logs"))?;
        let mut sdk = Adapter::spawn(
            root,
            "a",
            "fixture-host",
            &mut command,
            Duration::from_secs(5),
        )?;
        assert_eq!(
            claims::state(&claims::read(root, "a"), "fixture-host"),
            claims::State::Busy
        );
        assert_eq!(
            sdk.metadata()["backends"]
                .as_object()
                .ok_or("Backend metadata missing")?
                .len(),
            4
        );
        assert!(
            !root.join("user-data").exists(),
            "Hello performed browser work"
        );
        if invalid {
            let failure = sdk.call("unsupported", Map::new(), Duration::from_secs(5));
            assert!(failure.is_err());
        } else {
            assert_eq!(
                sdk.call("close", Map::new(), Duration::from_secs(5))?["closing"],
                true
            );
        }
        sdk.finish(Duration::from_secs(5))?;
        drop(sdk);
        assert!(matches!(claims::read(root, "a"), claims::Claim::Absent));
        let phases: &[&str] = if invalid {
            &["browser_spawn", "browser_hello", "browser_settle"]
        } else {
            &[
                "browser_spawn",
                "browser_hello",
                "browser_close",
                "browser_settle",
            ]
        };
        let log = browser_logs::inspect(root, phases)?;
        assert!(log.contains("[INFO] [numera.browser-adapter] Starting"));
        assert!(log.contains(if invalid {
            "Finished exit=1"
        } else {
            "Finished exit=0"
        }));
        assert!(!log.contains("[WARNING]"));
        temporary.cleanup()?;
    }
    #[cfg(feature = "native-browser")]
    startup_diagnostics_preserve_the_existing_boundary()?;
    Ok(())
}
#[cfg(feature = "native-browser")]
fn startup_diagnostics_preserve_the_existing_boundary() -> Result<(), Box<dyn std::error::Error>> {
    for (mode, category, timeout_pattern) in [
        ("init-diagnostic-refusal", "protocol", Value::Null),
        ("init-diagnostic-root-pattern", "timeout", json!("unknown")),
        ("init-diagnostic-near-pattern", "timeout", json!("unknown")),
        (
            "init-diagnostic-object-pattern",
            "timeout",
            json!("unknown"),
        ),
    ] {
        let temporary = common::TempDirectory::new("sdk-startup-diagnostic")?;
        let root = temporary.path();
        let mut command = fixture::worker(root, "playwright", mode)?;
        let mut sdk = Adapter::spawn(
            root,
            "a",
            "fixture-host",
            &mut command,
            Duration::from_secs(5),
        )?;
        assert!(
            sdk.open(
                "playwright",
                Map::from_iter([("user_data_dir".into(), json!(root.join("profile")))]),
                Vec::new(),
                Duration::from_secs(5),
            )
            .is_err(),
            "Startup diagnostic changed the native refusal"
        );
        sdk.finish(Duration::from_secs(5))?;
        drop(sdk);
        assert!(matches!(claims::read(root, "a"), claims::Claim::Absent));
        assert!(!root.join("driver/context-created").exists());
        assert!(root.join("driver/driver-stopped").is_file());
        let paths = std::fs::read_dir(root.join("logs"))?
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<std::io::Result<Vec<_>>>()?;
        assert!(
            paths.len() <= 8,
            "Existing live diagnostic retention bound exceeded"
        );
        let mut observations = Vec::new();
        let mut driver_files = 0;
        for path in paths {
            let text = std::fs::read_to_string(&path)?;
            assert!(std::fs::metadata(&path)?.len() <= 65_536);
            for private in [
                "synthetic-private-sdk-marker",
                "fixture-private-path",
                "fixture-private-argv",
                "fixture-private-guid",
                "outside-retained-prefix",
            ] {
                assert!(
                    !text.contains(private),
                    "Startup diagnostic exposed fixture data"
                );
            }
            if path
                .file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("browser-driver_"))
            {
                driver_files += 1;
                for line in text.lines() {
                    if let Some((_, summary)) = line.split_once("SDK initialization observation=") {
                        observations.push(serde_json::from_str::<Value>(summary)?);
                    }
                }
                // The existing live helper retains these exact files in its
                // selected-sdk.log. Deletion also proves the logger is closed.
                std::fs::remove_file(path)?;
            }
        }
        assert_eq!(driver_files, 1);
        assert_eq!(observations.len(), 1);
        let observation = &observations[0];
        assert_eq!(observation["boundary"], "initialization-failed");
        assert_eq!(observation["category"], category);
        // Even exact vendor message text gains the binding's stack separator,
        // so it cannot match the fixed native root-timeout string. Real timer
        // qualification remains outside this existing five-second case.
        assert_eq!(observation["timeout_pattern"], timeout_pattern);
        assert_eq!(
            observation["child"],
            json!({"state":"running","sampled":true})
        );
        let stderr = &observation["stderr"];
        assert_eq!(stderr["captured_bytes"], 65_536);
        assert!(
            stderr["observed_bytes"]
                .as_u64()
                .is_some_and(|bytes| bytes > 65_536 && bytes <= 3 * 65_536)
        );
        assert_eq!(stderr["truncated"], true);
        assert_eq!(stderr["sample_complete"], false);
        assert_eq!(stderr["read_state"], "reading");
        assert_eq!(stderr["signatures"], json!(["node-module-not-found"]));
        temporary.cleanup()?;
    }
    Ok(())
}
#[test]
fn fixed_adapter_observes_first_page_close_without_inventing_a_new_page()
-> Result<(), Box<dyn std::error::Error>> {
    let temporary = common::TempDirectory::new("adapter-first-page")?;
    let root = temporary.path();
    let mut command = fixture::worker(root, "playwright", "first-page")?;
    command.env("NUMERA_ADAPTER_FIRST_PAGE", "1");
    let mut sdk = Adapter::spawn(
        root,
        "a",
        "fixture-host",
        &mut command,
        Duration::from_secs(5),
    )?;
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        sdk.open(
            "playwright",
            json!({"user_data_dir":root.join("profile"),"headless":true,"channel":"chromium"})
                .as_object()
                .cloned()
                .ok_or("Options missing")?,
            vec![],
            Duration::from_secs(5),
        )?;
        std::fs::write(root.join("driver/trigger-close"), b"close")?;
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(code) = sdk.settled_exit()? {
                assert_eq!(
                    code,
                    0,
                    "First-page close became an SDK failure\n{}",
                    adapter_logs(root)?
                );
                break;
            }
            if Instant::now() >= end {
                return Err("First-page close did not finish the adapter".into());
            }
            std::thread::park_timeout(Duration::from_millis(2));
        }
        assert_eq!(
            std::fs::read_to_string(root.join("driver/context-closed"))?,
            "closed"
        );
        assert!(
            !fixture::requests(root)?
                .iter()
                .any(|r| r["method"] == "newPage"),
            "Closed page was replaced"
        );
        Ok(())
    })();
    let cleanup = sdk.finish(Duration::from_secs(5));
    cleanup?;
    result?;
    drop(sdk);
    assert!(matches!(claims::read(root, "a"), claims::Claim::Absent));
    temporary.cleanup()?;
    Ok(())
}

#[test]
fn registry_retains_sdk_transport_and_closes_only_its_admitted_session()
-> Result<(), Box<dyn std::error::Error>> {
    let temporary = common::TempDirectory::new("browser-registry-protocol")?;
    let root = temporary.path();
    std::fs::create_dir_all(root.join("profiles"))?;
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/init-script.json"))?;
    let profile = Profile::from_record(&serde_json::json!({
        "id":"a", "name":"fixture", "fingerprint":fixture["cases"][0]["input"]
    }))?;
    std::fs::write(root.join("profiles/a.json"), serde_json::to_vec(&profile)?)?;
    let registry = Registry::new(root.into(), "fixture-host".into(), None)?;
    let foreign = Registry::new(root.into(), "fixture-host".into(), None)?;
    let failure = |error: std::io::Error| StartupFailed {
        kind: "failed".into(),
        message: error.to_string(),
    };
    assert!(registry.open_browser("a", "fixture", |session, current| {
        assert_eq!(current.id, "a");
        let mut command = adapter(&root.join("logs")).map_err(failure)?;
        Adapter::spawn_admitted(session, &mut command, Duration::from_secs(5)).map_err(failure)
    })?);
    assert!(registry.owns("a")?);
    assert!(registry.running("a")?);
    assert!(!registry.open_browser("a", "fixture", |_, _| panic!(
        "Duplicate activated another SDK"
    ))?);
    assert!(!foreign.stop("a", Duration::from_secs(5))?);
    assert!(registry.running("a")?);
    assert!(registry.stop("a", Duration::from_secs(5))?);
    assert!(!registry.owns("a")?);
    assert!(matches!(claims::read(root, "a"), claims::Claim::Absent));
    assert!(registry.shutdown(Duration::from_secs(5)).is_empty());
    assert!(
        registry
            .open_browser("a", "fixture", |_, _| panic!("Shutdown activated SDK"))
            .is_err()
    );
    drop(registry);
    drop(foreign);
    temporary.cleanup()?;
    Ok(())
}

#[test]
fn acknowledged_close_waits_for_normal_exit_before_releasing_the_owner()
-> Result<(), Box<dyn std::error::Error>> {
    let temporary = common::TempDirectory::new("browser-close-exit")?;
    let root = temporary.path();
    let registry = Registry::new(root.into(), "fixture-host".into(), None)?;
    let release = root.join("release");
    let completed = root.join("completed");
    let ack = root.join("ack");
    let mut command = fixture::command(
        root,
        "rpc",
        json!({"ack":ack,"release":release,"completed":completed}),
    )?;
    let adapter = Adapter::spawn(
        root,
        "a",
        "fixture-host",
        &mut command,
        Duration::from_secs(5),
    )?;
    registry.retain_browser("a", adapter)?;
    let stopping = std::thread::scope(|scope| -> Result<(), Box<dyn std::error::Error>> {
        let stop = scope.spawn(|| registry.stop("a", Duration::from_secs(5)));
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while !ack.exists() {
            if std::time::Instant::now() >= deadline {
                return Err("Close acknowledgement missing".into());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        std::fs::write(&release, b"release")?;
        assert!(stop.join().map_err(|_| "Stop thread failed")??);
        Ok(())
    });
    stopping?;
    assert_eq!(std::fs::read_to_string(completed)?, "finished");
    assert!(matches!(claims::read(root, "a"), claims::Claim::Absent));
    assert!(!registry.owns("a")?);
    drop(registry);
    temporary.cleanup()?;
    Ok(())
}

#[test]
fn fixed_adapter_maps_packaged_camoufox_enum_and_geoip_only_at_sdk_boundary()
-> Result<(), Box<dyn std::error::Error>> {
    let temporary = common::TempDirectory::new("adapter-package-enum")?;
    let root = temporary.path();
    let resource = root.join("camoufox");
    std::fs::create_dir_all(resource.join("fonts"))?;
    std::fs::write(
        resource.join("fonts/fixture.ttf"),
        b"mock font resource; vendor transport does not render",
    )?;
    std::fs::write(resource.join("properties.json"), b"[]")?;
    let binary = resource.join(if cfg!(windows) {
        "camoufox.exe"
    } else {
        "camoufox"
    });
    std::fs::write(
        &binary,
        b"selected mock browser; never executed by vendor transport",
    )?;
    for os in ["linux", "macos", "windows"] {
        let folder = resource.join("fontconfig").join(os);
        std::fs::create_dir_all(&folder)?;
        std::fs::write(
            folder.join("fonts.conf"),
            b"<fontconfig><dir prefix=\"cwd\">fonts</dir></fontconfig>",
        )?;
    }
    let geoip = root.join("geoip");
    let mut command = fixture::worker(root, "camoufox", "normal")?;
    command.env("NUMERA_ADAPTER_GEOIP_DIR", &geoip);
    let mut sdk = Adapter::spawn(
        root,
        "a",
        "fixture-host",
        &mut command,
        Duration::from_secs(5),
    )?;
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let options = json!({"user_data_dir":root.join("user-data/a"),"executable_path":binary,"headless":true,"exclude_addons":["UBO"],"ff_version":"152"});
        sdk.open(
            "camoufox",
            options.as_object().cloned().ok_or("Options missing")?,
            vec![],
            Duration::from_secs(15),
        )?;
        let requests = fixture::requests(root)?;
        let launched = requests
            .iter()
            .rev()
            .find(|r| r["method"] == "launchPersistentContext")
            .ok_or("Camoufox launch missing")?;
        assert_eq!(launched["guid"], "firefox");
        let env = launched["params"]["env"]
            .as_array()
            .ok_or("Camoufox launch environment missing")?;
        let config_text = env
            .iter()
            .filter(|e| {
                e["name"]
                    .as_str()
                    .is_some_and(|n| n.starts_with("CAMOU_CONFIG_"))
            })
            .map(|e| e["value"].as_str().ok_or("Config chunk not text"))
            .collect::<Result<Vec<_>, _>>()?
            .join("");
        let config: Value = serde_json::from_str(&config_text)?;
        assert!(
            config.get("addons").is_none(),
            "UBO exclusion token was not consumed by native SDK boundary"
        );
        assert!(
            config["navigator.userAgent"]
                .as_str()
                .is_some_and(|ua| ua.contains("Firefox/152.")),
            "Packaged major version was lost"
        );
        assert!(
            env.iter()
                .any(|e| e["name"] == "NUMERA_ADAPTER_GEOIP_DIR" && e["value"] == json!(geoip))
        );
        let paths = numera_core::browser::sdk::camoufox_geo::resource_paths(&geoip);
        assert_eq!(paths.root, geoip);
        assert_eq!(paths.databases, geoip.join("mmdb"));
        assert_eq!(paths.config, geoip.join("config.yml"));
        assert_eq!(
            sdk.call("close", Map::new(), Duration::from_secs(5))?["closing"],
            true
        );
        Ok(())
    })();
    sdk.finish(Duration::from_secs(5))?;
    result.map_err(|e| format!("{e}\n{}", adapter_logs(root).unwrap_or_default()))?;
    drop(sdk);
    assert!(matches!(claims::read(root, "a"), claims::Claim::Absent));
    temporary.cleanup()?;
    Ok(())
}

#[path = "browser_adapter_protocol/framing_and_probes.rs"]
mod framing_and_probes;

#[test]
fn fixed_adapter_probe_calls_preserve_sdk_args_and_refuse_invalid_deadlines()
-> Result<(), Box<dyn std::error::Error>> {
    framing_and_probes::fixed_adapter_probe_calls_preserve_sdk_args_and_refuse_invalid_deadlines()
}

#[test]
fn fixed_input_preserves_empty_partial_coalesced_and_bounded_frames()
-> Result<(), Box<dyn std::error::Error>> {
    framing_and_probes::fixed_input_preserves_empty_partial_coalesced_and_bounded_frames()
}

#[test]
fn native_transport_refuses_wrong_envelope_partial_frame_and_unresponsive_writer()
-> Result<(), Box<dyn std::error::Error>> {
    framing_and_probes::native_transport_refuses_wrong_envelope_partial_frame_and_unresponsive_writer()
}
