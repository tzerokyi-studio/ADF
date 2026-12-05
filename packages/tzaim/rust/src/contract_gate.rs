use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Finding {
    pub file: PathBuf,
    pub line: usize,
    pub rule: &'static str,
    pub detail: String,
}

fn compact_rust(src: &str) -> (String, Vec<usize>) {
    let bytes = src.as_bytes();
    let (mut i, mut line, mut block, mut quoted, mut escaped) = (0, 1, 0usize, false, false);
    let (mut out, mut positions) = (Vec::new(), Vec::new());
    while i < bytes.len() {
        let b = bytes[i];
        let next = bytes.get(i + 1).copied().unwrap_or(0);
        if b == b'\n' {
            line += 1;
        }
        if block != 0 {
            if b == b'/' && next == b'*' {
                block += 1;
                i += 2;
                continue;
            }
            if b == b'*' && next == b'/' {
                block -= 1;
                i += 2;
                continue;
            }
            i += 1;
            continue;
        }
        if quoted {
            out.push(b);
            positions.push(line);
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                quoted = false;
            }
            i += 1;
            continue;
        }
        if b == b'/' && next == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if b == b'/' && next == b'*' {
            block += 1;
            i += 2;
            continue;
        }
        if b == b'"' {
            quoted = true;
        }
        if !b.is_ascii_whitespace() {
            out.push(b);
            positions.push(line);
        }
        i += 1;
    }
    (
        String::from_utf8(out).expect("Rust sources are UTF-8"),
        positions,
    )
}

fn identifiers(src: &str, marker: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut remaining = src;
    while let Some(i) = remaining.find(marker) {
        let part = &remaining[i + marker.len()..];
        let len = part
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
            .count();
        if len > 0 {
            result.push(part[..len].to_string());
        }
        remaining = part;
    }
    result
}

