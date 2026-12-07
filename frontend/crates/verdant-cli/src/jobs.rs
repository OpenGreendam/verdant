//! Atomic job runner and durable workspace receipts (`verdant-cli-job/1`).

use std::{
    fs::{self, File, OpenOptions, TryLockError},
    io::{self, Read, Write},
    path::{Component, Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize, ser::{SerializeMap, SerializeSeq}};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{CliError, protocol::MAX_REQUEST_BYTES};

const SCHEMA: &str = "verdant-cli-job/1";
const MAX_RECEIPT_BYTES: usize = 8 * 1024 * 1024;
const MAX_PROGRESS_BYTES: usize = 64 * 1024;
const MAX_ARTIFACTS: usize = 4096;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum State { Queued, Running, Cancelling, Succeeded, Failed, Cancelled, Interrupted }

impl State {
    fn terminal(self) -> bool {
        matches!(self, Self::Succeeded | Self::Failed | Self::Cancelled | Self::Interrupted)
    }
}

#[derive(Clone, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
struct Idempotency { scope: String, key: String }

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Owner { generation: String, pid: u32 }

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Termination { reason: String, observed_at_ms: u64, process: Option<Value> }

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
struct Artifact {
    path: String,
    bytes: u64,
    sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    role: Option<ArtifactRole>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum ArtifactRole { Audio, Report }

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    schema: String,
    job_id: String,
    workspace: String,
    request_digest: String,
    fingerprint: String,
    idempotency: Option<Idempotency>,
    retry_of: Option<String>,
    input: Value,
    state: State,
    created_at_ms: u64,
    updated_at_ms: u64,
    started_at_ms: Option<u64>,
    owner: Option<Owner>,
    progress_sequence: u64,
    progress: Option<Value>,
    termination: Option<Termination>,
    error: Option<Value>,
    result: Option<Value>,
    artifacts: Vec<Artifact>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct CancelMarker {
    schema: String,
    job_id: String,
    request_digest: String,
    generation: String,
    requested_at_ms: u64,
}

#[derive(Clone)]
struct Store { workspace: PathBuf, root: PathBuf, workspace_text: String }

pub struct WorkspaceLease { _file: File }

pub struct JobContext {
    pub id: String,
    pub request_digest: String,
    pub fingerprint: String,
    store: Store,
    generation: String,
}

impl JobContext {
    pub fn is_cancelled(&self) -> Result<bool, CliError> {
        let path = self.store.job_dir(&self.id).join("cancel.json");
        let Some(marker) = read_optional::<CancelMarker>(&path, MAX_PROGRESS_BYTES)? else { return Ok(false); };
        if marker.schema != SCHEMA || marker.job_id != self.id
            || marker.request_digest != self.request_digest || marker.generation != self.generation
        {
            return Err(invalid_receipt(&self.id, "cancellation marker belongs to another invocation"));
        }
        Ok(true)
    }

    pub fn check_cancelled(&self) -> Result<(), CliError> {
        if self.is_cancelled()? { Err(cancelled(&self.id)) } else { Ok(()) }
    }

    pub fn progress(&self, data: Value) -> Result<(), CliError> {
        check_size(&data, MAX_PROGRESS_BYTES)?;
        let _index = self.store.index_lock()?;
        let mut receipt = self.store.read(&self.id)?;
        if !matches!(receipt.state, State::Running | State::Cancelling)
            || receipt.owner.as_ref().is_none_or(|o| o.generation != self.generation)
        {
            return Err(invalid_receipt(&self.id, "progress came from an inactive invocation"));
        }
        receipt.progress_sequence = receipt.progress_sequence.checked_add(1)
            .ok_or_else(|| invalid_receipt(&self.id, "progress sequence overflow"))?;
        receipt.progress = Some(data);
        receipt.touch();
        self.store.save(&receipt)
    }
}

pub fn run(
    params: &Value,
    fingerprint: &str,
    invoke: impl FnOnce(&JobContext) -> Result<Value, CliError>,
) -> Result<Value, CliError> {
    valid_text(fingerprint, "fingerprint", 4096)?;
    let controls = Controls::parse(params)?;
    let store = Store::open(params, true)?.ok_or_else(|| internal("job store was not created"))?;
    let input = normalized_input(params, &store)?;
    let digest = request_digest(&input, fingerprint)?;
    let index = store.index_lock()?;
    let mut existing = None;
    if let Some(id) = &controls.job_id {
        existing = Some(store.read(id)?);
    } else if let Some(identity) = &controls.idempotency {
        for id in store.ids()? {
            let mut receipt = store.read(&id)?;
            store.reconcile(&mut receipt)?;
            if receipt.idempotency.as_ref() == Some(identity) {
                if existing.is_some() {
                    return Err(invalid_receipt(&id, "idempotency identity has multiple receipts"));
                }
                existing = Some(receipt);
            }
        }
    }
    if let Some(receipt) = &mut existing {
        store.reconcile(receipt)?;
        if receipt.request_digest != digest || receipt.fingerprint != fingerprint
            || receipt.retry_of != controls.retry_of
            || controls.idempotency.as_ref().is_some_and(|id| receipt.idempotency.as_ref() != Some(id))
        {
            return Err(CliError::new("INVALID_ARGUMENT", "job or idempotency key is bound to a different pinned request")
                .with_details(json!({"job_id":receipt.job_id,"expected_request_digest":receipt.request_digest,"received_request_digest":digest})));
        }
        if receipt.state.terminal() {
            let receipt = existing.take().unwrap();
            drop(index);
            return replay(&store, receipt);
        }
        if receipt.state != State::Queued {
            return Err(CliError::new("PROJECT_BUSY", "the original job still holds its execution lease")
                .with_details(json!({"job_id":receipt.job_id,"state":receipt.state})));
        }
    }
    let _slot = store.slot()?;
    let new_job = existing.is_none();
    let mut receipt = existing.unwrap_or_else(|| {
        Receipt::new(&store, Uuid::new_v4().to_string(), input, fingerprint.to_owned(), digest, controls.idempotency, None)
    });
    let generation = Uuid::new_v4().to_string();
    receipt.state = State::Running;
    receipt.started_at_ms = Some(now_ms());
    receipt.owner = Some(Owner { generation: generation.clone(), pid: std::process::id() });
    receipt.touch();
    let _lease = if new_job {
        store.create(&receipt)?
    } else {
        let lease = store.try_job_lease(&receipt.job_id)?
            .ok_or_else(|| CliError::new("PROJECT_BUSY", "job execution lease is already held"))?;
        store.save(&receipt)?;
        lease
    };
    let context = JobContext {
        id: receipt.job_id.clone(), request_digest: receipt.request_digest.clone(),
        fingerprint: receipt.fingerprint.clone(), store: store.clone(), generation,
    };
    drop(index);

    let outcome = context.check_cancelled().and_then(|()| invoke(&context)).and_then(|mut result| {
        bind_result(&receipt, &mut result)?;
        let artifacts = verify_outputs(&store, &receipt, &result)?;
        result["artifacts"] = serde_json::to_value(&artifacts).map_err(internal)?;
        Ok((result, artifacts))
    });
    let _index = store.index_lock()?;
    let mut current = store.read(&receipt.job_id)?;
    if !matches!(current.state, State::Running | State::Cancelling)
        || current.request_digest != receipt.request_digest
        || current.owner.as_ref().is_none_or(|o| o.generation != context.generation)
    {
        return Err(invalid_receipt(&receipt.job_id, "terminal event came from an inactive invocation"));
    }
    let outcome = match context.is_cancelled() {
        Err(error) => Err(error),
        Ok(true) if outcome.is_ok() => Err(cancelled(&context.id)),
        _ => outcome,
    };
    match outcome {
        Ok((result, artifacts)) => {
            current.state = State::Succeeded;
            current.termination = Some(Termination {
                reason: "completed".into(), observed_at_ms: now_ms(), process: result.get("termination").cloned(),
            });
            current.artifacts = artifacts;
            current.result = Some(result);
            current.touch();
            store.save(&current)?;
            Ok(current.result.take().unwrap())
        }
        Err(error) => {
            let error = with_job(error, &context.id);
            current.fail(&error, if error.code == "CANCELLED" { State::Cancelled } else { State::Failed })?;
            store.save(&current)?;
            Err(error)
        }
    }
}

pub fn workspace_lease(params: &Value) -> Result<WorkspaceLease, CliError> {
    let store = Store::open(params, true)?.ok_or_else(|| internal("job store was not created"))?;
    let _index = store.index_lock()?;
    store.slot()
}

pub fn dispatch(op: &str, params: Value) -> Option<Result<Value, CliError>> {
    Some(match op {
        "job.list" => list(&params),
        "job.inspect" => inspect(&params, false),
        "job.verify" => inspect(&params, true),
        "job.cancel" => cancel(&params),
        "job.retry" => prepare_retry(&params),
        _ => return None,
    })
}

pub fn prepare_retry(params: &Value) -> Result<Value, CliError> {
    fields(params, &["workspace", "job_id", "output", "report"])?;
    let id = job_id(params)?;
    let store = existing_store(params)?;
    let _index = store.index_lock()?;
    let mut previous = store.read(id)?;
    store.reconcile(&mut previous)?;
    if !previous.state.terminal() {
        return Err(CliError::new("PROJECT_BUSY", "only a terminal job can be retried")
            .with_details(json!({"job_id":id,"state":previous.state})));
    }
    let new_id = Uuid::new_v4().to_string();
    let mut input = previous.input.clone();
    for field in ["output", "report"] {
        if let Some(old) = input.get(field).and_then(Value::as_str) {
            let destination = retry_destination(old, params.get(field), &new_id)?;
            if ["path", "output", "report"].iter().any(|f| previous.input.get(*f).and_then(Value::as_str) == Some(destination.as_str())) {
                return Err(invalid("retry destination must differ from the original project and outputs"));
            }
            input[field] = Value::String(destination);
        } else if params.get(field).is_some() {
            return Err(invalid(format!("the original job has no {field} destination")));
        }
    }
    if input.get("output").is_some() && input.get("output") == input.get("report") {
        return Err(invalid("retry output and report must have different destinations"));
    }
    input["overwrite"] = Value::Bool(false);
    check_size(&input, MAX_REQUEST_BYTES)?;
    let digest = request_digest(&input, &previous.fingerprint)?;
    let receipt = Receipt::new(&store, new_id.clone(), input, previous.fingerprint, digest, None, Some(id.to_owned()));
    let _lease = store.create(&receipt)?;
    let mut request = receipt.input;
    request["job_id"] = json!(new_id);
    request["retry_of"] = json!(id);
    Ok(json!({"job_id":new_id,"retry_of":id,"state":"queued","prepared":true,"params":request}))
}

pub fn fail_prepared(params: &Value, error: &CliError) -> Result<(), CliError> {
    let controls = Controls::parse(params)?;
    let id = controls.job_id.as_deref().ok_or_else(|| invalid("prepared job_id is required"))?;
    let store = existing_store(params)?;
    let _index = store.index_lock()?;
    let mut receipt = store.read(id)?;
    let input = normalized_input(params, &store)?;
    if receipt.request_digest != request_digest(&input, &receipt.fingerprint)? || receipt.retry_of != controls.retry_of {
        return Err(invalid_receipt(id, "preflight failure belongs to a different prepared request"));
    }
    store.reconcile(&mut receipt)?;
    if receipt.state.terminal() { return Ok(()); }
    if receipt.state != State::Queued || receipt.owner.is_some() {
        return Err(CliError::new("PROJECT_BUSY", "prepared job has already started").with_details(json!({"job_id":id})));
    }
    let _lease = store.try_job_lease(id)?
        .ok_or_else(|| CliError::new("PROJECT_BUSY", "prepared job execution lease is held"))?;
    receipt.fail(error, State::Failed)?;
    store.save(&receipt)
}

fn list(params: &Value) -> Result<Value, CliError> {
    fields(params, &["workspace", "limit"])?;
    let limit = match params.get("limit") {
        None => 100,
        Some(v) => v.as_u64().filter(|l| (1..=1000).contains(l)).ok_or_else(|| invalid("limit must be 1..=1000"))? as usize,
    };
    let Some(store) = Store::open(params, false)? else { return Ok(json!({"jobs":[],"total":0})); };
    let _index = store.index_lock()?;
    let mut receipts = Vec::new();
    for id in store.ids()? {
        let mut r = store.read(&id)?;
        store.reconcile(&mut r)?;
        receipts.push(r);
    }
    receipts.sort_unstable_by(|a, b| b.created_at_ms.cmp(&a.created_at_ms).then_with(|| a.job_id.cmp(&b.job_id)));
    let total = receipts.len();
    let jobs: Vec<Value> = receipts.into_iter().take(limit).map(|r| json!({
        "job_id":r.job_id,"state":r.state,"retry_of":r.retry_of,"created_at_ms":r.created_at_ms,
        "updated_at_ms":r.updated_at_ms,"request_digest":r.request_digest,"fingerprint":r.fingerprint,
        "progress_sequence":r.progress_sequence,"progress":r.progress,"error":r.error,"artifacts_verified":false,
    })).collect();
    Ok(json!({"jobs":jobs,"total":total}))
}

fn inspect(params: &Value, require_success: bool) -> Result<Value, CliError> {
    fields(params, &["workspace", "job_id"])?;
    let id = job_id(params)?;
    let store = existing_store(params)?;
    let index = store.index_lock()?;
    let mut receipt = store.read(id)?;
    store.reconcile(&mut receipt)?;
    drop(index);
    if require_success && receipt.state != State::Succeeded {
        return Err(invalid("job has no successful output graph to verify").with_details(json!({"job_id":id,"state":receipt.state})));
    }
    let verified = receipt.state == State::Succeeded;
    if let Some(result) = receipt.result.as_ref().filter(|_| verified) {
        if verify_outputs(&store, &receipt, result)? != receipt.artifacts {
            return Err(invalid_receipt(id, "verified artifacts differ from the receipt"));
        }
    }
    let mut value = serde_json::to_value(receipt).map_err(internal)?;
    value["artifacts_verified"] = json!(verified);
    Ok(value)
}

fn cancel(params: &Value) -> Result<Value, CliError> {
    fields(params, &["workspace", "job_id"])?;
    let id = job_id(params)?;
    let store = existing_store(params)?;
    let _index = store.index_lock()?;
    let mut receipt = store.read(id)?;
    store.reconcile(&mut receipt)?;
    if receipt.state.terminal() {
        return Ok(json!({"job_id":id,"state":receipt.state,"cancel_requested":false,"terminal":true}));
    }
    if receipt.state == State::Queued {
        let _lease = store.try_job_lease(id)?.ok_or_else(|| CliError::new("PROJECT_BUSY", "queued job execution lease is held"))?;
        receipt.fail(&cancelled(id), State::Cancelled)?;
        store.save(&receipt)?;
        return Ok(json!({"job_id":id,"state":"cancelled","cancel_requested":true,"terminal":true}));
    }
    let owner = receipt.owner.as_ref().ok_or_else(|| invalid_receipt(id, "running job has no lease generation"))?;
    let marker = CancelMarker {
        schema: SCHEMA.into(), job_id: id.to_owned(), request_digest: receipt.request_digest.clone(),
        generation: owner.generation.clone(), requested_at_ms: now_ms(),
    };
    let marker_path = store.job_dir(id).join("cancel.json");
    if let Some(old) = read_optional::<CancelMarker>(&marker_path, MAX_PROGRESS_BYTES)? {
        if old.schema != marker.schema || old.job_id != marker.job_id
            || old.request_digest != marker.request_digest || old.generation != marker.generation
        {
            return Err(invalid_receipt(id, "cancellation marker belongs to another invocation"));
        }
    } else {
        atomic_json(&marker_path, &marker)?;
    }
    receipt.state = State::Cancelling;
    receipt.touch();
    store.save(&receipt)?;
    Ok(json!({"job_id":id,"state":"cancelling","cancel_requested":true,"terminal":false}))
}

impl Receipt {
    fn new(store: &Store, id: String, input: Value, fingerprint: String, digest: String,
        idempotency: Option<Idempotency>, retry_of: Option<String>) -> Self
    {
        let created = now_ms();
        Self {
            schema: SCHEMA.into(), job_id: id, workspace: store.workspace_text.clone(), request_digest: digest,
            fingerprint, idempotency, retry_of, input, state: State::Queued, created_at_ms: created, updated_at_ms: created,
            started_at_ms: None, owner: None, progress_sequence: 0, progress: None, termination: None, error: None,
            result: None, artifacts: Vec::new(),
        }
    }
    fn touch(&mut self) { self.updated_at_ms = self.updated_at_ms.max(now_ms()); }
    fn fail(&mut self, error: &CliError, state: State) -> Result<(), CliError> {
        self.state = state;
        self.termination = Some(Termination {
            reason: match state {
                State::Cancelled => "cancelled",
                State::Interrupted => "lease_released_without_terminal",
                _ => "render_failed",
            }.into(),
            observed_at_ms: now_ms(),
            process: error.details.as_ref().and_then(|d| d.get("termination")).cloned(),
        });
        self.error = Some(serde_json::to_value(error).map_err(internal)?);
        self.result = None;
        self.artifacts.clear();
        self.touch();
        Ok(())
    }
}

impl Store {
    fn open(params: &Value, create: bool) -> Result<Option<Self>, CliError> {
        let text = params.get("workspace").and_then(Value::as_str).ok_or_else(|| invalid("workspace is required"))?;
        valid_text(text, "workspace", 32 * 1024)?;
        if create { fs::create_dir_all(text).map_err(io_error)?; }
        let workspace = fs::canonicalize(text).map_err(io_error)?;
        if !workspace.is_dir() { return Err(invalid("workspace must be a directory")); }
        let workspace_text = utf8_path(&workspace)?;
        let parent = workspace.join(".verdant-cli");
        let root = parent.join("jobs");
        for path in [&parent, &root] {
            match fs::symlink_metadata(path) {
                Ok(m) if m.is_dir() && !m.file_type().is_symlink() => {}
                Ok(_) => return Err(invalid("job store must contain real directories, without symlinks")),
                Err(e) if e.kind() == io::ErrorKind::NotFound && create => {
                    if let Err(err) = fs::create_dir(path) {
                        if err.kind() != io::ErrorKind::AlreadyExists { return Err(io_error(err)); }
                        let m = fs::symlink_metadata(path).map_err(io_error)?;
                        if !m.is_dir() || m.file_type().is_symlink() { return Err(invalid("unsafe job store directory")); }
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
                Err(e) => return Err(io_error(e)),
            }
        }
        Ok(Some(Self { workspace, root, workspace_text }))
    }

    fn job_dir(&self, id: &str) -> PathBuf { self.root.join(id) }
    fn index_lock(&self) -> Result<File, CliError> {
        let file = open_lock(&self.root.join("index.lock"))?;
        file.lock().map_err(lock_error)?;
        Ok(file)
    }
    fn slot(&self) -> Result<WorkspaceLease, CliError> {
        let file = open_lock(&self.root.join("workspace.lock"))?;
        if !try_lock(&file)? {
            return Err(CliError::new("RESOURCE_EXHAUSTED", "workspace render/cache budget is already in use")
                .with_details(json!({"workspace":self.workspace_text,"max_active_jobs":1})));
        }
        Ok(WorkspaceLease { _file: file })
    }
    fn try_job_lease(&self, id: &str) -> Result<Option<File>, CliError> {
        validate_id(id)?;
        let file = open_lock(&self.job_dir(id).join("lease.lock"))?;
        Ok(if try_lock(&file)? { Some(file) } else { None })
    }
    fn ids(&self) -> Result<Vec<String>, CliError> {
        let mut ids = Vec::new();
        for entry in fs::read_dir(&self.root).map_err(io_error)? {
            let entry = entry.map_err(io_error)?;
            let name = entry.file_name().into_string().map_err(|_| invalid("job store entry is not UTF-8"))?;
            if matches!(name.as_str(), "index.lock" | "workspace.lock") || name.starts_with(".prepare-") { continue; }
            validate_id(&name).map_err(|_| invalid_receipt(&name, "unexpected job store entry"))?;
            let meta = fs::symlink_metadata(entry.path()).map_err(io_error)?;
            if !meta.is_dir() || meta.file_type().is_symlink() { return Err(invalid_receipt(&name, "job directory must not be a symlink")); }
            ids.push(name);
        }
        ids.sort_unstable();
        Ok(ids)
    }
    fn read(&self, id: &str) -> Result<Receipt, CliError> {
        validate_id(id)?;
        let receipt: Receipt = read_required(&self.job_dir(id).join("receipt.json"), MAX_RECEIPT_BYTES)?;
        self.validate(&receipt, id)?;
        Ok(receipt)
    }
    fn validate(&self, r: &Receipt, id: &str) -> Result<(), CliError> {
        let bad = |msg| invalid_receipt(id, msg);
        if r.schema != SCHEMA || r.job_id != id || r.workspace != self.workspace_text
            || r.input.get("workspace").and_then(Value::as_str) != Some(self.workspace_text.as_str())
            || r.input.as_object().is_some_and(|i| ["job_id", "retry_of", "idempotency_key", "idempotency_scope"].iter().any(|k| i.contains_key(*k)))
            || r.updated_at_ms < r.created_at_ms
        { return Err(bad("receipt identity or input does not match its workspace")); }
        valid_text(&r.fingerprint, "receipt fingerprint", 4096).map_err(|_| bad("invalid pinned fingerprint"))?;
        if request_digest(&r.input, &r.fingerprint)? != r.request_digest {
            return Err(bad("receipt does not match its canonical pinned request digest"));
        }
        if let Some(prev) = &r.retry_of {
            validate_id(prev).map_err(|_| bad("invalid retry lineage"))?;
            if prev == id { return Err(bad("job cannot retry itself")); }
        }
        if let Some(owner) = &r.owner { validate_id(&owner.generation).map_err(|_| bad("invalid execution generation"))?; }
        if r.owner.is_some() != r.started_at_ms.is_some() { return Err(bad("execution owner and start time disagree")); }
        match r.state {
            State::Queued if r.owner.is_some() || r.termination.is_some() || r.error.is_some() || r.result.is_some() || !r.artifacts.is_empty() =>
                return Err(bad("queued receipt contains execution results")),
            State::Running | State::Cancelling if r.owner.is_none() || r.termination.is_some() || r.error.is_some() || r.result.is_some() || !r.artifacts.is_empty() =>
                return Err(bad("active receipt has inconsistent execution state")),
            State::Succeeded => {
                let res = r.result.as_ref().ok_or_else(|| bad("successful receipt has no result"))?;
                if r.owner.is_none() || r.termination.as_ref().is_none_or(|e| e.reason != "completed") || r.error.is_some() || r.artifacts.is_empty()
                    || res.get("job_id").and_then(Value::as_str) != Some(id)
                    || res.get("request_digest").and_then(Value::as_str) != Some(r.request_digest.as_str())
                    || res.get("fingerprint").and_then(Value::as_str) != Some(r.fingerprint.as_str())
                    || res.get("state").and_then(Value::as_str) != Some("succeeded")
                { return Err(bad("successful receipt is missing its complete result binding")); }
                if normalized_artifacts(self, r, res.get("artifacts"))? != r.artifacts {
                    return Err(bad("result artifact manifest does not match the receipt"));
                }
            }
            State::Failed | State::Cancelled | State::Interrupted => {
                if r.termination.is_none() || r.error.as_ref().is_none_or(|e| !e.is_object()) || r.result.is_some() || !r.artifacts.is_empty() {
                    return Err(bad("unsuccessful terminal receipt contains incomplete or published outputs"));
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn create(&self, receipt: &Receipt) -> Result<File, CliError> {
        self.validate(receipt, &receipt.job_id)?;
        let temp = tempfile::Builder::new().prefix(".prepare-").tempdir_in(&self.root).map_err(io_error)?;
        let lease = open_lock(&temp.path().join("lease.lock"))?;
        #[cfg(not(windows))]
        if !try_lock(&lease)? { return Err(internal("new job lease is unexpectedly held")); }
        #[cfg(windows)]
        drop(lease);
        atomic_json(&temp.path().join("receipt.json"), receipt)?;
        fs::rename(temp.path(), self.job_dir(&receipt.job_id)).map_err(|e| CliError::new("IO_ERROR", format!("publish job directory: {e}")))?;
        let _ = temp.keep();
        #[cfg(windows)]
        let lease = self.try_job_lease(&receipt.job_id)?.ok_or_else(|| internal("new job lease is unexpectedly held"))?;
        Ok(lease)
    }
    fn save(&self, receipt: &Receipt) -> Result<(), CliError> { atomic_json(&self.job_dir(&receipt.job_id).join("receipt.json"), receipt) }
    fn reconcile(&self, receipt: &mut Receipt) -> Result<(), CliError> {
        if !matches!(receipt.state, State::Running | State::Cancelling) { return Ok(()); }
        let Some(_lease) = self.try_job_lease(&receipt.job_id)? else { return Ok(()); };
        let error = CliError::new("WORKER_FAILED", "execution lease was released without a committed terminal receipt")
            .with_details(json!({"job_id":receipt.job_id,"state":"interrupted","retry_required":true}));
        receipt.fail(&error, State::Interrupted)?;
        self.save(receipt)
    }
}

struct Controls { job_id: Option<String>, retry_of: Option<String>, idempotency: Option<Idempotency> }
impl Controls {
    fn parse(params: &Value) -> Result<Self, CliError> {
        if !params.is_object() { return Err(invalid("params must be an object")); }
        let job_id = optional_text(params, "job_id", 36)?;
        let retry_of = optional_text(params, "retry_of", 36)?;
        if let Some(id) = &job_id { validate_id(id)?; }
        if let Some(id) = &retry_of {
            validate_id(id)?;
            if job_id.is_none() { return Err(invalid("retry_of requires a prepared job_id")); }
        }
        let key = optional_text(params, "idempotency_key", 256)?;
        let scope = optional_text(params, "idempotency_scope", 32 * 1024 - 8)?;
        if scope.is_some() && key.is_none() { return Err(invalid("idempotency_scope requires idempotency_key")); }
        let idempotency = key.map(|key| {
            let scope = scope.map_or_else(|| format!("project:{}", params.get("path").and_then(Value::as_str).unwrap_or("workspace")), |s| format!("session:{s}"));
            valid_text(&scope, "idempotency scope", 32 * 1024)?;
            Ok(Idempotency { scope, key })
        }).transpose()?;
        Ok(Self { job_id, retry_of, idempotency })
    }
}

fn normalized_input(params: &Value, store: &Store) -> Result<Value, CliError> {
    let mut input = params.as_object().ok_or_else(|| invalid("params must be an object"))?.clone();
    for key in ["job_id", "retry_of", "idempotency_key", "idempotency_scope"] { input.remove(key); }
    input.insert("workspace".into(), Value::String(store.workspace_text.clone()));
    let input = Value::Object(input);
    check_size(&input, MAX_REQUEST_BYTES)?;
    Ok(input)
}

fn replay(store: &Store, receipt: Receipt) -> Result<Value, CliError> {
    if receipt.state == State::Succeeded {
        let result = receipt.result.as_ref().ok_or_else(|| invalid_receipt(&receipt.job_id, "successful result is missing"))?;
        if verify_outputs(store, &receipt, result)? != receipt.artifacts {
            return Err(invalid_receipt(&receipt.job_id, "replayed artifacts differ from the receipt"));
        }
        let mut result = receipt.result.unwrap();
        result["replayed"] = Value::Bool(true);
        return Ok(result);
    }
    let error = receipt.error.as_ref().ok_or_else(|| invalid_receipt(&receipt.job_id, "terminal error is missing"))?;
    let code: &'static str = match error.get("code").and_then(Value::as_str).unwrap_or("WORKER_FAILED") {
        "INVALID_ARGUMENT" => "INVALID_ARGUMENT", "INVALID_PROJECT" => "INVALID_PROJECT",
        "DECISION_REQUIRED" => "DECISION_REQUIRED", "REVISION_CONFLICT" => "REVISION_CONFLICT",
        "PROJECT_BUSY" => "PROJECT_BUSY", "UNSUPPORTED_CAPABILITY" => "UNSUPPORTED_CAPABILITY",
        "VOICE_NOT_ADMITTED" => "VOICE_NOT_ADMITTED", "VERSION_MISMATCH" => "VERSION_MISMATCH",
        "MISSING_ASSET" => "MISSING_ASSET", "RESOURCE_EXHAUSTED" => "RESOURCE_EXHAUSTED",
        "CANCELLED" => "CANCELLED", "ARTIFACT_INVALID" => "ARTIFACT_INVALID", "IO_ERROR" => "IO_ERROR",
        "INTERNAL_ERROR" => "INTERNAL_ERROR", _ => "WORKER_FAILED",
    };
    let mut outcome = CliError::new(code, error.get("message").and_then(Value::as_str).unwrap_or("previous job did not succeed"))
        .with_details(json!({"job_id":receipt.job_id,"state":receipt.state,"retry_required":true,"original_error":error}));
    if let Some(retryable) = error.get("retryable").and_then(Value::as_bool) { outcome.retryable = retryable; }
    Err(outcome)
}

fn bind_result(receipt: &Receipt, result: &mut Value) -> Result<(), CliError> {
    let object = result.as_object_mut().ok_or_else(|| invalid_receipt(&receipt.job_id, "render result must be an object"))?;
    for (k, exp) in [("job_id", receipt.job_id.as_str()), ("request_digest", receipt.request_digest.as_str()), ("fingerprint", receipt.fingerprint.as_str()), ("state", "succeeded")] {
        if object.get(k).is_some_and(|a| a.as_str() != Some(exp)) { return Err(invalid_receipt(&receipt.job_id, format!("render result has a nonmatching {k}"))); }
        object.insert(k.into(), json!(exp));
    }
    Ok(())
}

fn normalized_artifacts(store: &Store, receipt: &Receipt, value: Option<&Value>) -> Result<Vec<Artifact>, CliError> {
    let values = value.and_then(Value::as_array).filter(|v| !v.is_empty() && v.len() <= MAX_ARTIFACTS)
        .ok_or_else(|| invalid_receipt(&receipt.job_id, "artifacts must contain 1–4096 file records"))?;
    let mut artifacts = Vec::with_capacity(values.len());
    for value in values {
        let mut a = Artifact::deserialize(value).map_err(|e| invalid_receipt(&receipt.job_id, format!("invalid artifact: {e}")))?;
        if a.sha256.len() != 64 || !a.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(invalid_receipt(&receipt.job_id, "artifact SHA-256 must contain 64 hex digits"));
        }
        a.sha256.make_ascii_lowercase();
        a.path = utf8_path(&artifact_path(store, receipt, &a.path)?)?;
        artifacts.push(a);
    }
    artifacts.sort_unstable_by(|a, b| a.path.cmp(&b.path));
    if artifacts.windows(2).any(|p| p[0].path == p[1].path) { return Err(invalid_receipt(&receipt.job_id, "artifact manifest has duplicate paths")); }
    Ok(artifacts)
}

fn verify_outputs(store: &Store, receipt: &Receipt, result: &Value) -> Result<Vec<Artifact>, CliError> {
    let artifacts = normalized_artifacts(store, receipt, result.get("artifacts"))?;
    let report_path = receipt.input.get("report").and_then(Value::as_str)
        .map(|p| artifact_path(store, receipt, p).and_then(|p| utf8_path(&p))).transpose()?;
    let stems = receipt.input.get("scope").and_then(Value::as_str) == Some("Stems");
    for field in ["output", "report"] {
        if stems && field == "output" {
            let mut count = 0;
            for a in artifacts.iter().filter(|a| Some(a.path.as_str()) != report_path.as_deref()) {
                if !stem_path(&receipt.input, Path::new(&a.path)) { return Err(invalid_receipt(&receipt.job_id, "artifact is outside requested stem set")); }
                count += 1;
            }
            if count == 0 { return Err(invalid_receipt(&receipt.job_id, "stem output set is empty")); }
            continue;
        }
        if let Some(p) = receipt.input.get(field).and_then(Value::as_str) {
            let p = utf8_path(&artifact_path(store, receipt, p)?)?;
            if !artifacts.iter().any(|a| a.path == p) { return Err(invalid_receipt(&receipt.job_id, format!("artifact manifest missing {field}"))); }
        }
    }
    let mut report_bytes = None;
    for a in &artifacts {
        let is_report = report_path.as_deref() == Some(a.path.as_str());
        if a.role.is_some_and(|r| (r == ArtifactRole::Report) != is_report) {
            return Err(invalid_receipt(&receipt.job_id, "artifact role disagrees with declared destination"));
        }
        let bytes = verify_file(&receipt.job_id, a, is_report)?;
        if is_report { report_bytes = bytes; }
    }
    if let Some(bytes) = report_bytes {
        let report: Value = serde_json::from_slice(&bytes).map_err(|e| invalid_receipt(&receipt.job_id, format!("invalid report: {e}")))?;
        for (k, exp) in [("job_id", receipt.job_id.as_str()), ("fingerprint", receipt.fingerprint.as_str()), ("request_digest", receipt.request_digest.as_str())] {
            if report.get(k).and_then(Value::as_str) != Some(exp) { return Err(invalid_receipt(&receipt.job_id, format!("completion report has nonmatching {k}"))); }
        }
        let rep_arts = normalized_artifacts(store, receipt, report.get("artifacts"))?;
        if !rep_arts.iter().eq(artifacts.iter().filter(|a| Some(a.path.as_str()) != report_path.as_deref())) {
            return Err(invalid_receipt(&receipt.job_id, "completion report does not match output graph"));
        }
    }
    Ok(artifacts)
}

fn artifact_path(store: &Store, receipt: &Receipt, text: &str) -> Result<PathBuf, CliError> {
    valid_text(text, "artifact path", 32 * 1024).map_err(|_| invalid_receipt(&receipt.job_id, "invalid artifact path"))?;
    let p = Path::new(text);
    if p.components().any(|c| matches!(c, Component::ParentDir | Component::CurDir)) {
        return Err(invalid_receipt(&receipt.job_id, "artifact path contains traversal components"));
    }
    let path = if p.is_absolute() { p.to_owned() } else { store.workspace.join(p) };
    let declared = ["output", "report"].iter().filter_map(|f| receipt.input.get(*f).and_then(Value::as_str))
        .any(|d| Path::new(d).is_absolute() && path == Path::new(d));
    if !path.is_absolute() || path.starts_with(&store.root) || (!path.starts_with(&store.workspace) && !declared && !stem_path(&receipt.input, &path)) {
        return Err(invalid_receipt(&receipt.job_id, "artifact escapes workspace or declared output destinations"));
    }
    Ok(path)
}

fn stem_path(input: &Value, path: &Path) -> bool {
    if input.get("scope").and_then(Value::as_str) != Some("Stems") { return false; }
    let Some(out) = input.get("output").and_then(Value::as_str).map(Path::new) else { return false; };
    if out.parent() != path.parent() || path.extension().and_then(|e| e.to_str()) != Some("wav") { return false; }
    let (Some(base), Some(stem)) = (out.file_stem().and_then(|s| s.to_str()), path.file_stem().and_then(|s| s.to_str())) else { return false; };
    let Some((idx, name)) = stem.strip_prefix(base).and_then(|s| s.strip_prefix('-')).and_then(|s| s.split_once('-')) else { return false; };
    idx.len() >= 2 && idx.bytes().all(|b| b.is_ascii_digit()) && idx.parse::<usize>().is_ok_and(|v| v > 0)
        && name.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_')) && name.chars().count() <= 80
}

fn verify_file(id: &str, artifact: &Artifact, retain: bool) -> Result<Option<Vec<u8>>, CliError> {
    let bad = |msg| invalid_receipt(id, format!("{}: {msg}", artifact.path));
    let mut file = open_regular(Path::new(&artifact.path)).map_err(|e| bad(e.to_string()))?;
    let meta = file.metadata().map_err(|e| bad(e.to_string()))?;
    if meta.len() != artifact.bytes { return Err(bad("artifact byte count mismatch".into())); }
    if retain && artifact.bytes > MAX_RECEIPT_BYTES as u64 { return Err(bad("completion report exceeds 8 MiB".into())); }
    let mut bytes = Vec::with_capacity(if retain { artifact.bytes as usize } else { 0 });
    let mut hash = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut count = 0u64;
    loop {
        let n = file.read(&mut buf).map_err(|e| bad(e.to_string()))?;
        if n == 0 { break; }
        count = count.checked_add(n as u64).ok_or_else(|| bad("artifact length overflow".into()))?;
        if count > artifact.bytes { return Err(bad("artifact grew during verification".into())); }
        hash.update(&buf[..n]);
        if retain { bytes.extend_from_slice(&buf[..n]); }
    }
    if count != artifact.bytes || hex::encode(hash.finalize()) != artifact.sha256 {
        return Err(bad("artifact changed or its SHA-256 does not match".into()));
    }
    Ok(retain.then_some(bytes))
}

fn retry_destination(old: &str, override_value: Option<&Value>, id: &str) -> Result<String, CliError> {
    let old = Path::new(old);
    if !old.is_absolute() { return Err(invalid("stored retry destinations must be absolute")); }
    let path = match override_value {
        Some(v) => PathBuf::from(v.as_str().ok_or_else(|| invalid("retry destinations must be strings"))?),
        None => {
            let stem = old.file_stem().and_then(|s| s.to_str()).ok_or_else(|| invalid("invalid stored destination"))?;
            let ext = old.extension().and_then(|s| s.to_str()).map(|s| format!(".{s}")).unwrap_or_default();
            old.with_file_name(format!("{stem}.retry-{id}{ext}"))
        }
    };
    if path.components().any(|c| matches!(c, Component::ParentDir | Component::CurDir)) {
        return Err(invalid("retry destination contains traversal components"));
    }
    let name = path.file_name().ok_or_else(|| invalid("retry destination must name a file"))?;
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let path = parent.canonicalize().map_err(io_error)?.join(name);
    if fs::symlink_metadata(&path).is_ok() { return Err(invalid("retry destination already exists")); }
    let path = utf8_path(&path)?;
    valid_text(&path, "retry destination", 32 * 1024)?;
    Ok(path)
}

struct Canonical<'a>(&'a Value);
impl Serialize for Canonical<'_> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Value::Object(map) => {
                let mut keys: Vec<&String> = map.keys().collect();
                keys.sort_unstable();
                let mut m = s.serialize_map(Some(keys.len()))?;
                for k in keys { m.serialize_entry(k, &Canonical(&map[k]))?; }
                m.end()
            }
            Value::Array(arr) => {
                let mut seq = s.serialize_seq(Some(arr.len()))?;
                for v in arr { seq.serialize_element(&Canonical(v))?; }
                seq.end()
            }
            v => v.serialize(s),
        }
    }
}

fn request_digest(input: &Value, fingerprint: &str) -> Result<String, CliError> {
    #[derive(Serialize)]
    struct Pinned<'a> { fingerprint: &'a str, input: Canonical<'a> }
    let bytes = serde_json::to_vec(&Pinned { fingerprint, input: Canonical(input) }).map_err(internal)?;
    Ok(hex::encode(Sha256::digest(&bytes)))
}

fn check_size(value: &Value, limit: usize) -> Result<(), CliError> {
    let bytes = serde_json::to_vec(value).map_err(internal)?;
    if bytes.len() > limit { return Err(CliError::new("RESOURCE_EXHAUSTED", format!("job data exceeds {limit} bytes"))); }
    Ok(())
}

fn atomic_json(path: &Path, value: &impl Serialize) -> Result<(), CliError> {
    let parent = path.parent().ok_or_else(|| internal("receipt path has no parent"))?;
    if fs::symlink_metadata(path).is_ok_and(|m| !m.is_file() || m.file_type().is_symlink()) {
        return Err(invalid("receipt destination is not a regular file"));
    }
    let bytes = serde_json::to_vec(value).map_err(internal)?;
    if bytes.len() >= MAX_RECEIPT_BYTES { return Err(CliError::new("RESOURCE_EXHAUSTED", "job receipt exceeds size limit")); }
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(io_error)?;
    temp.write_all(&bytes).and_then(|()| temp.write_all(b"\n")).map_err(io_error)?;
    temp.as_file().sync_all().map_err(io_error)?;
    temp.persist(path).map_err(|e| io_error(e.error))?;
    Ok(())
}

fn open_regular(path: &Path) -> io::Result<File> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() || meta.file_type().is_symlink() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "expected a regular nonsymlink file"));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; opts.custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC); }
    let file = opts.open(path)?;
    if !file.metadata()?.is_file() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "expected a regular file")); }
    Ok(file)
}

