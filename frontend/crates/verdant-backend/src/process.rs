//! The Rust worker transport: subprocess `verdant-worker` over stdin/stdout
//! on desktop, and [`InProcessWorker`] / [`WorkerClient::in_process`] on Android
//! or embedded hosts. stdout is protocol only; stderr is kept as a bounded tail
//! for diagnostics and never parsed for state (SPEC §12).

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use serde_json::Value;

use crate::wire::{ParseError, Request, WorkerEvent, parse_event, parse_event_value};

/// Longest stdout line accepted from the worker (completed events list
/// every artifact; they are small, this is a defensive bound).
pub const MAX_EVENT_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct WorkerConfig {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub workspace: PathBuf,
    pub label: String,
}

impl WorkerConfig {
    /// `verdant-worker --workspace <ws> [extra…]`.
    /// The caller resolves the owned executable; no interpreter or script is used.
    pub fn native_worker(program: impl Into<PathBuf>, workspace: impl Into<PathBuf>, extra: &[&str]) -> Self {
        let program = program.into();
        let workspace = workspace.into();
        let mut args = vec!["--workspace".into(), workspace.display().to_string()];
        args.extend(extra.iter().map(|s| s.to_string()));
        WorkerConfig { label: program.display().to_string(), program, args, workspace }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WorkerMessage {
    Event(WorkerEvent),
    /// A stdout line that is not a valid protocol record (shown, not obeyed).
    Malformed {
        line: String,
        error: String,
    },
    Exited {
        status: String,
    },
}

/// Cloneable event sink for [`InProcessTransport`] implementations.
#[derive(Clone)]
pub struct InProcessSink {
    generation: u64,
    tx: async_channel::Sender<(u64, WorkerMessage)>,
}

impl InProcessSink {
    pub fn emit(&self, event: Value) -> Result<(), String> {
        let msg = match parse_event_value(event) {
            Ok(ev) => WorkerMessage::Event(ev),
            Err(e) => WorkerMessage::Malformed { line: String::new(), error: e.to_string() },
        };
        self.tx
            .send_blocking((self.generation, msg))
            .map_err(|_| "worker event receiver closed".to_string())
    }
}

/// Handler for executing `ogd-worker/1` requests in-process on a background thread.
pub trait InProcessTransport: Send + 'static {
    fn handle(&mut self, request: &Value, sink: &InProcessSink) -> Result<(), String>;
}

struct FnTransport<F>(F);

impl<F> InProcessTransport for FnTransport<F>
where
    F: FnMut(&Value, &mut dyn FnMut(Value) -> Result<(), String>) -> Result<(), String> + Send + 'static,
{
    fn handle(&mut self, request: &Value, sink: &InProcessSink) -> Result<(), String> {
        let mut emit = |ev: Value| sink.emit(ev);
        (self.0)(request, &mut emit)
    }
}

struct SinkFnTransport<F>(F);

impl<F> InProcessTransport for SinkFnTransport<F>
where
    F: FnMut(&Value, &InProcessSink) -> Result<(), String> + Send + 'static,
{
    fn handle(&mut self, request: &Value, sink: &InProcessSink) -> Result<(), String> {
        (self.0)(request, sink)
    }
}

/// In-process `ogd-worker/1` transport powered by an [`InProcessTransport`]
/// (for example `verdant_worker::InProcessEngine`).
pub struct InProcessWorker {
    handler: Box<dyn InProcessTransport>,
}

impl InProcessWorker {
    pub fn new(handler: impl InProcessTransport) -> Self {
        Self { handler: Box::new(handler) }
    }

    pub fn from_fn(
        f: impl FnMut(&Value, &mut dyn FnMut(Value) -> Result<(), String>) -> Result<(), String> + Send + 'static,
    ) -> Self {
        Self::new(FnTransport(f))
    }

