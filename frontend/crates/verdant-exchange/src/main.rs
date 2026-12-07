use std::collections::BTreeSet;
use std::error::Error;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use verdant_domain::io::{project_output_path, reject_retired_project_format, require_project_path};
use verdant_exchange::{self as exchange, ExportOptions, Format, ImportOptions, Limits, UstEncoding, VocaloidVoice, ust_import};

const USAGE: &str = "verdant-exchange import SOURCE --output PROJECT.verp [--format midi|ust|ustx|svp|vsqx|vpr|ufdata] [--report REPORT.json] [ust/ustx options]
verdant-exchange export PROJECT.verp --output SCORE --format midi|ust|ustx|svp|vsqx|vpr|ufdata [options]

Export Options:
  --options JSON             ExportOptions JSON sidecar
  --track INDEX              Select one zero-based track (required for multitrack UST)
  --midi-ppq PPQ             Exact destination SMF resolution, 1..32767
  --cp932                    Encode UST using CP932 (unencodable text is an error)
  --discard-extensions       Disable compatible source-extension roundtrip
  --voice-comp-id ID         Actual licensed VOCALOID voice compID (all four voice fields required)
  --voice-name NAME          Actual destination voice name
  --voice-language ID        Actual destination voice language ID
  --voice-program NUMBER     Actual destination voice program

UST/USTX Import Options:
  --catalog manifest.json    Write verdant-audition-catalog/1 referencing PROJECT.verp
  --title TEXT               Display title
  --encoding auto|cp932|utf8 UST decoding (USTX is strict UTF-8)
  --pinyin                   Explicitly identify source lyrics as pinyin
  --readings READINGS.json   Inspected domain pronunciation overrides
  --source-sha256 HEX        Require this original-byte SHA-256
  --rest-lyric TEXT          Additional inspected silence marker (repeatable)
  --credit TEXT              Attribution retained in the report (repeatable)
  --track INDEX              Select zero-based vocal tracks (repeatable)

Outputs are created exclusively and never overwrite existing files. The JSON report
records field losses and numerical conversions. Native projects use .verp. An extensionless
import destination gains .verp. No UTAU sample engine, VOCALOID or Synthesizer V synthesis is invoked.";

fn invalid(message: impl Into<String>) -> io::Error { io::Error::new(io::ErrorKind::InvalidInput, message.into()) }
fn utf8(value: OsString) -> io::Result<String> { value.into_string().map_err(|_| invalid("option must be UTF-8")) }
fn format(text: &str) -> Result<Format, Box<dyn Error>> {
    reject_retired_project_format(text)?;
    Ok(Format::from_extension(text).ok_or_else(|| invalid("unknown format"))?)
}

struct UstImportFlags {
    tracks: Vec<usize>,
    title: Option<String>,
    encoding: Option<ust_import::UstEncoding>,
    pinyin: bool,
    readings: Option<PathBuf>,
    source_sha256: Option<String>,
    rest_lyrics: BTreeSet<String>,
    credits: Vec<String>,
    catalog: Option<PathBuf>,
}

impl UstImportFlags {
    fn any_set(&self) -> bool {
        !self.tracks.is_empty()
            || self.title.is_some()
            || self.encoding.is_some()
            || self.pinyin
            || self.readings.is_some()
            || self.source_sha256.is_some()
            || !self.rest_lyrics.is_empty()
            || !self.credits.is_empty()
            || self.catalog.is_some()
    }
}

struct Args {
    import: bool,
    source: PathBuf,
    output: PathBuf,
    report: PathBuf,
    format: Format,
    options: Option<PathBuf>,
    tracks: Vec<usize>,
    midi_ppq: Option<u16>,
    cp932: bool,
    discard: bool,
    voice: Option<VocaloidVoice>,
    ust_flags: UstImportFlags,
}