fn read_optional<T: for<'de> Deserialize<'de>>(path: &Path, limit: usize) -> Result<Option<T>, CliError> {
    let file = match open_regular(path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(io_error(e)),
    };
    if file.metadata().map_err(io_error)?.len() > limit as u64 {
        return Err(CliError::new("ARTIFACT_INVALID", "job record exceeds its size limit"));
    }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut bytes).map_err(io_error)?;
    if bytes.len() > limit { return Err(CliError::new("ARTIFACT_INVALID", "job record exceeds its size limit")); }
    serde_json::from_slice(&bytes).map(Some).map_err(|e| CliError::new("ARTIFACT_INVALID", format!("invalid job record: {e}")))
}

fn read_required<T: for<'de> Deserialize<'de>>(path: &Path, limit: usize) -> Result<T, CliError> {
    read_optional(path, limit)?.ok_or_else(|| invalid("job receipt does not exist"))
}

fn open_lock(path: &Path) -> Result<File, CliError> {
    if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(invalid("job lease must not be a symlink"));
    }
    let mut opts = OpenOptions::new();
    opts.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; opts.custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC); }
    let file = opts.open(path).map_err(io_error)?;
    let meta = file.metadata().map_err(io_error)?;
    if !meta.is_file() { return Err(invalid("job lease must be a regular file")); }
    #[cfg(unix)] {
        use std::os::unix::fs::MetadataExt;
        if meta.nlink() != 1 { return Err(invalid("job lease must not have hardlink aliases")); }
    }
    Ok(file)
}

