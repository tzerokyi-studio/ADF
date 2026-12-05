use crate::ir::{Blocker, NumericExpr, NumericFunction, NumericOperator, Translation};
use oxc_allocator::Allocator;
use oxc_ast::ast::{
    BindingPattern, Declaration, Expression, Function, Statement, TSTypeAnnotation,
};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};
use rustify_core::ir::SourceSpan;
use std::collections::BTreeSet;
use std::path::Path;

pub const TRANSLATE_SCHEMA: &str = "rustify/translate@1";

#[must_use]
pub fn translate_typescript(path: &str, source: &str) -> Translation {
    let mut result = Translation {
        schema: TRANSLATE_SCHEMA.to_owned(),
        source: path.to_owned(),
        functions: Vec::new(),
        blockers: Vec::new(),
        verified_against_original: false,
    };

    let ext = Path::new(path).extension().and_then(|s| s.to_str());
    if !matches!(ext, Some("ts" | "mts" | "cts")) {
        block(
            &mut result,
            1,
            path,
            "only typed .ts/.mts/.cts modules are supported",
        );
        return result;
    }
    let Ok(source_type) = SourceType::from_path(path) else {
        block(
            &mut result,
            1,
            path,
            "cannot determine TypeScript syntax mode",
        );
        return result;
    };
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, source_type).parse();
    if !parsed.diagnostics.is_empty() {
        block(
            &mut result,
            1,
            path,
            &format!(
                "AST parsing reported {} errors; cannot translate",
                parsed.diagnostics.len()
            ),
        );
        return result;
    }

    for statement in &parsed.program.body {
        match statement {
            Statement::ExportDeclaration(export) => match &export.declaration {
                Declaration::FunctionDeclaration(function) => {
                    let line = line_of(source, function.span.start);
                    let name = function
                        .id
                        .as_ref()
                        .map_or("<anonymous>", |id| id.name.as_str());
                    match lower_function(function, source, path) {
                        Ok(converted) => result.functions.push(converted),
                        Err(reason) => block(&mut result, line, name, &reason),
                    }
                }
                _ => block(
                    &mut result,
                    line_of(source, export.span.start),
                    "export",
                    "only exported function declarations are implemented",
                ),
            },
            Statement::EmptyStatement(_) => {}
            _ => block(
                &mut result,
                line_of(source, statement.span().start),
                "top-level",
                "unsupported module item or side effect; no silent source removal",
            ),
        }
    }

    if result.functions.is_empty() && result.blockers.is_empty() {
        block(
            &mut result,
            1,
            path,
            "no translatable exported function found",
        );
    }
    result
}

fn block(report: &mut Translation, source_line: usize, item: &str, reason: &str) {
    report.blockers.push(Blocker {
        source_line,
        item: item.to_owned(),
        reason: reason.to_owned(),
    });
}

fn line_of(source: &str, offset: u32) -> usize {
    let offset = usize::try_from(offset)
        .unwrap_or(source.len())
        .min(source.len());
    source[..offset].bytes().filter(|b| *b == b'\n').count() + 1
}

fn type_is_number(source: &str, annotation: &TSTypeAnnotation<'_>) -> bool {
    let span = annotation.type_annotation.span();
    source
        .get(span.start as usize..span.end as usize)
        .is_some_and(|text| text.trim() == "number")
}

fn safe_rust_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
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
                | "abstract"
                | "become"
                | "box"
                | "gen"
                | "macro"
                | "override"
                | "priv"
                | "try"
                | "typeof"
                | "unsized"
                | "virtual"
                | "yield"
                | "union"
        )
}