pub fn audit_catalog(path: &Path, src: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    let message = |detail: String| Finding {
        file: path.to_path_buf(),
        line: 1,
        rule: "I18N_CATALOG",
        detail,
    };
    let (code, _) = compact_rust(src);
    let Some(enum_tail) = code.split("pubenumKey{").nth(1) else {
        return vec![message("typed pub enum Key is missing".into())];
    };
    let declared: BTreeSet<_> = enum_tail
        .split('}')
        .next()
        .unwrap_or("")
        .split(',')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    let Some(all_tail) = code
        .split("implKey{")
        .nth(1)
        .and_then(|tail| tail.split("pubconstALL:").nth(1))
    else {
        return vec![message("Key::ALL is missing".into())];
    };
    let listed: Vec<_> = identifiers(all_tail.split("];").next().unwrap_or(""), "Self::");
    let Some(pair_tail) = code.split("fnpair(self)").nth(1) else {
        return vec![message("Key::pair is missing".into())];
    };
    let Some(match_index) = pair_tail.find("matchself{") else {
        return vec![message("Key::pair lacks an exhaustive match".into())];
    };
    let open = match_index + "matchself".len();
    let mut depth = 0usize;
    let mut quoted = false;
    let mut escaped = false;
    let mut close = None;
    for (relative, b) in pair_tail.as_bytes()[open..].iter().copied().enumerate() {
        if quoted {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                quoted = false;
            }
        } else {
            match b {
                b'"' => quoted = true,
                b'{' => depth += 1,
                b'}' => {
                    if depth == 0 {
                        return vec![message("invalid match block".into())];
                    }
                    depth -= 1;
                    if depth == 0 {
                        close = Some(open + relative);
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    let Some(end) = close else {
        return vec![message("unterminated Key::pair match block".into())];
    };
    let match_arms = &pair_tail[open..end];
    let arms: Vec<_> = identifiers(match_arms, "Self::")
        .into_iter()
        .filter(|key| match_arms.contains(&format!("Self::{key}=>")))
        .collect();
    let listed_set: BTreeSet<_> = listed.iter().cloned().collect();
    let arms_set: BTreeSet<_> = arms.iter().cloned().collect();
    if declared.is_empty()
        || declared != listed_set
        || declared != arms_set
        || declared.len() != listed.len()
        || declared.len() != arms.len()
    {
        out.push(message(format!(
            "catalogue mismatch: declared={} listed={} paired={} unique-listed={} unique-paired={}",
            declared.len(),
            listed.len(),
            arms.len(),
            listed_set.len(),
            arms_set.len()
        )));
    }
    out
}

pub fn audit_source(path: &Path, src: &str, declared: &BTreeSet<String>) -> Vec<Finding> {
    let (code, positions) = compact_rust(src);
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    let mut check = |marker: &str, rule: &'static str, reason: &str| {
        for (offset, _) in code.match_indices(marker) {
            let ln = positions.get(offset).copied().unwrap_or(1);
            if seen.insert((ln, rule)) {
                result.push(Finding {
                    file: path.to_path_buf(),
                    line: ln,
                    rule,
                    detail: reason.to_string(),
                });
            }
        }
    };
    for literal in [
        "Color32::from_rgb(",
        "Color32::from_gray(",
        "Color32::from_rgba(",
        "Color32::from_white_alpha(",
        "Color32::from_black_alpha(",
        "Color32::from_rgba_unmultiplied(",
        "Color32::from_rgba_premultiplied(",
        "Color32::from_rgb_additive(",
        "Color32::from_hex(",
    ] {
        check(
            literal,
            "TOKEN_COLOR",
            "color belongs to Tzaim semantic Theme, not the app",
        );
    }
    for literal in ["ui.button(", "egui::Button::new("] {
        check(
            literal,
            "ROLE_BUTTON",
            "use the owning Tzaim action component",
        );
    }
    for literal in [
        "ui.label(\"",
        "ui.heading(\"",
        ".hint_text(\"",
        "RichText::new(\"",
        ".button(\"",
        "egui::Label::new(\"",
        "egui::Window::new(\"",
        ".on_hover_text(\"",
        ".on_disabled_hover_text(\"",
        "ui.small(\"",
        "ui.strong(\"",
        "ui.monospace(\"",
    ] {
        check(
            literal,
            "I18N_LITERAL",
            "visible message must use a typed locale Key",
        );
    }
    for literal in [
        "ifko{",
        "tr(locale,",
        "self.message(\"",
        "locale==Locale::Ko?",
    ] {
        check(
            literal,
            "I18N_BYPASS",
            "do not branch over embedded translated UI strings",
        );
    }
    for (offset, _) in code.match_indices(".size(") {
        let next = &code[offset + ".size(".len()..];
        if next.as_bytes().first().is_some_and(u8::is_ascii_digit) {
            let ln = positions.get(offset).copied().unwrap_or(1);
            if seen.insert((ln, "TOKEN_TYPE")) {
                result.push(Finding {
                    file: path.to_path_buf(),
                    line: ln,
                    rule: "TOKEN_TYPE",
                    detail: "font sizes must use tzaim_ui::tokens::typography roles".into(),
                });
            }
        }
    }
    for (offset, _) in code.match_indices(".add_space(") {
        let next = &code[offset + ".add_space(".len()..];
        if next.as_bytes().first().is_some_and(u8::is_ascii_digit) {
            let ln = positions.get(offset).copied().unwrap_or(1);
            if seen.insert((ln, "TOKEN_SPACING")) {
                result.push(Finding {
                    file: path.to_path_buf(),
                    line: ln,
                    rule: "TOKEN_SPACING",
                    detail: "spacing must reference tzaim_ui::tokens::geometry".into(),
                });
            }
        }
    }
    let mut from = 0;
    while let Some(relative) = code[from..].find("Key::") {
        let at = from + relative;
        let tail = &code[at + "Key::".len()..];
        let width = tail
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
            .count();
        let name = &tail[..width];
        if !code[..at].ends_with("egui::") && !name.is_empty() && !declared.contains(name) {
            let ln = positions.get(at).copied().unwrap_or(1);
            if seen.insert((ln, "I18N_UNKNOWN_KEY")) {
                result.push(Finding {
                    file: path.to_path_buf(),
                    line: ln,
                    rule: "I18N_UNKNOWN_KEY",
                    detail: format!("undefined message ID: Key::{name}"),
                });
            }
        }
        from = at + "Key::".len() + width;
    }
    result
}

pub fn audit_eframe_native_features(path: &Path, manifest: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (index, line) in manifest.lines().enumerate() {
        let line = line.trim();
        if !line.starts_with("eframe = {") || !line.contains("default-features = false") {
            continue;
        }
        let features = line
            .split("features = [")
            .nth(1)
            .and_then(|rest| rest.split(']').next())
            .unwrap_or("");
        let declared: BTreeSet<_> = features
            .split(',')
            .map(|feature| feature.trim().trim_matches('"'))
            .collect();
        for required in ["clipboard", "system_fonts"] {
            if !declared.contains(required) {
                findings.push(Finding {
                    file: path.to_path_buf(),
                    line: index + 1,
                    rule: "NATIVE_EFRAME_IO",
                    detail: format!(
                        "eframe default-features=false needs {required} for native OS clipboard/CJK fallback"
                    ),
                });
            }
        }
    }
    findings
}

fn rs_files(path: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "symlink in audit scope",
            ));
        }
        if kind.is_dir() {
            rs_files(&path, files)?;
        } else if kind.is_file() && path.extension().is_some_and(|v| v == "rs") {
            files.push(path);
        }
    }
    Ok(())
}

