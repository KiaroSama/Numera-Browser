use crate::*;

pub(super) fn a_dashboard_only_profile_is_listed() {
    let temp = temp();
    let root = temp.path();
    let p = saved(root, "alpha", 1);
    let id = &p.id;
    fs::remove_file(root.join(format!("profiles/{id}.json"))).expect("remove one twin");
    let listed = store(root).list(1001.0).expect("list");
    assert_eq!(
        listed.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
        [id.as_str()]
    );
    assert_eq!(listed[0].name, "alpha");
    assert!(root.join(format!("profiles/{id}.json")).is_file());
}

pub(super) fn an_engine_only_profile_is_still_listed() {
    let temp = temp();
    let root = temp.path();
    let p = saved(root, "alpha", 1);
    let id = &p.id;
    fs::remove_file(root.join(format!("dashboard/{id}.json"))).expect("remove one twin");
    let listed = store(root).list(1001.0).expect("list");
    assert_eq!(
        listed.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
        [id.as_str()]
    );
    assert_eq!(listed[0].name, "alpha");
    assert!(root.join(format!("profiles/{id}.json")).is_file());
}

pub(super) fn a_dashboard_only_profile_resolves_with_its_secret_readable() {
    let temp = temp();
    let root = temp.path();
    let p = secret_profile(root, "alpha", 1, Some("s3cret"));
    let id = &p.id;
    store(root).enable_vault("master").expect("vault");
    fs::remove_file(root.join(format!("profiles/{id}.json"))).expect("remove engine twin");
    let opened = ProfileRepo::new(root.to_owned(), Some("master".into()));
    for reference in [id.as_str(), "alpha"] {
        assert_eq!(
            opened
                .resolve(reference, 1001.0)
                .expect("resolve")
                .expect("profile")
                .proxy
                .expect("proxy")
                .to_record()["password"],
            "s3cret"
        );
    }
}

pub(super) fn a_name_disagreement_converges_on_the_dashboard() {
    let temp = temp();
    let root = temp.path();
    let p = saved(root, "alpha", 1);
    let id = &p.id;
    let mut d = raw(root, &format!("dashboard/{id}.json"));
    d["name"] = "beta".into();
    write(root, &format!("dashboard/{id}.json"), d);
    assert_eq!(
        store(root)
            .resolve(id, 1001.0)
            .expect("resolve")
            .expect("profile")
            .name,
        "beta"
    );
    assert_eq!(names(root), ["beta"]);
    assert_eq!(
        store(root)
            .resolve("beta", 1001.0)
            .expect("by name")
            .expect("profile")
            .name,
        "beta"
    );
    assert!(
        store(root)
            .resolve("alpha", 1001.0)
            .expect("old name")
            .is_none()
    );
    assert_eq!(raw(root, &format!("profiles/{id}.json"))["name"], "beta");
}

pub(super) fn a_shared_field_disagreement_converges_too() {
    let temp = temp();
    let root = temp.path();
    let p = saved(root, "alpha", 1);
    let id = &p.id;
    let mut d = raw(root, &format!("dashboard/{id}.json"));
    d["notes"] = "new".into();
    d["tags"] = json!(["y", "z"]);
    write(root, &format!("dashboard/{id}.json"), d);
    let got = store(root)
        .resolve(id, 1001.0)
        .expect("resolve")
        .expect("profile");
    assert_eq!(got.notes, "new");
    assert_eq!(got.tags, ["y", "z"]);
    assert_eq!(raw(root, &format!("profiles/{id}.json"))["notes"], "new");
}

