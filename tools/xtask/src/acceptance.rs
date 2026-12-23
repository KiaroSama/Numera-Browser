//! Native acceptance commands share bounded process, HTTP and retained-evidence
//! boundaries with the source regression tests. Optional parser acceptance uses
//! the production installer rather than constructing a runtime fixture.
use crate::ci::{self, Result, fail};
use numera_core::ownership::{capture::Pipe, tree::OwnedTree, unit_report};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, BufRead, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};
#[path = "acceptance_scrapling.rs"]
pub mod scrapling;

mod cleanup;
mod commands;
pub use cleanup::{
    CleanupDiagnostic, CleanupFault, CleanupOperation, TimeoutObservation, finish_timeout,
    remove_owned_with, verify_modules,
};
pub use commands::{
    NativePhases, command, export_native, export_value, library_sources, locked_dependencies,
    native_phase, reject_ignored_library, run, run_phase,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecutePhase {
    Spawn,
    Record,
    Communicate,
    Decode,
    Settle,
    Wait,
    Close,
}
pub struct Captured {
    pub exit: i32,
    pub stdout: String,
    pub stderr: String,
}
/// Observers may fail closed (for example a durable receipt sink failing). Even
/// then the original tree is settled and every pipe closed before return.
pub fn execute_observed(
    command: &mut Command,
    input: Option<&[u8]>,
    parent: Option<&Path>,
    observe: impl FnMut(ExecutePhase, &Value) -> io::Result<()>,
) -> Result<Captured> {
    execute_observed_within(command, input, parent, Duration::from_secs(15), observe)
}
pub fn execute_observed_within(
    command: &mut Command,
    input: Option<&[u8]>,
    parent: Option<&Path>,
    budget: Duration,
    mut observe: impl FnMut(ExecutePhase, &Value) -> io::Result<()>,
) -> Result<Captured> {
    if input.is_some_and(|v| v.len() > 4096) {
        return fail("Acceptance stdin exceeds its atomic pipe bound");
    }
    observe(ExecutePhase::Spawn, &Value::Null)?;
    let attempt = parent.map(unit_report::begin_at).transpose()?;
    command
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut tree = OwnedTree::spawn(command)?;
    let record = tree.record();
    let mut pipes = [None, None];
    let result = (|| -> Result<Captured> {
        observe(ExecutePhase::Record, &record)?;
        if let (Some(parent), Some(attempt)) = (parent, attempt.as_deref()) {
            unit_report::record_at(parent, &record, attempt)?;
        }
        pipes = [
            Some(Pipe::Out(
                tree.child_mut()
                    .stdout
                    .take()
                    .ok_or("Captured stdout missing")?,
            )),
            Some(Pipe::Err(
                tree.child_mut()
                    .stderr
                    .take()
                    .ok_or("Captured stderr missing")?,
            )),
        ];
        for pipe in pipes.iter().flatten() {
            pipe.prepare()?;
        }
        observe(ExecutePhase::Communicate, &record)?;
        if let Some(input) = input {
            let mut stdin = tree
                .child_mut()
                .stdin
                .take()
                .ok_or("Captured stdin missing")?;
            stdin.write_all(input)?;
            drop(stdin);
        }
        let mut output = [Vec::new(), Vec::new()];
        let end = Instant::now() + budget;
        let mut buf = [0; 8192];
        let exit = loop {
            let status = tree.child_mut().try_wait()?;
            if pipes.iter().all(Option::is_none)
                && let Some(status) = status
            {
                break status.code().unwrap_or(-1);
            }
            if Instant::now() >= end {
                return fail("Acceptance command exceeded its communication budget");
            }
            let mut progress = false;
            for (index, slot) in pipes.iter_mut().enumerate() {
                let Some(pipe) = slot.as_mut() else { continue };
                match pipe.available(&mut buf)? {
                    Some(0) => {
                        *slot = None;
                        progress = true;
                    }
                    Some(count) => {
                        if output[0].len() + output[1].len() + count > 1_048_576 {
                            return fail("Acceptance output exceeds its bound");
                        }
                        output[index].extend_from_slice(&buf[..count]);
                        progress = true;
                    }
                    None => {}
                }
            }
            if !progress {
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        observe(ExecutePhase::Decode, &record)?;
        Ok(Captured {
            exit,
            stdout: String::from_utf8(std::mem::take(&mut output[0]))?,
            stderr: String::from_utf8(std::mem::take(&mut output[1]))?,
        })
    })();
    let cleanup_observation = observe(ExecutePhase::Settle, &record);
    let settled = tree.settle(Duration::from_secs(4));
    let cleanup = (|| -> Result<()> {
        cleanup_observation?;
        settled?;
        observe(ExecutePhase::Wait, &record)?;
        let end = Instant::now() + Duration::from_secs(5);
        while tree.child_mut().try_wait()?.is_none() {
            if Instant::now() >= end {
                return fail("Acceptance command did not reap");
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        Ok(())
    })();
    drop(pipes);
    drop(tree.child_mut().stdin.take());
    drop(tree.child_mut().stdout.take());
    drop(tree.child_mut().stderr.take());
    let closed = observe(ExecutePhase::Close, &record);
    cleanup?;
    closed?;
    result
}
pub fn execute(command: &mut Command, input: Option<&[u8]>) -> Result<Captured> {
    execute_observed(command, input, None, |_, _| Ok(()))
}
pub fn execute_within(
    command: &mut Command,
    input: Option<&[u8]>,
    budget: Duration,
) -> Result<Captured> {
    execute_observed_within(command, input, None, budget, |_, _| Ok(()))
}

fn finite(value: &Value) -> bool {
    match value {
        Value::Number(n) => {
            let raw = n.to_string();
            let digits = raw.strip_prefix('-').unwrap_or(&raw);
            (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
                || n.as_f64().is_some_and(f64::is_finite)
        }
        Value::Array(a) => a.iter().all(finite),
        Value::Object(o) => o.values().all(finite),
        _ => true,
    }
}
pub fn require_equal(observed: &Value, expected: &Value, label: &str) -> Result<()> {
    if !finite(observed) || !finite(expected) {
        return fail("Replay contains a nonfinite number");
    }
    // JSON values preserve booleans, integer/float kinds, complete key sets and
    // array order. Object storage order is immaterial.
    if observed != expected {
        return fail(format!(
            "Cross-runtime fixture differs: {}",
            if label.len() <= 64
                && label
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || " -_".contains(c))
            {
                label
            } else {
                "fixture"
            }
        ));
    }
    Ok(())
}
pub fn require_http_profile(
    observed: &Value,
    expected: &Value,
    started: f64,
    finished: f64,
) -> Result<()> {
    for key in ["created_at", "updated_at"] {
        let n = observed[key]
            .as_f64()
            .ok_or("HTTP replay derived timestamp is invalid")?;
        if !n.is_finite()
            || !started.is_finite()
            || !finished.is_finite()
            || n < started
            || n > finished
        {
            return fail("HTTP replay derived timestamp is invalid");
        }
    }
    let stable = |v: &Value| -> Result<Value> {
        let mut v = v
            .as_object()
            .ok_or("HTTP replay profile is not an object")?
            .clone();
        v.remove("created_at");
        v.remove("updated_at");
        Ok(Value::Object(v))
    };
    require_equal(&stable(observed)?, &stable(expected)?, "HTTP profile")
}

pub struct Response {
    pub status: u16,
    pub headers: BTreeMap<String, Value>,
    pub body: Value,
}
struct DeadlineReader {
    stream: TcpStream,
    end: Instant,
}
impl Read for DeadlineReader {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let remaining = self.end.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "HTTP acceptance response exceeded its budget",
            ));
        }
        self.stream.set_read_timeout(Some(remaining))?;
        self.stream.read(bytes)
    }
}
fn line(reader: &mut impl BufRead, remaining: &mut usize) -> io::Result<Vec<u8>> {
    let mut row = Vec::new();
    let read = reader
        .take((*remaining as u64) + 1)
        .read_until(b'\n', &mut row)?;
    if read == 0 || read > *remaining || !row.ends_with(b"\r\n") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid HTTP acceptance framing",
        ));
    }
    *remaining -= read;
    row.truncate(row.len() - 2);
    Ok(row)
}
pub fn request(
    port: u16,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: Option<&Value>,
) -> Result<Response> {
    request_within(port, method, path, token, body, Duration::from_secs(2))
}

