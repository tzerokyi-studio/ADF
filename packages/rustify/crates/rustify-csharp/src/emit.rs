use super::NAN_SYMBOL;
use rustify_core::ir::{
    BinaryOperator, Expression, ExpressionKind, Literal, Project, Statement, StatementKind,
    SymbolId, Type, UnaryOperator, validate_project,
};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn rust_ty(ty: &Type) -> Result<&'static str, String> {
    match ty {
        Type::Integer {
            bits: 32,
            signed: true,
        } => Ok("i32"),
        Type::Float { bits: 32 } => Ok("f32"),
        Type::Float { bits: 64 } => Ok("f64"),
        Type::Boolean => Ok("bool"),
        _ => Err(format!(
            "C# type does not have verified native mapping: {ty:?}"
        )),
    }
}

pub(crate) fn rust_name(name: &str) -> Result<String, String> {
    if name.is_empty() || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
        return Err("invalid native function identifier".into());
    }
    let mut out = String::new();
    let chars: Vec<char> = name.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_ascii_uppercase() {
            let after_lower =
                i > 0 && (chars[i - 1].is_ascii_lowercase() || chars[i - 1].is_ascii_digit());
            let before_lower = i + 1 < chars.len() && chars[i + 1].is_ascii_lowercase();
            let after_upper = i > 0 && chars[i - 1].is_ascii_uppercase();
            if (after_lower || after_upper && before_lower) && !out.ends_with('_') {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    if out.as_bytes().first().is_some_and(u8::is_ascii_digit) {
        return Err("native name begins with a digit".into());
    }
    Ok(out)
}

fn expr(value: &Expression, names: &BTreeMap<SymbolId, String>) -> Result<String, String> {
    match &value.kind {
        ExpressionKind::Reference { symbol } => names
            .get(symbol)
            .cloned()
            .ok_or_else(|| format!("unresolved generated Rust reference {}", symbol.0)),
        ExpressionKind::Literal {
            value: Literal::Integer { decimal },
        } => {
            if value.ty
                != (Type::Integer {
                    bits: 32,
                    signed: true,
                })
            {
                return Err("integer literal lost C# width".into());
            }
            let n = decimal
                .parse::<i32>()
                .map_err(|_| "invalid signed i32 literal")?;
            Ok(format!("{n}_i32"))
        }
        ExpressionKind::Literal {
            value: Literal::Boolean { value },
        } => Ok(value.to_string()),
        ExpressionKind::Literal {
            value: Literal::F64Bits { bits },
        } => match &value.ty {
            Type::Float { bits: 32 } => {
                let n = f64::from_bits(*bits) as f32;
                Ok(format!("f32::from_bits({}_u32)", n.to_bits()))
            }
            Type::Float { bits: 64 } => Ok(format!("f64::from_bits({bits}_u64)")),
            _ => Err("unmapped IEEE float source type".into()),
        },
        ExpressionKind::Unary { operator, operand } => {
            let x = expr(operand, names)?;
            match operator {
                UnaryOperator::LogicalNot if value.ty == Type::Boolean => Ok(format!("(!({x}))")),
                UnaryOperator::Negate
                    if value.ty
                        == (Type::Integer {
                            bits: 32,
                            signed: true,
                        }) =>
                {
                    Ok(format!("({x}).wrapping_neg()"))
                }
                UnaryOperator::Negate if matches!(&value.ty, Type::Float { bits: 32 | 64 }) => {
                    Ok(format!("(-({x}))"))
                }
                _ => Err("unsupported C# unary operator in emitter".into()),
            }
        }
        ExpressionKind::Binary {
            operator,
            left,
            right,
        } => {
            let l = expr(left, names)?;
            let r = expr(right, names)?;
            let i32_op = left.ty
                == (Type::Integer {
                    bits: 32,
                    signed: true,
                });
            match operator {
                BinaryOperator::Add if i32_op => Ok(format!("({l}).wrapping_add({r})")),
                BinaryOperator::Subtract if i32_op => Ok(format!("({l}).wrapping_sub({r})")),
                BinaryOperator::Multiply if i32_op => Ok(format!("({l}).wrapping_mul({r})")),
                op => {
                    let token = match op {
                        BinaryOperator::Add => "+",
                        BinaryOperator::Subtract => "-",
                        BinaryOperator::Multiply => "*",
                        BinaryOperator::Divide if !i32_op => "/",
                        BinaryOperator::Equal => "==",
                        BinaryOperator::NotEqual => "!=",
                        BinaryOperator::LessThan => "<",
                        BinaryOperator::LessOrEqual => "<=",
                        BinaryOperator::GreaterThan => ">",
                        BinaryOperator::GreaterOrEqual => ">=",
                        BinaryOperator::And => "&&",
                        BinaryOperator::Or => "||",
                        _ => return Err(format!("unhandled C# binary operator {op:?}")),
                    };
                    Ok(format!("({l} {token} {r})"))
                }
            }
        }
        ExpressionKind::Call { callee, arguments } => {
            let ExpressionKind::Reference { symbol } = &callee.kind else {
                return Err("C# dynamic call not allowed".into());
            };
            let method = names.get(symbol).ok_or("unknown C# call target")?;
            let args = arguments
                .iter()
                .map(|a| expr(a, names))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(format!("{method}({})", args.join(", ")))
        }
        _ => Err("unmapped/unverified C# expression".into()),
    }
}

pub(crate) fn strip_outer_parens(mut value: &str) -> &str {
    value = value.trim();
    while value.starts_with('(') && value.ends_with(')') {
        let mut depth = 0usize;
        let mut closes_at_end = false;
        for (index, character) in value.char_indices() {
            match character {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        closes_at_end = index + 1 == value.len();
                        break;
                    }
                }
                _ => {}
            }
        }
        if !closes_at_end {
            break;
        }
        value = value[1..value.len() - 1].trim();
    }
    value
}

