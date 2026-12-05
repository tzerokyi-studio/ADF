
use super::{
    EffectSummary, Evidence, SourceSemantics, SourceSpan, Statement, SymbolId, Type, Unsupported,
};
use crate::SourceLanguage;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnitCoverage {
    pub discovered: usize,
    pub classified: usize,
    pub unsupported: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dependency {
    pub specifier: String,
    pub resolved: Option<String>,
    pub external: bool,
    pub dynamic: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parameter {
    pub symbol: SymbolId,
    pub name: String,
    pub span: SourceSpan,
    pub ty: Type,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Function {
    pub symbol: SymbolId,
    pub name: String,
    pub span: SourceSpan,
    pub parameters: Vec<Parameter>,
    pub returns: Type,
    pub body: Vec<Statement>,
    pub is_async: bool,
    pub effects: EffectSummary,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Module {
    pub path: String,
    pub language: SourceLanguage,
    pub semantics: SourceSemantics,
    pub dependencies: Vec<Dependency>,
    pub exports: Vec<SymbolId>,
    pub functions: Vec<Function>,
    pub globals: Vec<Statement>,
    pub effects: EffectSummary,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub schema: String,
    pub root: String,
    pub coverage: UnitCoverage,
    pub modules: Vec<Module>,
    pub assets: Vec<String>,
    pub entrypoints: Vec<SymbolId>,
    pub blockers: Vec<Unsupported>,
    pub evidence: Vec<Evidence>,
}