pub fn request_within(
    port: u16,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: Option<&Value>,
    budget: Duration,
) -> Result<Response> {
    if budget.is_zero() || budget > Duration::from_secs(60) {
        return fail("HTTP acceptance requires a positive budget no longer than sixty seconds");
    }
    let end = Instant::now() + budget;
    if !["GET", "HEAD", "POST", "PUT", "DELETE", "PATCH", "OPTIONS"].contains(&method)
        || !path.starts_with('/')
        || path.chars().any(|c| c.is_control() || c == ' ')
        || token.is_some_and(|s| s.chars().any(char::is_control))
    {
        return fail("Invalid HTTP acceptance request metadata");
    }
    let payload = body
        .map(|value| {
            if !finite(value) {
                return fail("HTTP acceptance body contains nonfinite values");
            }
            Ok(serde_json::to_vec(value)?)
        })
        .transpose()?;
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = TcpStream::connect_timeout(&address, budget.min(Duration::from_secs(2)))?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(budget.min(Duration::from_secs(2))))?;
    let mut headers =
        format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n");
    if let Some(token) = token {
        headers.push_str(&format!("Authorization: Bearer {token}\r\n"));
    }
    if let Some(payload) = &payload {
        headers.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            payload.len()
        ));
    }
    headers.push_str("\r\n");
    stream.write_all(headers.as_bytes())?;
    if let Some(payload) = payload {
        stream.write_all(&payload)?;
    }
    let mut reader = io::BufReader::new(DeadlineReader { stream, end });
    let mut bound = 16384;
    let status = line(&mut reader, &mut bound)?;
    let status = std::str::from_utf8(&status)?
        .split(' ')
        .nth(1)
        .ok_or("HTTP status missing")?
        .parse::<u16>()?;
    let mut all = BTreeMap::<String, String>::new();
    loop {
        let row = line(&mut reader, &mut bound)?;
        if row.is_empty() {
            break;
        }
        let row = std::str::from_utf8(&row)?;
        let (key, value) = row.split_once(':').ok_or("HTTP response header invalid")?;
        let key = key.to_ascii_lowercase();
        let framing = matches!(key.as_str(), "content-length" | "transfer-encoding");
        if all.insert(key, value.trim().into()).is_some() && framing {
            return fail("Duplicate HTTP acceptance header");
        }
    }
    let mut bytes = Vec::new();
    if method != "HEAD" && ![204, 304].contains(&status) && !(100..200).contains(&status) {
        if let Some(encoding) = all.get("transfer-encoding") {
            if !encoding.eq_ignore_ascii_case("chunked") || all.contains_key("content-length") {
                return fail("HTTP acceptance transfer framing is ambiguous");
            }
            loop {
                let row = line(&mut reader, &mut bound)?;
                let n = std::str::from_utf8(&row)?
                    .split(';')
                    .next()
                    .ok_or("Chunk size missing")?;
                let n = usize::from_str_radix(n, 16)?;
                if n > 65536usize.saturating_sub(bytes.len()) {
                    return fail("HTTP acceptance response exceeds bound");
                }
                if n == 0 {
                    while !line(&mut reader, &mut bound)?.is_empty() {}
                    break;
                }
                let before = bytes.len();
                bytes.resize(before + n, 0);
                reader.read_exact(&mut bytes[before..])?;
                let mut crlf = [0; 2];
                reader.read_exact(&mut crlf)?;
                if crlf != *b"\r\n" {
                    return fail("HTTP acceptance chunk terminator invalid");
                }
            }
        } else if let Some(length) = all.get("content-length") {
            let n = length.parse::<usize>()?;
            if n > 65536 {
                return fail("HTTP acceptance response exceeds bound");
            }
            bytes.resize(n, 0);
            reader.read_exact(&mut bytes)?;
        } else {
            reader.take(65537).read_to_end(&mut bytes)?;
            if bytes.len() > 65536 {
                return fail("HTTP acceptance response exceeds bound");
            }
        }
    }
    let mut selected = BTreeMap::new();
    for (key, value) in &all {
        if [
            "content-type",
            "access-control-allow-origin",
            "www-authenticate",
        ]
        .contains(&key.as_str())
            || (["/openapi.json", "/docs", "/docs/oauth2-redirect", "/redoc"].contains(&path)
                && ["allow", "content-length"].contains(&key.as_str()))
        {
            selected.insert(
                key.clone(),
                if key == "allow" {
                    let mut methods = value.split(',').map(str::trim).collect::<Vec<_>>();
                    methods.sort();
                    json!(methods)
                } else {
                    json!(value)
                },
            );
        }
    }
    let body = if bytes.is_empty() {
        Value::Null
    } else if all
        .get("content-type")
        .is_some_and(|v| v.starts_with("application/json"))
    {
        ci::decode(&bytes)?
    } else {
        Value::String(String::from_utf8(bytes)?)
    };
    Ok(Response {
        status,
        headers: selected,
        body,
    })
}