fn render_condition(
    value: &Expression,
    names: &BTreeMap<SymbolId, String>,
) -> Result<String, String> {
    let rendered = expr(value, names)?;
    Ok(strip_outer_parens(&rendered).to_owned())
}

fn statements(
    body: &[Statement],
    names: &BTreeMap<SymbolId, String>,
    mutations: &BTreeSet<SymbolId>,
    level: usize,
    tail: bool,
) -> Result<String, String> {
    let mut out = String::new();
    let pad = "    ".repeat(level);
    for (i, stmt) in body.iter().enumerate() {
        let last = tail && i + 1 == body.len();
        match &stmt.kind {
            StatementKind::Return { value: Some(value) } => {
                let rendered = expr(value, names)?;
                let rhs = strip_outer_parens(&rendered);
                if last {
                    out.push_str(&format!("{pad}{rhs}\n"));
                } else {
                    out.push_str(&format!("{pad}return {rhs};\n"));
                }
            }
            StatementKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let cond = render_condition(condition, names)?;
                out.push_str(&format!("{pad}if {cond} {{\n"));
                out.push_str(&statements(then_branch, names, mutations, level + 1, last)?);
                out.push_str(&format!("{pad}}}"));
                if !else_branch.is_empty() {
                    out.push_str(" else {\n");
                    out.push_str(&statements(else_branch, names, mutations, level + 1, last)?);
                    out.push_str(&format!("{pad}}}"));
                }
                out.push('\n');
            }
            StatementKind::Let {
                symbol,
                ty,
                value: Some(value),
                ..
            } => {
                let name = names.get(symbol).ok_or("unmapped local symbol")?;
                let rendered = expr(value, names)?;
                let rhs = strip_outer_parens(&rendered);
                let mutable = if mutations.contains(symbol) {
                    "mut "
                } else {
                    ""
                };
                out.push_str(&format!(
                    "{pad}let {mutable}{name}: {} = {rhs};\n",
                    rust_ty(ty)?
                ));
            }
            StatementKind::Assign { target, value } => {
                let ExpressionKind::Reference { symbol } = &target.kind else {
                    return Err("only local variable assignments can be emitted".into());
                };
                let name = names.get(symbol).ok_or("unmapped C# assignment symbol")?;
                let rendered = expr(value, names)?;
                let rhs = strip_outer_parens(&rendered);
                out.push_str(&format!("{pad}{name} = {rhs};\n"));
            }
            StatementKind::While { condition, body } => {
                let cond = render_condition(condition, names)?;
                out.push_str(&format!("{pad}while {cond} {{\n"));
                out.push_str(&statements(body, names, mutations, level + 1, false)?);
                out.push_str(&format!("{pad}}}\n"));
            }
            StatementKind::For {
                initializer,
                condition,
                step,
                body,
            } => {
                let Some(initializer) = initializer else {
                    return Err("C# for missing verified initializer".into());
                };
                let Some(condition) = condition else {
                    return Err("C# for requires a Boolean test".into());
                };
                let Some(step) = step else {
                    return Err("C# for missing verified update".into());
                };
                out.push_str(&format!("{pad}{{\n"));
                out.push_str(&statements(
                    std::slice::from_ref(initializer.as_ref()),
                    names,
                    mutations,
                    level + 1,
                    false,
                )?);
                let cond = render_condition(condition, names)?;
                out.push_str(&format!("{}while {cond} {{\n", "    ".repeat(level + 1)));
                out.push_str(&statements(body, names, mutations, level + 2, false)?);
                out.push_str(&statements(
                    std::slice::from_ref(step.as_ref()),
                    names,
                    mutations,
                    level + 2,
                    false,
                )?);
                out.push_str(&format!("{}}}\n", "    ".repeat(level + 1)));
                out.push_str(&format!("{pad}}}\n"));
            }
            StatementKind::Block { statements: inner } => {
                out.push_str(&format!("{pad}{{\n"));
                out.push_str(&statements(inner, names, mutations, level + 1, last)?);
                out.push_str(&format!("{pad}}}\n"));
            }
            _ => return Err("unsupported stateful C# statement in native emitter".into()),
        }
    }
    Ok(out)
}

pub fn emit(project: &Project) -> Result<String, String> {
    emit_inner(project, &BTreeMap::new(), true)
}

