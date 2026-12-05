use crate::{
    ClassIrClass, ClassIrParameter, ClassIrType, ClassOwnershipRequest, CsharpSourceUnit,
    VmCallable, VmClass, VmExpr, VmField, VmMemberInit, VmParameter, VmStatement, VmType,
    build_reference_class_ir, design_reference_class_execution, named, text, unsupported,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::{Node, Parser};

pub const CLASS_VM_LOWER_SCHEMA: &str = "rustify/csharp-class-vm-lower@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassVmLowerReport {
    pub schema: &'static str,
    pub root: String,
    pub executable_subset_lowered: bool,
    pub class: Option<VmClass>,
    pub blockers: Vec<Unsupported>,
    pub source_contracts_linked: bool,
    pub native_ready: bool,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

fn reject(at: &SourceSpan, why: &str) -> Unsupported {
    Unsupported {
        span: at.clone(),
        construct: "class_vm_subset".into(),
        reason: why.into(),
    }
}

fn field_type(ty: &ClassIrType, owner: &str) -> Result<VmType, Unsupported> {
    match (ty.spelling.as_str(), ty.binding.as_str()) {
        ("int", "builtin_value") => Ok(VmType::Int32),
        ("bool", "builtin_value") => Ok(VmType::Boolean),
        ("void", "builtin_value") => Ok(VmType::Void),
        (_, "declared_class") if ty.target_class.as_deref() == Some(owner) => {
            Ok(VmType::Reference(owner.into()))
        }
        _ => Err(reject(
            &ty.span,
            "C5.23 requires exact int/bool/void/self-class type binding",
        )),
    }
}

fn params(parameters: &[ClassIrParameter], owner: &str) -> Result<Vec<VmParameter>, Unsupported> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for parameter in parameters {
        if !parameter.modifiers.is_empty()
            || parameter.default_value.is_some()
            || !seen.insert(parameter.name.as_str())
        {
            return Err(reject(
                &parameter.span,
                "byref/params/default/duplicate constructor or method parameter blocked",
            ));
        }
        let ty = field_type(&parameter.declared_type, owner)?;
        if ty == VmType::Void {
            return Err(reject(&parameter.span, "void parameter blocked"));
        }
        out.push(VmParameter {
            name: parameter.name.clone(),
            ty,
        });
    }
    Ok(out)
}

fn find_span<'a>(root: Node<'a>, start: u32, end: u32, kind: &str) -> Option<Node<'a>> {
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        if node.kind() == kind
            && node.start_byte() == start as usize
            && node.end_byte() == end as usize
        {
            return Some(node);
        }
        pending.extend(named(node));
    }
    None
}

struct SourceBinder<'a> {
    path: &'a str,
    source: &'a str,
    owner: &'a str,
    fields: BTreeMap<String, VmType>,
    properties: BTreeMap<String, VmType>,
    parameters: BTreeMap<String, VmType>,
    methods: BTreeMap<String, (Vec<VmType>, VmType)>,
    constructor_parameters: Vec<VmType>,
    field_initialization: bool,
}

