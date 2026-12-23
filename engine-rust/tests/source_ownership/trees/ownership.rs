use super::natural_refinement;
use crate::*;

fn settlement_policy_controls() {
    use std::cell::Cell;
    let emptiness = Cell::new(0);
    let membership = Cell::new(0);
    assert_eq!(
        capture::natural_settlement_report_with(
            Instant::now() + Duration::from_secs(1),
            true,
            || {
                emptiness.set(emptiness.get() + 1);
                Ok(emptiness.get() == 2)
            },
            || {
                membership.set(membership.get() + 1);
                Ok(true)
            },
        ),
        (Some(true), "empty-proof")
    );
    assert_eq!(
        emptiness.get(),
        2,
        "Accounting settlement needs a final empty-tree proof"
    );
    assert_eq!(membership.get(), 1);

    for unknown in [false, true] {
        let empty_queries = Cell::new(0);
        let (result, reason) = capture::natural_settlement_report_with(
            Instant::now() + Duration::from_secs(1),
            true,
            || {
                empty_queries.set(empty_queries.get() + 1);
                Ok(false)
            },
            || {
                if unknown {
                    Err(io::Error::other("controlled inaccessible member"))
                } else {
                    Ok(false)
                }
            },
        );
        assert_eq!(result, if unknown { None } else { Some(false) });
        assert_eq!(
            reason,
            if unknown {
                "member-query-failed"
            } else {
                "live-member"
            }
        );
        assert_eq!(
            empty_queries.get(),
            1,
            "A live or unknown member must forbid any accounting wait"
        );
    }

    let membership = Cell::new(0);
    assert_eq!(
        capture::natural_settlement_with(
            Instant::now() + Duration::from_secs(1),
            true,
            || Ok(false),
            || {
                membership.set(membership.get() + 1);
                Ok(membership.get() == 1)
            },
        ),
        Some(false)
    );
    assert_eq!(
        membership.get(),
        2,
        "Every accounting retry must reject a newly live member"
    );

    let started = Instant::now();
    assert_eq!(
        capture::natural_settlement_report_with(
            started + Duration::from_secs(3),
            true,
            || Ok(false),
            || Ok(true),
        ),
        (Some(false), "accounting-cap"),
        "Exited members cannot replace the final empty-Job proof"
    );
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "Accounting that never settles must keep its 249ms cap"
    );

    let membership = Cell::new(0);
    assert_eq!(
        capture::natural_settlement_report_with(
            Instant::now(),
            true,
            || Ok(false),
            || {
                membership.set(membership.get() + 1);
                Ok(true)
            },
        ),
        (Some(false), "original-deadline")
    );
    assert_eq!(
        membership.get(),
        0,
        "An exhausted caller deadline cannot acquire a new accounting budget"
    );
    assert_eq!(
        capture::natural_settlement_report_with(
            Instant::now() + Duration::from_secs(1),
            false,
            || Ok(false),
            || {
                membership.set(membership.get() + 1);
                Ok(true)
            },
        ),
        (Some(false), "leader-live")
    );
    assert_eq!(
        membership.get(),
        0,
        "A running producer cannot enter accounting settlement"
    );
    assert_eq!(
        capture::natural_settlement_report_with(
            Instant::now() + Duration::from_secs(1),
            true,
            || Err(io::Error::other("controlled uncertain Job emptiness")),
            || Ok(true),
        ),
        (None, "empty-query-failed")
    );
}

