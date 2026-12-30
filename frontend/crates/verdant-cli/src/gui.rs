use std::{
    env,
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde_json::json;

use crate::{CliError, Mode, invalid, write_response};

const HELP: &str = "Usage: verdant gui [--wait | --check] [--gui-binary PATH] [--json] [--] [GUI OPTIONS]
Open the graphical editor explicitly. By default this command returns after launch.
  --wait          Wait for the editor to exit and report its result
  --check         Report the resolved editor and resource paths without opening it
  --gui-binary    Explicit editor executable (otherwise use the same installation)
GUI OPTIONS include PROJECT.verp, --import FILE, --silent-audio, --appearance light|dark,
--worker-binary PATH, --plughost PATH, --workspace DIR, and --voice-package DIR.
--wait may also follow the project. Put the other launcher options before GUI
arguments. GUI logs are written separately from CLI output.
";

fn program(name: &str) -> OsString {
    format!("{name}{}", env::consts::EXE_SUFFIX).into()
}

struct LaunchPlan {
    executable: PathBuf,
    environment: Vec<(String, PathBuf)>,
}

fn resolve_gui(override_path: Option<&Path>) -> io::Result<LaunchPlan> {
    let caller = env::current_exe()?;
    let env_override = env::var_os("VERDANT_GUI_BINARY").map(PathBuf::from);
    let override_path = override_path.or(env_override.as_deref());
    let directory = caller.parent().ok_or_else(|| io::Error::other("CLI executable has no parent"))?;
    let candidates = if let Some(path) = override_path {
        vec![path.to_owned()]
    } else {
        let name = program("verdant-gui");
        vec![
            directory.join(&name),
            directory.join("../libexec/verdant").join(&name),
            directory.join("bin").join(&name),
            directory.join("libexec/verdant").join(&name),
            directory.join("Verdant.app/Contents/MacOS").join(&name),
        ]
    };
    let executable = candidates
        .iter()
        .find(|p| p.is_file())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!(
                    "The graphical editor was not found in this Verdant installation. Expected {}. Set VERDANT_GUI_BINARY.",
                    candidates.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ")
                ),
            )
        })?
        .canonicalize()?;
    if caller.canonicalize().ok().as_ref() == Some(&executable) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "GUI executable cannot be the calling CLI"));
    }
    let parent = executable.parent().ok_or_else(|| io::Error::other("GUI executable has no parent"))?;
    let mut environment = Vec::new();
    for path in [
        parent.join("../Resources/share/verdant"),
        parent.join("../share/verdant"),
        parent.join("../../share/verdant"),
    ] {
        if path.is_dir() {
            environment.push(("VERDANT_DATA_DIR".into(), path.canonicalize()?));
            break;
        }
    }
    for (var, name) in [("VERDANT_WORKER_BINARY", "verdant-worker"), ("VERDANT_PLUGIN_HOST", "verdant-plughost")] {
        let bin = program(name);
        if let Some(p) = [parent.join(&bin), parent.join("../../bin").join(&bin), parent.join("../libexec/verdant").join(&bin)]
            .into_iter()
            .find(|p| p.is_file())
        {
            environment.push((var.into(), p.canonicalize()?));
        }
    }
    for lib in [
        parent.join("onnxruntime.dll"),
        parent.join("../Frameworks/libonnxruntime.1.23.2.dylib"),
        parent.join("../lib/libonnxruntime.so.1.23.2"),
        parent.join("../../lib/libonnxruntime.so.1.23.2"),
    ] {
        if lib.is_file() {
            environment.push(("VERDANT_ONNXRUNTIME_LIBRARY".into(), lib.canonicalize()?));
            break;
        }
    }
    Ok(LaunchPlan { executable, environment })
}

fn log_directory() -> PathBuf {
    if let Some(path) = env::var_os("VERDANT_LOG_DIR").filter(|p| !p.is_empty()) {
        return path.into();
    }
    verdant_backend::platform::state_dir().join("logs")
}

fn create_log(directory: &Path) -> io::Result<(PathBuf, File)> {
    fs::create_dir_all(directory)?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    for suffix in 0..8 {
        let path = directory.join(format!("gui-{}-{stamp}-{suffix}.log", std::process::id()));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, "cannot reserve a unique GUI log"))
}

