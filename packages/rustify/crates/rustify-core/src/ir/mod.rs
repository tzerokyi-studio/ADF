
mod behavior;
mod effect;
mod evidence;
mod project;
mod types;
mod validate;

pub use behavior::{
    ArrayMutationOperator, BinaryOperator, Expression, ExpressionKind, Literal, NumericAggregate,
    NumericIntrinsic, NumericPredicate, ObjectProperty, Statement, StatementKind, UnaryOperator,
};
pub use effect::{
    Effect, EffectSummary, ErrorSemantics, NumberSemantics, SourceSemantics, StringSemantics,
};
pub use evidence::{Evidence, ProofStatus, Unsupported};
pub use project::{Dependency, Function, Module, Parameter, Project, UnitCoverage};
pub use types::{Field, StringEncoding, Type};
pub use validate::{ValidationDiagnostic, ValidationKind, ValidationReport, validate_project};

use serde::{Deserialize, Serialize};

pub const UNIVERSAL_IR_SCHEMA: &str = "rustify/universal-ir@1";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceSpan {
    pub file: String,
    pub start: u32,
    pub end: u32,
    pub line: u32,
    pub column: u32,
}

impl SourceSpan {
    #[must_use]
    pub fn is_valid(&self) -> bool {
        !self.file.trim().is_empty() && self.start <= self.end && self.line > 0 && self.column > 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SymbolId(pub String);

impl SymbolId {
    #[must_use]
    pub fn is_valid(&self) -> bool {
        !self.0.trim().is_empty() && !self.0.chars().any(char::is_control)
    }
}
