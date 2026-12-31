//! In-process and standalone worker engine for `ogd-worker/1` synthesis.
//!
//! Desktop CLI builds wrap this crate in [`main.rs`] as a supervised NDJSON
//! stdio server; embedded/Android callers use [`InProcessEngine`],
//! [`execute_in_process`], and [`capabilities`] directly in-process.
#![recursion_limit = "256"]

pub mod admission;
pub mod artifacts;
pub mod bundled_voice;
pub mod capabilities;
pub mod pipeline;
pub mod runtime;

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex, OnceLock},
    thread,
    time::Instant,
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const PROTOCOL: &str = "ogd-worker/1";
pub const MAX_REQUEST_BYTES: usize = 8 * 1024 * 1024;
static OUTPUT: OnceLock<Mutex<()>> = OnceLock::new();

pub fn max_active_jobs() -> usize {
    static LIMIT: LazyLock<usize> = LazyLock::new(|| {
        if thread::available_parallelism().is_ok_and(|cpus| cpus.get() >= 4) { 2 } else { 1 }
    });
    *LIMIT
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub workspace: PathBuf,
    pub project_root: PathBuf,
    #[serde(default)]
    pub voice_package: Option<PathBuf>,
    #[serde(default)]
    pub original: Option<(PathBuf, PathBuf)>,
    pub voice_registry: Option<PathBuf>,
    pub onnxruntime_library: Option<PathBuf>,
    #[serde(default)]
    pub trace: bool,
    #[serde(default)]
    pub selection: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundled_voice: Option<bundled_voice::Provenance>,
    #[serde(skip)]
    bundle: Option<Arc<bundled_voice::Bundle>>,
    #[serde(default)]
    pub asset_sha256: BTreeMap<String, String>,
    #[serde(default)]
    pub request_sha256: String,
}

impl Config {
    pub fn new(workspace: PathBuf, project_root: PathBuf) -> Self {
        Self {
            workspace,
            project_root,
            voice_package: None,
            original: None,
            voice_registry: None,
            onnxruntime_library: None,
            trace: false,
            selection: None,
            bundled_voice: None,
            bundle: None,
            asset_sha256: BTreeMap::new(),
            request_sha256: String::new(),
        }
    }

    pub fn from_env() -> Result<Self> {
        let mut config = Self::new(
            runtime::cache_dir().join("render"),
            std::env::var_os("VERDANT_REPO")
                .map(PathBuf::from)
                .unwrap_or(std::env::current_dir()?),
        );
        config.voice_package = std::env::var_os("VERDANT_VOICE_PACKAGE_DIR").map(PathBuf::from);
        config.voice_registry = std::env::var_os("VERDANT_VOICE_REGISTRY")
            .map(PathBuf::from)
            .or_else(|| cfg!(any(windows, target_os = "macos")).then(|| verdant_backend::platform::state_dir().join("voices.json")));
        config.onnxruntime_library = std::env::var_os("VERDANT_ONNXRUNTIME_LIBRARY").map(PathBuf::from);
        Ok(config)
    }

    /// Canonicalize configured paths and discover any policy-bound bundled voice.
    pub fn initialize(&mut self) -> Result<()> {
        fs::create_dir_all(&self.workspace)?;
        self.workspace = self.workspace.canonicalize()?;
        self.project_root = self.project_root.canonicalize().context("project root")?;
        self.voice_package = self.voice_package.as_deref().map(runtime::absolute).transpose()?;
        self.voice_registry = self.voice_registry.as_deref().map(runtime::absolute).transpose()?;
        self.onnxruntime_library = self
            .onnxruntime_library
            .as_deref()
            .map(|path| {
                #[cfg(target_os = "android")]
                if path == Path::new("libonnxruntime.so") {
                    return Ok(path.to_owned());
                }
                runtime::absolute(path)
            })
            .transpose()?;
        let requested = self.voice_package.take();
        if let Some(bundle) = bundled_voice::discover(self)? {
            let registry = self
                .voice_registry
                .as_ref()
                .map(verdant_backend::voices::VoiceRegistry::load_or_empty)
                .transpose()?;
            let available_default = registry.as_ref().is_none_or(|registry| {
                registry.default_reference().is_none()
                    && !registry.references().iter().any(|reference| reference == bundle.reference())
            });
            let bundle = Arc::new(bundle);
            self.bundle = Some(bundle.clone());
            if requested.is_none() && available_default {
                *self = bundle.select(self);
            }
        }
        if let Some(directory) = requested {
            *self = self.requested_package(&directory)?;
        }
        Ok(())
    }

