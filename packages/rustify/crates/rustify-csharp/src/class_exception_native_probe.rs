use crate::{
    CLASS_EXCEPTION_OBSERVABLE_PROTOCOL, ClassExceptionSourceReport, ExceptionStep,
    expected_exception_observable_stdout, replay_class_exception_flow,
};
use serde::Serialize;

pub const CLASS_EXCEPTION_NATIVE_PROBE_SCHEMA: &str =
    "rustify/csharp-class-exception-native-probe@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassExceptionNativeProbe {
    pub schema: &'static str,
    pub source_fingerprint: String,
    pub native_source: String,
    pub expected_native_stdout: String,
    pub source_lowering_bound: bool,
    pub native_source_generated: bool,
    pub rust_compiler_executed: bool,
    pub native_probe_executed: bool,
    pub original_clr_executed: bool,
    pub clr_parity_verified: bool,
    pub native_class_emitter_ready: bool,
}

fn emit_block(
    steps: &[ExceptionStep],
    definitions: &mut String,
    next_id: &mut usize,
) -> Result<String, String> {
    if *next_id >= 1024 {
        return Err("native probe would exceed 1024 generated blocks".into());
    }
    let id = *next_id;
    *next_id += 1;
    let function = format!("run_{id}");
    let mut statements = String::new();
    for (index, step) in steps.iter().enumerate() {
        match step {
            ExceptionStep::Effect { label } => {
                let event = format!("effect:{label}");
                statements.push_str(&format!("    events.push({event:?});\n"));
            }
            ExceptionStep::Return { value } => {
                statements.push_str(&format!(
                    "    let value_{index} = Completion::Returned({value}_i32);\n    if !matches!(value_{index}, Completion::Normal) {{ return value_{index}; }}\n",
                ));
            }
            ExceptionStep::Throw { exception } => {
                statements.push_str(&format!(
                    "    let value_{index} = Completion::Thrown({exception:?});\n    if !matches!(value_{index}, Completion::Normal) {{ return value_{index}; }}\n",
                ));
            }
            ExceptionStep::Try {
                body,
                catch,
                finally,
            } => {
                let body_name = emit_block(body, definitions, next_id)?;
                let cleanup_name = emit_block(finally, definitions, next_id)?;
                statements.push_str(&format!("    let prior_{index} = {body_name}(events);\n",));
                if let Some(handler) = catch {
                    let handler_name = emit_block(&handler.body, definitions, next_id)?;
                    let event = format!("catch:{}", handler.exception);
                    statements.push_str(&format!(
                        "    let should_catch_{index} = matches!(&prior_{index}, Completion::Thrown(kind) if *kind == {exception:?});\n    let prior_{index} = if should_catch_{index} {{\n        events.push({event:?});\n        {handler_name}(events)\n    }} else {{ prior_{index} }};\n",
                        exception = handler.exception,
                    ));
                }
                statements.push_str(&format!(
                    "    let cleanup_{index} = {cleanup_name}(events);\n    let joined_{index} = if matches!(cleanup_{index}, Completion::Normal) {{ prior_{index} }} else {{ cleanup_{index} }};\n    if !matches!(joined_{index}, Completion::Normal) {{ return joined_{index}; }}\n",
                ));
            }
            ExceptionStep::Construct {
                type_name,
                initialization,
                body,
            } => {
                let initializers = emit_block(initialization, definitions, next_id)?;
                let constructor = emit_block(body, definitions, next_id)?;
                let begin = format!("construct:begin:{type_name}");
                let publish = format!("construct:publish:{type_name}");
                let fault = format!("construct:fault:{type_name}");
                statements.push_str(&format!(
                    "    events.push({begin:?});\n    let initial_{index} = {initializers}(events);\n    let state_{index} = if matches!(initial_{index}, Completion::Normal) {{ {constructor}(events) }} else {{ initial_{index} }};\n    if matches!(state_{index}, Completion::Normal) {{\n        events.push({publish:?});\n    }} else {{\n        events.push({fault:?});\n    }}\n    if !matches!(state_{index}, Completion::Normal) {{ return state_{index}; }}\n",
                ));
            }
            ExceptionStep::Invoke { .. } => {
                return Err(
                    "synthetic Invoke order is not source-bound and cannot be emitted".into(),
                );
            }
        }
    }
    definitions.push_str(&format!(
        "#[allow(unused_variables)] // Empty source blocks do not observe any events.\nfn {function}(events: &mut Vec<&'static str>) -> Completion {{\n{statements}    Completion::Normal\n}}\n\n",
    ));
    Ok(function)
}

