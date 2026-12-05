
use super::{
    ArrayMutationOperator, Effect, EffectSummary, Expression, ExpressionKind, Project, SourceSpan,
    Statement, StatementKind, SymbolId, Type, UNIVERSAL_IR_SCHEMA,
};
use crate::SourceLanguage;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const VALIDATION_SCHEMA: &str = "rustify/ir-validation@1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationKind {
    InvalidSchema,
    IncompleteCoverage,
    InvalidSpan,
    InvalidSymbol,
    DuplicateSymbol,
    UnresolvedSymbol,
    UnknownType,
    IncompleteEffects,
    UnknownSemantics,
    UnsupportedConstruct,
    InvalidModule,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidationDiagnostic {
    pub kind: ValidationKind,
    pub file: Option<String>,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidationReport {
    pub schema: String,
    pub diagnostics: Vec<ValidationDiagnostic>,
    pub ready_for_lowering: bool,
}

impl ValidationReport {
    fn issue(&mut self, kind: ValidationKind, file: Option<&str>, description: impl Into<String>) {
        self.diagnostics.push(ValidationDiagnostic {
            kind,
            file: file.map(str::to_owned),
            description: description.into(),
        });
    }
}

fn check_span(report: &mut ValidationReport, span: &SourceSpan) {
    if !span.is_valid() {
        report.issue(
            ValidationKind::InvalidSpan,
            Some(&span.file),
            format!(
                "invalid byte span or 1-based coordinates: {}..{} at {}:{}",
                span.start, span.end, span.line, span.column
            ),
        );
    }
}

fn check_type(report: &mut ValidationReport, ty: &Type, file: &str) {
    if ty.contains_unknown() {
        report.issue(
            ValidationKind::UnknownType,
            Some(file),
            "type contains an unclassified source type",
        );
    }
    match ty {
        Type::Integer { bits: 0, .. } | Type::Float { bits: 0 } => {
            report.issue(
                ValidationKind::UnknownType,
                Some(file),
                "numeric type width cannot be zero",
            );
        }
        Type::Array { element } | Type::Set { element } => check_type(report, element, file),
        Type::Nullable { value } => check_type(report, value, file),
        Type::Map { key, value } => {
            check_type(report, key, file);
            check_type(report, value, file);
        }
        Type::Tuple { elements } => {
            for element in elements {
                check_type(report, element, file);
            }
        }
        Type::Object { fields } => {
            for field in fields {
                check_type(report, &field.ty, file);
            }
        }
        Type::Union { variants } => {
            if variants.is_empty() {
                report.issue(ValidationKind::UnknownType, Some(file), "empty union type");
            }
            for variant in variants {
                check_type(report, variant, file);
            }
        }
        Type::Function {
            parameters,
            returns,
            ..
        } => {
            for parameter in parameters {
                check_type(report, parameter, file);
            }
            check_type(report, returns, file);
        }
        Type::Named { symbol, arguments } => {
            if !symbol.is_valid() {
                report.issue(
                    ValidationKind::InvalidSymbol,
                    Some(file),
                    "empty named type symbol",
                );
            }
            for argument in arguments {
                check_type(report, argument, file);
            }
        }
        _ => {}
    }
}

fn check_effects(report: &mut ValidationReport, effects: &EffectSummary, file: &str) {
    if !effects.complete || effects.known.contains(&Effect::Other) {
        report.issue(
            ValidationKind::IncompleteEffects,
            Some(file),
            "source side effects are incomplete or unspecified",
        );
    }
}

fn declare(
    report: &mut ValidationReport,
    declared: &mut BTreeSet<String>,
    symbol: &SymbolId,
    file: &str,
) {
    if !symbol.is_valid() {
        report.issue(
            ValidationKind::InvalidSymbol,
            Some(file),
            "empty/invalid symbol identity",
        );
    } else if !declared.insert(symbol.0.clone()) {
        report.issue(
            ValidationKind::DuplicateSymbol,
            Some(file),
            format!("duplicate symbol ID: {}", symbol.0),
        );
    }
}

fn collect_statement_definitions(
    report: &mut ValidationReport,
    declared: &mut BTreeSet<String>,
    stmt: &Statement,
) {
    let file = stmt.span.file.as_str();
    match &stmt.kind {
        StatementKind::Let { symbol, .. } => declare(report, declared, symbol, file),
        StatementKind::If {
            then_branch,
            else_branch,
            ..
        } => {
            for inner in then_branch.iter().chain(else_branch) {
                collect_statement_definitions(report, declared, inner);
            }
        }
        StatementKind::While { body, .. }
        | StatementKind::DoWhile { body, .. }
        | StatementKind::Block { statements: body } => {
            for inner in body {
                collect_statement_definitions(report, declared, inner);
            }
        }
        StatementKind::ForOf { symbol, body, .. } => {
            declare(report, declared, symbol, file);
            for inner in body {
                collect_statement_definitions(report, declared, inner);
            }
        }
        StatementKind::For {
            initializer,
            step,
            body,
            ..
        } => {
            for inner in initializer.iter().chain(step.iter()) {
                collect_statement_definitions(report, declared, inner);
            }
            for inner in body {
                collect_statement_definitions(report, declared, inner);
            }
        }
        StatementKind::Try {
            body,
            catch_symbol,
            catch_body,
            finally_body,
        } => {
            if let Some(symbol) = catch_symbol {
                declare(report, declared, symbol, file);
            }
            for inner in body.iter().chain(catch_body).chain(finally_body) {
                collect_statement_definitions(report, declared, inner);
            }
        }
        _ => {}
    }
}

fn visit_expression(report: &mut ValidationReport, expr: &Expression, declared: &BTreeSet<String>) {
    let file = expr.span.file.as_str();
    check_span(report, &expr.span);
    check_type(report, &expr.ty, file);
    check_effects(report, &expr.effects, file);
    match &expr.kind {
        ExpressionKind::Reference { symbol } if !declared.contains(&symbol.0) => report.issue(
            ValidationKind::UnresolvedSymbol,
            Some(file),
            format!("unresolved symbol: {}", symbol.0),
        ),
        ExpressionKind::Binary {
            operator,
            left,
            right,
        } => {
            visit_expression(report, left, declared);
            visit_expression(report, right, declared);
            if matches!(operator, super::BinaryOperator::NullCoalesce) {
                let exact = matches!(
                    &left.ty,
                    Type::Nullable { value } if value.as_ref() == &right.ty && expr.ty == right.ty
                );
                if !exact {
                    report.issue(
                        ValidationKind::UnsupportedConstruct,
                        Some(file),
                        "nullish coalescing requires exact nullable primitive and RHS type",
                    );
                }
            }
        }
        ExpressionKind::Index { target, index } => {
            visit_expression(report, target, declared);
            visit_expression(report, index, declared);
        }
        ExpressionKind::Call { callee, arguments } => {
            visit_expression(report, callee, declared);
            for argument in arguments {
                visit_expression(report, argument, declared);
            }
        }
        ExpressionKind::Array { elements } => {
            for element in elements {
                visit_expression(report, element, declared);
            }
        }
        ExpressionKind::NumericIntrinsic { value, .. } => {
            visit_expression(report, value, declared);
            if value.ty != (Type::Float { bits: 64 }) || expr.ty != (Type::Float { bits: 64 }) {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "Math numeric intrinsic requires exactly typed f64 input/result",
                );
            }
        }
        ExpressionKind::Lambda { parameters, value } => {
            let Type::Function {
                parameters: declared_params,
                returns,
                is_async: false,
            } = &expr.ty
            else {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "native lambda must declare a synchronous exact function type",
                );
                return;
            };
            if parameters.len() > 4
                || parameters.len() != declared_params.len()
                || value.ty != **returns
            {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "lambda signature, parameter count or direct return type mismatch",
                );
            }
            let mut scoped = BTreeSet::new();
            let mut param_names = BTreeSet::new();
            for (index, parameter) in parameters.iter().enumerate() {
                check_span(report, &parameter.span);
                check_type(report, &parameter.ty, file);
                if !parameter.symbol.is_valid()
                    || parameter.name.is_empty()
                    || parameter
                        .name
                        .chars()
                        .any(|ch| !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '$'))
                    || !param_names.insert(parameter.name.clone())
                    || !scoped.insert(parameter.symbol.0.clone())
                    || declared_params.get(index) != Some(&parameter.ty)
                {
                    report.issue(
                        ValidationKind::UnsupportedConstruct,
                        Some(file),
                        "lambda binder is duplicate/untyped or references an outer symbol",
                    );
                }
            }
            visit_expression(report, value, &scoped);
        }
        ExpressionKind::TypeOf { value } => {
            visit_expression(report, value, declared);
            let supported = matches!(
                &value.ty,
                Type::Float { bits: 64 }
                    | Type::Boolean
                    | Type::String {
                        encoding: super::StringEncoding::Utf16CodeUnits
                    }
                    | Type::Array { .. }
                    | Type::Object { .. }
            ) || matches!(
                &value.ty,
                Type::Nullable { value: inner } if matches!(
                    inner.as_ref(),
                    Type::Float { bits: 64 }
                        | Type::Boolean
                        | Type::String {
                            encoding: super::StringEncoding::Utf16CodeUnits
                        }
                )
            );
            if !supported
                || expr.ty
                    != (Type::String {
                        encoding: super::StringEncoding::Utf16CodeUnits,
                    })
            {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "typeof requires a known non-callable type and UTF-16 string result",
                );
            }
        }
        ExpressionKind::NullableSome { value } => {
            visit_expression(report, value, declared);
            if !matches!(&expr.ty, Type::Nullable { value: inner } if inner.as_ref() == &value.ty) {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "nullable injection requires exact underlying primitive type",
                );
            }
        }
        ExpressionKind::NumericPredicate { value, .. } => {
            visit_expression(report, value, declared);
            if value.ty != (Type::Float { bits: 64 }) || expr.ty != Type::Boolean {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "Number.is* requires exactly typed f64 argument and boolean result",
                );
            }
        }
        ExpressionKind::NumericAggregate { values, .. } => {
            for value in values {
                visit_expression(report, value, declared);
            }
            if values.len() > 8
                || values
                    .iter()
                    .any(|value| value.ty != (Type::Float { bits: 64 }))
                || expr.ty != (Type::Float { bits: 64 })
            {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "Math.min/max supports 0..=8 exact f64 operands and f64 result",
                );
            }
        }
        ExpressionKind::Utf16Trim { target, start, end } => {
            visit_expression(report, target, declared);
            let string = Type::String {
                encoding: super::StringEncoding::Utf16CodeUnits,
            };
            if target.ty != string || expr.ty != string || !(*start || *end) {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "UTF-16 trim requires exact string receiver/result and a selected side",
                );
            }
        }
        ExpressionKind::Utf16CharCodeAt { target, .. } => {
            visit_expression(report, target, declared);
            if target.ty
                != (Type::String {
                    encoding: super::StringEncoding::Utf16CodeUnits,
                })
                || expr.ty != (Type::Float { bits: 64 })
            {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "UTF-16 charCodeAt requires string receiver and f64 result",
                );
            }
        }
        ExpressionKind::Utf16Repeat { target, count } => {
            visit_expression(report, target, declared);
            let string = Type::String {
                encoding: super::StringEncoding::Utf16CodeUnits,
            };
            if target.ty != string || expr.ty != string || *count > 8 {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "UTF-16 repeat requires same string type and count <= 8",
                );
            }
        }
        ExpressionKind::Utf16Pad {
            target,
            padding,
            target_length,
            ..
        } => {
            visit_expression(report, target, declared);
            visit_expression(report, padding, declared);
            let string = Type::String {
                encoding: super::StringEncoding::Utf16CodeUnits,
            };
            if target.ty != string
                || padding.ty != string
                || expr.ty != string
                || *target_length > 8192
            {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "UTF-16 pad requires string receiver/padding and bounded literal target",
                );
            }
        }
        ExpressionKind::ArrayJoin { target, separator } => {
            visit_expression(report, target, declared);
            visit_expression(report, separator, declared);
            let string = Type::String {
                encoding: super::StringEncoding::Utf16CodeUnits,
            };
            if target.ty
                != (Type::Array {
                    element: Box::new(string.clone()),
                })
                || separator.ty != string
                || expr.ty != string
            {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "array join requires string[] with string separator and string result",
                );
            }
        }
        ExpressionKind::Utf16CharAt { target, .. } => {
            visit_expression(report, target, declared);
            let string = Type::String {
                encoding: super::StringEncoding::Utf16CodeUnits,
            };
            if target.ty != string || expr.ty != string {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "UTF-16 charAt requires a string target and string result",
                );
            }
        }
        ExpressionKind::Utf16Slice { target, .. } => {
            visit_expression(report, target, declared);
            let string = Type::String {
                encoding: super::StringEncoding::Utf16CodeUnits,
            };
            if target.ty != string || expr.ty != string {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "string slice requires a UTF-16 string target/result",
                );
            }
        }
        ExpressionKind::Utf16IndexOf { target, value } => {
            visit_expression(report, target, declared);
            visit_expression(report, value, declared);
            let string = Type::String {
                encoding: super::StringEncoding::Utf16CodeUnits,
            };
            if target.ty != string || value.ty != string || expr.ty != (Type::Float { bits: 64 }) {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "UTF-16 indexOf requires string receiver/needle and numeric result",
                );
            }
        }
        ExpressionKind::Utf16Includes { target, value }
        | ExpressionKind::Utf16StartsWith { target, value }
        | ExpressionKind::Utf16EndsWith { target, value } => {
            visit_expression(report, target, declared);
            visit_expression(report, value, declared);
            let string = Type::String {
                encoding: super::StringEncoding::Utf16CodeUnits,
            };
            if target.ty != string || value.ty != string || expr.ty != Type::Boolean {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "UTF-16 search requires a string receiver/needle and boolean result",
                );
            }
        }
        ExpressionKind::ArrayPredicate {
            target, callback, ..
        } => {
            visit_expression(report, target, declared);
            visit_expression(report, callback, declared);
            let valid = match (&target.ty, &callback.ty) {
                (
                    Type::Array { element },
                    Type::Function {
                        parameters,
                        returns,
                        is_async: false,
                    },
                ) => {
                    parameters.len() == 1
                        && parameters[0] == **element
                        && **returns == Type::Boolean
                        && matches!(&callback.kind, ExpressionKind::Lambda { .. })
                        && expr.ty == Type::Boolean
                }
                _ => false,
            };
            if !valid {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "array every/some require pure typed item->boolean arrow and boolean result",
                );
            }
        }
        ExpressionKind::ArrayReduce {
            target,
            callback,
            initial,
        } => {
            visit_expression(report, target, declared);
            visit_expression(report, callback, declared);
            visit_expression(report, initial, declared);
            let valid = match (&target.ty, &callback.ty) {
                (
                    Type::Array { element },
                    Type::Function {
                        parameters,
                        returns,
                        is_async: false,
                    },
                ) => {
                    parameters.len() == 2
                        && parameters[0] == initial.ty
                        && parameters[1] == **element
                        && **returns == initial.ty
                        && expr.ty == initial.ty
                        && matches!(&callback.kind, ExpressionKind::Lambda { .. })
                }
                _ => false,
            };
            if !valid {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "array reduce needs explicit initial and pure typed accumulator/item arrow",
                );
            }
        }
        ExpressionKind::ArrayMap { target, callback }
        | ExpressionKind::ArrayFilter { target, callback } => {
            visit_expression(report, target, declared);
            visit_expression(report, callback, declared);
            let valid = match (&target.ty, &callback.ty, &expr.ty) {
                (
                    Type::Array { element },
                    Type::Function {
                        parameters,
                        returns,
                        is_async: false,
                    },
                    Type::Array { element: result },
                ) if parameters.len() == 1 && &parameters[0] == element.as_ref() => {
                    let pure = matches!(&callback.kind, ExpressionKind::Lambda { .. });
                    if matches!(&expr.kind, ExpressionKind::ArrayFilter { .. }) {
                        pure && returns.as_ref() == &Type::Boolean
                            && result.as_ref() == element.as_ref()
                    } else {
                        pure && returns.as_ref() == result.as_ref()
                    }
                }
                _ => false,
            };
            if !valid {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "dense array map/filter require exact one-parameter pure lambda and array shape",
                );
            }
        }
        ExpressionKind::ArraySlice { target, .. } => {
            visit_expression(report, target, declared);
            if !matches!(target.ty, Type::Array { .. }) || expr.ty != target.ty {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "array slice requires identical typed-array receiver/result",
                );
            }
        }
        ExpressionKind::ArrayConcat { target, value } => {
            visit_expression(report, target, declared);
            visit_expression(report, value, declared);
            if !matches!(target.ty, Type::Array { .. })
                || target.ty != value.ty
                || expr.ty != target.ty
            {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "array concat requires identical array operand and result types",
                );
            }
        }
        ExpressionKind::ArrayIncludes { target, value }
        | ExpressionKind::ArrayIndexOf { target, value } => {
            visit_expression(report, target, declared);
            visit_expression(report, value, declared);
            let correct_result = match &expr.kind {
                ExpressionKind::ArrayIncludes { .. } => expr.ty == Type::Boolean,
                _ => expr.ty == (Type::Float { bits: 64 }),
            };
            match &target.ty {
                Type::Array { element } if element.as_ref() == &value.ty && correct_result => {}
                _ => report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "array search requires a precisely typed primitive element and result",
                ),
            }
        }
        ExpressionKind::Conditional {
            condition,
            consequent,
            alternate,
        } => {
            visit_expression(report, condition, declared);
            visit_expression(report, consequent, declared);
            visit_expression(report, alternate, declared);
            if condition.ty != Type::Boolean
                || consequent.ty != alternate.ty
                || expr.ty != consequent.ty
            {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "conditional requires boolean test and exactly matching branch/result types",
                );
            }
        }
        ExpressionKind::Object { properties } => {
            let mut seen = BTreeSet::new();
            let shape = match &expr.ty {
                Type::Object { fields }
                    if !fields.is_empty()
                        && fields.len() == properties.len()
                        && fields.len() <= 16 =>
                {
                    Some(fields)
                }
                _ => None,
            };
            for (i, property) in properties.iter().enumerate() {
                visit_expression(report, &property.value, declared);
                let matches_shape = shape.and_then(|fields| fields.get(i)).is_some_and(|field| {
                    field.name == property.name && !field.optional && field.ty == property.value.ty
                });
                let safe_primitive = matches!(
                    (&property.value.ty, &property.value.kind),
                    (
                        Type::Float { bits: 64 }
                            | Type::Boolean
                            | Type::String {
                                encoding: super::StringEncoding::Utf16CodeUnits
                            },
                        ExpressionKind::Literal { .. }
                    )
                );
                if !matches_shape
                    || !safe_primitive
                    || property.name == "__proto__"
                    || !seen.insert(property.name.clone())
                {
                    report.issue(
                        ValidationKind::UnsupportedConstruct,
                        Some(file),
                        "native object tuple requires unique own primitive literal fields",
                    );
                }
            }
            if shape.is_none() {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "object literal shape must be a dense, bounded exact type",
                );
            }
        }
        ExpressionKind::Field { target, name } => {
            visit_expression(report, target, declared);
            match &target.ty {
                Type::Object { fields } => {
                    if !fields
                        .iter()
                        .any(|field| field.name == *name && !field.optional && field.ty == expr.ty)
                    {
                        report.issue(
                            ValidationKind::UnsupportedConstruct,
                            Some(file),
                            "object field projection disagrees with static shape",
                        );
                    }
                }
                Type::Array { .. }
                | Type::String {
                    encoding: super::StringEncoding::Utf16CodeUnits,
                } if name == "length" && expr.ty == (Type::Float { bits: 64 }) => {}
                _ => report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "unverified object property access in IR",
                ),
            }
        }
        ExpressionKind::Unary {
            operand: target, ..
        }
        | ExpressionKind::Await { value: target } => {
            visit_expression(report, target, declared);
        }
        ExpressionKind::Unsupported { construct, reason } => report.issue(
            ValidationKind::UnsupportedConstruct,
            Some(file),
            format!("{construct}: {reason}"),
        ),
        _ => {}
    }
}