fn arguments() -> Result<Option<Args>, Box<dyn Error>> {
    let mut it = std::env::args_os().skip(1);
    let Some(command) = it.next() else { return Err(invalid("command required; use --help").into()); };
    let command = utf8(command)?;
    if matches!(command.as_str(), "--help" | "-h") { println!("{USAGE}"); return Ok(None); }
    let import = match command.as_str() { "import" => true, "export" => false, _ => return Err(invalid("command must be import or export").into()) };
    let (mut source, mut output, mut report, mut selected_format, mut options) = (None, None, None, None, None);
    let (mut tracks, mut midi_ppq) = (Vec::new(), None);
    let (mut cp932, mut discard) = (false, false);
    let (mut comp_id, mut voice_name, mut language, mut program) = (None, None, None, None);
    let mut ust_flags = UstImportFlags {
        tracks: Vec::new(),
        title: None,
        encoding: None,
        pinyin: false,
        readings: None,
        source_sha256: None,
        rest_lyrics: BTreeSet::new(),
        credits: Vec::new(),
        catalog: None,
    };

    while let Some(arg) = it.next() {
        let text = arg.to_str().ok_or_else(|| invalid("argument must be UTF-8"))?;
        if matches!(text, "--help" | "-h") { println!("{USAGE}"); return Ok(None); }
        let mut next = || it.next().ok_or_else(|| invalid(format!("missing value for {text}")));
        match text {
            "--output" => output = Some(PathBuf::from(next()?)),
            "--report" => report = Some(PathBuf::from(next()?)),
            "--format" => selected_format = Some(format(&utf8(next()?)?)?),
            "--options" => options = Some(PathBuf::from(next()?)),
            "--track" => tracks.push(utf8(next()?)?.parse::<usize>()?),
            "--midi-ppq" => midi_ppq = Some(utf8(next()?)?.parse::<u16>()?),
            "--cp932" => cp932 = true,
            "--discard-extensions" => discard = true,
            "--voice-comp-id" => comp_id = Some(utf8(next()?)?),
            "--voice-name" => voice_name = Some(utf8(next()?)?),
            "--voice-language" => language = Some(utf8(next()?)?.parse::<u8>()?),
            "--voice-program" => program = Some(utf8(next()?)?.parse::<u8>()?),
            "--catalog" => ust_flags.catalog = Some(PathBuf::from(next()?)),
            "--title" => ust_flags.title = Some(utf8(next()?)?),
            "--readings" => ust_flags.readings = Some(PathBuf::from(next()?)),
            "--source-sha256" => ust_flags.source_sha256 = Some(utf8(next()?)?),
            "--rest-lyric" => { ust_flags.rest_lyrics.insert(utf8(next()?)?); },
            "--credit" => ust_flags.credits.push(utf8(next()?)?),
            "--pinyin" => ust_flags.pinyin = true,
            "--encoding" => ust_flags.encoding = Some(match utf8(next()?)?.as_str() {
                "auto" => ust_import::UstEncoding::Auto,
                "cp932" => ust_import::UstEncoding::Cp932,
                "utf8" | "utf-8" => ust_import::UstEncoding::Utf8,
                _ => return Err(invalid("encoding must be auto, cp932 or utf8").into()),
            }),
            _ if text.starts_with('-') => return Err(invalid(format!("unknown option {text}")).into()),
            _ => {
                if source.replace(PathBuf::from(arg)).is_some() {
                    return Err(invalid("expected one source file").into());
                }
            }
        }
    }
    let voice = match (comp_id, voice_name, language, program) {
        (None, None, None, None) => None,
        (Some(comp_id), Some(name), Some(language_id), Some(program)) => Some(VocaloidVoice { comp_id, name, language_id, program }),
        _ => return Err(invalid("provide all four VOCALOID voice fields").into()),
    };
    if import && (options.is_some() || midi_ppq.is_some() || cp932 || voice.is_some()) {
        return Err(invalid("export options are not import options").into());
    }
    if !import && (tracks.len() > 1 || ust_flags.any_set()) {
        return Err(invalid("import options are not export options").into());
    }
    if import {
        ust_flags.tracks = tracks.clone();
    }
    let source = source.ok_or_else(|| invalid("source path is required"))?;
    let output = output.ok_or_else(|| invalid("--output is required"))?;
    let output = if import {
        reject_retired_project_format(source.extension().and_then(|s| s.to_str()).unwrap_or_default())?;
        project_output_path(&output)?
    } else {
        require_project_path(&source)?;
        reject_retired_project_format(output.extension().and_then(|s| s.to_str()).unwrap_or_default())?;
        output
    };
    let selected_format = selected_format
        .or_else(|| (if import { source.extension() } else { output.extension() }).and_then(|s| s.to_str()).and_then(Format::from_extension))
        .ok_or_else(|| invalid("specify --format or a recognized score extension"))?;
    if import && ust_flags.any_set() && !matches!(selected_format, Format::Ust | Format::Ustx) {
        return Err(invalid("UST/USTX import options require a .ust or .ustx source").into());
    }
    let report = report.unwrap_or_else(|| output.with_extension("exchange.json"));
    Ok(Some(Args { import, source, output, report, format: selected_format, options, tracks, midi_ppq, cp932, discard, voice, ust_flags }))
}

fn read_bounded(path: &PathBuf, limit: usize) -> io::Result<Vec<u8>> {
    let file = File::open(path)?;
    let mut bytes = Vec::new();
    file.take((limit as u64).saturating_add(1)).read_to_end(&mut bytes)?;
    if bytes.len() > limit { return Err(invalid("input exceeds byte limit")); }
    Ok(bytes)
}
fn absolute(path: &Path) -> io::Result<PathBuf> { Ok(if path.is_absolute() { path.into() } else { std::env::current_dir()?.join(path) }) }

