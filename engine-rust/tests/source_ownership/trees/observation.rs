use crate::*;

#[cfg(target_os = "linux")]
pub(super) fn posix_observation_errors_real_running_child_is_not_declared_gone_when_its_stat_is_unreadable_3fdba35f()
-> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    struct Fault {
        pid: u32,
    }
    impl Backend for Fault {
        fn stat(&self, path: &Path) -> Option<io::Result<String>> {
            (path == Path::new("/proc").join(self.pid.to_string()).join("stat"))
                .then(|| Err(io::Error::from_raw_os_error(13)))
        }
    }
    let t = temp("real-child-stat-refusal")?;
    let mut tree = spawn_tree(t.path(), true)?;
    let record = tree.record();
    let result = with_backend(Arc::new(Fault { pid: tree.pid() }), || {
        numera_core::ownership::tree::record_empty(&record)
    });
    assert!(!matches!(result, Ok(true)));
    assert!(tree.child_mut().try_wait()?.is_none());
    tree.settle(Duration::from_secs(2))?;
    Ok(())
}

#[cfg(target_os = "linux")]
pub(super) fn posix_observation_errors_real_running_child_is_not_declared_gone_when_its_stat_is_unreadable_ef2d127d()
-> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    struct Fault {
        pid: u32,
    }
    impl Backend for Fault {
        fn stat(&self, path: &Path) -> Option<io::Result<String>> {
            (path == Path::new("/proc").join(self.pid.to_string()).join("stat"))
                .then(|| Err(io::Error::from_raw_os_error(5)))
        }
    }
    let t = temp("real-child-stat-refusal")?;
    let mut tree = spawn_tree(t.path(), true)?;
    let record = tree.record();
    let result = with_backend(Arc::new(Fault { pid: tree.pid() }), || {
        numera_core::ownership::tree::record_empty(&record)
    });
    assert!(!matches!(result, Ok(true)));
    assert!(tree.child_mut().try_wait()?.is_none());
    tree.settle(Duration::from_secs(2))?;
    Ok(())
}

#[cfg(target_os = "linux")]
pub(super) fn posix_observation_errors_bad_stat_text_is_unknown_not_a_zombie() -> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    struct Fault {
        pid: u32,
    }
    impl Backend for Fault {
        fn stat(&self, path: &Path) -> Option<io::Result<String>> {
            (path == Path::new("/proc").join(self.pid.to_string()).join("stat"))
                .then(|| Ok("incomplete stat".into()))
        }
    }
    let t = temp("real-child-stat-malformed")?;
    let mut tree = spawn_tree(t.path(), true)?;
    let record = tree.record();
    let result = with_backend(Arc::new(Fault { pid: tree.pid() }), || {
        numera_core::ownership::tree::record_empty(&record)
    });
    assert!(!matches!(result, Ok(true)));
    assert!(tree.child_mut().try_wait()?.is_none());
    tree.settle(Duration::from_secs(2))?;
    Ok(())
}

#[cfg(target_os = "linux")]
pub(super) fn posix_observation_errors_process_table_listing_failure_is_unknown() -> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    struct Fault(PathBuf);
    impl Backend for Fault {
        fn procfs_root(&self) -> Option<PathBuf> {
            Some(self.0.clone())
        }
    }
    let t = temp("process-table-listing-error")?;
    let missing = t.path().join("not-a-directory");
    fs::write(&missing, b"obstruction")?;
    let result = with_backend(Arc::new(Fault(missing)), || {
        numera_core::ownership::tree::record_empty(
            &json!({"tree":{"kind":"pgid","group":123456789}}),
        )
    });
    assert!(result.is_err());
    Ok(())
}

