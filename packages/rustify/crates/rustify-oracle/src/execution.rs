
use crate::{Case, Observation};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const RECORD_SCHEMA: &str = "rustify/oracle-record@1";
pub const PROVENANCE_SCHEMA: &str = "rustify/oracle-provenance@1";
pub const MAX_CASES: usize = 1024;
pub const MAX_FIXTURE_BYTES: u64 = 4 * 1024 * 1024;
pub const MAX_SEED_BYTES: usize = 1024 * 1024;
pub const MAX_STREAM_BYTES: u64 = 1024 * 1024;
static SESSION_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Invocation {
    pub id: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub stdin: String,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default)]
    pub seed_files: BTreeMap<String, String>,
    #[serde(default)]
    pub capture_files: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct RunOptions {
    pub executable: PathBuf,
    pub allow_execution: bool,
    pub timeout: Duration,
    pub max_stream_bytes: u64,
}

impl RunOptions {
    #[must_use]
    pub fn new(executable: impl Into<PathBuf>) -> Self {
        Self {
            executable: executable.into(),
            allow_execution: false,
            timeout: Duration::from_secs(5),
            max_stream_bytes: MAX_STREAM_BYTES,
        }
    }
}

#[derive(Debug)]
pub enum RunError {
    Io(io::Error),
    Invalid(String),
    Timeout(String),
    Limit(String),
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "oracle I/O failure: {error}"),
            Self::Invalid(message) => write!(f, "invalid oracle request: {message}"),
            Self::Timeout(id) => write!(f, "case {id} exceeded the execution timeout"),
            Self::Limit(message) => write!(f, "oracle safety limit: {message}"),
        }
    }
}

impl Error for RunError {}

impl From<io::Error> for RunError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordReport {
    pub schema: String,
    pub cases: usize,
    pub output: String,
    pub os: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provenance: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordingProvenance {
    pub schema: String,
    pub input_fingerprint: String,
    pub cases: usize,
    pub os: String,
}

fn fingerprint_inputs(inputs: &[Invocation]) -> Result<String, RunError> {
    let payload = serde_json::to_vec(inputs)
        .map_err(|error| RunError::Invalid(format!("serializing invocations: {error}")))?;
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in payload {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    Ok(format!("{hash:016x}"))
}

fn provenance_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".provenance.json");
    PathBuf::from(name)
}

pub fn read_invocations(path: impl AsRef<Path>) -> Result<Vec<Invocation>, RunError> {
    let file = File::open(path)?;
    if file.metadata()?.len() > MAX_FIXTURE_BYTES {
        return Err(RunError::Limit("invocations file exceeds 4 MiB".to_owned()));
    }
    let mut cases = Vec::new();
    let mut ids = BTreeSet::new();
    for (index, line) in BufReader::new(file).lines().enumerate() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if cases.len() >= MAX_CASES {
            return Err(RunError::Limit(format!("more than {MAX_CASES} cases")));
        }
        let case: Invocation = serde_json::from_str(&line)
            .map_err(|error| RunError::Invalid(format!("line {}: {error}", index + 1)))?;
        validate(&case)?;
        if !ids.insert(case.id.clone()) {
            return Err(RunError::Invalid(format!("duplicate case id: {}", case.id)));
        }
        cases.push(case);
    }
    if cases.is_empty() {
        return Err(RunError::Invalid(
            "no invocations to record or replay".to_owned(),
        ));
    }
    Ok(cases)
}

