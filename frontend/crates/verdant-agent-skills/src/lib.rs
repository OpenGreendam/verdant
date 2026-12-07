//! Agent Skills bundles with verified content and conservative managed installs.
//! Installation never overwrites an untracked skill directory, an edited managed
//! file, or a symbolic link.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const BUNDLE_SCHEMA: &str = "verdant-agent-skills/1";
pub const RECEIPT_SCHEMA: &str = "verdant-agent-skill-install/1";
pub const RECEIPT_FILE: &str = ".verdant-skill.json";
pub const MAX_MANIFEST_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_FILE_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema: String,
    pub version: String,
    pub skills: Vec<Skill>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Skill {
    pub name: String,
    pub description: String,
    pub files: Vec<SkillFile>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SkillFile {
    pub path: String,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub executable: bool,
}

fn is_false(value: &bool) -> bool { !value }

#[derive(Clone, Debug)]
pub struct GeneratedSkill {
    pub name: String,
    pub description: String,
    pub files: Vec<(String, Vec<u8>, bool)>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Action {
    pub name: String,
    pub status: String,
    pub version: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Receipt {
    schema: String,
    name: String,
    version: String,
    bundle_sha256: String,
    files: Vec<SkillFile>,
}

#[derive(Debug)]
pub struct Error {
    pub code: &'static str,
    pub message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.message) }
}
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;

fn err(code: &'static str, message: impl Into<String>) -> Error {
    Error { code, message: message.into() }
}
fn invalid(m: impl Into<String>) -> Error { err("INVALID_ARGUMENT", m) }
fn integrity(m: impl Into<String>) -> Error { err("INTEGRITY_ERROR", m) }
fn conflict(m: impl Into<String>) -> Error { err("CONFLICT", m) }
fn io_err(path: &Path, e: impl fmt::Display) -> Error { err("IO_ERROR", format!("{}: {e}", path.display())) }

pub fn sha256(bytes: &[u8]) -> String { hex::encode(Sha256::digest(bytes)) }

pub fn validate_name(name: &str) -> Result<()> {
    if name.is_empty() || name.len() > 64 || name.starts_with('-') || name.ends_with('-')
        || name.contains("--") || !name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(invalid("skill name must be 1–64 lowercase ASCII letters, digits or single hyphens"));
    }
    Ok(())
}

fn validate_path(path: &str) -> Result<()> {
    if path.is_empty() || path.len() > 1024 || path.split('/').count() > 32 {
        return Err(invalid("skill file path is empty or too long"));
    }
    for part in path.split('/') {
        let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
        let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.as_bytes()[3].is_ascii_digit());
        if part.is_empty() || matches!(part, "." | "..") || part.ends_with(['.', ' ']) || reserved
            || part.chars().any(|c| c.is_control() || "\\:<>\"|?*".contains(c))
            || part.eq_ignore_ascii_case(RECEIPT_FILE)
        {
            return Err(invalid(format!("unsafe or nonportable skill file path: {path}")));
        }
    }
    Ok(())
}

fn validate_files(entries: &[SkillFile]) -> Result<()> {
    if entries.is_empty() || entries.len() > 512 { return Err(invalid("skill requires 1–512 files")); }
    let mut seen = BTreeSet::new();
    for file in entries {
        validate_path(&file.path)?;
        if !seen.insert(file.path.to_lowercase()) { return Err(invalid("duplicate or case-colliding skill file path")); }
        if file.sha256.len() != 64 || !file.sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
            return Err(invalid(format!("invalid SHA-256 for {}", file.path)));
        }
    }
    if !entries.iter().any(|f| f.path == "SKILL.md" && !f.executable) {
        return Err(invalid("every skill requires a nonexecutable SKILL.md"));
    }
    for path in &seen {
        for (offset, _) in path.match_indices('/') {
            if seen.contains(&path[..offset]) { return Err(invalid("skill file/directory path collision")); }
        }
    }
    Ok(())
}