    /// An explicit package is the singer the caller asked for. It has to be an
    /// admitted one: rendering with another voice instead would be silent.
    fn requested_package(&self, directory: &Path) -> Result<Self> {
        ensure!(directory.is_dir(), "voice package directory is missing: {}", directory.display());
        let directory = directory.canonicalize()?;
        if let Some(bundle) = self.bundle.as_ref().filter(|bundle| bundle.is_at(&directory)) {
            return Ok(bundle.select(self));
        }
        if let Some(path) = &self.voice_registry {
            let registry = verdant_backend::voices::VoiceRegistry::load_or_empty(path)?;
            for reference in registry.references() {
                let Ok(selection) = registry.selection(&reference) else { continue };
                let installed = selection.assets.voice_package.and_then(|path| path.canonicalize().ok());
                if installed.as_ref() == Some(&directory) {
                    return self.selected(&json!({"route": "verdant-voice", "voice_ref": reference}));
                }
            }
        }
        anyhow::bail!("voice package is not installed: {}; install it with `verdant voice install` first", directory.display())
    }

    pub fn restore_child(&mut self) -> Result<()> {
        bundled_voice::restore_child(self)
    }

    pub fn selected(&self, request: &Value) -> Result<Self> {
        admission::route(request)?;
        let reference = request.get("voice_ref").and_then(Value::as_str);
        let original = request["route"] == "C0";
        let Some(path) = &self.voice_registry else {
            ensure!(!original, "original synthesis requires a registered original pair");
            if let Some(bundle) = self.bundle.as_ref().filter(|bundle| reference == Some(bundle.reference())) {
                return Ok(bundle.select(self));
            }
            ensure!(reference.is_none() || reference == Some("voice-sn"), "selected voice requires --voice-registry");
            return Ok(self.clone());
        };
        let registry = verdant_backend::voices::VoiceRegistry::load_or_empty(path)?;
        // An unregistered historical document alias retains the configured
        // singer instead of selecting a different registry default.
        if reference == Some("voice-sn") && !registry.references().iter().any(|value| value == "voice-sn") {
            return Ok(self.clone());
        }
        let Some(reference) = reference.or_else(|| registry.default_reference()) else {
            return Ok(self.clone());
        };
        if let Some(bundle) = self
            .bundle
            .as_ref()
            .filter(|bundle| reference == bundle.reference() && !registry.references().iter().any(|value| value == reference))
        {
            return Ok(bundle.select(self));
        }
        let selected = registry.selection(reference)?;
        let assets = &selected.assets;
        let mut config = self.clone();
        config.bundled_voice = None;
        config.original = if original {
            ensure!(
                assets.voice_package.is_none() && assets.voice_model.is_none(),
                "original synthesis requires the exact unlocked raw pair"
            );
            Some((
                assets.token.clone().context("original token is missing")?,
                assets.model.clone().context("original model is missing")?,
            ))
        } else {
            None
        };
        config.voice_package = if original {
            None
        } else {
            Some(assets.voice_package.clone().context("selected voice requires an admitted verdant-voice package")?)
        };
        config.selection = Some(json!({
            "reference": selected.reference,
            "source_sha256": selected.source_sha256,
            "cache_identity": selected.cache_identity,
            "historical_identity_confirmed": selected.historical_identity_confirmed,
            "source_receipt": selected.source_receipt,
            "package_receipt": selected.package_receipt
        }));
        if let Some(package) = selected.voice_package {
            config.selection.as_mut().expect("selection was set")["voice_package"] = serde_json::to_value(package)?;
        }
        Ok(config)
    }
}