fn try_lock(file: &File) -> Result<bool, CliError> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(lock_error(e)),
    }
}

fn lock_error(e: io::Error) -> CliError {
    if e.kind() == io::ErrorKind::Unsupported {
        CliError::new("UNSUPPORTED_CAPABILITY", "workspace filesystem does not support required OS file leases")
    } else { io_error(e) }
}

fn existing_store(params: &Value) -> Result<Store, CliError> {
    Store::open(params, false)?.ok_or_else(|| invalid("workspace has no job receipts"))
}
fn fields(params: &Value, allowed: &[&str]) -> Result<(), CliError> {
    let obj = params.as_object().ok_or_else(|| invalid("params must be an object"))?;
    if let Some(k) = obj.keys().find(|k| !allowed.contains(&k.as_str())) { return Err(invalid(format!("unknown job parameter {k}"))); }
    Ok(())
}
fn job_id(params: &Value) -> Result<&str, CliError> {
    let id = params.get("job_id").and_then(Value::as_str).ok_or_else(|| invalid("job_id is required"))?;
    validate_id(id)?;
    Ok(id)
}
fn validate_id(id: &str) -> Result<(), CliError> {
    if id.len() != 36 || id.bytes().enumerate().any(|(i, b)| if matches!(i, 8 | 13 | 18 | 23) { b != b'-' } else { !matches!(b, b'0'..=b'9' | b'a'..=b'f') }) {
        return Err(invalid("job_id must be a canonical lowercase UUID"));
    }
    Ok(())
}
fn optional_text(params: &Value, name: &str, max: usize) -> Result<Option<String>, CliError> {
    params.get(name).map(|v| {
        let s = v.as_str().ok_or_else(|| invalid(format!("{name} must be a string")))?;
        valid_text(s, name, max)?;
        Ok(s.to_owned())
    }).transpose()
}
fn valid_text(text: &str, name: &str, max: usize) -> Result<(), CliError> {
    if text.is_empty() || text.len() > max || text.chars().any(char::is_control) {
        return Err(invalid(format!("{name} must contain 1–{max} bytes without control characters")));
    }
    Ok(())
}
fn utf8_path(path: &Path) -> Result<String, CliError> { path.to_str().map(str::to_owned).ok_or_else(|| invalid("job and artifact paths must be UTF-8")) }
fn now_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis().min(u64::MAX as u128) as u64) }
fn with_job(mut error: CliError, id: &str) -> CliError {
    let mut details = error.details.take().unwrap_or_else(|| json!({}));
    if let Some(obj) = details.as_object_mut() && obj.get("job_id").is_none_or(|v| v.as_str() == Some(id)) {
        obj.insert("job_id".into(), json!(id));
        error.details = Some(details);
        return error;
    }
    error.details = Some(json!({"job_id":id,"cause":details}));
    error
}
fn cancelled(id: &str) -> CliError { CliError::new("CANCELLED", "render was cancelled").with_details(json!({"job_id":id})) }
fn invalid_receipt(id: &str, msg: impl Into<String>) -> CliError { CliError::new("ARTIFACT_INVALID", msg).with_details(json!({"job_id":id})) }
fn invalid(msg: impl Into<String>) -> CliError { CliError::new("INVALID_ARGUMENT", msg) }
fn internal(err: impl std::fmt::Display) -> CliError { CliError::new("INTERNAL_ERROR", err.to_string()) }
fn io_error(err: io::Error) -> CliError { CliError::new("IO_ERROR", err.to_string()) }