pub fn emit_class_exception_native_probe(
    report: &ClassExceptionSourceReport,
) -> Result<ClassExceptionNativeProbe, String> {
    if !report.bounded_ast_lowered
        || report.original_csharp_executed
        || report.native_ready
        || !report.source_fingerprint.starts_with("fnv1a64-v1:")
    {
        return Err("exception native probe requires an unverified bound C# source report".into());
    }
    let replay = replay_class_exception_flow(&report.steps)?;
    if replay.events != report.trace.events
        || replay.completion != report.trace.completion
        || !replay.rust_model_executed
    {
        return Err("native source probe refuses a stale or forged model replay".into());
    }
    let expected_native_stdout = expected_exception_observable_stdout(report, "native")
        .ok_or("source observable trace cannot be rendered for native probe")?;
    let mut definitions = String::new();
    let mut counter = 0;
    let entry = emit_block(&report.steps, &mut definitions, &mut counter)?;
    let header = format!(
        "{CLASS_EXCEPTION_OBSERVABLE_PROTOCOL}|{}|native",
        report.source_fingerprint,
    );
    let mut source = String::from(
        "// GENERATED C5.61 RUST EXCEPTION PROBE: no CLR/GC/native-class parity proof.\n\
         #![forbid(unsafe_code)]\n\n\
         #[allow(dead_code)] // Each independently translated source may use a subset.\n\
         enum Completion { Normal, Returned(i32), Thrown(&'static str) }\n\n",
    );
    source.push_str(&definitions);
    source.push_str("fn main() {\n    let mut events = Vec::new();\n");
    source.push_str(&format!("    let completion = {entry}(&mut events);\n"));
    source.push_str(&format!("    println!({header:?});\n"));
    source.push_str(
        r#"    let mut output_index = 0_usize;
    for event in events {
        if let Some(marker) = event.strip_prefix("effect:") {
            println!("{output_index}|effect:{marker}");
            output_index += 1;
        }
    }
    match completion {
        Completion::Normal => println!("completion|normal"),
        Completion::Returned(value) => println!("completion|return:{value}"),
        Completion::Thrown(kind) => println!("completion|throw:{kind}"),
    }
}
"#,
    );
    Ok(ClassExceptionNativeProbe {
        schema: CLASS_EXCEPTION_NATIVE_PROBE_SCHEMA,
        source_fingerprint: report.source_fingerprint.clone(),
        native_source: source,
        expected_native_stdout,
        source_lowering_bound: true,
        native_source_generated: true,
        rust_compiler_executed: false,
        native_probe_executed: false,
        original_clr_executed: false,
        clr_parity_verified: false,
        native_class_emitter_ready: false,
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassExceptionNativeObservableParity {
    pub schema: &'static str,
    pub source_fingerprint: String,
    pub model_replay_consistent: bool,
    pub clr_labeled_matches_model: bool,
    pub native_labeled_matches_model: bool,
    pub pair_observables_match: bool,
    pub mismatches: Vec<String>,
    pub original_clr_origin_authenticated: bool,
    pub native_binary_origin_authenticated: bool,
    pub generated_rust_compiled: bool,
    pub original_to_native_parity_verified: bool,
    pub native_class_emitter_ready: bool,
}

pub const CLASS_EXCEPTION_NATIVE_OBSERVABLE_PARITY_SCHEMA: &str =
    "rustify/csharp-native-exception-observable-parity@1";

#[must_use]
pub fn compare_class_exception_native_observables(
    report: &ClassExceptionSourceReport,
    clr_stdout: &str,
    native_stdout: &str,
) -> ClassExceptionNativeObservableParity {
    let model_replay_consistent = replay_class_exception_flow(&report.steps)
        .as_ref()
        .is_ok_and(|trace| {
            trace.events == report.trace.events
                && trace.completion == report.trace.completion
                && !trace.clr_observed
                && !trace.native_ready
        });
    let clr_expected = expected_exception_observable_stdout(report, "clr");
    let native_expected = expected_exception_observable_stdout(report, "native");
    let clr_labeled_matches_model =
        model_replay_consistent && clr_expected.as_deref() == Some(clr_stdout);
    let native_labeled_matches_model =
        model_replay_consistent && native_expected.as_deref() == Some(native_stdout);
    let mut mismatches = Vec::new();
    if !model_replay_consistent {
        mismatches.push("source AST model and trace are inconsistent".into());
    }
    if !clr_labeled_matches_model {
        mismatches.push("CLR-labeled stdout diverges from original observable contract".into());
    }
    if !native_labeled_matches_model {
        mismatches.push("native-labeled stdout diverges from source observable contract".into());
    }
    ClassExceptionNativeObservableParity {
        schema: CLASS_EXCEPTION_NATIVE_OBSERVABLE_PARITY_SCHEMA,
        source_fingerprint: report.source_fingerprint.clone(),
        model_replay_consistent,
        clr_labeled_matches_model,
        native_labeled_matches_model,
        pair_observables_match: clr_labeled_matches_model && native_labeled_matches_model,
        mismatches,
        original_clr_origin_authenticated: false,
        native_binary_origin_authenticated: false,
        generated_rust_compiled: false,
        original_to_native_parity_verified: false,
        native_class_emitter_ready: false,
    }
}