#[cfg(target_os = "linux")]
pub(super) fn posix_observation_errors_disappearing_procfs_entry_is_not_an_observation_error()
-> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    struct Fault(PathBuf);
    impl Backend for Fault {
        fn procfs_root(&self) -> Option<PathBuf> {
            Some(self.0.clone())
        }
    }
    let t = temp("disappeared-process-stat")?;
    fs::create_dir(t.path().join("101"))?;
    let result = with_backend(Arc::new(Fault(t.path().into())), || {
        numera_core::ownership::tree::record_empty(&json!({"tree":{"kind":"pgid","group":123}}))
    });
    assert!(result?);
    Ok(())
}

pub(super) fn process_observation_errors_only_esrch_proves_the_group_gone_a68a6ebf() -> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    struct Fault;
    impl Backend for Fault {
        fn group_empty(&self, _: i32) -> Option<io::Result<bool>> {
            Some(Err(io::Error::from_raw_os_error(22)))
        }
    }
    let t = temp("native-kernel-group-error")?;
    let mut tree = spawn_tree(t.path(), true)?;
    let result = with_backend(Arc::new(Fault), || {
        numera_core::ownership::tree::record_empty(&tree.record())
    });
    assert!(
        result.is_err(),
        "unknown group observation was called empty"
    );
    assert!(
        !tree.empty()?,
        "fixture killed its real group before acceptance"
    );
    tree.settle(Duration::from_secs(2))?;
    Ok(())
}

pub(super) fn process_observation_errors_only_esrch_proves_the_group_gone_fdd16eb6() -> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    struct Fault;
    impl Backend for Fault {
        fn group_empty(&self, _: i32) -> Option<io::Result<bool>> {
            Some(Err(io::Error::from_raw_os_error(5)))
        }
    }
    let t = temp("native-kernel-group-error")?;
    let mut tree = spawn_tree(t.path(), true)?;
    let result = with_backend(Arc::new(Fault), || {
        numera_core::ownership::tree::record_empty(&tree.record())
    });
    assert!(
        result.is_err(),
        "unknown group observation was called empty"
    );
    assert!(
        !tree.empty()?,
        "fixture killed its real group before acceptance"
    );
    tree.settle(Duration::from_secs(2))?;
    Ok(())
}

pub(super) fn process_observation_errors_only_esrch_proves_the_group_gone_2768196b() -> TestResult {
    let t = temp("healthy-owned-group")?;
    let mut tree = spawn_tree(t.path(), true)?;
    assert!(!tree.empty()?);
    tree.settle(Duration::from_secs(2))?;
    assert!(tree.empty()?);
    Ok(())
}

pub(super) fn process_observation_errors_only_esrch_proves_the_group_gone_7ac8d0a2() -> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    struct Fault;
    impl Backend for Fault {
        fn group_empty(&self, _: i32) -> Option<io::Result<bool>> {
            Some(Err(io::Error::from_raw_os_error(1)))
        }
    }
    let t = temp("native-kernel-group-error")?;
    let mut tree = spawn_tree(t.path(), true)?;
    let result = with_backend(Arc::new(Fault), || {
        numera_core::ownership::tree::record_empty(&tree.record())
    });
    assert!(
        result.is_err(),
        "unknown group observation was called empty"
    );
    assert!(
        !tree.empty()?,
        "fixture killed its real group before acceptance"
    );
    tree.settle(Duration::from_secs(2))?;
    Ok(())
}

pub(super) fn process_observation_errors_only_esrch_proves_the_group_gone_86d90d7c() -> TestResult {
    let t = temp("healthy-owned-group")?;
    let mut tree = spawn_tree(t.path(), true)?;
    assert!(!tree.empty()?);
    tree.settle(Duration::from_secs(2))?;
    assert!(tree.empty()?);
    Ok(())
}

#[cfg(unix)]
pub(super) fn posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_fe6fb04d()
-> TestResult {
    let t = temp("native-process-row-integrity")?;
    fs::create_dir(t.path().join("123"))?;
    fs::write(t.path().join("123/stat"), "123 (fixture) S 1 123")?;
    let observed = fixture_row_empty(t.path(), 789, false);
    assert!(!matches!(observed, Ok(true)));
    Ok(())
}

