use crate::{ident, named, primitive, required, span, text, unsupported};
use rustify_core::ir::{
    BinaryOperator, EffectSummary, Expression, ExpressionKind, Literal, Parameter, SourceSpan,
    Statement, StatementKind, SymbolId, Type, UnaryOperator, Unsupported,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::{Node, Parser};

pub const VALUE_SCHEMA: &str = "rustify/csharp-readonly-value-types@1";

#[derive(Debug, Clone, Serialize)]
pub struct ValueField {
    pub name: String,
    pub ty: Type,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ValueMethod {
    pub name: String,
    pub symbol: SymbolId,
    pub span: SourceSpan,
    pub returns: Type,
    pub parameters: Vec<Parameter>,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ValueFieldAssignment {
    pub field: String,
    pub parameter: SymbolId,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ValueConstructor {
    pub symbol: SymbolId,
    pub span: SourceSpan,
    pub parameters: Vec<Parameter>,
    pub assignments: Vec<ValueFieldAssignment>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ValueStruct {
    pub name: String,
    pub namespace: String,
    pub symbol: SymbolId,
    pub span: SourceSpan,
    pub fields: Vec<ValueField>,
    pub constructor: Option<ValueConstructor>,
    pub methods: Vec<ValueMethod>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ValueReport {
    pub schema: &'static str,
    pub source: String,
    pub structs: Vec<ValueStruct>,
    pub blockers: Vec<Unsupported>,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

impl ValueReport {
    #[must_use]
    pub fn complete(&self) -> bool {
        !self.structs.is_empty() && self.blockers.is_empty()
    }

    pub fn emit_rust(&self) -> Result<String, String> {
        if !self.complete() {
            return Err("C# readonly-value analysis incomplete; native generation refused".into());
        }
        let mut out = String::from(
            "// Native readonly C# value model; ORIGINAL BEHAVIOR UNVERIFIED.\n\
             // No CLR, Unity runtime, or unmanaged struct-layout contract.\n\
             #![forbid(unsafe_code)]\n\n",
        );
        let mut all_types = BTreeSet::new();
        for item in &self.structs {
            if !all_types.insert(item.name.clone()) {
                return Err("same Rust type name exported from multiple C# namespaces".into());
            }
            if item.fields.is_empty() {
                return Err("value struct without verified primitive fields is unsupported".into());
            }
            let mut field_names = BTreeMap::new();
            for field in &item.fields {
                let new_name = crate::emit::rust_name(&field.name)?;
                if field_names.values().any(|s| s == &new_name) {
                    return Err("C# fields collide after native name conversion".into());
                }
                field_names.insert(field.name.clone(), new_name);
            }
            out.push_str("#[derive(Clone, Copy, Default)]\n");
            out.push_str(&format!("pub struct {} {{\n", item.name));
            for field in &item.fields {
                let name = field_names
                    .get(&field.name)
                    .ok_or("unresolved value field")?;
                out.push_str(&format!(
                    "    pub {}: {},\n",
                    name,
                    crate::emit::rust_ty(&field.ty)?
                ));
            }
            out.push_str("}\n\n");
            if item.methods.is_empty() && item.constructor.is_none() {
                continue;
            }
            let mut method_names = BTreeSet::new();
            out.push_str(&format!("impl {} {{\n", item.name));
            if let Some(ctor) = &item.constructor {
                method_names.insert("new".to_owned());
                let mut param_names = BTreeMap::new();
                let mut args = Vec::new();
                for param in &ctor.parameters {
                    let native = crate::emit::rust_name(&param.name)?;
                    if param_names.values().any(|used| used == &native) {
                        return Err("constructor parameters collide after Rust renaming".into());
                    }
                    args.push(format!("{}: {}", native, crate::emit::rust_ty(&param.ty)?));
                    param_names.insert(param.symbol.clone(), native);
                }
                out.push_str(&format!(
                    "    pub fn new({}) -> Self {{\n        Self {{\n",
                    args.join(", ")
                ));
                for field in &item.fields {
                    let mapping = ctor
                        .assignments
                        .iter()
                        .find(|a| a.field == field.name)
                        .ok_or("constructor field has no verified assignment")?;
                    let target = field_names.get(&field.name).ok_or("unmapped field name")?;
                    let source = param_names
                        .get(&mapping.parameter)
                        .ok_or("unmapped C# constructor argument")?;
                    out.push_str(&format!("            {target}: {source},\n"));
                }
                out.push_str("        }\n    }\n");
            }
            for method in &item.methods {
                let name = crate::emit::rust_name(&method.name)?;
                if !method_names.insert(name.clone()) {
                    return Err("overloaded/duplicate readonly C# methods unsupported".into());
                }
                let mut names = BTreeMap::new();
                let mut args = Vec::new();
                for param in &method.parameters {
                    let native = crate::emit::rust_name(&param.name)?;
                    if native == "self" || field_names.values().any(|f| f == &native) {
                        return Err("parameter/field native identifier collision".into());
                    }
                    if names.values().any(|x| x == &native) {
                        return Err("two C# parameters collapse into one Rust name".into());
                    }
                    names.insert(param.symbol.clone(), native.clone());
                    args.push(format!("{}: {}", native, crate::emit::rust_ty(&param.ty)?));
                }
                let signature = if args.is_empty() {
                    "&self".to_owned()
                } else {
                    format!("&self, {}", args.join(", "))
                };
                out.push_str(&format!(
                    "    pub fn {}({}) -> {} {{\n",
                    name,
                    signature,
                    crate::emit::rust_ty(&method.returns)?
                ));
                if method.body.len() != 1 {
                    return Err(
                        "readonly method body must have exactly one supported return".into(),
                    );
                }
                let StatementKind::Return {
                    value: Some(expression),
                } = &method.body[0].kind
                else {
                    return Err("readonly method does not end in verified value return".into());
                };
                out.push_str("        ");
                let rendered = emit_value_expr(expression, &names, &field_names, &item.symbol)?;
                out.push_str(crate::emit::strip_outer_parens(&rendered));
                out.push_str("\n    }\n");
            }
            out.push_str("}\n\n");
        }
        Ok(out)
    }
}

fn emit_value_expr(
    expr: &Expression,
    names: &BTreeMap<SymbolId, String>,
    fields: &BTreeMap<String, String>,
    owner: &SymbolId,
) -> Result<String, String> {
    match &expr.kind {
        ExpressionKind::Reference { symbol } => names
            .get(symbol)
            .cloned()
            .ok_or_else(|| "unknown readonly method argument".into()),
        ExpressionKind::Field { target, name } => {
            let ExpressionKind::Reference { symbol } = &target.kind else {
                return Err("nested C# field target not supported".into());
            };
            if symbol != &SymbolId(format!("{}::this", owner.0)) {
                return Err("C# field is not on current value receiver".into());
            }
            let native = fields.get(name).ok_or("unresolved C# readonly field")?;
            Ok(format!("self.{native}"))
        }
        ExpressionKind::Literal {
            value: Literal::Integer { decimal },
        } => {
            if expr.ty
                != (Type::Integer {
                    bits: 32,
                    signed: true,
                })
            {
                return Err("C# integer literal width not supported".into());
            }
            let number = decimal
                .parse::<i32>()
                .map_err(|_| "invalid C# i32 literal")?;
            Ok(format!("{number}_i32"))
        }
        ExpressionKind::Literal {
            value: Literal::Boolean { value },
        } => Ok(value.to_string()),
        ExpressionKind::Literal {
            value: Literal::F64Bits { bits },
        } => match &expr.ty {
            Type::Float { bits: 32 } => {
                let f = f64::from_bits(*bits) as f32;
                Ok(format!("f32::from_bits({}_u32)", f.to_bits()))
            }
            Type::Float { bits: 64 } => Ok(format!("f64::from_bits({bits}_u64)")),
            _ => Err("IEEE constant type mismatch".into()),
        },
        ExpressionKind::Unary { operator, operand } => {
            let inner = emit_value_expr(operand, names, fields, owner)?;
            match operator {
                UnaryOperator::Negate if matches!(expr.ty, Type::Float { bits: 32 | 64 }) => {
                    Ok(format!("(-({inner}))"))
                }
                UnaryOperator::LogicalNot if expr.ty == Type::Boolean => {
                    Ok(format!("(!({inner}))"))
                }
                _ => Err("unverified unary operation for readonly C# field".into()),
            }
        }
        ExpressionKind::Binary {
            operator,
            left,
            right,
        } => {
            let lhs = emit_value_expr(left, names, fields, owner)?;
            let rhs = emit_value_expr(right, names, fields, owner)?;
            let op = match operator {
                BinaryOperator::Add => "+",
                BinaryOperator::Subtract => "-",
                BinaryOperator::Multiply => "*",
                BinaryOperator::Divide => "/",
                BinaryOperator::LessThan => "<",
                BinaryOperator::LessOrEqual => "<=",
                BinaryOperator::GreaterThan => ">",
                BinaryOperator::GreaterOrEqual => ">=",
                BinaryOperator::Equal => "==",
                BinaryOperator::NotEqual => "!=",
                BinaryOperator::And => "&&",
                BinaryOperator::Or => "||",
                _ => return Err("unverified readonly binary expression".into()),
            };
            Ok(format!("({lhs} {op} {rhs})"))
        }
        _ => Err("unsupported C# readonly struct method expression".into()),
    }
}

struct ValueLowerer<'a> {
    path: &'a str,
    source: &'a str,
    owner: SymbolId,
    fields: BTreeMap<String, Type>,
    parameters: BTreeMap<String, Parameter>,
}

impl ValueLowerer<'_> {
    fn expression(&self, node: Node<'_>) -> Result<Expression, Unsupported> {
        let source = self.source;
        let fail = |why: &str| unsupported(self.path, node, why);
        let (ty, kind) = match node.kind() {
            "identifier" => {
                let name = text(node, source);
                if let Some(param) = self.parameters.get(name) {
                    (
                        param.ty.clone(),
                        ExpressionKind::Reference {
                            symbol: param.symbol.clone(),
                        },
                    )
                } else if let Some(ty) = self.fields.get(name) {
                    (ty.clone(), self.field_ref(node, name))
                } else {
                    return Err(fail("unknown C# struct field/local/static member"));
                }
            }
            "member_access_expression" => {
                let target = required(node, "expression").map_err(|e| fail(&e))?;
                let name = required(node, "name").map_err(|e| fail(&e))?;
                if text(target, source) != "this" {
                    return Err(fail(
                        "only this.Field reads supported; nested/property access requires ownership model",
                    ));
                }
                let field_name = text(name, source);
                let ty = self
                    .fields
                    .get(field_name)
                    .ok_or_else(|| fail("unknown C# readonly struct field"))?;
                (ty.clone(), self.field_ref(node, field_name))
            }
            "parenthesized_expression" => {
                let parts = named(node);
                if parts.len() != 1 {
                    return Err(fail("invalid C# parentheses"));
                }
                return self.expression(parts[0]);
            }
            "integer_literal" => {
                let raw = text(node, source).replace('_', "");
                if !raw.bytes().all(|c| c.is_ascii_digit()) {
                    return Err(fail("only decimal i32 constants supported"));
                }
                let n = raw
                    .parse::<i32>()
                    .map_err(|_| fail("integer literal requires wider type"))?;
                (
                    Type::Integer {
                        bits: 32,
                        signed: true,
                    },
                    ExpressionKind::Literal {
                        value: Literal::Integer {
                            decimal: n.to_string(),
                        },
                    },
                )
            }
            "real_literal" => {
                let raw = text(node, source).replace('_', "");
                let (digits, float32) =
                    match raw.strip_suffix('f').or_else(|| raw.strip_suffix('F')) {
                        Some(n) => (n, true),
                        None => (raw.trim_end_matches(['d', 'D']), false),
                    };
                if digits.is_empty() || digits.chars().any(|c| c == 'm' || c == 'M') {
                    return Err(fail("unsupported C# real literal suffix"));
                }
                let (ty, n) = if float32 {
                    (
                        Type::Float { bits: 32 },
                        f64::from(
                            digits
                                .parse::<f32>()
                                .map_err(|_| fail("invalid float literal"))?,
                        ),
                    )
                } else {
                    (
                        Type::Float { bits: 64 },
                        digits
                            .parse::<f64>()
                            .map_err(|_| fail("invalid double literal"))?,
                    )
                };
                (
                    ty,
                    ExpressionKind::Literal {
                        value: Literal::F64Bits { bits: n.to_bits() },
                    },
                )
            }
            "boolean_literal" => (
                Type::Boolean,
                ExpressionKind::Literal {
                    value: Literal::Boolean {
                        value: text(node, source) == "true",
                    },
                },
            ),
            "unary_expression" | "prefix_unary_expression" => {
                let arg = node
                    .child_by_field_name("argument")
                    .or_else(|| named(node).first().copied())
                    .ok_or_else(|| fail("missing readonly unary operand"))?;
                let arg = self.expression(arg)?;
                let raw = text(node, source);
                let operator = if raw.trim_start().starts_with('!') && arg.ty == Type::Boolean {
                    UnaryOperator::LogicalNot
                } else if raw.trim_start().starts_with('-')
                    && matches!(arg.ty, Type::Float { bits: 32 | 64 })
                {
                    UnaryOperator::Negate
                } else {
                    return Err(fail(
                        "only boolean ! or float - supported in readonly method",
                    ));
                };
                (
                    arg.ty.clone(),
                    ExpressionKind::Unary {
                        operator,
                        operand: Box::new(arg),
                    },
                )
            }
            "binary_expression" => {
                let left = self.expression(required(node, "left").map_err(|e| fail(&e))?)?;
                let right = self.expression(required(node, "right").map_err(|e| fail(&e))?)?;
                let operator_node = required(node, "operator").map_err(|e| fail(&e))?;
                let raw = text(operator_node, source);
                if left.ty != right.ty {
                    return Err(fail(
                        "C# implicit conversions are not modeled for readonly structs",
                    ));
                }
                let float = matches!(left.ty, Type::Float { bits: 32 | 64 });
                let comparable = float
                    || matches!(
                        left.ty,
                        Type::Integer {
                            bits: 32,
                            signed: true
                        }
                    );
                let (ty, op) = match raw {
                    "+" if float => (left.ty.clone(), BinaryOperator::Add),
                    "-" if float => (left.ty.clone(), BinaryOperator::Subtract),
                    "*" if float => (left.ty.clone(), BinaryOperator::Multiply),
                    "/" if float => (left.ty.clone(), BinaryOperator::Divide),
                    "<" if comparable => (Type::Boolean, BinaryOperator::LessThan),
                    "<=" if comparable => (Type::Boolean, BinaryOperator::LessOrEqual),
                    ">" if comparable => (Type::Boolean, BinaryOperator::GreaterThan),
                    ">=" if comparable => (Type::Boolean, BinaryOperator::GreaterOrEqual),
                    "==" => (Type::Boolean, BinaryOperator::Equal),
                    "!=" => (Type::Boolean, BinaryOperator::NotEqual),
                    "&&" if left.ty == Type::Boolean => (Type::Boolean, BinaryOperator::And),
                    "||" if left.ty == Type::Boolean => (Type::Boolean, BinaryOperator::Or),
                    _ => {
                        return Err(fail(
                            "C# readonly operation requires an explicit native policy",
                        ));
                    }
                };
                (
                    ty,
                    ExpressionKind::Binary {
                        operator: op,
                        left: Box::new(left),
                        right: Box::new(right),
                    },
                )
            }
            _ => {
                return Err(fail(
                    "unsupported C# readonly struct expression; no native output",
                ));
            }
        };
        Ok(Expression {
            span: span(self.path, node),
            ty,
            effects: EffectSummary::pure(),
            kind,
        })
    }

    fn field_ref(&self, node: Node<'_>, name: &str) -> ExpressionKind {
        ExpressionKind::Field {
            target: Box::new(Expression {
                span: span(self.path, node),
                ty: Type::Named {
                    symbol: self.owner.clone(),
                    arguments: Vec::new(),
                },
                effects: EffectSummary::pure(),
                kind: ExpressionKind::Reference {
                    symbol: SymbolId(format!("{}::this", self.owner.0)),
                },
            }),
            name: name.to_owned(),
        }
    }
}

fn field(path: &str, source: &str, node: Node<'_>) -> Result<ValueField, Unsupported> {
    let mods: BTreeSet<&str> = named(node)
        .into_iter()
        .filter(|n| n.kind() == "modifier")
        .map(|n| text(n, source))
        .collect();
    if mods != BTreeSet::from(["public", "readonly"]) {
        return Err(unsupported(
            path,
            node,
            "C# value fields must be public readonly",
        ));
    }
    if named(node).iter().any(|n| n.kind() == "attribute_list") {
        return Err(unsupported(
            path,
            node,
            "field attributes/layout metadata are unsupported",
        ));
    }
    let decl = named(node)
        .into_iter()
        .find(|n| n.kind() == "variable_declaration")
        .ok_or_else(|| unsupported(path, node, "missing C# field declaration"))?;
    let type_node = required(decl, "type").map_err(|e| unsupported(path, decl, e))?;
    let ty = primitive(text(type_node, source)).map_err(|e| unsupported(path, type_node, e))?;
    let declarators = named(decl)
        .into_iter()
        .filter(|n| n.kind() == "variable_declarator")
        .collect::<Vec<_>>();
    if declarators.len() != 1 {
        return Err(unsupported(
            path,
            decl,
            "one primitive field per declaration is supported",
        ));
    }
    let var = declarators[0];
    let names = named(var);
    if names.len() != 1 || names[0].kind() != "identifier" {
        return Err(unsupported(
            path,
            var,
            "field initializers and destructuring are unsupported",
        ));
    }
    let name = text(names[0], source);
    if !ident(name) {
        return Err(unsupported(path, var, "invalid C# native field name"));
    }
    Ok(ValueField {
        name: name.into(),
        ty,
        span: span(path, node),
    })
}

fn value_method(
    path: &str,
    source: &str,
    node: Node<'_>,
    owner: &SymbolId,
    fields: &BTreeMap<String, Type>,
) -> Result<ValueMethod, Unsupported> {
    let mods: BTreeSet<&str> = named(node)
        .into_iter()
        .filter(|n| n.kind() == "modifier")
        .map(|n| text(n, source))
        .collect();
    if mods != BTreeSet::from(["public"]) || node.child_by_field_name("type_parameters").is_some() {
        return Err(unsupported(
            path,
            node,
            "only public, non-static, non-generic readonly methods",
        ));
    }
    let name_node = required(node, "name").map_err(|e| unsupported(path, node, e))?;
    let name = text(name_node, source);
    if !ident(name) {
        return Err(unsupported(
            path,
            name_node,
            "unsafe or invalid C# method name",
        ));
    }
    let returns_node = required(node, "returns").map_err(|e| unsupported(path, node, e))?;
    let returns =
        primitive(text(returns_node, source)).map_err(|e| unsupported(path, returns_node, e))?;
    let param_list = required(node, "parameters").map_err(|e| unsupported(path, node, e))?;
    let mut names = BTreeSet::new();
    let mut params = Vec::new();
    let mut param_map = BTreeMap::new();
    for param in named(param_list) {
        if param.kind() != "parameter"
            || text(param, source).contains('=')
            || named(param)
                .iter()
                .any(|child| matches!(child.kind(), "modifier" | "attribute_list"))
        {
            return Err(unsupported(
                path,
                param,
                "C# readonly method parameter modifiers/defaults unsupported",
            ));
        }
        let param_name = required(param, "name").map_err(|e| unsupported(path, param, e))?;
        let name = text(param_name, source);
        if !ident(name) || !names.insert(name) {
            return Err(unsupported(
                path,
                param,
                "duplicate or invalid C# parameter",
            ));
        }
        let param_type = required(param, "type").map_err(|e| unsupported(path, param, e))?;
        let ty =
            primitive(text(param_type, source)).map_err(|e| unsupported(path, param_type, e))?;
        let parameter = Parameter {
            symbol: SymbolId(format!("{}::{name}::param", owner.0)),
            name: name.into(),
            span: span(path, param),
            ty,
        };
        param_map.insert(name.into(), parameter.clone());
        params.push(parameter);
    }
    let body = required(node, "body").map_err(|e| unsupported(path, node, e))?;
    if body.kind() != "block" {
        return Err(unsupported(
            path,
            body,
            "expression-bodied and extern C# methods unsupported",
        ));
    }
    let mut statements = named(body);
    statements.retain(|n| n.kind() != "comment");
    if statements.len() != 1 || statements[0].kind() != "return_statement" {
        return Err(unsupported(
            path,
            body,
            "readonly methods require a single pure return expression",
        ));
    }
    let ret_node = statements[0];
    let values = named(ret_node);
    if values.len() != 1 {
        return Err(unsupported(
            path,
            ret_node,
            "void/multiple C# return expressions unsupported",
        ));
    }
    let lowerer = ValueLowerer {
        path,
        source,
        owner: owner.clone(),
        fields: fields.clone(),
        parameters: param_map,
    };
    let value = lowerer.expression(values[0])?;
    if value.ty != returns {
        return Err(unsupported(
            path,
            values[0],
            "readonly method return type mismatch",
        ));
    }
    Ok(ValueMethod {
        name: name.into(),
        symbol: SymbolId(format!(
            "{}::{name}({})",
            owner.0,
            params
                .iter()
                .map(|p| format!("{:?}", p.ty))
                .collect::<Vec<_>>()
                .join(",")
        )),
        span: span(path, node),
        returns,
        parameters: params,
        body: vec![Statement {
            span: span(path, ret_node),
            effects: EffectSummary::pure(),
            kind: StatementKind::Return { value: Some(value) },
        }],
    })
}

fn constructor(
    path: &str,
    source: &str,
    node: Node<'_>,
    owner: &SymbolId,
    struct_name: &str,
    field_types: &BTreeMap<String, Type>,
) -> Result<ValueConstructor, Unsupported> {
    let fail = |why: &str| unsupported(path, node, why);
    let modifiers = named(node)
        .into_iter()
        .filter(|n| n.kind() == "modifier")
        .map(|n| text(n, source))
        .collect::<BTreeSet<_>>();
    if modifiers != BTreeSet::from(["public"])
        || named(node)
            .iter()
            .any(|n| matches!(n.kind(), "attribute_list" | "constructor_initializer"))
    {
        return Err(fail(
            "only a public constructor without attributes/initializer is supported",
        ));
    }
    let name_node = required(node, "name").map_err(|e| fail(&e))?;
    if text(name_node, source) != struct_name {
        return Err(fail("constructor name does not match readonly struct"));
    }
    let param_list = required(node, "parameters").map_err(|e| fail(&e))?;
    let mut parameters = Vec::new();
    let mut by_name = BTreeMap::<String, Parameter>::new();
    for param in named(param_list) {
        if param.kind() != "parameter"
            || text(param, source).contains('=')
            || named(param)
                .iter()
                .any(|n| matches!(n.kind(), "modifier" | "attribute_list"))
        {
            return Err(unsupported(
                path,
                param,
                "constructor only accepts positional primitive by-value parameters",
            ));
        }
        let name_node = required(param, "name").map_err(|e| unsupported(path, param, e))?;
        let param_name = text(name_node, source);
        if !ident(param_name) || by_name.contains_key(param_name) {
            return Err(unsupported(
                path,
                param,
                "duplicate/invalid constructor parameter",
            ));
        }
        let ptype = required(param, "type").map_err(|e| unsupported(path, param, e))?;
        let ty = primitive(text(ptype, source)).map_err(|e| unsupported(path, ptype, e))?;
        let arg = Parameter {
            symbol: SymbolId(format!("{}::ctor::param:{param_name}", owner.0)),
            name: param_name.into(),
            span: span(path, param),
            ty,
        };
        by_name.insert(param_name.into(), arg.clone());
        parameters.push(arg);
    }
    let body = required(node, "body").map_err(|e| fail(&e))?;
    if body.kind() != "block" {
        return Err(fail("constructor must have a block body"));
    }
    let mut assignments = Vec::new();
    let mut seen_fields = BTreeSet::new();
    let mut used_params = BTreeSet::new();
    for stmt in named(body) {
        if stmt.kind() == "comment" {
            continue;
        }
        if stmt.kind() != "expression_statement" {
            return Err(unsupported(
                path,
                stmt,
                "constructor statement must be this.Field = parameter;",
            ));
        }
        let children = named(stmt);
        if children.len() != 1 || children[0].kind() != "assignment_expression" {
            return Err(unsupported(
                path,
                stmt,
                "only direct constructor field assignments are supported",
            ));
        }
        let a = children[0];
        let op = required(a, "operator").map_err(|e| unsupported(path, a, e))?;
        let lhs = required(a, "left").map_err(|e| unsupported(path, a, e))?;
        let rhs = required(a, "right").map_err(|e| unsupported(path, a, e))?;
        if text(op, source) != "="
            || lhs.kind() != "member_access_expression"
            || rhs.kind() != "identifier"
        {
            return Err(unsupported(
                path,
                a,
                "constructor requires this.Field = param",
            ));
        }
        let target = required(lhs, "expression").map_err(|e| unsupported(path, lhs, e))?;
        let field_name_node = required(lhs, "name").map_err(|e| unsupported(path, lhs, e))?;
        if text(target, source) != "this" {
            return Err(unsupported(
                path,
                lhs,
                "constructor target must be this.Field",
            ));
        }
        let field_name = text(field_name_node, source);
        let Some(field_ty) = field_types.get(field_name) else {
            return Err(unsupported(
                path,
                lhs,
                "constructor assigns unknown C# struct field",
            ));
        };
        if !seen_fields.insert(field_name.to_owned()) {
            return Err(unsupported(
                path,
                lhs,
                "readonly field assigned more than once",
            ));
        }
        let p = text(rhs, source);
        let Some(param) = by_name.get(p) else {
            return Err(unsupported(
                path,
                rhs,
                "constructor right side must be a declared parameter",
            ));
        };
        if &param.ty != field_ty {
            return Err(unsupported(
                path,
                a,
                "constructor parameter and field types differ",
            ));
        }
        used_params.insert(p.to_owned());
        assignments.push(ValueFieldAssignment {
            field: field_name.into(),
            parameter: param.symbol.clone(),
            span: span(path, a),
        });
    }
    if seen_fields.len() != field_types.len()
        || used_params.len() != parameters.len()
        || assignments.len() != field_types.len()
    {
        return Err(fail(
            "constructor must assign every readonly field from a used parameter exactly once",
        ));
    }
    Ok(ValueConstructor {
        symbol: SymbolId(format!(
            "{}::constructor({})",
            owner.0,
            parameters
                .iter()
                .map(|p| format!("{:?}", p.ty))
                .collect::<Vec<_>>()
                .join(",")
        )),
        span: span(path, node),
        parameters,
        assignments,
    })
}

fn value_struct(
    path: &str,
    source: &str,
    namespace: &str,
    node: Node<'_>,
) -> Result<ValueStruct, Unsupported> {
    let mods: BTreeSet<&str> = named(node)
        .into_iter()
        .filter(|n| n.kind() == "modifier")
        .map(|n| text(n, source))
        .collect();
    if mods != BTreeSet::from(["public", "readonly"])
        || named(node).iter().any(|n| {
            matches!(
                n.kind(),
                "attribute_list" | "base_list" | "type_parameter_list" | "parameter_list"
            )
        })
    {
        return Err(unsupported(
            path,
            node,
            "only public readonly non-generic structs without attributes/interfaces",
        ));
    }
    let name_node = required(node, "name").map_err(|e| unsupported(path, node, e))?;
    let name = text(name_node, source);
    if !ident(name) {
        return Err(unsupported(path, name_node, "invalid native struct name"));
    }
    let body = required(node, "body").map_err(|e| unsupported(path, node, e))?;
    let owner = SymbolId(format!("{path}::{namespace}.{name}::type"));
    let mut fields = Vec::new();
    let mut seen_fields = BTreeSet::new();
    let mut field_types = BTreeMap::new();
    for member in named(body) {
        if matches!(
            member.kind(),
            "comment" | "method_declaration" | "constructor_declaration"
        ) {
            continue;
        }
        if member.kind() != "field_declaration" {
            return Err(unsupported(
                path,
                member,
                "properties/events/operators/nested structs unsupported",
            ));
        }
        let f = field(path, source, member)?;
        if !seen_fields.insert(f.name.clone()) {
            return Err(unsupported(path, member, "duplicate readonly field"));
        }
        field_types.insert(f.name.clone(), f.ty.clone());
        fields.push(f);
    }
    if fields.is_empty() {
        return Err(unsupported(
            path,
            node,
            "readonly structs require explicit primitive fields",
        ));
    }
    let mut methods = Vec::new();
    let mut explicit_constructor = None;
    let mut seen_methods = BTreeSet::new();
    for member in named(body) {
        match member.kind() {
            "method_declaration" => {
                let m = value_method(path, source, member, &owner, &field_types)?;
                if !seen_methods.insert(m.name.clone()) {
                    return Err(unsupported(
                        path,
                        member,
                        "readonly method overloads unsupported",
                    ));
                }
                methods.push(m);
            }
            "constructor_declaration" => {
                if explicit_constructor.is_some() {
                    return Err(unsupported(
                        path,
                        member,
                        "overloaded/multiple constructors unsupported",
                    ));
                }
                explicit_constructor = Some(constructor(
                    path,
                    source,
                    member,
                    &owner,
                    name,
                    &field_types,
                )?);
            }
            _ => {}
        }
    }
    Ok(ValueStruct {
        name: name.into(),
        namespace: namespace.into(),
        symbol: owner,
        span: span(path, node),
        fields,
        constructor: explicit_constructor,
        methods,
    })
}

fn visit(
    path: &str,
    source: &str,
    node: Node<'_>,
    namespace: &str,
    output: &mut Vec<ValueStruct>,
    blockers: &mut Vec<Unsupported>,
) {
    let mut current_namespace = namespace.to_owned();
    for child in named(node) {
        match child.kind() {
            "comment" => {}
            "using_directive" => {
                let using = text(child, source);
                if using.contains('=') || using.contains("using static ") {
                    blockers.push(unsupported(
                        path,
                        child,
                        "static or aliased using requires .NET resolution",
                    ));
                }
            }
            "file_scoped_namespace_declaration" => {
                if let Some(name) = child.child_by_field_name("name") {
                    current_namespace = text(name, source).into();
                } else {
                    blockers.push(unsupported(
                        path,
                        child,
                        "file-scoped namespace name missing",
                    ));
                }
            }
            "namespace_declaration" => {
                if let (Some(name), Some(body)) = (
                    child.child_by_field_name("name"),
                    child.child_by_field_name("body"),
                ) {
                    let ns = if current_namespace.is_empty() {
                        text(name, source).into()
                    } else {
                        format!("{}.{}", current_namespace, text(name, source))
                    };
                    visit(path, source, body, &ns, output, blockers);
                } else {
                    blockers.push(unsupported(path, child, "invalid namespace"));
                }
            }
            "struct_declaration" => match value_struct(path, source, &current_namespace, child) {
                Ok(v) => output.push(v),
                Err(e) => blockers.push(e),
            },
            other => blockers.push(unsupported(
                path,
                child,
                format!("readonly value-model cannot omit {other}; analyzed separately"),
            )),
        }
    }
}

#[must_use]
pub fn analyze_value_source(path: &str, source: &str) -> ValueReport {
    let mut structs = Vec::new();
    let mut blockers = Vec::new();
    if !path.ends_with(".cs") || source.len() > 1024 * 1024 {
        blockers.push(Unsupported {
            span: SourceSpan {
                file: path.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "source".into(),
            reason: "expected a .cs source no larger than 1 MiB".into(),
        });
    } else {
        let mut parser = Parser::new();
        if parser
            .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
            .is_err()
        {
            blockers.push(Unsupported {
                span: SourceSpan {
                    file: path.into(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                construct: "parser".into(),
                reason: "C# Tree-sitter grammar unavailable".into(),
            });
        } else if let Some(tree) = parser.parse(source, None) {
            let root = tree.root_node();
            if root.has_error() {
                blockers.push(unsupported(
                    path,
                    root,
                    "invalid C# syntax or missing parse token",
                ));
            } else {
                visit(path, source, root, "", &mut structs, &mut blockers);
            }
        } else {
            blockers.push(Unsupported {
                span: SourceSpan {
                    file: path.into(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                construct: "parser".into(),
                reason: "C# parse unavailable".into(),
            });
        }
    }
    if structs.is_empty() && blockers.is_empty() {
        blockers.push(Unsupported {
            span: SourceSpan {
                file: path.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "source".into(),
            reason: "no public readonly primitive struct".into(),
        });
    }
    ValueReport {
        schema: VALUE_SCHEMA,
        source: path.into(),
        structs,
        blockers,
        verified_against_original: false,
        native_compiler_checked: false,
    }
}