pub(super) fn session_ownership_each_session_writes_its_own_identity() -> TestResult {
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

pub(super) fn session_ownership_two_sessions_in_one_host_get_distinct_trees() -> TestResult {
    let t = temp("independent-session-trees")?;
    let mut a = Session::admit(t.path(), "a", "source-host")?;
    let mut b = Session::admit(t.path(), "b", "source-host")?;
    let mut first = command("sleep")?;
    first.stdout(Stdio::null()).stderr(Stdio::null());
    let mut second = command("sleep")?;
    second.stdout(Stdio::null()).stderr(Stdio::null());
    a.spawn(&mut first, "a-browser")?;
    b.spawn(&mut second, "b-browser")?;
    let ar = a.tree_record().ok_or("a tree")?;
    let br = b.tree_record().ok_or("b tree")?;
    assert_ne!(ar["tree"], br["tree"]);
    a.finish(Duration::from_secs(2))?;
    assert_eq!(
        claims::state(&claims::read(t.path(), "a"), "source-host"),
        claims::State::Free
    );
    assert_eq!(
        claims::state(&claims::read(t.path(), "b"), "source-host"),
        claims::State::Busy
    );
    b.finish(Duration::from_secs(2))?;
    Ok(())
}

pub(super) fn session_ownership_two_profiles_in_one_process_do_not_hold_each_other() -> TestResult {
    let t = temp("independent-session-trees")?;
    let mut a = Session::admit(t.path(), "a", "source-host")?;
    let mut b = Session::admit(t.path(), "b", "source-host")?;
    let mut first = command("sleep")?;
    first.stdout(Stdio::null()).stderr(Stdio::null());
    let mut second = command("sleep")?;
    second.stdout(Stdio::null()).stderr(Stdio::null());
    a.spawn(&mut first, "a-browser")?;
    b.spawn(&mut second, "b-browser")?;
    let ar = a.tree_record().ok_or("a tree")?;
    let br = b.tree_record().ok_or("b tree")?;
    assert_ne!(ar["tree"], br["tree"]);
    a.finish(Duration::from_secs(2))?;
    assert_eq!(
        claims::state(&claims::read(t.path(), "a"), "source-host"),
        claims::State::Free
    );
    assert_eq!(
        claims::state(&claims::read(t.path(), "b"), "source-host"),
        claims::State::Busy
    );
    b.finish(Duration::from_secs(2))?;
    Ok(())
}

pub(super) fn session_ownership_a_current_claim_is_recoverable_once_its_tree_is_empty() -> TestResult
{
    let t = temp("recover-empty-claim")?;
    let mut tree = spawn_tree(t.path(), true)?;
    let claim = claims::take(t.path(), "p", &tree, "source-host", "browser")?;
    assert!(!claims::clear(t.path(), "p", "source-host")?);
    tree.settle(Duration::from_secs(2))?;
    assert_eq!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Free
    );
    assert!(claims::clear(t.path(), "p", "source-host")?);
    assert!(!claim.is_empty());
    assert!(matches!(claims::read(t.path(), "p"), claims::Claim::Absent));
    Ok(())
}

pub(super) fn session_ownership_a_claim_is_not_released_while_its_own_tree_holds_something()
-> TestResult {
    let t = temp("live-tree-claim-release")?;
    let mut tree = spawn_tree(t.path(), false)?;
    tree.child_mut().wait()?;
    let claim = claims::take(t.path(), "p", &tree, "source-host", "browser")?;
    assert!(!tree.empty()?);
    assert!(!claims::release(t.path(), "p", &claim, &mut tree)?);
    assert_eq!(
        claims::state(&claims::read(t.path(), "p"), "source-host"),
        claims::State::Busy
    );
    tree.settle(Duration::from_secs(2))?;
    assert!(claims::release(t.path(), "p", &claim, &mut tree)?);
    Ok(())
}

pub(super) fn session_ownership_a_failure_before_the_browser_leaves_nothing_owned() -> TestResult {
    let t = temp("pre-browser-failure")?;
    {
        let session = Session::admit(t.path(), "p", "source-host")?;
        drop(session);
    }
    assert!(matches!(claims::read(t.path(), "p"), claims::Claim::Absent));
    let lease = SessionLease::acquire(&SessionLease::path_for(t.path(), "p")?)?;
    drop(lease);
    Ok(())
}

pub(super) fn session_ownership_a_browser_that_was_closed_again_does_not_keep_the_profile()
-> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    struct FinalProof {
        armed: Arc<AtomicBool>,
        failures: AtomicUsize,
    }
    impl Backend for FinalProof {
        fn group_empty(&self, _: i32) -> Option<io::Result<bool>> {
            if self.armed.swap(false, Ordering::SeqCst) {
                self.failures.fetch_add(1, Ordering::SeqCst);
                Some(Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "controlled process-row disappearance at final claim proof",
                )))
            } else {
                None
            }
        }
    }
    let t = temp("closed-browser-profile-free")?;
    let mut session = Session::admit(t.path(), "p", "source-host")?;
    let mut child = command("sleep")?;
    child.stdout(Stdio::null()).stderr(Stdio::null());
    session.spawn(&mut child, "browser")?;
    let armed = Arc::new(AtomicBool::new(false));
    let flag = armed.clone();
    let target = t.path().join("sessions/p.json");
    let hook = Arc::new(FinalProof {
        armed,
        failures: AtomicUsize::new(0),
    });
    numera_core::vault::testing::with_observer(
        move |event| {
            if event.operation == "before-claim-read" && event.path == target {
                flag.store(true, Ordering::SeqCst);
            }
            Ok(numera_core::vault::testing::Action::Continue)
        },
        || with_backend(hook.clone(), || session.finish(Duration::from_secs(2))),
    )?;
    assert_eq!(
        hook.failures.load(Ordering::SeqCst),
        1,
        "final proof fault was never reached"
    );
    drop(session);
    assert!(Session::admit(t.path(), "p", "source-host").is_ok());
    Ok(())
}

