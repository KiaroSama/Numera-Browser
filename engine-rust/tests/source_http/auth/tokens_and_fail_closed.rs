use crate::*;

pub(super) fn api_tokens_test_the_value_is_never_written_to_disk() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    let made = s.create("CI runner", 1000.0)?;
    let raw = fs::read_to_string(root.join("tokens.json"))?;
    assert!(!raw.contains(&text(&made, "token")));
    let row = s.list().remove(0);
    assert_eq!(
        row.as_object()
            .expect("token row")
            .keys()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>(),
        ["id", "name", "hash", "created", "lastUsed"]
            .into_iter()
            .map(str::to_owned)
            .collect()
    );
    Ok(())
}

pub(super) fn api_tokens_test_verify_matches_only_the_right_token() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    let made = s.create("one", 1000.0)?;
    assert_eq!(
        s.verify(&text(&made, "token"), 1001.0)?
            .expect("correct token")["name"],
        "one"
    );
    assert!(s.verify(&(text(&made, "token") + "x"), 1001.0)?.is_none());
    assert!(s.verify("", 1001.0)?.is_none());
    Ok(())
}

pub(super) fn api_tokens_test_using_a_token_records_when() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    let made = s.create("one", 1000.0)?;
    assert!(s.list()[0]["lastUsed"].is_null());
    s.verify(&text(&made, "token"), 1001.0)?;
    assert!(!s.list()[0]["lastUsed"].is_null());
    Ok(())
}

pub(super) fn api_tokens_test_a_corrupt_token_file_does_not_lock_everything_out() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(root.join("tokens.json"), "{ not json")?;
    assert!(s.list().is_empty());
    Ok(())
}

pub(super) fn api_tokens_test_with_no_tokens_and_no_env_var_the_api_is_open() -> TestResult {
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    assert_eq!(h.get("/api/health", None).status, 200);
    Ok(())
}

pub(super) fn api_tokens_test_minting_a_token_turns_auth_on() -> TestResult {
    let t = fresh();
    token(t.path(), "CI runner");
    let h = Http::new(t.path());
    assert_eq!(h.get("/api/health", None).status, 401);
    assert_eq!(h.get("/api/health", Some("nmr_wrong")).status, 401);
    Ok(())
}

pub(super) fn api_tokens_test_a_named_token_opens_the_api() -> TestResult {
    let t = fresh();
    let made = token(t.path(), "CI runner");
    let h = Http::new(t.path());
    assert_eq!(
        h.get("/api/health", Some(&text(&made, "token"))).status,
        200
    );
    Ok(())
}

pub(super) fn api_tokens_test_revoking_one_token_leaves_the_others_working() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    let keep = s.create("keep", 1000.0)?;
    let drop = s.create("drop", 1000.0)?;
    s.revoke(&text(&drop, "id"), false)?;
    let h = Http::new(root);
    assert_eq!(
        h.get("/api/health", Some(&text(&keep, "token"))).status,
        200
    );
    assert_eq!(
        h.get("/api/health", Some(&text(&drop, "token"))).status,
        401
    );
    Ok(())
}

pub(super) fn api_tokens_test_the_env_var_keeps_working_after_a_named_token_exists() -> TestResult {
    let t = fresh();
    let made = token(t.path(), "CI runner");
    let h = Http::configured(t.path(), "legacy-secret", "", None);
    assert_eq!(h.get("/api/health", Some("legacy-secret")).status, 200);
    assert_eq!(
        h.get("/api/health", Some(&text(&made, "token"))).status,
        200
    );
    Ok(())
}

pub(super) fn api_tokens_test_revoking_every_named_token_does_not_reopen_a_locked_server()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    let made = s.create("one", 1000.0)?;
    s.revoke(&text(&made, "id"), false)?;
    let h = Http::configured(root, "legacy-secret", "", None);
    assert_eq!(h.get("/api/health", None).status, 401);
    Ok(())
}

pub(super) fn api_tokens_test_the_listing_never_returns_a_hash_or_a_value() -> TestResult {
    let t = fresh();
    let made = token(t.path(), "CI runner");
    let h = Http::new(t.path());
    let r = h.get("/api/tokens", Some(&text(&made, "token")));
    assert_eq!(r.status, 200);
    assert_eq!(r.body["envToken"], false);
    assert_eq!(r.body["tokens"][0]["name"], "CI runner");
    assert!(!r.text().contains("hash"));
    assert!(!r.text().contains(&text(&made, "token")));
    Ok(())
}

pub(super) fn api_tokens_test_the_listing_says_whether_the_env_var_is_also_in_play() -> TestResult {
    let t = fresh();
    let h = Http::configured(t.path(), "legacy-secret", "", None);
    assert_eq!(
        h.get("/api/tokens", Some("legacy-secret")).body["envToken"],
        true
    );
    Ok(())
}

pub(super) fn api_tokens_test_a_token_must_be_named() -> TestResult {
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    assert_eq!(
        h.post("/api/tokens", json!({"name":"  "}), None).status,
        400
    );
    Ok(())
}