/// Only a directory created exclusively by this owner is ever reclaimed. A
/// failed run deliberately has no automatic deletion path.
pub struct Fixture {
    path: PathBuf,
}
impl Fixture {
    pub fn create(path: &Path) -> Result<Self> {
        fs::create_dir(path)?;
        Ok(Self {
            path: path.to_owned(),
        })
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn finish<T>(self, result: Result<T>) -> Result<T> {
        match result {
            Ok(value) => {
                fs::remove_dir_all(&self.path)?;
                Ok(value)
            }
            Err(error) => Err(error),
        }
    }
}
pub fn sdk_units_with(
    root: &Path,
    job: &Value,
    reference: &str,
    mut alive: impl FnMut(&Value) -> io::Result<bool>,
) -> Result<Vec<Value>> {
    numera_core::storage::paths::safe_id(reference).map_err(io::Error::other)?;
    let id = job["id"]
        .as_str()
        .ok_or("Detached ownership job ID missing")?;
    numera_core::storage::paths::safe_id(id).map_err(io::Error::other)?;
    let report = unit_report::read(&root.join("jobs").join(format!("{id}.units")))?;
    if !report.complete {
        return fail("Detached ownership receipt is incomplete or malformed");
    }
    let command = job
        .as_object()
        .ok_or("Detached ownership command invalid")?;
    let matches = |tree: &Value, record: &serde_json::Map<String, Value>| {
        tree["pid"] == record.get("pid").cloned().unwrap_or(Value::Null)
            && tree["pidToken"] == record.get("pidToken").cloned().unwrap_or(Value::Null)
            && tree["tree"] == record.get("tree").cloned().unwrap_or(Value::Null)
    };
    if !report.trees.iter().any(|tree| matches(tree, command)) {
        return fail("Detached command ownership identity was not recorded");
    }
    let claim: Value = ci::decode(&fs::read(
        root.join("sessions").join(format!("{reference}.json")),
    )?)?;
    let mut sdk = claim
        .as_object()
        .ok_or("SDK session claim invalid")?
        .clone();
    sdk.insert("pidToken".into(), claim["token"].clone());
    let sdk = Value::Object(sdk);
    if sdk["pid"] == job["pid"]
        || !report
            .trees
            .iter()
            .any(|tree| matches(tree, sdk.as_object().expect("constructed object")))
        || !alive(&sdk)?
    {
        return fail("Session SDK ownership identity was not recorded separately or is not live");
    }
    Ok(report.trees)
}
pub fn sdk_units(root: &Path, job: &Value, reference: &str) -> Result<Vec<Value>> {
    sdk_units_with(root, job, reference, |record| {
        numera_core::ownership::recorded_tree::empty(record).map(|empty| !empty)
    })
}

fn candidate_command(candidate: &Path, root: &Path) -> Command {
    let mut c = Command::new(candidate);
    c.arg("--data-dir").arg(root);
    for key in [
        "NUMERA_PASSWORD",
        "NUMERA_API_TOKEN",
        "NUMERA_DATA_DIR",
        "NUMERA_UPDATE_TOKEN",
        "NUMERA_UPDATE_TICKET",
        "NUMERA_UPDATE_ACTIVATION",
        "NUMERA_NATIVE_SUPERVISE",
        "NUMERA_NATIVE_JOB_GATE",
        "NUMERA_HELPER_UNITS",
        "NUMERA_HELPER_SCOPE",
        "NUMERA_PARENT_PID",
    ] {
        c.env_remove(key);
    }
    c.env("NUMERA_LOG_DIR", root.join("logs"));
    c
}
pub fn with_server<T>(
    candidate: &Path,
    root: &Path,
    token: &str,
    exercise: impl FnOnce(u16) -> Result<T>,
) -> Result<T> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let port = listener.local_addr()?.port();
    drop(listener);
    let mut command = candidate_command(candidate, root);
    command
        .args(["serve", "--host", "127.0.0.1", "--port", &port.to_string()])
        .env("NUMERA_API_TOKEN", token)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut tree = OwnedTree::spawn(&mut command)?;
    let result = (|| {
        let end = Instant::now() + Duration::from_secs(10);
        loop {
            if request(port, "GET", "/api/ready", None, None).is_ok_and(|r| r.status == 200) {
                break;
            }
            if tree.child_mut().try_wait()?.is_some() {
                return fail("HTTP acceptance server exited before readiness");
            }
            if Instant::now() >= end {
                return fail("HTTP acceptance server did not become ready");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        exercise(port)
    })();
    tree.settle(Duration::from_secs(4))?;
    if TcpStream::connect_timeout(
        &SocketAddr::from(([127, 0, 0, 1], port)),
        Duration::from_millis(200),
    )
    .is_ok()
    {
        return fail("HTTP listener survived owned cleanup");
    }
    result
}

#[cfg(windows)]
fn initialize_windows_stdio() -> io::Result<()> {
    use numera_core::ownership::resources::snapshot;

    // Rust caches its anonymous child-pipe filesystem handle on first use.
    // Probe plain stdio with xtask's inert usage path, outside product capture.
    let executable = std::env::current_exe()?;
    let probe = || {
        let mut child = Command::new(&executable)
            .arg("--help")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let deadline = Instant::now() + Duration::from_secs(3);
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                result => {
                    let error = result.err().unwrap_or_else(|| {
                        io::Error::new(io::ErrorKind::TimedOut, "Windows stdio probe timed out")
                    });
                    if let Err(kill_error) = child.kill()
                        && child.try_wait()?.is_none()
                    {
                        return Err(kill_error);
                    }
                    child.wait()?;
                    return Err(error);
                }
            }
        };
        drop(child);
        if status.code() != Some(1) {
            return Err(io::Error::other("Windows stdio usage probe failed"));
        }
        snapshot()
    };
    let first = probe()?;
    let second = probe()?;
    if first != second {
        return Err(io::Error::other(format!(
            "Windows stdio baseline did not stabilize: {first:?} to {second:?}"
        )));
    }
    Ok(())
}