pub fn runtime_features() -> Value {
    json!({
        "schema": "verdant-runtime-features/1",
        "role": "worker",
        "version": env!("CARGO_PKG_VERSION"),
        "protocol": PROTOCOL,
        "voice_package": {"name": "verdant-voice", "version": env!("CARGO_PKG_VERSION")},
        "model_extensions": ["verdant-voice"],
        "strategies": [verdant_synthesis::voice::STRATEGY],
        "voice_bank_sha256": verdant_synthesis::model::compiled_voice_bank_sha256(),
        "bundled_voice_policy_sha256": bundled_voice::compiled_policy_sha256(),
        "registry_schema_version": 1,
        "managed_default": true,
        "immutable_voice_pins": true
    })
}

pub fn capabilities(config: &Config) -> Result<Value> {
    capabilities::describe(config)
}

pub fn event_record(event: &str, request: Option<&Value>, fields: Value) -> Value {
    let mut record = fields.as_object().cloned().unwrap_or_default();
    record.insert("protocol".into(), PROTOCOL.into());
    record.insert("event".into(), event.into());
    if let Some(request) = request {
        for key in ["request_id", "job_id", "revision"] {
            if let Some(value) = request.get(key) {
                record.insert(key.into(), value.clone());
            }
        }
    }
    Value::Object(record)
}

pub fn emit(event: &str, request: Option<&Value>, fields: Value) -> Result<()> {
    let record = event_record(event, request, fields);
    let _guard = OUTPUT.get_or_init(|| Mutex::new(())).lock().unwrap_or_else(|p| p.into_inner());
    let mut stdout = io::stdout().lock();
    serde_json::to_writer(&mut stdout, &record)?;
    stdout.write_all(b"\n")?;
    stdout.flush()?;
    Ok(())
}

pub fn admit_voice(config: &Config, request: &Value) -> Result<Value> {
    let path = config.voice_registry.as_ref().context("admit_voice requires --voice-registry")?;
    let mut registry = verdant_backend::voices::VoiceRegistry::load_or_empty(path)?;
    let value = &request["assets"];
    let asset = |key: &str| -> Result<Option<PathBuf>> {
        value.get(key).map(|v| runtime::absolute(Path::new(v.as_str().context("voice asset path")?))).transpose()
    };
    let reference = request["reference"].as_str().unwrap();
    let assets = verdant_backend::voices::VoiceAssets {
        voice_package: asset("voice_package")?,
        token: asset("token")?,
        model: asset("model")?,
        ..Default::default()
    };
    if reference == verdant_backend::voices::DESKTOP_ORIGINAL_REFERENCE {
        ensure!(
            assets.voice_package.is_none() && assets.token.is_some() && assets.model.is_some(),
            "original admission requires the exact raw token and model"
        );
    } else {
        ensure!(
            assets.voice_package.is_some() && assets.token.is_none() && assets.model.is_none(),
            "voice admission requires a verdant-voice package"
        );
    }
    let selected = registry.install_with(
        path,
        request["reference"].as_str().unwrap(),
        request["display_name"].as_str().unwrap(),
        assets,
        |assets| {
            (|| -> Result<verdant_backend::voices::VoiceAdmission> {
                let mut source_receipt = None;
                let voice = if let Some(path) = &assets.voice_package {
                    let mut evidence: verdant_backend::voices::SourceEvidence = serde_json::from_value(
                        request
                            .get("source_evidence")
                            .cloned()
                            .context("verdant-voice import requires actual original token/binary and rights attestation")?,
                    )?;
                    evidence.token = runtime::absolute(&evidence.token)?;
                    evidence.model = runtime::absolute(&evidence.model)?;
                    let before = evidence.verified_hashes()?;
                    let package = verdant_synthesis::model::load_voice_package_for_source_import(
                        path,
                        &evidence.token,
                        &evidence.model,
                    )?;
                    let library = runtime::onnxruntime_path(config)?;
                    let options = json!({"onnxruntime_library": library});
                    let mut imported = config.clone();
                    imported.original = None;
                    imported.voice_package = Some(path.clone());
                    imported.bundled_voice = None;
                    imported.selection = None;
                    imported.asset_sha256.clear();
                    runtime::validate_voice_package(&imported, &package, &options)?;
                    let after = verdant_backend::voices::verify_source_evidence(&evidence, package.source_manifest_sha256())?;
                    ensure!(
                        before == after.original_source_sha256,
                        "original source bytes changed during voice import"
                    );
                    source_receipt = Some(after);
                    package.voice
                } else {
                    let mut original = config.clone();
                    original.original = Some((
                        assets.token.clone().context("token required")?,
                        assets.model.clone().context("model required")?,
                    ));
                    runtime::load_original(&original)?
                };
                Ok(verdant_backend::voices::VoiceAdmission {
                    source_sha256: runtime::voice_sources(&voice)?,
                    source_receipt,
                    package_receipt: None,
                })
            })()
            .map_err(|e| format!("{e:#}"))
        },
    )?;
    Ok(json!({
        "reference": selected.reference,
        "display_name": selected.display_name,
        "cache_identity": selected.cache_identity,
        "source_sha256": selected.source_sha256,
        "historical_identity_confirmed": selected.historical_identity_confirmed
    }))
}