fn visit_statement(report: &mut ValidationReport, stmt: &Statement, declared: &BTreeSet<String>) {
    let file = stmt.span.file.as_str();
    check_span(report, &stmt.span);
    check_effects(report, &stmt.effects, file);
    match &stmt.kind {
        StatementKind::Let { ty, value, .. } => {
            check_type(report, ty, file);
            if let Some(value) = value {
                visit_expression(report, value, declared);
            }
        }
        StatementKind::Assign { target, value } => {
            visit_expression(report, target, declared);
            visit_expression(report, value, declared);
        }
        StatementKind::ArraySpliceDelete { target, .. } => {
            visit_expression(report, target, declared);
            if !matches!(&target.kind, ExpressionKind::Reference { .. })
                || !matches!(&target.ty, Type::Array { .. })
            {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "array splice deletion needs an owned lexical typed array",
                );
            }
        }
        StatementKind::ArrayCopyWithin { target, .. } => {
            visit_expression(report, target, declared);
            if !matches!(&target.kind, ExpressionKind::Reference { .. })
                || !matches!(&target.ty, Type::Array { .. })
            {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "copyWithin requires local typed array receiver",
                );
            }
        }
        StatementKind::ArrayPushMany { target, values } => {
            visit_expression(report, target, declared);
            for value in values {
                visit_expression(report, value, declared);
            }
            let correct = match (&target.kind, &target.ty) {
                (ExpressionKind::Reference { .. }, Type::Array { element }) => {
                    (2..=8).contains(&values.len())
                        && values.iter().all(|value| &value.ty == element.as_ref())
                }
                _ => false,
            };
            if !correct {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "multi-push requires one lexical array and 2..=8 exact primitive values",
                );
            }
        }
        StatementKind::ArrayMutate {
            target,
            operation,
            argument,
        } => {
            visit_expression(report, target, declared);
            if let Some(value) = argument {
                visit_expression(report, value, declared);
            }
            let valid = match (&target.kind, &target.ty) {
                (ExpressionKind::Reference { .. }, Type::Array { element }) => match operation {
                    ArrayMutationOperator::Push
                    | ArrayMutationOperator::Unshift
                    | ArrayMutationOperator::Fill => {
                        argument.as_ref().is_some_and(|value| value.ty == **element)
                    }
                    ArrayMutationOperator::Pop
                    | ArrayMutationOperator::Reverse
                    | ArrayMutationOperator::Shift => argument.is_none(),
                },
                _ => false,
            };
            if !valid {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "array mutation requires a typed lexical array, exact argument arity and type",
                );
            }
        }
        StatementKind::If {
            condition,
            then_branch,
            else_branch,
        } => {
            visit_expression(report, condition, declared);
            for inner in then_branch.iter().chain(else_branch) {
                visit_statement(report, inner, declared);
            }
        }
        StatementKind::While { condition, body } => {
            visit_expression(report, condition, declared);
            for inner in body {
                visit_statement(report, inner, declared);
            }
        }
        StatementKind::DoWhile { body, condition } => {
            for inner in body {
                visit_statement(report, inner, declared);
            }
            visit_expression(report, condition, declared);
            if condition.ty != Type::Boolean {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "do-while condition must be statically boolean",
                );
            }
        }
        StatementKind::For {
            initializer,
            condition,
            step,
            body,
        } => {
            for inner in initializer.iter().chain(step.iter()) {
                visit_statement(report, inner, declared);
            }
            if let Some(condition) = condition {
                visit_expression(report, condition, declared);
            }
            for inner in body {
                visit_statement(report, inner, declared);
            }
        }
        StatementKind::ForOf {
            symbol,
            item_type,
            source,
            body,
        } => {
            if !declared.contains(&symbol.0) {
                report.issue(
                    ValidationKind::UnresolvedSymbol,
                    Some(file),
                    "for-of binding is not declared in universal IR",
                );
            }
            check_type(report, item_type, file);
            visit_expression(report, source, declared);
            if source.ty
                != (Type::Array {
                    element: Box::new(item_type.clone()),
                })
            {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(file),
                    "for-of requires exactly typed dense array source/item",
                );
            }
            for inner in body {
                visit_statement(report, inner, declared);
            }
        }
        StatementKind::Break | StatementKind::Continue => {
        }
        StatementKind::Return { value } => {
            if let Some(value) = value {
                visit_expression(report, value, declared);
            }
        }
        StatementKind::Throw { value } | StatementKind::Expression { value } => {
            visit_expression(report, value, declared);
        }
        StatementKind::Try {
            body,
            catch_body,
            finally_body,
            ..
        } => {
            for inner in body.iter().chain(catch_body).chain(finally_body) {
                visit_statement(report, inner, declared);
            }
        }
        StatementKind::Block { statements } => {
            for inner in statements {
                visit_statement(report, inner, declared);
            }
        }
        StatementKind::Unsupported { construct, reason } => report.issue(
            ValidationKind::UnsupportedConstruct,
            Some(file),
            format!("{construct}: {reason}"),
        ),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LoopTarget {
    None,
    While,
    ForOf,
    Other,
}