pub(super) fn a_healthy_profile_is_never_rewritten_by_a_listing() {
    let temp = temp();
    let root = temp.path();
    let p = saved(root, "alpha", 1);
    let id = &p.id;
    let path = root.join(format!("profiles/{id}.json"));
    let before = fs::read(&path).expect("before");
    let stamp = fs::metadata(&path)
        .expect("metadata")
        .modified()
        .expect("mtime");
    store(root).list(1001.0).expect("list");
    store(root).resolve(id, 1001.0).expect("resolve");
    store(root).materialize(id, 1001.0).expect("materialize");
    assert_eq!(fs::read(&path).expect("after"), before);
    assert_eq!(
        fs::metadata(&path)
            .expect("metadata")
            .modified()
            .expect("mtime"),
        stamp
    );
    let record: Value = serde_json::from_slice(&before).expect("record");
    assert_ne!(
        record["fingerprint"]["viewport_width"], record["fingerprint"]["screen_width"],
        "fixture has viewport inset"
    );
}

pub(super) fn a_repair_does_not_reset_a_field_only_the_engine_models() {
    let temp = temp();
    let root = temp.path();
    let p = saved(root, "alpha", 1);
    let id = &p.id;
    let viewport =
        raw(root, &format!("profiles/{id}.json"))["fingerprint"]["viewport_width"].clone();
    let mut d = raw(root, &format!("dashboard/{id}.json"));
    d["name"] = "beta".into();
    write(root, &format!("dashboard/{id}.json"), d);
    store(root).resolve(id, 1001.0).expect("repair");
    let e = raw(root, &format!("profiles/{id}.json"));
    assert_eq!(e["name"], "beta");
    assert_eq!(e["fingerprint"]["viewport_width"], viewport);
}

pub(super) fn two_different_proxy_passwords_are_reported_not_resolved() {
    let temp = temp();
    let root = temp.path();
    let p = diverged(root, "alpha", 1);
    let id = &p.id;
    let error = store(root)
        .materialize(id, 1001.0)
        .err()
        .expect("divergence");
    assert!(matches!(
        error,
        numera_core::storage::repo::RepoError::Diverged(_)
    ));
    assert!(error.to_string().contains("different"));
    assert_eq!(
        store(root)
            .list(1001.0)
            .expect("still listable")
            .iter()
            .map(|p| p.id.as_str())
            .collect::<Vec<_>>(),
        [id.as_str()]
    );
    assert_eq!(
        raw(root, &format!("profiles/{id}.json"))["proxy"]["password"],
        "engine"
    );
    assert_eq!(
        store(root).divergence(id, 1001.0).expect("divergence"),
        ["proxy.password"]
    );
}

pub(super) fn a_locked_vault_keeps_both_ciphertexts_exactly() {
    let temp = temp();
    let root = temp.path();
    let p = secret_profile(root, "alpha", 1, Some("s3cret"));
    let id = &p.id;
    store(root).enable_vault("master").expect("vault");
    let before = pair(root, id);
    let mut d = before.1.clone();
    d["name"] = "beta".into();
    write(root, &format!("dashboard/{id}.json"), d);
    assert_eq!(
        store(root)
            .resolve(id, 1001.0)
            .expect("locked repair")
            .expect("profile")
            .name,
        "beta"
    );
    let after = pair(root, id);
    assert_eq!(after.0["proxy"]["password"], before.0["proxy"]["password"]);
    assert_eq!(after.1["proxy"]["pass"], before.1["proxy"]["pass"]);
    let mut edited = after.1.clone();
    edited["name"] = "HTTP locked repair".into();
    write(root, &format!("dashboard/{id}.json"), edited);
    let (status, rows) = http(root, "GET", "/api/profiles", Value::Null);
    assert_eq!(status, 200, "HTTP response status mismatch");
    assert_eq!(rows[0]["name"], "HTTP locked repair");
    let http_after = pair(root, id);
    assert_eq!(http_after.0["name"], "HTTP locked repair");
    assert_eq!(
        http_after.0["proxy"]["password"],
        before.0["proxy"]["password"]
    );
    assert_eq!(http_after.1["proxy"]["pass"], before.1["proxy"]["pass"]);
    assert_eq!(
        ProfileRepo::new(root.to_owned(), Some("master".into()))
            .get(id)
            .expect("get")
            .expect("profile")
            .proxy
            .expect("proxy")
            .to_record()["password"],
        "s3cret"
    );
}