pub fn change_default_voice(config: &Config, reference: &str, managed_upgrade: bool) -> Result<Value> {
    let path = config.voice_registry.as_ref().context("default selection requires --voice-registry")?;
    let registry_before = fs::read(path)?;
    let mut registry = verdant_backend::voices::VoiceRegistry::load(path)?;
    let before = registry.selection(reference)?;
    let route = if reference == verdant_backend::voices::DESKTOP_ORIGINAL_REFERENCE {
        "C0"
    } else {
        "verdant-voice"
    };
    let selected = config.selected(&json!({"voice_ref": reference, "route": route}))?;
    if selected.original.is_none() {
        let package = runtime::admitted_voice_package(&selected)?;
        let options = json!({"onnxruntime_library": runtime::onnxruntime_path(&selected)?});
        runtime::validate_voice_package(&selected, &package, &options)?;
    } else {
        runtime::load_original(&selected)?;
    }
    ensure!(
        registry.selection(reference)?.source_sha256 == before.source_sha256,
        "voice assets changed during default selection"
    );
    ensure!(
        fs::read(path)? == registry_before,
        "registry changed during default validation; retry against the current selection"
    );
    let changed = if managed_upgrade {
        registry.upgrade_default(reference)?
    } else {
        registry.set_default(Some(reference))?;
        true
    };
    if changed {
        registry.save_atomic(path)?;
    }
    Ok(json!({
        "requested_reference": reference,
        "default_voice": registry.default_reference(),
        "changed": changed,
        "preserved_explicit_default": managed_upgrade && !changed,
        "track_selections_changed": false
    }))
}

