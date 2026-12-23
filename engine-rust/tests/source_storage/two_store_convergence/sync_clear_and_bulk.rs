use crate::*;

pub(super) fn an_engine_only_profile_gets_its_twin() {
    let temp = temp();
    let root = temp.path();
    let mut p = profile("alpha", 1);
    p.notes = "kept".into();
    p.tags = vec!["t".into()];
    let p = store(root).save(p, 1000.0).expect("save");
    let id = &p.id;
    let engine = raw(root, &format!("profiles/{id}.json"));
    fs::remove_file(root.join(format!("dashboard/{id}.json"))).expect("remove twin");
    assert_eq!(
        store(root)
            .list(1001.0)
            .expect("adopt")
            .iter()
            .map(|p| p.id.as_str())
            .collect::<Vec<_>>(),
        [id.as_str()]
    );
    let d = raw(root, &format!("dashboard/{id}.json"));
    assert_eq!(d["id"], id.as_str());
    assert_eq!(d["name"], "alpha");
    assert_eq!(d["notes"], "kept");
    assert_eq!(d["tags"], json!(["t"]));
    assert_eq!(raw(root, &format!("profiles/{id}.json")), engine);
    assert!(
        store(root)
            .divergence(id, 1001.0)
            .expect("settled")
            .is_empty()
    );
}

