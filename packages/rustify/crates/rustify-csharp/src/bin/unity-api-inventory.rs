use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};
use tree_sitter::{Node, Parser};

#[derive(Debug, Clone, Serialize)]
struct Site {
    file: String,
    line: usize,
    column: usize,
    kind: String,
    api: String,
    resolution: String,
    text: String,
}
#[derive(Serialize)]
struct Summary {
    schema: &'static str,
    scanned_cs: usize,
    source_bytes: u64,
    unity_blocked_files: Option<usize>,
    resolved_callsites: usize,
    candidate_callsites: usize,
    unresolved_callsites: usize,
    sites: Vec<Site>,
    impacted_files_by_api: BTreeMap<String, usize>,
    translation_ready: bool,
    original_clr_parity_verified: bool,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("unity-api-inventory: {error}");
            ExitCode::FAILURE
        }
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !(2..=3).contains(&args.len()) {
        return Err(
            "usage: unity-api-inventory <C#-tree> <new-output-dir> [C6-migration-report.json]"
                .into(),
        );
    }
    let root = Path::new(&args[0]).canonicalize()?;
    let output = Path::new(&args[1]);
    if !root.is_dir() || output.exists() || output.starts_with(&root) {
        return Err("input must be a directory; output must be NEW and outside source".into());
    }
    let mut paths = Vec::new();
    collect(&root, &mut paths, 0)?;
    paths.sort();
    let filter: Option<BTreeSet<String>> = if let Some(report_path) = args.get(2) {
        let data: serde_json::Value = serde_json::from_slice(&fs::read(report_path)?)?;
        let entries = data
            .get("feedback")
            .and_then(|value| value.get("entries"))
            .or_else(|| data.get("entries"))
            .and_then(|value| value.as_array())
            .ok_or("expected C6 migration report feedback.entries array")?;
        let blocked = entries
            .iter()
            .filter(|entry| {
                entry.get("blocker_category").and_then(|v| v.as_str())
                    == Some("unity_runtime_dependency")
            })
            .filter_map(|entry| entry.get("relative_path").and_then(|v| v.as_str()))
            .map(str::to_owned)
            .collect::<BTreeSet<_>>();
        if blocked.is_empty() {
            return Err("C6 report has no Unity runtime blockers; census denied".into());
        }
        Some(blocked)
    } else {
        None
    };
    let mut matched = BTreeSet::new();
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_c_sharp::LANGUAGE.into())?;
    let mut sites = Vec::new();
    let mut total_bytes = 0;
    for path in &paths {
        let file = path
            .strip_prefix(&root)?
            .to_string_lossy()
            .replace('\\', "/");
        if filter.as_ref().is_some_and(|set| !set.contains(&file)) {
            continue;
        }
        matched.insert(file.clone());
        let bytes = fs::read(path)?;
        total_bytes += bytes.len() as u64;
        if bytes.len() > 1024 * 1024 {
            return Err(format!("source too big: {}", path.display()).into());
        }
        let source = std::str::from_utf8(&bytes)?;
        let tree = parser
            .parse(source, None)
            .ok_or("tree-sitter parse failed")?;
        let mut known_receivers = BTreeMap::new();
        gather_receivers(tree.root_node(), source, &mut known_receivers);
        scan(
            tree.root_node(),
            source,
            &file,
            &known_receivers,
            &mut sites,
        );
    }
    if let Some(ref filter) = filter {
        if matched != *filter {
            return Err(format!(
                "C6 blocker paths do not match C# source tree: {} matched / {} reported",
                matched.len(),
                filter.len()
            )
            .into());
        }
    }
    sites.sort_by(|a, b| {
        (&a.file, a.line, a.column, &a.kind, &a.api)
            .cmp(&(&b.file, b.line, b.column, &b.kind, &b.api))
    });
    sites.dedup_by(|a, b| {
        a.file == b.file
            && a.line == b.line
            && a.column == b.column
            && a.kind == b.kind
            && a.api == b.api
    });
    let mut impacted: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for site in &sites {
        impacted
            .entry(site.api.clone())
            .or_default()
            .insert(site.file.clone());
    }
    let summary = Summary {
        schema: "rustify/unity-api-callsites@1",
        scanned_cs: paths.len(),
        source_bytes: total_bytes,
        unity_blocked_files: filter.as_ref().map(BTreeSet::len),
        resolved_callsites: sites.iter().filter(|s| s.resolution == "explicit").count(),
        candidate_callsites: sites
            .iter()
            .filter(|s| s.resolution == "inferred-candidate")
            .count(),
        unresolved_callsites: sites
            .iter()
            .filter(|s| s.resolution == "unresolved")
            .count(),
        sites,
        impacted_files_by_api: impacted
            .into_iter()
            .map(|(api, files)| (api, files.len()))
            .collect(),
        translation_ready: false,
        original_clr_parity_verified: false,
    };
    fs::create_dir_all(output)?;
    fs::write(
        output.join("unity_api_inventory.json"),
        serde_json::to_vec_pretty(&summary)?,
    )?;
    let mut csv = String::from("api,impacted_files,resolved,candidates,unresolved\n");
    for (api, files) in &summary.impacted_files_by_api {
        let n = |status: &str| {
            summary
                .sites
                .iter()
                .filter(|s| s.api == *api && s.resolution == status)
                .count()
        };
        csv.push_str(&format!(
            "\"{}\",{},{},{},{}\n",
            api.replace('"', "\"\""),
            files,
            n("explicit"),
            n("inferred-candidate"),
            n("unresolved")
        ));
    }
    fs::write(output.join("unity_blockers_by_api.csv"), csv)?;
    println!(
        "Unity API census: {} files, {} explicit, {} candidates, {} unresolved",
        summary.scanned_cs,
        summary.resolved_callsites,
        summary.candidate_callsites,
        summary.unresolved_callsites
    );
    Ok(())
}
fn collect(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) -> std::io::Result<()> {
    if depth > 64 {
        return Err(std::io::Error::other("maximum traversal depth exceeded"));
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            if !matches!(
                entry.file_name().to_string_lossy().as_ref(),
                ".git" | "target" | "node_modules"
            ) {
                collect(&entry.path(), out, depth + 1)?;
            }
        } else if kind.is_file() && entry.path().extension().is_some_and(|e| e == "cs") {
            out.push(entry.path());
            if out.len() > 20_000 {
                return Err(std::io::Error::other("source file limit exceeded"));
            }
        }
    }
    Ok(())
}
fn src<'a>(n: Node<'_>, source: &'a str) -> &'a str {
    n.utf8_text(source.as_bytes()).unwrap_or("")
}
fn unity_type(ty: &str) -> bool {
    let ty = ty.trim().trim_end_matches('?');
    ty.starts_with("UnityEngine.")
        || matches!(
            ty,
            "GameObject"
                | "Transform"
                | "Component"
                | "MonoBehaviour"
                | "Rigidbody"
                | "Collider"
                | "Camera"
                | "Material"
                | "Mesh"
                | "Renderer"
                | "Animator"
                | "Animation"
                | "Texture2D"
                | "Vector2"
                | "Vector3"
                | "Vector4"
                | "Quaternion"
                | "Time"
                | "Input"
                | "Physics"
                | "Mathf"
                | "Resources"
                | "Debug"
                | "Application"
                | "Object"
                | "Color"
                | "Light"
        )
}
fn gather_receivers(node: Node<'_>, source: &str, out: &mut BTreeMap<String, String>) {
    if matches!(
        node.kind(),
        "variable_declaration" | "field_declaration" | "property_declaration" | "parameter"
    ) {
        let mut cursor = node.walk();
        let children: Vec<_> = node.named_children(&mut cursor).collect();
        if let Some(first) = children.first() {
            let ty = src(*first, source);
            if unity_type(ty) {
                for child in children.iter().skip(1) {
                    let ident = src(*child, source);
                    if ident.chars().all(|c| c.is_alphanumeric() || c == '_') && !ident.is_empty() {
                        out.insert(ident.to_string(), ty.to_string());
                    }
                }
            }
        }
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        gather_receivers(child, source, out);
    }
}
fn scan(
    node: Node<'_>,
    source: &str,
    file: &str,
    known: &BTreeMap<String, String>,
    sites: &mut Vec<Site>,
) {
    let kind = node.kind();
    if matches!(
        kind,
        "member_access_expression" | "object_creation_expression" | "base_list"
    ) {
        let raw = src(node, source).trim();
        let normalized = raw.chars().take(240).collect::<String>();
        let (api, resolution) = if kind == "object_creation_expression" {
            let ty = raw
                .trim_start_matches("new ")
                .split(['(', '{', ' '])
                .next()
                .unwrap_or("");
            (
                format!("{ty}.new"),
                if unity_type(ty) {
                    "explicit"
                } else {
                    "unresolved"
                },
            )
        } else if kind == "base_list" {
            (
                normalized.clone(),
                if normalized.contains("MonoBehaviour") || normalized.contains("UnityEngine.") {
                    "explicit"
                } else {
                    "unresolved"
                },
            )
        } else {
            let parts: Vec<_> = raw.split('.').collect();
            let head = parts.first().copied().unwrap_or("");
            let member = parts
                .last()
                .copied()
                .unwrap_or("")
                .split(['(', '[', ' '])
                .next()
                .unwrap_or("");
            if raw.starts_with("UnityEngine.") {
                (
                    format!("UnityEngine.{}.{}", parts.get(1).unwrap_or(&"?"), member),
                    "explicit",
                )
            } else if unity_type(head) {
                (format!("{head}.{member}"), "inferred-candidate")
            } else if let Some(ty) = known.get(head) {
                (format!("{ty}.{member}"), "inferred-candidate")
            } else if matches!(head, "transform" | "gameObject") {
                (
                    format!(
                        "{}.{}",
                        if head == "transform" {
                            "Transform"
                        } else {
                            "GameObject"
                        },
                        member
                    ),
                    "inferred-candidate",
                )
            } else {
                (format!("unknown.{member}"), "unresolved")
            }
        };
        if resolution != "unresolved" || raw.contains("Unity") {
            let pos = node.start_position();
            sites.push(Site {
                file: file.into(),
                line: pos.row + 1,
                column: pos.column + 1,
                kind: kind.into(),
                api,
                resolution: resolution.into(),
                text: normalized,
            });
        }
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        scan(child, source, file, known, sites);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separates_explicit_candidate_and_unknown() {
        let s = "using UnityEngine; class Demo : MonoBehaviour { void Tick() { UnityEngine.Time.deltaTime.ToString(); transform.position = new Vector3(1,2,3); other.Send(); } }";
        let mut p = Parser::new();
        p.set_language(&tree_sitter_c_sharp::LANGUAGE.into())
            .unwrap();
        let tree = p.parse(s, None).unwrap();
        let mut sites = Vec::new();
        scan(tree.root_node(), s, "demo.cs", &BTreeMap::new(), &mut sites);
        assert!(
            sites
                .iter()
                .any(|x| x.resolution == "explicit" && x.api.contains("Time"))
        );
        assert!(
            sites
                .iter()
                .any(|x| x.resolution == "inferred-candidate" && x.api.contains("Transform"))
        );
        assert!(!sites.iter().any(|x| x.api.contains("Send")));
    }
}