pub(super) fn session_ownership_an_inner_session_does_not_answer_for_the_one_around_it()
-> TestResult {
    let t = temp("nested-independent-session")?;
    let mut outer = Session::admit(t.path(), "outer", "source-host")?;
    let mut inner = Session::admit(t.path(), "inner", "source-host")?;
    let mut a = command("sleep")?;
    a.stdout(Stdio::null()).stderr(Stdio::null());
    let mut b = command("sleep")?;
    b.stdout(Stdio::null()).stderr(Stdio::null());
    outer.spawn(&mut a, "outer-browser")?;
    inner.spawn(&mut b, "inner-browser")?;
    inner.finish(Duration::from_secs(2))?;
    assert_eq!(
        claims::state(&claims::read(t.path(), "outer"), "source-host"),
        claims::State::Busy
    );
    outer.finish(Duration::from_secs(2))?;
    Ok(())
}

pub(super) fn owned_tree_a_spawned_session_owns_what_it_starts() -> TestResult {
    let t = temp("native-owned-descendant")?;
    let mut tree = spawn_tree(t.path(), true)?;
    let record = as_record(&tree);
    assert!(recorded_tree::verified(&record));
    assert!(!tree.empty()?);
    let descendant: u32 = fs::read_to_string(t.path().join("descendant"))?.parse()?;
    assert!(identity::alive(descendant, None)?);
    tree.settle(Duration::from_secs(2))?;
    assert!(tree.empty()?);
    assert!(recorded_tree::empty(&record)?);
    natural_refinement::current_identity_control()?;
    Ok(())
}

pub(super) fn owned_tree_the_tree_survives_its_leader() -> TestResult {
    let t = temp("native-owned-descendant")?;
    let mut tree = spawn_tree(t.path(), false)?;
    let record = as_record(&tree);
    assert!(recorded_tree::verified(&record));
    assert!(!tree.empty()?);
    let descendant: u32 = fs::read_to_string(t.path().join("descendant"))?.parse()?;
    assert!(identity::alive(descendant, None)?);
    tree.child_mut().wait()?;
    assert!(
        !tree.empty()?,
        "tree lost its live descendant when the leader exited"
    );
    assert!(recorded_tree::owned(&record)?);
    tree.settle(Duration::from_secs(2))?;
    assert!(tree.empty()?);
    assert!(recorded_tree::empty(&record)?);
    settlement_policy_controls();
    natural_refinement::controls()?;
    Ok(())
}

pub(super) fn owned_tree_ending_a_session_ends_the_whole_tree() -> TestResult {
    let t = temp("native-owned-descendant")?;
    let mut tree = spawn_tree(t.path(), false)?;
    let record = as_record(&tree);
    assert!(recorded_tree::verified(&record));
    assert!(!tree.empty()?);
    let descendant: u32 = fs::read_to_string(t.path().join("descendant"))?.parse()?;
    assert!(identity::alive(descendant, None)?);
    tree.child_mut().wait()?;
    assert!(
        !tree.empty()?,
        "tree lost its live descendant when the leader exited"
    );
    assert!(recorded_tree::owned(&record)?);
    tree.settle(Duration::from_secs(2))?;
    assert!(tree.empty()?);
    assert!(recorded_tree::empty(&record)?);
    Ok(())
}

#[cfg(unix)]
pub(super) fn owned_tree_the_tree_is_not_the_engines_own_process_group() -> TestResult {
    let t = temp("distinct-kernel-tree")?;
    let mut tree = spawn_tree(t.path(), true)?;
    let record = tree.record();
    assert_ne!(record["pid"], json!(std::process::id()));
    #[cfg(unix)]
    {
        #[allow(unsafe_code)]
        let own_group = unsafe { libc::getpgrp() };
        assert_ne!(record["tree"]["group"], json!(own_group));
    }
    tree.settle(Duration::from_secs(2))?;
    Ok(())
}

pub(super) fn owned_tree_an_unverified_tree_is_never_signalled() -> TestResult {
    let t = temp("unverified-tree-no-signal")?;
    let mut tree = spawn_tree(t.path(), true)?;
    let mut record = as_record(&tree);
    record["pidToken"] = Value::Null;
    record["tree"] = json!({"kind":"","group":null});
    assert!(!recorded_tree::verified(&record));
    assert!(recorded_tree::settle(&record, Duration::from_millis(20)).is_err());
    assert!(!tree.empty()?, "unverified record killed a live child");
    tree.settle(Duration::from_secs(2))?;
    Ok(())
}
