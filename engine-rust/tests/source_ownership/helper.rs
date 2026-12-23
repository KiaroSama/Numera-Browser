//! Compiled native subprocess fixture. It invokes the real public ownership and
//! storage APIs, and uses files for deterministic cross-process rendezvous.
use numera_core::{
    ownership::{session::Session, tree::OwnedTree},
    storage::{
        config::ConfigStore,
        locks::{DataLock, SessionLease},
    },
};
use std::{
    fs,
    io::{self, BufRead, Write},
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
#[path = "helper/cleanup_and_receipts.rs"]
mod cleanup_and_receipts;
#[path = "helper/fd_and_adapter.rs"]
mod fd_and_adapter;
#[path = "helper/lock_modes.rs"]
mod lock_modes;
#[path = "helper/process_modes.rs"]
mod process_modes;
#[path = "../common/windows_handle_diagnostics.rs"]
mod windows_handle_diagnostics;
pub(super) fn descriptors() -> io::Result<usize> {
    #[cfg(unix)]
    {
        fs::read_dir(if cfg!(target_os = "linux") {
            Path::new("/proc/self/fd")
        } else {
            Path::new("/dev/fd")
        })
        .map(|entries| entries.count())
    }
    #[cfg(windows)]
    {
        unsafe extern "system" {
            fn GetCurrentProcess() -> *mut std::ffi::c_void;
            fn GetProcessHandleCount(process: *mut std::ffi::c_void, count: *mut u32) -> i32;
        }
        let mut count = 0u32;
        // SAFETY: borrowed pseudo-handle and a valid initialized scalar output.
        if unsafe { GetProcessHandleCount(GetCurrentProcess(), &mut count) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(count as usize)
    }
}
pub(super) fn wait(path: &Path) -> io::Result<()> {
    let end = Instant::now() + Duration::from_secs(30);
    while !path.is_file() {
        if Instant::now() >= end {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "Fixture rendezvous expired",
            ));
        }
        thread::sleep(Duration::from_millis(5));
    }
    Ok(())
}
fn run() -> Result<i32, Box<dyn std::error::Error>> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args
        .first()
        .is_some_and(|argument| argument == "--data-dir")
    {
        if args.len() < 3 {
            return Err(io::Error::other("fixture data-root argument is incomplete").into());
        }
        args.drain(..2);
    }
    if args.is_empty() {
        return fd_and_adapter::adapter(&std::env::current_dir()?);
    }
    let mode = args[0].as_str();
    if let Some(result) = process_modes::dispatch(mode, &args) {
        return result;
    }
    if let Some(result) = lock_modes::dispatch(mode, &args) {
        return result;
    }
    match mode {
        "receipt-run" => cleanup_and_receipts::receipt_run(Path::new(&args[1]), &args[2]),
        "fd-pipe-failure" => fd_and_adapter::fd_pipe_failure(&args[1]),
        "fd-failure" => fd_and_adapter::fd_failure(Path::new(&args[1])),
        "fd-capture" => {
            fd_and_adapter::fd_capture(args.get(1).is_some_and(|value| value == "timeout"))
        }
        "adapter" => fd_and_adapter::adapter(
            args.get(1)
                .map(Path::new)
                .unwrap_or(&std::env::current_dir()?),
        ),
        "cancellation-error" => cleanup_and_receipts::cancellation_error(Path::new(&args[1])),
        #[cfg(unix)]
        "uncertain-spawn" => cleanup_and_receipts::uncertain_spawn(Path::new(&args[1])),
        #[cfg(windows)]
        "forced-cleanup-drop" => cleanup_and_receipts::forced_cleanup_drop(Path::new(&args[1])),
        _ => Err(io::Error::other("Unknown native fixture mode").into()),
    }
}
fn main() {
    if let Some(path) = std::env::var_os("NUMERA_NATIVE_SUPERVISE") {
        match numera_core::job_supervisor::run_internal(Path::new(&path)) {
            Ok(code) => std::process::exit(code),
            Err(error) => {
                eprintln!("Native fixture supervisor failed: {error}");
                std::process::exit(111);
            }
        }
    }
    if let Some(path) = std::env::var_os("NUMERA_NATIVE_JOB_GATE") {
        if let Err(error) = numera_core::job_supervisor::await_gate(Path::new(&path)) {
            eprintln!("Native fixture gate failed: {error}");
            std::process::exit(111);
        }
        // SAFETY: this isolated fixture has not started any worker threads.
        // Descendants must not reuse a command admission gate already consumed.
        unsafe { std::env::remove_var("NUMERA_NATIVE_JOB_GATE") };
    }
    match run() {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(111)
        }
    }
}
