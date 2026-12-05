use crate::{ClassExceptionSourceReport, ExceptionCompletion, replay_class_exception_flow};
use serde::Serialize;

pub const CLASS_EXCEPTION_SOURCE_PARITY_SCHEMA: &str =
    "rustify/csharp-class-exception-source-parity@1";
pub const CLASS_EXCEPTION_SOURCE_PROTOCOL: &str = "rustify/csharp-exception-source@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassExceptionSourceParityReport {
    pub schema: &'static str,
    pub source_fingerprint: String,
    pub modeled_event_count: usize,
    pub source_replay_consistent: bool,
    pub supplied_clr_matches_model: bool,
    pub supplied_native_matches_model: bool,
    pub pair_observations_match: bool,
    pub discrepancies: Vec<String>,
    pub clr_origin_authenticated: bool,
    pub native_origin_authenticated: bool,
    pub independent_clr_parity_verified: bool,
    pub native_ready: bool,
}

fn completion_token(completion: &ExceptionCompletion) -> String {
    match completion {
        ExceptionCompletion::Normal => "normal".into(),
        ExceptionCompletion::Returned(value) => format!("return:{value}"),
        ExceptionCompletion::Thrown(exception) => format!("throw:{exception}"),
    }
}

#[must_use]
pub fn expected_exception_source_stdout(
    source: &ClassExceptionSourceReport,
    origin: &str,
) -> Option<String> {
    if !matches!(origin, "clr" | "native")
        || !source.bounded_ast_lowered
        || !source.source_fingerprint.starts_with("fnv1a64-v1:")
        || source.trace.events.len() > 1024
    {
        return None;
    }
    let mut output = format!(
        "{CLASS_EXCEPTION_SOURCE_PROTOCOL}|{}|{origin}\n",
        source.source_fingerprint,
    );
    for (index, event) in source.trace.events.iter().enumerate() {
        if event.is_empty()
            || event.len() > 256
            || !event
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b':'))
        {
            return None;
        }
        output.push_str(&format!("{index}|{event}\n"));
    }
    output.push_str(&format!(
        "completion|{}\n",
        completion_token(&source.trace.completion),
    ));
    Some(output)
}

#[must_use]
pub fn compare_class_exception_source_stdout(
    source: &ClassExceptionSourceReport,
    clr_stdout: &str,
    native_stdout: &str,
) -> ClassExceptionSourceParityReport {
    let mut discrepancies = Vec::new();
    let replay = replay_class_exception_flow(&source.steps);
    let source_replay_consistent = replay.as_ref().is_ok_and(|trace| {
        trace.events == source.trace.events
            && trace.completion == source.trace.completion
            && trace.rust_model_executed
            && !trace.clr_observed
            && !trace.native_ready
    });
    if !source_replay_consistent {
        discrepancies.push("source trace does not match current Rust-only replay".into());
    }
    let expected_clr = expected_exception_source_stdout(source, "clr");
    let expected_native = expected_exception_source_stdout(source, "native");
    let supplied_clr_matches_model =
        source_replay_consistent && expected_clr.as_deref() == Some(clr_stdout);
    let supplied_native_matches_model =
        source_replay_consistent && expected_native.as_deref() == Some(native_stdout);
    if !supplied_clr_matches_model {
        discrepancies.push("supplied CLR-labeled recording differs from modeled trace".into());
    }
    if !supplied_native_matches_model {
        discrepancies.push("supplied native-labeled recording differs from modeled trace".into());
    }
    ClassExceptionSourceParityReport {
        schema: CLASS_EXCEPTION_SOURCE_PARITY_SCHEMA,
        source_fingerprint: source.source_fingerprint.clone(),
        modeled_event_count: source.trace.events.len(),
        source_replay_consistent,
        supplied_clr_matches_model,
        supplied_native_matches_model,
        pair_observations_match: supplied_clr_matches_model && supplied_native_matches_model,
        discrepancies,
        clr_origin_authenticated: false,
        native_origin_authenticated: false,
        independent_clr_parity_verified: false,
        native_ready: false,
    }
}
