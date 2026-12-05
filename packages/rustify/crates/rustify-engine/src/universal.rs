
use crate::ir::{NumericExpr, NumericFunction, NumericOperator, Translation};
use rustify_core::SourceLanguage;
use rustify_core::ir::{
    BinaryOperator, EffectSummary, ErrorSemantics, Evidence, Expression, ExpressionKind, Function,
    Literal, Module, NumberSemantics, Parameter, Project, ProofStatus, SourceSemantics, SourceSpan,
    Statement, StatementKind, StringSemantics, SymbolId, Type, UNIVERSAL_IR_SCHEMA, UnaryOperator,
    UnitCoverage, Unsupported, validate_project,
};

fn stable_symbol(file: &str, function: &str, name: &str) -> SymbolId {
    SymbolId(format!("{file}::{function}::{name}"))
}

fn fallback_line_marker(source: &str, file: &str, line: usize) -> SourceSpan {
    let mut offset = 0_usize;
    for _ in 1..line {
        if let Some(pos) = source[offset..].find('\n') {
            offset += pos + 1;
        } else {
            offset = source.len();
            break;
        }
    }
    SourceSpan {
        file: file.to_owned(),
        start: u32::try_from(offset).unwrap_or(u32::MAX),
        end: u32::try_from(offset).unwrap_or(u32::MAX),
        line: u32::try_from(line.max(1)).unwrap_or(u32::MAX),
        column: 1,
    }
}

fn numeric_expr(expr: &NumericExpr, span: &SourceSpan, file: &str, function: &str) -> Expression {
    let kind = match expr {
        NumericExpr::Parameter { name } => ExpressionKind::Reference {
            symbol: stable_symbol(file, function, name),
        },
        NumericExpr::Number { value } => ExpressionKind::Literal {
            value: Literal::F64Bits {
                bits: value.to_bits(),
            },
        },
        NumericExpr::Negate { value } => ExpressionKind::Unary {
            operator: UnaryOperator::Negate,
            operand: Box::new(numeric_expr(value, span, file, function)),
        },
        NumericExpr::Binary {
            operator,
            left,
            right,
        } => {
            let operator = match operator {
                NumericOperator::Add => BinaryOperator::Add,
                NumericOperator::Subtract => BinaryOperator::Subtract,
                NumericOperator::Multiply => BinaryOperator::Multiply,
                NumericOperator::Divide => BinaryOperator::Divide,
            };
            ExpressionKind::Binary {
                operator,
                left: Box::new(numeric_expr(left, span, file, function)),
                right: Box::new(numeric_expr(right, span, file, function)),
            }
        }
    };
    Expression {
        span: span.clone(),
        ty: Type::Float { bits: 64 },
        effects: EffectSummary::pure(),
        kind,
    }
}

fn numeric_function(function: &NumericFunction, span: SourceSpan, file: &str) -> Function {
    let parameters = function
        .parameters
        .iter()
        .map(|name| Parameter {
            symbol: stable_symbol(file, &function.name, name),
            name: name.clone(),
            span: span.clone(),
            ty: Type::Float { bits: 64 },
        })
        .collect();
    let return_stmt = Statement {
        span: span.clone(),
        effects: EffectSummary::pure(),
        kind: StatementKind::Return {
            value: Some(numeric_expr(
                &function.expression,
                &span,
                file,
                &function.name,
            )),
        },
    };
    Function {
        symbol: stable_symbol(file, &function.name, "function"),
        name: function.name.clone(),
        span,
        parameters,
        returns: Type::Float { bits: 64 },
        body: vec![return_stmt],
        is_async: false,
        effects: EffectSummary::pure(),
    }
}

fn fingerprint(bytes: &[u8]) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("fnv1a64:{hash:016x}")
}