fn validate_loop_targets(
    report: &mut ValidationReport,
    body: &[Statement],
    loop_target: LoopTarget,
) {
    for statement in body {
        match &statement.kind {
            StatementKind::Break if loop_target == LoopTarget::None => report.issue(
                ValidationKind::UnsupportedConstruct,
                Some(&statement.span.file),
                "unbound break outside a lexical loop",
            ),
            StatementKind::Continue
                if !matches!(loop_target, LoopTarget::While | LoopTarget::ForOf) =>
            {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(&statement.span.file),
                    "unbound continue or unsupported for/do-while step semantics",
                );
            }
            StatementKind::While { body, .. } => {
                validate_loop_targets(report, body, LoopTarget::While);
            }
            StatementKind::ForOf { body, .. } => {
                validate_loop_targets(report, body, LoopTarget::ForOf);
            }
            StatementKind::For { body, .. } | StatementKind::DoWhile { body, .. } => {
                validate_loop_targets(report, body, LoopTarget::Other);
            }
            StatementKind::If {
                then_branch,
                else_branch,
                ..
            } => {
                validate_loop_targets(report, then_branch, loop_target);
                validate_loop_targets(report, else_branch, loop_target);
            }
            StatementKind::Block { statements } => {
                validate_loop_targets(report, statements, loop_target);
            }
            StatementKind::Try {
                body,
                catch_body,
                finally_body,
                ..
            } => {
                validate_loop_targets(report, body, loop_target);
                validate_loop_targets(report, catch_body, loop_target);
                validate_loop_targets(report, finally_body, loop_target);
            }
            _ => {}
        }
    }
}