pub fn parse_manifest(bytes: &[u8]) -> Result<Manifest> {
    if bytes.len() > MAX_MANIFEST_BYTES { return Err(invalid("skill manifest exceeds 4 MiB")); }
    let manifest: Manifest = serde_json::from_slice(bytes).map_err(|e| invalid(format!("invalid skill manifest: {e}")))?;
    if manifest.schema != BUNDLE_SCHEMA { return Err(invalid("unsupported skill bundle schema")); }
    semver::Version::parse(&manifest.version).map_err(|_| invalid("skill bundle version must be semantic versioning"))?;
    if manifest.skills.is_empty() || manifest.skills.len() > 1024 { return Err(invalid("bundle requires 1–1024 skills")); }
    let mut names = BTreeSet::new();
    let mut count = 0;
    for skill in &manifest.skills {
        validate_name(&skill.name)?;
        if !names.insert(&skill.name) { return Err(invalid("duplicate skill name")); }
        if skill.description.trim().is_empty() || skill.description.len() > 4096 {
            return Err(invalid(format!("invalid skill description: {}", skill.name)));
        }
        validate_files(&skill.files)?;
        count += skill.files.len();
        if count > 10_000 { return Err(invalid("skill bundle exceeds 10000 files")); }
    }
    Ok(manifest)
}

pub struct Bundle {
    manifest: Manifest,
    manifest_sha256: String,
    content: BTreeMap<String, Vec<u8>>,
}

impl Bundle {
    /// Construct a verified in-memory skill bundle dynamically from generated skill entries.
    pub fn from_generated(version: &str, generated: Vec<GeneratedSkill>) -> Result<Self> {
        let mut content = BTreeMap::new();
        let mut skills = Vec::with_capacity(generated.len());
        for item in generated {
            let mut files = Vec::with_capacity(item.files.len());
            for (rel, bytes, executable) in item.files {
                files.push(SkillFile { path: rel.clone(), sha256: sha256(&bytes), executable });
                content.insert(format!("{}/{}", item.name, rel), bytes);
            }
            skills.push(Skill { name: item.name, description: item.description, files });
        }
        let manifest = Manifest { schema: BUNDLE_SCHEMA.into(), version: version.into(), skills };
        let manifest_bytes = serde_json::to_vec(&manifest).map_err(|e| invalid(e.to_string()))?;
        Self::from_reader(&manifest_bytes, |key| {
            content.get(key).cloned().ok_or_else(|| invalid(format!("missing generated skill file: {key}")))
        })
    }

    pub fn load(root: &Path) -> Result<Self> {
        let root = abs_path(root)?;
        check_dir(&root, false)?;
        let manifest = read_regular(&root.join("manifest.json"), MAX_MANIFEST_BYTES)?;
        let bundle = Self::from_reader(&manifest, |p| read_regular(&root.join(p), MAX_FILE_BYTES))?;
        for skill in &bundle.manifest.skills {
            verify_tree(&root.join(&skill.name), &skill.files, false)?;
        }
        Ok(bundle)
    }

    pub fn from_reader(manifest: &[u8], mut read: impl FnMut(&str) -> Result<Vec<u8>>) -> Result<Self> {
        let parsed = parse_manifest(manifest)?;
        let mut content = BTreeMap::new();
        let mut total = 0usize;
        for skill in &parsed.skills {
            for file in &skill.files {
                let path = format!("{}/{}", skill.name, file.path);
                let bytes = read(&path)?;
                total = total.checked_add(bytes.len()).ok_or_else(|| invalid("skill bundle size overflow"))?;
                if bytes.len() > MAX_FILE_BYTES || total > 128 * 1024 * 1024 {
                    return Err(invalid("skill bundle exceeds size limit"));
                }
                if sha256(&bytes) != file.sha256 { return Err(integrity(format!("skill file checksum mismatch: {path}"))); }
                if file.path == "SKILL.md" {
                    let text = std::str::from_utf8(&bytes).map_err(|_| invalid(format!("{path} must be UTF-8")))?;
                    let fm = text.strip_prefix("---\n").and_then(|t| t.split_once("\n---").map(|p| p.0))
                        .ok_or_else(|| invalid(format!("{path} requires YAML frontmatter and LF newlines")))?;
                    let name = fm.lines().find_map(|l| l.strip_prefix("name:").map(str::trim));
                    if name.map(|n| n.trim_matches(['\'', '"'])) != Some(skill.name.as_str()) {
                        return Err(invalid(format!("{path} frontmatter name does not match manifest")));
                    }
                }
                content.insert(path, bytes);
            }
        }
        Ok(Self { manifest: parsed, manifest_sha256: sha256(manifest), content })
    }