/// Execute a single `ogd-worker/1` render request in-process without spawning a
/// subprocess, returning the `completed` event payload.
pub fn execute_in_process(
    config: &Config,
    request: &Value,
    on_event: &mut dyn FnMut(Value) -> Result<()>,
) -> Result<Value> {
    admission::request(request)?;
    ensure!(request["op"] == "render", "execute_in_process requires op == \"render\"");
    let mut selected = config.selected(request)?;
    admission::render(request, &selected)?;
    let trace = request.get("trace").and_then(Value::as_bool).unwrap_or(selected.trace);
    let job_id = request["job_id"].as_str().unwrap().to_owned();
    let folder = selected.workspace.join("jobs").join(&job_id);
    ensure!(!folder.exists(), "Use a fresh job_id; archived jobs are immutable");
    fs::create_dir_all(folder.parent().unwrap())?;
    ensure!(folder.parent().unwrap().canonicalize()?.starts_with(&selected.workspace), "jobs directory escapes workspace");
    fs::create_dir(&folder)?;
    let job_directory = format!("jobs/{job_id}");
    if trace {
        selected.asset_sha256 = runtime::asset_hashes(&selected)?;
        artifacts::write_json(&folder.join("request.json"), request)?;
        selected.request_sha256 = artifacts::sha(&folder.join("request.json"))?;
        artifacts::write_json(&folder.join("worker-config.json"), &serde_json::to_value(&selected)?)?;
    }
    on_event(event_record("accepted", Some(request), json!({"job_directory": job_directory})))?;
    let started = Instant::now();
    let mut result = pipeline::execute_with_progress(&selected, request, &folder, trace, trace, &mut |fields| {
        on_event(event_record("progress", Some(request), fields))
    })?;
    result["artifacts"] = serde_json::to_value(artifacts::collect(&folder, &selected.workspace)?)?;
    result["elapsed_seconds"] = started.elapsed().as_secs_f64().into();
    result["job_directory"] = job_directory.into();
    if let Some(object) = result.as_object_mut() {
        object.remove("status");
    }
    let terminal = event_record("completed", Some(request), result);
    if trace {
        artifacts::write_json(&folder.join("worker-result.json"), &terminal)?;
    }
    on_event(terminal.clone())?;
    Ok(terminal)
}

/// In-process `ogd-worker/1` engine for embedded desktop and Android hosts.
pub struct InProcessEngine {
    config: Config,
    state: Mutex<InProcessState>,
}

#[derive(Default)]
struct InProcessState {
    active: BTreeSet<String>,
    finished: BTreeMap<String, String>,
}

impl InProcessEngine {
    pub fn new(mut config: Config) -> Result<Self> {
        config.initialize()?;
        Ok(Self { config, state: Mutex::new(InProcessState::default()) })
    }