pub(super) fn adopting_an_engine_record_keeps_its_secret_encrypted() {
    let temp = temp();
    let root = temp.path();
    let p = secret_profile(root, "alpha", 1, Some("s3cret"));
    let id = &p.id;
    store(root).enable_vault("master").expect("vault");
    let before = pair(root, id);
    fs::remove_file(root.join(format!("dashboard/{id}.json"))).expect("remove dashboard");
    store(root).list(1001.0).expect("adopt");
    assert_eq!(
        raw(root, &format!("dashboard/{id}.json"))["proxy"]["pass"],
        before.0["proxy"]["password"]
    );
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

pub(super) fn resolving_an_engine_only_profile_repairs_it_too() {
    let temp = temp();
    let root = temp.path();
    let p = saved(root, "alpha", 1);
    let id = &p.id;
    fs::remove_file(root.join(format!("dashboard/{id}.json"))).expect("remove twin");
    assert_eq!(
        store(root)
            .resolve("alpha", 1001.0)
            .expect("resolve")
            .expect("profile")
            .id,
        *id
    );
    assert!(root.join(format!("dashboard/{id}.json")).is_file());
}

pub(super) fn a_secret_the_dashboard_has_lost_is_not_erased_by_an_unrelated_edit() {
    let temp = temp();
    let root = temp.path();
    let p = one_sided(root, Some("working-secret"), "");
    let id = &p.id;
    let before = pair(root, id);
    assert!(matches!(
        store(root).edit(
            id,
            |p| {
                p.notes = "unrelated".into();
                Ok(None)
            },
            1001.0
        ),
        Err(numera_core::storage::repo::RepoError::Diverged(_))
    ));
    assert_eq!(pair(root, id), before);
}

pub(super) fn a_secret_only_the_dashboard_has_is_propagated_not_refused() {
    let temp = temp();
    let root = temp.path();
    let p = one_sided(root, None, "working-secret");
    let id = &p.id;
    let before = pair(root, id);
    edit_note(root, id, "unrelated");
    assert_secrets(root, id, "working-secret", "working-secret");
    assert_eq!(
        store(root).get(id).expect("get").expect("profile").notes,
        "unrelated"
    );
    assert_ne!(pair(root, id), before);
}

pub(super) fn a_dashboard_edit_cannot_settle_a_one_sided_secret_either() {
    let temp = temp();
    let root = temp.path();
    let p = one_sided(root, Some("working-secret"), "");
    let id = &p.id;
    let before = pair(root, id);
    let (status, _body) = http(
        root,
        "PUT",
        &format!("/api/profiles/{id}"),
        json!({"notes":"hello"}),
    );
    assert_eq!(status, 409, "HTTP response status mismatch");
    assert_eq!(pair(root, id), before);
    assert_eq!(
        store(root).get(id).expect("get").expect("profile").notes,
        ""
    );
}

pub(super) fn a_locked_edit_leaves_each_ciphertext_exactly_as_it_found_it() {
    let temp = temp();
    let root = temp.path();
    let p = secret_profile(root, "alpha", 1, Some("s3cret"));
    let id = &p.id;
    store(root).enable_vault("master").expect("vault");
    let descriptor = store(root).vault().expect("vault").expect("descriptor");
    let mut d = raw(root, &format!("dashboard/{id}.json"));
    d["proxy"]["pass"] = numera_core::vault::encrypt(
        "master",
        descriptor["salt"].as_str().expect("salt"),
        "second",
    )
    .expect("second secret")
    .into();
    write(root, &format!("dashboard/{id}.json"), d);
    let before = pair(root, id);
    edit_note(root, id, "while locked");
    let after = pair(root, id);
    assert_eq!(after.0["proxy"]["password"], before.0["proxy"]["password"]);
    assert_eq!(after.1["proxy"]["pass"], before.1["proxy"]["pass"]);
    let opened = ProfileRepo::new(root.to_owned(), Some("master".into()));
    assert_eq!(
        opened.divergence(id, 1001.0).expect("divergence"),
        ["proxy.password"]
    );
    assert!(matches!(
        opened.edit(
            id,
            |p| {
                p.notes = "now".into();
                Ok(None)
            },
            1002.0
        ),
        Err(numera_core::storage::repo::RepoError::Diverged(_))
    ));
}

pub(super) fn a_password_can_be_cleared_while_the_proxy_stays() {
    let temp = temp();
    let root = temp.path();
    let p = secret_profile(root, "alpha", 1, Some("s3cret"));
    let id = &p.id;
    store(root)
        .edit(
            id,
            |p| {
                p.proxy
                    .as_mut()
                    .expect("proxy")
                    .set_password(Some(String::new()));
                Ok(None)
            },
            1001.0,
        )
        .expect("clear");
    let (e, d) = pair(root, id);
    assert!(e["proxy"]["password"].as_str().is_none_or(str::is_empty));
    assert!(d["proxy"]["pass"].as_str().is_none_or(str::is_empty));
    assert_eq!(e["proxy"]["server"], "http://1.2.3.4:8080");
    assert_eq!(e["proxy"]["username"], "u");
}

pub(super) fn an_explicit_clear_resolves_a_real_conflict() {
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
                    .set_password(Some(String::new()));
                Ok(None)
            },
            1001.0,
        )
        .expect("explicit resolution");
    let (a, b) = pair(root, id);
    assert!(a["proxy"]["password"].as_str().is_none_or(str::is_empty));
    assert!(b["proxy"]["pass"].as_str().is_none_or(str::is_empty));
    assert!(
        store(root)
            .divergence(id, 1001.0)
            .expect("settled")
            .is_empty()
    );
}

pub(super) fn clearing_a_password_needs_an_unlocked_vault() {
    let temp = temp();
    let root = temp.path();
    let p = secret_profile(root, "alpha", 1, Some("s3cret"));
    let id = &p.id;
    store(root).enable_vault("master").expect("vault");
    let before = raw(root, &format!("profiles/{id}.json"))["proxy"]["password"].clone();
    assert!(matches!(
        store(root).edit(
            id,
            |p| {
                p.proxy
                    .as_mut()
                    .expect("proxy")
                    .set_password(Some(String::new()));
                Ok(None)
            },
            1001.0
        ),
        Err(numera_core::storage::repo::RepoError::VaultLocked(_))
    ));
    assert_eq!(
        raw(root, &format!("profiles/{id}.json"))["proxy"]["password"],
        before
    );
    ProfileRepo::new(root.to_owned(), Some("master".into()))
        .edit(
            id,
            |p| {
                p.proxy
                    .as_mut()
                    .expect("proxy")
                    .set_password(Some(String::new()));
                Ok(None)
            },
            1002.0,
        )
        .expect("unlocked clear");
    assert!(
        raw(root, &format!("profiles/{id}.json"))["proxy"]["password"]
            .as_str()
            .is_none_or(str::is_empty)
    );
}