impl SourceBinder<'_> {
    fn fail(&self, node: Node<'_>, reason: &str) -> Unsupported {
        unsupported(self.path, node, reason)
    }

    fn expression(&self, node: Node<'_>) -> Result<(VmExpr, VmType), Unsupported> {
        let fail = |msg| self.fail(node, msg);
        match node.kind() {
            "integer_literal" => {
                let raw = text(node, self.source).replace('_', "");
                if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(fail("only plain decimal i32 literals supported"));
                }
                let value = raw
                    .parse::<i32>()
                    .map_err(|_| fail("i32 integer literal out of range"))?;
                Ok((VmExpr::Int32 { value }, VmType::Int32))
            }
            "boolean_literal" => Ok((
                VmExpr::Boolean {
                    value: text(node, self.source) == "true",
                },
                VmType::Boolean,
            )),
            "null_literal" => Ok((VmExpr::Null, VmType::Reference(self.owner.into()))),
            "this" | "this_expression" => {
                if self.field_initialization {
                    return Err(fail(
                        "instance this unavailable during a C# field initializer",
                    ));
                }
                Ok((VmExpr::This, VmType::Reference(self.owner.into())))
            }
            "identifier" => {
                let name = text(node, self.source);
                if let Some(ty) = self.parameters.get(name) {
                    Ok((VmExpr::Parameter { name: name.into() }, ty.clone()))
                } else if let Some(ty) = self.fields.get(name) {
                    if self.field_initialization {
                        return Err(fail(
                            "C# field initializer cannot read other instance fields",
                        ));
                    }
                    Ok((VmExpr::Field { name: name.into() }, ty.clone()))
                } else if let Some(ty) = self.properties.get(name) {
                    if self.field_initialization {
                        return Err(fail("C# field initializer cannot read instance properties"));
                    }
                    Ok((
                        VmExpr::Field {
                            name: format!("__property_{name}"),
                        },
                        ty.clone(),
                    ))
                } else {
                    Err(fail("unbound local/field; no guessed C# symbol"))
                }
            }
            "member_access_expression" => {
                if self.field_initialization {
                    return Err(fail("C# field initializer cannot access instance members"));
                }
                let target = node
                    .child_by_field_name("expression")
                    .ok_or_else(|| fail("member receiver missing"))?;
                let name = node
                    .child_by_field_name("name")
                    .ok_or_else(|| fail("member name missing"))?;
                if text(target, self.source) != "this" {
                    return Err(fail("nested/static/property field access unresolved"));
                }
                let field = text(name, self.source);
                if let Some(ty) = self.fields.get(field) {
                    Ok((VmExpr::Field { name: field.into() }, ty.clone()))
                } else if let Some(ty) = self.properties.get(field) {
                    Ok((
                        VmExpr::Field {
                            name: format!("__property_{field}"),
                        },
                        ty.clone(),
                    ))
                } else {
                    Err(fail("unbound this.Field/auto-property"))
                }
            }
            "parenthesized_expression" => {
                let parts = named(node);
                if parts.len() != 1 {
                    return Err(fail("invalid parenthesized C# expression"));
                }
                self.expression(parts[0])
            }
            "prefix_unary_expression" => {
                let spelling = text(node, self.source);
                let operands = named(node);
                if operands.len() != 1 {
                    return Err(fail("unary expression requires one operand"));
                }
                let (operand, ty) = self.expression(operands[0])?;
                match (spelling.as_bytes().first().copied(), ty) {
                    (Some(b'!'), VmType::Boolean) => Ok((
                        VmExpr::Not {
                            operand: Box::new(operand),
                        },
                        VmType::Boolean,
                    )),
                    (Some(b'-'), VmType::Int32) => Ok((
                        VmExpr::Negate {
                            operand: Box::new(operand),
                        },
                        VmType::Int32,
                    )),
                    _ => Err(fail("only typed unary bool ! and int - are supported")),
                }
            }
            "conditional_expression" => {
                let condition = node
                    .child_by_field_name("condition")
                    .ok_or_else(|| fail("ternary condition missing"))?;
                let true_node = node
                    .child_by_field_name("consequence")
                    .ok_or_else(|| fail("ternary true branch missing"))?;
                let false_node = node
                    .child_by_field_name("alternative")
                    .ok_or_else(|| fail("ternary false branch missing"))?;
                let (predicate, predicate_type) = self.expression(condition)?;
                if predicate_type != VmType::Boolean {
                    return Err(fail("ternary needs exact bool predicate"));
                }
                let (when_true, true_ty) = self.expression(true_node)?;
                let (when_false, false_ty) = self.expression(false_node)?;
                if true_ty != false_ty || true_ty == VmType::Void {
                    return Err(fail("ternary branches need same nonvoid bound type"));
                }
                Ok((
                    VmExpr::Conditional {
                        condition: Box::new(predicate),
                        when_true: Box::new(when_true),
                        when_false: Box::new(when_false),
                    },
                    true_ty,
                ))
            }
            "binary_expression" => {
                let left = node
                    .child_by_field_name("left")
                    .ok_or_else(|| fail("binary left missing"))?;
                let right = node
                    .child_by_field_name("right")
                    .ok_or_else(|| fail("binary right missing"))?;
                let operator = node
                    .child_by_field_name("operator")
                    .ok_or_else(|| fail("binary operator missing"))?;
                let (left, lt) = self.expression(left)?;
                let (right, rt) = self.expression(right)?;
                if lt != rt {
                    return Err(fail("implicit binary conversions are unsupported"));
                }
                let op = text(operator, self.source);
                let result = match (op, lt.clone()) {
                    ("+", VmType::Int32) => (
                        VmExpr::Add {
                            left: Box::new(left),
                            right: Box::new(right),
                        },
                        VmType::Int32,
                    ),
                    ("-", VmType::Int32) => (
                        VmExpr::Subtract {
                            left: Box::new(left),
                            right: Box::new(right),
                        },
                        VmType::Int32,
                    ),
                    ("&&", VmType::Boolean) => (
                        VmExpr::And {
                            left: Box::new(left),
                            right: Box::new(right),
                        },
                        VmType::Boolean,
                    ),
                    ("||", VmType::Boolean) => (
                        VmExpr::Or {
                            left: Box::new(left),
                            right: Box::new(right),
                        },
                        VmType::Boolean,
                    ),
                    (">", VmType::Int32) => (
                        VmExpr::GreaterThan {
                            left: Box::new(left),
                            right: Box::new(right),
                        },
                        VmType::Boolean,
                    ),
                    ("<", VmType::Int32) => (
                        VmExpr::LessThan {
                            left: Box::new(left),
                            right: Box::new(right),
                        },
                        VmType::Boolean,
                    ),
                    (">=", VmType::Int32) => (
                        VmExpr::GreaterEqual {
                            left: Box::new(left),
                            right: Box::new(right),
                        },
                        VmType::Boolean,
                    ),
                    ("<=", VmType::Int32) => (
                        VmExpr::LessEqual {
                            left: Box::new(left),
                            right: Box::new(right),
                        },
                        VmType::Boolean,
                    ),
                    ("==", VmType::Int32 | VmType::Boolean) => (
                        VmExpr::Equal {
                            left: Box::new(left),
                            right: Box::new(right),
                        },
                        VmType::Boolean,
                    ),
                    ("!=", VmType::Int32 | VmType::Boolean) => (
                        VmExpr::NotEqual {
                            left: Box::new(left),
                            right: Box::new(right),
                        },
                        VmType::Boolean,
                    ),
                    _ => return Err(fail("unsupported/possibly overloaded C# binary operator")),
                };
                Ok(result)
            }
            "object_creation_expression" => {
                if self.field_initialization {
                    return Err(fail(
                        "nested class allocation in field initializer not bound",
                    ));
                }
                let object_type = node
                    .child_by_field_name("type")
                    .ok_or_else(|| fail("new object type missing"))?;
                let spelling = text(object_type, self.source);
                let short = self.owner.rsplit('.').next().unwrap_or(self.owner);
                if spelling != short && spelling != self.owner {
                    return Err(fail("only source-bound same-class allocation supported"));
                }
                let mut initializers = Vec::new();
                if let Some(initializer) = node.child_by_field_name("initializer") {
                    let members = named(initializer);
                    if members.len() > 32 {
                        return Err(fail("object initializer exceeds 32 bounded members"));
                    }
                    let mut seen = BTreeSet::new();
                    for member in members {
                        if member.kind() != "assignment_expression" {
                            return Err(self.fail(member,
                                "collection/indexer/nested initializer is outside this class subset"));
                        }
                        let left = member
                            .child_by_field_name("left")
                            .ok_or_else(|| self.fail(member, "initializer lvalue missing"))?;
                        let right = member
                            .child_by_field_name("right")
                            .ok_or_else(|| self.fail(member, "initializer RHS missing"))?;
                        let operator = member
                            .child_by_field_name("operator")
                            .ok_or_else(|| self.fail(member, "initializer operator missing"))?;
                        if left.kind() != "identifier" || text(operator, self.source) != "=" {
                            return Err(self.fail(
                                member,
                                "only simple object field/property initializer assignments",
                            ));
                        }
                        let name = text(left, self.source);
                        if !seen.insert(name) {
                            return Err(self
                                .fail(member, "duplicate object initializer member not accepted"));
                        }
                        let (storage, wanted) = if let Some(ty) = self.fields.get(name) {
                            (name.to_owned(), ty.clone())
                        } else if let Some(ty) = self.properties.get(name) {
                            (format!("__property_{name}"), ty.clone())
                        } else {
                            return Err(self.fail(
                                member,
                                "new object initializer refers to unknown field/property",
                            ));
                        };
                        let (value, actual) = self.expression(right)?;
                        if actual != wanted {
                            return Err(self.fail(
                                member,
                                "new object initializer member value type mismatch",
                            ));
                        }
                        initializers.push(VmMemberInit { storage, value });
                    }
                }
                let arguments = node.child_by_field_name("arguments");
                let supplied = arguments.map_or_else(Vec::new, named);
                if supplied.len() != self.constructor_parameters.len() || supplied.len() > 16 {
                    return Err(fail(
                        "new self-class constructor arguments have wrong arity",
                    ));
                }
                let mut values = Vec::new();
                for (argument, expected) in supplied.into_iter().zip(&self.constructor_parameters) {
                    let (value, ty) = self.by_value_argument(argument)?;
                    if &ty != expected {
                        return Err(self.fail(argument, "object creation argument type mismatch"));
                    }
                    values.push(value);
                }
                Ok((
                    VmExpr::NewSelf {
                        args: values,
                        initializers,
                    },
                    VmType::Reference(self.owner.into()),
                ))
            }
            "invocation_expression" => {
                let called = node
                    .child_by_field_name("function")
                    .ok_or_else(|| fail("invocation target missing"))?;
                if text(called, self.source) == "object.ReferenceEquals" {
                    let arguments = node
                        .child_by_field_name("arguments")
                        .ok_or_else(|| fail("ReferenceEquals argument list missing"))?;
                    let args = named(arguments);
                    if args.len() != 2 || args.iter().any(|arg| arg.kind() != "argument") {
                        return Err(fail(
                            "ReferenceEquals requires exactly two by-value arguments",
                        ));
                    }
                    let (left, lt) = self.by_value_argument(args[0])?;
                    let (right, rt) = self.by_value_argument(args[1])?;
                    if !matches!(lt, VmType::Reference(_)) || lt != rt {
                        return Err(fail("ReferenceEquals needs two exact class handles"));
                    }
                    Ok((
                        VmExpr::ReferenceEquals {
                            left: Box::new(left),
                            right: Box::new(right),
                        },
                        VmType::Boolean,
                    ))
                } else {
                    let (method, args, returns) = self.method_invocation(node)?;
                    Ok((VmExpr::Invoke { method, args }, returns))
                }
            }
            _ => Err(fail(
                "C# expression outside bounded executable class subset",
            )),
        }
    }

    fn by_value_argument(&self, argument: Node<'_>) -> Result<(VmExpr, VmType), Unsupported> {
        let parts = named(argument);
        let raw = text(argument, self.source).trim();
        if argument.kind() != "argument" {
            return Err(self.fail(argument, "expected an ordinary by-value argument"));
        }
        if parts.len() == 1 && raw == text(parts[0], self.source) {
            return self.expression(parts[0]);
        }
        if parts.is_empty() {
            match raw {
                "this" if !self.field_initialization => {
                    return Ok((VmExpr::This, VmType::Reference(self.owner.into())));
                }
                "true" => return Ok((VmExpr::Boolean { value: true }, VmType::Boolean)),
                "false" => return Ok((VmExpr::Boolean { value: false }, VmType::Boolean)),
                "null" => return Ok((VmExpr::Null, VmType::Reference(self.owner.into()))),
                _ => {}
            }
            if !raw.is_empty() && raw.bytes().all(|byte| byte.is_ascii_digit()) {
                let value = raw
                    .parse::<i32>()
                    .map_err(|_| self.fail(argument, "positional decimal literal exceeds i32"))?;
                return Ok((VmExpr::Int32 { value }, VmType::Int32));
            }
        }
        Err(self.fail(
            argument,
            "only exact source-positioned by-value arguments supported",
        ))
    }

    fn method_invocation(
        &self,
        node: Node<'_>,
    ) -> Result<(String, Vec<VmExpr>, VmType), Unsupported> {
        if node.kind() != "invocation_expression" {
            return Err(self.fail(node, "only ordinary invocation expressions supported"));
        }
        let function = node
            .child_by_field_name("function")
            .ok_or_else(|| self.fail(node, "unresolved function expression"))?;
        let name = match function.kind() {
            "identifier" => text(function, self.source),
            "member_access_expression" => {
                let receiver = function
                    .child_by_field_name("expression")
                    .ok_or_else(|| self.fail(function, "instance call receiver missing"))?;
                let name = function
                    .child_by_field_name("name")
                    .ok_or_else(|| self.fail(function, "instance call method absent"))?;
                if text(receiver, self.source) != "this" {
                    return Err(self.fail(function, "only this/current-instance calls supported"));
                }
                text(name, self.source)
            }
            _ => {
                return Err(self.fail(
                    function,
                    "indirect, static, virtual, delegate or property call unbound",
                ));
            }
        };
        let (expected, returns) = self.methods.get(name).ok_or_else(|| {
            self.fail(
                function,
                "instance call must resolve to exact local ordinary method",
            )
        })?;
        let argument_list = node
            .child_by_field_name("arguments")
            .ok_or_else(|| self.fail(node, "instance call arguments missing"))?;
        let supplied = named(argument_list);
        if supplied.len() != expected.len() || supplied.len() > 16 {
            return Err(self.fail(node, "instance call arity differs from source-bound method"));
        }
        let mut args = Vec::new();
        for (argument, wanted) in supplied.into_iter().zip(expected) {
            let (expr, ty) = self.by_value_argument(argument)?;
            if &ty != wanted {
                return Err(self.fail(
                    argument,
                    "instance call argument type differs from source-bound parameter",
                ));
            }
            args.push(expr);
        }
        Ok((name.into(), args, returns.clone()))
    }

    fn assignment_field(&self, node: Node<'_>) -> Result<String, Unsupported> {
        let name = match node.kind() {
            "identifier" => text(node, self.source),
            "member_access_expression" => {
                let target = node
                    .child_by_field_name("expression")
                    .ok_or_else(|| self.fail(node, "assignment receiver missing"))?;
                let field = node
                    .child_by_field_name("name")
                    .ok_or_else(|| self.fail(node, "assignment member missing"))?;
                if text(target, self.source) != "this" {
                    return Err(self.fail(node, "only this.Field assignment supported"));
                }
                text(field, self.source)
            }
            _ => return Err(self.fail(node, "assignment requires a direct instance field")),
        };
        if self.parameters.contains_key(name) {
            return Err(self.fail(node, "local/parameter assignment not yet lowered"));
        }
        if self.fields.contains_key(name) {
            Ok(name.into())
        } else if self.properties.contains_key(name) {
            Ok(format!("__property_{name}"))
        } else {
            Err(self.fail(node, "field/auto-property assignment target unbound"))
        }
    }

    fn conditional_statement(
        &self,
        stmt: Node<'_>,
        returns: &VmType,
        depth: usize,
    ) -> Result<VmStatement, Unsupported> {
        if depth > 16 {
            return Err(self.fail(stmt, "else-if nesting exceeds 16 branches"));
        }
        let condition = stmt
            .child_by_field_name("condition")
            .ok_or_else(|| self.fail(stmt, "if condition missing"))?;
        let consequence = stmt
            .child_by_field_name("consequence")
            .ok_or_else(|| self.fail(stmt, "if consequence missing"))?;
        let (condition, ty) = self.expression(condition)?;
        if ty != VmType::Boolean {
            return Err(self.fail(stmt, "if requires exactly bound bool condition"));
        }
        if consequence.kind() != "block" {
            return Err(self.fail(stmt, "if consequence needs braces, no guessed scope"));
        }
        let then_body = self.block(consequence, returns, false, depth + 1)?;
        let else_body = match stmt.child_by_field_name("alternative") {
            Some(alternative) if alternative.kind() == "block" => {
                self.block(alternative, returns, false, depth + 1)?
            }
            Some(alternative) if alternative.kind() == "if_statement" => {
                vec![self.conditional_statement(alternative, returns, depth + 1)?]
            }
            Some(_) => {
                return Err(self.fail(stmt, "unbraced else semantics outside bounded class slice"));
            }
            None => Vec::new(),
        };
        Ok(VmStatement::If {
            condition,
            then_body,
            else_body,
        })
    }

    fn definitely_returns(statements: &[VmStatement]) -> bool {
        statements.iter().any(|statement| match statement {
            VmStatement::Return { .. } => true,
            VmStatement::If {
                then_body,
                else_body,
                ..
            } => {
                !else_body.is_empty()
                    && Self::definitely_returns(then_body)
                    && Self::definitely_returns(else_body)
            }
            VmStatement::SetField { .. } | VmStatement::Invoke { .. } => false,
        })
    }

    fn block(
        &self,
        node: Node<'_>,
        returns: &VmType,
        require_total_return: bool,
        depth: usize,
    ) -> Result<Vec<VmStatement>, Unsupported> {
        if depth > 16 {
            return Err(self.fail(node, "conditional branch depth exceeds 16"));
        }
        if node.kind() != "block" {
            return Err(self.fail(node, "constructor/method requires a block body"));
        }
        let statements = named(node)
            .into_iter()
            .filter(|child| child.kind() != "comment")
            .collect::<Vec<_>>();
        if statements.len() > 256 {
            return Err(self.fail(node, "source block exceeds 256 statements"));
        }
        let mut out = Vec::new();
        for (index, stmt) in statements.iter().enumerate() {
            if Self::definitely_returns(&out) {
                return Err(self.fail(
                    *stmt,
                    "source statement is unreachable after guaranteed return",
                ));
            }
            match stmt.kind() {
                "if_statement" => {
                    out.push(self.conditional_statement(*stmt, returns, depth)?);
                }
                "expression_statement" => {
                    let exprs = named(*stmt);
                    if exprs.len() != 1 {
                        return Err(self.fail(*stmt, "expression statement needs one expression"));
                    }
                    if exprs[0].kind() == "invocation_expression" {
                        let (method, args, _) = self.method_invocation(exprs[0])?;
                        out.push(VmStatement::Invoke { method, args });
                        continue;
                    }
                    if exprs[0].kind() != "assignment_expression" {
                        return Err(
                            self.fail(*stmt, "only direct field assignment or instance call")
                        );
                    }
                    let assignment = exprs[0];
                    let left = assignment
                        .child_by_field_name("left")
                        .ok_or_else(|| self.fail(assignment, "assignment left missing"))?;
                    let right = assignment
                        .child_by_field_name("right")
                        .ok_or_else(|| self.fail(assignment, "assignment right missing"))?;
                    let operator = assignment
                        .child_by_field_name("operator")
                        .ok_or_else(|| self.fail(assignment, "assignment operator missing"))?;
                    if text(operator, self.source) != "=" {
                        return Err(self.fail(assignment, "compound assignment not supported"));
                    }
                    let name = self.assignment_field(left)?;
                    let (value, ty) = self.expression(right)?;
                    let storage_type = self.fields.get(&name).or_else(|| {
                        name.strip_prefix("__property_")
                            .and_then(|property| self.properties.get(property))
                    });
                    if storage_type != Some(&ty) {
                        return Err(
                            self.fail(assignment, "field/auto-property assignment type mismatch")
                        );
                    }
                    out.push(VmStatement::SetField { name, value });
                }
                "return_statement" => {
                    if index + 1 != statements.len() {
                        return Err(self.fail(*stmt, "return must be terminal in this slice"));
                    }
                    let values = named(*stmt);
                    if *returns == VmType::Void {
                        if !values.is_empty() {
                            return Err(self.fail(*stmt, "void cannot return a value"));
                        }
                        out.push(VmStatement::Return { value: None });
                    } else {
                        let (expr, ty) = match values.as_slice() {
                            [expression] => self.expression(*expression)?,
                            [] if text(*stmt, self.source).trim() == "return this;" => {
                                (VmExpr::This, VmType::Reference(self.owner.into()))
                            }
                            _ => {
                                return Err(
                                    self.fail(*stmt, "nonvoid method requires a return value")
                                );
                            }
                        };
                        if &ty != returns {
                            return Err(self.fail(*stmt, "method return type mismatch"));
                        }
                        out.push(VmStatement::Return { value: Some(expr) });
                    }
                }
                _ => {
                    return Err(self.fail(
                        *stmt,
                        "only direct field assignment and terminal return supported",
                    ));
                }
            }
        }
        if require_total_return && *returns != VmType::Void && !Self::definitely_returns(&out) {
            return Err(self.fail(node, "nonvoid method has an unterminated return path"));
        }
        Ok(out)
    }
}

