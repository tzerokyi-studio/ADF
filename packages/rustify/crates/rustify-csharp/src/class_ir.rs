use crate::{
    ClassContractReport, ClassContractTypeSite, ClassLoweringContract, ClassOwnershipRequest,
    CsharpSourceUnit, design_reference_class_contracts, named, span, text, unsupported,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;
use std::collections::BTreeMap;
use tree_sitter::{Node, Parser};

pub const CLASS_IR_SCHEMA: &str = "rustify/csharp-class-ir-skeleton@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassIrType {
    pub spelling: String,
    pub target_class: Option<String>,
    pub binding: String,
    pub representation: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassIrOpaque {
    pub syntax_kind: String,
    pub lowering: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassIrParameter {
    pub name: String,
    pub declared_type: ClassIrType,
    pub modifiers: Vec<String>,
    pub default_value: Option<ClassIrOpaque>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassIrField {
    pub name: String,
    pub declared_type: ClassIrType,
    pub modifiers: Vec<String>,
    pub initializer: Option<ClassIrOpaque>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassIrMethod {
    pub name: String,
    pub return_type: ClassIrType,
    pub parameters: Vec<ClassIrParameter>,
    pub modifiers: Vec<String>,
    pub body: Option<ClassIrOpaque>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassIrConstructor {
    pub name: String,
    pub parameters: Vec<ClassIrParameter>,
    pub modifiers: Vec<String>,
    pub initializer: Option<ClassIrOpaque>,
    pub body: Option<ClassIrOpaque>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassIrProperty {
    pub name: String,
    pub declared_type: ClassIrType,
    pub modifiers: Vec<String>,
    pub implementation: ClassIrOpaque,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassIrClass {
    pub file: String,
    pub qualified_name: String,
    pub class_kind: String,
    pub modifiers: Vec<String>,
    pub base_types: Vec<ClassIrType>,
    pub fields: Vec<ClassIrField>,
    pub constructors: Vec<ClassIrConstructor>,
    pub methods: Vec<ClassIrMethod>,
    pub properties: Vec<ClassIrProperty>,
    pub implicit_constructor: String,
    pub unproven_contract_domains: Vec<String>,
    pub disposition: String,
    pub native_ready: bool,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassIrReport {
    pub schema: &'static str,
    pub root: String,
    pub classes: Vec<ClassIrClass>,
    pub blockers: Vec<Unsupported>,
    pub syntax_analyzed: bool,
    pub declarations_catalogued: bool,
    pub contract_catalogued: bool,
    pub native_ready: bool,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

fn modifiers(node: Node<'_>, source: &str) -> Vec<String> {
    named(node)
        .into_iter()
        .filter(|c| c.kind() == "modifier")
        .map(|c| text(c, source).to_owned())
        .collect()
}

fn opaque(path: &str, node: Node<'_>) -> ClassIrOpaque {
    ClassIrOpaque {
        syntax_kind: node.kind().into(),
        lowering: "unlowered".into(),
        span: span(path, node),
    }
}

fn typed(
    path: &str,
    source: &str,
    ty: Node<'_>,
    site_kind: &str,
    site_name: &str,
    contract: &ClassLoweringContract,
) -> Result<ClassIrType, Unsupported> {
    let declared = text(ty, source);
    let source_span = span(path, ty);
    let site = contract
        .type_sites
        .iter()
        .find(|edge| {
            edge.site_kind == site_kind
                && edge.site_name == site_name
                && edge.span.start == source_span.start
                && edge.declared_type == declared
        })
        .ok_or_else(|| {
            unsupported(
                path,
                ty,
                format!(
                    "C5.4 type edge missing for {site_kind} {site_name}; no guessed class binding"
                ),
            )
        })?;
    Ok(from_contract_type(site, source_span))
}

fn from_contract_type(site: &ClassContractTypeSite, span: SourceSpan) -> ClassIrType {
    ClassIrType {
        spelling: site.declared_type.clone(),
        target_class: site.target_class.clone(),
        binding: site.type_resolution.clone(),
        representation: match site.type_resolution.as_str() {
            "declared_class" => "reference_identity_unresolved",
            "builtin_value" => "builtin_value",
            _ => "unbound",
        }
        .into(),
        span,
    }
}

fn params(
    path: &str,
    source: &str,
    node: Node<'_>,
    name: &str,
    contract: &ClassLoweringContract,
) -> Result<Vec<ClassIrParameter>, Unsupported> {
    let list = node
        .child_by_field_name("parameters")
        .ok_or_else(|| unsupported(path, node, "C5.11 member is missing parameter list"))?;
    let mut out = Vec::new();
    for parameter in named(list) {
        if parameter.kind() != "parameter" {
            return Err(unsupported(
                path,
                parameter,
                "params/tuple/special parameter syntax requires CLR binding",
            ));
        }
        let ty = parameter
            .child_by_field_name("type")
            .ok_or_else(|| unsupported(path, parameter, "C# parameter type missing"))?;
        let ident = parameter
            .child_by_field_name("name")
            .ok_or_else(|| unsupported(path, parameter, "C# parameter name missing"))?;
        let parameter_name = text(ident, source);
        let declared_type = typed(
            path,
            source,
            ty,
            "parameter",
            &format!("{name}.{parameter_name}"),
            contract,
        )?;
        let mods = modifiers(parameter, source);
        let default = named(parameter).into_iter().find(|child| {
            child.kind() != "modifier" && child.id() != ty.id() && child.id() != ident.id()
        });
        out.push(ClassIrParameter {
            name: parameter_name.into(),
            declared_type,
            modifiers: mods,
            default_value: default.map(|expr| opaque(path, expr)),
            span: span(path, parameter),
        });
    }
    Ok(out)
}

fn member_body(path: &str, member: Node<'_>) -> Option<ClassIrOpaque> {
    member
        .child_by_field_name("body")
        .map(|body| opaque(path, body))
}

fn initialize(
    path: &str,
    variable: Node<'_>,
    name: Node<'_>,
) -> Result<Option<ClassIrOpaque>, Unsupported> {
    let mut remaining = named(variable)
        .into_iter()
        .filter(|child| child.id() != name.id());
    let has_equal =
        (0..variable.child_count()).any(|i| variable.child(i).is_some_and(|c| c.kind() == "="));
    if !has_equal {
        if remaining.next().is_some() {
            return Err(unsupported(
                path,
                variable,
                "field declarator arguments/tuple shape is not modeled",
            ));
        }
        return Ok(None);
    }
    let initializer = remaining
        .next()
        .ok_or_else(|| unsupported(path, variable, "field initializer missing expression"))?;
    if remaining.next().is_some() {
        return Err(unsupported(
            path,
            variable,
            "ambiguous initializer expression shape",
        ));
    }
    Ok(Some(opaque(path, initializer)))
}

fn catalogue_class(
    path: &str,
    source: &str,
    node: Node<'_>,
    contract: &ClassLoweringContract,
) -> Result<ClassIrClass, Unsupported> {
    if named(node).iter().any(|child| {
        matches!(
            child.kind(),
            "parameter_list"
                | "type_parameter_list"
                | "type_parameter_constraints_clause"
                | "attribute_list"
        )
    }) {
        return Err(unsupported(
            path,
            node,
            "primary/generic/attributed class header requires dedicated CLR binding",
        ));
    }
    let body = node
        .child_by_field_name("body")
        .ok_or_else(|| unsupported(path, node, "class body missing from C5.11 skeleton"))?;
    let mut fields = Vec::new();
    let mut constructors = Vec::new();
    let mut methods = Vec::new();
    let mut properties = Vec::new();
    for member in named(body) {
        if named(member).iter().any(|c| c.kind() == "attribute_list") {
            return Err(unsupported(
                path,
                member,
                "member attributes need CLR metadata and execution binding",
            ));
        }
        match member.kind() {
            "comment" => {}
            "field_declaration" => {
                let declaration = named(member)
                    .into_iter()
                    .find(|c| c.kind() == "variable_declaration")
                    .ok_or_else(|| unsupported(path, member, "field declaration missing"))?;
                let ty = declaration
                    .child_by_field_name("type")
                    .ok_or_else(|| unsupported(path, declaration, "field type missing"))?;
                for variable in named(declaration)
                    .into_iter()
                    .filter(|c| c.kind() == "variable_declarator")
                {
                    let ident = variable.child_by_field_name("name").ok_or_else(|| {
                        unsupported(path, variable, "field name/tuple pattern unresolved")
                    })?;
                    let field_name = text(ident, source);
                    fields.push(ClassIrField {
                        name: field_name.into(),
                        declared_type: typed(path, source, ty, "field", field_name, contract)?,
                        modifiers: modifiers(member, source),
                        initializer: initialize(path, variable, ident)?,
                        span: span(path, variable),
                    });
                }
            }
            "constructor_declaration" => {
                let name = member
                    .child_by_field_name("name")
                    .ok_or_else(|| unsupported(path, member, "constructor name missing"))?;
                let name = text(name, source);
                let initializer = named(member)
                    .into_iter()
                    .find(|n| n.kind() == "constructor_initializer");
                constructors.push(ClassIrConstructor {
                    name: name.into(),
                    parameters: params(path, source, member, name, contract)?,
                    modifiers: modifiers(member, source),
                    initializer: initializer.map(|n| opaque(path, n)),
                    body: member_body(path, member),
                    span: span(path, member),
                });
            }
            "method_declaration" => {
                let name = member
                    .child_by_field_name("name")
                    .ok_or_else(|| unsupported(path, member, "method name missing"))?;
                let name = text(name, source);
                let returns = member
                    .child_by_field_name("returns")
                    .ok_or_else(|| unsupported(path, member, "method return type missing"))?;
                if named(member).iter().any(|n| {
                    matches!(
                        n.kind(),
                        "type_parameter_list"
                            | "type_parameter_constraints_clause"
                            | "explicit_interface_specifier"
                    )
                }) {
                    return Err(unsupported(
                        path,
                        member,
                        "generic/interface-implementation method binding is not modeled",
                    ));
                }
                methods.push(ClassIrMethod {
                    name: name.into(),
                    return_type: typed(path, source, returns, "return", name, contract)?,
                    parameters: params(path, source, member, name, contract)?,
                    modifiers: modifiers(member, source),
                    body: member_body(path, member),
                    span: span(path, member),
                });
            }
            "property_declaration" => {
                let name = member
                    .child_by_field_name("name")
                    .ok_or_else(|| unsupported(path, member, "property name missing"))?;
                let name = text(name, source);
                let ty = member
                    .child_by_field_name("type")
                    .ok_or_else(|| unsupported(path, member, "property type missing"))?;
                let implementation = member
                    .child_by_field_name("accessors")
                    .or_else(|| member.child_by_field_name("value"))
                    .ok_or_else(|| {
                        unsupported(
                            path,
                            member,
                            "property accessors/expression body unresolved",
                        )
                    })?;
                properties.push(ClassIrProperty {
                    name: name.into(),
                    declared_type: typed(path, source, ty, "property", name, contract)?,
                    modifiers: modifiers(member, source),
                    implementation: opaque(path, implementation),
                    span: span(path, member),
                });
            }
            other => {
                return Err(unsupported(
                    path,
                    member,
                    format!("C5.11 class IR does not catalogue {other}; no silent member omission"),
                ));
            }
        }
    }
    let base_types = contract
        .type_sites
        .iter()
        .filter(|site| site.site_kind == "base")
        .map(|site| from_contract_type(site, site.span.clone()))
        .collect();
    let declared_constructors = !constructors.is_empty();
    Ok(ClassIrClass {
        file: path.into(),
        qualified_name: contract.qualified_name.clone(),
        class_kind: contract.class_kind.clone(),
        modifiers: modifiers(node, source),
        base_types,
        fields,
        constructors,
        methods,
        properties,
        implicit_constructor: if contract.class_kind == "clr_static_class" {
            "not_applicable_static_class"
        } else if declared_constructors {
            "not_implicit"
        } else {
            "implicit_default_semantics_unresolved"
        }
        .into(),
        unproven_contract_domains: contract
            .obligations
            .iter()
            .map(|o| o.domain.clone())
            .collect(),
        disposition: contract.disposition.clone(),
        native_ready: false,
        span: span(path, node),
    })
}

fn walk(
    path: &str,
    source: &str,
    root: Node<'_>,
    namespace: &str,
    contracts: &BTreeMap<(String, String), &ClassLoweringContract>,
    out: &mut ClassIrReport,
) {
    let mut current = namespace.to_owned();
    for node in named(root) {
        match node.kind() {
            "file_scoped_namespace_declaration" => {
                if let Some(name) = node.child_by_field_name("name") {
                    current = text(name, source).into();
                } else {
                    out.blockers
                        .push(unsupported(path, node, "file namespace missing"));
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
                    walk(path, source, body, &next, contracts, out);
                } else {
                    out.blockers
                        .push(unsupported(path, node, "namespace declaration unbound"));
                }
            }
            "class_declaration" => {
                let Some(name) = node.child_by_field_name("name") else {
                    out.blockers
                        .push(unsupported(path, node, "class name missing"));
                    continue;
                };
                let full = if current.is_empty() {
                    text(name, source).to_owned()
                } else {
                    format!("{}.{}", current, text(name, source))
                };
                let key = (path.to_owned(), full);
                let Some(contract) = contracts.get(&key) else {
                    out.blockers.push(unsupported(
                        path,
                        node,
                        "C5.10 semantic contract does not match class declaration",
                    ));
                    continue;
                };
                match catalogue_class(path, source, node, contract) {
                    Ok(class) => out.classes.push(class),
                    Err(error) => out.blockers.push(error),
                }
            }
            "comment" => {}
            other => out.blockers.push(unsupported(
                path,
                node,
                format!("unexpected {other} at class IR declaration scope"),
            )),
        }
    }
}

fn parser_blocker(path: &str, reason: &str) -> Unsupported {
    Unsupported {
        span: SourceSpan {
            file: path.into(),
            start: 0,
            end: 0,
            line: 1,
            column: 1,
        },
        construct: "class_ir_parser".into(),
        reason: reason.into(),
    }
}

#[must_use]
pub fn build_reference_class_ir(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
) -> ClassIrReport {
    let contracts: ClassContractReport = design_reference_class_contracts(root, sources, requests);
    let mut report = ClassIrReport {
        schema: CLASS_IR_SCHEMA,
        root: root.into(),
        classes: Vec::new(),
        blockers: contracts.blockers.clone(),
        syntax_analyzed: contracts.syntax_analyzed,
        declarations_catalogued: false,
        contract_catalogued: contracts.contract_catalogued,
        native_ready: false,
        verified_against_original: false,
        native_compiler_checked: false,
    };
    if !contracts.contract_catalogued {
        return report;
    }
    let by_class: BTreeMap<(String, String), &ClassLoweringContract> = contracts
        .classes
        .iter()
        .map(|c| ((c.file.clone(), c.qualified_name.clone()), c))
        .collect();
    let mut ordered = sources.iter().collect::<Vec<_>>();
    ordered.sort_by(|a, b| a.path.cmp(&b.path));
    for source in ordered {
        let mut parser = Parser::new();
        if parser
            .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
            .is_err()
        {
            report.blockers.push(parser_blocker(
                &source.path,
                "C# class IR parser unavailable",
            ));
            report.syntax_analyzed = false;
            continue;
        }
        let Some(tree) = parser.parse(&source.content, None) else {
            report
                .blockers
                .push(parser_blocker(&source.path, "C# class IR parse failed"));
            report.syntax_analyzed = false;
            continue;
        };
        let root_node = tree.root_node();
        if root_node.has_error() {
            report.blockers.push(unsupported(
                &source.path,
                root_node,
                "malformed C# declaration tree for class IR",
            ));
            report.syntax_analyzed = false;
            continue;
        }
        walk(
            &source.path,
            &source.content,
            root_node,
            "",
            &by_class,
            &mut report,
        );
    }
    report
        .classes
        .sort_by(|a, b| (&a.file, &a.qualified_name).cmp(&(&b.file, &b.qualified_name)));
    report.blockers.sort_by(|a, b| {
        (&a.span.file, a.span.start, &a.construct, &a.reason).cmp(&(
            &b.span.file,
            b.span.start,
            &b.construct,
            &b.reason,
        ))
    });
    report.declarations_catalogued = report.syntax_analyzed
        && report.contract_catalogued
        && report.blockers.is_empty()
        && report.classes.len() == contracts.classes.len()
        && report
            .classes
            .iter()
            .all(|class| !class.unproven_contract_domains.is_empty() && !class.native_ready);
    report
}