pub(super) fn the_api_answers_a_divergence_with_409() {
    let temp = temp();
    let root = temp.path();
    let p = diverged(root, "alpha", 1);
    let id = &p.id;
    for (method, uri, body) in [
        ("PUT", format!("/api/profiles/{id}"), json!({"notes":"x"})),
        (
            "POST",
            "/api/profiles/bulk".into(),
            json!({"ids":[id],"patch":{"notes":"x"}}),
        ),
    ] {
        let (status, answer) = http(root, method, &uri, body);
        assert_eq!(status, 409, "HTTP response status mismatch");
        assert!(
            answer["detail"]
                .as_str()
                .expect("detail")
                .contains("proxy password")
        );
    }
    assert_secrets(root, id, "engine", "dashboard");
    assert_eq!(
        store(root).get(id).expect("get").expect("profile").notes,
        ""
    );
}

pub(super) fn the_api_answers_a_locked_clear_with_423() {
    let temp = temp();
    let root = temp.path();
    let p = secret_profile(root, "alpha", 1, Some("s3cret"));
    let id = &p.id;
    store(root).enable_vault("master").expect("vault");
    let before = pair(root, id);
    let (status, _body) = http(
        root,
        "PUT",
        &format!("/api/profiles/{id}"),
        json!({"proxy":{"type":"HTTP","host":"1.2.3.4","port":"8080","user":"u","pass":""}}),
    );
    assert_eq!(status, 423, "HTTP response status mismatch");
    assert_eq!(pair(root, id), before);
}

pub(super) fn a_bulk_edit_cannot_settle_a_conflict_and_stays_atomic() {
    let temp = temp();
    let root = temp.path();
    let healthy = saved(root, "healthy", 3);
    let p = diverged(root, "alpha", 1);
    let (status, _body) = http(
        root,
        "POST",
        "/api/profiles/bulk",
        json!({"ids":[healthy.id,p.id],"patch":{"tags":["t"]}}),
    );
    assert_eq!(status, 409, "HTTP response status mismatch");
    assert!(
        store(root)
            .get(&healthy.id)
            .expect("get healthy")
            .expect("healthy")
            .tags
            .is_empty()
    );
    assert_secrets(root, &p.id, "engine", "dashboard");
}

pub(super) fn a_locked_bulk_edit_leaves_each_ciphertext_alone() {
    let temp = temp();
    let root = temp.path();
    let p = secret_profile(root, "alpha", 1, Some("s3cret"));
    let id = &p.id;
    store(root).enable_vault("master").expect("vault");
    let descriptor = store(root).vault().expect("vault").expect("descriptor");
    let mut d = raw(root, &format!("dashboard/{id}.json"));
    d["proxy"]["pass"] = numera_core::vault::encrypt(
        "master",
        descriptor["salt"].as_str().expect("salt"),
        "second",
    )
    .expect("second secret")
    .into();
    write(root, &format!("dashboard/{id}.json"), d);
    let before = pair(root, id);
    let (status, _body) = http(
        root,
        "POST",
        "/api/profiles/bulk",
        json!({"ids":[id],"patch":{"notes":"bulk"}}),
    );
    assert_eq!(status, 200, "HTTP response status mismatch");
    let after = pair(root, id);
    assert_eq!(after.0["proxy"]["password"], before.0["proxy"]["password"]);
    assert_eq!(after.1["proxy"]["pass"], before.1["proxy"]["pass"]);
    assert_eq!(
        store(root).get(id).expect("get").expect("profile").notes,
        "bulk"
    );
}

pub(super) fn a_bulk_edit_cannot_erase_a_one_sided_secret_either() {
    let temp = temp();
    let root = temp.path();
    let p = one_sided(root, Some("working-secret"), "");
    let id = &p.id;
    let before = pair(root, id);
    let (status, _body) = http(
        root,
        "POST",
        "/api/profiles/bulk",
        json!({"ids":[id],"patch":{"notes":"bulk"}}),
    );
    assert_eq!(status, 409, "HTTP response status mismatch");
    assert_eq!(pair(root, id), before);
    assert_eq!(
        store(root).get(id).expect("get").expect("profile").notes,
        ""
    );
}