    pub fn from_sink_fn(
        f: impl FnMut(&Value, &InProcessSink) -> Result<(), String> + Send + 'static,
    ) -> Self {
        Self::new(SinkFnTransport(f))
    }
}

pub type InProcessFactory = fn(&WorkerConfig) -> Result<InProcessWorker, String>;
static IN_PROCESS_FACTORY: OnceLock<Mutex<Option<InProcessFactory>>> = OnceLock::new();

/// Register the default in-process worker factory (used by [`WorkerClient::spawn`]
/// on Android where subprocess spawning is not used).
pub fn register_in_process_factory(factory: InProcessFactory) {
    let lock = IN_PROCESS_FACTORY.get_or_init(|| Mutex::new(None));
    *lock.lock().unwrap_or_else(|p| p.into_inner()) = Some(factory);
}

enum Transport {
    Subprocess {
        child: Arc<Mutex<Child>>,
        stdin: Mutex<Option<ChildStdin>>,
    },
    InProcess {
        tx: Mutex<Option<async_channel::Sender<Request>>>,
        cancelled: Arc<AtomicBool>,
    },
}

pub struct WorkerClient {
    pub generation: u64,
    pub config: WorkerConfig,
    transport: Transport,
    pub stderr_tail: Arc<Mutex<VecDeque<String>>>,
}

impl WorkerClient {
    /// Spawn the worker; on desktop this spawns an isolated `verdant-worker`
    /// subprocess, while on Android (`target_os = "android"`) it runs in-process
    /// via the registered [`InProcessFactory`].
    pub fn spawn(config: WorkerConfig, generation: u64) -> std::io::Result<(Self, async_channel::Receiver<(u64, WorkerMessage)>)> {
        #[cfg(target_os = "android")]
        {
            let factory = IN_PROCESS_FACTORY
                .get()
                .and_then(|lock| *lock.lock().unwrap_or_else(|p| p.into_inner()))
                .ok_or_else(|| std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "in-process worker factory is not registered; call WorkerClient::in_process or register_in_process_factory",
                ))?;
            let worker = factory(&config).map_err(std::io::Error::other)?;
            return Self::in_process(config, generation, worker);
        }
        #[cfg(not(target_os = "android"))]
        Self::spawn_subprocess(config, generation)
    }