pub(super) fn the_same_secret_encrypted_twice_is_not_a_divergence() {
    let temp = temp();
    let root = temp.path();
    let p = secret_profile(root, "alpha", 1, Some("s3cret"));
    let id = &p.id;
    store(root).enable_vault("master").expect("vault");
    let before = pair(root, id);
    let opened = ProfileRepo::new(root.to_owned(), Some("master".into()));
    let descriptor = opened.vault().expect("vault").expect("descriptor");
    let mut d = before.1;
    d["name"] = "beta".into();
    d["proxy"]["pass"] = numera_core::vault::encrypt(
        "master",
        descriptor["salt"].as_str().expect("salt"),
        "s3cret",
    )
    .expect("fresh encryption")
    .into();
    assert_ne!(d["proxy"]["pass"], before.0["proxy"]["password"]);
    write(root, &format!("dashboard/{id}.json"), d);
    assert_eq!(
        opened
            .resolve(id, 1001.0)
            .expect("repair")
            .expect("profile")
            .name,
        "beta"
    );
    assert_eq!(
        opened
            .get(id)
            .expect("get")
            .expect("profile")
            .proxy
            .expect("proxy")
            .to_record()["password"],
        "s3cret"
    );
    let (engine_before, mut dashboard_before) = pair(root, id);
    let dashboard_secret = dashboard_before["proxy"]["pass"].clone();
    dashboard_before["name"] = "HTTP unlocked repair".into();
    write(root, &format!("dashboard/{id}.json"), dashboard_before);
    let (status, rows) = http_password(
        root,
        "GET",
        "/api/profiles",
        Value::Null,
        Some("master".into()),
    );
    assert_eq!(status, 200, "HTTP response status mismatch");
    assert_eq!(rows[0]["name"], "HTTP unlocked repair");
    assert_eq!(rows[0]["proxy"]["pass"], "s3cret");
    let http_after = pair(root, id);
    assert_eq!(http_after.0["name"], "HTTP unlocked repair");
    assert_eq!(
        http_after.0["proxy"]["password"],
        engine_before["proxy"]["password"]
    );
    assert_eq!(http_after.1["proxy"]["pass"], dashboard_secret);
}

pub(super) fn the_api_listing_shows_the_reconciled_profile() {
    let temp = temp();
    let root = temp.path();
    let p = saved(root, "alpha", 1);
    let id = &p.id;
    let mut d = raw(root, &format!("dashboard/{id}.json"));
    d["name"] = "beta".into();
    write(root, &format!("dashboard/{id}.json"), d);
    let (status, rows) = http(root, "GET", "/api/profiles", Value::Null);
    assert_eq!(status, 200, "HTTP response status mismatch");
    assert_eq!(
        rows.as_array()
            .expect("rows")
            .iter()
            .map(|p| p["name"].as_str().expect("name"))
            .collect::<Vec<_>>(),
        ["beta"]
    );
    assert_eq!(raw(root, &format!("profiles/{id}.json"))["name"], "beta");
}

pub(super) fn a_direct_launch_is_refused_before_the_browser_starts() {
    let temp = temp();
    let root = temp.path();
    let p = diverged(root, "alpha", 1);
    let id = &p.id;
    let registry =
        Registry::new(root.to_owned(), "source-storage-host".into(), None).expect("registry");
    let error = registry
        .open_browser(id, "alpha", |_, _| {
            panic!("unresolved credential reached browser activation")
        })
        .expect_err("launch refused");
    assert_eq!(error.kind, "diverged");
    assert_eq!(
        numera_core::ownership::claims::state(
            &numera_core::ownership::claims::read(root, id),
            "source-storage-host"
        ),
        numera_core::ownership::claims::State::Free
    );
    assert!(!registry.running(id).expect("running"));
}

