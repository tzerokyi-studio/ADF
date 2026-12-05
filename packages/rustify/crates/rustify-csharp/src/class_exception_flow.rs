use serde::{Deserialize, Serialize};

pub const CLASS_EXCEPTION_FLOW_SCHEMA: &str = "rustify/csharp-class-exception-flow@1";
const MAX_NODES: usize = 256;
const MAX_EVENTS: usize = 1024;
const MAX_DEPTH: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum ExceptionStep {
    Effect {
        label: String,
    },
    Return {
        value: i32,
    },
    Throw {
        exception: String,
    },
    Try {
        body: Vec<ExceptionStep>,
        catch: Option<ExceptionCatch>,
        finally: Vec<ExceptionStep>,
    },
    Invoke {
        receiver_effect: String,
        argument_effects: Vec<String>,
        receiver_is_null: bool,
    },
    Construct {
        type_name: String,
        initialization: Vec<ExceptionStep>,
        body: Vec<ExceptionStep>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExceptionCatch {
    pub exception: String,
    pub body: Vec<ExceptionStep>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum ExceptionCompletion {
    Normal,
    Returned(i32),
    Thrown(String),
}

#[derive(Debug, Clone, Serialize)]
pub struct ExceptionFlowTrace {
    pub schema: &'static str,
    pub events: Vec<String>,
    pub completion: ExceptionCompletion,
    pub rust_model_executed: bool,
    pub clr_observed: bool,
    pub source_lowering_verified: bool,
    pub native_ready: bool,
}

fn valid_tag(tag: &str) -> bool {
    !tag.is_empty()
        && tag.len() <= 128
        && tag
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b':'))
}

fn preflight(
    steps: &[ExceptionStep],
    depth: usize,
    in_finally: bool,
    nodes: &mut usize,
) -> Result<(), String> {
    if depth > MAX_DEPTH {
        return Err("nested exceptional control flow exceeds 16 levels".into());
    }
    for step in steps {
        *nodes += 1;
        if *nodes > MAX_NODES {
            return Err("exception script exceeds 256 static steps".into());
        }
        match step {
            ExceptionStep::Effect { label } => {
                if !valid_tag(label) {
                    return Err("effect label is not a bounded canonical identifier".into());
                }
            }
            ExceptionStep::Return { .. } if in_finally => {
                return Err("return from finally is forbidden by the bounded C# model".into());
            }
            ExceptionStep::Return { .. } => {}
            ExceptionStep::Throw { exception } => {
                if !valid_tag(exception) {
                    return Err("exception identity must be a bounded exact tag".into());
                }
            }
            ExceptionStep::Try {
                body,
                catch,
                finally,
            } => {
                if catch.is_none() && finally.is_empty() {
                    return Err("try needs an explicit catch or nonempty finally".into());
                }
                preflight(body, depth + 1, in_finally, nodes)?;
                if let Some(handler) = catch {
                    if !valid_tag(&handler.exception) {
                        return Err("catch type must be an exact canonical tag".into());
                    }
                    preflight(&handler.body, depth + 1, in_finally, nodes)?;
                }
                preflight(finally, depth + 1, true, nodes)?;
            }
            ExceptionStep::Construct {
                type_name,
                initialization,
                body,
            } => {
                if !valid_tag(type_name) {
                    return Err("constructor type name must be canonical".into());
                }
                preflight(initialization, depth + 1, false, nodes)?;
                preflight(body, depth + 1, false, nodes)?;
            }
            ExceptionStep::Invoke {
                receiver_effect,
                argument_effects,
                ..
            } => {
                if !valid_tag(receiver_effect)
                    || argument_effects.len() > 32
                    || !argument_effects.iter().all(|tag| valid_tag(tag))
                {
                    return Err("call effects need at most 32 canonical argument tags".into());
                }
            }
        }
    }
    Ok(())
}

fn append(events: &mut Vec<String>, event: String) -> Result<(), String> {
    if events.len() >= MAX_EVENTS {
        return Err("exception flow exceeds 1024 observed events".into());
    }
    events.push(event);
    Ok(())
}

fn run(steps: &[ExceptionStep], events: &mut Vec<String>) -> Result<ExceptionCompletion, String> {
    for step in steps {
        let completion = match step {
            ExceptionStep::Effect { label } => {
                append(events, format!("effect:{label}"))?;
                ExceptionCompletion::Normal
            }
            ExceptionStep::Return { value } => ExceptionCompletion::Returned(*value),
            ExceptionStep::Throw { exception } => ExceptionCompletion::Thrown(exception.clone()),
            ExceptionStep::Construct {
                type_name,
                initialization,
                body,
            } => {
                append(events, format!("construct:begin:{type_name}"))?;
                let initialized = run(initialization, events)?;
                let complete = if initialized == ExceptionCompletion::Normal {
                    run(body, events)?
                } else {
                    initialized
                };
                match &complete {
                    ExceptionCompletion::Normal => {
                        append(events, format!("construct:publish:{type_name}"))?
                    }
                    _ => append(events, format!("construct:fault:{type_name}"))?,
                }
                complete
            }
            ExceptionStep::Invoke {
                receiver_effect,
                argument_effects,
                receiver_is_null,
            } => {
                append(events, format!("receiver:{receiver_effect}"))?;
                for arg in argument_effects {
                    append(events, format!("argument:{arg}"))?;
                }
                if *receiver_is_null {
                    ExceptionCompletion::Thrown("System.NullReferenceException".into())
                } else {
                    append(events, "invoke:bound_method".into())?;
                    ExceptionCompletion::Normal
                }
            }
            ExceptionStep::Try {
                body,
                catch,
                finally,
            } => {
                let mut prior = run(body, events)?;
                if let (ExceptionCompletion::Thrown(kind), Some(handler)) = (&prior, catch) {
                    if *kind == handler.exception {
                        append(events, format!("catch:{}", handler.exception))?;
                        prior = run(&handler.body, events)?;
                    }
                }
                let cleanup = run(finally, events)?;
                if cleanup == ExceptionCompletion::Normal {
                    prior
                } else {
                    cleanup
                }
            }
        };
        if completion != ExceptionCompletion::Normal {
            return Ok(completion);
        }
    }
    Ok(ExceptionCompletion::Normal)
}

pub fn replay_class_exception_flow(steps: &[ExceptionStep]) -> Result<ExceptionFlowTrace, String> {
    let mut nodes = 0;
    preflight(steps, 0, false, &mut nodes)?;
    if nodes == 0 {
        return Err("empty exception model has no execution contract".into());
    }
    let mut events = Vec::new();
    let completion = run(steps, &mut events)?;
    Ok(ExceptionFlowTrace {
        schema: CLASS_EXCEPTION_FLOW_SCHEMA,
        events,
        completion,
        rust_model_executed: true,
        clr_observed: false,
        source_lowering_verified: false,
        native_ready: false,
    })
}
