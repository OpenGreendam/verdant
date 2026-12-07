//! Production `ogd-worker/1` CLI / NDJSON stdio wrapper around [`verdant_worker`].
//! Every numerical stage executes Rust/native code in a supervised Rust child;
//! stdout is exclusively the NDJSON protocol.
#![recursion_limit = "256"]

use std::{
    collections::BTreeMap,
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use verdant_worker::{
    Config, MAX_REQUEST_BYTES, PROTOCOL, admission, admit_voice, artifacts, capabilities,
    change_default_voice, emit, max_active_jobs, pipeline, runtime, runtime_features,
};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);

fn parse_args() -> Result<(Config, Option<PathBuf>, Option<PathBuf>, Option<(String, bool)>)> {
    let mut config = Config::from_env()?;
    let mut args = std::env::args().skip(1);
    let mut execute = None;
    let mut job_config = None;
    let mut default_voice = None;
    while let Some(arg) = args.next() {
        let (key, inline) = arg.split_once('=').map_or((arg.as_str(), None), |(k, v)| (k, Some(v.to_owned())));
        if key == "--runtime-features" {
            println!("{}", runtime_features());
            std::process::exit(0);
        }
        if matches!(key, "-h" | "--help") {
            println!(
                "verdant-worker [--workspace DIR] [--voice-package DIR] [--project-root DIR] [--voice-registry FILE] [--onnxruntime-library FILE] [--trace]\n\
                 Use --set-default-voice REF for an explicit selection, or --upgrade-default-voice REF to preserve user-selected defaults. Both require an admitted --voice-registry entry.\n\
                 verdant-voice package directory: VERDANT_VOICE_PACKAGE_DIR."
            );
            std::process::exit(0);
        }
        if key == "--trace" {
            config.trace = match inline.as_deref() {
                None | Some("true") | Some("1") => true,
                Some("false") | Some("0") => false,
                Some(other) => bail!("--trace requires a boolean value, got {other}"),
            };
            continue;
        }
        let value = inline.or_else(|| args.next()).with_context(|| format!("{key} requires a value"))?;
        match key {
            "--workspace" => config.workspace = value.into(),
            "--project-root" => config.project_root = value.into(),
            "--voice-package" => config.voice_package = Some(value.into()),
            "--voice-registry" => config.voice_registry = Some(value.into()),
            "--onnxruntime-library" => config.onnxruntime_library = Some(value.into()),
            "--execute-job" => execute = Some(PathBuf::from(value)),
            "--job-config" => job_config = Some(PathBuf::from(value)),
            "--set-default-voice" | "--upgrade-default-voice" => {
                ensure!(default_voice.is_none(), "choose one default-voice operation");
                default_voice = Some((value, key == "--upgrade-default-voice"));
            }
            _ => bail!("unknown worker option {key}"),
        }
    }
    ensure!(
        default_voice.is_none() || (execute.is_none() && job_config.is_none()),
        "default selection cannot accompany job execution"
    );
    if execute.is_some() {
        return Ok((config, execute, job_config, default_voice));
    }
    config.initialize()?;
    Ok((config, execute, job_config, default_voice))
}

#[cfg(unix)]
unsafe extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
    fn signal(sig: i32, handler: usize) -> usize;
}
#[cfg(unix)]
extern "C" fn interrupt(_: i32) {
    INTERRUPTED.store(true, Ordering::Release);
}
fn signal_child(child: &mut Child, force: bool) {
    #[cfg(unix)]
    unsafe {
        kill(-(child.id() as i32), if force { 9 } else { 15 });
    }
    #[cfg(not(unix))]
    {
        let _ = force;
        let _ = child.kill();
    }
}

struct Active {
    job_id: String,
    cancel: Arc<AtomicBool>,
    child: Arc<Mutex<Child>>,
    join: thread::JoinHandle<()>,
}
struct State {
    active: Vec<Active>,
    finished: BTreeMap<String, String>,
}
struct Worker {
    config: Config,
    state: Arc<Mutex<State>>,
}

