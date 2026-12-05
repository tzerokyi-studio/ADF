
use crate::js_utf16::{
    decode_no_substitution_template, decode_quoted_literal, decode_template_chunk,
};
use oxc_allocator::Allocator;
use oxc_ast::ast::{
    BindingPattern, Declaration, ExportDefaultDeclarationKind, Expression as AstExpr,
    Function as AstFunction, ImportDeclarationSpecifier, ImportOrExportKind, ModuleExportName,
    Statement as AstStmt, TSTypeAnnotation,
};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};
use rustify_core::SourceLanguage;
use rustify_core::ir::{
    ArrayMutationOperator, BinaryOperator, EffectSummary, ErrorSemantics, Evidence, Expression,
    ExpressionKind, Function, Literal, Module, NumberSemantics, NumericAggregate, NumericIntrinsic,
    NumericPredicate, Parameter, Project, ProofStatus, SourceSemantics, SourceSpan, Statement,
    StatementKind, StringEncoding, StringSemantics, SymbolId, Type, UNIVERSAL_IR_SCHEMA,
    UnaryOperator, UnitCoverage, Unsupported, validate_project,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub const STRUCTURED_SCHEMA: &str = "rustify/structured-ts@1";
pub const JS_INFERRED_SCHEMA: &str = "rustify/structured-js-inferred@1";

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct StructuredReport {
    pub schema: String,
    pub source: String,
    pub functions: Vec<Function>,
    pub blockers: Vec<Unsupported>,
    pub verified_against_original: bool,
}

impl StructuredReport {
    #[must_use]
    pub fn complete(&self) -> bool {
        !self.functions.is_empty() && self.blockers.is_empty()
    }

    #[must_use]
    pub fn as_universal_ir(&self) -> Project {
        let units = self.functions.len() + self.blockers.len();
        Project {
            schema: UNIVERSAL_IR_SCHEMA.into(),
            root: ".".into(),
            coverage: UnitCoverage {
                discovered: units,
                classified: units,
                unsupported: self.blockers.len(),
            },
            modules: vec![Module {
                path: self.source.clone(),
                language: SourceLanguage::from_path(Path::new(&self.source)),
                semantics: SourceSemantics {
                    language: SourceLanguage::from_path(Path::new(&self.source)),
                    numbers: NumberSemantics::JavaScriptF64,
                    strings: StringSemantics::Utf16CodeUnits,
                    errors: ErrorSemantics::Exceptions,
                },
                dependencies: vec![],
                exports: self.functions.iter().map(|f| f.symbol.clone()).collect(),
                functions: self.functions.clone(),
                globals: vec![],
                effects: EffectSummary::pure(),
            }],
            assets: vec![],
            entrypoints: vec![],
            blockers: self.blockers.clone(),
            evidence: vec![Evidence {
                source_file: self.source.clone(),
                source_fingerprint: "not-recorded".into(),
                rule_id: Some(
                    if self.schema == JS_INFERRED_SCHEMA {
                        "js.inferred-pure-no-arg@1"
                    } else {
                        "typed-ts-structured@1"
                    }
                    .into(),
                ),
                recording_ref: None,
                status: ProofStatus::Parsed,
            }],
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Signature {
    pub name: String,
    pub params: Vec<(String, Type)>,
    pub returns: Type,
    pub symbol: SymbolId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ResolvedImport {
    pub specifier: String,
    pub imported: String,
    pub local: String,
    pub target: SymbolId,
    pub parameters: Vec<Type>,
    pub returns: Type,
}

#[derive(Debug, Clone)]
struct Binding {
    symbol: SymbolId,
    ty: Type,
    mutable: bool,
    const_array_len: Option<usize>,
    fresh_mutable_array: bool,
    const_primitive_object: bool,
    const_noncapturing_lambda: bool,
}

fn span(path: &str, text: &str, raw: oxc_span::Span) -> SourceSpan {
    let start = usize::try_from(raw.start).unwrap_or(0).min(text.len());
    let line_start = text[..start].rfind('\n').map_or(0, |i| i + 1);
    SourceSpan {
        file: path.into(),
        start: raw.start,
        end: raw.end,
        line: u32::try_from(text[..start].bytes().filter(|b| *b == b'\n').count() + 1)
            .unwrap_or(u32::MAX),
        column: u32::try_from(start - line_start + 1).unwrap_or(u32::MAX),
    }
}

fn type_from_type_span(text: &str, s: oxc_span::Span) -> Result<Type, String> {
    let raw = text
        .get(s.start as usize..s.end as usize)
        .ok_or("invalid type annotation span")?
        .trim();
    if raw.contains('|') {
        let variants = raw.split('|').map(str::trim).collect::<Vec<_>>();
        if variants.len() != 2 || variants.iter().filter(|value| **value == "null").count() != 1 {
            return Err("nullable annotation must be a single primitive T | null union".into());
        }
        let other = variants
            .into_iter()
            .find(|value| *value != "null")
            .ok_or("nullable annotation is missing the primitive member")?;
        let inner = match other {
            "number" => Type::Float { bits: 64 },
            "boolean" => Type::Boolean,
            "string" => Type::String {
                encoding: StringEncoding::Utf16CodeUnits,
            },
            _ => {
                return Err(
                    "nullable arrays/objects/undefined/unions need identity semantics".into(),
                );
            }
        };
        return Ok(Type::Nullable {
            value: Box::new(inner),
        });
    }
    match raw {
        "number" => Ok(Type::Float { bits: 64 }),
        "boolean" => Ok(Type::Boolean),
        "string" => Ok(Type::String {
            encoding: StringEncoding::Utf16CodeUnits,
        }),
        "number[]" => Ok(Type::Array {
            element: Box::new(Type::Float { bits: 64 }),
        }),
        "boolean[]" => Ok(Type::Array {
            element: Box::new(Type::Boolean),
        }),
        "string[]" => Ok(Type::Array {
            element: Box::new(Type::String {
                encoding: StringEncoding::Utf16CodeUnits,
            }),
        }),
        _ => Err(format!(
            "unsupported type {raw:?}; no any/union/generic/dynamic fallback"
        )),
    }
}

fn type_from_annotation(text: &str, ann: &TSTypeAnnotation<'_>) -> Result<Type, String> {
    type_from_type_span(text, ann.type_annotation.span())
}

fn bounded_string_position(argument: &AstExpr<'_>, operation: &str) -> Result<usize, String> {
    let AstExpr::NumericLiteral(number) = argument else {
        return Err(format!("{operation} position requires an integer literal"));
    };
    let n = number.value;
    if !n.is_finite()
        || n < 0.0
        || n.fract() != 0.0
        || n > 9_007_199_254_740_991.0
        || n >= usize::MAX as f64
    {
        return Err(format!(
            "{operation} position must be a safe nonnegative integer"
        ));
    }
    Ok(n as usize)
}

fn safe_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !matches!(
            name,
            "as" | "break"
                | "const"
                | "continue"
                | "crate"
                | "else"
                | "enum"
                | "extern"
                | "false"
                | "fn"
                | "for"
                | "if"
                | "impl"
                | "in"
                | "let"
                | "loop"
                | "match"
                | "mod"
                | "move"
                | "mut"
                | "pub"
                | "ref"
                | "return"
                | "self"
                | "Self"
                | "static"
                | "struct"
                | "super"
                | "trait"
                | "true"
                | "type"
                | "unsafe"
                | "use"
                | "where"
                | "while"
                | "async"
                | "await"
                | "dyn"
                | "try"
                | "union"
                | "gen"
                | "yield"
        )
}

fn typed_signature(
    path: &str,
    function: &AstFunction<'_>,
    text: &str,
) -> Result<Signature, String> {
    let name = function
        .id
        .as_ref()
        .ok_or("anonymous exported function unsupported")?
        .name
        .as_str();
    if !safe_identifier(name)
        || function.r#async
        || function.generator
        || function.type_parameters.is_some()
        || function.params.rest.is_some()
    {
        return Err("unsupported function name/async/generator/generic/rest parameter".into());
    }
    let returns = type_from_annotation(
        text,
        function
            .return_type
            .as_ref()
            .ok_or("explicit return type is required")?,
    )?;
    let mut params = Vec::new();
    let mut seen = BTreeSet::new();
    for param in &function.params.items {
        if param.optional || param.initializer.is_some() {
            return Err("optional/default parameter semantics require a separate adapter".into());
        }
        let BindingPattern::BindingIdentifier(id) = &param.pattern else {
            return Err("destructured parameter semantics unsupported".into());
        };
        let name = id.name.as_str();
        if !safe_identifier(name) || !seen.insert(name) {
            return Err(format!("invalid or duplicate parameter name {name}"));
        }
        let ty = type_from_annotation(
            text,
            param
                .type_annotation
                .as_ref()
                .ok_or("explicit parameter type required")?,
        )?;
        params.push((name.to_owned(), ty));
    }
    Ok(Signature {
        name: name.to_owned(),
        params,
        returns,
        symbol: SymbolId(format!("{path}::{name}::function")),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LoopMode {
    None,
    While,
    DoWhile,
    For,
    ForOf,
}

struct Lowerer<'a> {
    path: &'a str,
    text: &'a str,
    signatures: &'a BTreeMap<String, Signature>,
    function: &'a str,
}

impl Lowerer<'_> {
    fn node(&self, expr: &AstExpr<'_>, ty: Type, kind: ExpressionKind) -> Expression {
        Expression {
            span: span(self.path, self.text, expr.span()),
            ty,
            effects: EffectSummary::pure(),
            kind,
        }
    }

    fn expression(
        &self,
        expr: &AstExpr<'_>,
        bindings: &BTreeMap<String, Binding>,
    ) -> Result<Expression, String> {
        match expr {
            AstExpr::Identifier(id) => {
                let binding = bindings
                    .get(id.name.as_str())
                    .ok_or_else(|| format!("unresolved symbol/global: {}", id.name))?;
                Ok(self.node(
                    expr,
                    binding.ty.clone(),
                    ExpressionKind::Reference {
                        symbol: binding.symbol.clone(),
                    },
                ))
            }
            AstExpr::NumericLiteral(number) if number.value.is_finite() => Ok(self.node(
                expr,
                Type::Float { bits: 64 },
                ExpressionKind::Literal {
                    value: Literal::F64Bits {
                        bits: number.value.to_bits(),
                    },
                },
            )),
            AstExpr::BooleanLiteral(value) => Ok(self.node(
                expr,
                Type::Boolean,
                ExpressionKind::Literal {
                    value: Literal::Boolean { value: value.value },
                },
            )),
            AstExpr::StringLiteral(string) => {
                let raw = self
                    .text
                    .get(string.span.start as usize..string.span.end as usize)
                    .ok_or("invalid JS string source span")?;
                let units = decode_quoted_literal(raw)?;
                Ok(self.node(
                    expr,
                    Type::String {
                        encoding: StringEncoding::Utf16CodeUnits,
                    },
                    ExpressionKind::Literal {
                        value: Literal::Utf16 { units },
                    },
                ))
            }
            AstExpr::TemplateLiteral(template) => {
                let count = template.expressions.len();
                if count > 8 || template.quasis.len() != count + 1 {
                    return Err("template expression count/shape unsupported".into());
                }
                if template
                    .quasis
                    .iter()
                    .any(|part| part.value.cooked.is_none())
                {
                    return Err("invalid untagged template escape is blocked".into());
                }
                let string_type = Type::String {
                    encoding: StringEncoding::Utf16CodeUnits,
                };
                if count == 0 {
                    let raw = self
                        .text
                        .get(template.span.start as usize..template.span.end as usize)
                        .ok_or("invalid template source span")?;
                    let units = decode_no_substitution_template(raw)?;
                    return Ok(self.node(
                        expr,
                        string_type,
                        ExpressionKind::Literal {
                            value: Literal::Utf16 { units },
                        },
                    ));
                }

                let mut assembled = self.node(
                    expr,
                    string_type.clone(),
                    ExpressionKind::Literal {
                        value: Literal::Utf16 { units: Vec::new() },
                    },
                );
                for (index, part) in template.quasis.iter().enumerate() {
                    let units = decode_template_chunk(part.value.raw.as_str())?;
                    if !units.is_empty() {
                        let literal = self.node(
                            expr,
                            string_type.clone(),
                            ExpressionKind::Literal {
                                value: Literal::Utf16 { units },
                            },
                        );
                        assembled = self.node(
                            expr,
                            string_type.clone(),
                            ExpressionKind::Binary {
                                operator: BinaryOperator::Add,
                                left: Box::new(assembled),
                                right: Box::new(literal),
                            },
                        );
                    }
                    if let Some(substitution) = template.expressions.get(index) {
                        let value = self.expression(substitution, bindings)?;
                        if value.ty != string_type {
                            return Err(
                                "template interpolation requires proven UTF-16 string, no JS coercion"
                                    .into(),
                            );
                        }
                        assembled = self.node(
                            expr,
                            string_type.clone(),
                            ExpressionKind::Binary {
                                operator: BinaryOperator::Add,
                                left: Box::new(assembled),
                                right: Box::new(value),
                            },
                        );
                    }
                }
                Ok(assembled)
            }
            AstExpr::TSAsExpression(assertion) => {
                let value = self.expression(&assertion.expression, bindings)?;
                let asserted = type_from_type_span(self.text, assertion.type_annotation.span())?;
                if value.ty != asserted {
                    return Err("TS as assertion changes the inferred runtime type; blocked".into());
                }
                Ok(self.node(expr, asserted, value.kind))
            }
            AstExpr::TSSatisfiesExpression(assertion) => {
                let value = self.expression(&assertion.expression, bindings)?;
                let checked = type_from_type_span(self.text, assertion.type_annotation.span())?;
                if value.ty != checked {
                    return Err("TS satisfies target differs from inferred type; blocked".into());
                }
                Ok(self.node(expr, checked, value.kind))
            }
            AstExpr::TSNonNullExpression(assertion) => {
                let value = self.expression(&assertion.expression, bindings)?;
                Ok(self.node(expr, value.ty, value.kind))
            }
            AstExpr::ParenthesizedExpression(group) => self.expression(&group.expression, bindings),
            AstExpr::UnaryExpression(unary) => {
                if format!("{:?}", unary.operator) == "Typeof" {
                    let string = Type::String {
                        encoding: StringEncoding::Utf16CodeUnits,
                    };
                    let constant = match &unary.argument {
                        AstExpr::NullLiteral(_) => Some("object"),
                        AstExpr::Identifier(id)
                            if id.name.as_str() == "undefined"
                                && !bindings.contains_key("undefined")
                                && !self.signatures.contains_key("undefined") =>
                        {
                            Some("undefined")
                        }
                        _ => None,
                    };
                    if let Some(text) = constant {
                        return Ok(self.node(
                            expr,
                            string,
                            ExpressionKind::Literal {
                                value: Literal::Utf16 {
                                    units: text.encode_utf16().collect(),
                                },
                            },
                        ));
                    }
                    let operand = self.expression(&unary.argument, bindings)?;
                    let supported = matches!(
                        &operand.ty,
                        Type::Float { bits: 64 }
                            | Type::Boolean
                            | Type::String {
                                encoding: StringEncoding::Utf16CodeUnits
                            }
                            | Type::Array { .. }
                            | Type::Object { .. }
                    ) || matches!(
                        &operand.ty,
                        Type::Nullable { value } if matches!(
                            value.as_ref(),
                            Type::Float { bits: 64 }
                                | Type::Boolean
                                | Type::String {
                                    encoding: StringEncoding::Utf16CodeUnits
                                }
                        )
                    );
                    if !supported {
                        return Err("typeof dynamic/function/unknown operand is unsupported".into());
                    }
                    return Ok(self.node(
                        expr,
                        string,
                        ExpressionKind::TypeOf {
                            value: Box::new(operand),
                        },
                    ));
                }
                let operand = self.expression(&unary.argument, bindings)?;
                let (operator, ty) = match format!("{:?}", unary.operator).as_str() {
                    "UnaryNegation" if operand.ty == (Type::Float { bits: 64 }) => {
                        (UnaryOperator::Negate, Type::Float { bits: 64 })
                    }
                    "UnaryPlus" if operand.ty == (Type::Float { bits: 64 }) => {
                        (UnaryOperator::Plus, Type::Float { bits: 64 })
                    }
                    "LogicalNot" if operand.ty == Type::Boolean => {
                        (UnaryOperator::LogicalNot, Type::Boolean)
                    }
                    _ => {
                        return Err(
                            "unary +/- requires number; logical ! requires explicit boolean".into(),
                        );
                    }
                };
                Ok(self.node(
                    expr,
                    ty,
                    ExpressionKind::Unary {
                        operator,
                        operand: Box::new(operand),
                    },
                ))
            }
            AstExpr::BinaryExpression(binary) => {
                let left = self.expression(&binary.left, bindings)?;
                let right = self.expression(&binary.right, bindings)?;
                if left.ty != right.ty {
                    return Err("implicit JS coercion would change types; blocked".into());
                }
                let operation = format!("{:?}", binary.operator);
                let is_number = left.ty == (Type::Float { bits: 64 });
                let is_string = matches!(
                    left.ty,
                    Type::String {
                        encoding: StringEncoding::Utf16CodeUnits
                    }
                );
                let (operator, ty) = match operation.as_str() {
                    "Addition" if is_number || is_string => (BinaryOperator::Add, left.ty.clone()),
                    "Subtraction" if is_number => (BinaryOperator::Subtract, left.ty.clone()),
                    "Multiplication" if is_number => (BinaryOperator::Multiply, left.ty.clone()),
                    "Division" if is_number => (BinaryOperator::Divide, left.ty.clone()),
                    "Remainder" if is_number => (BinaryOperator::Modulo, left.ty.clone()),
                    "GreaterThan" if is_number => (BinaryOperator::GreaterThan, Type::Boolean),
                    "LessThan" if is_number => (BinaryOperator::LessThan, Type::Boolean),
                    "GreaterEqualThan" if is_number => {
                        (BinaryOperator::GreaterOrEqual, Type::Boolean)
                    }
                    "LessEqualThan" if is_number => (BinaryOperator::LessOrEqual, Type::Boolean),
                    "StrictEquality" if is_number || is_string || left.ty == Type::Boolean => {
                        (BinaryOperator::StrictEqual, Type::Boolean)
                    }
                    "Equality" if is_number || is_string || left.ty == Type::Boolean => {
                        (BinaryOperator::Equal, Type::Boolean)
                    }
                    "Inequality" if is_number || is_string || left.ty == Type::Boolean => {
                        (BinaryOperator::NotEqual, Type::Boolean)
                    }
                    "StrictInequality" if is_number || is_string || left.ty == Type::Boolean => {
                        (BinaryOperator::NotEqual, Type::Boolean)
                    }
                    _ => {
                        return Err(format!(
                            "unsupported operator {operation} for {:?}",
                            left.ty
                        ));
                    }
                };
                Ok(self.node(
                    expr,
                    ty,
                    ExpressionKind::Binary {
                        operator,
                        left: Box::new(left),
                        right: Box::new(right),
                    },
                ))
            }
            AstExpr::ComputedMemberExpression(member) if !member.optional => {
                let AstExpr::Identifier(id) = &member.object else {
                    return Err("array indexing requires a local immutable literal array".into());
                };
                let binding = bindings
                    .get(id.name.as_str())
                    .ok_or("indexed array must be a known local binding")?;
                let len = binding
                    .const_array_len
                    .ok_or("array indexing needs a const array literal with proven fixed length")?;
                let AstExpr::NumericLiteral(index) = &member.expression else {
                    return Err("dynamic array index may yield undefined and is blocked".into());
                };
                let n = index.value;
                if !n.is_finite() || n < 0.0 || n.fract() != 0.0 || n >= len as f64 {
                    return Err("numeric array index is out of proven source bounds".into());
                }
                let Type::Array { element } = &binding.ty else {
                    return Err("indexed value is not a typed array".into());
                };
                let target = self.expression(&member.object, bindings)?;
                let index = self.expression(&member.expression, bindings)?;
                Ok(self.node(
                    expr,
                    element.as_ref().clone(),
                    ExpressionKind::Index {
                        target: Box::new(target),
                        index: Box::new(index),
                    },
                ))
            }
            AstExpr::StaticMemberExpression(member)
                if !member.optional && member.property.name.as_str() == "length" =>
            {
                let target = self.expression(&member.object, bindings)?;
                let supported = matches!(
                    &target.ty,
                    Type::String {
                        encoding: StringEncoding::Utf16CodeUnits
                    } | Type::Array { .. }
                );
                if !supported {
                    if let AstExpr::Identifier(id) = &member.object {
                        if bindings
                            .get(id.name.as_str())
                            .is_some_and(|b| b.const_primitive_object)
                        {
                            if let Type::Object { fields } = &target.ty {
                                if let Some(field) = fields.iter().find(|f| f.name == "length") {
                                    return Ok(self.node(
                                        expr,
                                        field.ty.clone(),
                                        ExpressionKind::Field {
                                            target: Box::new(target),
                                            name: "length".into(),
                                        },
                                    ));
                                }
                            }
                        }
                    }
                    return Err(
                        ".length requires a string, array or proven object own field".into(),
                    );
                }
                Ok(self.node(
                    expr,
                    Type::Float { bits: 64 },
                    ExpressionKind::Field {
                        target: Box::new(target),
                        name: "length".into(),
                    },
                ))
            }
            AstExpr::StaticMemberExpression(member) if !member.optional => {
                if let AstExpr::Identifier(id) = &member.object {
                    if let Some(binding) = bindings.get(id.name.as_str()) {
                        if binding.const_primitive_object {
                            let Type::Object { fields } = &binding.ty else {
                                return Err("invalid object provenance/type combination".into());
                            };
                            let name = member.property.name.as_str();
                            let field = fields
                                .iter()
                                .find(|field| field.name == name)
                                .ok_or("unknown own field on primitive object")?;
                            let target = self.expression(&member.object, bindings)?;
                            return Ok(self.node(
                                expr,
                                field.ty.clone(),
                                ExpressionKind::Field {
                                    target: Box::new(target),
                                    name: name.to_owned(),
                                },
                            ));
                        }
                    }
                }
                let object = match &member.object {
                    AstExpr::ObjectExpression(object) => Some(object.as_ref()),
                    AstExpr::ParenthesizedExpression(group) => {
                        if let AstExpr::ObjectExpression(object) = &group.expression {
                            Some(object.as_ref())
                        } else {
                            None
                        }
                    }
                    _ => None,
                }
                .ok_or("static property access requires a proven literal object")?;
                let mut seen = BTreeSet::new();
                let mut selected = None;
                for property in &object.properties {
                    let oxc_ast::ast::ObjectPropertyKind::ObjectProperty(property) = property
                    else {
                        return Err("object spread cannot be elided as a static projection".into());
                    };
                    if property.computed
                        || property.method
                        || property.shorthand
                        || !matches!(property.kind, oxc_ast::ast::PropertyKind::Init)
                    {
                        return Err("computed/getter/setter/method object property blocked".into());
                    }
                    let name =
                        match &property.key {
                            oxc_ast::ast::PropertyKey::StaticIdentifier(id) => id.name.as_str(),
                            oxc_ast::ast::PropertyKey::StringLiteral(string) => string
                                .value
                                .as_str()
                                .ok_or("object property literal is not valid UTF-8 text")?,
                            _ => return Err("object property key must be static text".into()),
                        };
                    if name == "__proto__" || !seen.insert(name.to_owned()) {
                        return Err(
                            "prototype/duplicate object property requires JS object semantics"
                                .into(),
                        );
                    }
                    if !matches!(
                        &property.value,
                        AstExpr::NumericLiteral(_)
                            | AstExpr::StringLiteral(_)
                            | AstExpr::BooleanLiteral(_)
                    ) {
                        return Err(
                            "literal object projection requires every value to be primitive literal"
                                .into(),
                        );
                    }
                    let value = self.expression(&property.value, bindings)?;
                    if name == member.property.name.as_str() {
                        selected = Some(value);
                    }
                }
                let value = selected.ok_or("object literal does not define selected own field")?;
                Ok(self.node(expr, value.ty, value.kind))
            }
            AstExpr::ObjectExpression(object) => {
                if object.properties.is_empty() || object.properties.len() > 16 {
                    return Err("primitive object requires 1..=16 known fields".into());
                }
                let mut seen = BTreeSet::new();
                let mut fields = Vec::new();
                let mut properties = Vec::new();
                for member in &object.properties {
                    let oxc_ast::ast::ObjectPropertyKind::ObjectProperty(property) = member else {
                        return Err("object spread cannot be represented as a native tuple".into());
                    };
                    if property.computed
                        || property.method
                        || property.shorthand
                        || !matches!(property.kind, oxc_ast::ast::PropertyKind::Init)
                    {
                        return Err("object method/getter/setter/computed key blocked".into());
                    }
                    let name = match &property.key {
                        oxc_ast::ast::PropertyKey::StaticIdentifier(id) => id.name.as_str(),
                        oxc_ast::ast::PropertyKey::StringLiteral(key) => key
                            .value
                            .as_str()
                            .ok_or("non-Unicode object property key cannot be represented")?,
                        _ => return Err("object key must be static text".into()),
                    };
                    if name == "__proto__" || !seen.insert(name.to_owned()) {
                        return Err("object duplicate or prototype setter is blocked".into());
                    }
                    if !matches!(
                        &property.value,
                        AstExpr::NumericLiteral(_)
                            | AstExpr::BooleanLiteral(_)
                            | AstExpr::StringLiteral(_)
                    ) {
                        return Err("only literal primitive object values are proven pure".into());
                    }
                    let value = self.expression(&property.value, bindings)?;
                    if !matches!(
                        &value.ty,
                        Type::Float { bits: 64 }
                            | Type::Boolean
                            | Type::String {
                                encoding: StringEncoding::Utf16CodeUnits
                            }
                    ) {
                        return Err("object field requires primitive type".into());
                    }
                    fields.push(rustify_core::ir::Field {
                        name: name.to_owned(),
                        ty: value.ty.clone(),
                        optional: false,
                    });
                    properties.push(rustify_core::ir::ObjectProperty {
                        name: name.to_owned(),
                        value,
                    });
                }
                Ok(self.node(
                    expr,
                    Type::Object { fields },
                    ExpressionKind::Object { properties },
                ))
            }
            AstExpr::ArrowFunctionExpression(arrow) => {
                if arrow.r#async
                    || arrow.type_parameters.is_some()
                    || arrow.params.rest.is_some()
                    || arrow.params.items.len() > 4
                {
                    return Err(
                        "async/generic/rest or large arrow lambda requires a runtime".into(),
                    );
                }
                let return_type = type_from_annotation(
                    self.text,
                    arrow
                        .return_type
                        .as_ref()
                        .ok_or("nonstrict arrow return type cannot be inferred safely")?,
                )?;
                if !matches!(
                    &return_type,
                    Type::Float { bits: 64 }
                        | Type::Boolean
                        | Type::String {
                            encoding: StringEncoding::Utf16CodeUnits,
                        }
                ) {
                    return Err("lambda result requires an explicit primitive type".into());
                }
                let mut params = Vec::new();
                let mut lambda_bindings = BTreeMap::new();
                for (index, param) in arrow.params.items.iter().enumerate() {
                    if param.optional || param.initializer.is_some() {
                        return Err("arrow parameter optional/default coercion is blocked".into());
                    }
                    let BindingPattern::BindingIdentifier(id) = &param.pattern else {
                        return Err("arrow destructuring requires a separate lowering rule".into());
                    };
                    let name = id.name.as_str();
                    if !safe_identifier(name) || lambda_bindings.contains_key(name) {
                        return Err("invalid or duplicate arrow parameter name".into());
                    }
                    let ty = type_from_annotation(
                        self.text,
                        param
                            .type_annotation
                            .as_ref()
                            .ok_or("explicit arrow parameter type required")?,
                    )?;
                    if !matches!(
                        &ty,
                        Type::Float { bits: 64 }
                            | Type::Boolean
                            | Type::String {
                                encoding: StringEncoding::Utf16CodeUnits,
                            }
                    ) {
                        return Err("arrow parameter must be an exact primitive".into());
                    }
                    let symbol = SymbolId(format!(
                        "{}::{}::lambda_{}::{index}::{name}",
                        self.path, self.function, arrow.span.start
                    ));
                    lambda_bindings.insert(
                        name.to_owned(),
                        Binding {
                            symbol: symbol.clone(),
                            ty: ty.clone(),
                            mutable: false,
                            const_array_len: None,
                            fresh_mutable_array: false,
                            const_primitive_object: false,
                            const_noncapturing_lambda: false,
                        },
                    );
                    params.push(Parameter {
                        symbol,
                        name: name.to_owned(),
                        span: span(self.path, self.text, param.span),
                        ty,
                    });
                }
                let source = if let Some(expression) = arrow.get_expression() {
                    expression
                } else {
                    let body = arrow
                        .get_function_body()
                        .ok_or("arrow body has unknown expression/statement shape")?;
                    if !body.directives.is_empty() || body.statements.len() != 1 {
                        return Err("arrow block must have one direct return statement".into());
                    }
                    let AstStmt::ReturnStatement(ret) = &body.statements[0] else {
                        return Err("arrow block without direct return is not pure".into());
                    };
                    ret.argument.as_ref().ok_or("arrow return needs a value")?
                };
                let result =
                    self.expression_expected(source, &lambda_bindings, Some(&return_type))?;
                if result.ty != return_type {
                    return Err("arrow result differs from its declared primitive type".into());
                }
                Ok(self.node(
                    expr,
                    Type::Function {
                        parameters: params.iter().map(|p| p.ty.clone()).collect(),
                        returns: Box::new(return_type),
                        is_async: false,
                    },
                    ExpressionKind::Lambda {
                        parameters: params,
                        value: Box::new(result),
                    },
                ))
            }
            AstExpr::ConditionalExpression(conditional) => {
                let condition = self.expression(&conditional.test, bindings)?;
                if condition.ty != Type::Boolean {
                    return Err(
                        "conditional test requires static boolean; JS truthiness blocked".into(),
                    );
                }
                let consequent = self.expression(&conditional.consequent, bindings)?;
                let alternate = self.expression(&conditional.alternate, bindings)?;
                if consequent.ty != alternate.ty {
                    return Err(
                        "conditional branch types differ; no implicit JS union/coercion".into(),
                    );
                }
                let ty = consequent.ty.clone();
                Ok(self.node(
                    expr,
                    ty,
                    ExpressionKind::Conditional {
                        condition: Box::new(condition),
                        consequent: Box::new(consequent),
                        alternate: Box::new(alternate),
                    },
                ))
            }
            AstExpr::LogicalExpression(logical) => {
                let operation = format!("{:?}", logical.operator);
                let left = self.expression(&logical.left, bindings)?;
                if operation == "Coalesce" {
                    let Type::Nullable { value: inner } = &left.ty else {
                        return Err("nullish coalescing requires exact T|null source".into());
                    };
                    let right = self.expression(&logical.right, bindings)?;
                    if right.ty != **inner {
                        return Err(
                            "nullish fallback must have the exact primitive member type".into()
                        );
                    }
                    return Ok(self.node(
                        expr,
                        right.ty.clone(),
                        ExpressionKind::Binary {
                            operator: BinaryOperator::NullCoalesce,
                            left: Box::new(left),
                            right: Box::new(right),
                        },
                    ));
                }
                let right = self.expression(&logical.right, bindings)?;
                if left.ty != Type::Boolean || right.ty != Type::Boolean {
                    return Err(
                        "&&/|| require statically boolean operands; JS truthiness blocked".into(),
                    );
                }
                let operator = match operation.as_str() {
                    "And" => BinaryOperator::And,
                    "Or" => BinaryOperator::Or,
                    _ => return Err("unproven JavaScript logical operator".into()),
                };
                Ok(self.node(
                    expr,
                    Type::Boolean,
                    ExpressionKind::Binary {
                        operator,
                        left: Box::new(left),
                        right: Box::new(right),
                    },
                ))
            }
            AstExpr::ArrayExpression(array) => {
                if array.elements.iter().any(|item| {
                    matches!(item, oxc_ast::ast::ArrayExpressionElement::SpreadElement(_))
                }) {
                    let mut segments: Vec<Expression> = Vec::new();
                    let mut pending: Vec<Expression> = Vec::new();
                    let mut element_type: Option<Type> = None;
                    for item in &array.elements {
                        if let oxc_ast::ast::ArrayExpressionElement::SpreadElement(spread) = item {
                            let AstExpr::Identifier(id) = &spread.argument else {
                                return Err("array spread needs a local const literal array".into());
                            };
                            let binding = bindings
                                .get(id.name.as_str())
                                .ok_or("array spread symbol is unresolved")?;
                            let Type::Array { element } = &binding.ty else {
                                return Err("spread value must be a typed array".into());
                            };
                            if binding.mutable || binding.const_array_len.is_none() {
                                return Err(
                                    "spread requires immutable dense local array literal".into()
                                );
                            }
                            let expected = element.as_ref();
                            if element_type.as_ref().is_some_and(|ty| ty != expected) {
                                return Err("array spread changes element type; blocked".into());
                            }
                            element_type.get_or_insert_with(|| expected.clone());
                            if !pending.is_empty() {
                                segments.push(self.node(
                                    expr,
                                    Type::Array {
                                        element: Box::new(expected.clone()),
                                    },
                                    ExpressionKind::Array {
                                        elements: std::mem::take(&mut pending),
                                    },
                                ));
                            }
                            segments.push(self.expression(&spread.argument, bindings)?);
                        } else {
                            let source = item
                                .as_expression()
                                .ok_or("array hole/dynamic iterable is unsupported")?;
                            let value = self.expression(source, bindings)?;
                            if element_type.as_ref().is_some_and(|ty| ty != &value.ty) {
                                return Err("mixed spread/literal array element types".into());
                            }
                            element_type.get_or_insert_with(|| value.ty.clone());
                            pending.push(value);
                        }
                    }
                    let element_type =
                        element_type.ok_or("spread requires known array element type")?;
                    let array_type = Type::Array {
                        element: Box::new(element_type),
                    };
                    if !pending.is_empty() {
                        segments.push(self.node(
                            expr,
                            array_type.clone(),
                            ExpressionKind::Array { elements: pending },
                        ));
                    }
                    let mut iter = segments.into_iter();
                    let mut joined = iter.next().ok_or("empty spread array has unknown type")?;
                    for segment in iter {
                        joined = self.node(
                            expr,
                            array_type.clone(),
                            ExpressionKind::ArrayConcat {
                                target: Box::new(joined),
                                value: Box::new(segment),
                            },
                        );
                    }
                    return Ok(joined);
                }
                let mut values = Vec::new();
                for element in &array.elements {
                    let value = element
                        .as_expression()
                        .ok_or("array spreads/holes/iterators require semantic lowering")?;
                    values.push(self.expression(value, bindings)?);
                }
                let first = values.first().ok_or(
                    "empty array needs explicit expected-type elaboration; not yet supported",
                )?;
                let element = first.ty.clone();
                if values.iter().any(|value| value.ty != element) {
                    return Err("mixed array element types/JS coercion unsupported".into());
                }
                Ok(self.node(
                    expr,
                    Type::Array {
                        element: Box::new(element),
                    },
                    ExpressionKind::Array { elements: values },
                ))
            }
            AstExpr::CallExpression(call) => {
                if call.optional || call.type_arguments.is_some() {
                    return Err("optional/generic function calls unsupported".into());
                }
                if let AstExpr::Identifier(id) = &call.callee {
                    if let Some(binding) = bindings.get(id.name.as_str()) {
                        if binding.const_noncapturing_lambda {
                            let Type::Function {
                                parameters,
                                returns,
                                is_async: false,
                            } = &binding.ty
                            else {
                                return Err(
                                    "proven lambda binding lost its exact function type".into()
                                );
                            };
                            if call.arguments.len() != parameters.len() {
                                return Err("lambda call argument arity mismatch".into());
                            }
                            let mut arguments = Vec::new();
                            for (argument, parameter_type) in
                                call.arguments.iter().zip(parameters.iter())
                            {
                                let source = argument
                                    .as_expression()
                                    .ok_or("lambda call spread argument is unsupported")?;
                                let value = self.expression(source, bindings)?;
                                if &value.ty != parameter_type {
                                    return Err("lambda call requires exact argument types".into());
                                }
                                arguments.push(value);
                            }
                            let callee = self.expression(&call.callee, bindings)?;
                            return Ok(self.node(
                                expr,
                                returns.as_ref().clone(),
                                ExpressionKind::Call {
                                    callee: Box::new(callee),
                                    arguments,
                                },
                            ));
                        }
                    }
                }
                if let AstExpr::StaticMemberExpression(member) = &call.callee {
                    let property = member.property.name.as_str();
                    if !member.optional
                        && matches!(&member.object, AstExpr::Identifier(id) if id.name.as_str() == "Math")
                        && !bindings.contains_key("Math")
                        && !self.signatures.contains_key("Math")
                        && !self.signatures.contains_key(&format!("Math.{property}"))
                    {
                        let operation = match property {
                            "abs" => Some(NumericIntrinsic::Abs),
                            "floor" => Some(NumericIntrinsic::Floor),
                            "ceil" => Some(NumericIntrinsic::Ceil),
                            "trunc" => Some(NumericIntrinsic::Trunc),
                            "sqrt" => Some(NumericIntrinsic::Sqrt),
                            "sign" => Some(NumericIntrinsic::Sign),
                            "round" => Some(NumericIntrinsic::Round),
                            _ => None,
                        };
                        if let Some(operation) = operation {
                            if call.arguments.len() != 1 {
                                return Err(
                                    "Math numeric intrinsic requires exactly one number".into()
                                );
                            }
                            let argument = call.arguments[0]
                                .as_expression()
                                .ok_or("Math spread argument unsupported")?;
                            let value = self.expression(argument, bindings)?;
                            if value.ty != (Type::Float { bits: 64 }) {
                                return Err(
                                    "Math numeric intrinsic requires a statically typed number"
                                        .into(),
                                );
                            }
                            return Ok(self.node(
                                expr,
                                Type::Float { bits: 64 },
                                ExpressionKind::NumericIntrinsic {
                                    operation,
                                    value: Box::new(value),
                                },
                            ));
                        }
                    }
                    if !member.optional
                        && matches!(&member.object, AstExpr::Identifier(id) if id.name.as_str() == "Object")
                        && !bindings.contains_key("Object")
                        && !self.signatures.contains_key("Object")
                        && matches!(property, "keys" | "values" | "hasOwn")
                    {
                        let expected_arity = if property == "hasOwn" { 2 } else { 1 };
                        if call.arguments.len() != expected_arity {
                            return Err("Object static intrinsic arity mismatch".into());
                        }
                        let argument = call.arguments[0]
                            .as_expression()
                            .ok_or("Object intrinsic spread argument blocked")?;
                        let AstExpr::Identifier(object_id) = argument else {
                            return Err("Object intrinsic requires a local const object".into());
                        };
                        let binding = bindings
                            .get(object_id.name.as_str())
                            .ok_or("Object intrinsic receiver is not local")?;
                        if !binding.const_primitive_object {
                            return Err(
                                "Object intrinsic needs proven literal-only own data".into()
                            );
                        }
                        let Type::Object { fields } = &binding.ty else {
                            return Err("Object intrinsic receiver shape unavailable".into());
                        };
                        if property == "hasOwn" {
                            let key_argument = call.arguments[1]
                                .as_expression()
                                .ok_or("Object.hasOwn spread property unsupported")?;
                            let key = self.expression(key_argument, bindings)?;
                            let ExpressionKind::Literal {
                                value: Literal::Utf16 { units },
                            } = &key.kind
                            else {
                                return Err(
                                    "Object.hasOwn requires exact string literal key".into()
                                );
                            };
                            let found = fields
                                .iter()
                                .any(|field| field.name.encode_utf16().eq(units.iter().copied()));
                            return Ok(self.node(
                                expr,
                                Type::Boolean,
                                ExpressionKind::Literal {
                                    value: Literal::Boolean { value: found },
                                },
                            ));
                        }
                        if fields.iter().any(|field| {
                            field
                                .name
                                .parse::<u32>()
                                .is_ok_and(|n| n < u32::MAX && n.to_string() == field.name)
                        }) {
                            return Err("Object.keys/values integer-index order not proven".into());
                        }
                        let string = Type::String {
                            encoding: StringEncoding::Utf16CodeUnits,
                        };
                        let value_type = if property == "keys" {
                            string.clone()
                        } else {
                            let first = fields.first().ok_or("Object.values empty object shape")?;
                            if fields.iter().any(|field| field.ty != first.ty) {
                                return Err(
                                    "Object.values heterogeneous field types need unions".into()
                                );
                            }
                            first.ty.clone()
                        };
                        let mut elements = Vec::new();
                        for field in fields {
                            if property == "keys" {
                                elements.push(self.node(
                                    expr,
                                    string.clone(),
                                    ExpressionKind::Literal {
                                        value: Literal::Utf16 {
                                            units: field.name.encode_utf16().collect(),
                                        },
                                    },
                                ));
                            } else {
                                let target = self.expression(argument, bindings)?;
                                elements.push(self.node(
                                    expr,
                                    value_type.clone(),
                                    ExpressionKind::Field {
                                        target: Box::new(target),
                                        name: field.name.clone(),
                                    },
                                ));
                            }
                        }
                        return Ok(self.node(
                            expr,
                            Type::Array {
                                element: Box::new(value_type),
                            },
                            ExpressionKind::Array { elements },
                        ));
                    }
                    if !member.optional
                        && matches!(&member.object, AstExpr::Identifier(id) if id.name.as_str() == "Math")
                        && !bindings.contains_key("Math")
                        && !self.signatures.contains_key("Math")
                        && matches!(property, "max" | "min")
                    {
                        if call.arguments.len() > 8 {
                            return Err("Math.min/max supports at most 8 typed operands".into());
                        }
                        let mut values = Vec::new();
                        for argument in &call.arguments {
                            let source = argument
                                .as_expression()
                                .ok_or("Math.min/max spread argument unsupported")?;
                            let value = self.expression(source, bindings)?;
                            if value.ty != (Type::Float { bits: 64 }) {
                                return Err("Math.min/max requires typed number operands".into());
                            }
                            values.push(value);
                        }
                        return Ok(self.node(
                            expr,
                            Type::Float { bits: 64 },
                            ExpressionKind::NumericAggregate {
                                operation: if property == "max" {
                                    NumericAggregate::Max
                                } else {
                                    NumericAggregate::Min
                                },
                                values,
                            },
                        ));
                    }
                    if !member.optional
                        && matches!(&member.object, AstExpr::Identifier(id) if id.name.as_str() == "Number")
                        && !bindings.contains_key("Number")
                        && !self.signatures.contains_key("Number")
                    {
                        let operation = match property {
                            "isFinite" => Some(NumericPredicate::IsFinite),
                            "isNaN" => Some(NumericPredicate::IsNaN),
                            "isInteger" => Some(NumericPredicate::IsInteger),
                            "isSafeInteger" => Some(NumericPredicate::IsSafeInteger),
                            _ => None,
                        };
                        if let Some(operation) = operation {
                            if call.arguments.len() != 1 {
                                return Err("Number predicate requires exactly one number".into());
                            }
                            let source = call.arguments[0]
                                .as_expression()
                                .ok_or("Number predicate spread argument unsupported")?;
                            let value = self.expression(source, bindings)?;
                            if value.ty != (Type::Float { bits: 64 }) {
                                return Err("Number predicate rejects implicit conversion".into());
                            }
                            return Ok(self.node(
                                expr,
                                Type::Boolean,
                                ExpressionKind::NumericPredicate {
                                    operation,
                                    value: Box::new(value),
                                },
                            ));
                        }
                    }
                    let string_type = Type::String {
                        encoding: StringEncoding::Utf16CodeUnits,
                    };
                    if !member.optional && matches!(property, "trim" | "trimStart" | "trimEnd") {
                        let target = self.expression(&member.object, bindings)?;
                        if target.ty == string_type {
                            if !call.arguments.is_empty() {
                                return Err("string trim variants take no arguments".into());
                            }
                            return Ok(self.node(
                                expr,
                                string_type.clone(),
                                ExpressionKind::Utf16Trim {
                                    target: Box::new(target),
                                    start: property != "trimEnd",
                                    end: property != "trimStart",
                                },
                            ));
                        }
                    }
                    if !member.optional && matches!(property, "every" | "some" | "reduce") {
                        let AstExpr::Identifier(receiver_id) = &member.object else {
                            return Err("array callback needs a proven local const receiver".into());
                        };
                        let binding = bindings
                            .get(receiver_id.name.as_str())
                            .ok_or("array callback receiver is not local")?;
                        if binding.mutable || binding.const_array_len.is_none() {
                            return Err(
                                "array callbacks require dense immutable local array literals"
                                    .into(),
                            );
                        }
                        let Type::Array { element } = &binding.ty else {
                            return Err(
                                "array callback receiver lacks primitive element type".into()
                            );
                        };
                        if !matches!(
                            element.as_ref(),
                            Type::Float { bits: 64 }
                                | Type::Boolean
                                | Type::String {
                                    encoding: StringEncoding::Utf16CodeUnits
                                }
                        ) {
                            return Err(
                                "array callback element requires exact primitive type".into()
                            );
                        }
                        let expected_arity = if property == "reduce" { 2 } else { 1 };
                        if call.arguments.len() != expected_arity {
                            return Err("array predicate/reduce callback arity unsupported".into());
                        }
                        let callback_source = call.arguments[0]
                            .as_expression()
                            .ok_or("array callback spread is unsupported")?;
                        if !matches!(callback_source, AstExpr::ArrowFunctionExpression(_)) {
                            return Err(
                                "array callback must be a direct pure no-capture arrow".into()
                            );
                        }
                        let callback = self.expression(callback_source, bindings)?;
                        let Type::Function {
                            parameters,
                            returns,
                            is_async: false,
                        } = &callback.ty
                        else {
                            return Err(
                                "array callback function lacks exact synchronous type".into()
                            );
                        };
                        let target = self.expression(&member.object, bindings)?;
                        if property == "reduce" {
                            let initial_source = call.arguments[1]
                                .as_expression()
                                .ok_or("reduce spread initializer unsupported")?;
                            let initial = self.expression(initial_source, bindings)?;
                            if parameters.len() != 2
                                || parameters[0] != initial.ty
                                || parameters[1] != **element
                                || **returns != initial.ty
                                || !matches!(
                                    &initial.ty,
                                    Type::Float { bits: 64 }
                                        | Type::Boolean
                                        | Type::String {
                                            encoding: StringEncoding::Utf16CodeUnits
                                        }
                                )
                            {
                                return Err(
                                    "reduce accumulator and item types must match callback".into(),
                                );
                            }
                            return Ok(self.node(
                                expr,
                                initial.ty.clone(),
                                ExpressionKind::ArrayReduce {
                                    target: Box::new(target),
                                    callback: Box::new(callback),
                                    initial: Box::new(initial),
                                },
                            ));
                        }
                        if parameters.len() != 1
                            || parameters[0] != **element
                            || **returns != Type::Boolean
                        {
                            return Err("every/some callback must be pure item->boolean".into());
                        }
                        return Ok(self.node(
                            expr,
                            Type::Boolean,
                            ExpressionKind::ArrayPredicate {
                                target: Box::new(target),
                                callback: Box::new(callback),
                                all: property == "every",
                            },
                        ));
                    }
                    if !member.optional && matches!(property, "map" | "filter") {
                        let AstExpr::Identifier(receiver_id) = &member.object else {
                            return Err(
                                "array map/filter needs proven local const literal receiver".into(),
                            );
                        };
                        let binding = bindings
                            .get(receiver_id.name.as_str())
                            .ok_or("array map/filter receiver is not local")?;
                        if binding.mutable || binding.const_array_len.is_none() {
                            return Err(
                                "map/filter require a fixed dense immutable literal array".into()
                            );
                        }
                        let Type::Array { element } = &binding.ty else {
                            return Err(
                                "map/filter receiver must be a typed primitive array".into()
                            );
                        };
                        if !matches!(
                            element.as_ref(),
                            Type::Float { bits: 64 }
                                | Type::Boolean
                                | Type::String {
                                    encoding: StringEncoding::Utf16CodeUnits
                                }
                        ) {
                            return Err("map/filter element must be a known primitive".into());
                        }
                        if call.arguments.len() != 1 {
                            return Err("map/filter require one exact pure arrow callback".into());
                        }
                        let callback_source = call.arguments[0]
                            .as_expression()
                            .ok_or("map/filter spread callback is unsupported")?;
                        if !matches!(callback_source, AstExpr::ArrowFunctionExpression(_)) {
                            return Err("map/filter currently require an inline pure arrow".into());
                        }
                        let callback = self.expression(callback_source, bindings)?;
                        let Type::Function {
                            parameters,
                            returns,
                            is_async: false,
                        } = &callback.ty
                        else {
                            return Err(
                                "map/filter callback lacks a synchronous typed function".into()
                            );
                        };
                        if parameters.len() != 1 || parameters[0] != **element {
                            return Err(
                                "map/filter callback parameter differs from element type".into()
                            );
                        }
                        let result_element = if property == "filter" {
                            if **returns != Type::Boolean {
                                return Err(
                                    "filter predicate must be a statically typed boolean".into()
                                );
                            }
                            element.as_ref().clone()
                        } else {
                            if !matches!(
                                returns.as_ref(),
                                Type::Float { bits: 64 }
                                    | Type::Boolean
                                    | Type::String {
                                        encoding: StringEncoding::Utf16CodeUnits
                                    }
                            ) {
                                return Err("map result requires a primitive type".into());
                            }
                            returns.as_ref().clone()
                        };
                        let target = self.expression(&member.object, bindings)?;
                        let kind = if property == "map" {
                            ExpressionKind::ArrayMap {
                                target: Box::new(target),
                                callback: Box::new(callback),
                            }
                        } else {
                            ExpressionKind::ArrayFilter {
                                target: Box::new(target),
                                callback: Box::new(callback),
                            }
                        };
                        return Ok(self.node(
                            expr,
                            Type::Array {
                                element: Box::new(result_element),
                            },
                            kind,
                        ));
                    }
                    if !member.optional && property == "join" {
                        let target = self.expression(&member.object, bindings)?;
                        if target.ty
                            == (Type::Array {
                                element: Box::new(string_type.clone()),
                            })
                        {
                            if call.arguments.len() > 1 {
                                return Err("string[] join allows at most one separator".into());
                            }
                            let separator = if let Some(argument) = call.arguments.first() {
                                let argument = argument
                                    .as_expression()
                                    .ok_or("join spread separator unsupported")?;
                                let value = self.expression(argument, bindings)?;
                                if value.ty != string_type {
                                    return Err(
                                        "string[] join separator must be UTF-16 string".into()
                                    );
                                }
                                value
                            } else {
                                self.node(
                                    expr,
                                    string_type.clone(),
                                    ExpressionKind::Literal {
                                        value: Literal::Utf16 { units: vec![44] },
                                    },
                                )
                            };
                            return Ok(self.node(
                                expr,
                                string_type,
                                ExpressionKind::ArrayJoin {
                                    target: Box::new(target),
                                    separator: Box::new(separator),
                                },
                            ));
                        }
                    }
                    if !member.optional && property == "charCodeAt" {
                        let target = self.expression(&member.object, bindings)?;
                        if target.ty == string_type {
                            if call.arguments.len() > 1 {
                                return Err("charCodeAt accepts at most one literal index".into());
                            }
                            let index = if let Some(argument) = call.arguments.first() {
                                let argument = argument
                                    .as_expression()
                                    .ok_or("charCodeAt spread index unsupported")?;
                                bounded_string_position(argument, "charCodeAt")?
                            } else {
                                0
                            };
                            return Ok(self.node(
                                expr,
                                Type::Float { bits: 64 },
                                ExpressionKind::Utf16CharCodeAt {
                                    target: Box::new(target),
                                    index,
                                },
                            ));
                        }
                    }
                    if !member.optional && property == "repeat" {
                        let target = self.expression(&member.object, bindings)?;
                        if target.ty == string_type {
                            if call.arguments.len() != 1 {
                                return Err("repeat requires one static count".into());
                            }
                            let argument = call.arguments[0]
                                .as_expression()
                                .ok_or("repeat spread count unsupported")?;
                            let count = bounded_string_position(argument, "repeat")?;
                            if count > 8 {
                                return Err("repeat count exceeds supported safe bound (8)".into());
                            }
                            return Ok(self.node(
                                expr,
                                string_type,
                                ExpressionKind::Utf16Repeat {
                                    target: Box::new(target),
                                    count,
                                },
                            ));
                        }
                    }
                    if !member.optional && matches!(property, "padStart" | "padEnd") {
                        let target = self.expression(&member.object, bindings)?;
                        if target.ty == string_type {
                            if call.arguments.len() > 2 {
                                return Err("padStart/padEnd take at most two arguments".into());
                            }
                            let target_length = if let Some(argument) = call.arguments.first() {
                                let argument = argument
                                    .as_expression()
                                    .ok_or("padding spread target length unsupported")?;
                                bounded_string_position(argument, property)?
                            } else {
                                0
                            };
                            if target_length > 8192 {
                                return Err("padding target exceeds supported bound (8192)".into());
                            }
                            let padding = if let Some(argument) = call.arguments.get(1) {
                                let argument = argument
                                    .as_expression()
                                    .ok_or("padding spread fill unsupported")?;
                                let value = self.expression(argument, bindings)?;
                                if value.ty != string_type {
                                    return Err(
                                        "padding fill must be a statically typed UTF-16 string"
                                            .into(),
                                    );
                                }
                                value
                            } else {
                                self.node(
                                    expr,
                                    string_type.clone(),
                                    ExpressionKind::Literal {
                                        value: Literal::Utf16 { units: vec![32] },
                                    },
                                )
                            };
                            return Ok(self.node(
                                expr,
                                string_type,
                                ExpressionKind::Utf16Pad {
                                    target: Box::new(target),
                                    padding: Box::new(padding),
                                    target_length,
                                    at_start: property == "padStart",
                                },
                            ));
                        }
                    }
                    if !member.optional && member.property.name.as_str() == "at" {
                        let AstExpr::Identifier(id) = &member.object else {
                            return Err("Array.at requires a local const literal array".into());
                        };
                        let binding = bindings
                            .get(id.name.as_str())
                            .ok_or("Array.at receiver must resolve to a local binding")?;
                        let len = binding
                            .const_array_len
                            .ok_or("Array.at requires immutable literal array with known length")?;
                        let Type::Array { element } = &binding.ty else {
                            return Err("Array.at requires an explicitly typed array".into());
                        };
                        if call.arguments.len() > 1 {
                            return Err(
                                "Array.at supports at most one integer literal index".into()
                            );
                        }
                        let signed_index = if let Some(arg) = call.arguments.first() {
                            let arg = arg
                                .as_expression()
                                .ok_or("Array.at spread argument blocked")?;
                            match arg {
                                AstExpr::NumericLiteral(number) => number.value,
                                AstExpr::UnaryExpression(unary)
                                    if format!("{:?}", unary.operator) == "UnaryNegation" =>
                                {
                                    let AstExpr::NumericLiteral(number) = &unary.argument else {
                                        return Err(
                                            "negative Array.at needs an integer literal".into()
                                        );
                                    };
                                    -number.value
                                }
                                _ => return Err("Array.at index must be a literal integer".into()),
                            }
                        } else {
                            0.0
                        };
                        if !signed_index.is_finite()
                            || signed_index.fract() != 0.0
                            || signed_index.abs() >= usize::MAX as f64
                        {
                            return Err(
                                "Array.at index outside supported finite integer domain".into()
                            );
                        }
                        let relative = if signed_index < 0.0 {
                            len as f64 + signed_index
                        } else {
                            signed_index
                        };
                        if relative < 0.0 || relative >= len as f64 {
                            return Err(
                                "Array.at could yield JS undefined; no equivalent typed result"
                                    .into(),
                            );
                        }
                        let target = self.expression(&member.object, bindings)?;
                        return Ok(self.node(
                            expr,
                            element.as_ref().clone(),
                            ExpressionKind::Index {
                                target: Box::new(target),
                                index: Box::new(Expression {
                                    span: span(self.path, self.text, call.span),
                                    ty: Type::Float { bits: 64 },
                                    effects: EffectSummary::pure(),
                                    kind: ExpressionKind::Literal {
                                        value: Literal::F64Bits {
                                            bits: relative.to_bits(),
                                        },
                                    },
                                }),
                            },
                        ));
                    }
                    if !member.optional && member.property.name.as_str() == "charAt" {
                        let target = self.expression(&member.object, bindings)?;
                        if target.ty
                            == (Type::String {
                                encoding: StringEncoding::Utf16CodeUnits,
                            })
                        {
                            if call.arguments.len() > 1 {
                                return Err(
                                    "string charAt supports only an optional literal index".into(),
                                );
                            }
                            let index = if let Some(argument) = call.arguments.first() {
                                let expr = argument
                                    .as_expression()
                                    .ok_or("string charAt spread index unsupported")?;
                                let AstExpr::NumericLiteral(value) = expr else {
                                    return Err(
                                        "string charAt needs a nonnegative integer literal index"
                                            .into(),
                                    );
                                };
                                let n = value.value;
                                if !n.is_finite()
                                    || n < 0.0
                                    || n.fract() != 0.0
                                    || n >= usize::MAX as f64
                                {
                                    return Err("string charAt index outside supported integer-literal domain".into());
                                }
                                n as usize
                            } else {
                                0
                            };
                            return Ok(self.node(
                                expr,
                                target.ty.clone(),
                                ExpressionKind::Utf16CharAt {
                                    target: Box::new(target),
                                    index,
                                },
                            ));
                        }
                    }
                    if !member.optional && member.property.name.as_str() == "concat" {
                        let target = self.expression(&member.object, bindings)?;
                        let string_type = Type::String {
                            encoding: StringEncoding::Utf16CodeUnits,
                        };
                        if target.ty == string_type {
                            if call.arguments.len() > 8 {
                                return Err("string concat exceeds eight arguments".into());
                            }
                            let mut joined = target;
                            for argument in &call.arguments {
                                let argument = argument
                                    .as_expression()
                                    .ok_or("string concat spread arguments unsupported")?;
                                let value = self.expression(argument, bindings)?;
                                if value.ty != string_type {
                                    return Err(
                                        "string concat requires UTF-16 string arguments".into()
                                    );
                                }
                                joined = self.node(
                                    expr,
                                    string_type.clone(),
                                    ExpressionKind::Binary {
                                        operator: BinaryOperator::Add,
                                        left: Box::new(joined),
                                        right: Box::new(value),
                                    },
                                );
                            }
                            return Ok(joined);
                        }
                        if matches!(target.ty, Type::Array { .. }) {
                            if call.arguments.len() != 1 {
                                return Err(
                                    "typed array concat requires exactly one array argument".into(),
                                );
                            }
                            let argument = call.arguments[0]
                                .as_expression()
                                .ok_or("spread concatenation arguments are unsupported")?;
                            let value = self.expression(argument, bindings)?;
                            if value.ty != target.ty {
                                return Err(
                                    "array concat requires exactly matching array types".into()
                                );
                            }
                            return Ok(self.node(
                                expr,
                                target.ty.clone(),
                                ExpressionKind::ArrayConcat {
                                    target: Box::new(target),
                                    value: Box::new(value),
                                },
                            ));
                        }
                    }
                    if !member.optional && member.property.name.as_str() == "substring" {
                        let target = self.expression(&member.object, bindings)?;
                        if target.ty
                            == (Type::String {
                                encoding: StringEncoding::Utf16CodeUnits,
                            })
                        {
                            if call.arguments.len() > 2 {
                                return Err("substring supports at most two literal bounds".into());
                            }
                            let mut bounds = Vec::new();
                            for argument in &call.arguments {
                                let argument = argument
                                    .as_expression()
                                    .ok_or("substring spread argument unsupported")?;
                                bounds.push(bounded_string_position(argument, "substring")?);
                            }
                            let mut start = bounds.first().copied().unwrap_or(0);
                            let mut end = bounds.get(1).copied();
                            if let Some(last) = end.as_mut() {
                                if start > *last {
                                    std::mem::swap(&mut start, last);
                                }
                            }
                            return Ok(self.node(
                                expr,
                                target.ty.clone(),
                                ExpressionKind::Utf16Slice {
                                    target: Box::new(target),
                                    start,
                                    end,
                                },
                            ));
                        }
                    }
                    if !member.optional && member.property.name.as_str() == "slice" {
                        let target = self.expression(&member.object, bindings)?;
                        if matches!(target.ty, Type::Array { .. }) {
                            if call.arguments.len() > 2 {
                                return Err("array slice takes at most two literal bounds".into());
                            }
                            let mut bounds = Vec::new();
                            for arg in &call.arguments {
                                let expr = arg
                                    .as_expression()
                                    .ok_or("array slice spread argument blocked")?;
                                let AstExpr::NumericLiteral(numeric) = expr else {
                                    return Err(
                                        "array slice bound must be a nonnegative integer literal"
                                            .into(),
                                    );
                                };
                                let n = numeric.value;
                                if !n.is_finite()
                                    || n < 0.0
                                    || n.fract() != 0.0
                                    || n >= usize::MAX as f64
                                {
                                    return Err(
                                        "array slice bound is out of supported literal domain"
                                            .into(),
                                    );
                                }
                                bounds.push(n as usize);
                            }
                            return Ok(self.node(
                                expr,
                                target.ty.clone(),
                                ExpressionKind::ArraySlice {
                                    target: Box::new(target),
                                    start: bounds.first().copied().unwrap_or(0),
                                    end: bounds.get(1).copied(),
                                },
                            ));
                        }
                    }
                    if !member.optional && member.property.name.as_str() == "slice" {
                        let target = self.expression(&member.object, bindings)?;
                        if target.ty
                            == (Type::String {
                                encoding: StringEncoding::Utf16CodeUnits,
                            })
                        {
                            if call.arguments.len() > 2 {
                                return Err(
                                    "string slice supports at most two explicit literal bounds"
                                        .into(),
                                );
                            }
                            let mut bounds = Vec::new();
                            for arg in &call.arguments {
                                let expression = arg
                                    .as_expression()
                                    .ok_or("string slice spread arguments are unsupported")?;
                                let AstExpr::NumericLiteral(value) = expression else {
                                    return Err(
                                        "string slice requires literal nonnegative integer bounds"
                                            .into(),
                                    );
                                };
                                let n = value.value;
                                if !n.is_finite()
                                    || n < 0.0
                                    || n.fract() != 0.0
                                    || n >= usize::MAX as f64
                                {
                                    return Err(
                                        "string slice bound must be a safe nonnegative integer"
                                            .into(),
                                    );
                                }
                                bounds.push(n as usize);
                            }
                            return Ok(self.node(
                                expr,
                                target.ty.clone(),
                                ExpressionKind::Utf16Slice {
                                    target: Box::new(target),
                                    start: bounds.first().copied().unwrap_or(0),
                                    end: bounds.get(1).copied(),
                                },
                            ));
                        }
                    }
                    if !member.optional
                        && matches!(
                            member.property.name.as_str(),
                            "includes" | "startsWith" | "endsWith"
                        )
                    {
                        let target = self.expression(&member.object, bindings)?;
                        if target.ty
                            == (Type::String {
                                encoding: StringEncoding::Utf16CodeUnits,
                            })
                        {
                            if !(1..=2).contains(&call.arguments.len()) {
                                return Err(
                                    "UTF-16 search requires string and optional literal position"
                                        .into(),
                                );
                            }
                            let argument = call.arguments[0]
                                .as_expression()
                                .ok_or("spread string search argument unsupported")?;
                            let value = self.expression(argument, bindings)?;
                            if value.ty != target.ty {
                                return Err(
                                    "UTF-16 search requires an explicitly typed string argument"
                                        .into(),
                                );
                            }
                            let position = if let Some(argument) = call.arguments.get(1) {
                                let argument = argument
                                    .as_expression()
                                    .ok_or("spread string position unsupported")?;
                                bounded_string_position(argument, "UTF-16 search")?
                            } else {
                                0
                            };
                            let target = if call.arguments.len() == 2 {
                                let (start, end) = if member.property.name.as_str() == "endsWith" {
                                    (0, Some(position))
                                } else {
                                    (position, None)
                                };
                                self.node(
                                    expr,
                                    target.ty.clone(),
                                    ExpressionKind::Utf16Slice {
                                        target: Box::new(target),
                                        start,
                                        end,
                                    },
                                )
                            } else {
                                target
                            };
                            let node = match member.property.name.as_str() {
                                "includes" => ExpressionKind::Utf16Includes {
                                    target: Box::new(target),
                                    value: Box::new(value),
                                },
                                "startsWith" => ExpressionKind::Utf16StartsWith {
                                    target: Box::new(target),
                                    value: Box::new(value),
                                },
                                _ => ExpressionKind::Utf16EndsWith {
                                    target: Box::new(target),
                                    value: Box::new(value),
                                },
                            };
                            return Ok(self.node(expr, Type::Boolean, node));
                        }
                    }
                    if !member.optional && member.property.name.as_str() == "indexOf" {
                        let target = self.expression(&member.object, bindings)?;
                        if target.ty
                            == (Type::String {
                                encoding: StringEncoding::Utf16CodeUnits,
                            })
                        {
                            if call.arguments.len() != 1 {
                                return Err("string indexOf currently requires one string, no position argument".into());
                            }
                            let arg = call.arguments[0]
                                .as_expression()
                                .ok_or("string indexOf spread argument is unsupported")?;
                            let value = self.expression(arg, bindings)?;
                            if value.ty != target.ty {
                                return Err(
                                    "string indexOf needle must be statically UTF-16 typed".into(),
                                );
                            }
                            return Ok(self.node(
                                expr,
                                Type::Float { bits: 64 },
                                ExpressionKind::Utf16IndexOf {
                                    target: Box::new(target),
                                    value: Box::new(value),
                                },
                            ));
                        }
                    }
                    if !member.optional && member.property.name.as_str() == "indexOf" {
                        if call.arguments.len() != 1 {
                            return Err(
                                "array indexOf requires one explicit typed search value".into()
                            );
                        }
                        let target = self.expression(&member.object, bindings)?;
                        let Type::Array { element } = &target.ty else {
                            return Err("array indexOf requires a statically typed array".into());
                        };
                        let arg = call.arguments[0]
                            .as_expression()
                            .ok_or("array indexOf does not accept spread arguments")?;
                        let value = self.expression(arg, bindings)?;
                        if value.ty != **element {
                            return Err("array indexOf requires the exact element type".into());
                        }
                        return Ok(self.node(
                            expr,
                            Type::Float { bits: 64 },
                            ExpressionKind::ArrayIndexOf {
                                target: Box::new(target),
                                value: Box::new(value),
                            },
                        ));
                    }
                    if !member.optional && member.property.name.as_str() == "includes" {
                        if call.arguments.len() != 1 {
                            return Err(
                                "array includes requires one explicit typed argument".into()
                            );
                        }
                        let target = self.expression(&member.object, bindings)?;
                        let Type::Array { element } = &target.ty else {
                            return Err("array includes receiver must be a typed array".into());
                        };
                        let arg = call.arguments[0]
                            .as_expression()
                            .ok_or("array includes does not accept spread arguments")?;
                        let value = self.expression(arg, bindings)?;
                        if value.ty != **element {
                            return Err(
                                "array includes argument must exactly match its element type"
                                    .into(),
                            );
                        }
                        return Ok(self.node(
                            expr,
                            Type::Boolean,
                            ExpressionKind::ArrayIncludes {
                                target: Box::new(target),
                                value: Box::new(value),
                            },
                        ));
                    }
                }
                let name = match &call.callee {
                    AstExpr::Identifier(id) => id.name.to_string(),
                    AstExpr::StaticMemberExpression(member) if !member.optional => {
                        let AstExpr::Identifier(namespace) = &member.object else {
                            return Err("nested/dynamic namespace call unsupported".into());
                        };
                        let base = namespace.name.as_str();
                        if bindings.contains_key(base) {
                            return Err(format!(
                                "namespace {base} is shadowed by a lexical value; call blocked"
                            ));
                        }
                        format!("{base}.{}", member.property.name)
                    }
                    _ => {
                        return Err(
                            "dynamic/property function call unsupported; no implicit runtime"
                                .into(),
                        );
                    }
                };
                if bindings.contains_key(name.as_str()) {
                    return Err(format!(
                        "call target {name} is shadowed by a lexical value; dynamic calls blocked"
                    ));
                }
                let signature = self.signatures.get(&name).ok_or_else(|| {
                    format!("unresolved/external call {name}; no runtime fallback")
                })?;
                if call.arguments.len() != signature.params.len() {
                    return Err(format!(
                        "call {name}: expected {} arguments, got {}",
                        signature.params.len(),
                        call.arguments.len()
                    ));
                }
                let mut arguments = Vec::new();
                for (arg, (_, expected)) in call.arguments.iter().zip(&signature.params) {
                    let inner = arg.as_expression().ok_or("spread argument unsupported")?;
                    let value = self.expression(inner, bindings)?;
                    if &value.ty != expected {
                        return Err(format!(
                            "call {name}: expected {expected:?}, found {:?}",
                            value.ty
                        ));
                    }
                    arguments.push(value);
                }
                let symbol = signature.symbol.clone();
                Ok(self.node(
                    expr,
                    signature.returns.clone(),
                    ExpressionKind::Call {
                        callee: Box::new(self.node(
                            &call.callee,
                            Type::Function {
                                parameters:
                                    signature.params.iter().map(|(_, ty)| ty.clone()).collect(),
                                returns: Box::new(signature.returns.clone()),
                                is_async: false,
                            },
                            ExpressionKind::Reference { symbol },
                        )),
                        arguments,
                    },
                ))
            }
            _ => Err(
                "unsupported AST expression: possible global, mutation, dynamic behavior or IO"
                    .into(),
            ),
        }
    }

    fn expression_expected(
        &self,
        expr: &AstExpr<'_>,
        bindings: &BTreeMap<String, Binding>,
        expected: Option<&Type>,
    ) -> Result<Expression, String> {
        if let Some(Type::Nullable { value: inner }) = expected {
            let nullable = Type::Nullable {
                value: inner.clone(),
            };
            if let AstExpr::NullLiteral(_) = expr {
                return Ok(self.node(
                    expr,
                    nullable.clone(),
                    ExpressionKind::Literal {
                        value: Literal::Null,
                    },
                ));
            }
            let value = self.expression(expr, bindings)?;
            if value.ty == nullable {
                return Ok(value);
            }
            if value.ty != **inner {
                return Err("nullable injection requires an exact primitive value".into());
            }
            return Ok(self.node(
                expr,
                nullable.clone(),
                ExpressionKind::NullableSome {
                    value: Box::new(value),
                },
            ));
        }
        if let AstExpr::ArrayExpression(array) = expr {
            if array.elements.is_empty() {
                let array_type = expected.ok_or(
                    "untyped empty array has unknown element semantics; add a number[]/boolean[]/string[] annotation",
                )?;
                if !matches!(array_type, Type::Array { .. }) {
                    return Err("empty array requires a statically known array type".into());
                }
                return Ok(self.node(
                    expr,
                    array_type.clone(),
                    ExpressionKind::Array {
                        elements: Vec::new(),
                    },
                ));
            }
        }
        self.expression(expr, bindings)
    }

    fn declaration(
        &self,
        var: &oxc_ast::ast::VariableDeclaration<'_>,
        bindings: &mut BTreeMap<String, Binding>,
        declared: &mut BTreeSet<String>,
    ) -> Result<StatementKind, String> {
        if !matches!(
            var.kind,
            oxc_ast::ast::VariableDeclarationKind::Const
                | oxc_ast::ast::VariableDeclarationKind::Let
        ) {
            return Err("var/using declaration hoisting and lifetime are unsupported".into());
        }
        if var.declare || var.declarations.len() != 1 {
            return Err("declare/multiple declarator statement not yet supported".into());
        }
        let declaration = &var.declarations[0];
        let BindingPattern::BindingIdentifier(id) = &declaration.id else {
            return Err("destructuring variable declaration unsupported".into());
        };
        let name = id.name.as_str();
        if !safe_identifier(name) || !declared.insert(name.to_owned()) {
            return Err(format!("duplicate/invalid scoped variable {name}"));
        }
        let init = declaration
            .init
            .as_ref()
            .ok_or("uninitialized variable unsafe without definite-assignment proof")?;
        let expected = declaration
            .type_annotation
            .as_ref()
            .map(|ann| type_from_annotation(self.text, ann))
            .transpose()?;
        let value = self.expression_expected(init, bindings, expected.as_ref())?;
        if let Some(annotated) = expected {
            if annotated != value.ty {
                return Err(format!(
                    "initializer for {name}: annotation does not match {:?}",
                    value.ty
                ));
            }
        }
        let ty = value.ty.clone();
        if matches!(&ty, Type::Object { .. })
            && (!matches!(var.kind, oxc_ast::ast::VariableDeclarationKind::Const)
                || !matches!(&value.kind, ExpressionKind::Object { .. }))
        {
            return Err("JS object aliases/mutable objects are not owned tuple proofs".into());
        }
        if matches!(&ty, Type::Function { .. })
            && (!matches!(var.kind, oxc_ast::ast::VariableDeclarationKind::Const)
                || !matches!(&value.kind, ExpressionKind::Lambda { .. }))
        {
            return Err(
                "callable aliases, mutable lambdas and lexical captures are blocked".into(),
            );
        }
        let symbol = SymbolId(format!(
            "{}::{}::{}::{name}",
            self.path, self.function, declaration.span.start
        ));
        bindings.insert(
            name.to_owned(),
            Binding {
                symbol: symbol.clone(),
                ty: ty.clone(),
                mutable: matches!(var.kind, oxc_ast::ast::VariableDeclarationKind::Let),
                fresh_mutable_array: matches!(var.kind, oxc_ast::ast::VariableDeclarationKind::Let)
                    && matches!(&value.kind, ExpressionKind::Array { .. }),
                const_primitive_object: matches!(
                    var.kind,
                    oxc_ast::ast::VariableDeclarationKind::Const
                ) && matches!(&value.kind, ExpressionKind::Object { .. }),
                const_noncapturing_lambda: matches!(
                    var.kind,
                    oxc_ast::ast::VariableDeclarationKind::Const
                ) && matches!(
                    &value.kind,
                    ExpressionKind::Lambda { .. }
                ),
                const_array_len: if matches!(var.kind, oxc_ast::ast::VariableDeclarationKind::Const)
                {
                    match &value.kind {
                        ExpressionKind::Array { elements } => Some(elements.len()),
                        _ => None,
                    }
                } else {
                    None
                },
            },
        );
        Ok(StatementKind::Let {
            symbol,
            ty,
            value: Some(value),
            mutable: matches!(var.kind, oxc_ast::ast::VariableDeclarationKind::Let),
        })
    }

    fn assignment(
        &self,
        assignment: &oxc_ast::ast::AssignmentExpression<'_>,
        bindings: &BTreeMap<String, Binding>,
    ) -> Result<StatementKind, String> {
        if !matches!(
            assignment.operator,
            oxc_ast::ast::AssignmentOperator::Assign
        ) {
            return Err("compound assignment requires separate evaluation-order semantics".into());
        }
        let oxc_ast::ast::AssignmentTarget::AssignmentTargetIdentifier(id) = &assignment.left
        else {
            return Err("only plain lexical identifier assignment is implemented".into());
        };
        let binding = bindings
            .get(id.name.as_str())
            .ok_or_else(|| format!("assignment to unresolved lexical variable {}", id.name))?;
        if !binding.mutable {
            return Err(format!("cannot reassign immutable binding {}", id.name));
        }
        let value = self.expression_expected(&assignment.right, bindings, Some(&binding.ty))?;
        if value.ty != binding.ty {
            return Err(format!(
                "assignment type mismatch for {}: {:?} versus {:?}",
                id.name, value.ty, binding.ty
            ));
        }
        Ok(StatementKind::Assign {
            target: Expression {
                span: span(self.path, self.text, assignment.left.span()),
                ty: binding.ty.clone(),
                effects: EffectSummary::pure(),
                kind: ExpressionKind::Reference {
                    symbol: binding.symbol.clone(),
                },
            },
            value,
        })
    }

    fn update(
        &self,
        update: &oxc_ast::ast::UpdateExpression<'_>,
        bindings: &BTreeMap<String, Binding>,
    ) -> Result<StatementKind, String> {
        let oxc_ast::ast::SimpleAssignmentTarget::AssignmentTargetIdentifier(id) = &update.argument
        else {
            return Err("update target must be a lexical identifier".into());
        };
        let binding = bindings
            .get(id.name.as_str())
            .ok_or_else(|| format!("unresolved update target {}", id.name))?;
        if !binding.mutable || binding.ty != (Type::Float { bits: 64 }) {
            return Err("++/-- target must be mutable lexical number".into());
        }
        let reference = Expression {
            span: span(self.path, self.text, id.span),
            ty: binding.ty.clone(),
            effects: EffectSummary::pure(),
            kind: ExpressionKind::Reference {
                symbol: binding.symbol.clone(),
            },
        };
        let operator = match update.operator {
            oxc_ast::ast::UpdateOperator::Increment => BinaryOperator::Add,
            oxc_ast::ast::UpdateOperator::Decrement => BinaryOperator::Subtract,
        };
        Ok(StatementKind::Assign {
            target: reference.clone(),
            value: Expression {
                span: span(self.path, self.text, update.span),
                ty: binding.ty.clone(),
                effects: EffectSummary::pure(),
                kind: ExpressionKind::Binary {
                    operator,
                    left: Box::new(reference),
                    right: Box::new(Expression {
                        span: span(self.path, self.text, update.span),
                        ty: Type::Float { bits: 64 },
                        effects: EffectSummary::pure(),
                        kind: ExpressionKind::Literal {
                            value: Literal::F64Bits {
                                bits: 1.0_f64.to_bits(),
                            },
                        },
                    }),
                },
            },
        })
    }

    fn array_mutation(
        &self,
        call: &oxc_ast::ast::CallExpression<'_>,
        bindings: &BTreeMap<String, Binding>,
    ) -> Result<StatementKind, String> {
        if call.optional || call.type_arguments.is_some() {
            return Err("dynamic/optional/generic array mutation is blocked".into());
        }
        let AstExpr::StaticMemberExpression(member) = &call.callee else {
            return Err("array mutation must call a static property on a lexical let".into());
        };
        if member.optional {
            return Err("optional array mutation is blocked".into());
        }
        let AstExpr::Identifier(id) = &member.object else {
            return Err("array mutation receiver must be one local name".into());
        };
        let binding = bindings
            .get(id.name.as_str())
            .ok_or("array mutation receiver has no local lexical binding")?;
        if !binding.mutable || !binding.fresh_mutable_array {
            return Err("array mutation requires a fresh local let array literal, never const/parameter/alias".into());
        }
        let Type::Array { element } = &binding.ty else {
            return Err("array mutation requires a strictly typed dense array".into());
        };
        if member.property.name.as_str() == "splice" {
            if call.arguments.len() != 2 {
                return Err(
                    "array splice supports only start and deleteCount, no inserted values".into(),
                );
            }
            let mut bounds = Vec::new();
            for argument in &call.arguments {
                let expression = argument
                    .as_expression()
                    .ok_or("array splice spread argument is unsupported")?;
                let AstExpr::NumericLiteral(number) = expression else {
                    return Err("array splice requires nonnegative integer literal bounds".into());
                };
                let value = number.value;
                if !value.is_finite()
                    || value < 0.0
                    || value.fract() != 0.0
                    || value >= usize::MAX as f64
                {
                    return Err("array splice literal bound is invalid or too large".into());
                }
                bounds.push(value as usize);
            }
            return Ok(StatementKind::ArraySpliceDelete {
                target: self.expression(&member.object, bindings)?,
                start: bounds[0],
                delete_count: bounds[1],
            });
        }
        if member.property.name.as_str() == "copyWithin" {
            if !(2..=3).contains(&call.arguments.len()) {
                return Err("copyWithin requires target, start, optional end".into());
            }
            let mut bounds = Vec::new();
            for arg in &call.arguments {
                let expression = arg
                    .as_expression()
                    .ok_or("copyWithin spread bound is unsupported")?;
                let AstExpr::NumericLiteral(number) = expression else {
                    return Err("copyWithin requires nonnegative integer literal bounds".into());
                };
                let value = number.value;
                if !value.is_finite()
                    || value < 0.0
                    || value.fract() != 0.0
                    || value >= usize::MAX as f64
                {
                    return Err("copyWithin literal bound is outside safe integer domain".into());
                }
                bounds.push(value as usize);
            }
            return Ok(StatementKind::ArrayCopyWithin {
                target: self.expression(&member.object, bindings)?,
                destination: bounds[0],
                start: bounds[1],
                end: bounds.get(2).copied(),
            });
        }
        let operation = match member.property.name.as_str() {
            "push" => ArrayMutationOperator::Push,
            "pop" => ArrayMutationOperator::Pop,
            "reverse" => ArrayMutationOperator::Reverse,
            "shift" => ArrayMutationOperator::Shift,
            "unshift" => ArrayMutationOperator::Unshift,
            "fill" => ArrayMutationOperator::Fill,
            _ => {
                return Err("unsupported array mutation method or unknown source semantics".into());
            }
        };
        let needs_value = matches!(
            operation,
            ArrayMutationOperator::Push
                | ArrayMutationOperator::Unshift
                | ArrayMutationOperator::Fill
        );
        if operation == ArrayMutationOperator::Push && (2..=8).contains(&call.arguments.len()) {
            let mut values = Vec::with_capacity(call.arguments.len());
            for arg in &call.arguments {
                let expression = arg
                    .as_expression()
                    .ok_or("multi-push spread argument requires dynamic runtime and is blocked")?;
                let value = self.expression(expression, bindings)?;
                if value.ty != **element {
                    return Err("multi-push argument type differs from declared element".into());
                }
                values.push(value);
            }
            return Ok(StatementKind::ArrayPushMany {
                target: self.expression(&member.object, bindings)?,
                values,
            });
        }
        if call.arguments.len() != usize::from(needs_value) {
            return Err("array mutation argument count unsupported".into());
        }
        let argument = if needs_value {
            let expression = call.arguments[0]
                .as_expression()
                .ok_or("array mutation spread argument blocked")?;
            let value = self.expression(expression, bindings)?;
            if value.ty != **element {
                return Err(
                    "array mutation value type does not match the declared element type".into(),
                );
            }
            Some(value)
        } else {
            None
        };
        let target = self.expression(&member.object, bindings)?;
        Ok(StatementKind::ArrayMutate {
            target,
            operation,
            argument,
        })
    }

    fn statement(
        &self,
        stmt: &AstStmt<'_>,
        bindings: &mut BTreeMap<String, Binding>,
        declared: &mut BTreeSet<String>,
        returns: &Type,
        loop_mode: LoopMode,
    ) -> Result<Statement, String> {
        let kind = match stmt {
            AstStmt::BreakStatement(jump) => {
                if jump.label.is_some() || loop_mode == LoopMode::None {
                    return Err("labeled or out-of-loop break requires JS target semantics".into());
                }
                StatementKind::Break
            }
            AstStmt::ContinueStatement(jump) => {
                if jump.label.is_some() || !matches!(loop_mode, LoopMode::While | LoopMode::ForOf) {
                    return Err(
                        "continue requires while/for-of; for/do step and labels blocked".into(),
                    );
                }
                StatementKind::Continue
            }
            AstStmt::ReturnStatement(ret) => {
                let expression = ret
                    .argument
                    .as_ref()
                    .ok_or("function returning a value cannot use bare return")?;
                let value = self.expression_expected(expression, bindings, Some(returns))?;
                if &value.ty != returns {
                    return Err(format!(
                        "return type mismatch: expected {returns:?}, got {:?}",
                        value.ty
                    ));
                }
                StatementKind::Return { value: Some(value) }
            }
            AstStmt::VariableDeclaration(var) => self.declaration(var, bindings, declared)?,
            AstStmt::ExpressionStatement(inner) => match &inner.expression {
                AstExpr::AssignmentExpression(assignment) => {
                    self.assignment(assignment, bindings)?
                }
                AstExpr::UpdateExpression(update) => self.update(update, bindings)?,
                AstExpr::CallExpression(call) => self.array_mutation(call, bindings)?,
                _ => {
                    return Err(
                        "side-effect expression statement requires explicit semantics".into(),
                    );
                }
            },
            AstStmt::BlockStatement(block) => {
                let mut locals = bindings.clone();
                let mut local_names = declared.clone();
                let statements = self.body(
                    &block.body,
                    &mut locals,
                    &mut local_names,
                    returns,
                    loop_mode,
                )?;
                StatementKind::Block { statements }
            }
            AstStmt::ForOfStatement(loop_stmt) => {
                if loop_stmt.r#await {
                    return Err("for-await-of needs asynchronous iterator semantics".into());
                }
                let oxc_ast::ast::ForStatementLeft::VariableDeclaration(var) = &loop_stmt.left
                else {
                    return Err("for-of needs a fresh lexical const declaration".into());
                };
                if !matches!(var.kind, oxc_ast::ast::VariableDeclarationKind::Const)
                    || var.declare
                    || var.declarations.len() != 1
                {
                    return Err("for-of requires exactly one const binder".into());
                }
                let declarator = &var.declarations[0];
                let BindingPattern::BindingIdentifier(id) = &declarator.id else {
                    return Err("for-of destructuring binder unsupported".into());
                };
                if declarator.init.is_some() {
                    return Err("for-of const declaration cannot carry initializer".into());
                }
                let name = id.name.as_str();
                if !safe_identifier(name) || declared.contains(name) || bindings.contains_key(name)
                {
                    return Err("for-of loop binding conflicts with lexical scope".into());
                }
                let AstExpr::Identifier(source_id) = &loop_stmt.right else {
                    return Err("for-of requires an immutable local dense array identifier".into());
                };
                let binding = bindings
                    .get(source_id.name.as_str())
                    .ok_or("for-of source array must be local")?;
                if binding.mutable || binding.const_array_len.is_none() {
                    return Err("for-of needs a fixed immutable dense local literal array".into());
                }
                let Type::Array { element } = &binding.ty else {
                    return Err("for-of source must be a typed array".into());
                };
                let item_type = element.as_ref().clone();
                if !matches!(
                    &item_type,
                    Type::Float { bits: 64 }
                        | Type::Boolean
                        | Type::String {
                            encoding: StringEncoding::Utf16CodeUnits
                        }
                ) {
                    return Err("for-of source element type is not a supported primitive".into());
                }
                if let Some(annotation) = &declarator.type_annotation {
                    let checked = type_from_annotation(self.text, annotation)?;
                    if checked != item_type {
                        return Err("for-of const binder annotation type mismatch".into());
                    }
                }
                let source = self.expression(&loop_stmt.right, bindings)?;
                let symbol = SymbolId(format!(
                    "{}::{}::forof_{}::{name}",
                    self.path, self.function, loop_stmt.span.start
                ));
                let mut locals = bindings.clone();
                let mut names = declared.clone();
                names.insert(name.to_owned());
                locals.insert(
                    name.to_owned(),
                    Binding {
                        symbol: symbol.clone(),
                        ty: item_type.clone(),
                        mutable: false,
                        const_array_len: None,
                        fresh_mutable_array: false,
                        const_primitive_object: false,
                        const_noncapturing_lambda: false,
                    },
                );
                let body = self.branch(
                    &loop_stmt.body,
                    &mut locals,
                    &mut names,
                    returns,
                    LoopMode::ForOf,
                )?;
                StatementKind::ForOf {
                    symbol,
                    item_type,
                    source,
                    body,
                }
            }
            AstStmt::WhileStatement(loop_stmt) => {
                let condition = self.expression(&loop_stmt.test, bindings)?;
                if condition.ty != Type::Boolean {
                    return Err("while condition must have statically known boolean type".into());
                }
                let mut loop_bindings = bindings.clone();
                let mut loop_declared = declared.clone();
                let body = self.branch(
                    &loop_stmt.body,
                    &mut loop_bindings,
                    &mut loop_declared,
                    returns,
                    LoopMode::While,
                )?;
                StatementKind::While { condition, body }
            }
            AstStmt::DoWhileStatement(loop_stmt) => {
                let condition = self.expression(&loop_stmt.test, bindings)?;
                if condition.ty != Type::Boolean {
                    return Err("do-while condition requires statically boolean type".into());
                }
                let mut loop_bindings = bindings.clone();
                let mut loop_declared = declared.clone();
                let body = self.branch(
                    &loop_stmt.body,
                    &mut loop_bindings,
                    &mut loop_declared,
                    returns,
                    LoopMode::DoWhile,
                )?;
                StatementKind::DoWhile { body, condition }
            }
            AstStmt::ForStatement(loop_stmt) => {
                let mut locals = bindings.clone();
                let mut local_names = declared.clone();
                let initializer = match &loop_stmt.init {
                    Some(oxc_ast::ast::ForStatementInit::VariableDeclaration(var)) => {
                        Some(Box::new(Statement {
                            span: span(self.path, self.text, var.span),
                            effects: EffectSummary::pure(),
                            kind: self.declaration(var, &mut locals, &mut local_names)?,
                        }))
                    }
                    _ => return Err(
                        "for initializer needs one let/const declaration; existing var/side effects blocked".into(),
                    ),
                };
                let test = loop_stmt
                    .test
                    .as_ref()
                    .ok_or("for without statically known boolean test is not supported")?;
                let condition = self.expression(test, &locals)?;
                if condition.ty != Type::Boolean {
                    return Err("for condition must have statically known boolean type".into());
                }
                let step = match &loop_stmt.update {
                    Some(AstExpr::AssignmentExpression(assignment)) => Some(Box::new(Statement {
                        span: span(self.path, self.text, assignment.span),
                        effects: EffectSummary::pure(),
                        kind: self.assignment(assignment, &locals)?,
                    })),
                    Some(AstExpr::UpdateExpression(update)) => Some(Box::new(Statement {
                        span: span(self.path, self.text, update.span),
                        effects: EffectSummary::pure(),
                        kind: self.update(update, &locals)?,
                    })),
                    _ => {
                        return Err("for update requires lexical = or ++/--".into());
                    }
                };
                let mut body_bindings = locals.clone();
                let mut body_names = local_names.clone();
                let body = self.branch(
                    &loop_stmt.body,
                    &mut body_bindings,
                    &mut body_names,
                    returns,
                    LoopMode::For,
                )?;
                StatementKind::For {
                    initializer,
                    condition: Some(condition),
                    step,
                    body,
                }
            }
            AstStmt::SwitchStatement(switch_stmt) => {
                let discriminant = self.expression(&switch_stmt.discriminant, bindings)?;
                if !matches!(
                    &discriminant.ty,
                    Type::Float { bits: 64 }
                        | Type::Boolean
                        | Type::String {
                            encoding: StringEncoding::Utf16CodeUnits
                        }
                ) {
                    return Err("switch discriminant needs a typed primitive".into());
                }
                let mut cases = Vec::new();
                let mut default = None;
                for case in &switch_stmt.cases {
                    let Some(last) = case.consequent.last() else {
                        return Err(
                            "empty switch case fallthrough requires JS case semantics".into()
                        );
                    };
                    let is_break = match last {
                        AstStmt::BreakStatement(jump) if jump.label.is_none() => true,
                        AstStmt::ReturnStatement(_) => false,
                        _ => return Err(
                            "switch case must terminate in direct break or return; fallthrough blocked"
                                .into(),
                        ),
                    };
                    if case
                        .consequent
                        .iter()
                        .any(|stmt| matches!(stmt, AstStmt::VariableDeclaration(_)))
                    {
                        return Err(
                            "switch lexical case declarations need shared scope analysis".into(),
                        );
                    }
                    let mut locals = bindings.clone();
                    let mut local_names = declared.clone();
                    let statements = if is_break {
                        &case.consequent[..case.consequent.len() - 1]
                    } else {
                        &case.consequent[..]
                    };
                    let lowered = self.body(
                        statements,
                        &mut locals,
                        &mut local_names,
                        returns,
                        LoopMode::None,
                    )?;
                    let action = Statement {
                        span: span(self.path, self.text, case.span),
                        effects: EffectSummary::pure(),
                        kind: StatementKind::Block {
                            statements: lowered,
                        },
                    };
                    if let Some(test) = &case.test {
                        let value = self.expression(test, bindings)?;
                        if value.ty != discriminant.ty {
                            return Err("switch label must have the exact discriminant type".into());
                        }
                        cases.push((value, action));
                    } else if default.replace(action).is_some() {
                        return Err("multiple switch default branches unsupported".into());
                    }
                }
                let mut fallback = default.unwrap_or(Statement {
                    span: span(self.path, self.text, switch_stmt.span),
                    effects: EffectSummary::pure(),
                    kind: StatementKind::Block { statements: vec![] },
                });
                if cases.is_empty() {
                    let temp_name = format!("__rustify_switch_{}", switch_stmt.span.start);
                    if bindings.contains_key(&temp_name) || declared.contains(&temp_name) {
                        return Err(
                            "switch scratch identifier collides with source lexical scope".into(),
                        );
                    }
                    let temp_symbol =
                        SymbolId(format!("{}::{}::{temp_name}", self.path, self.function));
                    StatementKind::Block {
                        statements: vec![
                            Statement {
                                span: span(self.path, self.text, switch_stmt.span),
                                effects: EffectSummary::pure(),
                                kind: StatementKind::Let {
                                    symbol: temp_symbol,
                                    ty: discriminant.ty.clone(),
                                    value: Some(discriminant),
                                    mutable: false,
                                },
                            },
                            fallback,
                        ],
                    }
                } else {
                    let temp_name = format!("__rustify_switch_{}", switch_stmt.span.start);
                    if bindings.contains_key(&temp_name) || declared.contains(&temp_name) {
                        return Err(
                            "switch scratch identifier collides with source lexical scope".into(),
                        );
                    }
                    let temp_symbol =
                        SymbolId(format!("{}::{}::{temp_name}", self.path, self.function));
                    let switch_span = span(self.path, self.text, switch_stmt.span);
                    let ty = discriminant.ty.clone();
                    let temp_ref = Expression {
                        span: switch_span.clone(),
                        ty: ty.clone(),
                        effects: EffectSummary::pure(),
                        kind: ExpressionKind::Reference {
                            symbol: temp_symbol.clone(),
                        },
                    };
                    for (test, returned) in cases.into_iter().rev() {
                        let condition = Expression {
                            span: switch_span.clone(),
                            ty: Type::Boolean,
                            effects: EffectSummary::pure(),
                            kind: ExpressionKind::Binary {
                                operator: BinaryOperator::StrictEqual,
                                left: Box::new(temp_ref.clone()),
                                right: Box::new(test),
                            },
                        };
                        fallback = Statement {
                            span: switch_span.clone(),
                            effects: EffectSummary::pure(),
                            kind: StatementKind::If {
                                condition,
                                then_branch: vec![returned],
                                else_branch: vec![fallback],
                            },
                        };
                    }
                    declared.insert(temp_name.clone());
                    bindings.insert(
                        temp_name,
                        Binding {
                            symbol: temp_symbol.clone(),
                            ty: ty.clone(),
                            mutable: false,
                            const_array_len: None,
                            fresh_mutable_array: false,
                            const_primitive_object: false,
                            const_noncapturing_lambda: false,
                        },
                    );
                    StatementKind::Block {
                        statements: vec![
                            Statement {
                                span: switch_span,
                                effects: EffectSummary::pure(),
                                kind: StatementKind::Let {
                                    symbol: temp_symbol,
                                    ty,
                                    value: Some(discriminant),
                                    mutable: false,
                                },
                            },
                            fallback,
                        ],
                    }
                }
            }
            AstStmt::IfStatement(ifs) => {
                let condition = self.expression(&ifs.test, bindings)?;
                if condition.ty != Type::Boolean {
                    return Err(
                        "JS truthiness needs explicit semantic lowering; if requires boolean"
                            .into(),
                    );
                }
                let mut yes_env = bindings.clone();
                let mut no_env = bindings.clone();
                let mut yes_decl = declared.clone();
                let mut no_decl = declared.clone();
                let then_branch = self.branch(
                    &ifs.consequent,
                    &mut yes_env,
                    &mut yes_decl,
                    returns,
                    loop_mode,
                )?;
                let else_branch = match &ifs.alternate {
                    Some(alternate) => {
                        self.branch(alternate, &mut no_env, &mut no_decl, returns, loop_mode)?
                    }
                    None => Vec::new(),
                };
                StatementKind::If {
                    condition,
                    then_branch,
                    else_branch,
                }
            }
            _ => {
                return Err(
                    "unsupported statement: for/do/switch/try/IO needs semantic lowering".into(),
                );
            }
        };
        Ok(Statement {
            span: span(self.path, self.text, stmt.span()),
            effects: EffectSummary::pure(),
            kind,
        })
    }

    fn branch(
        &self,
        stmt: &AstStmt<'_>,
        bindings: &mut BTreeMap<String, Binding>,
        declared: &mut BTreeSet<String>,
        returns: &Type,
        loop_mode: LoopMode,
    ) -> Result<Vec<Statement>, String> {
        match stmt {
            AstStmt::BlockStatement(block) => {
                self.body(&block.body, bindings, declared, returns, loop_mode)
            }
            _ => Ok(vec![
                self.statement(stmt, bindings, declared, returns, loop_mode)?,
            ]),
        }
    }

    fn body(
        &self,
        statements: &[AstStmt<'_>],
        bindings: &mut BTreeMap<String, Binding>,
        declared: &mut BTreeSet<String>,
        returns: &Type,
        loop_mode: LoopMode,
    ) -> Result<Vec<Statement>, String> {
        let mut result = Vec::new();
        for stmt in statements {
            result.push(self.statement(stmt, bindings, declared, returns, loop_mode)?);
        }
        Ok(result)
    }
}

fn mutable_array_reference_in(expr: &Expression, mutated: &BTreeSet<SymbolId>) -> bool {
    match &expr.kind {
        ExpressionKind::Reference { symbol } => mutated.contains(symbol),
        ExpressionKind::Literal { .. } => false,
        ExpressionKind::Unary { operand, .. }
        | ExpressionKind::NumericIntrinsic { value: operand, .. }
        | ExpressionKind::NumericPredicate { value: operand, .. }
        | ExpressionKind::NullableSome { value: operand } => {
            mutable_array_reference_in(operand, mutated)
        }
        ExpressionKind::Binary { left, right, .. }
        | ExpressionKind::Index {
            target: left,
            index: right,
        } => {
            mutable_array_reference_in(left, mutated) || mutable_array_reference_in(right, mutated)
        }
        ExpressionKind::Call { callee, arguments } => {
            mutable_array_reference_in(callee, mutated)
                || arguments
                    .iter()
                    .any(|value| mutable_array_reference_in(value, mutated))
        }
        ExpressionKind::Array { elements } => elements
            .iter()
            .any(|value| mutable_array_reference_in(value, mutated)),
        ExpressionKind::NumericAggregate { values, .. } => values
            .iter()
            .any(|value| mutable_array_reference_in(value, mutated)),
        ExpressionKind::Lambda { value, .. } => mutable_array_reference_in(value, mutated),
        ExpressionKind::ArrayMap { target, callback }
        | ExpressionKind::ArrayFilter { target, callback } => {
            mutable_array_reference_in(target, mutated)
                || mutable_array_reference_in(callback, mutated)
        }
        ExpressionKind::ArrayPredicate {
            target, callback, ..
        } => {
            mutable_array_reference_in(target, mutated)
                || mutable_array_reference_in(callback, mutated)
        }
        ExpressionKind::ArrayReduce {
            target,
            callback,
            initial,
        } => {
            mutable_array_reference_in(target, mutated)
                || mutable_array_reference_in(callback, mutated)
                || mutable_array_reference_in(initial, mutated)
        }
        ExpressionKind::TypeOf { value } => {
            !matches!(&value.kind, ExpressionKind::Reference { symbol } if mutated.contains(symbol))
                && mutable_array_reference_in(value, mutated)
        }
        ExpressionKind::Object { properties } => properties
            .iter()
            .any(|property| mutable_array_reference_in(&property.value, mutated)),
        ExpressionKind::Field { target, name } if name == "length" => {
            !matches!(&target.kind, ExpressionKind::Reference { symbol } if mutated.contains(symbol))
                && mutable_array_reference_in(target, mutated)
        }
        ExpressionKind::ArrayIncludes { target, value }
        | ExpressionKind::ArrayIndexOf { target, value }
        | ExpressionKind::ArrayConcat { target, value }
        | ExpressionKind::ArrayJoin {
            target,
            separator: value,
        } => {
            (!matches!(&target.kind, ExpressionKind::Reference { symbol } if mutated.contains(symbol))
                && mutable_array_reference_in(target, mutated))
                || mutable_array_reference_in(value, mutated)
        }
        ExpressionKind::ArraySlice { target, .. } => {
            !matches!(&target.kind, ExpressionKind::Reference { symbol } if mutated.contains(symbol))
                && mutable_array_reference_in(target, mutated)
        }
        ExpressionKind::Conditional {
            condition,
            consequent,
            alternate,
        } => {
            mutable_array_reference_in(condition, mutated)
                || mutable_array_reference_in(consequent, mutated)
                || mutable_array_reference_in(alternate, mutated)
        }
        ExpressionKind::Field { target, .. }
        | ExpressionKind::Await { value: target }
        | ExpressionKind::Utf16CharAt { target, .. }
        | ExpressionKind::Utf16CharCodeAt { target, .. }
        | ExpressionKind::Utf16Repeat { target, .. }
        | ExpressionKind::Utf16Trim { target, .. }
        | ExpressionKind::Utf16Slice { target, .. } => mutable_array_reference_in(target, mutated),
        ExpressionKind::Utf16Includes { target, value }
        | ExpressionKind::Utf16StartsWith { target, value }
        | ExpressionKind::Utf16EndsWith { target, value }
        | ExpressionKind::Utf16IndexOf { target, value }
        | ExpressionKind::Utf16Pad {
            target,
            padding: value,
            ..
        } => {
            mutable_array_reference_in(target, mutated)
                || mutable_array_reference_in(value, mutated)
        }
        ExpressionKind::Unsupported { .. } => true,
    }
}

fn ensure_owned_array_mutations(body: &[Statement]) -> Result<(), String> {
    let mut mutated = BTreeSet::new();
    collect_mutated_arrays(body, &mut mutated);
    fn examine(stmts: &[Statement], mutated: &BTreeSet<SymbolId>) -> Result<(), String> {
        for stmt in stmts {
            let bad = match &stmt.kind {
                StatementKind::Let { symbol, ty, value, mutable } => {
                    if mutated.contains(symbol)
                        && (!*mutable || !matches!(ty, Type::Array { .. })
                            || !matches!(value.as_ref().map(|v| &v.kind), Some(ExpressionKind::Array { .. })))
                    {
                        return Err("mutated array is not a fresh local let literal".into());
                    }
                    value.as_ref().is_some_and(|v| mutable_array_reference_in(v, mutated))
                }
                StatementKind::Assign { target, value } =>
                    mutable_array_reference_in(target, mutated)
                        || mutable_array_reference_in(value, mutated),
                StatementKind::ArraySpliceDelete { target, .. } => {
                    if !matches!(&target.kind, ExpressionKind::Reference { symbol } if mutated.contains(symbol)) {
                        return Err("splice target must be exclusively owned".into());
                    }
                    false
                }
                StatementKind::ArrayCopyWithin { target, .. } => {
                    if !matches!(&target.kind, ExpressionKind::Reference { symbol } if mutated.contains(symbol)) {
                        return Err("copyWithin target lacks exclusive lexical ownership".into());
                    }
                    false
                }
                StatementKind::ArrayPushMany { target, values } => {
                    if !matches!(&target.kind, ExpressionKind::Reference { symbol } if mutated.contains(symbol)) {
                        return Err("multi-push requires proven owned lexical receiver".into());
                    }
                    values.iter().any(|value| mutable_array_reference_in(value, mutated))
                }
                StatementKind::ArrayMutate { target, argument, .. } => {
                    if !matches!(&target.kind, ExpressionKind::Reference { symbol } if mutated.contains(symbol)) {
                        return Err("unproven local array mutation target".into());
                    }
                    argument.as_ref().is_some_and(|v| mutable_array_reference_in(v, mutated))
                }
                StatementKind::Return { value } => value.as_ref().is_some_and(|v| {
                    !matches!(&v.kind, ExpressionKind::Reference { symbol } if mutated.contains(symbol))
                        && mutable_array_reference_in(v, mutated)
                }),
                StatementKind::If { condition, then_branch, else_branch } => {
                    examine(then_branch, mutated)?;
                    examine(else_branch, mutated)?;
                    mutable_array_reference_in(condition, mutated)
                }
                StatementKind::While { condition, body } |
                StatementKind::DoWhile { condition, body } => {
                    examine(body, mutated)?;
                    mutable_array_reference_in(condition, mutated)
                }
                StatementKind::ForOf { source, body, .. } => {
                    examine(body, mutated)?;
                    mutable_array_reference_in(source, mutated)
                }
                StatementKind::For { initializer, condition, step, body } => {
                    examine(body, mutated)?;
                    for part in initializer.iter().chain(step.iter()) {
                        examine(std::slice::from_ref(part.as_ref()), mutated)?;
                    }
                    condition.as_ref().is_some_and(|v| mutable_array_reference_in(v, mutated))
                }
                StatementKind::Block { statements } => {
                    examine(statements, mutated)?;
                    false
                }
                _ => true,
            };
            if bad {
                return Err(
                    "mutable JS array may escape/alias; native Vec copy would change semantics"
                        .into(),
                );
            }
        }
        Ok(())
    }
    if !mutated.is_empty() {
        examine(body, &mutated)?;
    }
    Ok(())
}

fn collect_mutated_arrays(body: &[Statement], out: &mut BTreeSet<SymbolId>) {
    for stmt in body {
        match &stmt.kind {
            StatementKind::ArrayMutate { target, .. }
            | StatementKind::ArrayPushMany { target, .. }
            | StatementKind::ArrayCopyWithin { target, .. }
            | StatementKind::ArraySpliceDelete { target, .. } => {
                if let ExpressionKind::Reference { symbol } = &target.kind {
                    out.insert(symbol.clone());
                }
            }
            StatementKind::If {
                then_branch,
                else_branch,
                ..
            } => {
                collect_mutated_arrays(then_branch, out);
                collect_mutated_arrays(else_branch, out);
            }
            StatementKind::While { body, .. }
            | StatementKind::DoWhile { body, .. }
            | StatementKind::ForOf { body, .. }
            | StatementKind::Block { statements: body } => collect_mutated_arrays(body, out),
            StatementKind::For {
                initializer,
                step,
                body,
                ..
            } => {
                for part in initializer.iter().chain(step.iter()) {
                    collect_mutated_arrays(std::slice::from_ref(part.as_ref()), out);
                }
                collect_mutated_arrays(body, out);
            }
            _ => {}
        }
    }
}

fn ends_with_unconditional_jump(body: &[Statement]) -> bool {
    match body.last().map(|statement| &statement.kind) {
        Some(StatementKind::Break | StatementKind::Continue | StatementKind::Return { .. }) => true,
        Some(StatementKind::Block { statements }) => ends_with_unconditional_jump(statements),
        Some(StatementKind::If {
            then_branch,
            else_branch,
            ..
        }) => {
            ends_with_unconditional_jump(then_branch) && ends_with_unconditional_jump(else_branch)
        }
        _ => false,
    }
}

fn returns_on_all_paths(body: &[Statement]) -> bool {
    match body.last().map(|s| &s.kind) {
        Some(StatementKind::Return { .. }) => true,
        Some(StatementKind::Block { statements }) => returns_on_all_paths(statements),
        Some(StatementKind::If {
            then_branch,
            else_branch,
            ..
        }) => returns_on_all_paths(then_branch) && returns_on_all_paths(else_branch),
        _ => false,
    }
}

#[must_use]
pub fn lower_typed_ts(path: &str, text: &str) -> StructuredReport {
    lower_typed_ts_with_imports(path, text, &[], &[], &[])
}

pub(crate) fn scan_typed_export_signatures(
    path: &str,
    text: &str,
) -> Result<BTreeMap<String, Signature>, String> {
    let mode = SourceType::from_path(path).map_err(|_| "unsupported TypeScript source path")?;
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, text, mode).parse();
    if !parsed.diagnostics.is_empty() {
        return Err(format!(
            "Oxc parser reported {} diagnostics",
            parsed.diagnostics.len()
        ));
    }
    let mut signatures = BTreeMap::new();
    for statement in &parsed.program.body {
        let declared = match statement {
            AstStmt::ExportDeclaration(export) => {
                if let Declaration::FunctionDeclaration(function) = &export.declaration {
                    Some((function.as_ref(), false))
                } else {
                    None
                }
            }
            AstStmt::ExportDefaultDeclaration(export) => {
                if let ExportDefaultDeclarationKind::FunctionDeclaration(function) =
                    &export.declaration
                {
                    Some((function.as_ref(), true))
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some((function, is_default)) = declared {
            let signature = typed_signature(path, function, text)?;
            let exported_name = if is_default {
                "default"
            } else {
                signature.name.as_str()
            };
            if signatures
                .insert(exported_name.to_owned(), signature)
                .is_some()
            {
                return Err("duplicate exported function signature".into());
            }
        }
    }
    Ok(signatures)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ResolvedReexport {
    pub specifier: String,
    pub imported: String,
    pub exported: String,
}

pub(crate) fn lower_typed_ts_with_imports(
    path: &str,
    text: &str,
    imports: &[ResolvedImport],
    reexports: &[ResolvedReexport],
    star_reexports: &[String],
) -> StructuredReport {
    let mut result = StructuredReport {
        schema: STRUCTURED_SCHEMA.into(),
        source: path.into(),
        functions: vec![],
        blockers: vec![],
        verified_against_original: false,
    };
    if !matches!(
        Path::new(path).extension().and_then(|s| s.to_str()),
        Some("ts" | "mts" | "cts")
    ) {
        result.blockers.push(Unsupported {
            span: SourceSpan {
                file: path.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "source".into(),
            reason: "requires a typed TypeScript source file; untyped JS needs inference".into(),
        });
        return result;
    }
    let Ok(mode) = SourceType::from_path(path) else {
        return result;
    };
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, text, mode).parse();
    if !parsed.diagnostics.is_empty() {
        result.blockers.push(Unsupported {
            span: SourceSpan {
                file: path.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "parser".into(),
            reason: format!(
                "Oxc parser reported {} diagnostics",
                parsed.diagnostics.len()
            ),
        });
        return result;
    }
    let mut signatures = BTreeMap::new();
    let mut consumed_imports = BTreeSet::new();
    let mut declared_namespaces = BTreeSet::new();
    let mut consumed_reexports = BTreeSet::new();
    let mut consumed_star_reexports = BTreeSet::new();
    for stmt in &parsed.program.body {
        let declared = match stmt {
            AstStmt::ExportDeclaration(export) => {
                if let Declaration::FunctionDeclaration(function) = &export.declaration {
                    Some(function.as_ref())
                } else {
                    None
                }
            }
            AstStmt::ExportDefaultDeclaration(export) => {
                if let ExportDefaultDeclarationKind::FunctionDeclaration(function) =
                    &export.declaration
                {
                    Some(function.as_ref())
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some(function) = declared {
            match typed_signature(path, function, text) {
                Ok(signature) if signatures.contains_key(&signature.name) => {
                    result.blockers.push(Unsupported {
                        span: span(path, text, function.span),
                        construct: signature.name,
                        reason: "duplicate exported function name".into(),
                    });
                }
                Ok(signature) => {
                    signatures.insert(signature.name.clone(), signature);
                }
                Err(reason) => result.blockers.push(Unsupported {
                    span: span(path, text, function.span),
                    construct: "exported function signature".into(),
                    reason,
                }),
            }
            continue;
        }
        if let AstStmt::ExportAllDeclaration(decl) = stmt {
            let checked = (|| -> Result<(), String> {
                if decl.exported.is_some()
                    || decl.with_clause.is_some()
                    || !matches!(decl.export_kind, ImportOrExportKind::Value)
                {
                    return Err("namespace/attributed/type-only star re-export unsupported".into());
                }
                let source = decl
                    .source
                    .value
                    .as_str()
                    .ok_or("non-static star export specifier")?;
                if star_reexports
                    .iter()
                    .filter(|specifier| specifier.as_str() == source)
                    .count()
                    != 1
                    || !consumed_star_reexports.insert(source.to_owned())
                {
                    return Err(format!(
                        "star re-export from {source:?} has no unique verified contract"
                    ));
                }
                Ok(())
            })();
            if let Err(reason) = checked {
                result.blockers.push(Unsupported {
                    span: span(path, text, stmt.span()),
                    construct: "star re-export declaration".into(),
                    reason,
                });
            }
            continue;
        }
        if let AstStmt::ExportFromDeclaration(decl) = stmt {
            let checked = (|| -> Result<(), String> {
                if decl.with_clause.is_some()
                    || !matches!(decl.export_kind, ImportOrExportKind::Value)
                    || decl.specifiers.is_empty()
                {
                    return Err("empty/attributed/type-only re-export unsupported".into());
                }
                let source = decl
                    .source
                    .value
                    .as_str()
                    .ok_or("non-static re-export specifier")?;
                for item in &decl.specifiers {
                    if !matches!(item.export_kind, ImportOrExportKind::Value) {
                        return Err("type-only re-export binding unsupported".into());
                    }
                    let imported = match &item.local {
                        ModuleExportName::IdentifierName(value) => value.name.as_str(),
                        ModuleExportName::IdentifierReference(value) => value.name.as_str(),
                        ModuleExportName::StringLiteral(_) => {
                            return Err("string-keyed re-export unsupported".into());
                        }
                    };
                    let exported = match &item.exported {
                        ModuleExportName::IdentifierName(value) => value.name.as_str(),
                        ModuleExportName::IdentifierReference(value) => value.name.as_str(),
                        ModuleExportName::StringLiteral(_) => {
                            return Err("string-keyed re-export unsupported".into());
                        }
                    };
                    let found = reexports
                        .iter()
                        .filter(|contract| {
                            contract.specifier == source
                                && contract.imported == imported
                                && contract.exported == exported
                        })
                        .count();
                    if found != 1
                        || !consumed_reexports.insert((source.to_owned(), exported.to_owned()))
                    {
                        return Err(format!(
                            "re-export {exported} from {source:?} has no unique verified binding"
                        ));
                    }
                }
                Ok(())
            })();
            if let Err(reason) = checked {
                result.blockers.push(Unsupported {
                    span: span(path, text, stmt.span()),
                    construct: "re-export declaration".into(),
                    reason,
                });
            }
            continue;
        }
        if let AstStmt::ImportDeclaration(decl) = stmt {
            let import_failure = (|| -> Result<(), String> {
                if decl.phase.is_some()
                    || decl.with_clause.is_some()
                    || !matches!(decl.import_kind, ImportOrExportKind::Value)
                {
                    return Err("import attributes, phases and type imports unsupported".into());
                }
                let source = decl
                    .source
                    .value
                    .as_str()
                    .ok_or("non-static module specifier")?;
                let bindings = decl
                    .specifiers
                    .as_ref()
                    .ok_or("side-effect import unsupported")?;
                if bindings.is_empty() {
                    return Err("empty import still executes its module; unsupported".into());
                }
                for item in bindings {
                    if let ImportDeclarationSpecifier::ImportNamespaceSpecifier(namespace) = item {
                        let local = namespace.local.name.as_str();
                        if !safe_identifier(local)
                            || signatures.contains_key(local)
                            || consumed_imports.contains(local)
                            || !declared_namespaces.insert(local.to_owned())
                        {
                            return Err(format!("duplicate or unsafe namespace binding {local}"));
                        }
                        let prefix = format!("{local}.");
                        let contracts = imports
                            .iter()
                            .filter(|contract| {
                                contract.specifier == source && contract.local.starts_with(&prefix)
                            })
                            .collect::<Vec<_>>();
                        if contracts.is_empty() {
                            return Err(format!(
                                "namespace {local} has no typed exported functions"
                            ));
                        }
                        for contract in contracts {
                            let member = contract
                                .local
                                .strip_prefix(&prefix)
                                .ok_or("invalid namespace member contract")?;
                            if contract.imported != member
                                || (member != "default" && !safe_identifier(member))
                                || !consumed_imports.insert(contract.local.clone())
                                || signatures.contains_key(&contract.local)
                            {
                                return Err(format!(
                                    "namespace {local}.{member} has duplicate/unsafe binding"
                                ));
                            }
                            signatures.insert(
                                contract.local.clone(),
                                Signature {
                                    name: contract.local.clone(),
                                    params: contract
                                        .parameters
                                        .iter()
                                        .enumerate()
                                        .map(|(i, ty)| (format!("arg_{i}"), ty.clone()))
                                        .collect(),
                                    returns: contract.returns.clone(),
                                    symbol: contract.target.clone(),
                                },
                            );
                        }
                        continue;
                    }
                    let (name, local) = match item {
                        ImportDeclarationSpecifier::ImportSpecifier(named) => {
                            if !matches!(named.import_kind, ImportOrExportKind::Value) {
                                return Err("type-only named import unsupported".into());
                            }
                            let ModuleExportName::IdentifierName(imported) = &named.imported else {
                                return Err("non-identifier named import unsupported".into());
                            };
                            (imported.name.as_str(), named.local.name.as_str())
                        }
                        ImportDeclarationSpecifier::ImportDefaultSpecifier(default) => {
                            ("default", default.local.name.as_str())
                        }
                        ImportDeclarationSpecifier::ImportNamespaceSpecifier(_) => {
                            return Err(
                                "namespace member access requires separate static binding".into()
                            );
                        }
                    };
                    if !safe_identifier(local) || (name != "default" && !safe_identifier(name)) {
                        return Err("imported name is not a safe native Rust identifier".into());
                    }
                    let matched = imports
                        .iter()
                        .filter(|import| {
                            import.specifier == source
                                && import.imported == name
                                && import.local == local
                        })
                        .collect::<Vec<_>>();
                    let [contract] = matched.as_slice() else {
                        return Err(format!(
                            "import {name} as {local} from {source:?} is not uniquely resolved"
                        ));
                    };
                    if !consumed_imports.insert(local.to_owned())
                        || signatures.contains_key(local)
                        || declared_namespaces.contains(local)
                    {
                        return Err(format!("duplicate imported/local function name {local}"));
                    }
                    signatures.insert(
                        local.to_owned(),
                        Signature {
                            name: local.to_owned(),
                            params: contract
                                .parameters
                                .iter()
                                .enumerate()
                                .map(|(i, ty)| (format!("arg_{i}"), ty.clone()))
                                .collect(),
                            returns: contract.returns.clone(),
                            symbol: contract.target.clone(),
                        },
                    );
                }
                Ok(())
            })();
            if let Err(reason) = import_failure {
                result.blockers.push(Unsupported {
                    span: span(path, text, stmt.span()),
                    construct: "import declaration".into(),
                    reason,
                });
            }
            continue;
        }
        if !matches!(stmt, AstStmt::EmptyStatement(_)) {
            result.blockers.push(Unsupported {
                span: span(path, text, stmt.span()),
                construct: "top-level".into(),
                reason: "only exported typed functions; imports/globals/modules unsupported".into(),
            });
        }
    }
    for contract in star_reexports {
        if !consumed_star_reexports.contains(contract) {
            result.blockers.push(Unsupported {
                span: SourceSpan {
                    file: path.into(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                construct: "resolved star re-export".into(),
                reason: format!("unrecognized star re-export from {contract:?}"),
            });
        }
    }
    for contract in reexports {
        if !consumed_reexports.contains(&(contract.specifier.clone(), contract.exported.clone())) {
            result.blockers.push(Unsupported {
                span: SourceSpan {
                    file: path.into(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                construct: "resolved re-export".into(),
                reason: format!("unrecognized re-export {}", contract.exported),
            });
        }
    }
    for contract in imports {
        if !consumed_imports.contains(&contract.local) {
            result.blockers.push(Unsupported {
                span: SourceSpan {
                    file: path.into(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                construct: "resolved import".into(),
                reason: format!("unused or unrecognized import contract {}", contract.local),
            });
        }
    }
    for stmt in &parsed.program.body {
        let function = match stmt {
            AstStmt::ExportDeclaration(export) => {
                if let Declaration::FunctionDeclaration(function) = &export.declaration {
                    Some(function.as_ref())
                } else {
                    None
                }
            }
            AstStmt::ExportDefaultDeclaration(export) => {
                if let ExportDefaultDeclarationKind::FunctionDeclaration(function) =
                    &export.declaration
                {
                    Some(function.as_ref())
                } else {
                    None
                }
            }
            _ => None,
        };
        let Some(function) = function else { continue };
        let Some(name) = function.id.as_ref().map(|id| id.name.as_str()) else {
            continue;
        };
        let Some(signature) = signatures.get(name) else {
            continue;
        };
        let lowering = (|| -> Result<Function, String> {
            let inner = function.body.as_ref().ok_or("function body missing")?;
            if !inner.directives.is_empty() {
                return Err("function directives/strict mode require semantic review".into());
            }
            let ctx = Lowerer {
                path,
                text,
                signatures: &signatures,
                function: name,
            };
            let mut bindings = BTreeMap::new();
            let mut declared = BTreeSet::new();
            let parameters = signature
                .params
                .iter()
                .map(|(param, ty)| {
                    declared.insert(param.clone());
                    let symbol = SymbolId(format!("{path}::{name}::{param}"));
                    bindings.insert(
                        param.clone(),
                        Binding {
                            symbol: symbol.clone(),
                            ty: ty.clone(),
                            mutable: false,
                            const_array_len: None,
                            fresh_mutable_array: false,
                            const_primitive_object: false,
                            const_noncapturing_lambda: false,
                        },
                    );
                    Parameter {
                        symbol,
                        name: param.clone(),
                        span: span(path, text, function.span),
                        ty: ty.clone(),
                    }
                })
                .collect();
            let body = ctx.body(
                &inner.statements,
                &mut bindings,
                &mut declared,
                &signature.returns,
                LoopMode::None,
            )?;
            if !returns_on_all_paths(&body) {
                return Err("not all control-flow paths explicitly return".into());
            }
            ensure_owned_array_mutations(&body)?;
            Ok(Function {
                symbol: SymbolId(format!("{path}::{name}::function")),
                name: name.into(),
                span: span(path, text, function.span),
                parameters,
                returns: signature.returns.clone(),
                body,
                is_async: false,
                effects: EffectSummary::pure(),
            })
        })();
        match lowering {
            Ok(f) => result.functions.push(f),
            Err(reason) => result.blockers.push(Unsupported {
                span: span(path, text, function.span),
                construct: name.into(),
                reason,
            }),
        }
    }
    if result.functions.is_empty()
        && result.blockers.is_empty()
        && reexports.is_empty()
        && star_reexports.is_empty()
    {
        result.blockers.push(Unsupported {
            span: SourceSpan {
                file: path.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "module".into(),
            reason: "no supported exported functions".into(),
        });
    }
    result
}

#[must_use]
pub fn lower_pure_js(path: &str, text: &str) -> StructuredReport {
    let mut result = StructuredReport {
        schema: JS_INFERRED_SCHEMA.into(),
        source: path.to_owned(),
        functions: Vec::new(),
        blockers: Vec::new(),
        verified_against_original: false,
    };
    if !matches!(
        Path::new(path).extension().and_then(|s| s.to_str()),
        Some("js" | "mjs")
    ) {
        result.blockers.push(Unsupported {
            span: SourceSpan {
                file: path.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "source".into(),
            reason: "inference currently requires an ES-module .js/.mjs file".into(),
        });
        return result;
    }
    let Ok(mode) = SourceType::from_path(path) else {
        result.blockers.push(Unsupported {
            span: SourceSpan {
                file: path.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "parser".into(),
            reason: "unknown JS source mode".into(),
        });
        return result;
    };
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, text, mode).parse();
    if !parsed.diagnostics.is_empty() {
        result.blockers.push(Unsupported {
            span: SourceSpan {
                file: path.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "parser".into(),
            reason: format!("Oxc JS parser reported {} errors", parsed.diagnostics.len()),
        });
        return result;
    }
    let signatures = BTreeMap::new();
    let mut exported_names = BTreeSet::new();
    for stmt in &parsed.program.body {
        if matches!(stmt, AstStmt::EmptyStatement(_)) {
            continue;
        }
        let lowered = (|| -> Result<Function, String> {
            let AstStmt::ExportDeclaration(export) = stmt else {
                return Err("JS inference rejects side effects, imports and globals".into());
            };
            let Declaration::FunctionDeclaration(func) = &export.declaration else {
                return Err("JS inference needs a named exported function".into());
            };
            let name = func
                .id
                .as_ref()
                .ok_or("anonymous JS function")?
                .name
                .as_str();
            if !safe_identifier(name) || !exported_names.insert(name.to_owned()) {
                return Err("invalid or duplicate JS exported function identifier".into());
            }
            if func.r#async
                || func.generator
                || !func.params.items.is_empty()
                || func.params.rest.is_some()
                || func.type_parameters.is_some()
            {
                return Err(
                    "JS parameter/async type inference needs proven external contract".into(),
                );
            }
            let body = func.body.as_ref().ok_or("missing JS function body")?;
            if !body.directives.is_empty() || body.statements.len() != 1 {
                return Err("JS inference supports only one pure direct return statement".into());
            }
            let AstStmt::ReturnStatement(ret) = &body.statements[0] else {
                return Err("non-return JS side effect or control flow unsupported".into());
            };
            let raw = ret
                .argument
                .as_ref()
                .ok_or("JS function must return a value")?;
            let ctx = Lowerer {
                path,
                text,
                signatures: &signatures,
                function: name,
            };
            let expr = ctx.expression(raw, &BTreeMap::new())?;
            let ty = expr.ty.clone();
            Ok(Function {
                symbol: SymbolId(format!("{path}::{name}::function")),
                name: name.into(),
                span: span(path, text, func.span),
                parameters: Vec::new(),
                returns: ty,
                body: vec![Statement {
                    span: span(path, text, ret.span),
                    effects: EffectSummary::pure(),
                    kind: StatementKind::Return { value: Some(expr) },
                }],
                is_async: false,
                effects: EffectSummary::pure(),
            })
        })();
        match lowered {
            Ok(function) => result.functions.push(function),
            Err(reason) => result.blockers.push(Unsupported {
                span: span(path, text, stmt.span()),
                construct: "JS source".into(),
                reason,
            }),
        }
    }
    if result.functions.is_empty() && result.blockers.is_empty() {
        result.blockers.push(Unsupported {
            span: SourceSpan {
                file: path.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "module".into(),
            reason: "no provably pure no-argument JS exports".into(),
        });
    }
    result
}

fn rust_type(ty: &Type) -> Result<&'static str, String> {
    match ty {
        Type::Float { bits: 64 } => Ok("f64"),
        Type::Boolean => Ok("bool"),
        Type::String {
            encoding: StringEncoding::Utf16CodeUnits,
        } => Ok("Vec<u16>"),
        Type::Array { element } if matches!(element.as_ref(), Type::Float { bits: 64 }) => {
            Ok("Vec<f64>")
        }
        Type::Array { element } if matches!(element.as_ref(), Type::Boolean) => Ok("Vec<bool>"),
        Type::Array { element }
            if matches!(
                element.as_ref(),
                Type::String {
                    encoding: StringEncoding::Utf16CodeUnits
                }
            ) =>
        {
            Ok("Vec<Vec<u16>>")
        }
        Type::Nullable { value } => match value.as_ref() {
            Type::Float { bits: 64 } => Ok("Option<f64>"),
            Type::Boolean => Ok("Option<bool>"),
            Type::String {
                encoding: StringEncoding::Utf16CodeUnits,
            } => Ok("Option<Vec<u16>>"),
            _ => Err("nullable native type requires an exact primitive".into()),
        },
        _ => Err(format!(
            "type requires a Rust native lowering policy: {ty:?}"
        )),
    }
}

fn render_expression(
    expr: &Expression,
    names: &BTreeMap<SymbolId, String>,
) -> Result<String, String> {
    match &expr.kind {
        ExpressionKind::Literal {
            value: Literal::Null,
        } => {
            let Type::Nullable { value } = &expr.ty else {
                return Err("native null requires exact nullable type".into());
            };
            Ok(format!("None::<{}>", rust_type(value)?))
        }
        ExpressionKind::TypeOf { value } => {
            if expr.ty
                != (Type::String {
                    encoding: StringEncoding::Utf16CodeUnits,
                })
            {
                return Err("typeof native result must be a UTF-16 string".into());
            }
            let primitive = |ty: &Type| -> Result<&'static str, String> {
                match ty {
                    Type::Float { bits: 64 } => Ok("number"),
                    Type::Boolean => Ok("boolean"),
                    Type::String {
                        encoding: StringEncoding::Utf16CodeUnits,
                    } => Ok("string"),
                    Type::Array { .. } | Type::Object { .. } => Ok("object"),
                    _ => Err("typeof lacks a known noncallable native type".into()),
                }
            };
            let (category, nullable) = match &value.ty {
                Type::Nullable { value: inner } => {
                    let category = primitive(inner)?;
                    if category == "object" {
                        return Err(
                            "typeof nullable object has unknown null/identity semantics".into()
                        );
                    }
                    (category, true)
                }
                other => (primitive(other)?, false),
            };
            let literal = |text: &str| -> String {
                let units = text
                    .encode_utf16()
                    .map(|unit| format!("{unit}_u16"))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("vec![{units}]")
            };
            let source = match &value.kind {
                ExpressionKind::Reference { symbol } => {
                    let name = names
                        .get(symbol)
                        .ok_or("unmapped typeof lexical reference")?;
                    format!("&{name}")
                }
                _ => render_expression(value, names)?,
            };
            if nullable {
                let positive = literal(category);
                let negative = literal("object");
                Ok(format!(
                    "({{ let __rustify_optional = {source}; if __rustify_optional.is_some() {{ {positive} }} else {{ {negative} }} }})"
                ))
            } else {
                Ok(format!("({{ let _ = {source}; {} }})", literal(category)))
            }
        }
        ExpressionKind::Lambda { parameters, value } => {
            let Type::Function {
                parameters: expected,
                returns,
                is_async: false,
            } = &expr.ty
            else {
                return Err("lambda emitter requires an exact synchronous function type".into());
            };
            if parameters.len() > 4 || parameters.len() != expected.len() || value.ty != **returns {
                return Err("lambda emitter parameter/signature mismatch".into());
            }
            let mut locals = names.clone();
            let mut params = Vec::new();
            let mut seen = BTreeSet::new();
            for (parameter, ty) in parameters.iter().zip(expected.iter()) {
                if parameter.ty != *ty
                    || !safe_identifier(&parameter.name)
                    || !seen.insert(parameter.name.clone())
                {
                    return Err("invalid typed lambda binder".into());
                }
                locals.insert(parameter.symbol.clone(), parameter.name.clone());
                params.push(format!("{}: {}", parameter.name, rust_type(ty)?));
            }
            let body = render_root_expression(value, &locals)?;
            let check = parameters
                .iter()
                .map(|param| format!("let _ = &{};", param.name))
                .collect::<Vec<_>>()
                .join(" ");
            Ok(format!(
                "|{}| -> {} {{ {check} {body} }}",
                params.join(", "),
                rust_type(returns)?
            ))
        }
        ExpressionKind::NullableSome { value } => {
            if !matches!(&expr.ty, Type::Nullable { value: inner } if inner.as_ref() == &value.ty) {
                return Err("Some IR type does not match nullable member".into());
            }
            Ok(format!("Some({})", render_expression(value, names)?))
        }
        ExpressionKind::Literal {
            value: Literal::F64Bits { bits },
        } => Ok(format!("f64::from_bits({bits}_u64)")),
        ExpressionKind::Literal {
            value: Literal::Boolean { value },
        } => Ok(value.to_string()),
        ExpressionKind::Literal {
            value: Literal::Utf16 { units },
        } => Ok(format!(
            "vec![{}]",
            units
                .iter()
                .map(|u| format!("{u}_u16"))
                .collect::<Vec<_>>()
                .join(", ")
        )),
        ExpressionKind::Reference { symbol } => {
            let name = names
                .get(symbol)
                .ok_or("unmapped reference in native emitter")?;
            let owned_sequence = matches!(&expr.ty, Type::String { .. } | Type::Array { .. })
                || matches!(
                    &expr.ty,
                    Type::Nullable { value } if matches!(value.as_ref(), Type::String {
                        encoding: StringEncoding::Utf16CodeUnits
                    })
                );
            let value = if owned_sequence {
                format!("{name}.clone()")
            } else {
                name.clone()
            };
            Ok(value)
        }
        ExpressionKind::Unary { operator, operand } => {
            let inner = render_expression(operand, names)?;
            match operator {
                UnaryOperator::Negate => Ok(format!("(-{inner})")),
                UnaryOperator::Plus => Ok(inner),
                UnaryOperator::LogicalNot if operand.ty == Type::Boolean => {
                    Ok(format!("(!{inner})"))
                }
                _ => Err("unsupported unary operator during emission".into()),
            }
        }
        ExpressionKind::Binary {
            operator,
            left,
            right,
        } => {
            let lhs = render_expression(left, names)?;
            let rhs = render_expression(right, names)?;
            if *operator == BinaryOperator::NullCoalesce {
                if !matches!(&left.ty, Type::Nullable { value } if value.as_ref() == &right.ty)
                    || expr.ty != right.ty
                {
                    return Err("invalid source type for nullish native lowering".into());
                }
                return Ok(format!("(({lhs}).unwrap_or_else(|| {rhs}))"));
            }
            if *operator == BinaryOperator::Add && matches!(expr.ty, Type::String { .. }) {
                return Ok(format!("[({lhs}).as_slice(), ({rhs}).as_slice()].concat()"));
            }
            let symbol = match operator {
                BinaryOperator::Add => "+",
                BinaryOperator::Subtract => "-",
                BinaryOperator::Multiply => "*",
                BinaryOperator::Divide => "/",
                BinaryOperator::Modulo => "%",
                BinaryOperator::GreaterThan => ">",
                BinaryOperator::LessThan => "<",
                BinaryOperator::GreaterOrEqual => ">=",
                BinaryOperator::LessOrEqual => "<=",
                BinaryOperator::StrictEqual => "==",
                BinaryOperator::Equal
                    if left.ty == right.ty
                        && matches!(
                            &left.ty,
                            Type::Float { bits: 64 }
                                | Type::Boolean
                                | Type::String {
                                    encoding: StringEncoding::Utf16CodeUnits
                                }
                        ) =>
                {
                    "=="
                }
                BinaryOperator::NotEqual => "!=",
                BinaryOperator::And if left.ty == Type::Boolean && right.ty == Type::Boolean => {
                    "&&"
                }
                BinaryOperator::Or if left.ty == Type::Boolean && right.ty == Type::Boolean => "||",
                _ => return Err("operator lacks native emitter".into()),
            };
            Ok(format!("({lhs} {symbol} {rhs})"))
        }
        ExpressionKind::ArrayJoin { target, separator } => {
            let expected = Type::String {
                encoding: StringEncoding::Utf16CodeUnits,
            };
            if target.ty
                != (Type::Array {
                    element: Box::new(expected.clone()),
                })
                || separator.ty != expected
                || expr.ty != expected
            {
                return Err("array join IR type mismatch".into());
            }
            let array = render_expression(target, names)?;
            let sep = render_expression(separator, names)?;
            Ok(format!(
                "({{ let (__rustify_items, __rustify_sep) = ({array}, {sep}); \
                 let mut __rustify_joined: Vec<u16> = Vec::new(); \
                 for (__rustify_i, __rustify_item) in __rustify_items.into_iter().enumerate() {{ \
                 if __rustify_i != 0 {{ __rustify_joined.extend_from_slice(&__rustify_sep); }} \
                 __rustify_joined.extend_from_slice(&__rustify_item); \
                 }} __rustify_joined }})"
            ))
        }
        ExpressionKind::Utf16CharCodeAt { target, index } => {
            let string = Type::String {
                encoding: StringEncoding::Utf16CodeUnits,
            };
            if target.ty != string || expr.ty != (Type::Float { bits: 64 }) {
                return Err("charCodeAt IR requires string -> f64".into());
            }
            let receiver = render_expression(target, names)?;
            Ok(format!(
                "({{ let __rustify_units = {receiver}; \
                 __rustify_units.get({index}_usize).map_or(f64::NAN, |unit| f64::from(*unit)) }})"
            ))
        }
        ExpressionKind::Utf16Repeat { target, count } => {
            let string = Type::String {
                encoding: StringEncoding::Utf16CodeUnits,
            };
            if target.ty != string || expr.ty != string || *count > 8 {
                return Err("repeat IR lacks safe static string/count proof".into());
            }
            let receiver = render_expression(target, names)?;
            Ok(format!(
                "({{ let __rustify_units = {receiver}; __rustify_units.repeat({count}_usize) }})"
            ))
        }
        ExpressionKind::Utf16Pad {
            target,
            padding,
            target_length,
            at_start,
        } => {
            let string = Type::String {
                encoding: StringEncoding::Utf16CodeUnits,
            };
            if target.ty != string
                || padding.ty != string
                || expr.ty != string
                || *target_length > 8192
            {
                return Err("pad IR lacks typed/bounded string proof".into());
            }
            let receiver = render_expression(target, names)?;
            let fill = render_expression(padding, names)?;
            let combine = if *at_start {
                "__rustify_padding_units.extend(__rustify_input); __rustify_padding_units"
            } else {
                "__rustify_input.extend(__rustify_padding_units); __rustify_input"
            };
            Ok(format!(
                "({{ let (mut __rustify_input, __rustify_fill) = ({receiver}, {fill}); \
                 let __rustify_need = ({target_length}_usize).saturating_sub(__rustify_input.len()); \
                 if __rustify_need == 0 || __rustify_fill.is_empty() {{ __rustify_input }} \
                 else {{ let mut __rustify_padding_units: Vec<u16> = Vec::with_capacity(__rustify_need); \
                 while __rustify_padding_units.len() < __rustify_need {{ \
                 let __rustify_take = (__rustify_need - __rustify_padding_units.len()).min(__rustify_fill.len()); \
                 __rustify_padding_units.extend_from_slice(&__rustify_fill[..__rustify_take]); \
                 }} {combine} }} }})"
            ))
        }
        ExpressionKind::NumericIntrinsic { operation, value } => {
            if expr.ty != (Type::Float { bits: 64 }) || value.ty != (Type::Float { bits: 64 }) {
                return Err("native Math intrinsic type mismatch".into());
            }
            let source = render_expression(value, names)?;
            let operation = match operation {
                NumericIntrinsic::Abs => "__rustify_num.abs()",
                NumericIntrinsic::Floor => "__rustify_num.floor()",
                NumericIntrinsic::Ceil => "__rustify_num.ceil()",
                NumericIntrinsic::Trunc => "__rustify_num.trunc()",
                NumericIntrinsic::Sqrt => "__rustify_num.sqrt()",
                NumericIntrinsic::Round => {
                    "if !__rustify_num.is_finite() || __rustify_num == 0.0 || __rustify_num.abs() >= 4503599627370496.0_f64 { __rustify_num } else if __rustify_num >= -0.5_f64 && __rustify_num < 0.0_f64 { -0.0_f64 } else { (__rustify_num + 0.5_f64).floor() }"
                }
                NumericIntrinsic::Sign => {
                    "if __rustify_num.is_nan() || __rustify_num == 0.0 { __rustify_num }                      else if __rustify_num > 0.0 { 1.0_f64 } else { -1.0_f64 }"
                }
            };
            Ok(format!(
                "({{ let __rustify_num: f64 = {source}; {operation} }})"
            ))
        }
        ExpressionKind::NumericPredicate { operation, value } => {
            if value.ty != (Type::Float { bits: 64 }) || expr.ty != Type::Boolean {
                return Err("Number predicate native type mismatch".into());
            }
            let input = render_expression(value, names)?;
            let predicate = match operation {
                NumericPredicate::IsFinite => "__rustify_value.is_finite()",
                NumericPredicate::IsNaN => "__rustify_value.is_nan()",
                NumericPredicate::IsInteger => {
                    "__rustify_value.is_finite() && __rustify_value.fract() == 0.0_f64"
                }
                NumericPredicate::IsSafeInteger => {
                    "__rustify_value.is_finite() && __rustify_value.fract() == 0.0_f64 && __rustify_value.abs() <= 9007199254740991.0_f64"
                }
            };
            Ok(format!(
                "({{ let __rustify_value: f64 = {input}; {predicate} }})"
            ))
        }
        ExpressionKind::NumericAggregate { operation, values } => {
            if values.len() > 8
                || values.iter().any(|v| v.ty != (Type::Float { bits: 64 }))
                || expr.ty != (Type::Float { bits: 64 })
            {
                return Err("Math numeric aggregate native type mismatch".into());
            }
            let arguments = values
                .iter()
                .map(|value| render_expression(value, names))
                .collect::<Result<Vec<_>, _>>()?
                .join(", ");
            let size = values.len();
            let (initial, comparison) = match operation {
                NumericAggregate::Max => (
                    "f64::NEG_INFINITY",
                    "__rustify_item > __rustify_result || (__rustify_item == 0.0_f64 && __rustify_result == 0.0_f64 && __rustify_item.is_sign_positive())",
                ),
                NumericAggregate::Min => (
                    "f64::INFINITY",
                    "__rustify_item < __rustify_result || (__rustify_item == 0.0_f64 && __rustify_result == 0.0_f64 && __rustify_item.is_sign_negative())",
                ),
            };
            Ok(format!(
                "({{ let __rustify_values: [f64; {size}] = [{arguments}]; \
                  if __rustify_values.iter().any(|__rustify_item| __rustify_item.is_nan()) {{ f64::NAN }} \
                  else {{ let mut __rustify_result: f64 = {initial}; \
                  for __rustify_item in __rustify_values {{ if {comparison} {{ __rustify_result = __rustify_item; }} }} \
                  __rustify_result }} }})"
            ))
        }
        ExpressionKind::Utf16Trim { target, start, end } => {
            let string = Type::String {
                encoding: StringEncoding::Utf16CodeUnits,
            };
            if target.ty != string || expr.ty != string || !(*start || *end) {
                return Err("native UTF-16 trim shape is invalid".into());
            }
            let receiver = render_expression(target, names)?;
            let trim_start = if *start {
                "while __rustify_begin < __rustify_finish && __rustify_ws(__rustify_units[__rustify_begin]) { __rustify_begin += 1; }"
            } else {
                ""
            };
            let trim_end = if *end {
                "while __rustify_finish > __rustify_begin && __rustify_ws(__rustify_units[__rustify_finish - 1]) { __rustify_finish -= 1; }"
            } else {
                ""
            };
            Ok(format!(
                "({{ let __rustify_units = {receiver}; \
                 let __rustify_ws = |u: u16| matches!(u, \
                 0x0009..=0x000D | 0x0020 | 0x00A0 | 0x1680 | 0x2000..=0x200A | \
                 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000 | 0xFEFF); \
                 let mut __rustify_begin: usize = 0; \
                 let mut __rustify_finish = __rustify_units.len(); \
                 {trim_start} {trim_end} __rustify_units[__rustify_begin..__rustify_finish].to_vec() }})"
            ))
        }
        ExpressionKind::Utf16CharAt { target, index } => {
            let string = Type::String {
                encoding: StringEncoding::Utf16CodeUnits,
            };
            if target.ty != string || expr.ty != string {
                return Err("native UTF-16 charAt type mismatch".into());
            }
            let receiver = render_expression(target, names)?;
            Ok(format!(
                "({{ let __rustify_units = {receiver}; \
                 __rustify_units.get({index}_usize).map(|__rustify_unit| vec![*__rustify_unit]).unwrap_or_default() }})"
            ))
        }
        ExpressionKind::ArraySlice { target, start, end } => {
            if !matches!(target.ty, Type::Array { .. }) || expr.ty != target.ty {
                return Err("array slice IR element/result types disagree".into());
            }
            let receiver = render_expression(target, names)?;
            let end_expr = end.map_or_else(
                || "__rustify_array.len()".to_owned(),
                |n| format!("{n}_usize"),
            );
            Ok(format!(
                "({{ let __rustify_array = {receiver}; \
                 let __rustify_start = ({start}_usize).min(__rustify_array.len()); \
                 let __rustify_end = ({end_expr}).min(__rustify_array.len()).max(__rustify_start); \
                 __rustify_array[__rustify_start..__rustify_end].to_vec() }})"
            ))
        }
        ExpressionKind::ArrayConcat { target, value } => {
            if !matches!(target.ty, Type::Array { .. })
                || target.ty != value.ty
                || expr.ty != target.ty
            {
                return Err("invalid typed array concat IR".into());
            }
            let left = render_expression(target, names)?;
            let right = render_expression(value, names)?;
            Ok(format!(
                "({{ let (mut __rustify_left, __rustify_right) = ({left}, {right}); \
                 __rustify_left.extend(__rustify_right); __rustify_left }})"
            ))
        }
        ExpressionKind::Utf16Slice { target, start, end } => {
            let string = Type::String {
                encoding: StringEncoding::Utf16CodeUnits,
            };
            if target.ty != string || expr.ty != string {
                return Err("invalid UTF-16 slice target/result".into());
            }
            let receiver = render_expression(target, names)?;
            let max_end = end.map_or_else(
                || "__rustify_units.len()".to_owned(),
                |n| format!("{n}_usize"),
            );
            Ok(format!(
                "({{ let __rustify_units = {receiver}; \
                 let __rustify_start = ({start}_usize).min(__rustify_units.len()); \
                 let __rustify_end = ({max_end}).min(__rustify_units.len()).max(__rustify_start); \
                 __rustify_units[__rustify_start..__rustify_end].to_vec() }})"
            ))
        }
        ExpressionKind::Utf16IndexOf { target, value } => {
            let string = Type::String {
                encoding: StringEncoding::Utf16CodeUnits,
            };
            if target.ty != string || value.ty != string || expr.ty != (Type::Float { bits: 64 }) {
                return Err("native string indexOf type contract mismatch".into());
            }
            let haystack = render_expression(target, names)?;
            let needle = render_expression(value, names)?;
            Ok(format!(
                "({{ let (__rustify_units, __rustify_needle) = ({haystack}, {needle}); \
                if __rustify_needle.is_empty() {{ 0.0_f64 }} else {{ \
                __rustify_units.windows(__rustify_needle.len()) \
                .position(|__rustify_part| __rustify_part == __rustify_needle.as_slice()) \
                .map_or(-1.0_f64, |__rustify_index| __rustify_index as f64) }} }})"
            ))
        }
        ExpressionKind::Utf16Includes { target, value }
        | ExpressionKind::Utf16StartsWith { target, value }
        | ExpressionKind::Utf16EndsWith { target, value } => {
            let string = Type::String {
                encoding: StringEncoding::Utf16CodeUnits,
            };
            if target.ty != string || value.ty != string || expr.ty != Type::Boolean {
                return Err("invalid UTF-16 search types during emission".into());
            }
            let haystack = render_expression(target, names)?;
            let needle = render_expression(value, names)?;
            let test = match &expr.kind {
                ExpressionKind::Utf16Includes { .. } => {
                    "__rustify_needle.is_empty() || __rustify_units.windows(__rustify_needle.len()).any(|__rustify_part| __rustify_part == __rustify_needle.as_slice())"
                }
                ExpressionKind::Utf16StartsWith { .. } => {
                    "__rustify_units.starts_with(&__rustify_needle)"
                }
                _ => "__rustify_units.ends_with(&__rustify_needle)",
            };
            Ok(format!(
                "({{ let (__rustify_units, __rustify_needle) = ({haystack}, {needle}); {test} }})"
            ))
        }
        ExpressionKind::ArrayIndexOf { target, value } => {
            let Type::Array { element } = &target.ty else {
                return Err("native indexOf requires a typed array receiver".into());
            };
            if element.as_ref() != &value.ty || expr.ty != (Type::Float { bits: 64 }) {
                return Err("native indexOf element/return types disagree".into());
            }
            let array = render_expression(target, names)?;
            let needle = render_expression(value, names)?;
            Ok(format!(
                "({{ let (__rustify_items, __rustify_needle) = ({array}, {needle}); \
                 __rustify_items.iter().position(|__rustify_item| __rustify_item == &__rustify_needle)\
                 .map_or(-1.0_f64, |__rustify_index| __rustify_index as f64) }})"
            ))
        }
        ExpressionKind::ArrayIncludes { target, value } => {
            let Type::Array { element } = &target.ty else {
                return Err("native includes target must be an array".into());
            };
            if element.as_ref() != &value.ty || expr.ty != Type::Boolean {
                return Err("native includes mismatched element/result types".into());
            }
            let array = render_expression(target, names)?;
            let needle = render_expression(value, names)?;
            let matches = if element.as_ref() == &(Type::Float { bits: 64 }) {
                "*__rustify_item == __rustify_needle || (__rustify_item.is_nan() && __rustify_needle.is_nan())"
            } else {
                "__rustify_item == &__rustify_needle"
            };
            Ok(format!(
                "({{ let (__rustify_items, __rustify_needle) = ({array}, {needle}); \
                __rustify_items.iter().any(|__rustify_item| {matches}) }})"
            ))
        }
        ExpressionKind::Index { target, index } => {
            let Type::Array { element } = &target.ty else {
                return Err("native indexing requires a typed array target".into());
            };
            let ExpressionKind::Reference { symbol } = &target.kind else {
                return Err("native indexing requires a proven immutable local array".into());
            };
            let ExpressionKind::Literal {
                value: Literal::F64Bits { bits },
            } = &index.kind
            else {
                return Err("native indexing requires a numeric literal".into());
            };
            let n = f64::from_bits(*bits);
            if !n.is_finite()
                || n < 0.0
                || n.fract() != 0.0
                || n >= usize::MAX as f64
                || element.as_ref() != &expr.ty
            {
                return Err("invalid exact array index or result type".into());
            }
            let target_name = names.get(symbol).ok_or("unmapped known array reference")?;
            if matches!(element.as_ref(), Type::Float { bits: 64 } | Type::Boolean) {
                Ok(format!("{target_name}[{}_usize]", n as usize))
            } else {
                Ok(format!("{target_name}[{}_usize].clone()", n as usize))
            }
        }
        ExpressionKind::Object { properties } => {
            let Type::Object { fields } = &expr.ty else {
                return Err("native tuple requires an exact object shape".into());
            };
            if properties.is_empty() || properties.len() > 16 || properties.len() != fields.len() {
                return Err("invalid native tuple shape length".into());
            }
            let mut values = Vec::new();
            for (property, field) in properties.iter().zip(fields.iter()) {
                if property.name != field.name || property.value.ty != field.ty || field.optional {
                    return Err("object field evaluation order/type mismatch".into());
                }
                values.push(render_expression(&property.value, names)?);
            }
            Ok(format!("({},)", values.join(", ")))
        }
        ExpressionKind::Field { target, name } if matches!(&target.ty, Type::Object { .. }) => {
            let Type::Object { fields } = &target.ty else {
                return Err("object field access lost its proven shape".into());
            };
            let index = fields
                .iter()
                .position(|field| field.name == *name && field.ty == expr.ty)
                .ok_or("native field index not proven by object shape")?;
            let ExpressionKind::Reference { symbol } = &target.kind else {
                return Err("object property read requires a local const tuple receiver".into());
            };
            let receiver = names.get(symbol).ok_or("unmapped object receiver")?;
            let access = format!("{receiver}.{index}");
            if matches!(&expr.ty, Type::String { .. }) {
                Ok(format!("{access}.clone()"))
            } else {
                Ok(access)
            }
        }
        ExpressionKind::Field { target, name } if name == "length" => {
            if expr.ty != (Type::Float { bits: 64 })
                || !matches!(
                    &target.ty,
                    Type::String {
                        encoding: StringEncoding::Utf16CodeUnits
                    } | Type::Array { .. }
                )
            {
                return Err("native .length requires an exact array/UTF-16 type".into());
            }
            let receiver = match &target.kind {
                ExpressionKind::Reference { symbol } => names
                    .get(symbol)
                    .ok_or("unresolved .length receiver")?
                    .clone(),
                _ => render_expression(target, names)?,
            };
            Ok(format!("({receiver}).len() as f64"))
        }
        ExpressionKind::Conditional {
            condition,
            consequent,
            alternate,
        } => {
            if condition.ty != Type::Boolean
                || consequent.ty != alternate.ty
                || expr.ty != consequent.ty
            {
                return Err("ill-typed conditional expression cannot be emitted".into());
            }
            Ok(format!(
                "(if {} {{ {} }} else {{ {} }})",
                render_root_expression(condition, names)?,
                render_root_expression(consequent, names)?,
                render_root_expression(alternate, names)?
            ))
        }
        ExpressionKind::ArrayPredicate {
            target,
            callback,
            all,
        } => {
            let Type::Array { element } = &target.ty else {
                return Err("predicate target has no typed array element".into());
            };
            let Type::Function {
                parameters,
                returns,
                is_async: false,
            } = &callback.ty
            else {
                return Err("predicate callback is not a synchronous function".into());
            };
            if parameters.len() != 1
                || parameters[0] != **element
                || **returns != Type::Boolean
                || expr.ty != Type::Boolean
                || !matches!(&callback.kind, ExpressionKind::Lambda { .. })
            {
                return Err("native every/some callback shape disagrees with IR".into());
            }
            let receiver = render_expression(target, names)?;
            let lambda = render_expression(callback, names)?;
            let method = if *all { "all" } else { "any" };
            Ok(format!(
                "({{ let (__rustify_items, __rustify_lambda) = ({receiver}, {lambda}); \
                  __rustify_items.into_iter().{method}(__rustify_lambda) }})"
            ))
        }
        ExpressionKind::ArrayReduce {
            target,
            callback,
            initial,
        } => {
            let Type::Array { element } = &target.ty else {
                return Err("reduce target is not a typed array".into());
            };
            let Type::Function {
                parameters,
                returns,
                is_async: false,
            } = &callback.ty
            else {
                return Err("reduce needs a synchronous typed arrow".into());
            };
            if parameters.len() != 2
                || parameters[0] != initial.ty
                || parameters[1] != **element
                || **returns != initial.ty
                || expr.ty != initial.ty
                || !matches!(&callback.kind, ExpressionKind::Lambda { .. })
            {
                return Err("reduce callback/accumulator type proof mismatch".into());
            }
            let receiver = render_expression(target, names)?;
            let lambda = render_expression(callback, names)?;
            let init = render_expression(initial, names)?;
            Ok(format!(
                "({{ let (__rustify_items, __rustify_lambda, __rustify_initial) = \
                  ({receiver}, {lambda}, {init}); \
                  __rustify_items.into_iter().fold(__rustify_initial, __rustify_lambda) }})"
            ))
        }
        ExpressionKind::ArrayMap { target, callback }
        | ExpressionKind::ArrayFilter { target, callback } => {
            let Type::Array { element } = &target.ty else {
                return Err("map/filter target must be typed native array".into());
            };
            let Type::Array { element: output } = &expr.ty else {
                return Err("map/filter native result must be typed array".into());
            };
            let Type::Function {
                parameters,
                returns,
                is_async: false,
            } = &callback.ty
            else {
                return Err(
                    "map/filter callback must have native synchronous function type".into(),
                );
            };
            if parameters.len() != 1
                || parameters[0] != **element
                || !matches!(&callback.kind, ExpressionKind::Lambda { .. })
            {
                return Err("map/filter native callback is not a pure one-argument arrow".into());
            }
            let is_filter = matches!(&expr.kind, ExpressionKind::ArrayFilter { .. });
            if is_filter {
                if **returns != Type::Boolean || element != output {
                    return Err(
                        "filter must return the original element type from a boolean predicate"
                            .into(),
                    );
                }
            } else if returns.as_ref() != output.as_ref() {
                return Err("map callback return and result element types differ".into());
            }
            let receiver = render_expression(target, names)?;
            let closure = render_expression(callback, names)?;
            let operation = if is_filter {
                if matches!(element.as_ref(), Type::String { .. }) {
                    ".into_iter().filter(|__rustify_item| __rustify_lambda(__rustify_item.clone()))"
                } else {
                    ".into_iter().filter(|__rustify_item| __rustify_lambda(*__rustify_item))"
                }
            } else {
                ".into_iter().map(__rustify_lambda)"
            };
            Ok(format!(
                "({{ let (__rustify_items, __rustify_lambda) = ({receiver}, {closure}); \
                  __rustify_items{operation}.collect::<Vec<_>>() }})"
            ))
        }
        ExpressionKind::Array { elements } => {
            let mut out = Vec::new();
            for el in elements {
                out.push(render_expression(el, names)?);
            }
            Ok(format!("vec![{}]", out.join(", ")))
        }
        ExpressionKind::Call { callee, arguments } => {
            let ExpressionKind::Reference { symbol } = &callee.kind else {
                return Err("dynamic call target cannot be emitted".into());
            };
            let call = names.get(symbol).ok_or("unmapped call target")?;
            let mut args = Vec::new();
            for arg in arguments {
                args.push(render_expression(arg, names)?);
            }
            Ok(format!("{call}({})", args.join(", ")))
        }
        _ => Err("unsupported/unverified IR expression during native emission".into()),
    }
}

fn render_root_expression(
    expr: &Expression,
    names: &BTreeMap<SymbolId, String>,
) -> Result<String, String> {
    let rendered = render_expression(expr, names)?;
    Ok(rendered
        .strip_prefix('(')
        .and_then(|inner| inner.strip_suffix(')'))
        .unwrap_or(&rendered)
        .to_owned())
}

fn render_statements(
    body: &[Statement],
    names: &BTreeMap<SymbolId, String>,
    mutations: &BTreeSet<SymbolId>,
    depth: usize,
    tail_allowed: bool,
) -> Result<String, String> {
    let indent = "    ".repeat(depth);
    let mut out = String::new();

    let folded = if tail_allowed && body.len() >= 2 {
        match (&body[body.len() - 2].kind, &body[body.len() - 1].kind) {
            (
                StatementKind::Let {
                    symbol: declared,
                    value: Some(initializer),
                    ..
                },
                StatementKind::Return {
                    value:
                        Some(Expression {
                            kind: ExpressionKind::Reference { symbol: returned },
                            ..
                        }),
                },
            ) if declared == returned => Some(initializer),
            _ => None,
        }
    } else {
        None
    };

    for (index, stmt) in body.iter().enumerate() {
        let last = index + 1 == body.len();
        let tail = tail_allowed && last;
        if folded.is_some() && index + 2 == body.len() {
            continue;
        }
        if tail {
            if let Some(initializer) = folded {
                out.push_str(&format!(
                    "{indent}{}\n",
                    render_root_expression(initializer, names)?
                ));
                continue;
            }
        }
        match &stmt.kind {
            StatementKind::Break => out.push_str(&format!("{indent}break;\n")),
            StatementKind::Continue => out.push_str(&format!("{indent}continue;\n")),
            StatementKind::Let {
                symbol,
                ty,
                value: Some(value),
                ..
            } => {
                let name = names.get(symbol).ok_or("missing local declaration name")?;
                let mutability = if mutations.contains(symbol) {
                    "mut "
                } else {
                    ""
                };
                if matches!(ty, Type::Object { .. } | Type::Function { .. }) {
                    let expected = match ty {
                        Type::Object { .. } => matches!(&value.kind, ExpressionKind::Object { .. }),
                        Type::Function { .. } => {
                            matches!(&value.kind, ExpressionKind::Lambda { .. })
                        }
                        _ => false,
                    };
                    if !expected || !mutability.is_empty() {
                        return Err(
                            "native object/lambda requires a direct immutable initializer".into(),
                        );
                    }
                    out.push_str(&format!(
                        "{indent}let {name} = {};\n{indent}let _ = &{name};\n",
                        render_expression(value, names)?
                    ));
                } else {
                    out.push_str(&format!(
                        "{indent}let {mutability}{name}: {} = {};\n",
                        rust_type(ty)?,
                        render_root_expression(value, names)?
                    ));
                    if !mutability.is_empty() {
                        out.push_str(&format!("{indent}let _ = &{name};\n"));
                    }
                }
            }
            StatementKind::ArraySpliceDelete {
                target,
                start,
                delete_count,
            } => {
                let ExpressionKind::Reference { symbol } = &target.kind else {
                    return Err("splice target must be lexical array".into());
                };
                if !matches!(&target.ty, Type::Array { .. }) {
                    return Err("splice delete target has unknown type".into());
                }
                let name = names.get(symbol).ok_or("unmapped splice array")?;
                if !mutations.contains(symbol) || name.starts_with("__rustify_splice_") {
                    return Err("splice target ownership or temporary name collision".into());
                }
                out.push_str(&format!(
                    "{indent}{{\n\
                     {indent}    let __rustify_splice_from = ({start}_usize).min({name}.len());\n\
                     {indent}    let __rustify_splice_to = __rustify_splice_from.saturating_add({delete_count}_usize).min({name}.len());\n\
                     {indent}    {name}.drain(__rustify_splice_from..__rustify_splice_to).for_each(drop);\n\
                     {indent}}}\n"
                ));
            }
            StatementKind::ArrayCopyWithin {
                target,
                destination,
                start,
                end,
            } => {
                let ExpressionKind::Reference { symbol } = &target.kind else {
                    return Err("copyWithin target is not a lexical array".into());
                };
                if !matches!(&target.ty, Type::Array { .. }) {
                    return Err("copyWithin native type mismatch".into());
                }
                let name = names.get(symbol).ok_or("unmapped copyWithin array")?;
                if !mutations.contains(symbol) || name.starts_with("__rustify_copy_") {
                    return Err("copyWithin requires a checked mutation name".into());
                }
                let end =
                    end.map_or_else(|| "__rustify_copy_len".to_owned(), |n| format!("{n}_usize"));
                out.push_str(&format!(
                    "{indent}{{\n\
                     {indent}    let __rustify_copy_len = {name}.len();\n\
                     {indent}    let __rustify_copy_to = ({destination}_usize).min(__rustify_copy_len);\n\
                     {indent}    let __rustify_copy_from = ({start}_usize).min(__rustify_copy_len);\n\
                     {indent}    let __rustify_copy_end = ({end}).min(__rustify_copy_len);\n\
                     {indent}    let __rustify_copy_count = __rustify_copy_end.saturating_sub(__rustify_copy_from).min(__rustify_copy_len.saturating_sub(__rustify_copy_to));\n\
                     {indent}    let __rustify_copy_values = {name}[__rustify_copy_from..__rustify_copy_from + __rustify_copy_count].to_vec();\n\
                     {indent}    for (__rustify_copy_offset, __rustify_copy_value) in __rustify_copy_values.into_iter().enumerate() {{\n\
                     {indent}        {name}[__rustify_copy_to + __rustify_copy_offset] = __rustify_copy_value;\n\
                     {indent}    }}\n\
                     {indent}}}\n"
                ));
            }
            StatementKind::ArrayPushMany { target, values } => {
                let ExpressionKind::Reference { symbol } = &target.kind else {
                    return Err("multi-push requires lexical array target".into());
                };
                let Type::Array { element } = &target.ty else {
                    return Err("multi-push requires typed array receiver".into());
                };
                if !(2..=8).contains(&values.len())
                    || values.iter().any(|value| &value.ty != element.as_ref())
                {
                    return Err("multi-push values fail native IR type/arity check".into());
                }
                let name = names.get(symbol).ok_or("unmapped multi-push receiver")?;
                if !mutations.contains(symbol) {
                    return Err("multi-push receiver must be mutable".into());
                }
                let staged = (0..values.len())
                    .map(|i| format!("__rustify_multi_push_arg_{i}"))
                    .collect::<Vec<_>>();
                if staged.iter().any(|candidate| candidate == name) {
                    return Err("array name collides with a generated argument temporary".into());
                }
                let mut rendered = Vec::with_capacity(values.len());
                for value in values {
                    rendered.push(render_expression(value, names)?);
                }
                out.push_str(&format!("{indent}{{\n"));
                out.push_str(&format!(
                    "{indent}    let ({}) = ({});\n",
                    staged.join(", "),
                    rendered.join(", "),
                ));
                for staged_name in staged {
                    out.push_str(&format!("{indent}    {name}.push({staged_name});\n"));
                }
                out.push_str(&format!("{indent}}}\n"));
            }
            StatementKind::ArrayMutate {
                target,
                operation,
                argument,
            } => {
                let ExpressionKind::Reference { symbol } = &target.kind else {
                    return Err("native mutation target not a lexical array".into());
                };
                if !matches!(&target.ty, Type::Array { .. }) {
                    return Err("native mutation target must be a typed array".into());
                }
                let name = names.get(symbol).ok_or("unmapped array mutation name")?;
                if !mutations.contains(symbol) {
                    return Err("array mutation was not marked mutable".into());
                }
                let rendered_argument = argument
                    .as_ref()
                    .map(|value| render_expression(value, names))
                    .transpose()?;
                let statement = match (operation, rendered_argument) {
                    (ArrayMutationOperator::Push, Some(value)) => format!("{name}.push({value});"),
                    (ArrayMutationOperator::Pop, None) => format!("let _ = {name}.pop();"),
                    (ArrayMutationOperator::Reverse, None) => format!("{name}.reverse();"),
                    (ArrayMutationOperator::Shift, None) => {
                        format!("if !{name}.is_empty() {{ let _ = {name}.remove(0); }}")
                    }
                    (ArrayMutationOperator::Unshift, Some(value)) => {
                        format!("{name}.insert(0, {value});")
                    }
                    (ArrayMutationOperator::Fill, Some(value)) => format!("{name}.fill({value});"),
                    _ => return Err("native mutation operation/argument mismatch".into()),
                };
                out.push_str(&format!("{indent}{statement}\n"));
            }
            StatementKind::Assign { target, value } => {
                let ExpressionKind::Reference { symbol } = &target.kind else {
                    return Err("assignment target is not a known symbol".into());
                };
                let name = names.get(symbol).ok_or("unresolved assignment target")?;
                if !mutations.contains(symbol) {
                    return Err("unverified mutation missing from native symbol analysis".into());
                }
                out.push_str(&format!(
                    "{indent}{name} = {};\n",
                    render_root_expression(value, names)?
                ));
            }
            StatementKind::While { condition, body } => {
                out.push_str(&format!(
                    "{indent}while {} {{\n",
                    render_root_expression(condition, names)?
                ));
                out.push_str(&render_statements(
                    body,
                    names,
                    mutations,
                    depth + 1,
                    false,
                )?);
                out.push_str(&format!("{indent}}}\n"));
            }
            StatementKind::Block { statements } => {
                out.push_str(&format!("{indent}{{\n"));
                out.push_str(&render_statements(
                    statements,
                    names,
                    mutations,
                    depth + 1,
                    false,
                )?);
                out.push_str(&format!("{indent}}}\n"));
            }
            StatementKind::DoWhile { body, condition } => {
                out.push_str(&format!("{indent}loop {{\n"));
                out.push_str(&render_statements(
                    body,
                    names,
                    mutations,
                    depth + 1,
                    false,
                )?);
                if !ends_with_unconditional_jump(body) {
                    out.push_str(&format!(
                        "{indent}    if !({}) {{ break; }}\n",
                        render_root_expression(condition, names)?
                    ));
                }
                out.push_str(&format!("{indent}}}\n"));
            }
            StatementKind::ForOf {
                symbol,
                item_type,
                source,
                body,
            } => {
                let Type::Array { element } = &source.ty else {
                    return Err("for-of source must be a native typed array".into());
                };
                if element.as_ref() != item_type {
                    return Err("for-of item type differs from array element type".into());
                }
                let name = names
                    .get(symbol)
                    .ok_or("for-of binding lacks native symbol")?;
                let iterable = render_root_expression(source, names)?;
                out.push_str(&format!(
                    "{indent}for {name} in ({iterable}).into_iter() {{\n"
                ));
                out.push_str(&format!("{indent}    let _ = &{name};\n"));
                out.push_str(&render_statements(
                    body,
                    names,
                    mutations,
                    depth + 1,
                    false,
                )?);
                out.push_str(&format!("{indent}}}\n"));
            }
            StatementKind::For {
                initializer: Some(initializer),
                condition: Some(condition),
                step: Some(step),
                body,
            } => {
                out.push_str(&format!("{indent}{{\n"));
                out.push_str(&render_statements(
                    std::slice::from_ref(initializer.as_ref()),
                    names,
                    mutations,
                    depth + 1,
                    false,
                )?);
                out.push_str(&format!(
                    "{indent}    while {} {{\n",
                    render_root_expression(condition, names)?
                ));
                out.push_str(&render_statements(
                    body,
                    names,
                    mutations,
                    depth + 2,
                    false,
                )?);
                if !ends_with_unconditional_jump(body) {
                    out.push_str(&render_statements(
                        std::slice::from_ref(step.as_ref()),
                        names,
                        mutations,
                        depth + 2,
                        false,
                    )?);
                }
                out.push_str(&format!("{indent}    }}\n{indent}}}\n"));
            }
            StatementKind::Return { value: Some(value) } => {
                let expr = render_root_expression(value, names)?;
                if tail {
                    out.push_str(&format!("{indent}{expr}\n"));
                } else {
                    out.push_str(&format!("{indent}return {expr};\n"));
                }
            }
            StatementKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let condition = render_root_expression(condition, names)?;
                out.push_str(&format!("{indent}if {condition} {{\n"));
                let child_tail = tail && !else_branch.is_empty();
                out.push_str(&render_statements(
                    then_branch,
                    names,
                    mutations,
                    depth + 1,
                    child_tail,
                )?);
                out.push_str(&format!("{indent}}}"));
                if !else_branch.is_empty() {
                    out.push_str(" else {\n");
                    out.push_str(&render_statements(
                        else_branch,
                        names,
                        mutations,
                        depth + 1,
                        child_tail,
                    )?);
                    out.push_str(&format!("{indent}}}"));
                }
                out.push('\n');
            }
            _ => return Err("statement lacks verified native emission".into()),
        }
    }
    Ok(out)
}

fn collect_names(body: &[Statement], names: &mut BTreeMap<SymbolId, String>) -> Result<(), String> {
    for stmt in body {
        match &stmt.kind {
            StatementKind::Let { symbol, .. } => {
                let name = symbol
                    .0
                    .rsplit("::")
                    .next()
                    .ok_or("malformed symbol")?
                    .to_owned();
                if !safe_identifier(&name) {
                    return Err("unsafe variable identifier".into());
                }
                names.insert(symbol.clone(), name);
            }
            StatementKind::If {
                then_branch,
                else_branch,
                ..
            } => {
                collect_names(then_branch, names)?;
                collect_names(else_branch, names)?;
            }
            StatementKind::While { body, .. }
            | StatementKind::DoWhile { body, .. }
            | StatementKind::Block { statements: body } => {
                collect_names(body, names)?;
            }
            StatementKind::ForOf { symbol, body, .. } => {
                let name = symbol
                    .0
                    .rsplit("::")
                    .next()
                    .ok_or("invalid for-of symbol")?
                    .to_owned();
                if !safe_identifier(&name) {
                    return Err("invalid for-of lexical binder".into());
                }
                names.insert(symbol.clone(), name);
                collect_names(body, names)?;
            }
            StatementKind::For {
                initializer,
                step,
                body,
                ..
            } => {
                for stmt in initializer.iter().chain(step.iter()) {
                    collect_names(std::slice::from_ref(stmt.as_ref()), names)?;
                }
                collect_names(body, names)?;
            }
            _ => {}
        }
    }
    Ok(())
}

fn collect_mutations(body: &[Statement], mutated: &mut BTreeSet<SymbolId>) -> Result<(), String> {
    for stmt in body {
        match &stmt.kind {
            StatementKind::Assign { target, .. }
            | StatementKind::ArrayMutate { target, .. }
            | StatementKind::ArrayPushMany { target, .. }
            | StatementKind::ArrayCopyWithin { target, .. }
            | StatementKind::ArraySpliceDelete { target, .. } => {
                let ExpressionKind::Reference { symbol } = &target.kind else {
                    return Err("non-lexical mutation target in IR".into());
                };
                mutated.insert(symbol.clone());
            }
            StatementKind::If {
                then_branch,
                else_branch,
                ..
            } => {
                collect_mutations(then_branch, mutated)?;
                collect_mutations(else_branch, mutated)?;
            }
            StatementKind::While { body, .. }
            | StatementKind::DoWhile { body, .. }
            | StatementKind::ForOf { body, .. }
            | StatementKind::Block { statements: body } => {
                collect_mutations(body, mutated)?;
            }
            StatementKind::For {
                initializer,
                step,
                body,
                ..
            } => {
                for stmt in initializer.iter().chain(step.iter()) {
                    collect_mutations(std::slice::from_ref(stmt.as_ref()), mutated)?;
                }
                collect_mutations(body, mutated)?;
            }
            _ => {}
        }
    }
    Ok(())
}

pub fn emit_native(report: &StructuredReport) -> Result<String, String> {
    let items = emit_native_items(report)?;
    Ok(format!(
        "// Oxc AST -> Rustify universal IR -> native Rust.\n\
         // NOT YET behavior-verified against the original source.\n\
         #![forbid(unsafe_code)]\n\n{items}"
    ))
}

pub fn emit_native_items(report: &StructuredReport) -> Result<String, String> {
    emit_native_items_with_externals(report, &BTreeMap::new())
}

pub(crate) fn emit_native_items_with_externals(
    report: &StructuredReport,
    externals: &BTreeMap<SymbolId, String>,
) -> Result<String, String> {
    if !report.complete() {
        return Err("source has unsupported features; no native output allowed".into());
    }
    if externals.is_empty() {
        let universal = report.as_universal_ir();
        let check = validate_project(&universal);
        if !check.ready_for_lowering {
            return Err(format!(
                "universal IR structurally incomplete: {:?}",
                check.diagnostics
            ));
        }
    }
    let mut out = String::new();
    let mut names = externals.clone();
    for function in &report.functions {
        if !safe_identifier(&function.name) {
            return Err("unsafe public function identifier".into());
        }
        names.insert(function.symbol.clone(), function.name.clone());
        for p in &function.parameters {
            if !safe_identifier(&p.name) {
                return Err("unsafe parameter identifier".into());
            }
            names.insert(p.symbol.clone(), p.name.clone());
        }
        collect_names(&function.body, &mut names)?;
    }
    let mut mutations = BTreeSet::new();
    for function in &report.functions {
        collect_mutations(&function.body, &mut mutations)?;
    }
    for function in &report.functions {
        let mut params = Vec::new();
        for param in &function.parameters {
            params.push(format!("{}: {}", param.name, rust_type(&param.ty)?));
        }
        if function.name.chars().any(|c| c.is_ascii_uppercase()) {
            out.push_str("#[allow(non_snake_case)]\n");
        }
        out.push_str(&format!(
            "pub fn {}({}) -> {} {{\n",
            function.name,
            params.join(", "),
            rust_type(&function.returns)?
        ));
        out.push_str(&render_statements(
            &function.body,
            &names,
            &mutations,
            1,
            true,
        )?);
        out.push_str("}\n\n");
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_numeric_remainder_and_boolean_negation_lower_explicitly() {
        let source = "export function remain(x: number, y: number): number { return x % y; }\n\
            export function invert(flag: boolean): boolean { return !flag; }";
        let parsed = lower_typed_ts("r329.ts", source);
        assert!(parsed.complete(), "{:?}", parsed.blockers);
        let native = emit_native(&parsed).expect("typed static emit");
        assert!(native.contains("x % y"));
        assert!(native.contains("!flag"));
        assert!(!native.contains("node"));
    }

    #[test]
    fn js_truthy_not_and_mixed_remainder_are_refused() {
        for source in [
            "export function bad(x: number): boolean { return !x; }",
            "export function bad(x: boolean): number { return x % 2; }",
            "export function bad(x: number): number { return x % true; }",
        ] {
            let parsed = lower_typed_ts("r329-bad.ts", source);
            assert!(
                !parsed.complete(),
                "unsafe implicit coercion accepted: {source}"
            );
            assert!(emit_native(&parsed).is_err());
        }
    }

    #[test]
    fn only_explicit_boolean_logical_operators_short_circuit() {
        let src = "export function positive(x: number): boolean { return x > 0; }\n\
            export function check(flag: boolean, x: number): boolean { return flag && positive(x); }\n\
            export function either(a: boolean, b: boolean): boolean { return a || b; }";
        let report = lower_typed_ts("logical.ts", src);
        assert!(report.complete(), "{:?}", report.blockers);
        let native = emit_native(&report).expect("native boolean short-circuit");
        assert!(native.contains("flag && positive(x)"));
        assert!(native.contains("a || b"));
    }

    #[test]
    fn non_boolean_logical_coalesce_and_truthiness_fail_closed() {
        for src in [
            "export function bad(x: number): number { return x || 1; }",
            "export function bad(x: number): boolean { return x && true; }",
            "export function bad(a: boolean, b: boolean): boolean { return a ?? b; }",
        ] {
            let report = lower_typed_ts("bad-logical.ts", src);
            assert!(
                !report.complete(),
                "unsupported JS semantics accepted: {src}"
            );
        }
    }

    #[test]
    fn typed_ternary_lowers_to_native_if_expression() {
        let source = "export function absolute(x: number): number { return x < 0 ? -x : x; }\n\
            export function choose(flag: boolean, a: string, b: string): string { return flag ? a : b; }";
        let parsed = lower_typed_ts("conditional.ts", source);
        assert!(parsed.complete(), "{:?}", parsed.blockers);
        let output = emit_native(&parsed).expect("typed conditional");
        assert!(output.contains("if x <"));
        assert!(output.contains("if flag {"));
        assert!(output.contains("else {"));
    }

    #[test]
    fn implicit_truthiness_or_union_in_ternary_blocks_output() {
        for source in [
            "export function bad(x: number): number { return x ? 1 : 2; }",
            "export function bad(x: boolean): number { return x ? 1 : 'a'; }",
        ] {
            let report = lower_typed_ts("bad-ternary.ts", source);
            assert!(!report.complete(), "unsafe ternary accepted: {source}");
            assert!(emit_native(&report).is_err());
        }
    }

    #[test]
    fn typed_do_while_preserves_body_before_predicate() {
        let src = "export function atLeastOnce(n: number): number { let value = 0; do { value = value + 1; } while (value < n); return value; }";
        let parsed = lower_typed_ts("do-while.ts", src);
        assert!(parsed.complete(), "{:?}", parsed.blockers);
        let native = emit_native(&parsed).expect("native do while");
        let loop_position = native.find("loop {").expect("loop");
        let assign_position = native.find("value = value +").expect("body");
        let test_position = native.find("if !(value <").expect("post-body predicate");
        assert!(loop_position < assign_position && assign_position < test_position);
    }

    #[test]
    fn do_while_truthiness_and_unproved_jumps_are_blocked() {
        for src in [
            "export function bad(x: number): number { do { x++; } while (x); return x; }",
            "export function bad(x: number): number { outer: do { break outer; } while (x < 2); return x; }",
            "export function bad(x: number): number { do { continue; } while (x < 2); return x; }",
        ] {
            let parsed = lower_typed_ts("bad-do-while.ts", src);
            assert!(
                !parsed.complete(),
                "unsupported source incorrectly accepted: {src}"
            );
        }
    }

    #[test]
    fn nested_lexical_block_preserves_outer_let_mutation_and_return_path() {
        let src = "export function calculate(n: number): number { let total = 1; { total = total + n; const inside = total + 2; total = inside; } return total; }\n\
            export function wrapped(flag: boolean): number { { if (flag) { return 1; } else { return 2; } } }";
        let parsed = lower_typed_ts("r334-block.ts", src);
        assert!(parsed.complete(), "{:?}", parsed.blockers);
        let emitted = emit_native(&parsed).expect("native scoped blocks");
        assert!(emitted.contains("let mut total"));
        assert!(emitted.contains("let inside"));
        assert!(emitted.contains("if flag"));
    }

    #[test]
    fn lexical_block_local_does_not_escape_into_outer_scope() {
        let src = "export function bad(): number { { const hidden = 1; } return hidden; }";
        let parsed = lower_typed_ts("r334-bad.ts", src);
        assert!(!parsed.complete());
        assert!(emit_native(&parsed).is_err());
    }

    #[test]
    fn utf16_and_array_length_lower_to_native_len_without_cloning_locals() {
        let source = "export function units(value: string): number { return value.length; }\n\
            export function elements(value: number[]): number { return value.length; }";
        let parsed = lower_typed_ts("length.ts", source);
        assert!(parsed.complete(), "{:?}", parsed.blockers);
        let rust = emit_native(&parsed).expect("native length");
        assert!(rust.contains("(value).len() as f64"));
        assert!(!rust.contains("value.clone()).len"));
    }

    #[test]
    fn dynamic_or_non_collection_member_is_not_a_length_policy() {
        for src in [
            "export function bad(value: number): number { return value.length; }",
            "export function bad(value: string): number { return value?.length; }",
            "export function bad(value: string): number { return value.foo; }",
        ] {
            let parsed = lower_typed_ts("bad-length.ts", src);
            assert!(!parsed.complete(), "unsafe property access accepted: {src}");
        }
    }

    #[test]
    fn typed_empty_arrays_use_declared_element_type_without_js_runtime() {
        let source = "export function none(): number[] { return []; }\n\
            export function emptyBool(): boolean[] { const items: boolean[] = []; return items; }\n\
            export function emptyText(): string[] { return []; }";
        let parsed = lower_typed_ts("empty-typed.ts", source);
        assert!(parsed.complete(), "{:?}", parsed.blockers);
        let rust = emit_native(&parsed).expect("typed native vec");
        assert!(rust.contains("pub fn none() -> Vec<f64>"));
        assert!(rust.contains("pub fn emptyBool() -> Vec<bool>"));
        assert!(rust.contains("pub fn emptyText() -> Vec<Vec<u16>>"));
        assert!(rust.contains("vec![]"));
    }

    #[test]
    fn untyped_empty_array_stays_blocked() {
        for src in [
            "export function bad(): number[] { const xs = []; return xs; }",
            "export function bad(): number { const xs: number = []; return xs; }",
        ] {
            let report = lower_typed_ts("empty-unknown.ts", src);
            assert!(!report.complete());
        }
    }

    #[test]
    fn same_type_abstract_equality_is_exact_primitive_equality() {
        let src = "export function numbers(x: number, y: number): boolean { return x == y; }\n\
            export function texts(a: string, b: string): boolean { return a != b; }\n\
            export function flags(a: boolean, b: boolean): boolean { return a == b; }";
        let parsed = lower_typed_ts("same-type-equality.ts", src);
        assert!(parsed.complete(), "{:?}", parsed.blockers);
        let rust = emit_native(&parsed).expect("native primitive equality");
        assert!(rust.contains("x == y"));
        assert!(rust.contains("a.clone() != b.clone()"));
    }

    #[test]
    fn cross_type_abstract_equality_requires_js_coercion_and_is_blocked() {
        for src in [
            "export function bad(n: number, s: string): boolean { return n == s; }",
            "export function bad(n: number): boolean { return n == true; }",
            "export function bad(a: number[], b: number[]): boolean { return a == b; }",
        ] {
            let parsed = lower_typed_ts("coercion-equality.ts", src);
            assert!(!parsed.complete(), "unsafe JS equality accepted: {src}");
        }
    }

    #[test]
    fn immutable_literal_array_indexing_has_proven_source_bounds() {
        let src = "export function first(n: number): number { const a = [n, n+1]; return a[0]; }\n\
            export function second(n: number): number { const a = [n, n+1]; return a[1]; }";
        let r = lower_typed_ts("known-index.ts", src);
        assert!(r.complete(), "{:?}", r.blockers);
        let generated = emit_native(&r).expect("native known index");
        assert!(generated.contains("a[0_usize]"));
        assert!(generated.contains("a[1_usize]"));
        assert!(!generated.contains("a[0_usize].clone()"));
    }

    #[test]
    fn dynamic_oob_or_mutable_array_indexing_is_blocked() {
        for src in [
            "export function bad(n: number): number { const a = [1,2]; return a[n]; }",
            "export function bad(): number { const a = [1,2]; return a[2]; }",
            "export function bad(): number { const a = [1,2]; return a[-1]; }",
            "export function bad(): number { let a = [1,2]; return a[0]; }",
            "export function bad(a: number[]): number { return a[0]; }",
        ] {
            let r = lower_typed_ts("unknown-index.ts", src);
            assert!(!r.complete(), "unsound index accepted: {src}");
        }
    }

    #[test]
    fn typed_array_includes_preserves_same_value_zero_policy() {
        let src = "export function hasNumber(n: number): boolean { const a = [1, n]; return a.includes(n); }\n\
            export function hasFlag(flag: boolean): boolean { const a = [true, false]; return a.includes(flag); }";
        let r = lower_typed_ts("includes.ts", src);
        assert!(r.complete(), "{:?}", r.blockers);
        let native = emit_native(&r).expect("array includes Rust");
        assert!(native.contains(".iter().any("));
        assert!(native.contains("is_nan()"));
    }

    #[test]
    fn array_includes_overloads_and_type_coercion_are_blocked() {
        for src in [
            "export function bad(a: number[]): boolean { return a.includes('1'); }",
            "export function bad(a: number[]): boolean { return a.includes(1, 2); }",
            "export function bad(a: boolean[]): boolean { return a.includes(1); }",
        ] {
            let r = lower_typed_ts("bad-includes.ts", src);
            assert!(!r.complete(), "unsupported includes accepted: {src}");
        }
    }

    #[test]
    fn typed_index_of_uses_strict_equality_and_negative_one_absence() {
        let source = "export function find(n: number): number { const a = [1, n]; return a.indexOf(n); }\n\
            export function findText(s: string): number { const a = ['aa','bb']; return a.indexOf(s); }";
        let parsed = lower_typed_ts("array-index-of.ts", source);
        assert!(parsed.complete(), "{:?}", parsed.blockers);
        let code = emit_native(&parsed).expect("native indexOf");
        assert!(code.contains(".iter().position("));
        assert!(code.contains("map_or(-1.0_f64"));
        assert!(!code.contains(".is_nan()"));
    }

    #[test]
    fn index_of_dynamic_overload_or_coercion_is_refused() {
        for source in [
            "export function bad(a: number[]): number { return a.indexOf('1'); }",
            "export function bad(a: number[]): number { return a.indexOf(1, 2); }",
            "export function bad(a: number[]): number { return a.indexOf(); }",
        ] {
            let parsed = lower_typed_ts("bad-array-index-of.ts", source);
            assert!(!parsed.complete(), "unsupported indexOf accepted: {source}");
        }
    }

    #[test]
    fn utf16_string_contains_prefix_and_suffix_do_not_use_utf8_bytes() {
        let source = r#"
            export function has(text: string, query: string): boolean { return text.includes(query); }
            export function begins(text: string, query: string): boolean { return text.startsWith(query); }
            export function ends(text: string, query: string): boolean { return text.endsWith(query); }
        "#;
        let r = lower_typed_ts("utf16-search.ts", source);
        assert!(r.complete(), "{:?}", r.blockers);
        let emitted = emit_native(&r).expect("UTF-16 code unit search");
        assert!(emitted.contains("windows(__rustify_needle.len())"));
        assert!(emitted.contains(".starts_with("));
        assert!(emitted.contains(".ends_with("));
        assert!(emitted.contains("__rustify_needle.is_empty()"));
    }

    #[test]
    fn string_search_non_string_and_dynamic_positions_are_refused() {
        for source in [
            "export function bad(s: string): boolean { return s.includes(1); }",
            "export function bad(s: string, n: number): boolean { return s.startsWith('a', n); }",
            "export function bad(s: string): boolean { return s.endsWith('a', -1); }",
        ] {
            assert!(!lower_typed_ts("bad-utf16.ts", source).complete());
        }
    }

    #[test]
    fn string_index_of_counts_utf16_units_and_empty_needle() {
        let src = "export function first(s: string, needle: string): number { return s.indexOf(needle); }";
        let parsed = lower_typed_ts("string-index-of.ts", src);
        assert!(parsed.complete(), "{:?}", parsed.blockers);
        let native = emit_native(&parsed).expect("UTF-16 string indexOf Rust");
        assert!(native.contains("windows(__rustify_needle.len())"));
        assert!(native.contains("__rustify_needle.is_empty()"));
        assert!(native.contains("-1.0_f64"));
    }

    #[test]
    fn string_index_of_overloads_and_non_strings_block() {
        for src in [
            "export function bad(s: string): number { return s.indexOf(1); }",
            "export function bad(s: string): number { return s.indexOf('a', 2); }",
            "export function bad(s: string): number { return s.indexOf(); }",
        ] {
            assert!(!lower_typed_ts("bad-string-index-of.ts", src).complete());
        }
    }

    #[test]
    fn constant_utf16_slice_emits_bounded_code_unit_slices() {
        let source = r#"
            export function middle(s: string): string { return s.slice(1, 3); }
            export function rest(s: string): string { return s.slice(2); }
            export function all(s: string): string { return s.slice(); }
        "#;
        let parsed = lower_typed_ts("utf16-slice.ts", source);
        assert!(parsed.complete(), "{:?}", parsed.blockers);
        let native = emit_native(&parsed).expect("native UTF-16 slice");
        assert!(native.contains("__rustify_units[__rustify_start..__rustify_end].to_vec()"));
        assert!(native.contains("3_usize"));
    }

    #[test]
    fn dynamic_fractional_negative_and_coerced_slice_bounds_block() {
        for source in [
            "export function bad(s: string, n: number): string { return s.slice(n); }",
            "export function bad(s: string): string { return s.slice(-1); }",
            "export function bad(s: string): string { return s.slice(0.5); }",
            "export function bad(s: string): string { return s.slice('1'); }",
        ] {
            assert!(!lower_typed_ts("bad-utf16-slice.ts", source).complete());
        }
    }

    #[test]
    fn exact_typed_array_concat_preserves_source_and_element_order() {
        let src = r#"
            export function numbers(x: number): number[] {
                const a = [1, x];
                return a.concat([2, x]);
            }
            export function flags(x: boolean): boolean[] {
                const a = [true];
                return a.concat([x]);
            }
        "#;
        let parsed = lower_typed_ts("typed-concat.ts", src);
        assert!(parsed.complete(), "{:?}", parsed.blockers);
        let native = emit_native(&parsed).expect("new Vec concatenation");
        assert!(native.contains(".extend(__rustify_right)"));
    }

    #[test]
    fn concat_requires_an_array_of_exactly_matching_element_type() {
        for src in [
            "export function bad(x: number[]): number[] { return x.concat(3); }",
            "export function bad(x: number[]): number[] { return x.concat([true]); }",
            "export function bad(x: number[]): number[] { return x.concat(); }",
        ] {
            assert!(!lower_typed_ts("bad-concat.ts", src).complete());
        }
    }

    #[test]
    fn typed_array_slice_preserves_clone_order_and_length_clamping() {
        let source = r#"
            export function second(a: number[]): number[] { return a.slice(1, 3); }
            export function rest(a: boolean[]): boolean[] { return a.slice(2); }
            export function all(a: string[]): string[] { return a.slice(); }
        "#;
        let parsed = lower_typed_ts("array-slice.ts", source);
        assert!(parsed.complete(), "{:?}", parsed.blockers);
        let rust = emit_native(&parsed).expect("typed clone slice");
        assert!(rust.contains("__rustify_array[__rustify_start..__rustify_end].to_vec()"));
    }

    #[test]
    fn nonliteral_or_unsupported_array_slice_bounds_block() {
        for source in [
            "export function bad(a: number[], i: number): number[] { return a.slice(i); }",
            "export function bad(a: number[]): number[] { return a.slice(-1); }",
            "export function bad(a: number[]): number[] { return a.slice(0.1); }",
        ] {
            assert!(!lower_typed_ts("bad-array-slice.ts", source).complete());
        }
    }

    #[test]
    fn char_at_preserves_single_utf16_unit_and_empty_out_of_range() {
        let src = r#"
            export function first(s: string): string { return s.charAt(); }
            export function second(s: string): string { return s.charAt(1); }
            export function missing(s: string): string { return s.charAt(999); }
        "#;
        let parsed = lower_typed_ts("char-at.ts", src);
        assert!(parsed.complete(), "{:?}", parsed.blockers);
        let output = emit_native(&parsed).expect("native UTF-16 charAt");
        assert!(output.contains(".get(1_usize)"));
        assert!(output.contains(".unwrap_or_default()"));
    }

    #[test]
    fn char_at_negative_dynamic_and_multiple_arguments_are_blocked() {
        for source in [
            "export function bad(s: string, i: number): string { return s.charAt(i); }",
            "export function bad(s: string): string { return s.charAt(-1); }",
            "export function bad(s: string): string { return s.charAt(0.4); }",
            "export function bad(s: string): string { return s.charAt(1, 2); }",
        ] {
            assert!(!lower_typed_ts("bad-char-at.ts", source).complete());
        }
    }

    #[test]
    fn fresh_lexical_typed_array_push_emits_native_mutation() {
        let source = r#"
            export function extend(x: number): number[] {
                let a = [1, 2];
                a.push(x);
                return a;
            }
        "#;
        let report = lower_typed_ts("mutable-push.ts", source);
        assert!(report.complete(), "{:?}", report.blockers);
        let native = emit_native(&report).expect("mutable native Vec");
        assert!(native.contains("let mut a: Vec<f64>"));
        assert!(native.contains("a.push(x);"));
    }

    #[test]
    fn aliases_parameters_const_and_returned_mutation_values_are_blocked() {
        for source in [
            "export function bad(a: number[]): number[] { a.push(3); return a; }",
            "export function bad(): number[] { const a = [1]; a.push(2); return a; }",
            "export function bad(): number[] { let a = [1]; const b = a; a.push(2); return b; }",
            "export function bad(): number { let a = [1]; return a.push(2); }",
            "export function bad(): number[] { let a = [1]; a = [2]; a.push(3); return a; }",
        ] {
            let report = lower_typed_ts("bad-mutable.ts", source);
            assert!(
                !report.complete(),
                "unsafe mutable alias accepted: {source}"
            );
        }
    }

    #[test]
    fn typed_pop_discarded_result_preserves_empty_and_last_element_semantics() {
        let source = r#"
            export function removeLast(): number[] {
                let a: number[] = [];
                a.pop();
                a.push(5);
                a.pop();
                return a;
            }
            export function retainFirst(flag: boolean): boolean[] {
                let a = [true, flag];
                a.pop();
                return a;
            }
        "#;
        let report = lower_typed_ts("r352-pop.ts", source);
        assert!(report.complete(), "{:?}", report.blockers);
        let rust = emit_native(&report).expect("native pop");
        assert!(rust.contains("let _ = a.pop();"));
        assert!(rust.contains("a.push("));
    }

    #[test]
    fn pop_result_cannot_be_used_or_applied_to_external_arrays() {
        for source in [
            "export function bad(a: number[]): number[] { a.pop(); return a; }",
            "export function bad(): number { let a = [1]; return a.pop(); }",
            "export function bad(): number[] { const a = [1]; a.pop(); return a; }",
            "export function bad(): number[] { let a = [1]; a.pop(0); return a; }",
        ] {
            let report = lower_typed_ts("r352-bad.ts", source);
            assert!(!report.complete(), "unsound pop context accepted: {source}");
        }
    }

    #[test]
    fn reverse_and_shift_only_mutate_exclusive_local_arrays() {
        let source = r#"
            export function reversed(n: number): number[] {
                let a = [1, n, 3];
                a.reverse();
                return a;
            }
            export function dropFirst(n: number): number[] {
                let a = [1, n, 3];
                a.shift();
                return a;
            }
            export function dropFromEmpty(): number[] {
                let a: number[] = [];
                a.shift();
                return a;
            }
        "#;
        let report = lower_typed_ts("r353-reverse-shift.ts", source);
        assert!(report.complete(), "{:?}", report.blockers);
        let code = emit_native(&report).expect("native reverse/shift");
        assert!(code.contains("a.reverse();"));
        assert!(code.contains("if !a.is_empty() { let _ = a.remove(0); }"));
    }

    #[test]
    fn shift_and_reverse_value_observation_or_aliasing_is_rejected() {
        for source in [
            "export function bad(): number[] { let a=[1]; return a.reverse(); }",
            "export function bad(): number { let a=[1]; return a.shift(); }",
            "export function bad(): number[] { let a=[1]; a.shift(1); return a; }",
            "export function bad(): number[] { let a=[1]; const alias=a; a.reverse(); return a; }",
            "export function bad(): number[] { let a=[1]; a.reverse(2); return a; }",
        ] {
            assert!(!lower_typed_ts("r353-bad.ts", source).complete());
        }
    }

    #[test]
    fn typed_unshift_and_fill_preserve_order_and_assignment_semantics() {
        let src = r#"
            export function prepend(x: number): number[] {
                let a = [2, 3];
                a.unshift(x);
                return a;
            }
            export function overwritten(word: string): string[] {
                let a = ['old', 'value'];
                a.fill(word);
                return a;
            }
            export function emptyFill(flag: boolean): boolean[] {
                let a: boolean[] = [];
                a.fill(flag);
                return a;
            }
        "#;
        let report = lower_typed_ts("r354-unshift-fill.ts", src);
        assert!(report.complete(), "{:?}", report.blockers);
        let generated = emit_native(&report).expect("native Vec mutation");
        assert!(generated.contains("a.insert(0, x);"));
        assert!(generated.contains("a.fill(word.clone());"));
    }

    #[test]
    fn unshift_and_fill_reject_mixed_type_or_observed_return() {
        for src in [
            "export function bad(): number[] { let a=[1]; a.unshift('x'); return a; }",
            "export function bad(): number[] { let a=[1]; a.fill('x'); return a; }",
            "export function bad(): number { let a=[1]; return a.unshift(3); }",
            "export function bad(): number[] { let a=[1]; a.fill(3, 0); return a; }",
        ] {
            assert!(!lower_typed_ts("r354-bad.ts", src).complete());
        }
    }

    #[test]
    fn multi_push_snapshots_all_arguments_before_append() {
        let source = r#"
            export function add(n: number): number[] {
                let a = [1];
                a.push(a.length, a.length, n);
                return a;
            }
        "#;
        let report = lower_typed_ts("r355-multi-push.ts", source);
        assert!(report.complete(), "{:?}", report.blockers);
        let code = emit_native(&report).expect("native multi-push with staging");
        assert!(code.contains("let (__rustify_multi_push_arg_0, __rustify_multi_push_arg_1, __rustify_multi_push_arg_2)"));
        assert!(code.contains("a.push(__rustify_multi_push_arg_0);"));
        assert!(code.contains("a.push(__rustify_multi_push_arg_2);"));
    }

    #[test]
    fn multi_push_rejects_wrong_types_and_spread() {
        for source in [
            "export function bad(): number[] { let a=[1]; a.push(2, '3'); return a; }",
            "export function bad(a: number[]): number[] { a.push(1, 2); return a; }",
            "export function bad(): number[] { let a=[1]; a.push(...[2,3]); return a; }",
        ] {
            assert!(!lower_typed_ts("r355-bad.ts", source).complete());
        }
    }

    #[test]
    fn statically_bounded_array_at_allows_negative_literal_offsets() {
        let source = r#"
            export function last(n: number): number {
                const a = [1, n, 3];
                return a.at(-1);
            }
            export function first(n: number): number {
                const a = [1, n, 3];
                return a.at();
            }
        "#;
        let lowered = lower_typed_ts("r357-at.ts", source);
        assert!(lowered.complete(), "{:?}", lowered.blockers);
        let native = emit_native(&lowered).expect("at lowering");
        assert!(native.contains("a[2_usize]"));
        assert!(native.contains("a[0_usize]"));
    }

    #[test]
    fn dynamic_or_out_of_bounds_array_at_is_explicitly_blocked() {
        for source in [
            "export function bad(a: number[]): number { return a.at(0); }",
            "export function bad(): number { const a=[1]; return a.at(-2); }",
            "export function bad(i: number): number { const a=[1]; return a.at(i); }",
            "export function bad(): number { const a=[1]; return a.at(1); }",
        ] {
            let lowered = lower_typed_ts("r357-bad.ts", source);
            assert!(
                !lowered.complete(),
                "unsupported Array.at accepted: {source}"
            );
        }
    }

    #[test]
    fn literal_copy_within_preserves_overlap_and_clamps_bounds() {
        let src = r#"
            export function right(): number[] { let a=[1,2,3,4]; a.copyWithin(1,0,3); return a; }
            export function left(): number[] { let a=[1,2,3,4]; a.copyWithin(0,1,4); return a; }
            export function unchanged(): number[] { let a=[1,2]; a.copyWithin(9,0); return a; }
        "#;
        let lowered = lower_typed_ts("r358-copy-within.ts", src);
        assert!(lowered.complete(), "{:?}", lowered.blockers);
        let generated = emit_native(&lowered).expect("native overlap snapshot");
        assert!(generated.contains("__rustify_copy_values"));
        assert!(generated.contains("saturating_sub("));
    }

    #[test]
    fn copy_within_dynamic_negative_and_external_receiver_are_blocked() {
        for src in [
            "export function bad(a: number[]): number[] { a.copyWithin(0,1); return a; }",
            "export function bad(): number[] { let a=[1]; a.copyWithin(-1,0); return a; }",
            "export function bad(n: number): number[] { let a=[1]; a.copyWithin(n,0); return a; }",
            "export function bad(): number[] { let a=[1]; a.copyWithin(0); return a; }",
        ] {
            assert!(!lower_typed_ts("r358-bad.ts", src).complete());
        }
    }

    #[test]
    fn splice_literal_delete_is_bounded_and_preserves_remaining_values() {
        let source = r#"
            export function middle(): number[] {
                let a = [1,2,3,4];
                a.splice(1,2);
                return a;
            }
            export function beyond(): number[] {
                let a = [1,2];
                a.splice(90,99);
                return a;
            }
        "#;
        let report = lower_typed_ts("r359-splice.ts", source);
        assert!(report.complete(), "{:?}", report.blockers);
        let output = emit_native(&report).expect("splice native deletion");
        assert!(output.contains(".drain(__rustify_splice_from..__rustify_splice_to)"));
        assert!(output.contains("saturating_add"));
    }

    #[test]
    fn splice_overloads_and_aliased_arrays_are_rejected() {
        for source in [
            "export function bad(a: number[]): number[] { a.splice(0,1); return a; }",
            "export function bad(): number[] { let a=[1,2]; a.splice(-1,1); return a; }",
            "export function bad(): number[] { let a=[1,2]; a.splice(0,1,3); return a; }",
            "export function bad(): number[] { let a=[1,2]; const b=a; a.splice(0,1); return a; }",
            "export function bad(i: number): number[] { let a=[1,2]; a.splice(i,1); return a; }",
        ] {
            assert!(!lower_typed_ts("r359-bad.ts", source).complete());
        }
    }

    #[test]
    fn raw_korean_and_supplementary_unicode_literals_keep_js_utf16_units() {
        let source = r#"
            export function greet(): string { return '안녕 🐈'; }
            export function same(): boolean { return '가' === '가'; }
        "#;
        let report = lower_typed_ts("r362-unicode.ts", source);
        assert!(report.complete(), "{:?}", report.blockers);
        let output = emit_native(&report).expect("raw Unicode string should lower");
        let units = "안녕 🐈"
            .encode_utf16()
            .map(|unit| format!("{unit}_u16"))
            .collect::<Vec<_>>()
            .join(", ");
        assert!(output.contains(&format!("vec![{units}]")), "{output}");
        assert!(output.contains("pub fn greet() -> Vec<u16>"));
        assert!(output.contains("pub fn same() -> bool"));
    }

    #[test]
    fn escaped_utf16_strings_include_raw_surrogates_and_line_breaks() {
        let source = r#"
            export function lone(): string { return "\uD800"; }
            export function pair(): string { return "\uD83D\uDC08"; }
            export function unicode(): string { return "\u{1F408}"; }
            export function escaped(): string { return "\x41\n\t"; }
            export function joined(): string { return "\uD800" + "x"; }
        "#;
        let report = lower_typed_ts("r363-escaped.ts", source);
        assert!(report.complete(), "{:?}", report.blockers);
        let rust = emit_native(&report).expect("JS UTF16 escape lowering");
        assert!(rust.contains("vec![55296_u16]"), "{rust}");
        assert!(rust.contains("vec![55357_u16, 56328_u16]"), "{rust}");
        assert!(rust.contains("vec![65_u16, 10_u16, 9_u16]"), "{rust}");
        assert!(rust.contains("pub fn joined() -> Vec<u16>"));
    }

    #[test]
    fn malformed_js_escapes_and_legacy_octal_are_fail_closed() {
        for source in [
            r#"export function bad(): string { return "\xG0"; }"#,
            r#"export function bad(): string { return "\u{110000}"; }"#,
            r#"export function bad(): string { return "\08"; }"#,
            r#"export function bad(): string { return "\9"; }"#,
        ] {
            let report = lower_typed_ts("r363-bad.ts", source);
            assert!(
                !report.complete(),
                "accepted malformed/legacy escape: {source}"
            );
            assert!(emit_native(&report).is_err());
        }
    }

    #[test]
    fn bounded_string_concat_is_ordered_and_type_exact() {
        let source = r#"
            export function join(a: string, b: string, c: string): string {
                return a.concat(b, c);
            }
            export function identity(a: string): string {
                return a.concat();
            }
        "#;
        let report = lower_typed_ts("r366-concat.ts", source);
        assert!(report.complete(), "{:?}", report.blockers);
        let rust = emit_native(&report).expect("string concat native emission");
        assert!(rust.contains("pub fn join(a: Vec<u16>, b: Vec<u16>, c: Vec<u16>)"));
        assert!(rust.matches(".concat()").count() >= 2, "{rust}");
        assert!(rust.contains("pub fn identity(a: Vec<u16>) -> Vec<u16>"));
    }

    #[test]
    fn substring_swaps_reversed_utf16_boundaries() {
        let source = r#"
            export function reversed(s: string): string { return s.substring(4, 1); }
            export function after(s: string): string { return s.substring(2); }
            export function full(s: string): string { return s.substring(); }
            export function empty(s: string): string { return s.substring(20, 20); }
        "#;
        let report = lower_typed_ts("r367-substring.ts", source);
        assert!(report.complete(), "{:?}", report.blockers);
        let rust = emit_native(&report).expect("substring native emission");
        assert!(rust.contains("let __rustify_start = (1_usize)"), "{rust}");
        assert!(rust.contains("let __rustify_end = (4_usize)"), "{rust}");
        assert!(rust.contains("let __rustify_start = (2_usize)"), "{rust}");
        assert!(
            rust.contains("let __rustify_end = (__rustify_units.len())"),
            "{rust}"
        );
    }

    #[test]
    fn string_search_positions_use_clamped_utf16_prefix_suffix() {
        let source = r#"
            export function has(s: string, needle: string): boolean {
                return s.includes(needle, 3);
            }
            export function begins(s: string, needle: string): boolean {
                return s.startsWith(needle, 3);
            }
            export function ends(s: string, needle: string): boolean {
                return s.endsWith(needle, 3);
            }
        "#;
        let report = lower_typed_ts("r368-search-position.ts", source);
        assert!(report.complete(), "{:?}", report.blockers);
        let rust = emit_native(&report).expect("string search position native emission");
        assert!(rust.contains("let __rustify_start = (3_usize)"), "{rust}");
        assert!(rust.contains("let __rustify_end = (3_usize)"), "{rust}");
        assert!(rust.contains(".windows("), "{rust}");
        assert!(rust.contains(".starts_with("), "{rust}");
        assert!(rust.contains(".ends_with("), "{rust}");
    }

    #[test]
    fn unproven_string_coercion_and_dynamic_positions_remain_blocked() {
        for source in [
            "export function bad(s: string): string { return s.concat(4); }",
            "export function bad(s: string): string { return s.concat(true); }",
            "export function bad(s: string, x: number): string { return s.substring(x); }",
            "export function bad(s: string): string { return s.substring(-1); }",
            "export function bad(s: string): string { return s.substring(0, 2.5); }",
            "export function bad(s: string): boolean { return s.includes('a', -1); }",
            "export function bad(s: string, x: number): boolean { return s.startsWith('a', x); }",
            "export function bad(s: string): boolean { return s.endsWith('a', 1.5); }",
            "export function bad(s: string): boolean { return s.includes('a', 9007199254740992); }",
        ] {
            let report = lower_typed_ts("r368-unsupported.ts", source);
            assert!(
                !report.complete(),
                "unexpected semantic acceptance: {source}"
            );
            assert!(emit_native(&report).is_err());
        }
    }

    #[test]
    fn typed_static_math_intrinsics_preserve_sign_and_bits() {
        let src = r#"
            export function math(x: number): number {
                return Math.abs(Math.floor(x)) + Math.ceil(Math.trunc(x));
            }
            export function signed(x: number): number { return Math.sign(x); }
            export function root(x: number): number { return Math.sqrt(x); }
        "#;
        let report = lower_typed_ts("r3-math.ts", src);
        assert!(report.complete(), "{:?}", report.blockers);
        let ir = report.as_universal_ir();
        assert!(validate_project(&ir).ready_for_lowering);
        let rust = emit_native(&report).expect("native f64 math");
        for token in [
            ".abs()",
            ".floor()",
            ".ceil()",
            ".trunc()",
            ".sqrt()",
            ".is_nan()",
        ] {
            assert!(rust.contains(token), "missing {token}: {rust}");
        }
    }

    #[test]
    fn typed_utf16_join_code_unit_read_repeat_pad_and_trim() {
        let src = r#"
            export function join(words: string[], sep: string): string {
                return words.join(sep);
            }
            export function comma(words: string[]): string {
                return words.join();
            }
            export function code(s: string): number { return s.charCodeAt(1); }
            export function repeated(s: string): string { return s.repeat(3); }
            export function left(s: string): string { return s.padStart(8, "가"); }
            export function right(s: string): string { return s.padEnd(8); }
            export function trim(s: string): string { return s.trim(); }
            export function start(s: string): string { return s.trimStart(); }
            export function end(s: string): string { return s.trimEnd(); }
        "#;
        let report = lower_typed_ts("r3-utf16-apis.ts", src);
        assert!(report.complete(), "{:?}", report.blockers);
        assert!(validate_project(&report.as_universal_ir()).ready_for_lowering);
        let rust = emit_native(&report).expect("native UTF16 ops");
        for token in [
            "__rustify_joined",
            "f64::NAN",
            ".repeat(3_usize)",
            "__rustify_padding_units",
            "__rustify_ws",
            "0xFEFF",
        ] {
            assert!(rust.contains(token), "missing {token}: {rust}");
        }
    }

    #[test]
    fn literal_array_spread_retains_primitive_element_order() {
        let src = r#"
            export function spread(): number[] {
                const left = [1, 2];
                const right = [4];
                return [0, ...left, 3, ...right];
            }
            export function single(): string[] {
                const source = ["한", "글"];
                return [...source];
            }
        "#;
        let report = lower_typed_ts("r3-dense-spread.ts", src);
        assert!(report.complete(), "{:?}", report.blockers);
        let rust = emit_native(&report).expect("native dense spread");
        assert!(rust.contains(".extend(__rustify_right)"), "{rust}");
        assert!(rust.contains("pub fn spread() -> Vec<f64>"), "{rust}");
        assert!(rust.contains("pub fn single() -> Vec<Vec<u16>>"), "{rust}");
    }

    #[test]
    fn for_of_over_immutable_dense_literal_safely_mutates_independent_accumulator() {
        let src = r#"
            export function sum(): number {
                const values = [1, 2, 3];
                let total = 0;
                for (const item of values) { total = total + item; }
                return total;
            }
            export function join(): string {
                const values = ["가", "🐈"];
                let result = "";
                for (const word of values) { result = result + word; }
                return result;
            }
        "#;
        let report = lower_typed_ts("r3-for-of.ts", src);
        assert!(report.complete(), "{:?}", report.blockers);
        assert!(validate_project(&report.as_universal_ir()).ready_for_lowering);
        let rust = emit_native(&report).expect("native strict for-of");
        assert!(
            rust.contains("for item in (values.clone()).into_iter()"),
            "{rust}"
        );
        assert!(
            rust.contains("for word in (values.clone()).into_iter()"),
            "{rust}"
        );
        assert!(rust.contains("total ="), "{rust}");
    }

    #[test]
    fn for_of_dynamic_iterators_aliases_and_mutation_targets_are_blocked() {
        for src in [
            "export function bad(arr: number[]): number { let s=0; for (const x of arr) { s=s+x; } return s; }",
            "export function bad(): number { let arr=[1,2]; let s=0; for(const x of arr){s=s+x;} return s; }",
            "export function bad(): number { const arr=[1,2]; let s=0; for(let x of arr){s=s+x;} return s; }",
            "export function bad(): number { const arr=[1,2]; let s=0; outer: for(const x of arr){break outer;} return s; }",
            "export function bad(): number { const arr=[1,2]; let s=0; outer: for(const x of arr){continue outer;} return s; }",
            "export function bad(): number { const arr=[1,2]; let s=0; for(const x of arr){s=x; arr.push(3);} return s; }",
        ] {
            let report = lower_typed_ts("r3-for-of-blocker.ts", src);
            assert!(
                !report.complete(),
                "accepted unsupported iterator semantics: {src}"
            );
            assert!(emit_native(&report).is_err());
        }
    }

    #[test]
    fn typed_switch_evaluates_discriminant_once_with_strict_match() {
        let src = r#"
            export function decide(n: number): string {
                switch (n) {
                    case 1: return "one";
                    case 2: return "two";
                    default: return "other";
                }
            }
            export function flag(b: boolean): number {
                switch (b) {
                    default: return 2;
                    case true: return 1;
                }
            }
        "#;
        let report = lower_typed_ts("r3-switch.ts", src);
        assert!(report.complete(), "{:?}", report.blockers);
        assert!(validate_project(&report.as_universal_ir()).ready_for_lowering);
        let rust = emit_native(&report).expect("native switch");
        assert!(rust.contains("__rustify_switch_"), "{rust}");
        assert!(rust.contains("if __rustify_switch_"), "{rust}");
        assert!(rust.contains("else {"), "{rust}");
    }

    #[test]
    fn default_only_switch_evaluates_discriminant_exactly_once() {
        let src = r#"
            export function identity(n: number): number { return n; }
            export function defaultOnly(n: number): number {
                switch (identity(n)) { default: return 7; }
            }
        "#;
        let report = lower_typed_ts("r3-default-only-switch.ts", src);
        assert!(report.complete(), "{:?}", report.blockers);
        assert!(validate_project(&report.as_universal_ir()).ready_for_lowering);
        let native = emit_native(&report).expect("default-only switch must preserve evaluation");
        assert!(native.contains("= identity(n);"), "{native}");
        assert_eq!(native.matches("identity(n)").count(), 1, "{native}");
    }

    #[test]
    fn inline_literal_only_object_projection_has_no_dynamic_runtime() {
        let src = r#"
            export function count(): number { return ({ count: 7, word: "가" }).count; }
            export function word(): string { return ({ flag: true, text: "\uD800" }).text; }
            export function flag(): boolean { return ({ enabled: true }).enabled; }
        "#;
        let report = lower_typed_ts("r3-static-object.ts", src);
        assert!(report.complete(), "{:?}", report.blockers);
        assert!(validate_project(&report.as_universal_ir()).ready_for_lowering);
        let rust = emit_native(&report).expect("pure literal object projection");
        assert!(rust.contains("pub fn count() -> f64"));
        assert!(rust.contains("pub fn word() -> Vec<u16>"));
        assert!(rust.contains("55296_u16"));
        assert!(rust.contains("pub fn flag() -> bool"));
    }

    #[test]
    fn object_getters_spreads_prototypes_and_effects_do_not_disappear() {
        for src in [
            "export function bad(): number { return ({ a: 1, a: 2 }).a; }",
            "export function bad(): number { return ({ __proto__: null, a: 1 }).a; }",
            "export function bad(): number { return ({ a: 1, ...{b: 2} }).a; }",
            "export function bad(): number { return ({ get a() { return 1; } }).a; }",
            "export function bad(n: number): number { return ({ a: n }).a; }",
            "export function bad(): number { const a = { x: 1 }; const b = a; return b.x; }",
            "export function bad(): number { return ({ a: Math.random(), b: 2 }).b; }",
        ] {
            let report = lower_typed_ts("r3-object-blockers.ts", src);
            assert!(
                !report.complete(),
                "unsupported object semantics accepted: {src}"
            );
        }
    }

    #[test]
    fn dynamic_or_side_effectful_r3_extensions_stay_fail_closed() {
        for src in [
            "export function bad(a: number[]): number[] { return [...a]; }",
            "export function bad(): number[] { let a=[1,2]; return [...a]; }",
            "export function bad(s: string): string { return s.repeat(-1); }",
            "export function bad(s: string): string { return s.repeat(100); }",
            "export function bad(s: string, n: number): string { return s.padEnd(n); }",
            "export function bad(s: string): string { return s.padStart(9000); }",
            "export function bad(a: number[]): string { return a.join(); }",
            "export function bad(s: string): string { return s.trim(1); }",
            "export function bad(s: string): number { return s.charCodeAt(-1); }",
            "export function bad(x: number): number { return Math.abs(x, x); }",
            "export function bad(x: string): number { return Math.sqrt(x); }",
            "export function bad(x: number): number { switch(x) { case 1: return 1; } }",
            "export function bad(x: number): number { switch(x) { case 1: break; default: return 2; } }",
            "export function bad(x: number): number { switch(x) { case 1: return 1; default: return 2; case 3: break; } }",
        ] {
            let report = lower_typed_ts("r3-extended-blockers.ts", src);
            assert!(
                !report.complete(),
                "unsupported source wrongly accepted: {src}"
            );
            assert!(emit_native(&report).is_err());
        }
    }

    #[test]
    fn no_substitution_template_keeps_escaped_surrogate_and_unicode() {
        let tick = char::from(0x60u8);
        let source =
            format!("export function plain(): string {{ return {tick}안녕\\n\\uD800{tick}; }}");
        let report = lower_typed_ts("r364-template.ts", &source);
        assert!(report.complete(), "{:?}", report.blockers);
        let rust = emit_native(&report).expect("native template literal");
        let units = "안녕\n"
            .encode_utf16()
            .chain([0xD800u16])
            .map(|unit| format!("{unit}_u16"))
            .collect::<Vec<_>>()
            .join(", ");
        assert!(rust.contains(&format!("vec![{units}]")), "{rust}");
    }

    #[test]
    fn string_only_template_substitutions_preserve_order_and_utf16() {
        let tick = char::from(0x60u8);
        let dollar = char::from(0x24u8);
        let source = format!(
            "export function render(a: string, b: string): string {{ \
             return {tick}한글{dollar}{{a}}-\\uD800-{dollar}{{b}}!{tick}; }}"
        );
        let report = lower_typed_ts("r365-template.ts", &source);
        assert!(report.complete(), "{:?}", report.blockers);
        let rust = emit_native(&report).expect("typed string interpolation");
        assert!(rust.contains("pub fn render(a: Vec<u16>, b: Vec<u16>) -> Vec<u16>"));
        assert!(rust.contains("a.clone()"));
        assert!(rust.contains("b.clone()"));
        assert!(rust.contains("55296_u16"));
        assert!(rust.matches(".concat()").count() >= 2, "{rust}");
    }

    #[test]
    fn interpolating_numbers_boolean_or_dynamic_call_is_blocked() {
        let tick = char::from(0x60u8);
        let dollar = char::from(0x24u8);
        for interpolation in ["n", "true", "Math.random()"] {
            let source = format!(
                "export function bad(n: number): string {{ \
                 return {tick}x{dollar}{{{interpolation}}}{tick}; }}"
            );
            let report = lower_typed_ts("r365-template-reject.ts", &source);
            assert!(
                !report.complete(),
                "accepted JS template coercion: {interpolation}"
            );
            assert!(emit_native(&report).is_err());
        }
        let tagged = format!("export function bad(): string {{ return String.raw{tick}x{tick}; }}");
        assert!(!lower_typed_ts("r365-tagged.ts", &tagged).complete());
    }

    #[test]
    fn exact_type_only_assertions_erase_without_adding_runtime_casts() {
        let source = r#"
            export function identity(n: number): number {
                const value = n as number;
                return ((value!) satisfies number);
            }
            export function hello(s: string): string {
                return ((s satisfies string) as string);
            }
            export function flags(): boolean[] {
                let a = [true, false] as boolean[];
                return (a! satisfies boolean[]);
            }
        "#;
        let report = lower_typed_ts("r361-static-assertions.ts", source);
        assert!(report.complete(), "{:?}", report.blockers);
        let ir = report.as_universal_ir();
        assert!(validate_project(&ir).ready_for_lowering);
        let rust = emit_native(&report).expect("identity type-only assertions");
        assert!(rust.contains("pub fn identity(n: f64) -> f64"));
        assert!(rust.contains("pub fn hello(s: Vec<u16>) -> Vec<u16>"));
        assert!(rust.contains("pub fn flags() -> Vec<bool>"));
        assert!(!rust.contains("as number"));
        assert!(!rust.contains("satisfies"));
    }

    #[test]
    fn unsafe_or_dynamic_ts_type_assertions_fail_closed() {
        for source in [
            "export function bad(): number { return (true as number); }",
            "export function bad(): number { return (5 as any); }",
            "export function bad(): number { return (5 as unknown as number); }",
            "export function bad(): number { return (5 satisfies string); }",
            "export function bad(): number { return (5 as (number | string)); }",
            "export function bad(): number { return (Math.random() as number); }",
        ] {
            let report = lower_typed_ts("r361-unsafe-assertions.ts", source);
            assert!(
                !report.complete(),
                "accepted unsupported assertion: {source}"
            );
            assert!(emit_native(&report).is_err());
        }
    }

    #[test]
    fn pure_zero_argument_js_literals_infer_static_native_types() {
        let src = "export function answer() {return 21*2;}\n\
            export function hello() {return 'Hi';}\n\
            export function yes() {return true;}\n\
            export function points() {return [1,2,3];}";
        let report = lower_pure_js("demo.js", src);
        assert!(report.complete(), "{:?}", report.blockers);
        assert_eq!(report.functions.len(), 4);
        let project = report.as_universal_ir();
        assert_eq!(project.modules[0].language, SourceLanguage::JavaScript);
        assert!(validate_project(&project).ready_for_lowering);
        let code = emit_native(&report).expect("native js");
        assert!(code.contains("pub fn answer() -> f64"));
        assert!(code.contains("pub fn hello() -> Vec<u16>"));
        assert!(code.contains("pub fn yes() -> bool"));
        assert!(code.contains("pub fn points() -> Vec<f64>"));
    }

    #[test]
    fn js_unknown_parameter_contracts_and_side_effects_are_blocked() {
        for src in [
            "export function double(n) {return n*2;}",
            "export function random() {return Math.random();}",
            "console.log('side effect'); export function foo() {return 3;}",
            "export function foo() {let x=3; return x;}",
        ] {
            let report = lower_pure_js("bad.js", src);
            assert!(!report.complete(), "incorrect JS inference: {src}");
            assert!(emit_native(&report).is_err());
        }
    }

    #[test]
    fn typed_variables_branch_and_static_calls_emit_compilable_rust() {
        let src = "export function double(x: number): number { const n = x * 2; return n; }\n\
            export function classify(x: number): number { let limit = 10; if (x > limit) { return double(x); } else { return 0; } }";
        let report = lower_typed_ts("test.ts", src);
        assert!(report.complete(), "{:?}", report.blockers);
        let output = emit_native(&report).expect("Rust source");
        assert!(output.contains("pub fn double(x: f64) -> f64"));
        assert!(output.contains("pub fn classify(x: f64) -> f64"));
        assert!(output.contains("if x > limit {"));
        assert!(output.contains("double("));
    }

    #[test]
    fn lexical_for_loop_lowers_to_scoped_native_while_with_ordered_step() {
        let src = "export function sum(n: number): number { let total = 0; for (let i = 0; i < n; i = i + 1) { total = total + i; } return total; }";
        let report = lower_typed_ts("for.ts", src);
        assert!(report.complete(), "{:?}", report.blockers);
        let ir = report.as_universal_ir();
        assert!(validate_project(&ir).ready_for_lowering);
        let code = emit_native(&report).expect("native for");
        assert!(code.contains("let mut i: f64"));
        assert!(code.contains("while i < n {"));
        assert!(code.contains("i = i +"));
    }

    #[test]
    fn for_prefix_and_postfix_counter_updates_lower_without_js_vm() {
        for src in [
            "export function sum(n: number): number { let total=0; for(let i=0;i<n;i++){ total=total+i; } return total; }",
            "export function sum(n: number): number { let total=0; for(let i=n;i>0;--i){ total=total+i; } return total; }",
        ] {
            let report = lower_typed_ts("for-update.ts", src);
            assert!(report.complete(), "{:?}", report.blockers);
            let generated = emit_native(&report).expect("native for update");
            assert!(generated.contains("while "));
            assert!(generated.contains("i = i "));
        }
    }

    #[test]
    fn for_scope_and_unsupported_js_steps_are_fail_closed() {
        for src in [
            "export function bad(n: number): number { for (var i=0; i<n; i=i+1) {} return 0; }",
            "export function bad(n: number): number { for (const i=0; i<n; i++) {} return 0; }",
            "export function bad(n: number): number { for (let i=0; i<n; i+=1) {} return 0; }",
            "export function bad(n: number): number { for (let i=0; i; i=i+1) {} return 0; }",
            "export function bad(n: number): number { for (let i=0; i<n; i=i+1) {} return i; }",
        ] {
            let report = lower_typed_ts("for-bad.ts", src);
            assert!(!report.complete(), "incorrectly accepted: {src}");
            assert!(emit_native(&report).is_err());
        }
    }

    #[test]
    fn while_and_lexical_reassignment_lower_as_mutable_ir() {
        let src = "export function steps(n: number): number { let total = 0; let i = 0; while (i < n) { total = total + i; i = i + 1; } return total; }";
        let report = lower_typed_ts("steps.ts", src);
        assert!(report.complete(), "{:?}", report.blockers);
        let code = emit_native(&report).expect("native rust");
        assert!(code.contains("let mut total"));
        assert!(code.contains("let mut i"));
        assert!(code.contains("while i < n {"));
        assert!(code.contains("total = total + i;"));
    }

    #[test]
    fn immutable_or_untyped_mutations_are_rejected() {
        for src in [
            "export function bad(): number { const x = 1; x = 2; return x; }",
            "export function bad(): number { let x = 1; x = '3'; return x; }",
            "export function bad(): number { let x = 1; x += 3; return x; }",
            "export function bad(): number { let x = 1; while (x) { x = 2; } return x; }",
        ] {
            let report = lower_typed_ts("bad.ts", src);
            assert!(!report.complete(), "unexpectedly accepted {src}");
            assert!(emit_native(&report).is_err());
        }
    }

    #[test]
    fn utf16_string_and_typed_arrays_are_native_not_js_vm() {
        let src = "export function greet(name: string): string {const start = 'Hi '; return start + name;}\n\
            export function data(a: number): number[] { const array = [1, 2, a]; return array; }";
        let report = lower_typed_ts("test.ts", src);
        assert!(report.complete(), "{:?}", report.blockers);
        let code = emit_native(&report).expect("Rust source");
        assert!(code.contains("name: Vec<u16>"));
        assert!(code.contains("Vec<f64>"));
        assert!(code.contains(".concat()"));
        assert!(!code.contains("node:"));
    }

    #[test]
    fn dynamic_globals_and_wrong_implicit_casts_are_blocked() {
        for src in [
            "export function bad(x: number): number { return eval('3'); }",
            "export function bad(x: number): number { return x + '2'; }",
            "console.log('side effect'); export function good(x: number): number {return x;}",
            "export function bad(x: number): number { x = 3; return x; }",
            "export function bad(x: number): number { var y = x; return y; }",
        ] {
            let report = lower_typed_ts("bad.ts", src);
            assert!(!report.complete(), "unsafe source accepted: {src}");
            assert!(emit_native(&report).is_err());
        }
    }

    #[test]
    fn utf16_escapes_preserve_unpaired_surrogates_without_utf8_loss() {
        let src = r#"export function surrogate(): string { return '\uD800'; }"#;
        let report = lower_typed_ts("surrogate.ts", src);
        assert!(report.complete(), "{:?}", report.blockers);
        let native = emit_native(&report).expect("lone surrogate preserved");
        assert!(native.contains("55296_u16"), "{native}");
    }

    #[test]
    fn r3_full_language_gap_corpus_cannot_be_silently_promoted() {
        let unsupported = [
            "export class Counter { value = 0; inc(): number { this.value++; return this.value; } }",
            "export function id<T>(value: T): T { return value; }",
            "export async function task(): Promise<number> { return 1; }",
            "export function handle(): number { try { return 1; } catch { return 2; } finally {} }",
            "export function dynamic(): number { const fn = eval('1+1'); return fn; }",
            "export function regex(): boolean { const re = /hi/g; return re.test('hi'); }",
            "export function parse(): number { return JSON.parse('123'); }",
            "export function file(): string { return require('fs').readFileSync('/tmp/x', 'utf8'); }",
            "export function network(): number { fetch('https://example.com'); return 1; }",
            "export function capture(n: number): number { const f = (x: number): number => x+n; return f(1); }",
            "export function mutation(): number { const o = { n: 1 }; o.n=2; return o.n; }",
            "export function typedUnion(n: number | string): string { return String(n); }",
            "export function promise(): number { new Promise((resolve) => resolve(1)); return 1; }",
            "export function missingType(n: number) { return n; }",
            "export function dynamicImport(): number { import('./dynamic.ts'); return 1; }",
        ];
        for source in unsupported {
            let report = lower_typed_ts("r3-unimplemented-general.ts", source);
            assert!(
                !report.complete(),
                "unimplemented JS/TS semantic contract wrongly accepted: {source}"
            );
            assert!(emit_native(&report).is_err());
        }
    }

    #[test]
    fn r3_pure_inline_array_callbacks_have_no_js_runtime() {
        let source = include_str!("../../../fixtures/translate/typed-r3-array-callbacks.ts");
        let report = lower_typed_ts("typed-r3-array-callbacks.ts", source);
        assert!(report.complete(), "{:?}", report.blockers);
        assert!(validate_project(&report.as_universal_ir()).ready_for_lowering);
        let native = emit_native(&report).expect("dense array callback native");
        assert!(native.contains(".into_iter().map("));
        assert!(native.contains(".into_iter().filter("));
        assert!(native.contains("__rustify_lambda"));
    }

    #[test]
    fn r3_dynamic_or_observed_array_callbacks_do_not_lower() {
        let blocked = [
            "export function bad(a: number[]): number[] { return a.map((n: number): number => n+1); }",
            "export function bad(): number[] { let a=[1,2]; return a.map((n: number): number => n+1); }",
            "export function bad(n: number): number[] { const a=[1,2]; return a.map((x: number): number => x+n); }",
            "export function bad(): number[] { const a=[1,2]; return a.map((x: number, i: number): number => x+i); }",
            "export function bad(): number[] { const a=[1,2]; return a.filter((x: number): number => x); }",
            "export function bad(): number[] { const a=[1,2]; return a.map((x: number): number => { console.log(x); return x; }); }",
            "export function bad(): number[] { const a=[1,2]; const f=(x: number): number=>x; return a.map(f); }",
            "export function bad(): number[] { const a=[1,2]; return a.map(async (x: number): Promise<number> => x); }",
            "export function bad(): number { const a=[1,2]; return a.reduce((s: number, x: number): number => s+x); }",
            "export function bad(): number { const a=[1,2]; return a.reduce((s: number, x: number): number => s+x, 'x'); }",
            "export function bad(): boolean { const a=[1,2]; return a.every((x: number): number => x); }",
            "export function bad(): boolean { const a=[1,2]; return a.some((x: number, i: number): boolean => x>i); }",
            "export function bad(a: number[]): boolean { return a.every((x: number): boolean => x>0); }",
        ];
        for source in blocked {
            let report = lower_typed_ts("r3-unsafe-array-callback.ts", source);
            assert!(
                !report.complete(),
                "dynamic callback wrongly allowed: {source}"
            );
            assert!(emit_native(&report).is_err());
        }
    }

    #[test]
    fn r3_local_noncapturing_arrow_functions_stay_typed() {
        let source = include_str!("../../../fixtures/translate/typed-r3-lambda.ts");
        let report = lower_typed_ts("typed-r3-lambda.ts", source);
        assert!(report.complete(), "{:?}", report.blockers);
        assert!(validate_project(&report.as_universal_ir()).ready_for_lowering);
        let rust = emit_native(&report).expect("native no-capture arrows");
        for token in [
            "pub fn twice",
            "pub fn greeting",
            "let run = |",
            "let answer = ||",
            "run(n)",
        ] {
            assert!(rust.contains(token), "missing {token}: {rust}");
        }
    }

    #[test]
    fn r3_lambda_captures_aliases_async_and_dynamic_calls_stay_blocked() {
        let bad = [
            "export function bad(n: number): number { const f = (x: number): number => x + n; return f(1); }",
            "export function bad(n: number): number { let f = (x: number): number => x + 1; return f(n); }",
            "export function bad(n: number): number { const f = (x: number): number => x + 1; const alias=f; return alias(n); }",
            "export function bad(n: number): number { const f = async (x: number): Promise<number> => x; return n; }",
            "export function bad(n: number): number { const f = (x: number): number => { const a = x + 1; return a; }; return f(n); }",
            "export function bad(n: number): number { const f = (x: string): number => 1; return f(n); }",
            "export function bad(n: number): number { const f = (x: number): number => x; return f(n,n); }",
            "export function bad(n: number): number { const f = (x: number): number => x; return f(...[n]); }",
        ];
        for source in bad {
            let report = lower_typed_ts("r3-arrow-blocker.ts", source);
            assert!(
                !report.complete(),
                "unsupported lambda escaped the gate: {source}"
            );
            assert!(emit_native(&report).is_err());
        }
    }

    #[test]
    fn r3_general_native_provenance_and_control_flow_fixtures_lower() {
        let source = include_str!("../../../fixtures/translate/typed-r3-general.ts");
        let report = lower_typed_ts("typed-r3-general.ts", source);
        assert!(report.complete(), "{:?}", report.blockers);
        assert!(validate_project(&report.as_universal_ir()).ready_for_lowering);
        let native = emit_native(&report).expect("general native fixture");
        for token in [
            "pub fn objectNumber",
            "pub fn ownKeys",
            "pub fn strictRound",
            "pub fn whileJumps",
            "pub fn switchBreak",
        ] {
            assert!(native.contains(token), "missing {token}");
        }
        assert!(native.contains("continue;"));
        assert!(native.contains("break;"));
        assert!(native.contains(".0"));
    }

    #[test]
    fn r3_nullable_primitives_and_lazy_coalescing_lower() {
        let source = include_str!("../../../fixtures/translate/typed-r3-nullable.ts");
        let report = lower_typed_ts("typed-r3-nullable.ts", source);
        assert!(report.complete(), "{:?}", report.blockers);
        assert!(validate_project(&report.as_universal_ir()).ready_for_lowering);
        let native = emit_native(&report).expect("typed optional primitive native");
        assert!(native.contains("Option<f64>"));
        assert!(native.contains("None::<f64>"));
        assert!(native.contains(".unwrap_or_else(||"));
    }

    #[test]
    fn r3_new_dynamic_semantics_are_explicitly_blocked() {
        let unsupported = [
            "export function bad(o: number[]): number[] { return Object.keys(o); }",
            "export function bad(): number[] { const o={a:1,b:true}; return Object.values(o); }",
            "export function bad(): number[] { const o={'2':2,a:1}; return Object.values(o); }",
            "export function bad(): number { let o={a:1}; return o.a; }",
            "export function bad(): number { const o={a:1}; const alias=o; return alias.a; }",
            "export function bad(): number { const o={a:1}; o.a=2; return o.a; }",
            "export function bad(x: number): boolean { return Number.isFinite('x'); }",
            "export function bad(x: number): number { return Math.max(x,'2'); }",
            "export function bad(x: number): number { return Math.min(x,x,x,x,x,x,x,x,x); }",
            "export function bad(n: number): number { switch(n){case 1: n=3; default: return 4;} }",
            "export function bad(n: number): number { switch(n){case 1: const x=2; break; default: return 4;} return n; }",
            "export function bad(n: number): number { for(let i=0;i<n;i++){continue;} return n; }",
            "export function bad(n: number): number { do { continue; } while(n>0); return n; }",
            "export function bad(x: number | undefined): number { return x ?? 2; }",
            "export function bad(x: number | null | undefined): number { return x ?? 2; }",
            "export function bad(x: number | null): number { return x || 2; }",
            "export function bad(x: number | null): boolean { return x === null; }",
            "export function bad(x: number | null): number { return x ?? 'x'; }",
        ];
        for src in unsupported {
            let report = lower_typed_ts("r3-general-blocker.ts", src);
            assert!(!report.complete(), "unsafe semantics accepted: {src}");
            assert!(emit_native(&report).is_err());
        }
    }
}