fn main() {
    if let Err(error) = run() {
        eprintln!("verdant-exchange: {error}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let Some(args) = arguments()? else { return Ok(()); };
    let mut paths = vec![args.output.clone(), args.report.clone()];
    if let Some(catalog) = &args.ust_flags.catalog {
        paths.push(catalog.clone());
    }
    let mut created: Vec<(PathBuf, File)> = Vec::new();
    let result = (|| -> Result<(), Box<dyn Error>> {
        // Reserve every destination before reading inputs, including options.
        // create_new rejects existing files, symlinks, aliases and races.
        for path in &paths {
            if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) { fs::create_dir_all(parent)?; }
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
            created.push((path.clone(), options.open(path)?));
        }
        let mut options = match &args.options {
            Some(path) => exchange::parse_export_options_json(&read_bounded(path, 1024 * 1024)?)?,
            None => ExportOptions::default(),
        };
        if let Some(&track) = args.tracks.first() { options.track = Some(track); }
        if let Some(ppq) = args.midi_ppq { options.midi_ppq = Some(ppq); }
        if args.cp932 { options.ust_encoding = UstEncoding::Cp932; }
        if args.discard { options.preserve_extensions = false; }
        if let Some(voice) = &args.voice { options.vocaloid_voice = Some(voice.clone()); }

        let mut documents: Vec<Vec<u8>> = Vec::with_capacity(paths.len());
        let losses = if args.import && args.ust_flags.any_set() {
            let limits = Limits::default();
            let raw = read_bounded(&args.source, limits.max_file_bytes)?;
            let import_format = match args.format {
                Format::Ust => ust_import::ImportFormat::Ust,
                Format::Ustx => ust_import::ImportFormat::Ustx,
                _ => unreachable!(),
            };
            let readings = match &args.ust_flags.readings {
                Some(path) => ust_import::parse_readings_json(&read_bounded(path, limits.max_file_bytes)?)?,
                None => Default::default(),
            };
            let ust_options = ust_import::ImportOptions {
                title: args.ust_flags.title.clone(),
                source_name: args.source.file_name().and_then(|s| s.to_str()).map(str::to_string),
                tracks: args.ust_flags.tracks.clone(),
                ust_encoding: args.ust_flags.encoding.unwrap_or_default(),
                lyric_mode: if args.ust_flags.pinyin { ust_import::LyricMode::Pinyin } else { ust_import::LyricMode::Preserve },
                readings,
                extra_rest_lyrics: args.ust_flags.rest_lyrics.clone(),
                expected_source_sha256: args.ust_flags.source_sha256.clone(),
                credits: args.ust_flags.credits.clone(),
            };
            let imported = ust_import::import(import_format, &raw, &ust_options)?;
            let losses = imported.report.unsupported_fields().next().is_some() || !imported.report.notices.is_empty();
            documents.push(serde_json::to_vec_pretty(&imported.project)?);
            documents.push(serde_json::to_vec_pretty(&imported.report)?);
            if let Some(catalog_path) = &args.ust_flags.catalog {
                let parent = absolute(catalog_path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")))?;
                let output = absolute(&args.output)?;
                let entry = output.strip_prefix(&parent).unwrap_or(&output).to_str().ok_or_else(|| invalid("catalog project path is not UTF-8"))?;
                documents.push(serde_json::to_vec_pretty(&imported.audition_catalog(entry))?);
            }
            losses
        } else if args.import {
            let limits = Limits::default();
            let raw = read_bounded(&args.source, limits.max_file_bytes)?;
            let imported = exchange::import(args.format, &raw, &ImportOptions {
                source_name: args.source.file_name().and_then(|s| s.to_str()).map(str::to_string),
                preserve_extensions: !args.discard,
                limits,
            })?;
            let losses = imported.report.has_losses();
            documents.push(serde_json::to_vec_pretty(&imported.project)?);
            documents.push(serde_json::to_vec_pretty(&imported.report)?);
            losses
        } else {
            let raw = read_bounded(&args.source, options.limits.max_file_bytes)?;
            let project = exchange::parse_project_json(&raw, &options.limits)?;
            let exported = exchange::export(args.format, &project, &options)?;
            let losses = exported.report.has_losses();
            documents.push(exported.bytes);
            documents.push(serde_json::to_vec_pretty(&exported.report)?);
            losses
        };

        for ((_, file), bytes) in created.iter_mut().zip(documents) {
            file.write_all(&bytes)?;
            file.sync_all()?;
        }
        println!("{}", serde_json::json!({"output": args.output, "report": args.report, "has_losses": losses, "format": args.format}));
        Ok(())
    })();
    if result.is_err() {
        for (path, file) in created { drop(file); let _ = fs::remove_file(path); }
    }
    result
}