impl Worker {
    fn stop(&mut self) {
        let active = std::mem::take(&mut self.state.lock().unwrap().active);
        for job in &active {
            job.cancel.store(true, Ordering::Release);
        }
        for job in &active {
            signal_child(&mut job.child.lock().unwrap(), false);
        }
        for job in active {
            let _ = job.join.join();
        }
    }

    fn reap(&self) {
        let mut state = self.state.lock().unwrap();
        let mut index = 0;
        while index < state.active.len() {
            if state.active[index].join.is_finished() {
                let active = state.active.swap_remove(index);
                drop(state);
                let _ = active.join.join();
                state = self.state.lock().unwrap();
            } else {
                index += 1;
            }
        }
    }

    fn handle(&mut self, request: &Value) -> Result<bool> {
        admission::request(request)?;
        match request["op"].as_str().unwrap() {
            "capabilities" => {
                emit("capabilities", Some(request), json!({"capabilities": capabilities(&self.config)?}))?;
            }
            "admit_voice" => {
                emit("voice_admitted", Some(request), admit_voice(&self.config, request)?)?;
            }
            "render" => {
                let mut config = self.config.selected(request)?;
                admission::render(request, &config)?;
                config.asset_sha256 = runtime::asset_hashes(&config)?;
                self.reap();
                let job_id = request["job_id"].as_str().unwrap().to_owned();
                let folder = config.workspace.join("jobs").join(&job_id);
                let mut state = self.state.lock().unwrap();
                if state.active.iter().filter(|active| !state.finished.contains_key(&active.job_id)).count() >= max_active_jobs() {
                    emit(
                        "rejected",
                        Some(request),
                        json!({"code": "BUSY", "message": "Worker active-job limit reached; cancel/coalesce revisions in the client"}),
                    )?;
                    return Ok(true);
                }
                if folder.exists() || state.finished.contains_key(&job_id) {
                    emit(
                        "rejected",
                        Some(request),
                        json!({"code": "DUPLICATE_JOB", "message": "Use a fresh job_id; archived jobs are immutable"}),
                    )?;
                    return Ok(true);
                }
                fs::create_dir_all(folder.parent().unwrap())?;
                ensure!(folder.parent().unwrap().canonicalize()?.starts_with(&config.workspace), "jobs directory escapes workspace");
                match fs::create_dir(&folder) {
                    Ok(()) => {}
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                        emit(
                            "rejected",
                            Some(request),
                            json!({"code": "DUPLICATE_JOB", "message": "Use a fresh job_id; archived jobs are immutable"}),
                        )?;
                        return Ok(true);
                    }
                    Err(e) => return Err(e.into()),
                }
                artifacts::write_json(&folder.join("request.json"), request)?;
                config.request_sha256 = artifacts::sha(&folder.join("request.json"))?;
                artifacts::write_json(&folder.join("worker-config.json"), &serde_json::to_value(&config)?)?;
                let executable = std::env::current_exe()?;
                let mut command = Command::new(&executable);
                command.current_dir(&config.project_root);
                if config.bundled_voice.is_some() {
                    // The child changes cwd; retain an absolute resource locator
                    // even when the parent received a relative VERDANT_DATA_DIR.
                    command.env(
                        "VERDANT_DATA_DIR",
                        config
                            .voice_package
                            .as_ref()
                            .and_then(|path| path.parent())
                            .context("bundled voice resource directory is missing")?,
                    );
                }
                command
                    .args(["--execute-job"])
                    .arg(folder.join("request.json"))
                    .arg("--job-config")
                    .arg(folder.join("worker-config.json"));
                command.stdout(Stdio::piped()).stderr(Stdio::from(fs::File::create(folder.join("worker.stderr.log"))?));
                #[cfg(target_os = "linux")]
                command.stdin(Stdio::null());
                #[cfg(not(target_os = "linux"))]
                {
                    // The worker owns the only writer. EOF retires the render
                    // even if its parent is terminated without normal cleanup.
                    command.stdin(Stdio::piped()).env("VERDANT_JOB_PARENT_STDIN", "1");
                }
                #[cfg(unix)]
                {
                    use std::os::unix::process::CommandExt;
                    command.process_group(0);
                }
                #[cfg(target_os = "linux")]
                {
                    use std::os::unix::process::CommandExt;
                    let owner = std::process::id();
                    unsafe {
                        command.pre_exec(move || {
                            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0 {
                                return Err(std::io::Error::last_os_error());
                            }
                            if libc::getppid() != owner as libc::pid_t {
                                return Err(std::io::Error::new(
                                    std::io::ErrorKind::Other,
                                    "worker exited before the job started",
                                ));
                            }
                            Ok(())
                        });
                    }
                }
                let mut child = match command.spawn() {
                    Ok(child) => child,
                    Err(error) => {
                        let fields = json!({"code": "RENDER_FAILED", "message": error.to_string(), "job_directory": format!("jobs/{job_id}")});
                        let mut record = fields.clone();
                        record["protocol"] = PROTOCOL.into();
                        record["event"] = "failed".into();
                        record["job_id"] = job_id.clone().into();
                        record["revision"] = request["revision"].clone();
                        artifacts::write_json(&folder.join("worker-result.json"), &record)?;
                        state.finished.insert(job_id, "failed".into());
                        emit("accepted", Some(request), json!({"job_directory": record["job_directory"]}))?;
                        emit("failed", Some(request), fields)?;
                        return Ok(true);
                    }
                };
                if let Err(error) = artifacts::write_json(
                    &folder.join("commands.json"),
                    &json!([{
                        "stage": "rust_job",
                        "argv": [
                            executable.display().to_string(),
                            "--execute-job",
                            folder.join("request.json").display().to_string(),
                            "--job-config",
                            folder.join("worker-config.json").display().to_string()
                        ],
                        "cwd": config.project_root,
                        "pid": child.id()
                    }]),
                ) {
                    signal_child(&mut child, true);
                    let _ = child.wait();
                    let fields = json!({"code": "RENDER_FAILED", "message": format!("job command record failed: {error:#}"), "job_directory": format!("jobs/{job_id}")});
                    let mut record = fields.clone();
                    record["protocol"] = PROTOCOL.into();
                    record["event"] = "failed".into();
                    record["job_id"] = job_id.clone().into();
                    record["revision"] = request["revision"].clone();
                    artifacts::write_json(&folder.join("worker-result.json"), &record)?;
                    state.finished.insert(job_id, "failed".into());
                    emit("accepted", Some(request), json!({"job_directory": record["job_directory"]}))?;
                    emit("failed", Some(request), fields)?;
                    return Ok(true);
                }
                let stdout = child.stdout.take().context("worker execution stdout")?;
                let cancel = Arc::new(AtomicBool::new(false));
                let child = Arc::new(Mutex::new(child));
                let request_owned = request.clone();
                let thread_state = self.state.clone();
                let thread_child = child.clone();
                let thread_cancel = cancel.clone();
                if let Err(error) = emit("accepted", Some(request), json!({"job_directory": format!("jobs/{job_id}")})) {
                    let mut process = child.lock().unwrap();
                    signal_child(&mut process, true);
                    let _ = process.wait();
                    return Err(error);
                }
                let join = thread::spawn(move || {
                    let started = Instant::now();
                    let forward_request = request_owned.clone();
                    let forward = thread::spawn(move || {
                        let mut log = fs::File::create(folder.join("worker.stdout.log")).ok();
                        for line in BufReader::new(stdout).lines() {
                            let Ok(line) = line else { break; };
                            if let Some(log) = log.as_mut() {
                                let _ = writeln!(log, "{line}");
                            }
                            if let Ok(mut event) = serde_json::from_str::<Value>(&line) {
                                if event["protocol"] == PROTOCOL && event["event"] == "progress" {
                                    if let Some(object) = event.as_object_mut() {
                                        object.remove("protocol");
                                        object.remove("event");
                                    }
                                    let _ = emit("progress", Some(&forward_request), event);
                                }
                            }
                        }
                        folder
                    });
                    let mut cancel_started = None;
                    let process_status = loop {
                        let mut process = thread_child.lock().unwrap();
                        match process.try_wait() {
                            Ok(Some(status)) => break Ok(status),
                            Err(error) => {
                                signal_child(&mut process, true);
                                let _ = process.wait();
                                break Err(error);
                            }
                            Ok(None) => {}
                        }
                        if thread_cancel.load(Ordering::Acquire) {
                            if cancel_started.is_none() {
                                cancel_started = Some(Instant::now());
                                signal_child(&mut process, false);
                            } else if cancel_started.is_some_and(|t: Instant| t.elapsed() > Duration::from_secs(2)) {
                                signal_child(&mut process, true);
                            }
                        }
                        drop(process);
                        thread::sleep(Duration::from_millis(50));
                    };
                    while !forward.is_finished() {
                        if thread_cancel.load(Ordering::Acquire) {
                            let mut process = thread_child.lock().unwrap();
                            if cancel_started.is_none() {
                                cancel_started = Some(Instant::now());
                                signal_child(&mut process, false);
                            } else if cancel_started.is_some_and(|t: Instant| t.elapsed() > Duration::from_secs(2)) {
                                signal_child(&mut process, true);
                            }
                        }
                        thread::sleep(Duration::from_millis(50));
                    }
                    if thread_cancel.load(Ordering::Acquire) {
                        signal_child(&mut thread_child.lock().unwrap(), true);
                    }
                    let folder = match forward.join() {
                        Ok(folder) => folder,
                        Err(_) => config.workspace.join("jobs").join(request_owned["job_id"].as_str().unwrap()),
                    };
                    let cancelled = thread_cancel.load(Ordering::Acquire);
                    let verified = if process_status.as_ref().is_ok_and(|status| status.success()) {
                        (|| -> anyhow::Result<Value> {
                            let result: Value = serde_json::from_slice(&fs::read(folder.join("execution-result.json"))?)?;
                            ensure!(result["status"] == "completed", "execution completion marker is invalid");
                            let mut result = result;
                            result["artifacts"] = serde_json::to_value(artifacts::collect(&folder, &config.workspace)?)?;
                            result["elapsed_seconds"] = started.elapsed().as_secs_f64().into();
                            result["job_directory"] = format!("jobs/{}", request_owned["job_id"].as_str().unwrap()).into();
                            if let Some(object) = result.as_object_mut() {
                                object.remove("status");
                            }
                            Ok(result)
                        })()
                        .ok()
                    } else {
                        None
                    };
                    let (status, fields) = match (cancelled, verified) {
                        (false, Some(fields)) => ("completed", fields),
                        (false, None) => {
                            let error = match process_status.map_err(anyhow::Error::from) {
                                Ok(status) => anyhow::anyhow!("Rust synthesis process exited {status}; see worker.stderr.log"),
                                Err(error) => error,
                            };
                            (
                                "failed",
                                json!({"code": "RENDER_FAILED", "message": format!("{error:#}"), "job_directory": format!("jobs/{}", request_owned["job_id"].as_str().unwrap())}),
                            )
                        }
                        (true, Some(fields)) => ("completed", fields),
                        (true, None) => (
                            "cancelled",
                            json!({"partial_outputs_valid": false, "job_directory": format!("jobs/{}", request_owned["job_id"].as_str().unwrap())}),
                        ),
                    };
                    let mut terminal = fields.clone();
                    terminal["protocol"] = PROTOCOL.into();
                    terminal["event"] = status.into();
                    terminal["job_id"] = request_owned["job_id"].clone();
                    terminal["revision"] = request_owned["revision"].clone();
                    let publication = artifacts::write_json(&folder.join("worker-result.json"), &terminal);
                    let (status, fields) = match publication {
                        Ok(()) => (status, fields),
                        Err(e) => (
                            "failed",
                            json!({"code": "RENDER_FAILED", "message": format!("terminal publication failed: {e:#}"), "job_directory": terminal["job_directory"]}),
                        ),
                    };
                    thread_state
                        .lock()
                        .unwrap()
                        .finished
                        .insert(request_owned["job_id"].as_str().unwrap().to_owned(), status.into());
                    let _ = emit(status, Some(&request_owned), fields);
                });
                state.active.push(Active { job_id, cancel, child, join });
            }
            "cancel" => {
                let state = self.state.lock().unwrap();
                let job_id = request["job_id"].as_str().unwrap();
                let active = state
                    .active
                    .iter()
                    .find(|active| active.job_id == job_id && !state.finished.contains_key(job_id));
                let matches = active.is_some();
                if let Some(active) = active {
                    active.cancel.store(true, Ordering::Release);
                    signal_child(&mut active.child.lock().unwrap(), false);
                }
                emit("cancel_ack", Some(request), json!({"active_match": matches, "previous_terminal": state.finished.get(job_id)}))?;
            }
            "shutdown" => {
                self.stop();
                emit("shutdown", Some(request), json!({}))?;
                return Ok(false);
            }
            _ => unreachable!(),
        }
        Ok(true)
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.stop();
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("verdant-worker: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let (config, execute, job_config, default_voice) = parse_args()?;
    if let Some(request_path) = execute {
        #[cfg(not(target_os = "linux"))]
        if std::env::var_os("VERDANT_JOB_PARENT_STDIN").as_deref() == Some(std::ffi::OsStr::new("1")) {
            thread::Builder::new()
                .name("verdant-job-parent".into())
                .spawn(|| {
                    let mut byte = [0; 1];
                    loop {
                        match io::stdin().read(&mut byte) {
                            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                            Ok(0) | Err(_) => std::process::exit(1),
                            Ok(_) => {}
                        }
                    }
                })
                .context("starting render parent monitor")?;
        }
        let mut config: Config = serde_json::from_slice(&fs::read(job_config.context("--execute-job requires --job-config")?)?)?;
        config.restore_child()?;
        let request: Value = serde_json::from_slice(&fs::read(&request_path)?)?;
        return pipeline::execute(&config, &request, request_path.parent().context("job directory")?);
    }
    ensure!(job_config.is_none(), "--job-config is internal to --execute-job");
    if let Some((reference, managed_upgrade)) = default_voice {
        let fields = change_default_voice(&config, &reference, managed_upgrade)?;
        return emit("default_voice_selected", None, fields);
    }
    #[cfg(unix)]
    unsafe {
        signal(15, interrupt as *const () as usize);
        signal(2, interrupt as *const () as usize);
    }
    let mut worker = Worker {
        config,
        state: Arc::new(Mutex::new(State {
            active: Vec::with_capacity(max_active_jobs()),
            finished: BTreeMap::new(),
        })),
    };
    emit("ready", None, json!({"session_id": uuid::Uuid::new_v4().to_string(), "workspace": worker.config.workspace}))?;
    let (tx, rx) = mpsc::sync_channel(2);
    thread::spawn(move || {
        let mut reader = BufReader::new(io::stdin());
        loop {
            let mut line = Vec::new();
            let result = (&mut reader).take(MAX_REQUEST_BYTES as u64 + 1).read_until(b'\n', &mut line);
            let closed = matches!(result, Ok(0)) || result.is_err() || line.len() > MAX_REQUEST_BYTES;
            if tx.send(result.map(|_| line)).is_err() || closed {
                break;
            }
        }
    });
    while !INTERRUPTED.load(Ordering::Acquire) {
        worker.reap();
        let line = match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(result) => result?,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        if line.is_empty() {
            break;
        }
        if line.len() > MAX_REQUEST_BYTES {
            emit(
                "rejected",
                None,
                json!({"code": "REQUEST_TOO_LARGE", "message": "Maximum request is 8 MiB; closing connection"}),
            )?;
            break;
        }
        let parsed = serde_json::from_slice::<Value>(&line);
        match parsed {
            Ok(request) => match worker.handle(&request) {
                Ok(true) => {}
                Ok(false) => break,
                Err(error) => emit("rejected", Some(&request), json!({"code": "INVALID_REQUEST", "message": format!("{error:#}")}))?,
            },
            Err(error) => emit("rejected", None, json!({"code": "INVALID_REQUEST", "message": error.to_string()}))?,
        }
    }
    worker.stop();
    Ok(())
}