/// Windows `Command::spawn` inherits every inheritable handle, not only the
/// selected child stdio. A detached GUI that inherits the CLI's own stdin,
/// stdout or stderr pipes keeps them open, so whoever captures the CLI output
/// never sees EOF after the CLI exits. Temporarily clear the inheritance bit on
/// the parent's standard handles around the spawn; the explicit null/log child
/// stdio is unaffected.
#[cfg(windows)]
fn spawn_without_parent_stdio(command: &mut Command) -> io::Result<std::process::Child> {
    use std::{ffi::c_void, sync::Mutex};
    const HANDLE_FLAG_INHERIT: u32 = 1;
    #[link(name = "Kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(kind: u32) -> *mut c_void;
        fn GetHandleInformation(handle: *mut c_void, flags: *mut u32) -> i32;
        fn SetHandleInformation(handle: *mut c_void, mask: u32, flags: u32) -> i32;
    }
    struct Restore {
        handles: [(*mut c_void, u32); 3],
        count: usize,
    }
    impl Drop for Restore {
        fn drop(&mut self) {
            for &(handle, flags) in self.handles[..self.count].iter().rev() {
                if flags & HANDLE_FLAG_INHERIT != 0 {
                    // Change only the inheritance bit; leave all other flags intact.
                    unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, flags & HANDLE_FLAG_INHERIT); }
                }
            }
        }
    }
    static STDIO_INHERITANCE_LOCK: Mutex<()> = Mutex::new(());
    let _lock = STDIO_INHERITANCE_LOCK.lock()
        .map_err(|_| io::Error::other("GUI stdio inheritance lock was poisoned"))?;
    let mut restore = Restore { handles: [(std::ptr::null_mut(), 0); 3], count: 0 };
    for kind in [-10i32, -11, -12] { // STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE
        let handle = unsafe { GetStdHandle(kind as u32) };
        if handle.is_null() || handle == (-1isize as *mut c_void)
            || restore.handles[..restore.count].iter().any(|entry| entry.0 == handle)
        { continue; }
        let mut flags = 0;
        if unsafe { GetHandleInformation(handle, &mut flags) } == 0 {
            return Err(io::Error::last_os_error());
        }
        restore.handles[restore.count] = (handle, flags);
        restore.count += 1;
        if flags & HANDLE_FLAG_INHERIT != 0
            && unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0) } == 0
        { return Err(io::Error::last_os_error()); }
    }
    // Restore the original flags on success and every error path, before the
    // mutex unlocks. The lock is never held while waiting for the GUI to exit.
    command.spawn()
}

fn launch_gui(plan: &LaunchPlan, arguments: &[OsString], wait: bool) -> io::Result<(u32, PathBuf, Option<i32>)> {
    let (log, output) = create_log(&log_directory())?;
    let mut command = Command::new(&plan.executable);
    command.args(arguments);
    for (name, path) in &plan.environment {
        if env::var_os(name).is_none() {
            command.env(name, path);
        }
    }
    // A detached GUI must not keep an agent's stdin/stdout pipe alive.
    command.stdin(Stdio::null()).stdout(output.try_clone()?).stderr(output);
    if !wait {
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0000_0200 | 0x0800_0000); // new group; no console
        }
    }
    #[cfg(windows)]
    let spawned = spawn_without_parent_stdio(&mut command);
    #[cfg(not(windows))]
    let spawned = command.spawn();
    let mut child = spawned.map_err(|error| {
        io::Error::new(error.kind(), format!("cannot launch {}: {error}; log {}", plan.executable.display(), log.display()))
    })?;
    let pid = child.id();
    let status = if wait {
        Some(child.wait()?)
    } else {
        std::thread::sleep(Duration::from_millis(75));
        child.try_wait()?
    };
    Ok((pid, log, status.map(|s| s.code().unwrap_or(1))))
}

pub(crate) fn run(args: &[OsString], writer: &mut impl Write) -> io::Result<u8> {
    let mut wait = false;
    let mut check = false;
    let mut mode = Mode::Text;
    let mut binary = None;
    let mut index = 0;
    let mut literal = false;
    while let Some(arg) = args.get(index) {
        if arg == "--" {
            index += 1;
            literal = true;
            break;
        }
        if arg == "--help" || arg == "-h" {
            writer.write_all(HELP.as_bytes())?;
            return Ok(0);
        } else if arg == "--wait" {
            wait = true;
        } else if arg == "--check" {
            check = true;
        } else if arg == "--json" || arg == "--events" {
            if mode != Mode::Text {
                return write_response(writer, None, Err(invalid("choose only one of --json or --events")), mode);
            }
            mode = if arg == "--json" { Mode::Json } else { Mode::Events };
        } else if arg == "--gui-binary" {
            index += 1;
            let Some(path) = args.get(index) else {
                return write_response(writer, None, Err(invalid("--gui-binary requires a path")), mode);
            };
            if binary.replace(PathBuf::from(path)).is_some() {
                return write_response(writer, None, Err(invalid("--gui-binary may only occur once")), mode);
            }
        } else {
            break;
        }
        index += 1;
    }
    // `verdant gui PROJECT --wait` reads naturally, and the editor has no such
    // option. After `--worker-arg` the word belongs to the worker.
    let mut gui_args = args[index..].to_vec();
    if !literal {
        while let Some(at) = (0..gui_args.len())
            .find(|&at| gui_args[at] == "--wait" && (at == 0 || gui_args[at - 1] != "--worker-arg"))
        {
            gui_args.remove(at);
            wait = true;
        }
    }
    let outcome = (|| {
        if wait && check {
            return Err(invalid("choose only one of --wait or --check"));
        }
        let plan = resolve_gui(binary.as_deref())
            .map_err(|error| CliError::new("GUI_UNAVAILABLE", error.to_string()))?;
        if check {
            return Ok(json!({"executable": plan.executable, "launched": false, "wait": false}));
        }
        let (pid, log, exit_code) = launch_gui(&plan, &gui_args, wait)
            .map_err(|error| CliError::new("IO_ERROR", error.to_string()))?;
        let result = json!({
            "executable": plan.executable, "launched": true, "pid": pid,
            "wait": wait, "exit_code": exit_code, "log": log
        });
        if exit_code.is_some_and(|code| code != 0) {
            return Err(CliError::new("GUI_EXITED", "GUI exited unsuccessfully; see its log").with_details(result));
        }
        Ok(result)
    })();
    write_response(writer, None, outcome, mode)
}