    pub fn from_env() -> Result<Self> {
        Self::new(Config::from_env()?)
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn capabilities(&self) -> Result<Value> {
        capabilities(&self.config)
    }

    pub fn admit_voice(&self, request: &Value) -> Result<Value> {
        admission::request(request)?;
        ensure!(request["op"] == "admit_voice", "admit_voice requires op == \"admit_voice\"");
        admit_voice(&self.config, request)
    }

    pub fn render(&self, request: &Value, on_event: &mut dyn FnMut(Value) -> Result<()>) -> Result<Value> {
        admission::request(request)?;
        ensure!(request["op"] == "render", "render requires op == \"render\"");
        let job_id = request["job_id"].as_str().unwrap().to_owned();
        {
            let mut state = self.state.lock().unwrap();
            if state.active.len() >= max_active_jobs() {
                let rejected = event_record(
                    "rejected",
                    Some(request),
                    json!({"code": "BUSY", "message": "Worker active-job limit reached; cancel/coalesce revisions in the client"}),
                );
                on_event(rejected.clone())?;
                return Ok(rejected);
            }
            if state.active.contains(&job_id) || state.finished.contains_key(&job_id) {
                let rejected = event_record(
                    "rejected",
                    Some(request),
                    json!({"code": "DUPLICATE_JOB", "message": "Use a fresh job_id; archived jobs are immutable"}),
                );
                on_event(rejected.clone())?;
                return Ok(rejected);
            }
            state.active.insert(job_id.clone());
        }
        let outcome = execute_in_process(&self.config, request, on_event);
        let mut state = self.state.lock().unwrap();
        state.active.remove(&job_id);
        match outcome {
            Ok(terminal) => {
                state.finished.insert(job_id, "completed".into());
                Ok(terminal)
            }
            Err(error) => {
                let msg = format!("{error:#}");
                let folder = self.config.workspace.join("jobs").join(&job_id);
                let terminal = if folder.exists() {
                    state.finished.insert(job_id.clone(), "failed".into());
                    event_record(
                        "failed",
                        Some(request),
                        json!({"code": "RENDER_FAILED", "message": msg, "job_directory": format!("jobs/{job_id}")}),
                    )
                } else {
                    event_record("rejected", Some(request), json!({"code": "INVALID_REQUEST", "message": msg}))
                };
                on_event(terminal.clone())?;
                Ok(terminal)
            }
        }
    }

    pub fn handle(&self, request: &Value, on_event: &mut dyn FnMut(Value) -> Result<()>) -> Result<Value> {
        admission::request(request)?;
        match request["op"].as_str().unwrap() {
            "capabilities" => {
                let record = event_record("capabilities", Some(request), json!({"capabilities": self.capabilities()?}));
                on_event(record.clone())?;
                Ok(record)
            }
            "admit_voice" => {
                let record = event_record("voice_admitted", Some(request), admit_voice(&self.config, request)?);
                on_event(record.clone())?;
                Ok(record)
            }
            "render" => self.render(request, on_event),
            "cancel" => {
                let job_id = request["job_id"].as_str().unwrap();
                let state = self.state.lock().unwrap();
                let active_match = state.active.contains(job_id);
                let record = event_record(
                    "cancel_ack",
                    Some(request),
                    json!({"active_match": active_match, "previous_terminal": state.finished.get(job_id)}),
                );
                drop(state);
                on_event(record.clone())?;
                Ok(record)
            }
            "shutdown" => {
                let record = event_record("shutdown", Some(request), json!({}));
                on_event(record.clone())?;
                Ok(record)
            }
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TempRoot(PathBuf);
    impl TempRoot {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let root = std::env::temp_dir().join(format!(
                "verdant-inprocess-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&root).unwrap();
            Self(root)
        }
    }
    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn in_process_engine_reports_capabilities_and_handles_protocol_ops() {
        let root = TempRoot::new();
        let mut config = Config::new(root.0.join("render"), root.0.clone());
        config.voice_registry = Some(root.0.join("voices.json"));
        let engine = InProcessEngine::new(config).unwrap();

        let caps = engine.capabilities().unwrap();
        assert_eq!(caps["protocol"], PROTOCOL);
        assert_eq!(caps["voices"]["version"], 1);

        let mut events = Vec::new();
        let cap_ev = engine
            .handle(
                &json!({"protocol": PROTOCOL, "request_id": "c1", "op": "capabilities"}),
                &mut |ev| {
                    events.push(ev);
                    Ok(())
                },
            )
            .unwrap();
        assert_eq!(cap_ev["event"], "capabilities");
        assert_eq!(events.len(), 1);

        let render_ev = engine
            .handle(
                &json!({
                    "protocol": PROTOCOL,
                    "request_id": "r1",
                    "op": "render",
                    "job_id": "missing-voice",
                    "revision": 0,
                    "route": "verdant-voice",
                    "payload": {
                        "kind": "native_score",
                        "score": {"segments": [{"vowel": "a", "duration_seconds": 0.3, "midi_note": 64}]}
                    }
                }),
                &mut |ev| {
                    events.push(ev);
                    Ok(())
                },
            )
            .unwrap();
        assert_eq!(render_ev["event"], "rejected");
        assert!(!root.0.join("render/jobs/missing-voice").exists());

        let cancel_ev = engine
            .handle(
                &json!({"protocol": PROTOCOL, "request_id": "x1", "op": "cancel", "job_id": "missing-voice"}),
                &mut |ev| {
                    events.push(ev);
                    Ok(())
                },
            )
            .unwrap();
        assert_eq!(cancel_ev["event"], "cancel_ack");
        assert_eq!(cancel_ev["active_match"], false);

        let shutdown_ev = engine
            .handle(
                &json!({"protocol": PROTOCOL, "request_id": "s1", "op": "shutdown"}),
                &mut |ev| {
                    events.push(ev);
                    Ok(())
                },
            )
            .unwrap();
        assert_eq!(shutdown_ev["event"], "shutdown");
    }
}
