use crate::{
    CsharpSourceUnit, ExceptionCatch, ExceptionCompletion, ExceptionFlowTrace, ExceptionStep,
    named, replay_class_exception_flow, span, text,
};
use rustify_core::ir::SourceSpan;
use serde::Serialize;
use tree_sitter::{Node, Parser};

pub const CLASS_EXCEPTION_SOURCE_SCHEMA: &str = "rustify/csharp-class-exception-source@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassExceptionSourceReport {
    pub schema: &'static str,
    pub file: String,
    pub class_name: String,
    pub qualified_class_name: String,
    pub member_name: String,
    pub member_kind: String,
    pub member_span: SourceSpan,
    pub source_fingerprint: String,
    pub steps: Vec<ExceptionStep>,
    pub trace: ExceptionFlowTrace,
    pub bounded_ast_lowered: bool,
    pub original_csharp_executed: bool,
    pub source_semantics_verified: bool,
    pub generated_rust_compiled: bool,
    pub native_ready: bool,
}

fn fail(file: &str, node: Node<'_>, reason: &str) -> String {
    let where_ = span(file, node);
    format!(
        "{file}:{}:{}: {reason} ({})",
        where_.line,
        where_.column,
        node.kind()
    )
}

fn safe_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.'))
}

fn exception_type(name: &str) -> bool {
    matches!(
        name,
        "System.InvalidOperationException"
            | "System.NullReferenceException"
            | "System.ArgumentException"
    )
}

fn throw_expression(file: &str, source: &str, node: Node<'_>) -> Result<String, String> {
    if node.kind() != "object_creation_expression" {
        return Err(fail(
            file,
            node,
            "only throw new <fully-qualified-exception>() is modeled",
        ));
    }
    let ty = node
        .child_by_field_name("type")
        .ok_or_else(|| fail(file, node, "new exception type absent"))?;
    let tag = text(ty, source);
    if !exception_type(tag) || node.child_by_field_name("initializer").is_some() {
        return Err(fail(
            file,
            node,
            "exception requires an approved exact System type and no initializer",
        ));
    }
    let args = node
        .child_by_field_name("arguments")
        .ok_or_else(|| fail(file, node, "exception constructor arguments absent"))?;
    if !named(args).is_empty() {
        return Err(fail(
            file,
            node,
            "exception constructor arguments/side effects unbound",
        ));
    }
    Ok(tag.into())
}

fn console_marker(file: &str, source: &str, node: Node<'_>) -> Result<ExceptionStep, String> {
    if node.kind() != "invocation_expression" {
        return Err(fail(file, node, "unsupported expression side effect"));
    }
    let called = node
        .child_by_field_name("function")
        .ok_or_else(|| fail(file, node, "callee absent"))?;
    if text(called, source) != "System.Console.WriteLine" {
        return Err(fail(
            file,
            node,
            "only exact System.Console.WriteLine constant marker accepted",
        ));
    }
    let args = node
        .child_by_field_name("arguments")
        .ok_or_else(|| fail(file, node, "call arguments absent"))?;
    let args = named(args);
    if args.len() != 1 || args[0].kind() != "argument" {
        return Err(fail(
            file,
            node,
            "marker requires one by-value constant string",
        ));
    }
    let arg = named(args[0]);
    if arg.len() != 1 || arg[0].kind() != "string_literal" {
        return Err(fail(file, node, "marker argument must be a string literal"));
    }
    let literal = text(arg[0], source);
    let value = literal
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .ok_or_else(|| {
            fail(
                file,
                arg[0],
                "interpolated/verbatim string markers unsupported",
            )
        })?;
    if !safe_name(value) {
        return Err(fail(
            file,
            arg[0],
            "marker must contain only canonical ASCII tag characters",
        ));
    }
    Ok(ExceptionStep::Effect {
        label: value.into(),
    })
}

