use crate::*;

pub(super) fn auth_policy_upgrade_test_a_legacy_root_is_protected_to_begin_with() -> TestResult {
    let t = fresh();
    legacy(t.path(), None);
    let h = Http::new(t.path());
    assert_eq!(h.get("/api/health", None).status, 401);
    Ok(())
}

pub(super) fn auth_policy_upgrade_test_serving_a_legacy_root_records_the_policy() -> TestResult {
    let t = fresh();
    legacy(t.path(), None);
    let _h = Http::new(t.path());
    assert_eq!(read(t.path().join("auth-policy.json"))["protected"], true);
    Ok(())
}

pub(super) fn auth_policy_upgrade_test_losing_the_credentials_of_a_legacy_root_keeps_it_closed_lambda_deleting_tokens_json_20f327()
-> TestResult {
    let t = fresh();
    let root = t.path();
    legacy(root, None);
    let h = Http::new(root);
    assert_eq!(h.get("/api/health", None).status, 401);
    fs::remove_file(root.join("tokens.json"))?;
    assert_eq!(h.get("/api/health", None).status, 401);
    Ok(())
}

pub(super) fn auth_policy_upgrade_test_losing_the_credentials_of_a_legacy_root_keeps_it_closed_lambda_corrupting_tokens_json_310ab1()
-> TestResult {
    let t = fresh();
    let root = t.path();
    legacy(root, None);
    let h = Http::new(root);
    assert_eq!(h.get("/api/health", None).status, 401);
    fs::write(root.join("tokens.json"), "{not json")?;
    assert_eq!(h.get("/api/health", None).status, 401);
    Ok(())
}

pub(super) fn auth_policy_upgrade_test_losing_the_credentials_of_a_legacy_root_keeps_it_closed_lambda_emptying_tokens_json_482c59()
-> TestResult {
    let t = fresh();
    let root = t.path();
    legacy(root, None);
    let h = Http::new(root);
    assert_eq!(h.get("/api/health", None).status, 401);
    fs::write(root.join("tokens.json"), "[]")?;
    assert_eq!(h.get("/api/health", None).status, 401);
    Ok(())
}

pub(super) fn auth_policy_upgrade_test_losing_the_credentials_of_a_legacy_root_keeps_it_closed_lambda_reshaping_tokens_json_1194f7()
-> TestResult {
    let t = fresh();
    let root = t.path();
    legacy(root, None);
    let h = Http::new(root);
    assert_eq!(h.get("/api/health", None).status, 401);
    fs::write(root.join("tokens.json"), "{\"tokens\": []}")?;
    assert_eq!(h.get("/api/health", None).status, 401);
    Ok(())
}

pub(super) fn auth_policy_upgrade_test_the_policy_survives_a_restart_lambda_deleting_tokens_json_57ce8e()
-> TestResult {
    let t = fresh();
    let root = t.path();
    legacy(root, None);
    let h = Http::new(root);
    assert_eq!(h.get("/api/health", None).status, 401);
    fs::remove_file(root.join("tokens.json"))?;
    let h = Http::new(root);
    assert_eq!(h.get("/api/health", None).status, 401);
    Ok(())
}

pub(super) fn auth_policy_upgrade_test_the_policy_survives_a_restart_lambda_corrupting_tokens_json_cc4279()
-> TestResult {
    let t = fresh();
    let root = t.path();
    legacy(root, None);
    let h = Http::new(root);
    assert_eq!(h.get("/api/health", None).status, 401);
    fs::write(root.join("tokens.json"), "{not json")?;
    let h = Http::new(root);
    assert_eq!(h.get("/api/health", None).status, 401);
    Ok(())
}

pub(super) fn auth_policy_upgrade_test_the_policy_survives_a_restart_lambda_emptying_tokens_json_cecb9b()
-> TestResult {
    let t = fresh();
    let root = t.path();
    legacy(root, None);
    let h = Http::new(root);
    assert_eq!(h.get("/api/health", None).status, 401);
    fs::write(root.join("tokens.json"), "[]")?;
    let h = Http::new(root);
    assert_eq!(h.get("/api/health", None).status, 401);
    Ok(())
}

pub(super) fn auth_policy_upgrade_test_an_unreadable_credential_list_is_not_an_open_configuration()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(root.join("tokens.json"), "{not json")?;
    assert_eq!(s.state(), TokenState::Unreadable);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_policy_upgrade_test_a_damaged_policy_marker_is_not_an_open_configuration()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    s.set_protected(true, 1000.0)?;
    fs::write(root.join("auth-policy.json"), "{not json")?;
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_policy_upgrade_test_turning_protection_off_is_still_possible_and_explicit()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    s.set_protected(true, 1000.0)?;
    s.set_protected(false, 1001.0)?;
    assert!(!s.protected());
    let h = Http::new(root);
    assert_eq!(h.get("/api/health", None).status, 200);
    Ok(())
}

