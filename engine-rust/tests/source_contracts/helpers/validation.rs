use super::super::*;
use super::transactions::damaged;

pub(super) fn refused_field(door: &str, field: &str, value: Value) {
    let tmp = common::TempDirectory::new("contract-refusal").expect("root");
    let root = tmp.path();
    let mut patch = json!({});
    patch[field] = value;
    let mut method = "POST";
    let mut uri = "/api/profiles".to_owned();
    let body = match door {
        "create" => {
            let mut p = json!({"name":"poisoned"});
            p.as_object_mut()
                .expect("object")
                .extend(patch.as_object().expect("patch").clone());
            p
        }
        "update" => {
            let p = made(root, json!({"name":"clean"}));
            method = "PUT";
            uri = format!("/api/profiles/{}", p["id"].as_str().expect("ID"));
            patch
        }
        "batch" => {
            uri = "/api/profiles/batch".into();
            let mut bad = json!({"name":"second"});
            bad.as_object_mut()
                .expect("object")
                .extend(patch.as_object().expect("patch").clone());
            let mut b = json!({"profiles":[{"name":"first"},{},{"name":"third"}]});
            b["profiles"][1] = bad;
            b
        }
        "bulk" => {
            uri = "/api/profiles/bulk".into();
            let ids = ["a", "b", "c"].map(|name| made(root, json!({"name":name}))["id"].clone());
            let mut b = json!({"ids":ids});
            b["patch"] = patch;
            b
        }
        _ => panic!("unknown door"),
    };
    let before = snapshot(root);
    let (s, v) = http(root, method, &uri, body);
    assert_refused(s, &v, field);
    assert_eq!(snapshot(root), before, "refusal changed payload bytes");
}
pub(super) fn refused_record(path: &str, value: Value, fragment: &str) {
    let tmp = common::TempDirectory::new("contract-record").expect("root");
    let mut p = record();
    let parts = path.split('.').collect::<Vec<_>>();
    if parts.len() == 2 {
        p[parts[0]][parts[1]] = value;
    } else {
        p[path] = value;
    }
    let before = p.clone();
    let errors = problems(&p, Some(write_contract::ENGINE_RECORD));
    assert!(
        errors
            .iter()
            .any(|e| e.contains(path) && e.contains(fragment)),
        "{path} should contain {fragment}: {errors:?}"
    );
    assert_eq!(p, before, "validation mutated input");
    let before = snapshot(tmp.path());
    if let Ok(model) = Profile::from_record(&p) {
        let modeled = serde_json::to_value(&model).expect("modeled record");
        let retained = if parts.len() == 2 {
            modeled[parts[0]][parts[1]] == p[parts[0]][parts[1]]
        } else {
            modeled[path] == p[path]
        };
        if retained {
            let error = repo(tmp.path())
                .save(model, 1001.0)
                .err()
                .expect("invalid engine object");
            assert!(
                error.to_string().contains(path) && error.to_string().contains(fragment),
                "{error}"
            );
            assert_eq!(snapshot(tmp.path()), before);
        }
    }
    assert!(
        import_file(tmp.path(), p).is_err(),
        "raw invalid complete record was written"
    );
    assert_eq!(snapshot(tmp.path()), before);
}
pub(super) fn accepted_record(path: &str, value: Value) {
    let tmp = common::TempDirectory::new("contract-record-control").expect("root");
    let mut p = record();
    p["fingerprint"][path] = value.clone();
    assert!(problems(&p, None).is_empty(), "valid control refused");
    let p = Profile::from_record(&p).expect("model legitimate edge");
    let id = p.id.clone();
    repo(tmp.path()).save(p, 1001.0).expect("save edge");
    let actual = read(tmp.path(), "profiles", &id);
    assert_eq!(actual["fingerprint"][path], value);
}
pub(super) fn vendor_refused(value: Value, field: &str, index: Option<usize>) {
    let tmp = common::TempDirectory::new("contract-vendor").expect("root");
    let rows = if index.is_some() {
        let mut r = json!([{"name":"first"},{"name":"second"},{},{"name":"fourth"}]);
        r[2] = value;
        r
    } else {
        Value::Array(vec![value])
    };
    let before = snapshot(tmp.path());
    let (s, v) = http(tmp.path(), "POST", "/api/profiles/import", importing(rows));
    assert_refused(s, &v, field);
    if let Some(index) = index {
        assert!(v.to_string().contains(&format!("profiles[{index}]")), "{v}");
    }
    assert_eq!(snapshot(tmp.path()), before);
}
pub(super) fn vendor_alias(value: Value, field: &str, want: Value) {
    let tmp = common::TempDirectory::new("contract-vendor-alias").expect("root");
    let (s, v) = http(
        tmp.path(),
        "POST",
        "/api/profiles/import",
        importing(Value::Array(vec![value])),
    );
    assert_eq!(s, 200, "{v}");
    valid_twin(tmp.path());
    let id = ids(tmp.path(), "dashboard")
        .into_iter()
        .next()
        .expect("imported ID");
    let got = read(tmp.path(), "dashboard", &id);
    assert_eq!(got[field], want);
}
pub(super) fn cli_refused(value: Value, fragment: &str) {
    let tmp = common::TempDirectory::new("contract-cli-refused").expect("root");
    let before = snapshot(tmp.path());
    let out = cli_import(tmp.path(), value);
    assert_eq!(out.exit, 1, "{}", out.payload);
    assert!(
        out.payload.to_string().contains(fragment),
        "{}",
        out.payload
    );
    assert_eq!(snapshot(tmp.path()), before);
}
pub(super) fn good_vendor() {
    let tmp = common::TempDirectory::new("contract-cli-good").expect("root");
    let out = cli_import(
        tmp.path(),
        json!([{"name":"from-gologin","os":"win","userAgent":"Mozilla/5.0","resolution":"1920x1080"}]),
    );
    assert_eq!(out.exit, 0, "{}", out.payload);
    assert_eq!(
        repo(tmp.path())
            .list(1001.0)
            .expect("list")
            .iter()
            .map(|p| p.name.clone())
            .collect::<Vec<_>>(),
        [json!("from-gologin")]
    );
    valid_twin(tmp.path());
}
pub(super) fn proxy_intent() {
    let px = Proxy::from_record(
        &json!({"server":"http://h:1","username":"u","password":"stored","country":"DE"}),
        true,
    )
    .expect("stored proxy");
    assert_eq!(px.password_intent(), "preserve");
    let mut p = profile("p");
    p.proxy = Some(px);
    assert!(
        write_contract::profile_problems(Input::Profile(&p), "profile", None)
            .expect("validate")
            .is_empty()
    );
    assert_eq!(
        p.proxy.as_ref().expect("proxy").password_intent(),
        "preserve"
    );
}
pub(super) fn ordinary_proxy() {
    let tmp = common::TempDirectory::new("contract-proxy").expect("root");
    let mut p = profile("proxy");
    p.proxy = Some(
        Proxy::from_record(
            &json!({"server":"socks5://h:1080","username":"u","password":"p","country":"NL"}),
            false,
        )
        .expect("proxy"),
    );
    let p = repo(tmp.path()).save(p, 1001.0).expect("save proxy");
    assert_eq!(p.proxy.expect("proxy").server, "socks5://h:1080");
    assert_eq!(
        repo(tmp.path()).list(1001.0).expect("list")[0]
            .proxy
            .as_ref()
            .expect("proxy")
            .username
            .as_deref(),
        Some("u")
    );
}
pub(super) fn legacy(root: &Path) {
    fs::create_dir_all(root.join("dashboard")).expect("dashboard");
    for (id, extra) in [
        ("nameless", json!({})),
        ("numeric", json!({"name":123})),
        ("nulled", json!({"name":null})),
    ] {
        let mut rec = json!({"id":id,"_rev":1});
        rec.as_object_mut()
            .expect("record")
            .extend(extra.as_object().expect("extra").clone());
        fs::write(
            root.join("dashboard").join(format!("{id}.json")),
            encode(&rec),
        )
        .expect("legacy bytes");
    }
}
pub(super) fn assert_listing_preserves_original_files(
    root: &Path,
    before: &BTreeMap<PathBuf, Vec<u8>>,
    reconciles: bool,
) {
    let mut after = snapshot(root);
    // The source engine's union listing materializes dashboard-only rows.
    // Read repair must preserve every existing byte; an allowed engine twin
    // is a distinct source behavior, not a rewrite of the damaged evidence.
    let mut twins = BTreeSet::new();
    if reconciles {
        for path in before
            .keys()
            .filter(|path| path.parent() == Some(Path::new("dashboard")))
        {
            let twin = Path::new("profiles").join(path.file_name().expect("dashboard filename"));
            if !before.contains_key(&twin) {
                twins.insert(twin);
            }
        }
    }
    for twin in twins {
        let bytes = after
            .remove(&twin)
            .expect("source union listing created its engine twin");
        let profile =
            Profile::from_record(&serde_json::from_slice::<Value>(&bytes).expect("engine JSON"))
                .expect("readable engine twin");
        assert_eq!(
            twin.file_stem().and_then(|name| name.to_str()),
            Some(profile.id.as_str())
        );
    }
    assert_eq!(
        &after, before,
        "listing changed preexisting bytes or created an unexpected file"
    );
}
pub(super) fn legacy_view(route: &str) {
    let tmp = common::TempDirectory::new("contract-legacy").expect("root");
    legacy(tmp.path());
    made(tmp.path(), json!({"name":"healthy"}));
    let before = snapshot(tmp.path());
    let (s, body) = http(tmp.path(), "GET", route, Value::Null);
    assert_eq!(s, 200, "{body}");
    let rows = if route.ends_with("health") {
        body["profiles"].as_array()
    } else if route.ends_with("collisions") {
        assert_eq!(body["total"], 4);
        None
    } else {
        body.as_array()
    };
    if let Some(rows) = rows {
        assert_eq!(rows.len(), 4);
        for row in rows {
            assert!(row["name"].is_string(), "{row}");
            if row["id"] == "numeric" {
                assert_eq!(row["name"], "123");
            }
        }
    }
    assert_listing_preserves_original_files(tmp.path(), &before, route == "/api/profiles");
}
pub(super) fn revision(stale: bool) {
    let tmp = common::TempDirectory::new("contract-revision").expect("root");
    let original = made(tmp.path(), json!({"name":"a"}));
    let (s, mut fresh) = put(tmp.path(), &original["id"], json!({"notes":"fresh"}));
    assert_eq!(s, 200, "{fresh}");
    let mut update = if stale {
        original.clone()
    } else {
        fresh.clone()
    };
    update["name"] = "renamed".into();
    let (s, v) = put(tmp.path(), &original["id"], update);
    if stale {
        assert_eq!(s, 409, "{v}");
        assert_eq!(v["kind"], "StaleProfile");
        fresh = read(
            tmp.path(),
            "dashboard",
            original["id"].as_str().expect("id"),
        );
        assert_eq!(fresh["notes"], "fresh");
    } else {
        assert_eq!(s, 200, "{v}");
        assert_eq!(v["name"], "renamed");
        assert_eq!(v["notes"], "fresh");
    }
}
pub(super) fn patch_fields() {
    let tmp = common::TempDirectory::new("contract-patches").expect("root");
    let p = made(tmp.path(), json!({"name":"p","notes":"keep"}));
    assert_eq!(put(tmp.path(), &p["id"], json!({"notes":"from-A"})).0, 200);
    assert_eq!(put(tmp.path(), &p["id"], json!({"tags":["from-B"]})).0, 200);
    let p = read(tmp.path(), "dashboard", p["id"].as_str().expect("ID"));
    assert_eq!(p["notes"], "from-A");
    assert_eq!(p["tags"], json!(["from-B"]));
    assert_eq!(p["_rev"], 3);
}
pub(super) fn password_edit(mode: &str) {
    let tmp = common::TempDirectory::new("contract-secret").expect("root");
    let p = made(
        tmp.path(),
        json!({"name":"p","proxy":{"type":"HTTP","host":"h","port":"1","user":"u","pass":"secret"}}),
    );
    let payload = match mode {
        "preserve" => json!({"notes":"unrelated"}),
        "clear" => json!({"proxy":{"type":"HTTP","host":"h","port":"1","pass":""}}),
        "replace" => json!({"proxy":{"type":"HTTP","host":"h","port":"1","pass":"new"}}),
        "remove" => json!({"proxy":null}),
        _ => panic!("secret mode"),
    };
    let (s, v) = put(tmp.path(), &p["id"], payload);
    assert_eq!(s, 200, "{v}");
    let (s, listed) = http(tmp.path(), "GET", "/api/profiles", Value::Null);
    assert_eq!(s, 200);
    if mode == "remove" {
        assert!(listed[0]["proxy"].is_null());
    } else {
        assert_eq!(
            listed[0]["proxy"]["pass"],
            match mode {
                "preserve" => "secret",
                "clear" => "",
                "replace" => "new",
                _ => panic!("mode"),
            }
        );
    }
}
pub(super) fn vendor_unreadable(value: Value) {
    let tmp = common::TempDirectory::new("contract-unreadable").expect("root");
    let (s, v) = http(
        tmp.path(),
        "POST",
        "/api/profiles/import",
        importing(Value::Array(vec![value])),
    );
    assert!(s < 500, "{v}");
    if s < 400 {
        assert!(
            v["results"][0]["issues"]
                .as_array()
                .is_some_and(|v| !v.is_empty()),
            "silent importer repair: {v}"
        );
        for id in ids(tmp.path(), "dashboard") {
            assert!(read(tmp.path(), "dashboard", &id)["tags"].is_array());
        }
    } else {
        assert!(ids(tmp.path(), "dashboard").is_empty());
        assert!(ids(tmp.path(), "profiles").is_empty());
    }
}
pub(super) fn corrupt(root: &Path) -> String {
    let p = made(root, json!({"name":"legacy"}));
    let id = p["id"].as_str().expect("ID").to_owned();
    let mut rec = read(root, "dashboard", &id);
    rec["fontList"] = json!(17);
    rec["tags"] = json!([{}, "work"]);
    rec["cores"] = number("Infinity");
    fs::write(
        root.join("dashboard").join(format!("{id}.json")),
        encode(&rec),
    )
    .expect("corrupt legacy bytes");
    id
}
pub(super) fn corrupt_view(route: &str) {
    let tmp = common::TempDirectory::new("contract-corrupt-view").expect("root");
    corrupt(tmp.path());
    made(tmp.path(), json!({"name":"innocent"}));
    let (s, v) = http(tmp.path(), "GET", route, Value::Null);
    assert!(s < 500, "{v}");
    let n = if route.ends_with("health") {
        v["profiles"].as_array().expect("health rows").len()
    } else if route.ends_with("collisions") {
        v["total"].as_u64().expect("total") as usize
    } else {
        v.as_array().expect("profiles").len()
    };
    assert_eq!(n, 2, "corrupt record was hidden");
}
pub(super) fn proxy_roundtrip(entry: Value) {
    let tmp = common::TempDirectory::new("contract-structured-proxy").expect("root");
    let (s, v) = http(
        tmp.path(),
        "POST",
        "/api/proxies",
        json!({"proxies":[entry.clone()]}),
    );
    assert_eq!(s, 200, "{v}");
    let (s, rows) = http(tmp.path(), "GET", "/api/proxies", Value::Null);
    assert_eq!(s, 200);
    let got = rows
        .as_array()
        .expect("proxies")
        .last()
        .expect("stored proxy");
    assert_eq!(got["host"], entry["host"]);
    let port = entry["port"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| entry["port"].to_string());
    assert_eq!(got["port"], port);
    assert_eq!(
        got["type"],
        entry.get("type").cloned().unwrap_or(json!("HTTP"))
    );
}
pub(super) fn conversion_failure(import: bool) {
    use numera_core::vault::testing::{Action, with_observer};
    let tmp = common::TempDirectory::new("contract-conversion-fault").expect("root");
    let before = snapshot(tmp.path());
    with_observer(
        |event| {
            if event.operation == "before-dashboard-conversion" {
                return Err(std::io::Error::other("unconvertible"));
            }
            Ok(Action::Continue)
        },
        || {
            if import {
                let (s, v) = http(
                    tmp.path(),
                    "POST",
                    "/api/profiles/import",
                    importing(
                        json!([{"name":"vendor-one","os":"Windows"},{"name":"vendor-two","os":"Windows"}]),
                    ),
                );
                assert!((400..500).contains(&s), "{v}");
            } else {
                assert!(
                    dash(tmp.path())
                        .save(
                            json!({"name":"odd"}),
                            serde_json::Map::new(),
                            None,
                            None,
                            1001.0
                        )
                        .is_err()
                );
            }
        },
    );
    assert_eq!(
        snapshot(tmp.path()),
        before,
        "failed conversion lost engine twin"
    );
}
pub(super) fn full_roundtrip() {
    let tmp = common::TempDirectory::new("contract-full").expect("root");
    let full = json!({"name":"full","folder":"Ads","os":"macOS","engine":"camoufox","browser":"Chrome","browserVersion":"131.0.0.0","userAgent":"Mozilla/5.0 (Macintosh)","screen":"2560x1440","cores":12,"memory":32,"webglVendor":"Apple","webglRenderer":"Apple M2","canvas":"Noise","webrtc":"Altered","audio":"Noise","fonts":"Masked","clientRects":"Noise","webglImage":"Noise","mediaDevices":"Masked","locale":"en-GB","timezone":"Europe/London","geo":"Prompt","mediaVideo":2,"mediaAudio":2,"mediaSpeakers":1,"fontList":"Arial\nHelvetica","osVersion":"14.0.0","deviceModel":"","maxTouchPoints":0,"devicePixelRatio":2.0,"seed":4242,"dnt":true,"proxy":{"type":"HTTP","host":"127.0.0.1","port":"8080","user":"u","pass":"p","country":"GB"},"notes":"hello","tags":["work","ads"],"startupUrls":"https://example.test/","extensions":"","launchArgs":"--mute-audio","bookmarks":"Home | https://example.test/","dns":"1.1.1.1","ipBased":["timezone"],"clearOnStart":["cookies"],"switchedOff":["googleServices"]});
    let got = made(tmp.path(), full.clone());
    for key in [
        "name",
        "folder",
        "os",
        "engine",
        "screen",
        "cores",
        "seed",
        "tags",
        "dns",
        "ipBased",
        "clearOnStart",
        "switchedOff",
    ] {
        assert_eq!(got[key], full[key], "field {key}");
    }
    valid_twin(tmp.path());
}