pub fn audit_app(app: &Path, catalog: &Path) -> std::io::Result<Vec<Finding>> {
    if fs::symlink_metadata(app)?.file_type().is_symlink()
        || fs::symlink_metadata(catalog)?.file_type().is_symlink()
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "symlink audit root or catalogue",
        ));
    }
    let source = fs::read_to_string(catalog)?;
    let mut found = audit_catalog(catalog, &source);
    let (code, _) = compact_rust(&source);
    let declarations = code
        .split("pubenumKey{")
        .nth(1)
        .unwrap_or("")
        .split('}')
        .next()
        .unwrap_or("");
    let allowed: BTreeSet<String> = declarations
        .split(',')
        .filter(|x| !x.is_empty())
        .map(str::to_owned)
        .collect();
    if let Some(parent) = app.parent() {
        let manifest = parent.join("Cargo.toml");
        if manifest.is_file() {
            if fs::symlink_metadata(&manifest)?.file_type().is_symlink() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "symlink manifest",
                ));
            }
            found.extend(audit_eframe_native_features(
                &manifest,
                &fs::read_to_string(&manifest)?,
            ));
        }
    }
    let mut files = Vec::new();
    rs_files(app, &mut files)?;
    files.sort();
    if files.is_empty() {
        found.push(Finding {
            file: app.to_path_buf(),
            line: 1,
            rule: "CONTRACT_EMPTY",
            detail: "application contains no Rust files".into(),
        });
    }
    for path in files {
        let src = fs::read_to_string(&path)?;
        found.extend(audit_source(&path, &src, &allowed));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn negative_fixtures_trigger_real_diagnostics() {
        let valid: BTreeSet<String> = ["Title"].into_iter().map(str::to_owned).collect();
        let source = r#"
            // ui.button("not code"); Color32::from_rgb(1,2,3)
            let label = locale.text(Key::Title);
            ui.button("Raw");
            ui.label("Hardcoded");
            egui::Color32::from_rgb(1, 2, 3);
            egui::RichText::new("oops").size(11.0);
            ui.add_space(7.0);
            let bad = locale.text(Key::Missing);
            let keyboard = egui::Key::N;
        "#;
        let results = audit_source(Path::new("app.rs"), source, &valid);
        for rule in [
            "ROLE_BUTTON",
            "I18N_LITERAL",
            "TOKEN_COLOR",
            "TOKEN_TYPE",
            "TOKEN_SPACING",
            "I18N_UNKNOWN_KEY",
        ] {
            assert!(
                results.iter().any(|v| v.rule == rule),
                "did not catch {rule}: {results:?}"
            );
        }
        assert!(
            !results.iter().any(|v| v.line == 2),
            "comments must not produce errors"
        );
    }
    #[test]
    fn extended_color_and_visible_string_paths_are_blocked() {
        let keys: BTreeSet<String> = ["Title"].into_iter().map(str::to_owned).collect();
        let src = r#"
            // Color32::from_rgba_unmultiplied(3,4,5,6)
            let ok = locale.text(Key::Title);
            let a = Color32::from_rgba_unmultiplied(1,2,3,4);
            let b = Color32::from_rgba_premultiplied(1,2,3,4);
            let c = Color32::from_rgb_additive(1,2,3);
            let d = Color32::from_hex(hex_value);
            let title = egui::Label::new("Raw title");
            let pane = egui::Window::new("Untranslated");
            let tip = some_response.on_hover_text("Untranslated tooltip");
            ui.small("Raw status");
            ui.monospace("Raw example");
            ui.strong("Raw emphatic status");
        "#;
        let findings = audit_source(Path::new("app.rs"), src, &keys);
        assert_eq!(
            findings.iter().filter(|f| f.rule == "TOKEN_COLOR").count(),
            4
        );
        assert_eq!(
            findings.iter().filter(|f| f.rule == "I18N_LITERAL").count(),
            6
        );
        assert!(
            !findings.iter().any(|f| f.line == 2),
            "comments are ignored"
        );
        assert!(!findings.iter().any(|f| f.rule == "I18N_UNKNOWN_KEY"));
    }

    #[test]
    fn missing_or_duplicated_catalog_entry_is_a_hard_error() {
        let correct = r#"
            pub enum Key { First, Second, }
            impl Key {
                pub const ALL: [Self; 2] = [Self::First, Self::Second];
                pub const fn pair(self) -> (&'static str, &'static str) {
                    match self {
                        Self::First => ("첫째", "First"),
                        Self::Second => ("둘째", "Second"),
                    }
                }
            }
        "#;
        assert!(audit_catalog(Path::new("messages.rs"), correct).is_empty());
        let adjacent = format!(
            "{correct} enum Stress {{ Other }} impl Stress {{ fn example(self) {{ match self {{ Self::Other => () }} }} }}"
        );
        assert!(audit_catalog(Path::new("messages.rs"), &adjacent).is_empty());
        let broken = correct.replace(r#"Self::Second => ("둘째", "Second"),"#, "");
        assert!(!audit_catalog(Path::new("messages.rs"), &broken).is_empty());
        let duplicate =
            correct.replace("[Self::First, Self::Second]", "[Self::First, Self::First]");
        assert!(!audit_catalog(Path::new("messages.rs"), &duplicate).is_empty());
    }

    #[test]
    fn native_eframe_without_platform_features_is_rejected() {
        let path = Path::new("Cargo.toml");
        let missing = r#"eframe = { version = "=0.37.0", default-features = false, features = ["glow", "wayland"] }"#;
        let findings = audit_eframe_native_features(path, missing);
        assert_eq!(findings.len(), 2);
        assert!(findings.iter().all(|f| f.rule == "NATIVE_EFRAME_IO"));
        let ready = r#"eframe = { version = "=0.37.0", default-features = false, features = ["glow", "wayland", "clipboard", "system_fonts"] }"#;
        assert!(audit_eframe_native_features(path, ready).is_empty());
        assert!(audit_eframe_native_features(path, "serde_json = \"1\"").is_empty());
    }

    #[test]
    fn intentional_shared_component_usage_passes() {
        let known = ["Title"].into_iter().map(str::to_owned).collect();
        let source = "controls::glass_button(ui, locale.text(Key::Title), true);";
        assert!(audit_source(Path::new("app.rs"), source, &known).is_empty());
    }
    #[test]
    fn headless_native_layout_handles_multiscript_stress() {
        let ctx = egui::Context::default();
        let inputs = [
            "日本語の設定と画面確認・とても長いタイトル",
            "العربية اختبار النافذة والخطوط ومعالجة اتجاه النص",
            "한국어 아주 긴 프로젝트 이름과 문서 관리",
            "[!!! Extremely extended preferences and document navigation !!!]",
        ];
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            for width in [120.0, 200.0, 320.0] {
                for caption in inputs {
                    let shaped = ui.painter().layout(
                        caption.to_owned(),
                        egui::FontId::proportional(crate::tokens::typography::BODY),
                        egui::Color32::WHITE,
                        width,
                    );
                    assert!(shaped.rect.width().is_finite() && shaped.rect.height().is_finite());
                    assert!(
                        shaped.rect.width() <= width + 2.0,
                        "wrapped caption overflowed {width}pt: {caption}"
                    );
                }
            }
        });
        output.textures_delta.clear();
    }

    #[test]
    fn independent_catalogue_and_consumer_source_obey_contract() {
        let catalogue = r#"
            pub enum Key { Title, }
            impl Key {
                pub const ALL: [Self; 1] = [Self::Title];
                pub const fn pair(self) -> (&'static str, &'static str) {
                    match self { Self::Title => ("제목", "Title"), }
                }
            }
        "#;
        let valid = [String::from("Title")].into_iter().collect();
        assert!(audit_catalog(Path::new("messages.rs"), catalogue).is_empty());
        let source = "controls::glass_button(ui, locale.text(Key::Title), true);";
        assert!(audit_source(Path::new("app.rs"), source, &valid).is_empty());
        let bad = "ui.button(\"Raw\"); locale.text(Key::Missing);";
        assert!(!audit_source(Path::new("app.rs"), bad, &valid).is_empty());
    }
}