    pub fn manifest(&self) -> &Manifest { &self.manifest }
    pub fn manifest_sha256(&self) -> &str { &self.manifest_sha256 }
    pub fn read(&self, name: &str, path: &str) -> Result<&[u8]> {
        self.content.get(&format!("{name}/{path}")).map(Vec::as_slice)
            .ok_or_else(|| invalid(format!("unknown bundled skill file: {name}/{path}")))
    }

    pub fn install(&self, destination: &Path, names: &[String], dry_run: bool) -> Result<Vec<Action>> {
        validate_names(names)?;
        let destination = abs_path(destination)?;
        check_dir(&destination, true)?;
        let selected: Vec<_> = names.iter().map(|name| {
            self.manifest.skills.iter().find(|s| &s.name == name)
                .ok_or_else(|| invalid(format!("unknown bundled skill: {name}")))
        }).collect::<Result<_>>()?;
        let _lock = if dry_run { None } else { Some(DirLock::acquire(&destination)?) };
        let mut changes = Vec::new();
        let mut actions = Vec::new();
        for skill in selected {
            let new = Receipt {
                schema: RECEIPT_SCHEMA.into(), name: skill.name.clone(),
                version: self.manifest.version.clone(), bundle_sha256: self.manifest_sha256.clone(),
                files: skill.files.clone(),
            };
            let target = destination.join(&skill.name);
            let old = if exists_no_link(&target)? { Some(inspect_managed(&target, &skill.name)?) } else { None };
            let status = if old.as_ref() == Some(&new) { "unchanged" } else if old.is_some() { "updated" } else { "installed" };
            actions.push(Action { name: skill.name.clone(), status: status.into(), version: Some(new.version.clone()) });
            if status != "unchanged" { changes.push((skill.name.clone(), old, Some(new))); }
        }
        if dry_run || changes.is_empty() { return Ok(actions); }
        let temp = tempfile::Builder::new().prefix(".verdant-skills-").tempdir_in(&destination).map_err(|e| io_err(&destination, e))?;
        for (name, _, new) in &changes {
            let new = new.as_ref().unwrap();
            let root = temp.path().join("new").join(name);
            for file in &new.files {
                write_new(&root.join(&file.path), self.read(name, &file.path)?, file.executable)?;
            }
            let bytes = serde_json::to_vec_pretty(new).map_err(|e| integrity(e.to_string()))?;
            write_new(&root.join(RECEIPT_FILE), &bytes, false)?;
            if inspect_managed(&root, name)? != *new { return Err(integrity("staged skill changed")); }
        }
        commit(&destination, &temp.keep(), &changes)?;
        Ok(actions)
    }
}

