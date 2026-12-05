use rustify_engine::structured::{emit_native, lower_typed_ts};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        loop {
            let path = std::env::temp_dir().join(format!(
                "adf-r3-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot create scratch: {error}"),
            }
        }
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn verify(path: &str, source: &str, expected: &str) {
    let report = lower_typed_ts(path, source);
    assert!(report.complete(), "{:?}", report.blockers);
    let mut generated = emit_native(&report).expect("native emission");
    generated.push_str(expected);
    let work = Scratch::new();
    let file = work.0.join("native.rs");
    let binary = work.0.join(if cfg!(windows) {
        "native.exe"
    } else {
        "native"
    });
    fs::write(&file, generated).expect("write owned native fixture");
    let build = Command::new("rustc")
        .args(["--edition=2024", "--test", "-D", "warnings"])
        .arg(&file)
        .arg("-o")
        .arg(&binary)
        .output()
        .expect("compile generated native fixture");
    assert!(
        build.status.success(),
        "{path}: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(binary)
        .output()
        .expect("execute generated fixture");
    assert!(
        run.status.success(),
        "{path}: {} {}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn general_native_contract() {
    verify(
        "typed-r3-general.ts",
        include_str!("../../../fixtures/translate/typed-r3-general.ts"),
        r#"
#[cfg(test)]
mod r3_general_contracts {
    use super::*;

    fn units(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    #[test]
    fn proven_local_own_fields_and_ordered_builtin_projections() {
        assert_eq!(objectNumber(), 7.0);
        assert_eq!(objectText(), vec![0xD800_u16]);
        assert!(ownBoolean());
        assert_eq!(ownKeys(), vec![units("alpha"), units("beta")]);
        assert_eq!(ownValues(), vec![1.0_f64, 2.0_f64]);
        assert!(ownFlag());
        assert!(!ownMissing());
    }

    #[test]
    fn numeric_aggregates_propagate_nan_and_preserve_signed_zero() {
        assert_eq!(strictRound(-0.0).to_bits(), (-0.0_f64).to_bits());
        assert_eq!(strictRound(-0.5).to_bits(), (-0.0_f64).to_bits());
        assert_eq!(strictRound(-1.5), -1.0);
        assert_eq!(strictRound(1.5), 2.0);
        assert_eq!(strictRound(4_503_599_627_370_496.0), 4_503_599_627_370_496.0);
        assert!(strictRound(f64::NAN).is_nan());
        assert_eq!(strictMax(-0.0, 0.0, -0.0).to_bits(), 0.0_f64.to_bits());
        assert_eq!(strictMin(0.0, -0.0, 0.0).to_bits(), (-0.0_f64).to_bits());
        assert!(strictMax(f64::NAN, 1.0, 2.0).is_nan());
        assert!(strictMin(1.0, 2.0, f64::NAN).is_nan());
        assert_eq!(strictMax(1.0, 2.0, 3.0), 3.0);
        assert_eq!(strictMin(1.0, 2.0, 3.0), 1.0);
        assert_eq!(emptyMax(), f64::NEG_INFINITY);
        assert_eq!(emptyMin(), f64::INFINITY);
    }

    #[test]
    fn number_predicates_do_not_coerce_dynamic_values() {
        assert!(isFiniteNumber(2.5));
        assert!(!isFiniteNumber(f64::INFINITY));
        assert!(isNaNNumber(f64::NAN));
        assert!(!isNaNNumber(0.0));
        assert!(isIntegerNumber(-0.0));
        assert!(!isIntegerNumber(1.5));
        assert!(!isIntegerNumber(f64::INFINITY));
        assert!(isSafeNumber(9_007_199_254_740_991.0));
        assert!(!isSafeNumber(9_007_199_254_740_992.0));
        assert!(!isSafeNumber(f64::NAN));
    }

    #[test]
    fn unlabeled_loop_jumps_and_terminal_switch_breaks() {
        assert_eq!(whileJumps(10.0), 13.0);
        assert_eq!(whileJumps(1.0), 1.0);
        assert_eq!(whileJumps(0.0), 0.0);
        assert_eq!(doBreak(10.0), 3.0);
        assert_eq!(doBreak(0.0), 1.0);
        assert_eq!(forBreak(5.0), 3.0);
        assert_eq!(forOfJumps(), 4.0);
        assert_eq!(directDoBreak(0.0), 0.0);
        assert_eq!(directDoBreak(5.0), 5.0);
        assert_eq!(directForOfBreak(), 0.0);
        assert_eq!(directForOfContinue(), 0.0);
        assert_eq!(switchBreak(1.0), 5.0);
        assert_eq!(switchBreak(2.0), 8.0);
        assert_eq!(switchBreak(f64::NAN), 13.0);
        assert_eq!(switchNoDefault(1.0), units("one"));
        assert_eq!(switchNoDefault(4.0), units("other"));
    }
}
"#,
    );
}

#[test]
fn nullable_native_contract() {
    verify(
        "typed-r3-nullable.ts",
        include_str!("../../../fixtures/translate/typed-r3-nullable.ts"),
        r#"
#[cfg(test)]
mod native_nullable_contracts {
    use super::*;
    fn units(value: &str) -> Vec<u16> {
        value.encode_utf16().collect()
    }

    #[test]
    fn number_nullish_observes_some_zero_not_truthiness() {
        assert_eq!(fallbackNumber(Some(0.0)), 0.0);
        assert_eq!(fallbackNumber(Some(-0.0)).to_bits(), (-0.0_f64).to_bits());
        assert!(fallbackNumber(Some(f64::NAN)).is_nan());
        assert_eq!(fallbackNumber(None), 7.0);
        assert_eq!(noneIsSeven(), 7.0);
        assert_eq!(nativeOptionSome(), Some(12.0));
        assert_eq!(nativeOptionNone(), None);
        assert_eq!(reassignNullable(false), 4.0);
        assert_eq!(reassignNullable(true), 20.0);
        assert_eq!(ownLengthField(), 31.0);
    }

    #[test]
    fn strings_and_booleans_preserve_exact_optional_values() {
        assert_eq!(fallbackText(None), vec![0xD800_u16]);
        assert_eq!(fallbackText(Some(units("🐈"))), units("🐈"));
        assert_eq!(fallbackBoolean(None), true);
        assert_eq!(fallbackBoolean(Some(false)), false);
        assert_eq!(reuseNullable(None), units("없음"));
        assert_eq!(reuseNullable(Some(vec![0xD800_u16])), vec![0xD800_u16]);
    }

    #[test]
    fn typeof_preserves_null_object_and_defined_primitive_categories() {
        assert_eq!(typeOfMaybe(None), units("object"));
        assert_eq!(typeOfMaybe(Some(0.0)), units("number"));
        assert_eq!(typeOfPrimitive(false), units("boolean"));
        assert_eq!(typeOfText(units("가")), units("string"));
        assert_eq!(typeOfArray(vec![2.0]), units("object"));
        assert_eq!(typeOfOwnObject(), units("object"));
        assert_eq!(typeOfNull(), units("object"));
        assert_eq!(typeOfUndefined(), units("undefined"));
    }
}
"#,
    );
}

#[test]
fn lambda_native_contract() {
    verify(
        "typed-r3-lambda.ts",
        include_str!("../../../fixtures/translate/typed-r3-lambda.ts"),
        r#"
#[cfg(test)]
mod native_arrow_contracts {
    use super::*;
    fn units(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn typed_lambda_calls_keep_order_and_native_values() {
        assert_eq!(twice(2.5), 5.0);
        assert_eq!(calc(3.0), 10.0);
        assert_eq!(calc(-1.0), -2.0);
        assert_eq!(select(2.0), units("양수"));
        assert_eq!(select(0.0), units("기타"));
        assert_eq!(negate(true), false);
        assert_eq!(negate(false), true);
        assert_eq!(greeting(units("가")), units("가🐈"));
        assert_eq!(fixed(), 42.0);
        assert_eq!(blockBody(4.0), 16.0);
    }
}
"#,
    );
}

#[test]
fn array_callbacks_native_contract() {
    verify(
        "typed-r3-array-callbacks.ts",
        include_str!("../../../fixtures/translate/typed-r3-array-callbacks.ts"),
        r#"
#[cfg(test)]
mod native_callback_contracts {
    use super::*;

    fn u(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn native_map_and_filter_keep_dense_order_and_types() {
        assert_eq!(mapNumbers(), vec![2.0, 4.0, 6.0]);
        assert_eq!(mapToBoolean(), vec![true, false, false, true]);
        assert_eq!(filterNumbers(), vec![3.0, 4.0, 5.0]);
        assert_eq!(filterBoolean(), vec![true, true]);
        assert_eq!(mapStrings(), vec![u("가!"), u("나!"), u("🐈!")]);
        assert_eq!(filterStrings(), vec![u("🐈"), u("한국")]);
        assert_eq!(mapEmpty(), Vec::<f64>::new());
        assert!(everyPositive());
        assert!(someNegative());
        assert!(everyEmpty());
        assert!(!someEmpty());
        assert_eq!(reduceSum(), 10.0);
        assert_eq!(reduceString(), u("가나🐈"));
        assert_eq!(reduceEmpty(), 10.0);
    }
}
"#,
    );
}