pub(super) fn auth_policy_upgrade_test_a_genuinely_new_install_is_open_and_unmarked() -> TestResult
{
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    assert_eq!(h.get("/api/health", None).status, 200);
    assert!(!root.join("auth-policy.json").exists());
    Ok(())
}

pub(super) fn auth_policy_upgrade_test_an_environment_token_still_opens_a_locked_root() -> TestResult
{
    let t = fresh();
    let root = t.path();
    legacy(root, None);
    let _first = Http::new(root);
    fs::remove_file(root.join("tokens.json"))?;
    let h = Http::configured(root, "env-token-value", "", None);
    assert_eq!(h.get("/api/health", None).status, 401);
    assert_eq!(h.get("/api/health", Some("env-token-value")).status, 200);
    Ok(())
}

pub(super) fn auth_policy_upgrade_test_adoption_does_not_disturb_a_store_that_already_has_a_marker()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    s.set_protected(false, 1000.0)?;
    let before = fs::read(root.join("auth-policy.json"))?;
    let _h = Http::new(root);
    assert_eq!(fs::read(root.join("auth-policy.json"))?, before);
    Ok(())
}

pub(super) fn auth_runtime_test_minting_the_first_token_protects_the_running_app() -> TestResult {
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    assert_eq!(h.get("/api/health", None).status, 200);
    let made = h.post("/api/tokens", json!({"name":"CI"}), None);
    assert_eq!(h.get("/api/health", None).status, 401);
    assert_eq!(
        h.get("/api/health", Some(&text(&made.body, "token")))
            .status,
        200
    );
    Ok(())
}

pub(super) fn auth_runtime_test_revoking_the_last_token_is_refused_rather_than_reopening()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    let made = h.post("/api/tokens", json!({"name":"CI"}), None);
    let secret = text(&made.body, "token");
    let r = h.delete(
        &format!("/api/tokens/{}", text(&made.body, "id")),
        Some(&secret),
    );
    assert_eq!(r.status, 409);
    assert!(r.text().contains("last API token"));
    assert_eq!(h.get("/api/health", None).status, 401);
    assert_eq!(h.get("/api/health", Some(&secret)).status, 200);
    Ok(())
}

pub(super) fn auth_runtime_test_the_env_token_makes_the_last_named_token_revocable() -> TestResult {
    let t = fresh();
    let h = Http::configured(t.path(), "env-secret", "", None);
    let made = h.post("/api/tokens", json!({"name":"CI"}), Some("env-secret"));
    assert_eq!(
        h.delete(
            &format!("/api/tokens/{}", text(&made.body, "id")),
            Some("env-secret")
        )
        .status,
        200
    );
    assert_eq!(h.get("/api/health", None).status, 401);
    assert_eq!(h.get("/api/health", Some("env-secret")).status, 200);
    Ok(())
}

pub(super) fn auth_runtime_test_a_revoked_token_stops_working_immediately() -> TestResult {
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    let keep = h.post("/api/tokens", json!({"name":"keep"}), None).body;
    let secret = text(&keep, "token");
    let drop = h
        .post("/api/tokens", json!({"name":"drop"}), Some(&secret))
        .body;
    assert_eq!(
        h.delete(&format!("/api/tokens/{}", text(&drop, "id")), Some(&secret))
            .status,
        200
    );
    assert_eq!(
        h.get("/api/health", Some(&text(&drop, "token"))).status,
        401
    );
    assert_eq!(h.get("/api/health", Some(&secret)).status, 200);
    Ok(())
}

pub(super) fn auth_runtime_test_the_dashboard_itself_stays_reachable_when_the_api_is_locked()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    token(root, "CI");
    assert!(matches!(h.get("/", None).status, 200 | 404));
    Ok(())
}

pub(super) fn auth_runtime_test_a_locked_api_never_advertises_a_wildcard_origin() -> TestResult {
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    token(root, "CI");
    let r = h.raw(
        "OPTIONS",
        "/api/health",
        vec![],
        None,
        Some("https://untrusted.example"),
    );
    assert!(!r.headers.contains_key("access-control-allow-origin"));
    Ok(())
}

pub(super) fn auth_runtime_test_the_default_is_same_origin_not_a_wildcard() -> TestResult {
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    let r = h.raw(
        "OPTIONS",
        "/api/health",
        vec![],
        None,
        Some("https://untrusted.example"),
    );
    assert!(!r.headers.contains_key("access-control-allow-origin"));
    Ok(())
}