#[cfg(unix)]
pub(super) fn posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_c112a7f1()
-> TestResult {
    let t = temp("native-process-row-integrity")?;
    fs::create_dir(t.path().join("101"))?;
    fs::write(t.path().join("101/stat"), "incomplete stat")?;
    let observed = fixture_row_empty(t.path(), 123, true);
    assert!(!matches!(observed, Ok(true)));
    Ok(())
}

#[cfg(unix)]
pub(super) fn posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_ca03908d()
-> TestResult {
    let t = temp("native-process-row-integrity")?;
    fs::create_dir(t.path().join("123"))?;
    fs::write(t.path().join("123/stat"), "123 (fixture) Z 1 123")?;
    let observed = fixture_row_empty(t.path(), 123, true);
    assert!(matches!(observed, Ok(true)));
    Ok(())
}

#[cfg(unix)]
pub(super) fn posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_612fc93e()
-> TestResult {
    let t = temp("native-process-row-integrity")?;
    fs::create_dir(t.path().join("123"))?;
    fs::write(t.path().join("123/stat"), "123 (fixture) Z+ 1 123")?;
    let observed = fixture_row_empty(t.path(), 123, true);
    assert!(matches!(observed, Ok(true)));
    Ok(())
}

#[cfg(unix)]
pub(super) fn posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_dfe34cc5()
-> TestResult {
    let t = temp("native-process-row-integrity")?;
    fs::create_dir(t.path().join("123"))?;
    fs::write(t.path().join("123/stat"), "123 (fixture) S 1 123")?;
    let observed = fixture_row_empty(t.path(), 123, true);
    assert!(!matches!(observed, Ok(true)));
    Ok(())
}

#[cfg(unix)]
pub(super) fn posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_3eaa024c()
-> TestResult {
    let t = temp("native-process-row-integrity")?;
    fs::create_dir(t.path().join("123"))?;
    fs::write(t.path().join("123/stat"), "123 (fixture) S 1 0")?;
    let observed = fixture_row_empty(t.path(), 123, true);
    assert!(!matches!(observed, Ok(true)));
    Ok(())
}

#[cfg(unix)]
pub(super) fn posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_3ecfa790()
-> TestResult {
    let t = temp("native-process-row-integrity")?;
    fs::create_dir(t.path().join("987"))?;
    fs::write(t.path().join("987/stat"), "987 (fixture) S 1 987")?;
    let observed = fixture_row_empty(t.path(), 123, true);
    assert!(matches!(observed, Ok(true)));
    Ok(())
}

#[cfg(unix)]
pub(super) fn posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_8c22ac29()
-> TestResult {
    let t = temp("native-process-row-integrity")?;
    fs::create_dir(t.path().join("101"))?;
    fs::write(t.path().join("101/stat"), "incomplete stat")?;
    let observed = fixture_row_empty(t.path(), 123, false);
    assert!(!matches!(observed, Ok(true)));
    Ok(())
}

#[cfg(unix)]
pub(super) fn posix_observation_errors_probe_disappearance_and_permission_controls_1b2e813d()
-> TestResult {
    assert!(numera_core::ownership::tree::record_empty(
        &json!({"tree":{"kind":"pgid","group":i32::MAX}})
    )?);
    Ok(())
}

#[cfg(unix)]
pub(super) fn posix_observation_errors_probe_disappearance_and_permission_controls_743549ca()
-> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    struct Fault;
    impl Backend for Fault {
        fn group_empty(&self, _: i32) -> Option<io::Result<bool>> {
            Some(Err(io::Error::from_raw_os_error(13)))
        }
    }
    let result = with_backend(Arc::new(Fault), || {
        numera_core::ownership::tree::record_empty(&json!({"tree":{"kind":"pgid","group":123}}))
    });
    assert!(!matches!(result, Ok(true)));
    Ok(())
}