#[must_use]
pub fn validate_project(project: &Project) -> ValidationReport {
    let mut report = ValidationReport {
        schema: VALIDATION_SCHEMA.to_owned(),
        diagnostics: Vec::new(),
        ready_for_lowering: false,
    };
    if project.schema != UNIVERSAL_IR_SCHEMA {
        report.issue(
            ValidationKind::InvalidSchema,
            None,
            format!("expected {}, got {}", UNIVERSAL_IR_SCHEMA, project.schema),
        );
    }
    if project.root.trim().is_empty() || project.modules.is_empty() {
        report.issue(
            ValidationKind::InvalidModule,
            None,
            "project root and modules must be nonempty",
        );
    }
    if project.coverage.classified != project.coverage.discovered
        || project.coverage.unsupported > project.coverage.classified
    {
        report.issue(
            ValidationKind::IncompleteCoverage,
            None,
            format!(
                "discovered={} classified={} unsupported={}",
                project.coverage.discovered,
                project.coverage.classified,
                project.coverage.unsupported
            ),
        );
    }
    if project.coverage.unsupported > 0 && project.blockers.is_empty() {
        report.issue(
            ValidationKind::IncompleteCoverage,
            None,
            "source inventory reports unsupported units but has no explicit blockers",
        );
    }
    let mut paths = BTreeSet::new();
    let mut declared = BTreeSet::new();
    for module in &project.modules {
        if module.path.trim().is_empty() || !paths.insert(module.path.clone()) {
            report.issue(
                ValidationKind::InvalidModule,
                Some(&module.path),
                "missing or duplicate module path",
            );
        }
        if module.language == SourceLanguage::Unknown
            || module.semantics.language != module.language
            || !module.semantics.is_classified()
        {
            report.issue(
                ValidationKind::UnknownSemantics,
                Some(&module.path),
                "language or its numeric/string/error semantics are not fully classified",
            );
        }
        check_effects(&mut report, &module.effects, &module.path);
        for function in &module.functions {
            check_span(&mut report, &function.span);
            declare(&mut report, &mut declared, &function.symbol, &module.path);
            for parameter in &function.parameters {
                declare(&mut report, &mut declared, &parameter.symbol, &module.path);
                check_span(&mut report, &parameter.span);
                check_type(&mut report, &parameter.ty, &module.path);
            }
            check_type(&mut report, &function.returns, &module.path);
            check_effects(&mut report, &function.effects, &module.path);
            if function.body.is_empty() {
                report.issue(
                    ValidationKind::UnsupportedConstruct,
                    Some(&module.path),
                    format!(
                        "function {} has no classified implementation",
                        function.name
                    ),
                );
            }
            for stmt in &function.body {
                collect_statement_definitions(&mut report, &mut declared, stmt);
            }
        }
        for stmt in &module.globals {
            collect_statement_definitions(&mut report, &mut declared, stmt);
        }
    }
    for module in &project.modules {
        for exported in &module.exports {
            if !declared.contains(&exported.0) {
                report.issue(
                    ValidationKind::UnresolvedSymbol,
                    Some(&module.path),
                    format!("unknown exported symbol: {}", exported.0),
                );
            }
        }
        for function in &module.functions {
            for stmt in &function.body {
                visit_statement(&mut report, stmt, &declared);
            }
            validate_loop_targets(&mut report, &function.body, LoopTarget::None);
        }
        for stmt in &module.globals {
            visit_statement(&mut report, stmt, &declared);
        }
        validate_loop_targets(&mut report, &module.globals, LoopTarget::None);
    }
    for entrypoint in &project.entrypoints {
        if !declared.contains(&entrypoint.0) {
            report.issue(
                ValidationKind::UnresolvedSymbol,
                None,
                format!("unknown project entrypoint: {}", entrypoint.0),
            );
        }
    }
    for blocker in &project.blockers {
        check_span(&mut report, &blocker.span);
        report.issue(
            ValidationKind::UnsupportedConstruct,
            Some(&blocker.span.file),
            format!("{}: {}", blocker.construct, blocker.reason),
        );
    }
    report.ready_for_lowering = report.diagnostics.is_empty();
    report
}

