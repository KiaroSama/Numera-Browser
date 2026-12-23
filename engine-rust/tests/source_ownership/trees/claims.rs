use crate::*;

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_8a56c62e()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(
        t.path().join("sessions/p.json"),
        "{\"session\":\"abc\",\"pid\":1",
    )?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_f109e370()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(t.path().join("sessions/p.json"), "[]")?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_aeb779e8()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(
        t.path().join("sessions/p.json"),
        "{\"session\":\"a\",\"pid\":\"many\",\"tree\":{\"kind\":\"pgid\",\"group\":1}}",
    )?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_73078977()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(
        t.path().join("sessions/p.json"),
        "{\"session\":\"a\",\"pid\":3,\"tree\":\"nonsense\"}",
    )?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_bd1c038a()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(
        t.path().join("sessions/p.json"),
        "{\"session\":\"a\",\"pid\":3,\"tree\":{\"kind\":42}}",
    )?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_c516fd5a()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(
        t.path().join("sessions/p.json"),
        "{\"session\":\"a\",\"pid\":3,\"tree\":{\"kind\":\"pgid\",\"group\":\"x\"}}",
    )?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_9b889f0c()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(
        t.path().join("sessions/p.json"),
        "{\"session\":\"a\",\"pid\":3,\"tree\":{\"kind\":\"job\",\"group\":7}}",
    )?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_c97cb40c()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(
        t.path().join("sessions/p.json"),
        "{\"session\":17,\"pid\":3,\"tree\":{\"kind\":\"pgid\",\"group\":1}}",
    )?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_0b95bb7e()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(
        t.path().join("sessions/p.json"),
        "{\"what\":\"a browser session\"}",
    )?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_be5b1f90()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(
        t.path().join("sessions/p.json"),
        "{\"session\":\"a\",\"pid\":3,\"token\":99,\"tree\":{\"kind\":\"\",\"group\":null}}",
    )?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_702c4b38()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(
        t.path().join("sessions/p.json"),
        "{\"session\":\"a\",\"pid\":3,\"token\":99}",
    )?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_bce51e2f()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(
        t.path().join("sessions/p.json"),
        "{\"session\":\"a\",\"pid\":3,\"tree\":{\"kind\":\"cgroup\",\"group\":\"/x\"}}",
    )?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_a4bbdae9()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    let foreign_tree = if cfg!(windows) {
        json!({"kind":"pgid","group":3})
    } else {
        json!({"kind":"job","group":"numera-foreign"})
    };
    fs::write(
        t.path().join("sessions/p.json"),
        serde_json::to_vec(&json!({"session":"a","pid":3,"tree":foreign_tree}))?,
    )?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_634e5411()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(
        t.path().join("sessions/p.json"),
        "{\"session\":\"\",\"pid\":3,\"tree\":{\"kind\":\"pgid\",\"group\":1}}",
    )?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_0f378ae4()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(
        t.path().join("sessions/p.json"),
        "{\"session\":\"a\",\"pid\":3,\"token\":{\"t\":1},\"tree\":{\"kind\":\"pgid\",\"group\":1}}",
    )?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_34f82ab9()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(
        t.path().join("sessions/p.json"),
        "{\"session\":\"a\",\"pid\":3,\"tree\":{\"kind\":\"pgid\",\"group\":true}}",
    )?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_cdc1a912()
-> TestResult {
    let t = temp("bad-claim-admission")?;
    profile(t.path(), "p")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(
        t.path().join("sessions/p.json"),
        "{\"session\":\"a\",\"pid\":3,\"tree\":{\"kind\":\"job\",\"group\":\"\"}}",
    )?;
    assert_ne!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    assert!(claims::refuse_if_busy(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_a_claim_this_machine_cannot_check_is_not_free() -> TestResult {
    let t = temp("foreign-host-claim")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    write_json(
        &t.path().join("sessions/p.json"),
        &json!({"session":"foreign","pid":std::process::id(),"host":"another-machine","tree":{"kind":"pgid","group":123}}),
    )?;
    assert_eq!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Unknown
    );
    assert!(Session::admit(t.path(), "p", "source-host").is_err());
    Ok(())
}

pub(super) fn session_ownership_an_unreadable_claim_says_what_a_person_has_to_do() -> TestResult {
    let t = temp("claim-repair-diagnostic")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(t.path().join("sessions/p.json"), b"{")?;
    let claim = claims::read(t.path(), "p");
    let message = claims::describe(&claim, "source-host");
    assert!(message.contains("sessions/<id>.json"));
    assert!(message.contains("cannot be read"));
    assert!(message.contains("by hand"));
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_is_simply_absent_still_opens() -> TestResult {
    let t = temp("absent-claim-open")?;
    profile(t.path(), "p")?;
    let mut session = Session::admit(t.path(), "p", "source-host")?;
    assert_eq!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    session.finish(Duration::from_secs(1))?;
    Ok(())
}

pub(super) fn session_ownership_an_unevaluable_claim_says_it_is_the_record_that_is_wrong()
-> TestResult {
    let t = temp("unevaluable-claim-message")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    write_json(
        &t.path().join("sessions/p.json"),
        &json!({"session":"a","pid":3,"tree":{"kind":"cgroup","group":"/x"}}),
    )?;
    let claim = claims::read(t.path(), "p");
    assert_eq!(claims::state(&claim, "source-host"), claims::State::Unknown);
    let message = claims::describe(&claim, "source-host");
    assert!(message.contains("form this version cannot check"));
    assert!(message.contains("sessions/<id>.json"));
    Ok(())
}

pub(super) fn session_tree_mandatory_the_claim_names_the_new_tree_before_the_launch_returns()
-> TestResult {
    let t = temp("published-tree-claim")?;
    let mut session = Session::admit(t.path(), "p", "source-host")?;
    let mut child = command("sleep")?;
    child.stdout(Stdio::null()).stderr(Stdio::null());
    session.spawn(&mut child, "source-browser")?;
    let tree = session.tree_record().ok_or("session tree absent")?;
    let claims::Claim::Record(claim) = claims::read(t.path(), "p") else {
        panic!("claim not published before spawn returned")
    };
    assert_eq!(claim["pid"], tree["pid"]);
    assert_eq!(claim["tree"], tree["tree"]);
    assert_eq!(claim["token"], tree["token"]);
    assert!(
        claim["session"]
            .as_str()
            .is_some_and(|value| !value.is_empty())
    );
    assert_eq!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Busy
    );
    session.finish(Duration::from_secs(2))?;
    Ok(())
}