pub(crate) fn emit_linked(
    project: &Project,
    externals: &BTreeMap<SymbolId, String>,
) -> Result<String, String> {
    emit_inner(project, externals, false)
}

fn emit_inner(
    project: &Project,
    externals: &BTreeMap<SymbolId, String>,
    verify_single_file: bool,
) -> Result<String, String> {
    if verify_single_file {
        let validation = validate_project(project);
        if !validation.ready_for_lowering {
            return Err(format!(
                "C# universal IR not ready: {:?}",
                validation.diagnostics
            ));
        }
    }
    if project.modules.len() != 1 {
        return Err("C# slice accepts one source unit per native file".into());
    }
    let module = &project.modules[0];
    let mut names = externals.clone();
    let mut emitted = BTreeSet::new();
    for function in &module.functions {
        let name = if function.symbol.0 == NAN_SYMBOL {
            "__rustify_f32_is_nan".into()
        } else {
            rust_name(&function.name)?
        };
        if !emitted.insert(name.clone()) {
            return Err("C# names collapse into duplicate native function names".into());
        }
        names.insert(function.symbol.clone(), name);
        for p in &function.parameters {
            let name = rust_name(&p.name)?;
            if emitted.contains(&name) {
                return Err("parameter shadows a native symbol".into());
            }
            names.insert(p.symbol.clone(), name);
        }
        fn gather(
            body: &[Statement],
            names: &mut BTreeMap<SymbolId, String>,
        ) -> Result<(), String> {
            for stmt in body {
                match &stmt.kind {
                    StatementKind::Let { symbol, .. } => {
                        let name = symbol.0.rsplit(':').next().unwrap_or("");
                        let serial = symbol
                            .0
                            .split("::local:")
                            .nth(1)
                            .and_then(|part| part.split(':').next())
                            .ok_or("missing local symbol serial")?;
                        names.insert(
                            symbol.clone(),
                            format!("__local_{serial}_{}", rust_name(name)?),
                        );
                    }
                    StatementKind::If {
                        then_branch,
                        else_branch,
                        ..
                    } => {
                        gather(then_branch, names)?;
                        gather(else_branch, names)?;
                    }
                    StatementKind::While { body, .. } => gather(body, names)?,
                    StatementKind::For {
                        initializer,
                        step,
                        body,
                        ..
                    } => {
                        for item in initializer.iter().chain(step.iter()) {
                            gather(std::slice::from_ref(item.as_ref()), names)?;
                        }
                        gather(body, names)?;
                    }
                    StatementKind::Block { statements } => gather(statements, names)?,
                    _ => {}
                }
            }
            Ok(())
        }
        gather(&function.body, &mut names)?;
    }
    fn mutated_symbols(body: &[Statement], out: &mut BTreeSet<SymbolId>) -> Result<(), String> {
        for stmt in body {
            match &stmt.kind {
                StatementKind::Assign { target, .. } => {
                    let ExpressionKind::Reference { symbol } = &target.kind else {
                        return Err("unsupported mutable assignment target".into());
                    };
                    out.insert(symbol.clone());
                }
                StatementKind::If {
                    then_branch,
                    else_branch,
                    ..
                } => {
                    mutated_symbols(then_branch, out)?;
                    mutated_symbols(else_branch, out)?;
                }
                StatementKind::While { body, .. } => mutated_symbols(body, out)?,
                StatementKind::For {
                    initializer,
                    step,
                    body,
                    ..
                } => {
                    for item in initializer.iter().chain(step.iter()) {
                        mutated_symbols(std::slice::from_ref(item.as_ref()), out)?;
                    }
                    mutated_symbols(body, out)?;
                }
                StatementKind::Block { statements } => mutated_symbols(statements, out)?,
                _ => {}
            }
        }
        Ok(())
    }
    let mut mutations = BTreeSet::new();
    for f in &module.functions {
        mutated_symbols(&f.body, &mut mutations)?;
    }
    let mut out = String::from(
        "// Generated by rustify-csharp; SOURCE PARITY NOT VERIFIED.\n#![forbid(unsafe_code)]\n\n",
    );
    for function in &module.functions {
        if function.symbol.0 == NAN_SYMBOL {
            out.push_str("#[inline]\nfn __rustify_f32_is_nan(value: f32) -> bool {\n    value.is_nan()\n}\n\n");
            continue;
        }
        let name = names.get(&function.symbol).ok_or("unmapped function")?;
        let args = function
            .parameters
            .iter()
            .map(|p| {
                Ok(format!(
                    "{}{}: {}",
                    if mutations.contains(&p.symbol) {
                        "mut "
                    } else {
                        ""
                    },
                    names.get(&p.symbol).ok_or("unmapped param")?,
                    rust_ty(&p.ty)?
                ))
            })
            .collect::<Result<Vec<_>, String>>()?;
        out.push_str(&format!(
            "pub fn {name}({}) -> {} {{\n",
            args.join(", "),
            rust_ty(&function.returns)?
        ));
        out.push_str(&statements(&function.body, &names, &mutations, 1, true)?);
        out.push_str("}\n\n");
    }
    Ok(out)
}