struct CallableContext<'a, 'tree> {
    class: &'a ClassIrClass,
    path: &'a str,
    source: &'a str,
    root: Node<'tree>,
    field_types: &'a BTreeMap<String, VmType>,
    property_types: &'a BTreeMap<String, VmType>,
    methods: &'a BTreeMap<String, (Vec<VmType>, VmType)>,
    constructor_parameters: &'a [VmType],
}

fn callable(
    context: &CallableContext<'_, '_>,
    name: &str,
    parameters: &[ClassIrParameter],
    ret: VmType,
    location: &SourceSpan,
    kind: &str,
) -> Result<VmCallable, Unsupported> {
    let node = find_span(context.root, location.start, location.end, kind)
        .ok_or_else(|| reject(location, "member source AST does not match class IR span"))?;
    if named(node)
        .iter()
        .any(|child| child.kind() == "constructor_initializer")
    {
        return Err(reject(
            location,
            "this/base constructor chains are unresolved",
        ));
    }
    let params = params(parameters, &context.class.qualified_name)?;
    let binder = SourceBinder {
        path: context.path,
        source: context.source,
        owner: &context.class.qualified_name,
        fields: context.field_types.clone(),
        properties: context.property_types.clone(),
        parameters: params
            .iter()
            .map(|p| (p.name.clone(), p.ty.clone()))
            .collect(),
        methods: context.methods.clone(),
        constructor_parameters: context.constructor_parameters.to_vec(),
        field_initialization: false,
    };
    let body = node
        .child_by_field_name("body")
        .ok_or_else(|| reject(location, "expression-bodied member blocked"))?;
    Ok(VmCallable {
        name: name.into(),
        parameters: params,
        returns: ret.clone(),
        body: binder.block(body, &ret, true, 0)?,
        span: location.clone(),
    })
}