fn lower_function(
    function: &Function<'_>,
    source: &str,
    path: &str,
) -> Result<NumericFunction, String> {
    let name = function
        .id
        .as_ref()
        .ok_or("anonymous function cannot be translated")?;
    let name = name.name.as_str();
    if !safe_rust_identifier(name) {
        return Err(format!("unsupported/reserved Rust function name: {name}"));
    }
    if function.r#async || function.generator || function.type_parameters.is_some() {
        return Err("async, generator and generic functions require semantic lowering".into());
    }
    if function.params.rest.is_some() {
        return Err("rest parameters are not supported".into());
    }
    if !function
        .return_type
        .as_ref()
        .is_some_and(|ann| type_is_number(source, ann))
    {
        return Err("explicit TypeScript : number return type is required".into());
    }
    let mut parameters = Vec::new();
    let mut names = BTreeSet::new();
    for param in &function.params.items {
        if param.optional || param.initializer.is_some() {
            return Err("optional/default parameters require semantics preservation".into());
        }
        let BindingPattern::BindingIdentifier(id) = &param.pattern else {
            return Err("destructured parameters are not supported".into());
        };
        let param_name = id.name.as_str();
        if !safe_rust_identifier(param_name) || !names.insert(param_name.to_owned()) {
            return Err(format!("unsupported or duplicate parameter: {param_name}"));
        }
        if !param
            .type_annotation
            .as_ref()
            .is_some_and(|ann| type_is_number(source, ann))
        {
            return Err(format!(
                "parameter {param_name} needs explicit : number annotation"
            ));
        }
        parameters.push(param_name.to_owned());
    }

    let body = function.body.as_ref().ok_or("function body is missing")?;
    if !body.directives.is_empty() || body.statements.len() != 1 {
        return Err("only one pure return statement is supported (no side effects)".into());
    }
    let Statement::ReturnStatement(ret) = &body.statements[0] else {
        return Err("only direct return of a numeric expression is supported".into());
    };
    let expression = ret.argument.as_ref().ok_or("return has no expression")?;
    let lowered = lower_expression(expression, &names)?;
    Ok(NumericFunction {
        name: name.to_owned(),
        parameters,
        expression: lowered,
        source_line: line_of(source, function.span.start),
        source_span: Some(SourceSpan {
            file: path.to_owned(),
            start: function.span.start,
            end: function.span.end,
            line: u32::try_from(line_of(source, function.span.start)).unwrap_or(u32::MAX),
            column: {
                let offset = usize::try_from(function.span.start)
                    .unwrap_or(0)
                    .min(source.len());
                let line_start = source[..offset].rfind('\n').map_or(0, |index| index + 1);
                u32::try_from(offset - line_start + 1).unwrap_or(u32::MAX)
            },
        }),
    })
}

fn lower_expression(
    expr: &Expression<'_>,
    names: &BTreeSet<String>,
) -> Result<NumericExpr, String> {
    match expr {
        Expression::Identifier(id) => {
            let name = id.name.as_str();
            if !names.contains(name) {
                return Err(format!(
                    "unknown variable or global {name}; no implicit JS runtime"
                ));
            }
            Ok(NumericExpr::Parameter {
                name: name.to_owned(),
            })
        }
        Expression::NumericLiteral(lit) if lit.value.is_finite() => {
            Ok(NumericExpr::Number { value: lit.value })
        }
        Expression::NumericLiteral(_) => {
            Err("non-finite literal cannot be silently lowered".into())
        }
        Expression::ParenthesizedExpression(group) => lower_expression(&group.expression, names),
        Expression::UnaryExpression(unary) => {
            let value = lower_expression(&unary.argument, names)?;
            match format!("{:?}", unary.operator).as_str() {
                "UnaryNegation" => Ok(NumericExpr::Negate {
                    value: Box::new(value),
                }),
                "UnaryPlus" => Ok(value),
                _ => Err("only unary + and - are supported".into()),
            }
        }
        Expression::BinaryExpression(binary) => {
            let operator = match format!("{:?}", binary.operator).as_str() {
                "Addition" => NumericOperator::Add,
                "Subtraction" => NumericOperator::Subtract,
                "Multiplication" => NumericOperator::Multiply,
                "Division" => NumericOperator::Divide,
                _ => {
                    return Err(format!(
                        "binary operator {:?} needs a source-specific semantic adapter",
                        binary.operator
                    ));
                }
            };
            Ok(NumericExpr::Binary {
                operator,
                left: Box::new(lower_expression(&binary.left, names)?),
                right: Box::new(lower_expression(&binary.right, names)?),
            })
        }
        _ => {
            Err("expression may have calls, coercion, mutation, or unsupported JS semantics".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::emit_rust;

    #[test]
    fn converts_typed_ts_numeric_export_to_real_rust() {
        let source = "export function sum(a: number, b: number): number { return a + b; }";
        let result = translate_typescript("sum.ts", source);
        assert!(result.complete(), "{:?}", result.blockers);
        assert_eq!(result.functions.len(), 1);
        assert!(emit_rust(&result.functions).contains("pub fn sum(a: f64, b: f64) -> f64"));
        assert!(emit_rust(&result.functions).contains("a + b"));
    }

    #[test]
    fn refuses_untyped_dynamic_or_side_effect_functions() {
        let input = "export function danger(a: number): number { return eval('3'); }";
        let result = translate_typescript("danger.ts", input);
        assert!(!result.complete());
        assert_eq!(result.functions.len(), 0);
        assert!(
            result
                .blockers
                .iter()
                .any(|d| d.reason.contains("expression"))
        );
    }

    #[test]
    fn refuses_unrelated_top_level_side_effects() {
        let result = translate_typescript(
            "unsafe.ts",
            "console.log('side effect'); export function sum(a: number): number { return a; }",
        );
        assert!(!result.complete());
        assert_eq!(result.functions.len(), 1);
        assert_eq!(result.blockers.len(), 1);
    }

    #[test]
    fn does_not_pretend_js_without_type_evidence_is_numeric_ts() {
        let result = translate_typescript("a.js", "export function sum(a,b) { return a+b; }");
        assert!(!result.complete());
    }
}