pub(super) fn auth_runtime_test_creating_the_first_token_cannot_leave_a_wildcard_behind()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    h.post("/api/tokens", json!({"name":"CI"}), None);
    let r = h.raw(
        "OPTIONS",
        "/api/health",
        vec![],
        None,
        Some("https://untrusted.example"),
    );
    assert!(!r.headers.contains_key("access-control-allow-origin"));
    Ok(())
}

pub(super) fn auth_runtime_test_an_explicit_origin_is_honoured() -> TestResult {
    let t = fresh();
    let h = Http::configured(t.path(), "", "http://localhost:5173", None);
    let r = h.raw(
        "GET",
        "/api/health",
        vec![],
        None,
        Some("http://localhost:5173"),
    );
    assert_eq!(
        r.headers["access-control-allow-origin"],
        "http://localhost:5173"
    );
    Ok(())
}

pub(super) fn auth_runtime_test_ready_answers_while_the_api_is_locked() -> TestResult {
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    token(root, "CI");
    let r = h.get("/api/ready", None);
    assert_eq!(r.status, 200);
    assert_eq!(r.body["service"], "numera-browser");
    assert_eq!(r.body["authRequired"], true);
    assert_eq!(r.body["ok"], true);
    Ok(())
}

pub(super) fn auth_runtime_test_ready_says_when_no_token_is_needed() -> TestResult {
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    assert_eq!(h.get("/api/ready", None).body["authRequired"], false);
    Ok(())
}

pub(super) fn auth_runtime_test_ready_answers_with_an_env_token_too() -> TestResult {
    let t = fresh();
    let h = Http::configured(t.path(), "secret", "", None);
    let r = h.get("/api/ready", None);
    assert_eq!(r.body["authRequired"], true);
    assert_eq!(r.body["ok"], true);
    Ok(())
}

pub(super) fn auth_runtime_test_ready_exposes_nothing_protected() -> TestResult {
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    token(root, "CI");
    let body = h.get("/api/ready", None).body;
    assert_eq!(
        body.as_object()
            .expect("ready object")
            .keys()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>(),
        ["ok", "service", "version", "authRequired"]
            .into_iter()
            .map(str::to_owned)
            .collect()
    );
    Ok(())
}

pub(super) fn auth_runtime_test_health_is_still_protected() -> TestResult {
    let t = fresh();
    let root = t.path();
    let h = Http::new(root);
    token(root, "CI");
    assert_eq!(h.get("/api/health", None).status, 401);
    Ok(())
}

pub(super) fn auth_runtime_test_a_non_loopback_bind_without_auth_is_refused_0_0_0_0_ea6e8a()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    let refusal =
        numera_core::http::bind_policy::refusal("0.0.0.0", &s, "", "").expect("refuse public bind");
    assert!(refusal.to_lowercase().contains("token"));
    Ok(())
}

pub(super) fn auth_runtime_test_a_non_loopback_bind_without_auth_is_refused_d4f204() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    let refusal =
        numera_core::http::bind_policy::refusal("::", &s, "", "").expect("refuse public bind");
    assert!(refusal.to_lowercase().contains("token"));
    Ok(())
}

pub(super) fn auth_runtime_test_a_non_loopback_bind_without_auth_is_refused_192_168_1_10_200a5c()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    let refusal = numera_core::http::bind_policy::refusal("192.168.1.10", &s, "", "")
        .expect("refuse public bind");
    assert!(refusal.to_lowercase().contains("token"));
    Ok(())
}

pub(super) fn auth_runtime_test_loopback_needs_no_token_127_0_0_1_1464d4() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    assert!(numera_core::http::bind_policy::refusal("127.0.0.1", &s, "", "").is_none());
    Ok(())
}

pub(super) fn auth_runtime_test_loopback_needs_no_token_localhost_ddd46c() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    assert!(numera_core::http::bind_policy::refusal("localhost", &s, "", "").is_none());
    Ok(())
}

pub(super) fn auth_runtime_test_loopback_needs_no_token_1_e50df1() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    assert!(numera_core::http::bind_policy::refusal("::1", &s, "", "").is_none());
    Ok(())
}

pub(super) fn auth_runtime_test_a_non_loopback_bind_is_allowed_once_a_token_exists() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    s.create("CI", 1000.0)?;
    assert!(numera_core::http::bind_policy::refusal("0.0.0.0", &s, "", "").is_none());
    Ok(())
}

pub(super) fn auth_runtime_test_the_env_token_also_satisfies_the_bind_check() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    assert!(numera_core::http::bind_policy::refusal("0.0.0.0", &s, "secret", "").is_none());
    Ok(())
}

pub(super) fn auth_runtime_test_the_override_exists_but_has_to_be_asked_for() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    assert!(numera_core::http::bind_policy::refusal("0.0.0.0", &s, "", "1").is_none());
    assert!(numera_core::http::bind_policy::refusal("0.0.0.0", &s, "", "").is_some());
    Ok(())
}