#[must_use]
pub fn lower_reference_class_vm(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
) -> ClassVmLowerReport {
    let design = design_reference_class_execution(root, sources, requests);
    let ir = build_reference_class_ir(root, sources, requests);
    let mut report = ClassVmLowerReport {
        schema: CLASS_VM_LOWER_SCHEMA,
        root: root.into(),
        executable_subset_lowered: false,
        class: None,
        blockers: design.blockers,
        source_contracts_linked: design.source_contracts_linked,
        native_ready: false,
        verified_against_original: false,
        native_compiler_checked: false,
    };
    report.blockers.extend(ir.blockers);
    if !design.execution_contract_catalogued
        || !ir.declarations_catalogued
        || sources.len() != 1
        || ir.classes.len() != 1
        || !report.blockers.is_empty()
    {
        if report.blockers.is_empty() {
            report.blockers.push(reject(
                &SourceSpan {
                    file: root.into(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                "C5.23 requires exactly one source file and one class",
            ));
        }
        return report;
    }
    let class = &ir.classes[0];
    let source = &sources[0];
    if class.file != source.path
        || class.class_kind != "clr_reference_instance_class"
        || !class.modifiers.iter().any(|m| m == "sealed")
        || class
            .modifiers
            .iter()
            .any(|m| !matches!(m.as_str(), "sealed" | "public" | "internal"))
        || !class.base_types.is_empty()
        || class.constructors.len() > 1
    {
        report.blockers.push(reject(
            &class.span,
            "C5.76 requires one sealed non-inheriting class, no overloads/attributes",
        ));
        return report;
    }
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .is_err()
    {
        report
            .blockers
            .push(reject(&class.span, "C# source parser unavailable"));
        return report;
    }
    let Some(tree) = parser.parse(&source.content, None) else {
        report
            .blockers
            .push(reject(&class.span, "C# source parsing failed"));
        return report;
    };
    if tree.root_node().has_error()
        || find_span(
            tree.root_node(),
            class.span.start,
            class.span.end,
            "class_declaration",
        )
        .is_none()
    {
        report
            .blockers
            .push(reject(&class.span, "class source span/parser mismatch"));
        return report;
    }
    let mut fields = Vec::new();
    let mut types = BTreeMap::new();
    for field in &class.fields {
        if field
            .modifiers
            .iter()
            .any(|m| !matches!(m.as_str(), "public" | "internal"))
            || types.contains_key(&field.name)
            || field.name.starts_with("__property_")
        {
            report.blockers.push(reject(
                &field.span,
                "static/readonly/volatile/duplicate/private fields outside subset",
            ));
            return report;
        }
        let ty = match field_type(&field.declared_type, &class.qualified_name) {
            Ok(ty) if ty != VmType::Void => ty,
            Ok(_) => {
                report
                    .blockers
                    .push(reject(&field.span, "void field unsupported"));
                return report;
            }
            Err(reason) => {
                report.blockers.push(reason);
                return report;
            }
        };
        types.insert(field.name.clone(), ty.clone());
        fields.push(VmField {
            name: field.name.clone(),
            ty,
            initializer: None,
            span: field.span.clone(),
        });
    }
    let mut property_types = BTreeMap::new();
    for property in &class.properties {
        let ty = match field_type(&property.declared_type, &class.qualified_name) {
            Ok(VmType::Int32) => VmType::Int32,
            Ok(VmType::Boolean) => VmType::Boolean,
            _ => {
                report.blockers.push(reject(
                    &property.span,
                    "auto property requires a directly bound int/bool type",
                ));
                return report;
            }
        };
        if property
            .modifiers
            .iter()
            .any(|value| !matches!(value.as_str(), "public" | "internal"))
            || types.contains_key(&property.name)
            || property_types.contains_key(&property.name)
            || property.name.starts_with("__property_")
            || types.contains_key(&format!("__property_{}", property.name))
        {
            report.blockers.push(reject(
                &property.span,
                "auto property must be unique, mutable and nonstatic",
            ));
            return report;
        }
        let Some(property_node) = find_span(
            tree.root_node(),
            property.span.start,
            property.span.end,
            "property_declaration",
        ) else {
            report.blockers.push(reject(
                &property.span,
                "auto-property source AST/span mismatch",
            ));
            return report;
        };
        let accessors = property_node.child_by_field_name("accessors");
        if property_node.child_by_field_name("value").is_some() || accessors.is_none() {
            report.blockers.push(reject(
                &property.span,
                "expression-bodied property has unresolved getter side effects",
            ));
            return report;
        }
        let Some(accessors) = accessors else {
            unreachable!()
        };
        let children = named(accessors);
        if children.len() != 2
            || children.iter().any(|node| {
                node.kind() != "accessor_declaration"
                    || node.child_by_field_name("body").is_some()
                    || named(*node).iter().any(|child| child.kind() == "modifier")
            })
        {
            report.blockers.push(reject(
                &property.span,
                "only two unmodified auto get;set; accessors are allowed",
            ));
            return report;
        }
        let names = children
            .iter()
            .filter_map(|node| {
                node.child_by_field_name("name")
                    .map(|value| text(value, &source.content))
            })
            .collect::<Vec<_>>();
        if names != ["get", "set"] && names != ["set", "get"] {
            report.blockers.push(reject(
                &property.span,
                "auto property must declare one get and one set",
            ));
            return report;
        }
        let postfix = &source.content[accessors.end_byte()..property_node.end_byte()];
        if postfix.chars().any(|ch| ch == '=') {
            report.blockers.push(reject(
                &property.span,
                "property initializer order is not modeled",
            ));
            return report;
        }
        let storage = format!("__property_{}", property.name);
        fields.push(VmField {
            name: storage,
            ty: ty.clone(),
            initializer: None,
            span: property.span.clone(),
        });
        property_types.insert(property.name.clone(), ty);
    }
    let constructor_parameters = if let Some(constructor) = class.constructors.first() {
        let params = match params(&constructor.parameters, &class.qualified_name) {
            Ok(params) => params,
            Err(reason) => {
                report.blockers.push(reason);
                return report;
            }
        };
        params.into_iter().map(|p| p.ty).collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let mut method_signatures = BTreeMap::new();
    for method in &class.methods {
        if method.modifiers != vec!["public"] || method_signatures.contains_key(&method.name) {
            report.blockers.push(reject(
                &method.span,
                "overloaded/nonpublic or static method binding not supported",
            ));
            return report;
        }
        let method_params = match params(&method.parameters, &class.qualified_name) {
            Ok(params) => params,
            Err(reason) => {
                report.blockers.push(reason);
                return report;
            }
        };
        let returns = match field_type(&method.return_type, &class.qualified_name) {
            Ok(ty) => ty,
            Err(reason) => {
                report.blockers.push(reason);
                return report;
            }
        };
        method_signatures.insert(
            method.name.clone(),
            (method_params.into_iter().map(|p| p.ty).collect(), returns),
        );
    }
    let binder = SourceBinder {
        path: &source.path,
        source: &source.content,
        owner: &class.qualified_name,
        fields: types.clone(),
        properties: property_types.clone(),
        parameters: BTreeMap::new(),
        methods: BTreeMap::new(),
        constructor_parameters: Vec::new(),
        field_initialization: true,
    };
    for (target, declared) in fields.iter_mut().zip(&class.fields) {
        if let Some(opaque) = &declared.initializer {
            let Some(node) = find_span(
                tree.root_node(),
                opaque.span.start,
                opaque.span.end,
                &opaque.syntax_kind,
            ) else {
                report.blockers.push(reject(
                    &opaque.span,
                    "field initializer AST source mismatch",
                ));
                return report;
            };
            match binder.expression(node) {
                Ok((expr, ty)) if ty == target.ty => target.initializer = Some(expr),
                Ok(_) => {
                    report
                        .blockers
                        .push(reject(&opaque.span, "field initializer type mismatch"));
                    return report;
                }
                Err(reason) => {
                    report.blockers.push(reason);
                    return report;
                }
            }
        }
    }
    let context = CallableContext {
        class,
        path: &source.path,
        source: &source.content,
        root: tree.root_node(),
        field_types: &types,
        property_types: &property_types,
        methods: &method_signatures,
        constructor_parameters: &constructor_parameters,
    };
    let ctor = if let Some(ctor) = class.constructors.first() {
        if ctor.modifiers.iter().any(|m| m != "public") {
            report
                .blockers
                .push(reject(&ctor.span, "constructor must be public"));
            return report;
        }
        match callable(
            &context,
            &ctor.name,
            &ctor.parameters,
            VmType::Void,
            &ctor.span,
            "constructor_declaration",
        ) {
            Ok(c) => Some(c),
            Err(reason) => {
                report.blockers.push(reason);
                return report;
            }
        }
    } else {
        None
    };
    let mut methods = Vec::new();
    let mut names = BTreeSet::new();
    for method in &class.methods {
        if method.modifiers != vec!["public"] || !names.insert(method.name.as_str()) {
            report.blockers.push(reject(
                &method.span,
                "only public ordinary nonoverloaded instance methods supported",
            ));
            return report;
        }
        let ret = match field_type(&method.return_type, &class.qualified_name) {
            Ok(ret) => ret,
            Err(reason) => {
                report.blockers.push(reason);
                return report;
            }
        };
        match callable(
            &context,
            &method.name,
            &method.parameters,
            ret,
            &method.span,
            "method_declaration",
        ) {
            Ok(c) => methods.push(c),
            Err(reason) => {
                report.blockers.push(reason);
                return report;
            }
        }
    }
    report.class = Some(VmClass {
        qualified_name: class.qualified_name.clone(),
        fields,
        constructor: ctor,
        methods,
        span: class.span.clone(),
    });
    report.executable_subset_lowered = true;
    report
}