pub fn uninstall(destination: &Path, names: Option<&[String]>, dry_run: bool) -> Result<Vec<Action>> {
    let destination = abs_path(destination)?;
    check_dir(&destination, true)?;
    if let Some(names) = names { validate_names(names)?; }
    if !exists_no_link(&destination)? {
        return Ok(names.unwrap_or(&[]).iter().map(|n| Action { name: n.clone(), status: "absent".into(), version: None }).collect());
    }
    let _lock = if dry_run { None } else { Some(DirLock::acquire(&destination)?) };
    let selected = match names {
        Some(names) => names.to_vec(),
        None => {
            let mut found = Vec::new();
            for entry in fs::read_dir(&destination).map_err(|e| io_err(&destination, e))? {
                let entry = entry.map_err(|e| io_err(&destination, e))?;
                let Some(name) = entry.file_name().to_str().map(str::to_owned) else { continue };
                if validate_name(&name).is_err() || !exists_no_link(&entry.path())? { continue; }
                if entry.file_type().map_err(|e| io_err(&entry.path(), e))?.is_dir() && exists_no_link(&entry.path().join(RECEIPT_FILE))? {
                    found.push(name);
                }
            }
            found.sort();
            found
        }
    };
    let mut changes = Vec::new();
    let mut actions = Vec::new();
    for name in selected {
        let target = destination.join(&name);
        let old = if exists_no_link(&target)? { Some(inspect_managed(&target, &name)?) } else { None };
        actions.push(Action { name: name.clone(), status: if old.is_some() { "removed" } else { "absent" }.into(), version: old.as_ref().map(|r| r.version.clone()) });
        if old.is_some() { changes.push((name, old, None)); }
    }
    if dry_run || changes.is_empty() { return Ok(actions); }
    let workspace = tempfile::Builder::new().prefix(".verdant-skills-").tempdir_in(&destination).map_err(|e| io_err(&destination, e))?.keep();
    commit(&destination, &workspace, &changes)?;
    Ok(actions)
}

type Change = (String, Option<Receipt>, Option<Receipt>);

fn commit(destination: &Path, workspace: &Path, changes: &[Change]) -> Result<()> {
    let backups = workspace.join("old");
    fs::create_dir(&backups).map_err(|e| io_err(&backups, e))?;
    let (mut moved_old, mut moved_new) = (Vec::new(), Vec::new());
    let outcome = (|| -> Result<()> {
        for (idx, (name, old, new)) in changes.iter().enumerate() {
            check_dir(destination, false)?;
            let target = destination.join(name);
            if let Some(old) = old {
                if inspect_managed(&target, name)? != *old { return Err(conflict("skill changed during installation")); }
                fs::rename(&target, backups.join(name)).map_err(|e| io_err(&target, e))?;
                moved_old.push(idx);
                if inspect_managed(&backups.join(name), name)? != *old { return Err(conflict("skill changed during installation")); }
            } else if exists_no_link(&target)? {
                return Err(conflict(format!("new skill directory appeared during installation: {}", target.display())));
            }
            if new.is_some() {
                fs::rename(workspace.join("new").join(name), &target).map_err(|e| io_err(&target, e))?;
                moved_new.push(idx);
            }
        }
        Ok(())
    })();
    if let Err(error) = outcome {
        let discard = workspace.join("discard");
        let rb = (|| -> Result<()> {
            fs::create_dir_all(&discard).map_err(|e| io_err(&discard, e))?;
            for &i in moved_new.iter().rev() {
                let target = destination.join(&changes[i].0);
                fs::rename(&target, discard.join(&changes[i].0)).map_err(|e| io_err(&target, e))?;
            }
            for &i in moved_old.iter().rev() {
                let target = destination.join(&changes[i].0);
                if exists_no_link(&target)? { return Err(conflict("rollback destination occupied")); }
                fs::rename(workspace.join("old").join(&changes[i].0), &target).map_err(|e| io_err(&target, e))?;
            }
            fs::remove_dir_all(workspace).map_err(|e| io_err(workspace, e))
        })();
        return Err(conflict(match rb {
            Ok(()) => format!("{error}; previous installation restored"),
            Err(r) => format!("{error}; recovery files preserved at {}: {r}", workspace.display()),
        }));
    }
    fs::remove_dir_all(workspace).map_err(|e| io_err(workspace, e))
}