pub(super) fn api_tokens_test_a_duplicate_name_is_refused() -> TestResult {
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    let made = h.post("/api/tokens", json!({"name":"CI"}), None);
    assert_eq!(made.status, 200);
    assert_eq!(
        h.post(
            "/api/tokens",
            json!({"name":"CI"}),
            Some(&text(&made.body, "token"))
        )
        .status,
        409
    );
    Ok(())
}

pub(super) fn api_tokens_test_the_value_comes_back_exactly_once() -> TestResult {
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    let made = h.post("/api/tokens", json!({"name":"CI"}), None);
    let secret = text(&made.body, "token");
    assert!(secret.starts_with("nmr_"));
    let listed = h.get("/api/tokens", Some(&secret));
    assert!(listed.body["tokens"][0].get("token").is_none());
    Ok(())
}

pub(super) fn api_tokens_test_the_config_reports_how_many_proxies_are_stored() -> TestResult {
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    let pool = numera_core::storage::pool::ProxyPool::new(root.to_owned(), None);
    pool.add_many(vec![
        json!({"type":"HTTP","host":"1.1.1.1","port":8080}),
        json!({"type":"HTTP","host":"2.2.2.2","port":8080}),
    ])?;
    assert_eq!(h.get("/api/config", None).body["proxyCount"], 2);
    Ok(())
}

pub(super) fn auth_fail_closed_test_a_fresh_install_is_not_protected() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    assert!(!s.protected());
    assert_eq!(s.state(), TokenState::Empty);
    t.cleanup()?;
    Ok(())
}

pub(super) fn auth_fail_closed_test_minting_the_first_token_turns_protection_on() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    s.create("ci", 1000.0)?;
    assert!(s.protected());
    assert_eq!(s.state(), TokenState::Tokens);
    Ok(())
}

pub(super) fn auth_fail_closed_test_protection_survives_revoking_the_last_token() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    let made = s.create("only", 1000.0)?;
    s.revoke(&text(&made, "id"), false)?;
    assert!(s.list().is_empty());
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_fail_closed_test_protection_survives_the_file_being_deleted() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    s.create("ci", 1000.0)?;
    fs::remove_file(root.join("tokens.json"))?;
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_fail_closed_test_unreadable_storage_is_not_an_empty_list_not_json_at_all_b491c9()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    s.create("ci", 1000.0)?;
    fs::write(root.join("tokens.json"), "{not json at all")?;
    assert_eq!(s.state(), TokenState::Unreadable);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_fail_closed_test_unreadable_storage_is_not_an_empty_list_tokens_54c8d6()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    s.create("ci", 1000.0)?;
    fs::write(root.join("tokens.json"), "{\"tokens\": []}")?;
    assert_eq!(s.state(), TokenState::Unreadable);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_fail_closed_test_unreadable_storage_is_not_an_empty_list_null_658aa5()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    s.create("ci", 1000.0)?;
    fs::write(root.join("tokens.json"), "null")?;
    assert_eq!(s.state(), TokenState::Unreadable);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_fail_closed_test_unreadable_storage_is_not_an_empty_list_a_string_5b27e0()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    s.create("ci", 1000.0)?;
    fs::write(root.join("tokens.json"), "\"a string\"")?;
    assert_eq!(s.state(), TokenState::Unreadable);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_fail_closed_test_unreadable_storage_is_not_an_empty_list_42_d87839() -> TestResult
{
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    s.create("ci", 1000.0)?;
    fs::write(root.join("tokens.json"), "42")?;
    assert_eq!(s.state(), TokenState::Unreadable);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_fail_closed_test_a_valid_empty_list_is_still_empty() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    s.create("ci", 1000.0)?;
    fs::write(root.join("tokens.json"), "[]")?;
    assert_eq!(s.state(), TokenState::Empty);
    assert!(s.list().is_empty());
    Ok(())
}

pub(super) fn auth_fail_closed_test_revoking_the_last_token_is_refused_without_an_alternative()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    let made = s.create("only", 1000.0)?;
    let e = s.revoke(&text(&made, "id"), true).expect_err("last token");
    assert!(e.to_string().contains("last"));
    assert_eq!(s.list().len(), 1);
    Ok(())
}

pub(super) fn auth_fail_closed_test_a_second_token_makes_the_first_revocable() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    let first = s.create("one", 1000.0)?;
    s.create("two", 1000.0)?;
    assert!(s.revoke(&text(&first, "id"), true)?);
    assert_eq!(s.list()[0]["name"], "two");
    Ok(())
}

pub(super) fn auth_fail_closed_test_protection_can_be_turned_off_deliberately() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    s.create("ci", 1000.0)?;
    fs::remove_file(root.join("tokens.json"))?;
    assert!(s.protected());
    s.set_protected(false, 1001.0)?;
    assert!(!s.protected());
    Ok(())
}

pub(super) fn auth_fail_closed_test_the_marker_is_not_the_token_file() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    s.create("ci", 1000.0)?;
    fs::remove_file(root.join("tokens.json"))?;
    assert!(s.protected());
    assert!(TokenStore::new(root.to_owned()).protected());
    Ok(())
}
