
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const TRAPS_SCHEMA: &str = "rustify/semantic-traps@1";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SemanticTrap {
    pub id: String,
    pub family: String,
    pub input: Value,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrapSuite {
    pub schema: String,
    pub language: String,
    pub traps: Vec<SemanticTrap>,
}

fn push(traps: &mut Vec<SemanticTrap>, id: &str, family: &str, input: Value, reason: &str) {
    traps.push(SemanticTrap {
        id: id.to_owned(),
        family: family.to_owned(),
        input,
        reason: reason.to_owned(),
    });
}

pub fn generate(language: &str) -> Result<TrapSuite, String> {
    let lang = language.to_ascii_lowercase();
    if !matches!(
        lang.as_str(),
        "js" | "javascript"
            | "ts"
            | "typescript"
            | "python"
            | "go"
            | "java"
            | "ruby"
            | "c"
            | "cpp"
            | "c++"
            | "php"
            | "csharp"
            | "c#"
    ) {
        return Err(format!(
            "semantic traps do not support language: {language}"
        ));
    }
    let js = matches!(lang.as_str(), "js" | "javascript" | "ts" | "typescript");
    let mut traps = Vec::new();

    for (id, value, reason) in [
        ("empty", "", "empty string boundary"),
        ("space", "   ", "whitespace and trimming"),
        ("ascii-case", "iI", "ASCII case mapping"),
        ("turkish-i", "İıiI", "locale-dependent case folding"),
        (
            "german-sharp-s",
            "Straße",
            "Unicode case folding changes length",
        ),
        ("greek-sigma", "ΟΣΟΣος", "contextual sigma case folding"),
        (
            "astral",
            "a😀b",
            "UTF-16 code units differ from UTF-8 offsets",
        ),
        (
            "combining",
            "e\u{301}",
            "combining marks versus precomposed characters",
        ),
        (
            "zwj",
            "👩\u{200d}💻",
            "grapheme clusters contain multiple code points",
        ),
        ("bom", "\u{feff}value", "byte order mark in text"),
        ("nul", "a\0b", "embedded NUL"),
        ("newline", "a\r\nb\nc", "line ending distinctions"),
        ("kelvin", "K", "Unicode regex case matching"),
        ("arabic-digits", "١٢٣", "Unicode versus ASCII digit classes"),
        ("nbsp", "a\u{a0}b", "non-ASCII whitespace"),
        ("line-separator", "a\u{2028}b", "Unicode line separators"),
    ] {
        push(&mut traps, id, "string", json!(value), reason);
    }
    for (id, input, reason) in [
        ("zero", json!(0), "numeric zero"),
        (
            "negative-zero",
            json!({"$num":"-0"}),
            "signed zero must not disappear",
        ),
        (
            "int-safe-max",
            json!(9007199254740991_i64),
            "JavaScript safe integer maximum",
        ),
        (
            "int-over-safe",
            json!({"$int":"9007199254740993"}),
            "integers beyond JavaScript's exact double range",
        ),
        (
            "signed-negative",
            json!(-3),
            "division and modulo sign rules",
        ),
        ("float-point-one", json!(0.1), "decimal to binary roundtrip"),
        (
            "float-exponent",
            json!(1.0e21),
            "number formatting exponent boundaries",
        ),
        (
            "nan",
            json!({"$num":"NaN"}),
            "non-finite number not representable in JSON",
        ),
        ("infinity", json!({"$num":"Infinity"}), "positive infinity"),
        (
            "negative-infinity",
            json!({"$num":"-Infinity"}),
            "negative infinity",
        ),
    ] {
        push(&mut traps, id, "number", input, reason);
    }

    for (id, pattern, value, reason) in [
        (
            "regex-word",
            "\\w+",
            "İıKſ١٢٣",
            "ASCII/Unicode word class and case folding differ",
        ),
        (
            "regex-boundary",
            "\\bcat\\b",
            "cat猫 cat",
            "word boundary depends on regex engine",
        ),
        (
            "regex-lookbehind",
            "(?<=a)b",
            "ab",
            "lookbehind unsupported by some Rust regex engines",
        ),
        (
            "regex-backreference",
            "(a)\\1",
            "aa",
            "backreferences are not in the standard Rust regex crate",
        ),
    ] {
        push(
            &mut traps,
            id,
            "regex",
            json!({"pattern":pattern,"text":value}),
            reason,
        );
    }
    if js {
        push(
            &mut traps,
            "js-undefined",
            "js-unique",
            json!({"$undefined":true}),
            "undefined is distinct from null",
        );
        push(
            &mut traps,
            "js-lone-high-surrogate",
            "js-unique",
            json!({"$utf16":[55296]}),
            "unpaired UTF-16 high surrogate is not a Rust scalar value",
        );
        push(
            &mut traps,
            "js-lone-low-surrogate",
            "js-unique",
            json!({"$utf16":[56320]}),
            "unpaired UTF-16 low surrogate is not a Rust scalar value",
        );
        push(
            &mut traps,
            "js-bigint",
            "js-unique",
            json!({"$bigint":"9007199254740993"}),
            "big integers cannot roundtrip through floating JSON numbers",
        );
        push(
            &mut traps,
            "js-ordered-map",
            "js-unique",
            json!({"$map":[["b",2],["a",1]]}),
            "Map entries need insertion-order and non-object key semantics",
        );
        push(
            &mut traps,
            "js-numeric-string",
            "js-unique",
            json!(" 0x10 "),
            "JavaScript numeric string coercion",
        );
    }
    Ok(TrapSuite {
        schema: TRAPS_SCHEMA.to_owned(),
        language: lang,
        traps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn identifiers_unique_and_deterministic() {
        let a = generate("javascript").expect("supported");
        let b = generate("javascript").expect("supported");
        assert_eq!(a, b);
        assert!(a.traps.len() > 20);
        let ids: BTreeSet<_> = a.traps.iter().map(|t| &t.id).collect();
        assert_eq!(ids.len(), a.traps.len());
    }

    #[test]
    fn cannot_lose_non_json_values() {
        let js = generate("js").expect("supported");
        assert_eq!(
            js.traps
                .iter()
                .find(|t| t.id == "js-lone-high-surrogate")
                .expect("surrogate")
                .input,
            json!({"$utf16":[55296]})
        );
        assert_eq!(
            js.traps
                .iter()
                .find(|t| t.id == "negative-zero")
                .expect("negative zero")
                .input,
            json!({"$num":"-0"})
        );
    }

    #[test]
    fn language_specific_cases_are_not_silently_shared() {
        let py = generate("python").expect("supported");
        assert!(!py.traps.iter().any(|t| t.id == "js-undefined"));
        assert!(generate("not-a-language").is_err());
    }
}