#[cfg(test)]
mod tests {
    use super::super::{
        BinaryOperator, EffectSummary, ErrorSemantics, Evidence, Literal, Module, NumberSemantics,
        Parameter, ProofStatus, SourceSemantics, StatementKind, StringEncoding, StringSemantics,
        UnitCoverage,
    };
    use super::*;

    fn span() -> SourceSpan {
        SourceSpan {
            file: "src/main.ts".into(),
            start: 0,
            end: 8,
            line: 1,
            column: 1,
        }
    }

    fn int_type() -> Type {
        Type::Integer {
            bits: 32,
            signed: true,
        }
    }

    fn literal(n: &str) -> Expression {
        Expression {
            span: span(),
            ty: int_type(),
            effects: EffectSummary::pure(),
            kind: ExpressionKind::Literal {
                value: Literal::Integer { decimal: n.into() },
            },
        }
    }

    fn sample() -> Project {
        let ret = Statement {
            span: span(),
            effects: EffectSummary::pure(),
            kind: StatementKind::Return {
                value: Some(literal("2")),
            },
        };
        let f = super::super::Function {
            symbol: SymbolId("src/main.ts::main".into()),
            name: "main".into(),
            span: span(),
            parameters: vec![],
            returns: int_type(),
            body: vec![ret],
            is_async: false,
            effects: EffectSummary::pure(),
        };
        Project {
            schema: UNIVERSAL_IR_SCHEMA.into(),
            root: ".".into(),
            coverage: UnitCoverage {
                discovered: 1,
                classified: 1,
                unsupported: 0,
            },
            modules: vec![Module {
                path: "src/main.ts".into(),
                language: SourceLanguage::TypeScript,
                semantics: SourceSemantics {
                    language: SourceLanguage::TypeScript,
                    numbers: NumberSemantics::JavaScriptF64,
                    strings: StringSemantics::Utf16CodeUnits,
                    errors: ErrorSemantics::Exceptions,
                },
                dependencies: vec![],
                exports: vec![f.symbol.clone()],
                functions: vec![f],
                globals: vec![],
                effects: EffectSummary::pure(),
            }],
            assets: vec![],
            entrypoints: vec![SymbolId("src/main.ts::main".into())],
            blockers: vec![],
            evidence: vec![Evidence {
                source_file: "src/main.ts".into(),
                source_fingerprint: "hash-from-source-loader".into(),
                rule_id: None,
                recording_ref: None,
                status: ProofStatus::NotChecked,
            }],
        }
    }

