use crate::*;

pub(super) fn dispatch(
    mode: &str,
    args: &[String],
) -> Option<Result<i32, Box<dyn std::error::Error>>> {
    if !matches!(
        mode,
        "lock-renderer"
            | "lock-browser"
            | "lock"
            | "hold-lock"
            | "hold-lease"
            | "config"
            | "cross-write"
            | "session"
            | "owned-exit"
    ) {
        return None;
    }
    Some(dispatch_inner(mode, args))
}

fn dispatch_inner(mode: &str, args: &[String]) -> Result<i32, Box<dyn std::error::Error>> {
    match mode {
        "lock-renderer" => {
            let root = Path::new(&args[1]);
            let lock = DataLock::new(root.join("renderer.lock"))?;
            let _guard = lock.acquire(Duration::from_secs(1))?;
            fs::write(root.join("renderer-pid"), std::process::id().to_string())?;
            thread::sleep(Duration::from_secs(30));
            Ok(0)
        }
        "lock-browser" => {
            let root = Path::new(&args[1]);
            let lock = DataLock::new(root.join("browser.lock"))?;
            let _guard = lock.acquire(Duration::from_secs(1))?;
            let mut renderer = Command::new(std::env::current_exe()?)
                .arg("lock-renderer")
                .arg(root)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?;
            wait(&root.join("renderer-pid"))?;
            let _ = renderer.try_wait()?;
            fs::write(root.join("browser-pid"), std::process::id().to_string())?;
            thread::sleep(Duration::from_secs(30));
            Ok(0)
        }
        "lock" => {
            let lock = DataLock::new(args[1].clone().into())?;
            match lock.acquire(Duration::from_millis(60)) {
                Ok(_guard) => println!("entered"),
                Err(error) if error.kind() == io::ErrorKind::TimedOut => println!("timeout"),
                Err(error) => return Err(error.into()),
            };
            Ok(0)
        }
        "hold-lock" => {
            let lock = DataLock::new(args[1].clone().into())?;
            let _guard = lock.acquire(Duration::from_secs(3))?;
            fs::write(&args[2], b"held")?;
            wait(Path::new(&args[3]))?;
            Ok(0)
        }
        "hold-lease" => {
            let path = SessionLease::path_for(Path::new(&args[1]), &args[2])?;
            let _lease = SessionLease::acquire(&path)?;
            fs::write(&args[3], b"held")?;
            wait(Path::new(&args[4]))?;
            Ok(0)
        }
        "config" => {
            let root = Path::new(&args[1]);
            wait(Path::new(&args[3]))?;
            let store = ConfigStore::new(root.into());
            for n in 0..8 {
                store.set(&format!("{}-{n}", args[2]), n.into())?;
            }
            Ok(0)
        }
        "cross-write" => {
            let root = Path::new(&args[1]);
            let who: usize = args[2].parse()?;
            fs::write(root.join(format!("writer-ready-{who}")), b"ready")?;
            wait(Path::new(&args[3]))?;
            let repo = numera_core::storage::repo::ProfileRepo::new(root.into(), None);
            match args[4].as_str() {
                "profile" => {
                    repo.edit(
                        &format!("p{who}"),
                        |profile| {
                            profile.notes = format!("w{who}");
                            Ok(None)
                        },
                        1001.0,
                    )?;
                }
                "pool" => {
                    numera_core::storage::pool::ProxyPool::new(root.into(), None).add_many(vec![serde_json::json!({"type":"HTTP","host":format!("10.0.0.{who}"),"port":"8080","user":"source-user","pass":"source-secret"})])?;
                }
                "schedule" => {
                    numera_core::storage::schedules::ScheduleStore::new(root.into()).add(
                        &format!("w{who}"),
                        serde_json::json!({"everyHours":6,"minutes":30}),
                        Some(1001.0),
                    )?;
                }
                "vault" if who == 0 => {
                    let mut repo = repo;
                    let pause_root = root.to_owned();
                    numera_core::vault::testing::with_observer(
                        move |event| {
                            if event.operation == "before-migration" {
                                fs::write(pause_root.join("migration-active"), b"held")?;
                                wait(&pause_root.join("editor-started"))?;
                            }
                            Ok(numera_core::vault::testing::Action::Continue)
                        },
                        || repo.enable_vault("source-master"),
                    )?;
                }
                "vault" => {
                    wait(&root.join("migration-active"))?;
                    fs::write(root.join("editor-started"), b"trying")?;
                    let result = repo.edit(
                        "p3",
                        |profile| {
                            profile.notes = "edited".into();
                            Ok(None)
                        },
                        1001.0,
                    );
                    // A locked writer may refuse; it must never put plaintext
                    // back into the generation committed by the migration.
                    fs::write(
                        root.join("editor-outcome"),
                        if result.is_ok() {
                            b"written".as_slice()
                        } else {
                            b"refused".as_slice()
                        },
                    )?;
                }
                _ => return Err(io::Error::other("Unknown cross-process store fixture").into()),
            }
            Ok(0)
        }
        "session" => {
            let root = Path::new(&args[1]);
            let mut session = Session::admit(root, &args[2], "source-host")?;
            let mut command = Command::new(std::env::current_exe()?);
            command
                .arg("tree")
                .arg(root)
                .arg("hold")
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            session.spawn(&mut command, "source-browser")?;
            wait(&root.join("leader"))?;
            fs::write(root.join("session-ready"), b"ready")?;
            wait(&root.join("release"))?;
            session.finish(Duration::from_secs(2))?;
            Ok(0)
        }
        "owned-exit" => {
            let mut command = Command::new(std::env::current_exe()?);
            command
                .arg("sleep")
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            let mut tree = OwnedTree::spawn(&mut command)?;
            println!("{}", tree.pid());
            tree.settle(Duration::from_secs(2))?;
            Ok(0)
        }
        _ => unreachable!("guarded by dispatch"),
    }
}