fn inspect_managed(root: &Path, name: &str) -> Result<Receipt> {
    check_dir(root, false)?;
    let receipt_path = root.join(RECEIPT_FILE);
    if !exists_no_link(&receipt_path)? { return Err(conflict(format!("unmanaged skill directory is protected: {}", root.display()))); }
    let receipt: Receipt = serde_json::from_slice(&read_regular(&receipt_path, MAX_MANIFEST_BYTES)?)
        .map_err(|e| conflict(format!("invalid install receipt {}: {e}", receipt_path.display())))?;
    if receipt.schema != RECEIPT_SCHEMA || receipt.name != name || semver::Version::parse(&receipt.version).is_err()
        || receipt.bundle_sha256.len() != 64 || !receipt.bundle_sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(conflict(format!("install receipt identity mismatch: {}", root.display())));
    }
    validate_files(&receipt.files)?;
    verify_tree(root, &receipt.files, true)?;
    for file in &receipt.files {
        let path = root.join(&file.path);
        let bytes = read_regular(&path, MAX_FILE_BYTES)?;
        if sha256(&bytes) != file.sha256 || !exec_matches(&path, file.executable)? {
            return Err(conflict(format!("edited skill file is protected: {}", path.display())));
        }
    }
    Ok(receipt)
}

fn validate_names(names: &[String]) -> Result<()> {
    if names.is_empty() || names.len() > 1024 { return Err(invalid("select 1–1024 skills, or use --all")); }
    let mut seen = BTreeSet::new();
    for name in names {
        validate_name(name)?;
        if !seen.insert(name) { return Err(invalid("duplicate selected skill")); }
    }
    Ok(())
}

fn abs_path(path: &Path) -> Result<PathBuf> {
    let joined = if path.is_absolute() { path.to_owned() } else { std::env::current_dir().map_err(|e| io_err(path, e))?.join(path) };
    let mut norm = PathBuf::new();
    for c in joined.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => return Err(invalid("skill paths may not contain '..'")),
            other => norm.push(other.as_os_str()),
        }
    }
    Ok(norm)
}

fn is_link(meta: &fs::Metadata) -> bool {
    #[cfg(windows)] { use std::os::windows::fs::MetadataExt; meta.file_type().is_symlink() || meta.file_attributes() & 0x400 != 0 }
    #[cfg(not(windows))] { meta.file_type().is_symlink() }
}

fn check_dir(path: &Path, allow_missing: bool) -> Result<()> {
    let mut cur = PathBuf::new();
    for part in path.components() {
        if matches!(part, Component::CurDir | Component::ParentDir) { return Err(invalid("unresolved skill directory path")); }
        cur.push(part.as_os_str());
        if matches!(part, Component::Prefix(_)) { continue; }
        match fs::symlink_metadata(&cur) {
            Ok(m) if is_link(&m) || !m.is_dir() => return Err(conflict(format!("skill directory traverses a link or nondirectory: {}", cur.display()))),
            Ok(_) => {}
            Err(e) if allow_missing && e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(io_err(&cur, e)),
        }
    }
    Ok(())
}

fn exists_no_link(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(m) if is_link(&m) => Err(conflict(format!("symbolic links are not managed: {}", path.display()))),
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(io_err(path, e)),
    }
}

fn read_regular(path: &Path, limit: usize) -> Result<Vec<u8>> {
    check_dir(path.parent().ok_or_else(|| invalid("file has no parent"))?, false)?;
    let meta = fs::symlink_metadata(path).map_err(|e| io_err(path, e))?;
    if is_link(&meta) || !meta.is_file() { return Err(conflict(format!("not a regular file: {}", path.display()))); }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; opts.custom_flags(libc::O_NOFOLLOW); }
    #[cfg(windows)] { use std::os::windows::fs::OpenOptionsExt; opts.custom_flags(0x0020_0000); }
    let file = opts.open(path).map_err(|e| io_err(path, e))?;
    let opened = file.metadata().map_err(|e| io_err(path, e))?;
    if is_link(&opened) || !opened.is_file() { return Err(conflict(format!("not a regular file: {}", path.display()))); }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut bytes).map_err(|e| io_err(path, e))?;
    if bytes.len() > limit { return Err(invalid(format!("file exceeds skill size limit: {}", path.display()))); }
    Ok(bytes)
}