    #[test]
    fn valid_project_is_structurally_ready_not_behaviorally_verified() {
        let project = sample();
        let report = validate_project(&project);
        assert!(report.ready_for_lowering, "{:?}", report.diagnostics);
        assert!(report.diagnostics.is_empty());
        assert_eq!(project.evidence[0].status, ProofStatus::NotChecked);
        let json = serde_json::to_string(&project).expect("encode IR");
        let decoded: Project = serde_json::from_str(&json).expect("decode IR");
        assert_eq!(decoded, project);
        assert!(validate_project(&decoded).ready_for_lowering);
    }

    #[test]
    fn nested_branch_loop_call_exception_async_and_collections_roundtrip() {
        let mut project = sample();
        let arg = literal("1");
        let call = Expression {
            span: span(),
            ty: int_type(),
            effects: EffectSummary::pure(),
            kind: ExpressionKind::Call {
                callee: Box::new(Expression {
                    span: span(),
                    ty: Type::Function {
                        parameters: vec![int_type()],
                        returns: Box::new(int_type()),
                        is_async: false,
                    },
                    effects: EffectSummary::pure(),
                    kind: ExpressionKind::Reference {
                        symbol: SymbolId("src/main.ts::main".into()),
                    },
                }),
                arguments: vec![arg],
            },
        };
        let condition = Expression {
            span: span(),
            ty: Type::Boolean,
            effects: EffectSummary::pure(),
            kind: ExpressionKind::Binary {
                operator: BinaryOperator::GreaterThan,
                left: Box::new(literal("3")),
                right: Box::new(literal("2")),
            },
        };
        let let_stmt = Statement {
            span: span(),
            effects: EffectSummary::pure(),
            kind: StatementKind::Let {
                symbol: SymbolId("src/main.ts::local".into()),
                ty: Type::Array {
                    element: Box::new(int_type()),
                },
                value: None,
                mutable: true,
            },
        };
        let async_await = Statement {
            span: span(),
            effects: EffectSummary::pure(),
            kind: StatementKind::Expression {
                value: Expression {
                    span: span(),
                    ty: int_type(),
                    effects: EffectSummary::pure(),
                    kind: ExpressionKind::Await {
                        value: Box::new(call),
                    },
                },
            },
        };
        let try_stmt = Statement {
            span: span(),
            effects: EffectSummary::pure(),
            kind: StatementKind::Try {
                body: vec![Statement {
                    span: span(),
                    effects: EffectSummary::pure(),
                    kind: StatementKind::While {
                        condition: condition.clone(),
                        body: vec![async_await],
                    },
                }],
                catch_symbol: Some(SymbolId("src/main.ts::caught".into())),
                catch_body: vec![Statement {
                    span: span(),
                    effects: EffectSummary::pure(),
                    kind: StatementKind::Throw {
                        value: literal("404"),
                    },
                }],
                finally_body: vec![],
            },
        };
        project.modules[0].functions[0].is_async = true;
        project.modules[0].functions[0].body = vec![
            let_stmt,
            Statement {
                span: span(),
                effects: EffectSummary::pure(),
                kind: StatementKind::If {
                    condition,
                    then_branch: vec![try_stmt],
                    else_branch: vec![Statement {
                        span: span(),
                        effects: EffectSummary::pure(),
                        kind: StatementKind::Return {
                            value: Some(literal("9")),
                        },
                    }],
                },
            },
        ];
        let json = serde_json::to_string_pretty(&project).expect("encode nested AST");
        let roundtrip: Project = serde_json::from_str(&json).expect("decode nested AST");
        assert_eq!(roundtrip, project);
        let report = validate_project(&roundtrip);
        assert!(report.ready_for_lowering, "{:?}", report.diagnostics);
    }

