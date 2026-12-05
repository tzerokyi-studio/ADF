
use super::SourceSpan;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unsupported {
    pub span: SourceSpan,
    pub construct: String,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProofStatus {
    NotChecked,
    Parsed,
    Emitted,
    CompilerChecked,
    ObservedMatch,
    RuntimeValidated,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub source_file: String,
    pub source_fingerprint: String,
    pub rule_id: Option<String>,
    pub recording_ref: Option<String>,
    pub status: ProofStatus,
}
