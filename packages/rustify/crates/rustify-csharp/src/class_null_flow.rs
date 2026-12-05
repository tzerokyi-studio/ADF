use crate::class_alias::{Handle, MethodWalk};
use crate::{
    CsharpSourceUnit, analyze_reference_workspace_sources, named, span, text, unsupported,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::{Node, Parser};

pub const CLASS_NULL_FLOW_SCHEMA: &str = "rustify/csharp-null-flow@1";
const MAX_BRANCH_DEPTH: usize = 8;
const MAX_STATEMENTS: usize = 512;

#[derive(Debug, Clone, Serialize)]
pub struct ClassNullFlowEvent {
    pub kind: String,
    pub branch: String,
    pub slot: String,
    pub nullability: String,
    pub provenance: Option<String>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassNullFlowMethod {
    pub file: String,
    pub owner: String,
    pub name: String,
    pub span: SourceSpan,
    pub events: Vec<ClassNullFlowEvent>,
    pub observations: Vec<crate::ClassIdentityObservation>,
    pub every_reachable_path_returns: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassNullFlowReport {
    pub schema: &'static str,
    pub root: String,
    pub methods: Vec<ClassNullFlowMethod>,
    pub blockers: Vec<Unsupported>,
    pub syntax_analyzed: bool,
    pub analysis_complete: bool,
    pub native_ready: bool,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

#[derive(Clone)]
struct Guard {
    slot: String,
    true_is_null: bool,
}

#[derive(Clone)]
struct FlowWalk<'a> {
    core: MethodWalk<'a>,
    events: Vec<ClassNullFlowEvent>,
    branch: String,
    steps: usize,
}

fn is_nonnull(state: &str) -> bool {
    matches!(state, "nonnull_at_new" | "nonnull_by_guard")
}

fn merge_handles(a: &Handle, b: &Handle) -> Handle {
    let nullability = if a.nullability == "null" && b.nullability == "null" {
        "null"
    } else if is_nonnull(&a.nullability) && is_nonnull(&b.nullability) {
        if a.nullability == "nonnull_at_new" && b.nullability == "nonnull_at_new" {
            "nonnull_at_new"
        } else {
            "nonnull_by_guard"
        }
    } else {
        "maybe_null"
    };
    Handle {
        class_name: a.class_name.clone(),
        provenance: if a.provenance == b.provenance {
            a.provenance.clone()
        } else {
            None
        },
        nullability: nullability.into(),
    }
}

impl FlowWalk<'_> {
    fn event(&mut self, kind: &str, slot: &str, node: Node<'_>) {
        if let Some(handle) = self.core.slots.get(slot) {
            self.events.push(ClassNullFlowEvent {
                kind: kind.into(),
                branch: self.branch.clone(),
                slot: slot.into(),
                nullability: handle.nullability.clone(),
                provenance: handle.provenance.clone(),
                span: span(self.core.path, node),
            });
        }
    }

    fn guard(&self, node: Node<'_>, inverted: bool) -> Result<Guard, Unsupported> {
        if node.kind() == "parenthesized_expression" {
            let inner = named(node);
            if inner.len() == 1 {
                return self.guard(inner[0], inverted);
            }
        }
        if node.kind() == "prefix_unary_expression"
            && text(node, self.core.source).trim_start().starts_with('!')
        {
            let inner = named(node);
            if inner.len() == 1 {
                return self.guard(inner[0], !inverted);
            }
        }
        if node.kind() != "is_pattern_expression" {
            return Err(unsupported(
                self.core.path,
                node,
                "if condition requires exact local 'is null' or 'is not null'; ==/!= blocked",
            ));
        }
        let target = node
            .child_by_field_name("expression")
            .ok_or_else(|| unsupported(self.core.path, node, "null guard receiver missing"))?;
        if target.kind() != "identifier" {
            return Err(unsupported(
                self.core.path,
                target,
                "null guard must be a plain local or parameter, not a field/property",
            ));
        }
        let slot = text(target, self.core.source);
        if !self.core.slots.contains_key(slot) {
            return Err(unsupported(
                self.core.path,
                target,
                "null guard receiver is not a known class handle",
            ));
        }
        let pattern = node
            .child_by_field_name("pattern")
            .ok_or_else(|| unsupported(self.core.path, node, "null guard pattern missing"))?;
        let raw = text(pattern, self.core.source).trim();
        let true_is_null = match raw {
            "null" => true,
            "not null" => false,
            _ => {
                return Err(unsupported(
                    self.core.path,
                    pattern,
                    "only constant null or negated-null pattern can refine class handles",
                ));
            }
        };
        Ok(Guard {
            slot: slot.into(),
            true_is_null: true_is_null != inverted,
        })
    }

    fn refine(&mut self, guard: &Guard, branch_true: bool, node: Node<'_>) {
        let target_null = guard.true_is_null == branch_true;
        let origin = self
            .core
            .slots
            .get(&guard.slot)
            .and_then(|h| h.provenance.clone());
        let mut changed = Vec::new();
        for (key, handle) in &mut self.core.slots {
            if key == &guard.slot || (origin.is_some() && handle.provenance == origin) {
                handle.nullability = if target_null {
                    "null".into()
                } else if handle.nullability == "nonnull_at_new" {
                    "nonnull_at_new".into()
                } else {
                    "nonnull_by_guard".into()
                };
                changed.push(key.clone());
            }
        }
        for slot in changed {
            self.event(
                if branch_true {
                    "guard_true"
                } else {
                    "guard_false"
                },
                &slot,
                node,
            );
        }
    }

    fn possible(&self, guard: &Guard) -> (bool, bool) {
        let handle = &self.core.slots[&guard.slot];
        match handle.nullability.as_str() {
            "null" => (guard.true_is_null, !guard.true_is_null),
            value if is_nonnull(value) => (!guard.true_is_null, guard.true_is_null),
            _ => (true, true),
        }
    }

    fn if_statement(
        &mut self,
        statement: Node<'_>,
        expected: Option<&str>,
        returns_bool: bool,
        depth: usize,
    ) -> Result<bool, Unsupported> {
        if depth >= MAX_BRANCH_DEPTH {
            return Err(unsupported(
                self.core.path,
                statement,
                "nested null branches exceed depth budget",
            ));
        }
        let condition = statement
            .child_by_field_name("condition")
            .ok_or_else(|| unsupported(self.core.path, statement, "if condition missing"))?;
        let guard = self.guard(condition, false)?;
        let consequence = statement
            .child_by_field_name("consequence")
            .ok_or_else(|| unsupported(self.core.path, statement, "if body missing"))?;
        let alternative = statement.child_by_field_name("alternative");
        if consequence.kind() != "block" || alternative.is_some_and(|n| n.kind() != "block") {
            return Err(unsupported(
                self.core.path,
                statement,
                "null flow requires braces around both present if/else arms",
            ));
        }
        let (then_possible, else_possible) = self.possible(&guard);
        let base_events = self.events.len();
        let base_obs = self.core.observations.len();
        let outer_slots = self.core.slots.keys().cloned().collect::<BTreeSet<_>>();

        let mut then_walk = self.clone();
        then_walk.branch = format!("{}/then@{}", self.branch, statement.start_byte());
        then_walk.refine(&guard, true, condition);
        let then_return = then_walk.block(consequence, expected, returns_bool, depth + 1)?;

        let mut else_walk = self.clone();
        else_walk.branch = format!("{}/else@{}", self.branch, statement.start_byte());
        else_walk.refine(&guard, false, condition);
        let else_return = if let Some(block) = alternative {
            else_walk.block(block, expected, returns_bool, depth + 1)?
        } else {
            false
        };

        if then_possible {
            self.events
                .extend_from_slice(&then_walk.events[base_events..]);
            self.core
                .observations
                .extend_from_slice(&then_walk.core.observations[base_obs..]);
        }
        if else_possible {
            self.events
                .extend_from_slice(&else_walk.events[base_events..]);
            self.core
                .observations
                .extend_from_slice(&else_walk.core.observations[base_obs..]);
        }
        self.steps +=
            then_walk.steps.saturating_sub(self.steps) + else_walk.steps.saturating_sub(self.steps);
        if self.steps > MAX_STATEMENTS {
            return Err(unsupported(
                self.core.path,
                statement,
                "null flow statement budget exceeded",
            ));
        }

        let then_survives = then_possible && !then_return;
        let else_survives = else_possible && !else_return;
        if !then_survives && !else_survives {
            return Ok(true);
        }
        let before = self.core.slots.clone();
        for key in outer_slots {
            let new = match (then_survives, else_survives) {
                (true, true) => {
                    let a = &then_walk.core.slots[&key];
                    let b = &else_walk.core.slots[&key];
                    merge_handles(a, b)
                }
                (true, false) => then_walk.core.slots[&key].clone(),
                (false, true) => else_walk.core.slots[&key].clone(),
                (false, false) => unreachable!("both branches terminated"),
            };
            self.core.slots.insert(key.clone(), new);
            let arm_refined = (then_survives
                && (then_walk.core.slots[&key].nullability != before[&key].nullability
                    || then_walk.core.slots[&key].provenance != before[&key].provenance))
                || (else_survives
                    && (else_walk.core.slots[&key].nullability != before[&key].nullability
                        || else_walk.core.slots[&key].provenance != before[&key].provenance));
            if self.core.slots[&key].nullability != before[&key].nullability
                || self.core.slots[&key].provenance != before[&key].provenance
                || arm_refined
            {
                self.event("join", &key, statement);
            }
        }
        Ok(false)
    }

    fn block(
        &mut self,
        block: Node<'_>,
        expected: Option<&str>,
        returns_bool: bool,
        depth: usize,
    ) -> Result<bool, Unsupported> {
        if block.kind() != "block" {
            return Err(unsupported(
                self.core.path,
                block,
                "only explicit block bodies have supported reference scope",
            ));
        }
        let mut terminated = false;
        for statement in named(block) {
            if statement.kind() == "comment" {
                continue;
            }
            self.steps += 1;
            if self.steps > MAX_STATEMENTS {
                return Err(unsupported(
                    self.core.path,
                    statement,
                    "reference flow exceeds statement budget",
                ));
            }
            if terminated {
                return Err(unsupported(
                    self.core.path,
                    statement,
                    "unreachable statement requires CLR flow analysis",
                ));
            }
            match statement.kind() {
                "local_declaration_statement" => {
                    let was = self.core.events.len();
                    self.core.local(statement)?;
                    if self.core.events.len() > was {
                        let slot = self
                            .core
                            .events
                            .last()
                            .map(|ev| ev.slot.clone())
                            .unwrap_or_default();
                        self.event("local", &slot, statement);
                    }
                }
                "expression_statement" => {
                    let was = self.core.events.len();
                    self.core.assignment(statement)?;
                    if self.core.events.len() > was {
                        let slot = self
                            .core
                            .events
                            .last()
                            .map(|ev| ev.slot.clone())
                            .unwrap_or_default();
                        self.event("assignment", &slot, statement);
                    }
                }
                "if_statement" => {
                    terminated = self.if_statement(statement, expected, returns_bool, depth)?;
                }
                "return_statement" => {
                    let direct_bool = returns_bool
                        && named(statement).len() == 1
                        && named(statement)[0].kind() == "boolean_literal";
                    if !direct_bool {
                        self.core.returned(statement, expected, returns_bool)?;
                    }
                    terminated = true;
                }
                kind => {
                    return Err(unsupported(
                        self.core.path,
                        statement,
                        format!(
                            "unsupported C# {kind} in null control flow; no loop/exception merge"
                        ),
                    ));
                }
            }
        }
        Ok(terminated)
    }

    fn method(mut self, node: Node<'_>) -> Result<ClassNullFlowMethod, Unsupported> {
        self.core.parameters(node)?;
        let ty = node
            .child_by_field_name("returns")
            .ok_or_else(|| unsupported(self.core.path, node, "return type missing"))?;
        let declared = text(ty, self.core.source);
        let returns_bool = declared == "bool";
        let returns = if declared == "void" || returns_bool {
            None
        } else {
            let qualified =
                crate::class_alias::referenced_class(&self.core.owner, declared, self.core.known)
                    .ok_or_else(|| {
                    unsupported(
                        self.core.path,
                        ty,
                        "non-void return requires exact class type or bool",
                    )
                })?;
            Some(qualified)
        };
        let body = node.child_by_field_name("body").ok_or_else(|| {
            unsupported(
                self.core.path,
                node,
                "expression-body/abstract method cannot be null-flow modeled",
            )
        })?;
        let terminated = self.block(body, returns.as_deref(), returns_bool, 0)?;
        if (returns.is_some() || returns_bool) && !terminated {
            return Err(unsupported(
                self.core.path,
                body,
                "not every reachable path returns a value",
            ));
        }
        Ok(ClassNullFlowMethod {
            file: self.core.path.into(),
            owner: self.core.owner,
            name: node
                .child_by_field_name("name")
                .map(|n| text(n, self.core.source).to_owned())
                .unwrap_or_else(|| "<unknown>".into()),
            span: span(self.core.path, node),
            events: self.events,
            observations: self.core.observations,
            every_reachable_path_returns: terminated,
        })
    }
}

fn scan(
    path: &str,
    source: &str,
    root: Node<'_>,
    namespace: &str,
    known: &BTreeSet<String>,
    report: &mut ClassNullFlowReport,
) {
    let mut current = namespace.to_owned();
    for node in named(root) {
        match node.kind() {
            "file_scoped_namespace_declaration" => {
                if let Some(name) = node.child_by_field_name("name") {
                    current = text(name, source).into();
                }
            }
            "namespace_declaration" => {
                if let (Some(name), Some(body)) = (
                    node.child_by_field_name("name"),
                    node.child_by_field_name("body"),
                ) {
                    let next = if current.is_empty() {
                        text(name, source).to_owned()
                    } else {
                        format!("{}.{}", current, text(name, source))
                    };
                    scan(path, source, body, &next, known, report);
                } else {
                    report
                        .blockers
                        .push(unsupported(path, node, "namespace shape unresolved"));
                }
            }
            "class_declaration" => {
                let Some(name) = node.child_by_field_name("name") else {
                    report
                        .blockers
                        .push(unsupported(path, node, "class name missing"));
                    continue;
                };
                let owner = if current.is_empty() {
                    text(name, source).to_owned()
                } else {
                    format!("{}.{}", current, text(name, source))
                };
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
                            "generic/async/virtual/unsafe method needs CLR binding",
                        ));
                        continue;
                    }
                    let walk = FlowWalk {
                        core: MethodWalk {
                            path,
                            source,
                            owner: owner.clone(),
                            known,
                            slots: BTreeMap::new(),
                            events: Vec::new(),
                            observations: Vec::new(),
                        },
                        events: Vec::new(),
                        branch: "entry".into(),
                        steps: 0,
                    };
                    match walk.method(member) {
                        Ok(method) => report.methods.push(method),
                        Err(e) => report.blockers.push(e),
                    }
                }
            }
            _ => {}
        }
    }
}

