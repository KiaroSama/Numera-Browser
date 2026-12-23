use super::*;

pub(super) fn assert_failed_cleanup(
    op_input: &str,
    winerror: Option<u32>,
    expected_op: &str,
    expected_winerror: &str,
) -> Result<()> {
    let t = Temp::new()?;
    let owned = t.path().join("owned-input");
    let fixture = Fixture::create(&owned)?;
    let retained = owned.join("private-fixture-file");
    let outside = t.path().join("outside");
    fs::write(&retained, b"retained fixture bytes")?;
    fs::write(&outside, b"outside bytes")?;
    let mut messages = Vec::new();
    let mut failures = 0;
    let result = remove_owned_with(
        fixture.path(),
        |event, path| {
            if event == CleanupOperation::Islink && path == retained {
                failures += 1;
                return Err(CleanupFault {
                    operation: CleanupOperation::from_name(op_input),
                    error: io::Error::from_raw_os_error(13),
                    winerror,
                });
            }
            Ok(())
        },
        |d| messages.push(d.to_string()),
    );
    let error = result.err().ok_or("cleanup fault swallowed")?;
    assert_eq!(error.raw_os_error(), Some(13));
    assert_eq!(failures, 1);
    assert_eq!(fs::read(&retained)?, b"retained fixture bytes");
    assert_eq!(fs::read(outside)?, b"outside bytes");
    assert_eq!(messages.len(), 1);
    let message = &messages[0];
    assert!(message.contains(&format!(
        "Owned temp cleanup failed operation={expected_op}"
    )));
    assert!(message.contains("errno=13"));
    assert!(message.contains(&format!("winerror={expected_winerror}")));
    assert!(message.contains("kind=file"));
    assert!(message.contains("readonly=false"));
    assert!(message.contains("reparse=false"));
    for forbidden in [
        owned.to_string_lossy().as_ref(),
        retained.to_string_lossy().as_ref(),
        "private-operation",
        "retained fixture bytes",
        "Permission denied",
    ] {
        assert!(!message.contains(forbidden));
    }
    Ok(())
}

pub(super) fn assert_timeout_trigger(
    mode: &str,
    unsettled: bool,
    wall_secs: u64,
    idle_secs: u64,
    wall_expired: &str,
    idle_expired: &str,
) -> Result<()> {
    let t = Temp::new()?;
    let owned = t.path().join("retained-input");
    let fixture = Fixture::create(&owned)?;
    fs::write(owned.join("payload"), b"unchanged diagnostic fixture")?;
    let h = helper()?;
    let captured = execute(command(&h, "resource-worker").arg(&owned).arg(mode), None)?;
    assert_eq!(captured.exit, 0, "{}", captured.stderr);
    let result = ci::decode(captured.stdout.as_bytes())?;
    let evidence: numera_core::ownership::resources::ResourceEvidence =
        serde_json::from_value(result["evidence"].clone())?;
    assert_eq!(evidence.clean(), !unsettled);
    let resources = if result["ok"] == true {
        Ok(evidence)
    } else {
        Err(numera_core::ownership::resources::ResourceFailure::Residual(evidence))
    };
    let timeout = TimeoutObservation {
        elapsed: Duration::from_secs(6),
        silence: Duration::from_secs(6),
        wall: Duration::from_secs(wall_secs),
        idle: Duration::from_secs(idle_secs),
    };
    let expected = timeout.message();
    assert!(expected.contains(&format!("wall_expired={wall_expired}")));
    assert!(expected.contains(&format!("idle_expired={idle_expired}")));
    let mut messages = Vec::new();
    let result = finish_timeout(fixture, timeout, resources, |message| {
        messages.push(message)
    });
    assert!(result.is_err());
    assert_eq!(messages[0], expected);
    assert_eq!(messages[1], "Owned verification phase=settle-tree");
    assert!(!messages[0].contains(&owned.to_string_lossy().into_owned()));
    assert!(!messages[0].contains("synthetic-command"));
    if unsettled {
        assert!(
            result
                .err()
                .ok_or("lost resource refusal")?
                .to_string()
                .contains("Native resource cleanup failed")
        );
        assert_eq!(
            fs::read(owned.join("payload"))?,
            b"unchanged diagnostic fixture"
        );
    } else {
        assert_eq!(
            result.err().ok_or("lost timeout")?.to_string(),
            "Migration command exceeded wall/idle budget"
        );
        assert!(!owned.exists());
    }
    Ok(())
}