fn block(file: &str, source: &str, node: Node<'_>) -> Result<Vec<ExceptionStep>, String> {
    if node.kind() != "block" {
        return Err(fail(file, node, "only block-bodied members supported"));
    }
    let mut steps = Vec::new();
    for stmt in named(node) {
        match stmt.kind() {
            "comment" => {}
            "return_statement" => {
                let expr = named(stmt);
                if expr.len() != 1 || expr[0].kind() != "integer_literal" {
                    return Err(fail(file, stmt, "only constant i32 return is supported"));
                }
                let value = text(expr[0], source).replace('_', "");
                if !value.bytes().all(|byte| byte.is_ascii_digit()) {
                    return Err(fail(file, stmt, "return requires plain decimal i32"));
                }
                let value = value
                    .parse::<i32>()
                    .map_err(|_| fail(file, stmt, "return i32 literal is out of range"))?;
                steps.push(ExceptionStep::Return { value });
            }
            "throw_statement" => {
                let expression = named(stmt);
                if expression.len() != 1 {
                    return Err(fail(
                        file,
                        stmt,
                        "rethrow/implicit exception identity unbound",
                    ));
                }
                steps.push(ExceptionStep::Throw {
                    exception: throw_expression(file, source, expression[0])?,
                });
            }
            "expression_statement" => {
                let expression = named(stmt);
                if expression.len() != 1 {
                    return Err(fail(
                        file,
                        stmt,
                        "expected one explicit expression side effect",
                    ));
                }
                steps.push(console_marker(file, source, expression[0])?);
            }
            "try_statement" => {
                let body = stmt
                    .child_by_field_name("body")
                    .ok_or_else(|| fail(file, stmt, "try body missing"))?;
                let mut catch = None;
                let mut finally = Vec::new();
                let mut finally_seen = false;
                for arm in named(stmt) {
                    match arm.kind() {
                        "block" if arm.id() == body.id() => {}
                        "catch_clause" => {
                            if catch.is_some() {
                                return Err(fail(
                                    file,
                                    arm,
                                    "multiple catch clauses need CLR subtype ordering",
                                ));
                            }
                            let children = named(arm);
                            if children
                                .iter()
                                .any(|child| child.kind() == "catch_filter_clause")
                            {
                                return Err(fail(
                                    file,
                                    arm,
                                    "catch when filter ordering unsupported",
                                ));
                            }
                            let declaration = children
                                .iter()
                                .find(|child| child.kind() == "catch_declaration")
                                .ok_or_else(|| {
                                    fail(file, arm, "catch-all/ambiguous declaration unsupported")
                                })?;
                            let ty = declaration
                                .child_by_field_name("type")
                                .ok_or_else(|| fail(file, arm, "catch exception type missing"))?;
                            let tag = text(ty, source);
                            if !exception_type(tag)
                                || declaration.child_by_field_name("name").is_some()
                            {
                                return Err(fail(
                                    file,
                                    arm,
                                    "catch requires exact System exception without bound variable",
                                ));
                            }
                            let catch_body = arm
                                .child_by_field_name("body")
                                .ok_or_else(|| fail(file, arm, "catch body absent"))?;
                            catch = Some(ExceptionCatch {
                                exception: tag.into(),
                                body: block(file, source, catch_body)?,
                            });
                        }
                        "finally_clause" => {
                            if finally_seen {
                                return Err(fail(file, arm, "duplicate finally unsupported"));
                            }
                            finally_seen = true;
                            let children = named(arm);
                            if children.len() != 1 || children[0].kind() != "block" {
                                return Err(fail(file, arm, "finally body missing"));
                            }
                            finally = block(file, source, children[0])?;
                        }
                        _ => return Err(fail(file, arm, "unbound try child node")),
                    }
                }
                if !finally_seen && catch.is_none() {
                    return Err(fail(file, stmt, "try needs a catch or finally"));
                }
                if finally_seen && finally.is_empty() && catch.is_none() {
                    return Err(fail(
                        file,
                        stmt,
                        "empty finally has no model representation",
                    ));
                }
                steps.push(ExceptionStep::Try {
                    body: block(file, source, body)?,
                    catch,
                    finally,
                });
            }
            _ => {
                return Err(fail(
                    file,
                    stmt,
                    "C# statement outside strict exception subset; no synthetic success",
                ));
            }
        }
    }
    Ok(steps)
}