fn write_new(path: &Path, bytes: &[u8], executable: bool) -> Result<()> {
    let parent = path.parent().ok_or_else(|| invalid("file has no parent"))?;
    check_dir(parent, true)?;
    fs::create_dir_all(parent).map_err(|e| io_err(parent, e))?;
    check_dir(parent, false)?;
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; opts.mode(if executable { 0o755 } else { 0o644 }).custom_flags(libc::O_NOFOLLOW); }
    let mut file = opts.open(path).map_err(|e| io_err(path, e))?;
    file.write_all(bytes).and_then(|()| file.sync_all()).map_err(|e| io_err(path, e))?;
    #[cfg(not(unix))] let _ = executable;
    Ok(())
}

fn verify_tree(root: &Path, files: &[SkillFile], receipt: bool) -> Result<()> {
    check_dir(root, false)?;
    let mut expected: BTreeSet<String> = files.iter().map(|f| f.path.clone()).collect();
    let mut dirs = BTreeSet::new();
    for f in files { for (i, _) in f.path.match_indices('/') { dirs.insert(f.path[..i].to_owned()); } }
    if receipt { expected.insert(RECEIPT_FILE.into()); }
    fn visit(root: &Path, rel: &Path, files: &mut BTreeSet<String>, dirs: &mut BTreeSet<String>) -> Result<()> {
        let path = root.join(rel);
        for entry in fs::read_dir(&path).map_err(|e| io_err(&path, e))? {
            let entry = entry.map_err(|e| io_err(&path, e))?;
            let next = rel.join(entry.file_name());
            let name = next.to_str().ok_or_else(|| conflict("untracked non-UTF-8 skill path"))?.replace('\\', "/");
            let meta = fs::symlink_metadata(entry.path()).map_err(|e| io_err(&entry.path(), e))?;
            if is_link(&meta) { return Err(conflict(format!("symbolic link in skill directory: {}", entry.path().display()))); }
            if meta.is_file() && files.remove(&name) { continue; }
            if meta.is_dir() && dirs.remove(&name) { visit(root, &next, files, dirs)?; continue; }
            return Err(conflict(format!("untracked skill path is protected: {}", entry.path().display())));
        }
        Ok(())
    }
    visit(root, Path::new(""), &mut expected, &mut dirs)?;
    if !expected.is_empty() || !dirs.is_empty() { return Err(conflict(format!("managed skill files are missing: {}", root.display()))); }
    Ok(())
}

fn exec_matches(path: &Path, executable: bool) -> Result<bool> {
    #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; Ok((fs::symlink_metadata(path).map_err(|e| io_err(path, e))?.permissions().mode() & 0o111 != 0) == executable) }
    #[cfg(not(unix))] { let _ = (path, executable); Ok(true) }
}

struct DirLock { path: PathBuf, file: Option<File> }
impl DirLock {
    fn acquire(root: &Path) -> Result<Self> {
        check_dir(root, true)?;
        fs::create_dir_all(root).map_err(|e| io_err(root, e))?;
        check_dir(root, false)?;
        let path = root.join(".verdant-skills.lock");
        let file = OpenOptions::new().write(true).create_new(true).open(&path)
            .map_err(|e| if e.kind() == std::io::ErrorKind::AlreadyExists { conflict(format!("skill lock exists: {}", path.display())) } else { io_err(&path, e) })?;
        Ok(Self { path, file: Some(file) })
    }
}
impl Drop for DirLock { fn drop(&mut self) { drop(self.file.take()); let _ = fs::remove_file(&self.path); } }

#[cfg(test)]
mod tests {
    use super::*;

    fn bundle(version: &str, content: &str) -> Bundle {
        let doc = format!("---\nname: verdant-test\ndescription: Test isolated installation.\n---\n{content}\n");
        Bundle::from_generated(version, vec![GeneratedSkill {
            name: "verdant-test".into(),
            description: "Test isolated installation.".into(),
            files: vec![("SKILL.md".into(), doc.into_bytes(), false)],
        }]).unwrap()
    }

