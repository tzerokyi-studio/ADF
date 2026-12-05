
use crate::module_graph::{GraphEdgeKind, MODULE_GRAPH_SCHEMA, ModuleGraph};
use rustify_core::ir::SymbolId;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const MODULE_SEMANTICS_SCHEMA: &str = "rustify/module-semantics@1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FunctionBindingKind {
    NamedImport,
    NamespaceMember,
    NamedReexport,
    StarReexport,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FunctionBindingProof {
    pub source: String,
    pub specifier: String,
    pub target_module: String,
    pub imported: String,
    pub local: String,
    pub target_symbol: SymbolId,
    pub kind: FunctionBindingKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleSemanticsPlan {
    pub schema: String,
    pub instantiated_modules: Vec<String>,
    pub candidate_evaluation_order: Vec<String>,
    #[serde(default)]
    pub selected_entrypoint: Option<String>,
    #[serde(default)]
    pub entrypoint_reachable_order: Vec<String>,
    pub function_bindings: Vec<FunctionBindingProof>,
    pub mutable_live_bindings_supported: bool,
    pub runtime_entrypoint_verified: bool,
}

fn error_if_invalid_graph(graph: &ModuleGraph) -> Result<BTreeSet<String>, String> {
    if graph.schema != MODULE_GRAPH_SCHEMA || !graph.blockers.is_empty() {
        return Err("module graph has invalid schema or unresolved source blockers".into());
    }
    if graph.modules.is_empty() {
        return Err("module graph contains no units".into());
    }
    let mut paths = BTreeSet::new();
    for module in &graph.modules {
        if !module.pure_declaration_evaluation {
            return Err(format!(
                "module {:?} may evaluate state at initialization",
                module.path
            ));
        }
        if !paths.insert(module.path.clone()) {
            return Err(format!("duplicate module path {:?}", module.path));
        }
    }
    for edge in &graph.edges {
        if !paths.contains(&edge.source) || edge.external {
            return Err(format!(
                "import from {:?} is not a known internal module",
                edge.source
            ));
        }
        let Some(target) = &edge.resolved else {
            return Err(format!(
                "unresolved dependency {:?} from {:?}",
                edge.specifier, edge.source
            ));
        };
        if !paths.contains(target) {
            return Err(format!(
                "module dependency target {target:?} not inventoried"
            ));
        }
    }
    Ok(paths)
}

pub(crate) fn dependency_first_order(
    graph: &ModuleGraph,
    paths: &BTreeSet<String>,
    root_filter: Option<&str>,
) -> Result<Vec<String>, String> {
    let mut links: BTreeMap<&str, Vec<(&str, u32)>> = paths
        .iter()
        .map(|path| (path.as_str(), Vec::new()))
        .collect();
    for edge in &graph.edges {
        let target = edge.resolved.as_deref().ok_or("unresolved module edge")?;
        links
            .entry(edge.source.as_str())
            .or_default()
            .push((target, edge.source_offset));
    }
    let links = links
        .into_iter()
        .map(|(source, mut deps)| {
            deps.sort_by(|left, right| (left.1, left.0).cmp(&(right.1, right.0)));
            (
                source,
                deps.into_iter()
                    .map(|(target, _)| target)
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut states = BTreeMap::<&str, u8>::new();
    let mut ordered = Vec::with_capacity(paths.len());
    let roots = match root_filter {
        Some(root) => {
            if !paths.contains(root) {
                return Err(format!(
                    "explicit entrypoint {root:?} not present in source inventory"
                ));
            }
            vec![root]
        }
        None => paths.iter().map(String::as_str).collect::<Vec<_>>(),
    };
    for root in roots {
        if states.get(root) == Some(&2) {
            continue;
        }
        let mut stack = vec![(root, 0_usize)];
        while let Some((node, next_index)) = stack.last_mut() {
            if !states.contains_key(*node) {
                states.insert(*node, 1);
            }
            let deps = links
                .get(*node)
                .ok_or("unaccounted module during evaluation order")?;
            if *next_index < deps.len() {
                let child = deps[*next_index];
                *next_index += 1;
                match states.get(child) {
                    Some(1) => {
                        return Err(format!(
                            "cyclic module evaluation dependency from {node:?} to {child:?}"
                        ));
                    }
                    Some(2) => {}
                    _ => stack.push((child, 0)),
                }
            } else {
                states.insert(*node, 2);
                ordered.push((*node).to_owned());
                stack.pop();
            }
        }
    }
    if root_filter.is_none() && ordered.len() != paths.len() {
        return Err("evaluation order omits source modules".into());
    }
    Ok(ordered)
}

pub fn plan_static_module_semantics(
    graph: &ModuleGraph,
    resolved_exports: &BTreeMap<String, BTreeMap<String, SymbolId>>,
) -> Result<ModuleSemanticsPlan, String> {
    plan_static_module_semantics_for_entrypoint(graph, resolved_exports, None)
}

pub fn plan_static_module_semantics_for_entrypoint(
    graph: &ModuleGraph,
    resolved_exports: &BTreeMap<String, BTreeMap<String, SymbolId>>,
    selected_entrypoint: Option<&str>,
) -> Result<ModuleSemanticsPlan, String> {
    let paths = error_if_invalid_graph(graph)?;
    let order = dependency_first_order(graph, &paths, None)?;
    let entrypoint_reachable_order = if let Some(entrypoint) = selected_entrypoint {
        dependency_first_order(graph, &paths, Some(entrypoint))?
    } else {
        Vec::new()
    };
    let mut proofs = Vec::new();
    for edge in &graph.edges {
        let target = edge.resolved.as_ref().ok_or("unresolved module")?;
        let available = resolved_exports
            .get(target)
            .ok_or_else(|| format!("no verified function exports for module {target:?}"))?;
        let mut prove =
            |imported: &str, local: &str, kind: FunctionBindingKind| -> Result<(), String> {
                let symbol = available.get(imported).ok_or_else(|| {
                    format!(
                        "module {:?} has no statically exported function {imported:?}",
                        target
                    )
                })?;
                proofs.push(FunctionBindingProof {
                    source: edge.source.clone(),
                    specifier: edge.specifier.clone(),
                    target_module: target.clone(),
                    imported: imported.to_owned(),
                    local: local.to_owned(),
                    target_symbol: symbol.clone(),
                    kind,
                });
                Ok(())
            };
        match edge.kind {
            GraphEdgeKind::Import => {
                if edge.named_imports.is_empty() && edge.namespace_imports.is_empty() {
                    return Err(format!(
                        "side-effect import from {:?} cannot be erased",
                        edge.specifier
                    ));
                }
                for item in &edge.named_imports {
                    prove(
                        &item.imported,
                        &item.local,
                        FunctionBindingKind::NamedImport,
                    )?;
                }
                for ns in &edge.namespace_imports {
                    if available.is_empty() {
                        return Err(format!("namespace {ns:?} has no declared typed functions"));
                    }
                    for exported in available.keys() {
                        prove(
                            exported,
                            &format!("{ns}.{exported}"),
                            FunctionBindingKind::NamespaceMember,
                        )?;
                    }
                }
            }
            GraphEdgeKind::NamedReexport => {
                for item in &edge.named_reexports {
                    prove(
                        &item.imported,
                        &item.exported,
                        FunctionBindingKind::NamedReexport,
                    )?;
                    let declared = resolved_exports
                        .get(&edge.source)
                        .and_then(|exports| exports.get(&item.exported));
                    if declared != available.get(&item.imported) {
                        return Err(format!(
                            "reexport {:?} does not retain original symbol identity",
                            item.exported
                        ));
                    }
                }
            }
            GraphEdgeKind::StarReexport => {
                if available.is_empty() {
                    return Err(format!(
                        "star reexport {:?} has no typed function targets",
                        edge.specifier
                    ));
                }
                for (exported, symbol) in available {
                    if exported == "default" {
                        continue;
                    }
                    prove(exported, exported, FunctionBindingKind::StarReexport)?;
                    let declared = resolved_exports
                        .get(&edge.source)
                        .and_then(|exports| exports.get(exported));
                    if declared != Some(symbol) {
                        return Err(format!(
                            "star export {exported:?} lost target function identity"
                        ));
                    }
                }
            }
        }
    }
    proofs.sort_by(|a, b| {
        (&a.source, &a.specifier, &a.local, &a.imported).cmp(&(
            &b.source,
            &b.specifier,
            &b.local,
            &b.imported,
        ))
    });
    Ok(ModuleSemanticsPlan {
        schema: MODULE_SEMANTICS_SCHEMA.into(),
        instantiated_modules: paths.into_iter().collect(),
        candidate_evaluation_order: order,
        selected_entrypoint: selected_entrypoint.map(str::to_owned),
        entrypoint_reachable_order,
        function_bindings: proofs,
        mutable_live_bindings_supported: false,
        runtime_entrypoint_verified: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module_graph::{ModuleSource, inspect_module_graph};

    fn exports(pairs: &[(&str, &[(&str, &str)])]) -> BTreeMap<String, BTreeMap<String, SymbolId>> {
        pairs
            .iter()
            .map(|(file, names)| {
                (
                    (*file).to_owned(),
                    names
                        .iter()
                        .map(|(name, id)| ((*name).to_owned(), SymbolId((*id).to_owned())))
                        .collect(),
                )
            })
            .collect()
    }

    #[test]
    fn source_order_is_respected_even_for_same_line_imports() {
        let graph = inspect_module_graph(&[
            ModuleSource {
                path: "a.ts",
                content: "import {second} from './z'; import {first} from './b'; export function run(): number {return first()+second();}",
            },
            ModuleSource {
                path: "b.ts",
                content: "export function first(): number {return 1;}",
            },
            ModuleSource {
                path: "z.ts",
                content: "export function second(): number {return 2;}",
            },
        ]);
        let exported = exports(&[
            ("a.ts", &[("run", "a.ts::run::function")]),
            ("b.ts", &[("first", "b.ts::first::function")]),
            ("z.ts", &[("second", "z.ts::second::function")]),
        ]);
        let plan = plan_static_module_semantics(&graph, &exported).unwrap();
        assert_eq!(
            plan.candidate_evaluation_order,
            vec!["z.ts", "b.ts", "a.ts"]
        );
        assert_eq!(plan.function_bindings.len(), 2);
        assert!(!plan.mutable_live_bindings_supported);
        assert!(!plan.runtime_entrypoint_verified);
    }

    #[test]
    fn explicit_entrypoint_restricts_reachable_modules_but_not_full_inventory() {
        let graph = inspect_module_graph(&[
            ModuleSource {
                path: "entry.ts",
                content: "import {plus} from './math'; export function run(n: number): number {return plus(n);}",
            },
            ModuleSource {
                path: "math.ts",
                content: "export function plus(n: number): number {return n+1;}",
            },
            ModuleSource {
                path: "unused.ts",
                content: "export function unused(n: number): number {return n*2;}",
            },
        ]);
        let exported = exports(&[
            ("entry.ts", &[("run", "entry.ts::run::function")]),
            ("math.ts", &[("plus", "math.ts::plus::function")]),
            ("unused.ts", &[("unused", "unused.ts::unused::function")]),
        ]);
        let plan = plan_static_module_semantics_for_entrypoint(&graph, &exported, Some("entry.ts"))
            .unwrap();
        assert_eq!(plan.selected_entrypoint.as_deref(), Some("entry.ts"));
        assert_eq!(plan.entrypoint_reachable_order, vec!["math.ts", "entry.ts"]);
        assert_eq!(plan.instantiated_modules.len(), 3);
        assert_eq!(plan.candidate_evaluation_order.len(), 3);
        assert!(!plan.runtime_entrypoint_verified);
        assert!(
            plan_static_module_semantics_for_entrypoint(&graph, &exported, Some("../not-here.ts"))
                .is_err()
        );
    }

    #[test]
    fn reexport_proofs_preserve_original_symbol_identity() {
        let graph = inspect_module_graph(&[
            ModuleSource {
                path: "entry.ts",
                content: "import {twice} from './barrel'; export function run(n: number): number {return twice(n);}",
            },
            ModuleSource {
                path: "barrel.ts",
                content: "export {double as twice} from './math';",
            },
            ModuleSource {
                path: "math.ts",
                content: "export function double(n: number): number {return n*2;}",
            },
        ]);
        let exported = exports(&[
            ("entry.ts", &[("run", "entry.ts::run::function")]),
            ("barrel.ts", &[("twice", "math.ts::double::function")]),
            ("math.ts", &[("double", "math.ts::double::function")]),
        ]);
        let plan = plan_static_module_semantics(&graph, &exported).unwrap();
        assert_eq!(
            plan.candidate_evaluation_order,
            vec!["math.ts", "barrel.ts", "entry.ts"]
        );
        assert_eq!(plan.function_bindings.len(), 2);
        assert!(
            plan.function_bindings
                .iter()
                .all(|p| p.target_symbol.0 == "math.ts::double::function")
        );
    }

    #[test]
    fn effects_unknown_symbols_and_cycles_are_hard_errors() {
        let bad = inspect_module_graph(&[
            ModuleSource {
                path: "entry.ts",
                content: "import {f} from './other'; export function run(): number {return f();}",
            },
            ModuleSource {
                path: "other.ts",
                content: "let state = 0; export function f(): number {return state;}",
            },
        ]);
        assert!(plan_static_module_semantics(&bad, &BTreeMap::new()).is_err());
        let cycle = inspect_module_graph(&[
            ModuleSource {
                path: "a.ts",
                content: "import {b} from './b'; export function a(): number {return b();}",
            },
            ModuleSource {
                path: "b.ts",
                content: "import {a} from './a'; export function b(): number {return a();}",
            },
        ]);
        let exported = exports(&[
            ("a.ts", &[("a", "a.ts::a::function")]),
            ("b.ts", &[("b", "b.ts::b::function")]),
        ]);
        assert!(plan_static_module_semantics(&cycle, &exported).is_err());
        let missing = inspect_module_graph(&[
            ModuleSource {
                path: "entry.ts",
                content: "import {ghost} from './other'; export function run(): number {return ghost();}",
            },
            ModuleSource {
                path: "other.ts",
                content: "export function real(): number {return 1;}",
            },
        ]);
        assert!(
            plan_static_module_semantics(
                &missing,
                &exports(&[
                    ("entry.ts", &[("run", "entry.ts::run::function")]),
                    ("other.ts", &[("real", "other.ts::real::function")]),
                ])
            )
            .is_err()
        );
    }

    #[test]
    fn deep_import_chain_is_evaluated_without_recursive_call_stack() {
        use crate::module_graph::{GraphEdge, GraphModule, NamedImport};
        let mut graph = ModuleGraph::default();
        let n = 3000;
        for i in 0..n {
            graph.modules.push(GraphModule {
                path: format!("m{i}.ts"),
                direct_function_exports: vec!["fn".into()],
                pure_declaration_evaluation: true,
            });
            if i > 0 {
                graph.edges.push(GraphEdge {
                    source: format!("m{i}.ts"),
                    line: 1,
                    source_offset: 0,
                    specifier: format!("./m{}.ts", i - 1),
                    resolved: Some(format!("m{}.ts", i - 1)),
                    external: false,
                    kind: GraphEdgeKind::Import,
                    named_imports: vec![NamedImport {
                        imported: "fn".into(),
                        local: "fn".into(),
                    }],
                    namespace_imports: vec![],
                    named_reexports: vec![],
                });
            }
        }
        let all = graph
            .modules
            .iter()
            .map(|m| {
                (
                    m.path.clone(),
                    BTreeMap::from([(
                        "fn".to_owned(),
                        SymbolId(format!("{}::fn::function", m.path)),
                    )]),
                )
            })
            .collect();
        let plan = plan_static_module_semantics(&graph, &all).unwrap();
        assert_eq!(plan.instantiated_modules.len(), n);
        assert_eq!(plan.candidate_evaluation_order.len(), n);
    }
}
