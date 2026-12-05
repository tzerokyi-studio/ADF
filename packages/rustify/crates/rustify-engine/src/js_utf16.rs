
fn push_code_point(out: &mut Vec<u16>, value: u32) -> Result<(), String> {
    if (0xD800..=0xDFFF).contains(&value) {
        out.push(value as u16);
        return Ok(());
    }
    let ch = char::from_u32(value).ok_or("Unicode code point exceeds U+10FFFF")?;
    let mut buf = [0u16; 2];
    out.extend_from_slice(ch.encode_utf16(&mut buf));
    Ok(())
}

fn read_hex<I>(chars: &mut std::iter::Peekable<I>, count: usize) -> Result<u32, String>
where
    I: Iterator<Item = char>,
{
    let mut value = 0u32;
    for _ in 0..count {
        let digit = chars
            .next()
            .and_then(|ch| ch.to_digit(16))
            .ok_or("invalid or truncated hexadecimal escape")?;
        value = (value << 4) | digit;
    }
    Ok(value)
}

fn decode_body(raw: &str, template: bool) -> Result<Vec<u16>, String> {
    let mut chars = raw.chars().peekable();
    let mut units = Vec::new();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            let escape = chars.next().ok_or("trailing backslash in string literal")?;
            match escape {
                '0' => {
                    if chars.peek().is_some_and(char::is_ascii_digit) {
                        return Err("legacy octal/decimal escapes are blocked".into());
                    }
                    units.push(0);
                }
                '1'..='9' => return Err("legacy decimal escapes are blocked".into()),
                'b' => units.push(8),
                'f' => units.push(12),
                'n' => units.push(10),
                'r' => units.push(13),
                't' => units.push(9),
                'v' => units.push(11),
                'x' => units.push(read_hex(&mut chars, 2)? as u16),
                'u' => {
                    let value = if chars.peek() == Some(&'{') {
                        chars.next();
                        let mut digits = 0usize;
                        let mut value = 0u32;
                        loop {
                            let current =
                                chars.next().ok_or("unclosed Unicode code point escape")?;
                            if current == '}' {
                                break;
                            }
                            let digit = current
                                .to_digit(16)
                                .ok_or("invalid Unicode code point hex")?;
                            digits += 1;
                            if digits > 6 {
                                return Err("Unicode code point escape too long".into());
                            }
                            value = (value << 4) | digit;
                        }
                        if digits == 0 {
                            return Err("empty Unicode code point escape".into());
                        }
                        value
                    } else {
                        read_hex(&mut chars, 4)?
                    };
                    push_code_point(&mut units, value)?;
                }
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                }
                '\n' | '\u{2028}' | '\u{2029}' => {
                }
                other => {
                    if other.is_control() {
                        return Err("unsupported escaped control character".into());
                    }
                    push_code_point(&mut units, other as u32)?;
                }
            }
        } else {
            if ch == '\0' || (ch.is_control() && !template) {
                return Err("raw control character in JavaScript string literal".into());
            }
            if !template && matches!(ch, '\n' | '\r' | '\u{2028}' | '\u{2029}') {
                return Err("raw line terminator in JavaScript string literal".into());
            }
            if template && ch == '\r' {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                units.push(10);
            } else {
                push_code_point(&mut units, ch as u32)?;
            }
        }
    }
    Ok(units)
}

pub(crate) fn decode_quoted_literal(source: &str) -> Result<Vec<u16>, String> {
    let quote = source.chars().next().ok_or("empty JS string source")?;
    if quote != '\'' && quote != '"' {
        return Err("expected a single- or double-quoted JS string".into());
    }
    let raw = source
        .strip_prefix(quote)
        .and_then(|s| s.strip_suffix(quote))
        .ok_or("unclosed JS string literal")?;
    decode_body(raw, false)
}

pub(crate) fn decode_no_substitution_template(source: &str) -> Result<Vec<u16>, String> {
    let marker = char::from(0x60u8);
    let raw = source
        .strip_prefix(marker)
        .and_then(|s| s.strip_suffix(marker))
        .ok_or("malformed template source boundaries")?;
    decode_body(raw, true)
}

pub(crate) fn decode_template_chunk(raw: &str) -> Result<Vec<u16>, String> {
    decode_body(raw, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_escape_code_units_preserve_lone_surrogates_and_pairs() {
        assert_eq!(decode_quoted_literal(r#""\uD800""#).unwrap(), vec![0xD800]);
        assert_eq!(decode_quoted_literal(r#""\uDC00""#).unwrap(), vec![0xDC00]);
        assert_eq!(
            decode_quoted_literal(r#""\uD83D\uDC08""#).unwrap(),
            vec![0xD83D, 0xDC08]
        );
        assert_eq!(
            decode_quoted_literal(r#""\u{1F408}""#).unwrap(),
            vec![0xD83D, 0xDC08]
        );
        assert_eq!(
            decode_quoted_literal(r#""\u{D800}""#).unwrap(),
            vec![0xD800]
        );
    }

    #[test]
    fn hex_null_identity_and_basic_escapes_keep_exact_units() {
        assert_eq!(
            decode_quoted_literal(r#""\x41\0\n\t\v\b\f\r""#).unwrap(),
            vec![65, 0, 10, 9, 11, 8, 12, 13]
        );
        assert_eq!(decode_quoted_literal(r#""\q\/""#).unwrap(), vec![113, 47]);
        assert_eq!(
            decode_quoted_literal("'안녕 🐈'").unwrap(),
            "안녕 🐈".encode_utf16().collect::<Vec<_>>()
        );
    }

    #[test]
    fn line_continuations_and_template_line_endings() {
        assert_eq!(decode_quoted_literal("'a\\\r\nb'").unwrap(), vec![97, 98]);
        assert_eq!(decode_quoted_literal("'a\\\nb'").unwrap(), vec![97, 98]);
        assert!(decode_no_substitution_template("").is_err());
        let marker = char::from(0x60u8);
        let source = format!("{marker}a\r\nb{marker}");
        assert_eq!(
            decode_no_substitution_template(&source).unwrap(),
            vec![97, 10, 98]
        );
    }

    #[test]
    fn truncated_invalid_and_legacy_sequences_are_blocked() {
        for source in [
            r#""\xG0""#,
            r#""\x0""#,
            r#""\u123""#,
            r#""\u{110000}""#,
            r#""\u{}""#,
            r#""\u{1234567}""#,
            r#""\1""#,
            r#""\08""#,
            r#""\9""#,
            r#""end\""#,
        ] {
            assert!(
                decode_quoted_literal(source).is_err(),
                "bad sequence: {source}"
            );
        }
    }
}