pub(super) fn the_refusal_leaves_no_claim_behind() {
    let temp = temp();
    let root = temp.path();
    let p = diverged(root, "alpha", 1);
    let id = &p.id;
    let registry =
        Registry::new(root.to_owned(), "source-storage-host".into(), None).expect("registry");
    let error = registry
        .open_browser(id, "alpha", |_, _| {
            panic!("unresolved credential reached browser activation")
        })
        .expect_err("launch refused");
    assert_eq!(error.kind, "diverged");
    assert_eq!(
        numera_core::ownership::claims::state(
            &numera_core::ownership::claims::read(root, id),
            "source-storage-host"
        ),
        numera_core::ownership::claims::State::Free
    );
    assert!(!registry.running(id).expect("running"));
}

pub(super) fn an_ordinary_edit_cannot_settle_the_conflict() {
    let temp = temp();
    let root = temp.path();
    let p = diverged(root, "alpha", 1);
    let id = &p.id;
    let before = pair(root, id);
    assert!(matches!(
        store(root).edit(
            id,
            |p| {
                p.notes = "an unrelated note".into();
                Ok(None)
            },
            1001.0
        ),
        Err(numera_core::storage::repo::RepoError::Diverged(_))
    ));
    assert_eq!(pair(root, id), before);
    assert_eq!(
        store(root).get(id).expect("get").expect("profile").notes,
        ""
    );
}

pub(super) fn a_dashboard_edit_cannot_settle_it_either() {
    let temp = temp();
    let root = temp.path();
    let p = diverged(root, "alpha", 1);
    let id = &p.id;
    let (status, _body) = http(
        root,
        "PUT",
        &format!("/api/profiles/{id}"),
        json!({"notes":"hello"}),
    );
    assert_eq!(status, 409, "HTTP response status mismatch");
    assert_secrets(root, id, "engine", "dashboard");
    assert_eq!(
        store(root).get(id).expect("get").expect("profile").notes,
        ""
    );
}

pub(super) fn replacing_the_password_resolves_it() {
    let temp = temp();
    let root = temp.path();
    let p = diverged(root, "alpha", 1);
    let id = &p.id;
    store(root)
        .edit(
            id,
            |p| {
                p.proxy
                    .as_mut()
                    .expect("proxy")
                    .set_password(Some("chosen".into()));
                Ok(None)
            },
            1001.0,
        )
        .expect("explicit resolution");
    assert_secrets(root, id, "chosen", "chosen");
    assert!(
        store(root)
            .divergence(id, 1001.0)
            .expect("settled")
            .is_empty()
    );
}

pub(super) fn removing_the_proxy_resolves_it_too() {
    let temp = temp();
    let root = temp.path();
    let p = diverged(root, "alpha", 1);
    let id = &p.id;
    store(root)
        .edit(
            id,
            |p| {
                p.proxy = None;
                Ok(None)
            },
            1001.0,
        )
        .expect("explicit resolution");
    let (a, b) = pair(root, id);
    assert!(a["proxy"].is_null());
    assert!(b["proxy"].is_null() || b["proxy"] == json!({}));
    assert!(
        store(root)
            .divergence(id, 1001.0)
            .expect("settled")
            .is_empty()
    );
}

pub(super) fn a_name_lookup_never_answers_with_a_different_name() {
    let temp = temp();
    let root = temp.path();
    let p = diverged(root, "alpha", 1);
    let id = &p.id;
    let mut d = raw(root, &format!("dashboard/{id}.json"));
    d["name"] = "beta".into();
    write(root, &format!("dashboard/{id}.json"), d);
    assert!(matches!(
        store(root).resolve("beta", 1001.0),
        Err(numera_core::storage::repo::RepoError::Diverged(_))
    ));
    assert_eq!(
        store(root)
            .resolve(id, 1001.0)
            .expect("ID read")
            .expect("profile")
            .name,
        "alpha"
    );
}
