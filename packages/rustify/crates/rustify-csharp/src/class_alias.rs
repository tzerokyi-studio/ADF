use crate::{
    ClassGraphReport, CsharpSourceUnit, analyze_reference_workspace_sources, named, span, text,
    unsupported,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::{Node, Parser};

pub const CLASS_ALIAS_SCHEMA: &str = "rustify/csharp-class-alias@2";
pub const CLASS_IDENTITY_SCHEMA: &str = "rustify/csharp-reference-identity@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassIdentityObservation {
    pub kind: String,
    pub left: String,
    pub right: Option<String>,
    pub left_provenance: Option<String>,
    pub right_provenance: Option<String>,
    pub result: String,
    pub reason: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassIdentityMethod {
    pub file: String,
    pub owner: String,
    pub name: String,
    pub span: SourceSpan,
    pub observations: Vec<ClassIdentityObservation>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassIdentityReport {
    pub schema: &'static str,
    pub root: String,
    pub methods: Vec<ClassIdentityMethod>,
    pub blockers: Vec<Unsupported>,
    pub syntax_analyzed: bool,
    pub analysis_complete: bool,
    pub native_ready: bool,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassAliasEvent {
    pub kind: String,
    pub slot: String,
    pub from_slot: Option<String>,
    pub provenance: Option<String>,
    pub declared_class: String,
    pub nullability: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassAliasMethod {
    pub file: String,
    pub owner: String,
    pub name: String,
    pub span: SourceSpan,
    pub events: Vec<ClassAliasEvent>,
    pub observations: Vec<ClassIdentityObservation>,
    pub straight_line_complete: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassAliasReport {
    pub schema: &'static str,
    pub root: String,
    pub methods: Vec<ClassAliasMethod>,
    pub blockers: Vec<Unsupported>,
    pub syntax_analyzed: bool,
    pub analysis_complete: bool,
    pub native_ready: bool,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

#[derive(Clone)]
pub(crate) struct Handle {
    pub(crate) class_name: String,
    pub(crate) provenance: Option<String>,
    pub(crate) nullability: String,
}

#[derive(Clone)]
pub(crate) struct MethodWalk<'a> {
    pub(crate) path: &'a str,
    pub(crate) source: &'a str,
    pub(crate) owner: String,
    pub(crate) known: &'a BTreeSet<String>,
    pub(crate) slots: BTreeMap<String, Handle>,
    pub(crate) events: Vec<ClassAliasEvent>,
    pub(crate) observations: Vec<ClassIdentityObservation>,
}

pub(crate) fn referenced_class(
    owner: &str,
    spelling: &str,
    known: &BTreeSet<String>,
) -> Option<String> {
    let ty = spelling.trim();
    if ty.is_empty()
        || !ty.split('.').all(|segment| {
            !segment.is_empty()
                && segment
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                && segment
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
    {
        return None;
    }
    let full = if ty.contains('.') {
        ty.to_owned()
    } else {
        let namespace = owner.rsplit_once('.').map(|(ns, _)| ns).unwrap_or("");
        if namespace.is_empty() {
            ty.to_owned()
        } else {
            format!("{namespace}.{ty}")
        }
    };
    known.contains(&full).then_some(full)
}

impl MethodWalk<'_> {
    fn event(
        &mut self,
        kind: &str,
        slot: &str,
        from_slot: Option<&str>,
        handle: &Handle,
        node: Node<'_>,
    ) {
        self.events.push(ClassAliasEvent {
            kind: kind.into(),
            slot: slot.into(),
            from_slot: from_slot.map(str::to_owned),
            provenance: handle.provenance.clone(),
            declared_class: handle.class_name.clone(),
            nullability: handle.nullability.clone(),
            span: span(self.path, node),
        });
    }

    fn handle_expression(
        &mut self,
        node: Node<'_>,
        expected: &str,
    ) -> Result<(Handle, &'static str, Option<String>), Unsupported> {
        match node.kind() {
            "identifier" => {
                let name = text(node, self.source);
                let Some(handle) = self.slots.get(name) else {
                    return Err(unsupported(
                        self.path,
                        node,
                        "reference expression must name a known local or parameter",
                    ));
                };
                if handle.class_name != expected {
                    return Err(unsupported(
                        self.path,
                        node,
                        "reference assignment needs identical resolved class types; casts and subtyping blocked",
                    ));
                }
                Ok((handle.clone(), "alias", Some(name.into())))
            }
            "null_literal" => Ok((
                Handle {
                    class_name: expected.into(),
                    provenance: None,
                    nullability: "null".into(),
                },
                "null",
                None,
            )),
            "object_creation_expression" => {
                let ty = node
                    .child_by_field_name("type")
                    .or_else(|| {
                        named(node)
                            .into_iter()
                            .find(|n| matches!(n.kind(), "identifier" | "qualified_name"))
                    })
                    .ok_or_else(|| {
                        unsupported(
                            self.path,
                            node,
                            "new expression needs explicit, exactly resolved class type",
                        )
                    })?;
                let actual = referenced_class(&self.owner, text(ty, self.source), self.known)
                    .ok_or_else(|| {
                        unsupported(
                            self.path,
                            ty,
                            "new class target unresolved; no inferred constructor type",
                        )
                    })?;
                if actual != expected {
                    return Err(unsupported(
                        self.path,
                        node,
                        "new class type mismatches assignment target",
                    ));
                }
                let nodes = named(node);
                let args = nodes
                    .iter()
                    .find(|n| n.kind() == "argument_list")
                    .copied()
                    .ok_or_else(|| {
                        unsupported(self.path, node, "new expression argument list is missing")
                    })?;
                if !named(args).is_empty()
                    || nodes
                        .iter()
                        .any(|n| n.id() != ty.id() && n.id() != args.id())
                {
                    return Err(unsupported(
                        self.path,
                        node,
                        "constructor arguments, initializers and nested allocations need effect binding",
                    ));
                }
                Ok((
                    Handle {
                        class_name: actual,
                        provenance: Some(format!("new:{}:{}", self.path, node.start_byte())),
                        nullability: "nonnull_at_new".into(),
                    },
                    "new",
                    None,
                ))
            }
            "parenthesized_expression" => {
                let inner = named(node);
                if inner.len() != 1 {
                    return Err(unsupported(self.path, node, "invalid parenthesized handle"));
                }
                self.handle_expression(inner[0], expected)
            }
            _ => Err(unsupported(
                self.path,
                node,
                format!(
                    "reference expression {} requires typed alias/effect analysis",
                    node.kind()
                ),
            )),
        }
    }

    fn identity_operand(&self, node: Node<'_>) -> Result<(String, Option<Handle>), Unsupported> {
        match node.kind() {
            "identifier" => {
                let slot = text(node, self.source);
                let handle = self.slots.get(slot).ok_or_else(|| {
                    unsupported(
                        self.path,
                        node,
                        "identity operand is not a declared local class handle",
                    )
                })?;
                Ok((slot.into(), Some(handle.clone())))
            }
            "null_literal" => Ok(("null".into(), None)),
            "parenthesized_expression" => {
                let elements = named(node);
                if elements.len() != 1 {
                    return Err(unsupported(
                        self.path,
                        node,
                        "invalid parenthesized identity operand",
                    ));
                }
                self.identity_operand(elements[0])
            }
            _ => Err(unsupported(
                self.path,
                node,
                "identity operand needs a pure known class handle or literal null",
            )),
        }
    }

    fn record_reference_equals(&mut self, node: Node<'_>) -> Result<(), Unsupported> {
        let function = node
            .child_by_field_name("function")
            .ok_or_else(|| unsupported(self.path, node, "comparison target missing"))?;
        if text(function, self.source) != "object.ReferenceEquals"
            || function.kind() != "member_access_expression"
        {
            return Err(unsupported(
                self.path,
                node,
                "only exact object.ReferenceEquals is modeled; overload binding unresolved",
            ));
        }
        let list = node
            .child_by_field_name("arguments")
            .ok_or_else(|| unsupported(self.path, node, "comparison arguments missing"))?;
        let args = named(list);
        if args.len() != 2 {
            return Err(unsupported(
                self.path,
                list,
                "object.ReferenceEquals requires two positional arguments",
            ));
        }
        let mut operands = Vec::new();
        for arg in args {
            if arg.kind() != "argument"
                || arg.child_by_field_name("name").is_some()
                || text(arg, self.source).trim_start().starts_with("ref ")
                || text(arg, self.source).trim_start().starts_with("out ")
                || text(arg, self.source).trim_start().starts_with("in ")
            {
                return Err(unsupported(
                    self.path,
                    arg,
                    "named/ref/out comparison arguments require CLR overload binding",
                ));
            }
            let parts = named(arg);
            if parts.len() != 1 {
                return Err(unsupported(
                    self.path,
                    arg,
                    "identity argument is ambiguous",
                ));
            }
            operands.push(self.identity_operand(parts[0])?);
        }
        let (left, a) = &operands[0];
        let (right, b) = &operands[1];
        let a_token = a.as_ref().and_then(|h| h.provenance.clone());
        let b_token = b.as_ref().and_then(|h| h.provenance.clone());
        let (result, reason) = match (a.as_ref(), b.as_ref()) {
            (None, None) => ("definitely_true", "both_literal_null"),
            (Some(handle), None) | (None, Some(handle)) if handle.nullability == "null" => {
                ("definitely_true", "both_null")
            }
            (Some(handle), None) | (None, Some(handle))
                if matches!(
                    handle.nullability.as_str(),
                    "nonnull_at_new" | "nonnull_by_guard"
                ) =>
            {
                ("definitely_false", "nonnull_vs_null")
            }
            (Some(aa), Some(bb)) if aa.nullability == "null" && bb.nullability == "null" => {
                ("definitely_true", "both_null")
            }
            (Some(aa), Some(bb))
                if (aa.nullability == "null"
                    && matches!(
                        bb.nullability.as_str(),
                        "nonnull_at_new" | "nonnull_by_guard"
                    ))
                    || (bb.nullability == "null"
                        && matches!(
                            aa.nullability.as_str(),
                            "nonnull_at_new" | "nonnull_by_guard"
                        )) =>
            {
                ("definitely_false", "nonnull_vs_null")
            }
            (Some(aa), Some(bb)) if aa.provenance.is_some() && aa.provenance == bb.provenance => {
                ("definitely_true", "same_copied_reference")
            }
            (Some(aa), Some(bb))
                if aa
                    .provenance
                    .as_deref()
                    .is_some_and(|p| p.starts_with("new:"))
                    && bb
                        .provenance
                        .as_deref()
                        .is_some_and(|p| p.starts_with("new:"))
                    && aa.provenance != bb.provenance =>
            {
                ("definitely_false", "distinct_allocations")
            }
            _ => ("unknown", "independent_parameters_or_maybe_null"),
        };
        self.observations.push(ClassIdentityObservation {
            kind: "object_reference_equals".into(),
            left: left.clone(),
            right: Some(right.clone()),
            left_provenance: a_token,
            right_provenance: b_token,
            result: result.into(),
            reason: reason.into(),
            span: span(self.path, node),
        });
        Ok(())
    }

    fn record_null_pattern(&mut self, node: Node<'_>) -> Result<(), Unsupported> {
        let expr = node
            .child_by_field_name("expression")
            .ok_or_else(|| unsupported(self.path, node, "null pattern receiver missing"))?;
        let pattern = node
            .child_by_field_name("pattern")
            .ok_or_else(|| unsupported(self.path, node, "null pattern missing"))?;
        if text(pattern, self.source).trim() != "null" {
            return Err(unsupported(
                self.path,
                pattern,
                "only constant 'is null' pattern has non-overloaded null semantics",
            ));
        }
        let (left, value) = self.identity_operand(expr)?;
        let (result, reason) = match value.as_ref() {
            None => ("definitely_true", "literal_null"),
            Some(h) if h.nullability == "null" => ("definitely_true", "handle_assigned_null"),
            Some(h) if h.nullability == "nonnull_at_new" => ("definitely_false", "handle_from_new"),
            Some(h) if h.nullability == "nonnull_by_guard" => {
                ("definitely_false", "handle_refined_nonnull_by_guard")
            }
            _ => ("unknown", "parameter_nullable_state_unresolved"),
        };
        self.observations.push(ClassIdentityObservation {
            kind: "is_null_pattern".into(),
            left,
            right: None,
            left_provenance: value.and_then(|h| h.provenance),
            right_provenance: None,
            result: result.into(),
            reason: reason.into(),
            span: span(self.path, node),
        });
        Ok(())
    }

    fn identity_expression(&mut self, node: Node<'_>) -> Result<(), Unsupported> {
        match node.kind() {
            "invocation_expression" => self.record_reference_equals(node),
            "is_pattern_expression" => self.record_null_pattern(node),
            "parenthesized_expression" => {
                let inner = named(node);
                if inner.len() != 1 {
                    return Err(unsupported(
                        self.path,
                        node,
                        "invalid grouped identity check",
                    ));
                }
                self.identity_expression(inner[0])
            }
            "binary_expression" => Err(unsupported(
                self.path,
                node,
                "C# ==/!= may dispatch user-defined operators; reference identity is not implied",
            )),
            _ => Err(unsupported(
                self.path,
                node,
                "boolean expression outside narrow identity/null analysis",
            )),
        }
    }

    pub(crate) fn parameters(&mut self, method: Node<'_>) -> Result<(), Unsupported> {
        let list = method
            .child_by_field_name("parameters")
            .ok_or_else(|| unsupported(self.path, method, "method parameters missing"))?;
        for param in named(list) {
            if param.kind() != "parameter" {
                return Err(unsupported(
                    self.path,
                    param,
                    "unsupported C# parameter shape",
                ));
            }
            let ty = param
                .child_by_field_name("type")
                .ok_or_else(|| unsupported(self.path, param, "parameter type missing"))?;
            let name = param
                .child_by_field_name("name")
                .ok_or_else(|| unsupported(self.path, param, "parameter name missing"))?;
            if named(param)
                .iter()
                .any(|n| matches!(n.kind(), "modifier" | "attribute_list"))
                || text(param, self.source).contains('=')
            {
                return Err(unsupported(
                    self.path,
                    param,
                    "ref/out/in, optional or attributed parameter not alias-modeled",
                ));
            }
            if let Some(class_name) =
                referenced_class(&self.owner, text(ty, self.source), self.known)
            {
                let key = text(name, self.source).to_owned();
                if self.slots.contains_key(&key) {
                    return Err(unsupported(
                        self.path,
                        param,
                        "duplicate reference parameter",
                    ));
                }
                let handle = Handle {
                    class_name,
                    provenance: Some(format!(
                        "parameter:{}:{}:{}",
                        self.path,
                        method.start_byte(),
                        key
                    )),
                    nullability: "maybe_null".into(),
                };
                self.slots.insert(key.clone(), handle.clone());
                self.event("parameter", &key, None, &handle, param);
            } else if !is_primitive(text(ty, self.source)) {
                return Err(unsupported(
                    self.path,
                    ty,
                    "unresolved parameter reference type requires semantic binding",
                ));
            }
        }
        Ok(())
    }

    pub(crate) fn local(&mut self, node: Node<'_>) -> Result<(), Unsupported> {
        if (0..node.child_count()).any(|i| {
            node.child(i)
                .is_some_and(|child| matches!(child.kind(), "using" | "await" | "modifier"))
        }) {
            return Err(unsupported(
                self.path,
                node,
                "using/await/modifier local declaration needs CLR lifetime/effect binding",
            ));
        }
        let declaration = named(node)
            .into_iter()
            .find(|n| n.kind() == "variable_declaration")
            .ok_or_else(|| {
                unsupported(
                    self.path,
                    node,
                    "local declaration missing variable_declaration",
                )
            })?;
        let ty = declaration
            .child_by_field_name("type")
            .ok_or_else(|| unsupported(self.path, declaration, "local type missing"))?;
        let is_bool = text(ty, self.source) == "bool";
        let class_name =
            if is_bool {
                None
            } else {
                Some(referenced_class(&self.owner, text(ty, self.source), self.known)
                .ok_or_else(|| unsupported(self.path, ty,
                    "only explicit exact class or identity-result bool locals are tracked"))?)
            };
        let declarators = named(declaration)
            .into_iter()
            .filter(|n| n.kind() == "variable_declarator")
            .collect::<Vec<_>>();
        if declarators.len() != 1 {
            return Err(unsupported(
                self.path,
                declaration,
                "multiple local declarators require evaluation-order analysis",
            ));
        }
        let variable = declarators[0];
        let name = variable
            .child_by_field_name("name")
            .ok_or_else(|| unsupported(self.path, variable, "local name missing"))?;
        let key = text(name, self.source).to_owned();
        if self.slots.contains_key(&key) {
            return Err(unsupported(
                self.path,
                variable,
                "shadowed or duplicate handle variable requires lexical binding",
            ));
        }
        let has_initializer =
            (0..variable.child_count()).any(|i| variable.child(i).is_some_and(|n| n.kind() == "="));
        if !has_initializer {
            return Err(unsupported(
                self.path,
                variable,
                "uninitialized local references are not tracked",
            ));
        }
        let expressions = named(variable)
            .into_iter()
            .filter(|n| n.id() != name.id())
            .collect::<Vec<_>>();
        if expressions.len() != 1 {
            return Err(unsupported(
                self.path,
                variable,
                "local initializer must have one expression",
            ));
        }
        if let Some(class_name) = class_name {
            let (handle, kind, from) = self.handle_expression(expressions[0], &class_name)?;
            self.slots.insert(key.clone(), handle.clone());
            self.event(kind, &key, from.as_deref(), &handle, node);
        } else {
            self.identity_expression(expressions[0])?;
        }
        Ok(())
    }

    pub(crate) fn assignment(&mut self, stmt: Node<'_>) -> Result<(), Unsupported> {
        let children = named(stmt);
        if children.len() != 1 || children[0].kind() != "assignment_expression" {
            return Err(unsupported(
                self.path,
                stmt,
                "only simple local handle assignments are tracked",
            ));
        }
        let assign = children[0];
        let left = assign
            .child_by_field_name("left")
            .ok_or_else(|| unsupported(self.path, assign, "assignment LHS missing"))?;
        let right = assign
            .child_by_field_name("right")
            .ok_or_else(|| unsupported(self.path, assign, "assignment RHS missing"))?;
        let is_plain =
            (0..assign.child_count()).any(|i| assign.child(i).is_some_and(|n| n.kind() == "="));
        if !is_plain || left.kind() != "identifier" {
            return Err(unsupported(
                self.path,
                assign,
                "compound/property/indexer assignments need reference side-effect binding",
            ));
        }
        let key = text(left, self.source).to_owned();
        let expected = self
            .slots
            .get(&key)
            .ok_or_else(|| {
                unsupported(
                    self.path,
                    left,
                    "assignment must target a declared class handle",
                )
            })?
            .class_name
            .clone();
        let (handle, kind, from) = self.handle_expression(right, &expected)?;
        self.slots.insert(key.clone(), handle.clone());
        self.event(kind, &key, from.as_deref(), &handle, assign);
        Ok(())
    }

    pub(crate) fn returned(
        &mut self,
        node: Node<'_>,
        expected: Option<&str>,
        returns_bool: bool,
    ) -> Result<(), Unsupported> {
        let expressions = named(node);
        if returns_bool {
            if let [value] = expressions.as_slice() {
                return self.identity_expression(*value);
            }
            return Err(unsupported(
                self.path,
                node,
                "bool return must be a direct identity/null observation",
            ));
        }
        match (expected, expressions.as_slice()) {
            (None, []) => Ok(()),
            (Some(expected), [value]) => {
                let (handle, kind, from) = self.handle_expression(*value, expected)?;
                if kind == "new" {
                    self.event("new", "<return-expression>", None, &handle, *value);
                }
                self.event("return_escape", "<return>", from.as_deref(), &handle, node);
                Ok(())
            }
            _ => Err(unsupported(
                self.path,
                node,
                "only void return or a direct class handle return is tracked",
            )),
        }
    }

    fn method(
        mut self,
        node: Node<'_>,
    ) -> Result<ClassAliasMethod, (Unsupported, Vec<ClassAliasEvent>)> {
        let method_name = node
            .child_by_field_name("name")
            .map(|n| text(n, self.source).to_owned())
            .unwrap_or_else(|| "<unknown>".into());
        let error = |e: Unsupported, events: Vec<ClassAliasEvent>| (e, events);
        if let Err(e) = self.parameters(node) {
            return Err(error(e, self.events));
        }
        let returns_bool = node
            .child_by_field_name("returns")
            .is_some_and(|n| text(n, self.source) == "bool");
        let returns = match node.child_by_field_name("returns") {
            Some(ty) if matches!(text(ty, self.source), "void" | "bool") => None,
            Some(ty) => match referenced_class(&self.owner, text(ty, self.source), self.known) {
                Some(class) => Some(class),
                None => {
                    return Err(error(
                        unsupported(
                            self.path,
                            ty,
                            "non-void return type is outside class handle slice",
                        ),
                        self.events,
                    ));
                }
            },
            None => {
                return Err(error(
                    unsupported(self.path, node, "method return type is missing"),
                    self.events,
                ));
            }
        };
        let Some(body) = node.child_by_field_name("body") else {
            return Err(error(
                unsupported(
                    self.path,
                    node,
                    "expression-bodied, abstract and extern methods not tracked",
                ),
                self.events,
            ));
        };
        if body.kind() != "block" {
            return Err(error(
                unsupported(
                    self.path,
                    body,
                    "only straight-line block method bodies are tracked",
                ),
                self.events,
            ));
        }
        let mut terminated = false;
        for statement in named(body) {
            if statement.kind() == "comment" {
                continue;
            }
            if terminated {
                return Err(error(
                    unsupported(
                        self.path,
                        statement,
                        "unreachable code after return needs C# compiler flow analysis",
                    ),
                    self.events,
                ));
            }
            let result = match statement.kind() {
                "comment" => Ok(()),
                "local_declaration_statement" => self.local(statement),
                "expression_statement" => self.assignment(statement),
                "return_statement" => self.returned(statement, returns.as_deref(), returns_bool),
                _ => Err(unsupported(
                    self.path,
                    statement,
                    format!(
                        "control flow/effects {} need dataflow merge and side-effect binding",
                        statement.kind()
                    ),
                )),
            };
            if let Err(e) = result {
                return Err(error(e, self.events));
            }
            if statement.kind() == "return_statement" {
                terminated = true;
            }
        }
        if (returns.is_some() || returns_bool) && !terminated {
            return Err(error(
                unsupported(
                    self.path,
                    body,
                    "non-void class handle method requires an explicit return",
                ),
                self.events,
            ));
        }
        Ok(ClassAliasMethod {
            file: self.path.into(),
            owner: self.owner,
            name: method_name,
            span: span(self.path, node),
            events: self.events,
            observations: self.observations,
            straight_line_complete: true,
        })
    }
}

fn is_primitive(ty: &str) -> bool {
    matches!(
        ty,
        "bool"
            | "byte"
            | "sbyte"
            | "char"
            | "short"
            | "ushort"
            | "int"
            | "uint"
            | "long"
            | "ulong"
            | "nint"
            | "nuint"
            | "float"
            | "double"
            | "decimal"
    )
}

fn scan_methods(
    path: &str,
    source: &str,
    root: Node<'_>,
    namespace: &str,
    graph: &ClassGraphReport,
    report: &mut ClassAliasReport,
) {
    let mut current = namespace.to_owned();
    for node in named(root) {
        match node.kind() {
            "file_scoped_namespace_declaration" => {
                if let Some(n) = node.child_by_field_name("name") {
                    current = text(n, source).into();
                }
            }
            "namespace_declaration" => {
                if let (Some(n), Some(body)) = (
                    node.child_by_field_name("name"),
                    node.child_by_field_name("body"),
                ) {
                    let next = if current.is_empty() {
                        text(n, source).to_owned()
                    } else {
                        format!("{}.{}", current, text(n, source))
                    };
                    scan_methods(path, source, body, &next, graph, report);
                }
            }
            "class_declaration" => {
                let Some(name) = node.child_by_field_name("name") else {
                    report
                        .blockers
                        .push(unsupported(path, node, "class name missing"));
                    continue;
                };
                let full = if current.is_empty() {
                    text(name, source).to_owned()
                } else {
                    format!("{}.{}", current, text(name, source))
                };
                let known = graph
                    .classes
                    .iter()
                    .filter(|c| c.reference_identity_required)
                    .map(|c| c.qualified_name.clone())
                    .collect::<BTreeSet<_>>();
                let Some(body) = node.child_by_field_name("body") else {
                    report
                        .blockers
                        .push(unsupported(path, node, "class body missing"));
                    continue;
                };
                for member in named(body) {
                    if member.kind() != "method_declaration" {
                        continue;
                    }
                    let modifiers = named(member)
                        .into_iter()
                        .filter(|n| n.kind() == "modifier")
                        .map(|n| text(n, source))
                        .collect::<BTreeSet<_>>();
                    if modifiers.iter().any(|m| {
                        matches!(
                            *m,
                            "async"
                                | "virtual"
                                | "override"
                                | "abstract"
                                | "extern"
                                | "unsafe"
                                | "partial"
                                | "new"
                        )
                    }) || named(member)
                        .iter()
                        .any(|n| matches!(n.kind(), "type_parameter_list" | "attribute_list"))
                    {
                        report.blockers.push(unsupported(
                            path,
                            member,
                            "generic/async/virtual/unsafe/attributed method requires CLR binding",
                        ));
                        continue;
                    }
                    let walk = MethodWalk {
                        path,
                        source,
                        owner: full.clone(),
                        known: &known,
                        slots: BTreeMap::new(),
                        events: Vec::new(),
                        observations: Vec::new(),
                    };
                    match walk.method(member) {
                        Ok(method) => report.methods.push(method),
                        Err((error, _partial)) => report.blockers.push(error),
                    }
                }
            }
            _ => {}
        }
    }
}

#[must_use]
pub fn analyze_reference_aliases(root: &str, sources: &[CsharpSourceUnit]) -> ClassAliasReport {
    let graph = analyze_reference_workspace_sources(root, sources);
    let mut report = ClassAliasReport {
        schema: CLASS_ALIAS_SCHEMA,
        root: root.into(),
        methods: Vec::new(),
        blockers: graph.blockers.clone(),
        syntax_analyzed: graph.syntax_analyzed,
        analysis_complete: false,
        native_ready: false,
        verified_against_original: false,
        native_compiler_checked: false,
    };
    if !graph.syntax_analyzed || !graph.blockers.is_empty() {
        return report;
    }
    let mut ordered = sources.iter().collect::<Vec<_>>();
    ordered.sort_by(|a, b| a.path.cmp(&b.path));
    for unit in ordered {
        let mut parser = Parser::new();
        if parser
            .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
            .is_err()
        {
            report.blockers.push(Unsupported {
                span: SourceSpan {
                    file: unit.path.clone(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                construct: "parser".into(),
                reason: "C# parser unavailable for alias analysis".into(),
            });
            continue;
        }
        let Some(tree) = parser.parse(&unit.content, None) else {
            report.blockers.push(Unsupported {
                span: SourceSpan {
                    file: unit.path.clone(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                construct: "parser".into(),
                reason: "C# parse failed for alias analysis".into(),
            });
            continue;
        };
        let root = tree.root_node();
        if root.has_error() {
            report
                .blockers
                .push(unsupported(&unit.path, root, "malformed alias source"));
            continue;
        }
        let mut stack = vec![root];
        let mut contains_using = false;
        while let Some(node) = stack.pop() {
            if node.kind() == "using_directive" {
                contains_using = true;
                break;
            }
            stack.extend(named(node));
        }
        if contains_using {
            report.blockers.push(unsupported(
                &unit.path,
                root,
                "using directives require exact import/alias binding before class alias flow",
            ));
            continue;
        }
        if graph
            .edges
            .iter()
            .any(|edge| edge.source_file == unit.path && edge.site_kind == "base")
        {
            report.blockers.push(unsupported(
                &unit.path,
                root,
                "class inheritance requires dispatch and subtype identity binding",
            ));
            continue;
        }
        scan_methods(&unit.path, &unit.content, root, "", &graph, &mut report);
    }
    report.analysis_complete =
        report.syntax_analyzed && !report.methods.is_empty() && report.blockers.is_empty();
    report
}

#[must_use]
pub fn analyze_reference_identity(root: &str, sources: &[CsharpSourceUnit]) -> ClassIdentityReport {
    let alias = analyze_reference_aliases(root, sources);
    let mut report = ClassIdentityReport {
        schema: CLASS_IDENTITY_SCHEMA,
        root: root.into(),
        methods: alias
            .methods
            .into_iter()
            .map(|m| ClassIdentityMethod {
                file: m.file,
                owner: m.owner,
                name: m.name,
                span: m.span,
                observations: m.observations,
            })
            .collect(),
        blockers: alias.blockers,
        syntax_analyzed: alias.syntax_analyzed,
        analysis_complete: false,
        native_ready: false,
        verified_against_original: false,
        native_compiler_checked: false,
    };
    report.analysis_complete =
        alias.analysis_complete && report.methods.iter().any(|m| !m.observations.is_empty());
    report
}