pub fn ensure_recording_target(path: impl AsRef<Path>) -> Result<(), RunError> {
    for target in [path.as_ref().to_path_buf(), provenance_path(path.as_ref())] {
        match fs::symlink_metadata(&target) {
            Ok(_) => {
                return Err(RunError::Invalid(format!(
                    "recording output already exists: {}",
                    target.display()
                )));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(RunError::Io(error)),
        }
    }
    Ok(())
}

pub fn write_cases_new(path: impl AsRef<Path>, cases: &[Case]) -> Result<RecordReport, RunError> {
    if cases.is_empty() {
        return Err(RunError::Invalid(
            "cannot record an empty corpus".to_owned(),
        ));
    }
    let path = path.as_ref();
    let file = OpenOptions::new().write(true).create_new(true).open(path)?;
    let result = (|| -> Result<(), RunError> {
        let mut output = io::BufWriter::new(file);
        for case in cases {
            let line = serde_json::to_string(case)
                .map_err(|error| RunError::Invalid(error.to_string()))?;
            writeln!(output, "{line}")?;
        }
        output.flush()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result?;
    Ok(RecordReport {
        schema: RECORD_SCHEMA.to_owned(),
        cases: cases.len(),
        output: path.to_string_lossy().into_owned(),
        os: std::env::consts::OS.to_owned(),
        provenance: None,
    })
}

pub fn write_recording_new(
    path: impl AsRef<Path>,
    inputs: &[Invocation],
    cases: &[Case],
) -> Result<RecordReport, RunError> {
    if inputs.len() != cases.len()
        || inputs
            .iter()
            .zip(cases)
            .any(|(input, case)| input.id != case.id)
    {
        return Err(RunError::Invalid(
            "invocation and observation identities/order differ".to_owned(),
        ));
    }
    let mut ids = BTreeSet::new();
    for input in inputs {
        validate(input)?;
        if !ids.insert(input.id.as_str()) {
            return Err(RunError::Invalid(format!(
                "duplicate case id: {}",
                input.id
            )));
        }
    }
    let path = path.as_ref();
    let sidecar = provenance_path(path);
    ensure_recording_target(path)?;
    let mut report = write_cases_new(path, cases)?;
    let provenance = RecordingProvenance {
        schema: PROVENANCE_SCHEMA.to_owned(),
        input_fingerprint: fingerprint_inputs(inputs)?,
        cases: cases.len(),
        os: std::env::consts::OS.to_owned(),
    };
    let mut file = match OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&sidecar)
    {
        Ok(file) => file,
        Err(error) => {
            let _ = fs::remove_file(path);
            return Err(error.into());
        }
    };
    let write_result = (|| -> Result<(), RunError> {
        serde_json::to_writer_pretty(&mut file, &provenance)
            .map_err(|error| RunError::Invalid(error.to_string()))?;
        file.write_all(b"\n")?;
        file.flush()?;
        Ok(())
    })();
    drop(file);
    if let Err(error) = write_result {
        let _ = fs::remove_file(path);
        let _ = fs::remove_file(&sidecar);
        return Err(error);
    }
    report.provenance = Some(sidecar.to_string_lossy().into_owned());
    Ok(report)
}

pub fn verify_recording_inputs(
    path: impl AsRef<Path>,
    inputs: &[Invocation],
) -> Result<RecordingProvenance, RunError> {
    let sidecar = provenance_path(path.as_ref());
    if fs::metadata(&sidecar)?.len() > 4 * 1024 {
        return Err(RunError::Limit("provenance exceeds 4 KiB".to_owned()));
    }
    let saved: RecordingProvenance = serde_json::from_slice(&fs::read(&sidecar)?)
        .map_err(|error| RunError::Invalid(format!("invalid provenance: {error}")))?;
    if saved.schema != PROVENANCE_SCHEMA
        || saved.cases != inputs.len()
        || saved.input_fingerprint != fingerprint_inputs(inputs)?
        || saved.os != std::env::consts::OS
    {
        return Err(RunError::Invalid(
            "recording inputs or host changed since characterization; record a new corpus"
                .to_owned(),
        ));
    }
    Ok(saved)
}

pub fn run_cases(inputs: &[Invocation], options: &RunOptions) -> Result<Vec<Case>, RunError> {
    if !options.allow_execution {
        return Err(RunError::Invalid(
            "execution denied; specify --allow-execution in a trusted, externally isolated test environment"
                .to_owned(),
        ));
    }
    if options.timeout.is_zero() || options.timeout > Duration::from_secs(60) {
        return Err(RunError::Limit(
            "timeout must be within 1ms..60s".to_owned(),
        ));
    }
    if options.max_stream_bytes == 0 || options.max_stream_bytes > MAX_STREAM_BYTES {
        return Err(RunError::Limit(
            "stream size limit must be <= 1 MiB".to_owned(),
        ));
    }
    if inputs.is_empty() || inputs.len() > MAX_CASES {
        return Err(RunError::Limit(
            "input case count outside 1..1024".to_owned(),
        ));
    }
    let program = fs::canonicalize(&options.executable)?;
    if !program.is_file() {
        return Err(RunError::Invalid(format!(
            "program is not a file: {}",
            program.display()
        )));
    }
    let mut ids = BTreeSet::new();
    for case in inputs {
        validate(case)?;
        if !ids.insert(&case.id) {
            return Err(RunError::Invalid(format!("duplicate case id: {}", case.id)));
        }
    }

    inputs
        .iter()
        .map(|case| {
            let observation = run_one(case, &program, options)?;
            Ok(Case {
                id: case.id.clone(),
                observation,
            })
        })
        .collect()
}

fn validate(case: &Invocation) -> Result<(), RunError> {
    if case.id.trim().is_empty() || case.id.len() > 128 {
        return Err(RunError::Invalid("case id must be 1..128 bytes".to_owned()));
    }
    if case.args.len() > 64
        || case.env.len() > 32
        || case.seed_files.len() > 64
        || case.capture_files.len() > 64
    {
        return Err(RunError::Limit(format!(
            "too many arguments or files in {}",
            case.id
        )));
    }
    if case.stdin.len() > MAX_SEED_BYTES
        || case.args.iter().map(String::len).sum::<usize>() > MAX_SEED_BYTES
        || case
            .env
            .iter()
            .map(|(k, v)| k.len() + v.len())
            .sum::<usize>()
            > MAX_SEED_BYTES
    {
        return Err(RunError::Limit(format!(
            "stdin, argv or environment too large in {}",
            case.id
        )));
    }
    for value in case.env.keys() {
        if value.is_empty()
            || !value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            || value.starts_with('=')
        {
            return Err(RunError::Invalid(format!(
                "invalid environment key in {}",
                case.id
            )));
        }
    }
    let mut seed_bytes = 0_usize;
    for (path, content) in &case.seed_files {
        checked_path(path)?;
        seed_bytes = seed_bytes.saturating_add(content.len());
        if seed_bytes > MAX_SEED_BYTES {
            return Err(RunError::Limit(format!(
                "seed files exceed 1 MiB in {}",
                case.id
            )));
        }
    }
    for path in &case.capture_files {
        checked_path(path)?;
    }
    Ok(())
}

fn checked_path(name: &str) -> Result<&Path, RunError> {
    let p = Path::new(name);
    let allowed = !name.is_empty()
        && !name.contains('\\')
        && !name.contains(':')
        && !name.starts_with("__rustify_")
        && p.components()
            .all(|part| matches!(part, Component::Normal(_)));
    if !allowed {
        return Err(RunError::Invalid(format!("unsafe fixture path: {name}")));
    }
    Ok(p)
}

struct Scratch(PathBuf);

impl Scratch {
    fn create() -> Result<Self, RunError> {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| RunError::Invalid(error.to_string()))?
            .as_nanos();
        let counter = SESSION_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "rustify-oracle-{}-{nonce}-{counter}",
            std::process::id()
        ));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run_one(
    case: &Invocation,
    program: &Path,
    options: &RunOptions,
) -> Result<Observation, RunError> {
    let scratch = Scratch::create()?;
    for (name, contents) in &case.seed_files {
        let path = scratch.0.join(checked_path(name)?);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, contents)?;
    }

    let input_path = scratch.0.join("__rustify_stdin");
    let out_path = scratch.0.join("__rustify_stdout");
    let err_path = scratch.0.join("__rustify_stderr");
    fs::write(&input_path, &case.stdin)?;
    let mut cmd = Command::new(program);
    cmd.args(&case.args)
        .current_dir(&scratch.0)
        .env_clear()
        .stdin(Stdio::from(File::open(&input_path)?))
        .stdout(Stdio::from(File::create(&out_path)?))
        .stderr(Stdio::from(File::create(&err_path)?));
    #[cfg(windows)]
    if let Some(root) = std::env::var_os("SystemRoot") {
        cmd.env("SystemRoot", root);
    }
    for (key, value) in &case.env {
        cmd.env(key, value);
    }

    let mut child = cmd.spawn()?;
    let started = Instant::now();
    let status = loop {
        match child.try_wait()? {
            Some(status) => break status,
            None if started.elapsed() >= options.timeout => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(RunError::Timeout(case.id.clone()));
            }
            None => {
                for file in [&out_path, &err_path] {
                    if fs::metadata(file)?.len() > options.max_stream_bytes {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err(RunError::Limit(format!(
                            "stdout/stderr exceeds {} bytes in {}",
                            options.max_stream_bytes, case.id
                        )));
                    }
                }
                thread::sleep(Duration::from_millis(10));
            }
        }
    };

    let stdout = read_text_capped(&out_path, options.max_stream_bytes, &case.id)?;
    let stderr = read_text_capped(&err_path, options.max_stream_bytes, &case.id)?;
    let mut written_files = BTreeMap::new();
    for name in &case.capture_files {
        let path = scratch.0.join(checked_path(name)?);
        let mut cursor = scratch.0.as_path().to_path_buf();
        let mut absent = false;
        for part in checked_path(name)?.components() {
            cursor.push(part);
            match fs::symlink_metadata(&cursor) {
                Ok(meta) if meta.file_type().is_symlink() => {
                    return Err(RunError::Invalid(format!(
                        "symlink in captured path: {name}"
                    )));
                }
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    absent = true;
                    break;
                }
                Err(error) => return Err(RunError::Io(error)),
            }
        }
        if !absent {
            if !path.is_file() {
                return Err(RunError::Invalid(format!(
                    "capture target is not a file: {name}"
                )));
            }
            written_files.insert(
                name.clone(),
                read_text_capped(&path, options.max_stream_bytes, &case.id)?,
            );
        }
    }

    Ok(Observation {
        exit_code: status.code().unwrap_or(-1),
        stdout,
        stderr,
        written_files,
    })
}