#[must_use]
pub fn analyze_reference_null_flow(
    root: &str,
    sources: &[CsharpSourceUnit],
) -> ClassNullFlowReport {
    let graph = analyze_reference_workspace_sources(root, sources);
    let mut report = ClassNullFlowReport {
        schema: CLASS_NULL_FLOW_SCHEMA,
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
    let known = graph
        .classes
        .into_iter()
        .filter(|class| class.reference_identity_required)
        .map(|class| class.qualified_name)
        .collect::<BTreeSet<_>>();
    let mut ordered = sources.iter().collect::<Vec<_>>();
    ordered.sort_by(|a, b| a.path.cmp(&b.path));
    for source in ordered {
        let mut parser = Parser::new();
        if parser
            .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
            .is_err()
        {
            report.blockers.push(Unsupported {
                span: SourceSpan {
                    file: source.path.clone(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                construct: "parser".into(),
                reason: "C# grammar unavailable".into(),
            });
            continue;
        }
        let Some(tree) = parser.parse(&source.content, None) else {
            report.blockers.push(Unsupported {
                span: SourceSpan {
                    file: source.path.clone(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                construct: "parser".into(),
                reason: "C# parsing failed".into(),
            });
            continue;
        };
        let root = tree.root_node();
        if root.has_error() {
            report.syntax_analyzed = false;
            report.blockers.push(unsupported(
                &source.path,
                root,
                "C# class null-flow source has parse errors",
            ));
            continue;
        }
        let mut stack = vec![root];
        let mut has_using = false;
        while let Some(node) = stack.pop() {
            if node.kind() == "using_directive" {
                has_using = true;
                break;
            }
            stack.extend(named(node));
        }
        if has_using {
            report.blockers.push(unsupported(
                &source.path,
                root,
                "using/aliases need CLR symbol binding before null-flow analysis",
            ));
            continue;
        }
        if graph
            .edges
            .iter()
            .any(|e| e.source_file == source.path && e.site_kind == "base")
        {
            report.blockers.push(unsupported(
                &source.path,
                root,
                "inheritance needs subtype/dispatch binding",
            ));
            continue;
        }
        scan(&source.path, &source.content, root, "", &known, &mut report);
    }
    report.analysis_complete = report.syntax_analyzed
        && report.blockers.is_empty()
        && report.methods.iter().any(|m| {
            m.events
                .iter()
                .any(|e| e.kind == "guard_true" || e.kind == "guard_false")
        });
    report
}