fn fingerprint(path: &str, source: &str, class: &str, member: &str, kind: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for part in [path, source, class, member, kind] {
        for byte in (part.len() as u64)
            .to_le_bytes()
            .iter()
            .chain(part.as_bytes())
        {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    format!("fnv1a64-v1:{hash:016x}")
}

fn qualified_class_name(
    root: Node<'_>,
    class: Node<'_>,
    source: &str,
    name: &str,
) -> Result<String, String> {
    let mut parts = Vec::new();
    let mut cursor = class.parent();
    while let Some(parent) = cursor {
        if parent.kind() == "namespace_declaration" {
            let namespace = parent
                .child_by_field_name("name")
                .ok_or("namespace declaration has no source name")?;
            parts.push(text(namespace, source).to_owned());
        }
        cursor = parent.parent();
    }
    parts.reverse();
    for node in named(root) {
        if node.kind() == "file_scoped_namespace_declaration" {
            let namespace = node
                .child_by_field_name("name")
                .ok_or("file-scoped namespace declaration has no source name")?;
            parts.insert(0, text(namespace, source).to_owned());
        }
    }
    parts.push(name.to_owned());
    let joined = parts.join(".");
    if !safe_name(&joined) || joined.split('.').any(|part| part.is_empty()) {
        return Err("namespace-qualified C# class name has unresolved binding".into());
    }
    Ok(joined)
}

fn collect_class<'a>(node: Node<'a>, source: &str, class: &str, matches: &mut Vec<Node<'a>>) {
    if node.kind() == "class_declaration"
        && node
            .child_by_field_name("name")
            .is_some_and(|name| text(name, source) == class)
    {
        matches.push(node);
    }
    for child in named(node) {
        collect_class(child, source, class, matches);
    }
}

pub fn lower_class_exception_source(
    unit: &CsharpSourceUnit,
    class_name: &str,
    member_name: &str,
    constructor: bool,
) -> Result<ClassExceptionSourceReport, String> {
    if !unit.path.ends_with(".cs")
        || unit.content.len() > 1024 * 1024
        || !safe_name(class_name)
        || class_name.contains('.')
        || !safe_name(member_name)
        || member_name.contains('.')
    {
        return Err("C5.51 requires bounded .cs source and exact unqualified names".into());
    }
    if constructor && class_name != member_name {
        return Err("constructor member must equal its C# class name".into());
    }
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .map_err(|_| "C# grammar unavailable")?;
    let tree = parser
        .parse(&unit.content, None)
        .ok_or("C# parser failed")?;
    let root = tree.root_node();
    if root.has_error() {
        return Err(fail(
            &unit.path,
            root,
            "C# source syntax has unresolved errors",
        ));
    }
    let mut classes = Vec::new();
    collect_class(root, &unit.content, class_name, &mut classes);
    if classes.len() != 1 {
        return Err(format!(
            "expected one uniquely selected class {class_name}, found {}",
            classes.len()
        ));
    }
    let class = classes[0];
    if named(class).iter().any(|child| {
        matches!(
            child.kind(),
            "base_list" | "type_parameter_list" | "parameter_list" | "attribute_list"
        )
    }) {
        return Err(fail(
            &unit.path,
            class,
            "class base/generics/primary constructor/attributes unbound",
        ));
    }
    let mut parent = class.parent();
    while let Some(node) = parent {
        if node.kind() == "class_declaration" {
            return Err(fail(&unit.path, class, "nested class semantics unbound"));
        }
        parent = node.parent();
    }
    let body = class
        .child_by_field_name("body")
        .ok_or_else(|| fail(&unit.path, class, "class body missing"))?;
    if named(body).iter().any(|child| {
        !matches!(
            child.kind(),
            "constructor_declaration" | "method_declaration" | "comment"
        )
    }) {
        return Err(fail(
            &unit.path,
            class,
            "exception source model requires a fieldless class without initializer-bearing members",
        ));
    }
    if named(body).iter().any(|child| {
        child.kind() == "constructor_declaration"
            && named(*child)
                .iter()
                .any(|part| part.kind() == "modifier" && text(*part, &unit.content) == "static")
    }) {
        return Err(fail(
            &unit.path,
            class,
            "static type initialization order unbound",
        ));
    }
    let qualified = qualified_class_name(root, class, &unit.content, class_name)?;

    let mut members = Vec::new();
    let expected_kind = if constructor {
        "constructor_declaration"
    } else {
        "method_declaration"
    };
    for node in named(body) {
        if node.kind() != expected_kind {
            continue;
        }
        if node
            .child_by_field_name("name")
            .is_some_and(|name| text(name, &unit.content) == member_name)
        {
            members.push(node);
        }
    }
    if members.len() != 1 {
        return Err(format!(
            "expected one exactly selected method/constructor {member_name}, found {}",
            members.len()
        ));
    }
    let member = members[0];
    let parameters = member
        .child_by_field_name("parameters")
        .ok_or_else(|| fail(&unit.path, member, "parameter list absent"))?;
    if !named(parameters).is_empty() {
        return Err(fail(
            &unit.path,
            member,
            "parameter binding is outside this source subset",
        ));
    }
    if named(member).iter().any(|child| {
        matches!(
            child.kind(),
            "attribute_list"
                | "type_parameter_list"
                | "constructor_initializer"
                | "explicit_interface_specifier"
                | "type_parameter_constraints_clause"
        )
    }) {
        return Err(fail(
            &unit.path,
            member,
            "member attributes/generics/chaining unresolved",
        ));
    }
    let modifiers = named(member)
        .into_iter()
        .filter(|child| child.kind() == "modifier")
        .map(|child| text(child, &unit.content))
        .collect::<Vec<_>>();
    if modifiers.iter().any(|value| {
        !matches!(
            *value,
            "public" | "private" | "internal" | "protected" | "static"
        )
    }) {
        return Err(fail(
            &unit.path,
            member,
            "async/extern/unsafe or unknown modifier unresolved",
        ));
    }
    if constructor {
        if modifiers.contains(&"static") {
            return Err(fail(
                &unit.path,
                member,
                "static constructor ordering unbound",
            ));
        }
    } else {
        if !modifiers.contains(&"static") {
            return Err(fail(
                &unit.path,
                member,
                "instance method dispatch and receiver unbound",
            ));
        }
        let returns = member
            .child_by_field_name("returns")
            .ok_or_else(|| fail(&unit.path, member, "method return type absent"))?;
        if text(returns, &unit.content) != "int" {
            return Err(fail(
                &unit.path,
                member,
                "source-model method requires exact int return",
            ));
        }
    }
    let method_body = member
        .child_by_field_name("body")
        .ok_or_else(|| fail(&unit.path, member, "member body absent"))?;
    let lowered = block(&unit.path, &unit.content, method_body)?;
    let kind = if constructor {
        "constructor"
    } else {
        "static_method"
    };
    let steps = if constructor {
        vec![ExceptionStep::Construct {
            type_name: class_name.into(),
            initialization: Vec::new(),
            body: lowered,
        }]
    } else {
        lowered
    };
    let trace = replay_class_exception_flow(&steps)?;
    if !constructor && trace.completion == ExceptionCompletion::Normal {
        return Err(fail(
            &unit.path,
            member,
            "int source method completed normally in modeled path; missing value",
        ));
    }
    if constructor && matches!(trace.completion, ExceptionCompletion::Returned(_)) {
        return Err(fail(
            &unit.path,
            member,
            "constructor cannot return a value",
        ));
    }
    Ok(ClassExceptionSourceReport {
        schema: CLASS_EXCEPTION_SOURCE_SCHEMA,
        file: unit.path.clone(),
        class_name: class_name.into(),
        qualified_class_name: qualified,
        member_name: member_name.into(),
        member_kind: kind.into(),
        member_span: span(&unit.path, member),
        source_fingerprint: fingerprint(&unit.path, &unit.content, class_name, member_name, kind),
        steps,
        trace,
        bounded_ast_lowered: true,
        original_csharp_executed: false,
        source_semantics_verified: false,
        generated_rust_compiled: false,
        native_ready: false,
    })
}