fn read_text_capped(path: &Path, limit: u64, id: &str) -> Result<String, RunError> {
    let meta = fs::metadata(path)?;
    if meta.len() > limit {
        return Err(RunError::Limit(format!(
            "output exceeds {limit} bytes in {id}"
        )));
    }
    let mut bytes = Vec::new();
    File::open(path)?.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(RunError::Limit(format!(
            "output exceeds {limit} bytes in {id}"
        )));
    }
    String::from_utf8(bytes)
        .map_err(|_| RunError::Invalid(format!("non-UTF8 captured bytes in {id}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Invocation {
        Invocation {
            id: "case-1".to_owned(),
            args: vec![],
            stdin: String::new(),
            env: BTreeMap::new(),
            seed_files: BTreeMap::new(),
            capture_files: vec![],
        }
    }

    #[test]
    fn execution_opt_in_is_mandatory_even_for_missing_programs() {
        let options = RunOptions::new("nonexistent");
        assert!(run_cases(&[sample()], &options).is_err());
    }

    #[test]
    fn rejects_directory_escape_and_windows_paths() {
        for path in [
            "../secret",
            "/etc/passwd",
            "C:\\temp",
            "a/../../b",
            "__rustify_stderr",
        ] {
            assert!(checked_path(path).is_err(), "{path}");
        }
        assert!(checked_path("nested/example.txt").is_ok());
    }

    #[test]
    fn rejects_duplicate_ids_before_execution() {
        let mut opts = RunOptions::new(std::env::current_exe().expect("test binary"));
        opts.allow_execution = true;
        let error = run_cases(&[sample(), sample()], &opts).expect_err("duplicate denied");
        assert!(error.to_string().contains("duplicate case id"));
    }
}