#[must_use]
pub fn promote_numeric_translation(source: &str, report: &Translation) -> Project {
    let file = report.source.clone();
    let mut functions = Vec::new();
    let mut blockers = report
        .blockers
        .iter()
        .map(|b| Unsupported {
            span: fallback_line_marker(source, &file, b.source_line),
            construct: b.item.clone(),
            reason: b.reason.clone(),
        })
        .collect::<Vec<_>>();
    for function in &report.functions {
        match &function.source_span {
            Some(span) if span.is_valid() && span.file == file => {
                functions.push(numeric_function(function, span.clone(), &file));
            }
            _ => blockers.push(Unsupported {
                span: fallback_line_marker(source, &file, function.source_line),
                construct: function.name.clone(),
                reason: "missing or invalid exact Oxc function span; cannot promote".into(),
            }),
        }
    }
    let exported = functions.iter().map(|f| f.symbol.clone()).collect();
    let total = report.functions.len() + report.blockers.len();
    let mut project = Project {
        schema: UNIVERSAL_IR_SCHEMA.into(),
        root: ".".into(),
        coverage: UnitCoverage {
            discovered: total,
            classified: total,
            unsupported: blockers.len(),
        },
        modules: vec![Module {
            path: file.clone(),
            language: SourceLanguage::TypeScript,
            semantics: SourceSemantics {
                language: SourceLanguage::TypeScript,
                numbers: NumberSemantics::JavaScriptF64,
                strings: StringSemantics::Utf16CodeUnits,
                errors: ErrorSemantics::Exceptions,
            },
            dependencies: vec![],
            exports: exported,
            functions,
            globals: vec![],
            effects: EffectSummary::pure(),
        }],
        assets: vec![],
        entrypoints: vec![],
        blockers,
        evidence: vec![Evidence {
            source_file: file,
            source_fingerprint: fingerprint(source.as_bytes()),
            rule_id: Some("ts.numeric-pure@1".into()),
            recording_ref: None,
            status: ProofStatus::Parsed,
        }],
    };
    if project.coverage.discovered == 0 {
        project.blockers.push(Unsupported {
            span: fallback_line_marker(source, &project.modules[0].path, 1),
            construct: "empty_translation".into(),
            reason: "no classified source units".into(),
        });
        project.coverage.unsupported = 1;
        project.coverage.discovered = 1;
        project.coverage.classified = 1;
    }
    project
}

#[must_use]
pub fn validate_numeric_promotion(source: &str, report: &Translation) -> bool {
    validate_project(&promote_numeric_translation(source, report)).ready_for_lowering
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transpile::translate_typescript;

    #[test]
    fn typed_ast_numeric_lowers_to_universal_ir_with_source_ranges() {
        let source = "export function add(a: number, b: number): number { return a+b; }";
        let report = translate_typescript("demo.ts", source);
        assert!(report.complete(), "{:?}", report.blockers);
        let ir = promote_numeric_translation(source, &report);
        assert_eq!(ir.modules[0].functions.len(), 1);
        assert_eq!(ir.modules[0].functions[0].parameters.len(), 2);
        assert_eq!(ir.modules[0].functions[0].returns, Type::Float { bits: 64 });
        assert!(ir.modules[0].functions[0].span.end > ir.modules[0].functions[0].span.start);
        assert!(validate_project(&ir).ready_for_lowering);
        assert_eq!(ir.evidence[0].status, ProofStatus::Parsed);
    }

    #[test]
    fn partial_source_blockers_survive_and_refuse_promotion() {
        let source =
            "console.log('side effect'); export function ok(n: number): number {return n;}";
        let report = translate_typescript("mixed.ts", source);
        assert!(!report.complete());
        let ir = promote_numeric_translation(source, &report);
        assert_eq!(ir.modules[0].functions.len(), 1);
        assert_eq!(ir.blockers.len(), 1);
        assert!(!validate_project(&ir).ready_for_lowering);
    }

    #[test]
    fn invalid_missing_ast_span_is_an_explicit_blocker() {
        let source = "export function ok(n: number): number {return n;}";
        let mut report = translate_typescript("a.ts", source);
        report.functions[0].source_span = None;
        let ir = promote_numeric_translation(source, &report);
        assert!(ir.modules[0].functions.is_empty());
        assert!(!ir.blockers.is_empty());
        assert!(!validate_numeric_promotion(source, &report));
    }

    #[test]
    fn js_negative_zero_bit_pattern_is_preserved_by_universal_ir() {
        let source = "export function neg(): number {return -0;}";
        let report = translate_typescript("neg.ts", source);
        let ir = promote_numeric_translation(source, &report);
        assert!(validate_project(&ir).ready_for_lowering);
        let statement = &ir.modules[0].functions[0].body[0];
        let StatementKind::Return { value: Some(expr) } = &statement.kind else {
            panic!("expected direct return");
        };
        let ExpressionKind::Unary {
            operator: UnaryOperator::Negate,
            operand,
        } = &expr.kind
        else {
            panic!("expected unary negative");
        };
        let ExpressionKind::Literal {
            value: Literal::F64Bits { bits },
        } = &operand.kind
        else {
            panic!("expected raw float bits");
        };
        assert_eq!(*bits, 0.0_f64.to_bits());
    }
}