    #[test]
    fn unknown_nodes_and_unresolved_symbols_cannot_silently_pass() {
        let mut project = sample();
        project.modules[0].functions[0].body.push(Statement {
            span: span(),
            effects: EffectSummary::unclassified(),
            kind: StatementKind::Expression {
                value: Expression {
                    span: span(),
                    ty: Type::Unknown {
                        reason: "dynamic".into(),
                    },
                    effects: EffectSummary::unclassified(),
                    kind: ExpressionKind::Reference {
                        symbol: SymbolId("missing".into()),
                    },
                },
            },
        });
        project.modules[0].globals.push(Statement {
            span: span(),
            effects: EffectSummary::pure(),
            kind: StatementKind::Unsupported {
                construct: "eval".into(),
                reason: "dynamic source execution".into(),
            },
        });
        let report = validate_project(&project);
        assert!(!report.ready_for_lowering);
        for expected in [
            ValidationKind::UnresolvedSymbol,
            ValidationKind::UnknownType,
            ValidationKind::IncompleteEffects,
            ValidationKind::UnsupportedConstruct,
        ] {
            assert!(
                report.diagnostics.iter().any(|d| d.kind == expected),
                "missing {expected:?}: {:?}",
                report.diagnostics
            );
        }
    }

    #[test]
    fn mismatched_source_coverage_and_duplicate_symbol_block() {
        let mut project = sample();
        project.coverage.discovered = 17;
        project.modules[0].functions[0].parameters.push(Parameter {
            symbol: SymbolId("src/main.ts::main".into()),
            name: "shadow".into(),
            span: span(),
            ty: int_type(),
        });
        let report = validate_project(&project);
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.kind == ValidationKind::IncompleteCoverage)
        );
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.kind == ValidationKind::DuplicateSymbol)
        );
    }

    #[test]
    fn float_bits_and_utf16_surrogates_are_not_lossy_json_numbers() {
        let cases = [
            Literal::F64Bits {
                bits: (-0.0_f64).to_bits(),
            },
            Literal::F64Bits {
                bits: f64::NAN.to_bits(),
            },
            Literal::Utf16 {
                units: vec![0xd800],
            },
            Literal::String {
                value: "😀".into(),
                encoding: StringEncoding::Utf16CodeUnits,
            },
        ];
        for literal in cases {
            let encoded = serde_json::to_string(&literal).expect("encode special literal");
            let decoded: Literal = serde_json::from_str(&encoded).expect("decode special literal");
            assert_eq!(decoded, literal);
        }
    }

    #[test]
    fn unknown_json_fields_do_not_get_ignored_by_project_models() {
        let base = serde_json::to_string(&sample()).expect("encode");
        let bad = base.replacen("{\"schema\"", "{\"unexpected_flag\":true,\"schema\"", 1);
        assert!(serde_json::from_str::<Project>(&bad).is_err());
    }

    #[test]
    fn deeply_nested_unknown_type_is_rejected() {
        let ty = Type::Object {
            fields: vec![super::super::Field {
                name: "nested".into(),
                optional: false,
                ty: Type::Map {
                    key: Box::new(Type::String {
                        encoding: StringEncoding::Utf8,
                    }),
                    value: Box::new(Type::Unknown {
                        reason: "inferred any".into(),
                    }),
                },
            }],
        };
        assert!(ty.contains_unknown());
    }

    #[test]
    fn invalid_source_spans_are_reported() {
        let mut project = sample();
        project.modules[0].functions[0].span.end = 0;
        project.modules[0].functions[0].span.start = 10;
        assert!(
            validate_project(&project)
                .diagnostics
                .iter()
                .any(|d| d.kind == ValidationKind::InvalidSpan)
        );
    }
}
