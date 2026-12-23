use crate::*;

pub(super) fn auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_null_1a1ad1()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(
        root.join("auth-policy.json"),
        format!("{{\"protected\":{}}}", "null"),
    )?;
    assert_eq!(auth_policy::read(root), AuthPolicy::Ambiguous);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_0_3db2a1()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(
        root.join("auth-policy.json"),
        format!("{{\"protected\":{}}}", "0"),
    )?;
    assert_eq!(auth_policy::read(root), AuthPolicy::Ambiguous);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_cbab8e()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(
        root.join("auth-policy.json"),
        format!("{{\"protected\":{}}}", "\"\""),
    )?;
    assert_eq!(auth_policy::read(root), AuthPolicy::Ambiguous);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_84aa7e()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(
        root.join("auth-policy.json"),
        format!("{{\"protected\":{}}}", "[]"),
    )?;
    assert_eq!(auth_policy::read(root), AuthPolicy::Ambiguous);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_f091cc()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(
        root.join("auth-policy.json"),
        format!("{{\"protected\":{}}}", "{}"),
    )?;
    assert_eq!(auth_policy::read(root), AuthPolicy::Ambiguous);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_false_e8a12f()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(
        root.join("auth-policy.json"),
        format!("{{\"protected\":{}}}", "\"false\""),
    )?;
    assert_eq!(auth_policy::read(root), AuthPolicy::Ambiguous);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_0_0_17df9c()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(
        root.join("auth-policy.json"),
        format!("{{\"protected\":{}}}", "0.0"),
    )?;
    assert_eq!(auth_policy::read(root), AuthPolicy::Ambiguous);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_only_a_real_boolean_false_opens_it() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(root.join("auth-policy.json"), r#"{"protected":false}"#)?;
    assert_eq!(auth_policy::read(root), AuthPolicy::Open);
    assert!(!s.protected());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_real_boolean_true_protects() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    s.set_protected(true, 1000.0)?;
    assert_eq!(auth_policy::read(root), AuthPolicy::Protected);
    assert!(s.protected());
    assert_eq!(read(root.join("auth-policy.json"))["protected"], true);
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_damaged_document_is_ambiguous_not_open_not_json_8da48b()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(root.join("auth-policy.json"), "{not json")?;
    assert_eq!(auth_policy::read(root), AuthPolicy::Ambiguous);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_damaged_document_is_ambiguous_not_open_5e972b()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(root.join("auth-policy.json"), "[]")?;
    assert_eq!(auth_policy::read(root), AuthPolicy::Ambiguous);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_damaged_document_is_ambiguous_not_open_a_string_e9b2a7()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(root.join("auth-policy.json"), "\"a string\"")?;
    assert_eq!(auth_policy::read(root), AuthPolicy::Ambiguous);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_damaged_document_is_ambiguous_not_open_17_5c2049()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(root.join("auth-policy.json"), "17")?;
    assert_eq!(auth_policy::read(root), AuthPolicy::Ambiguous);
    assert!(s.protected());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_no_document_is_absent_not_open() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    assert_eq!(auth_policy::read(root), AuthPolicy::Absent);
    assert!(!s.protected());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_an_already_damaged_legacy_store_is_adopted() -> TestResult
{
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    legacy(root, Some("{truncated"));
    assert_eq!(s.state(), TokenState::Unreadable);
    assert!(s.adopt(1000.0)?);
    assert_eq!(auth_policy::read(root), AuthPolicy::Protected);
    Ok(())
}

pub(super) fn auth_policy_strictness_test_deleting_a_damaged_legacy_file_after_adoption_stays_closed()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    legacy(root, Some("{truncated"));
    s.adopt(1000.0)?;
    fs::remove_file(root.join("tokens.json"))?;
    assert!(s.protected());
    assert!(TokenStore::new(root.to_owned()).protected());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_healthy_legacy_store_is_still_adopted() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    legacy(root, None);
    assert!(s.adopt(1000.0)?);
    assert_eq!(auth_policy::read(root), AuthPolicy::Protected);
    Ok(())
}

pub(super) fn auth_policy_strictness_test_adoption_leaves_an_existing_decision_alone() -> TestResult
{
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    legacy(root, None);
    s.set_protected(false, 1000.0)?;
    let before = fs::read(root.join("auth-policy.json"))?;
    assert!(!s.adopt(1001.0)?);
    assert_eq!(fs::read(root.join("auth-policy.json"))?, before);
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_new_install_is_not_adopted() -> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    assert!(!s.adopt(1000.0)?);
    assert!(!root.join("auth-policy.json").exists());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_damaged_legacy_root_stays_closed_across_a_restart()
-> TestResult {
    let t = fresh();
    let root = t.path();
    legacy(root, Some("{truncated"));
    let first = Http::new(root);
    assert_eq!(first.get("/api/health", None).status, 401);
    fs::remove_file(root.join("tokens.json"))?;
    let second = Http::new(root);
    assert_eq!(second.get("/api/health", None).status, 401);
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_non_ascii_stored_hash_is_a_miss_not_an_exception_t_xf6k_xe9n_7158b5()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(root.join("tokens.json"),json!([{"id":"aaaaaaaaaaaa","name":"hand-edited","hash":"tökén","created":1.0,"lastUsed":null}]).to_string())?;
    assert!(s.verify("nmr_anything", 1000.0)?.is_none());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_non_ascii_stored_hash_is_a_miss_not_an_exception_u5bc6_u7801_f3c71a()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(root.join("tokens.json"),json!([{"id":"aaaaaaaaaaaa","name":"hand-edited","hash":"密码","created":1.0,"lastUsed":null}]).to_string())?;
    assert!(s.verify("nmr_anything", 1000.0)?.is_none());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_non_ascii_stored_hash_is_a_miss_not_an_exception_plain_but_wrong_26bf26()
-> TestResult {
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    fs::write(root.join("tokens.json"),json!([{"id":"aaaaaaaaaaaa","name":"hand-edited","hash":"plain-but-wrong","created":1.0,"lastUsed":null}]).to_string())?;
    assert!(s.verify("nmr_anything", 1000.0)?.is_none());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_a_damaged_row_does_not_hide_a_healthy_one() -> TestResult
{
    let t = fresh();
    let root = t.path();
    let s = TokenStore::new(root.to_owned());
    let made = s.create("real", 1000.0)?;
    let mut rows = s.list();
    rows.insert(
        0,
        json!({"id":"bbbbbbbbbbbb","name":"bad","hash":"tökén","created":1.0,"lastUsed":null}),
    );
    fs::write(root.join("tokens.json"), serde_json::to_vec(&rows)?)?;
    assert!(s.verify(&text(&made, "token"), 1001.0)?.is_some());
    Ok(())
}

pub(super) fn auth_policy_strictness_test_the_right_token_still_authenticates() -> TestResult {
    let t = fresh();
    let h = Http::configured(t.path(), "ascii-token-value", "", None);
    assert_eq!(h.get("/api/health", Some("ascii-token-value")).status, 200);
    Ok(())
}
