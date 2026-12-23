use super::*;

source_test!(
    explicit_proxy_restore_after_stale_revision_commits_both_copies_case_015,
    "tests/test_proxy_removal_intent.py::test_explicit_proxy_restore_after_stale_revision_commits_both_copies[None-host-other]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        let mut prof = model("alpha", 1, None);
        prof.proxy = Some(
            Proxy::from_record(
                &json!({"server":"http://h:1","username":"u","password":Value::Null}),
                false,
            )
            .expect("proxy"),
        );
        let prof = repo(root, None).save(prof, 1000.0).expect("save");
        let loaded = listed(root, None, &prof.id);
        let mut local = loaded["proxy"].clone();
        local["host"] = json!("other");
        let uri = format!("/api/profiles/{}", prof.id);
        let (status, removed) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":loaded["_rev"],"proxy":null}),
        );
        assert_eq!(status, 200, "{removed}");
        let before = raw_pair(root, &prof.id);
        let mut redacted = local.clone();
        redacted.as_object_mut().expect("proxy").remove("pass");
        let (status, stale) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":loaded["_rev"],"proxy":redacted}),
        );
        assert_eq!(status, 409, "{stale}");
        assert_eq!(stale["kind"], "StaleProfile");
        assert_eq!(raw_pair(root, &prof.id), before);
        let (status, result) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":removed["_rev"],"proxy":local}),
        );
        assert_eq!(status, 200, "{result}");
        let (engine, dashboard) = raw_pair(root, &prof.id);
        assert_eq!(dashboard["proxy"]["host"], "other");
        assert_eq!(dashboard["proxy"]["pass"], "");
        assert_eq!(engine["proxy"]["password"], Value::Null);
        assert_eq!(
            secret(
                &repo(root, None)
                    .get(&prof.id)
                    .expect("get")
                    .expect("profile")
            ),
            Value::Null
        );
    }
);
source_test!(
    explicit_proxy_restore_after_stale_revision_commits_both_copies_case_016,
    "tests/test_proxy_removal_intent.py::test_explicit_proxy_restore_after_stale_revision_commits_both_copies[None-port-8082]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        let mut prof = model("alpha", 1, None);
        prof.proxy = Some(
            Proxy::from_record(
                &json!({"server":"http://h:1","username":"u","password":Value::Null}),
                false,
            )
            .expect("proxy"),
        );
        let prof = repo(root, None).save(prof, 1000.0).expect("save");
        let loaded = listed(root, None, &prof.id);
        let mut local = loaded["proxy"].clone();
        local["port"] = json!("8082");
        let uri = format!("/api/profiles/{}", prof.id);
        let (status, removed) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":loaded["_rev"],"proxy":null}),
        );
        assert_eq!(status, 200, "{removed}");
        let before = raw_pair(root, &prof.id);
        let mut redacted = local.clone();
        redacted.as_object_mut().expect("proxy").remove("pass");
        let (status, stale) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":loaded["_rev"],"proxy":redacted}),
        );
        assert_eq!(status, 409, "{stale}");
        assert_eq!(stale["kind"], "StaleProfile");
        assert_eq!(raw_pair(root, &prof.id), before);
        let (status, result) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":removed["_rev"],"proxy":local}),
        );
        assert_eq!(status, 200, "{result}");
        let (engine, dashboard) = raw_pair(root, &prof.id);
        assert_eq!(dashboard["proxy"]["port"], "8082");
        assert_eq!(dashboard["proxy"]["pass"], "");
        assert_eq!(engine["proxy"]["password"], Value::Null);
        assert_eq!(
            secret(
                &repo(root, None)
                    .get(&prof.id)
                    .expect("get")
                    .expect("profile")
            ),
            Value::Null
        );
    }
);
source_test!(
    explicit_proxy_restore_after_stale_revision_commits_both_copies_case_017,
    "tests/test_proxy_removal_intent.py::test_explicit_proxy_restore_after_stale_revision_commits_both_copies[None-user-other-user]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        let mut prof = model("alpha", 1, None);
        prof.proxy = Some(
            Proxy::from_record(
                &json!({"server":"http://h:1","username":"u","password":Value::Null}),
                false,
            )
            .expect("proxy"),
        );
        let prof = repo(root, None).save(prof, 1000.0).expect("save");
        let loaded = listed(root, None, &prof.id);
        let mut local = loaded["proxy"].clone();
        local["user"] = json!("other-user");
        let uri = format!("/api/profiles/{}", prof.id);
        let (status, removed) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":loaded["_rev"],"proxy":null}),
        );
        assert_eq!(status, 200, "{removed}");
        let before = raw_pair(root, &prof.id);
        let mut redacted = local.clone();
        redacted.as_object_mut().expect("proxy").remove("pass");
        let (status, stale) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":loaded["_rev"],"proxy":redacted}),
        );
        assert_eq!(status, 409, "{stale}");
        assert_eq!(stale["kind"], "StaleProfile");
        assert_eq!(raw_pair(root, &prof.id), before);
        let (status, result) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":removed["_rev"],"proxy":local}),
        );
        assert_eq!(status, 200, "{result}");
        let (engine, dashboard) = raw_pair(root, &prof.id);
        assert_eq!(dashboard["proxy"]["user"], "other-user");
        assert_eq!(dashboard["proxy"]["pass"], "");
        assert_eq!(engine["proxy"]["password"], Value::Null);
        assert_eq!(
            secret(
                &repo(root, None)
                    .get(&prof.id)
                    .expect("get")
                    .expect("profile")
            ),
            Value::Null
        );
    }
);
source_test!(
    explicit_proxy_restore_after_stale_revision_commits_both_copies_case_018,
    "tests/test_proxy_removal_intent.py::test_explicit_proxy_restore_after_stale_revision_commits_both_copies[secret-host-other]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        let mut prof = model("alpha", 1, None);
        prof.proxy = Some(
            Proxy::from_record(
                &json!({"server":"http://h:1","username":"u","password":json!("secret")}),
                false,
            )
            .expect("proxy"),
        );
        let prof = repo(root, None).save(prof, 1000.0).expect("save");
        let loaded = listed(root, None, &prof.id);
        let mut local = loaded["proxy"].clone();
        local["host"] = json!("other");
        let uri = format!("/api/profiles/{}", prof.id);
        let (status, removed) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":loaded["_rev"],"proxy":null}),
        );
        assert_eq!(status, 200, "{removed}");
        let before = raw_pair(root, &prof.id);
        let mut redacted = local.clone();
        redacted.as_object_mut().expect("proxy").remove("pass");
        let (status, stale) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":loaded["_rev"],"proxy":redacted}),
        );
        assert_eq!(status, 409, "{stale}");
        assert_eq!(stale["kind"], "StaleProfile");
        assert_eq!(raw_pair(root, &prof.id), before);
        let (status, result) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":removed["_rev"],"proxy":local}),
        );
        assert_eq!(status, 200, "{result}");
        let (engine, dashboard) = raw_pair(root, &prof.id);
        assert_eq!(dashboard["proxy"]["host"], "other");
        assert_eq!(dashboard["proxy"]["pass"], "secret");
        assert_eq!(engine["proxy"]["password"], json!("secret"));
        assert_eq!(
            secret(
                &repo(root, None)
                    .get(&prof.id)
                    .expect("get")
                    .expect("profile")
            ),
            json!("secret")
        );
    }
);
source_test!(
    explicit_proxy_restore_after_stale_revision_commits_both_copies_case_019,
    "tests/test_proxy_removal_intent.py::test_explicit_proxy_restore_after_stale_revision_commits_both_copies[secret-port-8082]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        let mut prof = model("alpha", 1, None);
        prof.proxy = Some(
            Proxy::from_record(
                &json!({"server":"http://h:1","username":"u","password":json!("secret")}),
                false,
            )
            .expect("proxy"),
        );
        let prof = repo(root, None).save(prof, 1000.0).expect("save");
        let loaded = listed(root, None, &prof.id);
        let mut local = loaded["proxy"].clone();
        local["port"] = json!("8082");
        let uri = format!("/api/profiles/{}", prof.id);
        let (status, removed) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":loaded["_rev"],"proxy":null}),
        );
        assert_eq!(status, 200, "{removed}");
        let before = raw_pair(root, &prof.id);
        let mut redacted = local.clone();
        redacted.as_object_mut().expect("proxy").remove("pass");
        let (status, stale) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":loaded["_rev"],"proxy":redacted}),
        );
        assert_eq!(status, 409, "{stale}");
        assert_eq!(stale["kind"], "StaleProfile");
        assert_eq!(raw_pair(root, &prof.id), before);
        let (status, result) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":removed["_rev"],"proxy":local}),
        );
        assert_eq!(status, 200, "{result}");
        let (engine, dashboard) = raw_pair(root, &prof.id);
        assert_eq!(dashboard["proxy"]["port"], "8082");
        assert_eq!(dashboard["proxy"]["pass"], "secret");
        assert_eq!(engine["proxy"]["password"], json!("secret"));
        assert_eq!(
            secret(
                &repo(root, None)
                    .get(&prof.id)
                    .expect("get")
                    .expect("profile")
            ),
            json!("secret")
        );
    }
);
source_test!(
    explicit_proxy_restore_after_stale_revision_commits_both_copies_case_020,
    "tests/test_proxy_removal_intent.py::test_explicit_proxy_restore_after_stale_revision_commits_both_copies[secret-user-other-user]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        let mut prof = model("alpha", 1, None);
        prof.proxy = Some(
            Proxy::from_record(
                &json!({"server":"http://h:1","username":"u","password":json!("secret")}),
                false,
            )
            .expect("proxy"),
        );
        let prof = repo(root, None).save(prof, 1000.0).expect("save");
        let loaded = listed(root, None, &prof.id);
        let mut local = loaded["proxy"].clone();
        local["user"] = json!("other-user");
        let uri = format!("/api/profiles/{}", prof.id);
        let (status, removed) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":loaded["_rev"],"proxy":null}),
        );
        assert_eq!(status, 200, "{removed}");
        let before = raw_pair(root, &prof.id);
        let mut redacted = local.clone();
        redacted.as_object_mut().expect("proxy").remove("pass");
        let (status, stale) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":loaded["_rev"],"proxy":redacted}),
        );
        assert_eq!(status, 409, "{stale}");
        assert_eq!(stale["kind"], "StaleProfile");
        assert_eq!(raw_pair(root, &prof.id), before);
        let (status, result) = http(
            root,
            None,
            "PUT",
            &uri,
            json!({"id":prof.id,"_rev":removed["_rev"],"proxy":local}),
        );
        assert_eq!(status, 200, "{result}");
        let (engine, dashboard) = raw_pair(root, &prof.id);
        assert_eq!(dashboard["proxy"]["user"], "other-user");
        assert_eq!(dashboard["proxy"]["pass"], "secret");
        assert_eq!(engine["proxy"]["password"], json!("secret"));
        assert_eq!(
            secret(
                &repo(root, None)
                    .get(&prof.id)
                    .expect("get")
                    .expect("profile")
            ),
            json!("secret")
        );
    }
);
source_test!(
    read_distinguishes_known_passwordless_proxy_from_withheld_case_021,
    "tests/test_proxy_removal_intent.py::test_read_distinguishes_known_passwordless_proxy_from_withheld[missing]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        let mut prof = model("alpha", 1, None);
        prof.proxy = Some(
            Proxy::from_record(
                &json!({"server":"http://h:1","username":"u","password":null}),
                false,
            )
            .expect("proxy"),
        );
        let prof = repo(root, None).save(prof, 1000.0).expect("save");
        let mut raw = raw_pair(root, &prof.id).1;
        raw["proxy"].as_object_mut().expect("proxy").remove("pass");
        write(root, &format!("dashboard/{}.json", prof.id), raw);
        let before = raw_pair(root, &prof.id);
        let loaded = listed(root, None, &prof.id);
        assert_eq!(loaded["proxy"]["pass"], "");
        assert_eq!(raw_pair(root, &prof.id), before);
    }
);
source_test!(
    read_distinguishes_known_passwordless_proxy_from_withheld_case_022,
    "tests/test_proxy_removal_intent.py::test_read_distinguishes_known_passwordless_proxy_from_withheld[null]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        let mut prof = model("alpha", 1, None);
        prof.proxy = Some(
            Proxy::from_record(
                &json!({"server":"http://h:1","username":"u","password":null}),
                false,
            )
            .expect("proxy"),
        );
        let prof = repo(root, None).save(prof, 1000.0).expect("save");
        let mut raw = raw_pair(root, &prof.id).1;
        raw["proxy"].as_object_mut().expect("proxy").remove("pass");
        raw["proxy"]["pass"] = Value::Null;
        write(root, &format!("dashboard/{}.json", prof.id), raw);
        let before = raw_pair(root, &prof.id);
        let loaded = listed(root, None, &prof.id);
        assert_eq!(loaded["proxy"]["pass"], "");
        assert_eq!(raw_pair(root, &prof.id), before);
    }
);
source_test!(
    read_distinguishes_known_passwordless_proxy_from_withheld_case_023,
    "tests/test_proxy_removal_intent.py::test_read_distinguishes_known_passwordless_proxy_from_withheld[empty]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        let mut prof = model("alpha", 1, None);
        prof.proxy = Some(
            Proxy::from_record(
                &json!({"server":"http://h:1","username":"u","password":null}),
                false,
            )
            .expect("proxy"),
        );
        let prof = repo(root, None).save(prof, 1000.0).expect("save");
        let mut raw = raw_pair(root, &prof.id).1;
        raw["proxy"].as_object_mut().expect("proxy").remove("pass");
        raw["proxy"]["pass"] = json!("");
        write(root, &format!("dashboard/{}.json", prof.id), raw);
        let before = raw_pair(root, &prof.id);
        let loaded = listed(root, None, &prof.id);
        assert_eq!(loaded["proxy"]["pass"], "");
        assert_eq!(raw_pair(root, &prof.id), before);
    }
);
source_test!(
    a_withheld_password_stays_null_on_read,
    "tests/test_proxy_removal_intent.py::test_a_withheld_password_stays_null_on_read",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        let prof = saved(root, "alpha", 1, Some("secret"));
        let _uri = format!("/api/profiles/{}", prof.id);
        enable(root, MASTER);
        let before = raw_pair(root, &prof.id);
        let loaded = listed(root, None, &prof.id);
        assert_eq!(loaded["proxy"]["pass"], Value::Null);
        assert_eq!(raw_pair(root, &prof.id), before);
    }
);
