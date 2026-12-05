
use crate::SourceLanguage;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NumberSemantics {
    JavaScriptF64,
    PythonNumber,
    StaticallyTyped,
    CImplementationDefined,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StringSemantics {
    Utf16CodeUnits,
    UnicodeScalars,
    ByteSequences,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorSemantics {
    Exceptions,
    ResultValues,
    ProcessExit,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceSemantics {
    pub language: SourceLanguage,
    pub numbers: NumberSemantics,
    pub strings: StringSemantics,
    pub errors: ErrorSemantics,
}

impl SourceSemantics {
    #[must_use]
    pub fn is_classified(&self) -> bool {
        !matches!(self.numbers, NumberSemantics::Unknown)
            && !matches!(self.strings, StringSemantics::Unknown)
            && !matches!(self.errors, ErrorSemantics::Unknown)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    FileRead,
    FileWrite,
    Network,
    Database,
    Environment,
    ProcessSpawn,
    Clock,
    Random,
    Logging,
    Ui,
    Threading,
    NativeFfi,
    DynamicEvaluation,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectSummary {
    pub complete: bool,
    pub known: BTreeSet<Effect>,
}

impl EffectSummary {
    #[must_use]
    pub fn pure() -> Self {
        Self {
            complete: true,
            known: BTreeSet::new(),
        }
    }

    #[must_use]
    pub fn unclassified() -> Self {
        Self {
            complete: false,
            known: BTreeSet::new(),
        }
    }
}
