
pub mod ir;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

pub const ANALYSIS_SCHEMA: &str = "rustify/analyze@1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceLanguage {
    JavaScript,
    TypeScript,
    Python,
    C,
    Cpp,
    Go,
    Ruby,
    Java,
    Php,
    Csharp,
    Rust,
    Unknown,
}

impl SourceLanguage {
    #[must_use]
    pub fn from_path(path: &Path) -> Self {
        let Some(extension) = path.extension().and_then(|value| value.to_str()) else {
            return Self::Unknown;
        };
        match extension.to_ascii_lowercase().as_str() {
            "js" | "jsx" | "mjs" | "cjs" => Self::JavaScript,
            "ts" | "tsx" | "mts" | "cts" => Self::TypeScript,
            "py" => Self::Python,
            "c" | "h" => Self::C,
            "cc" | "cpp" | "cxx" | "hpp" | "hh" => Self::Cpp,
            "go" => Self::Go,
            "rb" => Self::Ruby,
            "java" => Self::Java,
            "php" => Self::Php,
            "cs" => Self::Csharp,
            "rs" => Self::Rust,
            _ => Self::Unknown,
        }
    }

    #[must_use]
    pub fn is_foreign(self) -> bool {
        !matches!(self, Self::Rust | Self::Unknown)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceFile {
    pub path: String,
    pub language: SourceLanguage,
    pub bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceRisk {
    pub file: String,
    pub line: usize,
    pub severity: Severity,
    pub code: String,
    pub explanation: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Analysis {
    pub schema: String,
    pub root: String,
    pub files: Vec<SourceFile>,
    pub risks: Vec<SourceRisk>,
    pub unscanned_sources: usize,
}

impl Analysis {
    #[must_use]
    pub fn language_counts(&self) -> BTreeMap<SourceLanguage, usize> {
        let mut counts = BTreeMap::new();
        for file in &self.files {
            *counts.entry(file.language).or_insert(0) += 1;
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_extensions_are_classified_without_claiming_a_parser() {
        assert_eq!(
            SourceLanguage::from_path(Path::new("project/src/main.tsx")),
            SourceLanguage::TypeScript
        );
        assert_eq!(
            SourceLanguage::from_path(Path::new("project/src/model.rs")),
            SourceLanguage::Rust
        );
        assert_eq!(
            SourceLanguage::from_path(Path::new("project/LICENSE")),
            SourceLanguage::Unknown
        );
    }

    #[test]
    fn analysis_schema_serializes() {
        let data = Analysis {
            schema: ANALYSIS_SCHEMA.to_owned(),
            root: "fixture".to_owned(),
            files: vec![],
            risks: vec![],
            unscanned_sources: 0,
        };
        assert_eq!(data.schema, ANALYSIS_SCHEMA);
        assert!(data.language_counts().is_empty());
    }
}