pub(super) fn a_healthy_bulk_edit_still_works() {
    let temp = temp();
    let root = temp.path();
    let a = saved(root, "a", 1);
    let b = saved(root, "b", 2);
    let (status, _body) = http(
        root,
        "POST",
        "/api/profiles/bulk",
        json!({"ids":[a.id,b.id],"patch":{"tags":["ok"]}}),
    );
    assert_eq!(status, 200, "HTTP response status mismatch");
    for id in [&a.id, &b.id] {
        assert_eq!(
            store(root).get(id).expect("get").expect("profile").tags,
            ["ok"]
        );
    }
}

pub(super) fn either_side_of_a_conflict_can_be_chosen_explicitly() {
    let temp = temp();
    let root = temp.path();
    for (i, chosen) in ["engine", "dashboard"].into_iter().enumerate() {
        let p = diverged(root, &format!("pick-{chosen}"), i as i64 + 1);
        store(root)
            .edit(
                &p.id,
                |p| {
                    p.proxy
                        .as_mut()
                        .expect("proxy")
                        .set_password(Some(chosen.into()));
                    Ok(None)
                },
                1001.0,
            )
            .expect("choose side");
        assert_secrets(root, &p.id, chosen, chosen);
        assert!(
            store(root)
                .divergence(&p.id, 1001.0)
                .expect("settled")
                .is_empty()
        );
    }
}

pub(super) fn the_shape_the_dashboard_sends_preserves_the_secret() {
    let temp = temp();
    let root = temp.path();
    let p = diverged(root, "alpha", 1);
    let id = &p.id;
    let rows = http(root, "GET", "/api/profiles", Value::Null).1;
    let mut edited = rows
        .as_array()
        .expect("rows")
        .iter()
        .find(|p| p["id"] == id.as_str())
        .expect("loaded")
        .clone();
    assert_eq!(edited["proxy"]["pass"], "dashboard");
    edited["notes"] = "just a note".into();
    edited["proxy"]
        .as_object_mut()
        .expect("proxy")
        .remove("pass");
    let (status, _body) = http(root, "PUT", &format!("/api/profiles/{id}"), edited);
    assert_eq!(status, 409, "HTTP response status mismatch");
    assert_secrets(root, id, "engine", "dashboard");
    assert_eq!(
        store(root).get(id).expect("get").expect("profile").notes,
        ""
    );
}

pub(super) fn the_dashboards_other_proxy_edits_still_go_through() {
    let temp = temp();
    let root = temp.path();
    let p = secret_profile(root, "alpha", 1, Some("s3cret"));
    let id = &p.id;
    let rows = http(root, "GET", "/api/profiles", Value::Null).1;
    let mut edited = rows[0].clone();
    edited["proxy"]["host"] = "moved.example".into();
    edited["proxy"]
        .as_object_mut()
        .expect("proxy")
        .remove("pass");
    let (status, _body) = http(root, "PUT", &format!("/api/profiles/{id}"), edited);
    assert_eq!(status, 200, "HTTP response status mismatch");
    let after = store(root)
        .get(id)
        .expect("get")
        .expect("profile")
        .proxy
        .expect("proxy")
        .to_record();
    assert!(
        after["server"]
            .as_str()
            .expect("server")
            .contains("moved.example")
    );
    assert_eq!(after["password"], "s3cret");
}

pub(super) fn the_api_can_choose_a_side_too() {
    let temp = temp();
    let root = temp.path();
    let p = diverged(root, "alpha", 1);
    let id = &p.id;
    let (status, _body) = http(
        root,
        "PUT",
        &format!("/api/profiles/{id}"),
        json!({"proxy":{"type":"HTTP","host":"1.2.3.4","port":"8080","user":"u","pass":"dashboard"}}),
    );
    assert_eq!(status, 200, "HTTP response status mismatch");
    assert_secrets(root, id, "dashboard", "dashboard");
}