    #[test]
    fn install_update_uninstall_are_idempotent_and_dry_run_is_read_only() {
        let temp = tempfile::tempdir().unwrap();
        let dest = temp.path().canonicalize().unwrap().join("space 中文 skills");
        let names = vec!["verdant-test".to_owned()];
        let first = bundle("0.1.0", "First");
        assert_eq!(first.install(&dest, &names, true).unwrap()[0].status, "installed");
        assert!(!dest.exists());
        assert_eq!(first.install(&dest, &names, false).unwrap()[0].status, "installed");
        assert_eq!(first.install(&dest, &names, false).unwrap()[0].status, "unchanged");
        assert_eq!(bundle("0.2.0", "Second").install(&dest, &names, false).unwrap()[0].status, "updated");
        assert!(fs::read_to_string(dest.join("verdant-test/SKILL.md")).unwrap().contains("Second"));
        assert_eq!(uninstall(&dest, None, true).unwrap()[0].status, "removed");
        assert!(dest.join("verdant-test").exists());
        assert_eq!(uninstall(&dest, None, false).unwrap()[0].status, "removed");
        assert_eq!(uninstall(&dest, Some(&names), false).unwrap()[0].status, "absent");
    }

    #[test]
    fn preserves_local_edits_untracked_files_and_unmanaged_directories() {
        let temp = tempfile::tempdir().unwrap();
        let dest = temp.path().canonicalize().unwrap().join("skills");
        let names = vec!["verdant-test".to_owned()];
        let first = bundle("0.1.0", "First");
        first.install(&dest, &names, false).unwrap();
        let skill = dest.join("verdant-test");
        fs::write(skill.join("SKILL.md"), "user changes").unwrap();
        assert_eq!(first.install(&dest, &names, false).unwrap_err().code, "CONFLICT");
        assert_eq!(uninstall(&dest, Some(&names), false).unwrap_err().code, "CONFLICT");
        assert_eq!(fs::read_to_string(skill.join("SKILL.md")).unwrap(), "user changes");
        fs::write(skill.join("SKILL.md"), first.read("verdant-test", "SKILL.md").unwrap()).unwrap();
        fs::write(skill.join("private.txt"), "user data").unwrap();
        assert!(uninstall(&dest, None, false).is_err());
        fs::remove_file(skill.join("private.txt")).unwrap();
        fs::remove_file(skill.join(RECEIPT_FILE)).unwrap();
        assert!(first.install(&dest, &names, false).is_err());
        assert!(skill.join("SKILL.md").exists());
    }

    #[test]
    fn rejects_paths_hashes_and_unknown_selection_before_writes() {
        let temp = tempfile::tempdir().unwrap();
        let bundle = bundle("0.1.0", "First");
        for path in ["../x", "/x", "x\\y", "x/../y", "CON.md", "a:b", "x./y", "x//y", RECEIPT_FILE] {
            assert!(validate_path(path).is_err(), "{path}");
        }
        assert!(bundle.install(&temp.path().join("missing"), &["unknown".into()], false).is_err());
        assert!(!temp.path().join("missing").exists());
        let manifest = serde_json::to_vec(bundle.manifest()).unwrap();
        assert_eq!(Bundle::from_reader(&manifest, |_| Ok(b"bad".to_vec())).err().unwrap().code, "INTEGRITY_ERROR");
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symbolic_links_in_destinations_sources_and_managed_files() {
        use std::os::unix::fs::symlink;
        let temp = tempfile::tempdir().unwrap();
        let outside = temp.path().canonicalize().unwrap().join("outside");
        fs::create_dir(&outside).unwrap();
        let dest = temp.path().canonicalize().unwrap().join("linked");
        symlink(&outside, &dest).unwrap();
        let bundle = bundle("0.1.0", "First");
        let names = vec!["verdant-test".to_owned()];
        assert!(bundle.install(&dest, &names, false).is_err());
        assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
        let dest = temp.path().canonicalize().unwrap().join("skills");
        bundle.install(&dest, &names, false).unwrap();
        let managed = dest.join("verdant-test/SKILL.md");
        fs::remove_file(&managed).unwrap();
        let private = outside.join("private.txt");
        fs::write(&private, "keep").unwrap();
        symlink(&private, &managed).unwrap();
        assert!(uninstall(&dest, None, false).is_err());
        assert_eq!(fs::read_to_string(&private).unwrap(), "keep");
    }
}
