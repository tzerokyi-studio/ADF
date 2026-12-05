use crate::{CsharpSourceUnit, named, span, text, unsupported};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;
use std::collections::BTreeSet;
use tree_sitter::{Node, Parser};

pub const CLASS_EXCEPTION_EFFECTS_SCHEMA: &str = "rustify/csharp-class-exception-effects@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassExceptionEffectSite {
    pub member: String,
    pub construct: String,
    pub span: SourceSpan,
    pub unresolved_obligation: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassExceptionEffectsReport {
    pub schema: &'static str,
    pub root: String,
    pub source_files: usize,
    pub sites: Vec<ClassExceptionEffectSite>,
    pub blockers: Vec<Unsupported>,
    pub syntax_inventory_complete: bool,
    pub exception_semantics_resolved: bool,
    pub clr_parity_verified: bool,
    pub native_ready: bool,
}

fn obligation(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "throw_statement" | "throw_expression" => {
            "exception value/type, stack and source-ordered side effects unbound"
        }
        "try_statement" => "try/catch/finally abrupt-completion edges and catch binding unbound",
        "catch_clause" => "CLR subtype matching, filter order and catch variable binding unbound",
        "finally_clause" => "finally execution on return/throw and replacement exception unbound",
        "using_statement" | "using_declaration" => {
            "IDisposable disposal order, suppression and exception precedence unbound"
        }
        "lock_statement" => "Monitor.Enter/Exit lock ownership and exceptional release unbound",
        "await_expression" => "async continuation, task fault and synchronization order unbound",
        "invocation_expression" => {
            "callee/receiver/arguments may throw; binding and evaluation order unbound"
        }
        "object_creation_expression" => {
            "allocation, field initialization and throwing constructor unbound"
        }
        "conditional_access_expression" => {
            "null-propagation and receiver/argument evaluation order unbound"
        }
        _ => return None,
    })
}

fn scan(
    node: Node<'_>,
    path: &str,
    source: &str,
    owner: &str,
    out: &mut Vec<ClassExceptionEffectSite>,
) {
    let local_owner = match node.kind() {
        "method_declaration" | "constructor_declaration" | "accessor_declaration" => {
            let name = node.child_by_field_name("name").map_or_else(
                || node.kind().to_owned(),
                |name| text(name, source).to_owned(),
            );
            format!("{owner}::{name}")
        }
        _ => owner.to_owned(),
    };
    if let Some(reason) = obligation(node.kind()) {
        out.push(ClassExceptionEffectSite {
            member: local_owner.clone(),
            construct: node.kind().into(),
            span: span(path, node),
            unresolved_obligation: reason.into(),
        });
    }
    for child in named(node) {
        scan(child, path, source, &local_owner, out);
    }
}

#[must_use]
pub fn catalogue_class_exception_effects(
    root: &str,
    sources: &[CsharpSourceUnit],
) -> ClassExceptionEffectsReport {
    let mut report = ClassExceptionEffectsReport {
        schema: CLASS_EXCEPTION_EFFECTS_SCHEMA,
        root: root.into(),
        source_files: sources.len(),
        sites: Vec::new(),
        blockers: Vec::new(),
        syntax_inventory_complete: false,
        exception_semantics_resolved: false,
        clr_parity_verified: false,
        native_ready: false,
    };
    let mut seen = BTreeSet::new();
    if sources.is_empty() || sources.len() > 256 {
        report.blockers.push(Unsupported {
            span: SourceSpan {
                file: root.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "exception_source_inventory".into(),
            reason: "expected 1..=256 bounded C# source files".into(),
        });
        return report;
    }
    for unit in sources {
        if !seen.insert(unit.path.as_str()) || unit.content.len() > 1024 * 1024 {
            report.blockers.push(Unsupported {
                span: SourceSpan {
                    file: unit.path.clone(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                construct: "exception_source_inventory".into(),
                reason: "duplicate source path or file larger than 1 MiB".into(),
            });
            continue;
        }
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
                reason: "C# grammar unavailable".into(),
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
                reason: "C# parser failed".into(),
            });
            continue;
        };
        if tree.root_node().has_error() {
            report.blockers.push(unsupported(
                &unit.path,
                tree.root_node(),
                "C# parse error; exceptional effects unknown",
            ));
            continue;
        }
        scan(
            tree.root_node(),
            &unit.path,
            &unit.content,
            "",
            &mut report.sites,
        );
    }
    report.sites.sort_by(|a, b| {
        (&a.span.file, a.span.start, &a.construct).cmp(&(&b.span.file, b.span.start, &b.construct))
    });
    report.syntax_inventory_complete = report.blockers.is_empty();
    report
}