    /// Spawn a subprocess `verdant-worker` over stdin/stdout NDJSON.
    pub fn spawn_subprocess(config: WorkerConfig, generation: u64) -> std::io::Result<(Self, async_channel::Receiver<(u64, WorkerMessage)>)> {
        std::fs::create_dir_all(&config.workspace)?;
        let mut child =
            Command::new(&config.program).args(&config.args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
        let stdout = child.stdout.take().expect("piped stdout");
        let stderr = child.stderr.take().expect("piped stderr");
        let stdin = child.stdin.take();
        let child = Arc::new(Mutex::new(child));
        let (tx, rx) = async_channel::unbounded();
        let stderr_tail = Arc::new(Mutex::new(VecDeque::new()));

        let tail = stderr_tail.clone();
        let drained = std::thread::Builder::new().name("ogd-stderr".into()).spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                let mut t = tail.lock().unwrap();
                if t.len() >= 200 {
                    t.pop_front();
                }
                t.push_back(line);
            }
        })?;

        let reaper = child.clone();
        let reported = stderr_tail.clone();
        std::thread::Builder::new().name("ogd-stdout".into()).spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut buf = Vec::new();
            loop {
                buf.clear();
                let n = match (&mut reader).take(MAX_EVENT_BYTES as u64 + 1).read_until(b'\n', &mut buf) {
                    Ok(n) => n,
                    Err(e) => {
                        let _ = tx.send_blocking((generation, WorkerMessage::Malformed { line: String::new(), error: e.to_string() }));
                        break;
                    }
                };
                if n == 0 {
                    break;
                }
                if buf.len() > MAX_EVENT_BYTES {
                    let _ = tx.send_blocking((
                        generation,
                        WorkerMessage::Malformed { line: "<oversized>".into(), error: "event line exceeds 4 MiB".into() },
                    ));
                    break;
                }
                let line = String::from_utf8_lossy(&buf).trim_end().to_string();
                if line.is_empty() {
                    continue;
                }
                let msg = match parse_event(&line) {
                    Ok(ev) => WorkerMessage::Event(ev),
                    Err(e @ (ParseError::Json(_) | ParseError::Protocol(_) | ParseError::Field { .. })) => {
                        WorkerMessage::Malformed { line, error: e.to_string() }
                    }
                };
                if tx.send_blocking((generation, msg)).is_err() {
                    break;
                }
            }
            // The supervisor can still kill a child that closed stdout and
            // has yet to exit. Do not hold the child lock while waiting.
            let status = loop {
                let status = reaper.lock().unwrap().try_wait();
                match status {
                    Ok(Some(status)) if status.code().is_some_and(|code| code != 0) => {
                        // A worker that gives up says why on stderr. The wait is
                        // bounded because a descendant may still hold the pipe.
                        for _ in 0..25 {
                            if drained.is_finished() { break; }
                            std::thread::sleep(std::time::Duration::from_millis(20));
                        }
                        let tail = reported.lock().unwrap();
                        let reason = tail.iter().rev().find_map(|line| line.strip_prefix("verdant-worker: "));
                        break reason.map_or_else(|| status.to_string(), |reason| format!("{status}: {reason}"));
                    }
                    Ok(Some(status)) => break status.to_string(),
                    Err(error) => break error.to_string(),
                    Ok(None) => std::thread::sleep(std::time::Duration::from_millis(20)),
                }
            };
            let _ = tx.send_blocking((generation, WorkerMessage::Exited { status }));
        })?;

        Ok((
            WorkerClient {
                generation,
                config,
                transport: Transport::Subprocess { child, stdin: Mutex::new(stdin) },
                stderr_tail,
            },
            rx,
        ))
    }

    /// Run an [`InProcessWorker`] on a dedicated background thread using the exact
    /// same `WorkerEvent` / `WorkerMessage` channel contract as subprocess workers,
    /// without NDJSON pipe serialization overhead.
    pub fn in_process(
        config: WorkerConfig,
        generation: u64,
        mut worker: InProcessWorker,
    ) -> std::io::Result<(Self, async_channel::Receiver<(u64, WorkerMessage)>)> {
        std::fs::create_dir_all(&config.workspace)?;
        let workspace = config.workspace.canonicalize().unwrap_or_else(|_| config.workspace.clone());
        let (event_tx, event_rx) = async_channel::unbounded();
        let (req_tx, req_rx) = async_channel::unbounded::<Request>();
        let cancelled = Arc::new(AtomicBool::new(false));
        let cancel_flag = cancelled.clone();
        let stderr_tail = Arc::new(Mutex::new(VecDeque::new()));
        let tail = stderr_tail.clone();

        std::thread::Builder::new().name("ogd-inproc".into()).spawn(move || {
            let sink = InProcessSink { generation, tx: event_tx.clone() };
            let ready = WorkerEvent::Ready {
                session_id: format!("inproc-{generation}"),
                workspace: workspace.to_string_lossy().into_owned(),
            };
            if event_tx.send_blocking((generation, WorkerMessage::Event(ready))).is_err() {
                return;
            }
            let mut exit_status = "exit status: 0".to_string();
            while let Ok(request) = req_rx.recv_blocking() {
                if cancel_flag.load(Ordering::Acquire) {
                    exit_status = "killed".to_string();
                    break;
                }
                let is_shutdown = request.op == crate::wire::Op::Shutdown;
                let value = match request.to_value() {
                    Ok(v) => v,
                    Err(error) => {
                        let _ = event_tx.send_blocking((generation, WorkerMessage::Malformed { line: String::new(), error }));
                        continue;
                    }
                };
                let result = worker.handler.handle(&value, &sink);
                if let Err(error) = result {
                    if event_tx.is_closed() {
                        break;
                    }
                    let mut guard = tail.lock().unwrap();
                    if guard.len() >= 200 {
                        guard.pop_front();
                    }
                    guard.push_back(error.clone());
                    exit_status = format!("failed: {error}");
                    break;
                }
                if is_shutdown || cancel_flag.load(Ordering::Acquire) {
                    if cancel_flag.load(Ordering::Acquire) {
                        exit_status = "killed".to_string();
                    }
                    break;
                }
            }
            if cancel_flag.load(Ordering::Acquire) && exit_status == "exit status: 0" {
                exit_status = "killed".to_string();
            }
            let _ = event_tx.send_blocking((generation, WorkerMessage::Exited { status: exit_status }));
        })?;

        Ok((
            WorkerClient {
                generation,
                config,
                transport: Transport::InProcess { tx: Mutex::new(Some(req_tx)), cancelled },
                stderr_tail,
            },
            event_rx,
        ))
    }

    pub fn send(&self, request: &Request) -> Result<(), String> {
        match &self.transport {
            Transport::Subprocess { stdin, .. } => {
                let line = request.to_line()?;
                let mut guard = stdin.lock().unwrap();
                let stdin = guard.as_mut().ok_or("worker stdin closed")?;
                stdin.write_all(line.as_bytes()).and_then(|_| stdin.flush()).map_err(|e| e.to_string())
            }
            Transport::InProcess { tx, cancelled } => {
                if cancelled.load(Ordering::Acquire) {
                    return Err("worker stopped".into());
                }
                let guard = tx.lock().unwrap();
                let sender = guard.as_ref().ok_or("worker channel closed")?;
                sender.send_blocking(request.clone()).map_err(|_| "worker channel closed".to_string())
            }
        }
    }

    /// Close stdin / request channel (the worker treats EOF as shutdown and cleans up jobs).
    pub fn close(&self) {
        match &self.transport {
            Transport::Subprocess { stdin, .. } => {
                stdin.lock().unwrap().take();
            }
            Transport::InProcess { tx, .. } => {
                tx.lock().unwrap().take();
            }
        }
    }

    pub fn kill(&self) {
        match &self.transport {
            Transport::Subprocess { child, .. } => {
                let _ = child.lock().unwrap().kill();
            }
            Transport::InProcess { tx, cancelled } => {
                cancelled.store(true, Ordering::Release);
                tx.lock().unwrap().take();
            }
        }
    }

    pub fn pid(&self) -> u32 {
        match &self.transport {
            Transport::Subprocess { child, .. } => child.lock().unwrap().id(),
            Transport::InProcess { .. } => std::process::id(),
        }
    }
}

impl Drop for WorkerClient {
    fn drop(&mut self) {
        self.close();
    }
}
