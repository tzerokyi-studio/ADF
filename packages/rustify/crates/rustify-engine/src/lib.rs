
pub mod inventory;
pub mod ir;
mod js_utf16;
pub mod module_cells;
pub mod module_graph;
pub mod module_semantics;
pub mod native_cells;
pub mod native_correspondence;
pub mod native_elf;
pub mod project;
pub mod structured;
pub mod transpile;
pub mod universal;

use rustify_core::{Analysis, SourceLanguage};
use serde::{Deserialize, Serialize};

pub const PLAN_SCHEMA: &str = "rustify/plan@1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnitStatus {
    AlreadyRust,
    RequiresTranslation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedUnit {
    pub path: String,
    pub language: SourceLanguage,
    pub status: UnitStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationPlan {
    pub schema: String,
    pub final_runtime: String,
    pub units: Vec<PlannedUnit>,
    pub translation_implemented: bool,
    pub blockers: Vec<String>,
}

#[must_use]
pub fn plan(analysis: &Analysis) -> MigrationPlan {
    let mut units = Vec::new();
    let mut blockers = Vec::new();

    for file in &analysis.files {
        let status = if file.language == SourceLanguage::Rust {
            UnitStatus::AlreadyRust
        } else {
            blockers.push(format!(
                "{}: native Rust translation not implemented for {:?}",
                file.path, file.language
            ));
            UnitStatus::RequiresTranslation
        };
        units.push(PlannedUnit {
            path: file.path.clone(),
            language: file.language,
            status,
        });
    }

    MigrationPlan {
        schema: PLAN_SCHEMA.to_owned(),
        final_runtime: "native_rust".to_owned(),
        units,
        translation_implemented: false,
        blockers,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustify_core::{ANALYSIS_SCHEMA, SourceFile};

    #[test]
    fn non_rust_code_is_never_marked_as_translated() {
        let analysis = Analysis {
            schema: ANALYSIS_SCHEMA.to_owned(),
            root: "fixture".to_owned(),
            files: vec![SourceFile {
                path: "src/index.js".to_owned(),
                language: SourceLanguage::JavaScript,
                bytes: 10,
            }],
            risks: vec![],
            unscanned_sources: 0,
        };
        let result = plan(&analysis);
        assert!(!result.translation_implemented);
        assert_eq!(result.blockers.len(), 1);
        assert_eq!(result.units[0].status, UnitStatus::RequiresTranslation);
    }
}
