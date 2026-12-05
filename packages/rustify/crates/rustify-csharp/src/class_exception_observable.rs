use crate::{
    ClassExceptionSourceReport, CsharpSourceUnit, ExceptionCompletion,
    lower_class_exception_source, replay_class_exception_flow,
};
use serde::Serialize;

pub const CLASS_EXCEPTION_OBSERVABLE_PROTOCOL: &str = "rustify/csharp-exception-observable@1";
pub const CLASS_EXCEPTION_ORACLE_SCHEMA: &str = "rustify/csharp-exception-oracle-package@1";
pub const CLASS_EXCEPTION_OBSERVABLE_PARITY_SCHEMA: &str =
    "rustify/csharp-exception-observable-parity@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassExceptionOracleBundle {
    pub schema: &'static str,
    pub source_fingerprint: String,
    pub original_source: String,
    pub original_harness_source: String,
    pub oracle_project_source: String,
    pub expected_model_stdout: String,
    pub package_generated: bool,
    pub clr_executed: bool,
    pub clr_origin_authenticated: bool,
    pub generated_rust_compiled: bool,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassExceptionObservableParity {
    pub schema: &'static str,
    pub source_fingerprint: String,
    pub source_model_replayed: bool,
    pub supplied_clr_matches_source_model: bool,
    pub mismatches: Vec<String>,
    pub caller_supplied_origin_label_only: bool,
    pub clr_origin_authenticated: bool,
    pub independent_clr_parity_verified: bool,
    pub native_ready: bool,
}

fn terminal(completion: &ExceptionCompletion) -> String {
    match completion {
        ExceptionCompletion::Normal => "normal".into(),
        ExceptionCompletion::Returned(value) => format!("return:{value}"),
        ExceptionCompletion::Thrown(tag) => format!("throw:{tag}"),
    }
}

#[must_use]
pub fn expected_exception_observable_stdout(
    report: &ClassExceptionSourceReport,
    origin: &str,
) -> Option<String> {
    if !matches!(origin, "clr" | "rust_model" | "native")
        || !report.bounded_ast_lowered
        || !report.source_fingerprint.starts_with("fnv1a64-v1:")
    {
        return None;
    }
    let mut output = format!(
        "{CLASS_EXCEPTION_OBSERVABLE_PROTOCOL}|{}|{origin}\n",
        report.source_fingerprint,
    );
    for event in &report.trace.events {
        if let Some(label) = event.strip_prefix("effect:") {
            if label.is_empty()
                || label.len() > 128
                || !label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b':'))
            {
                return None;
            }
            let index = output.lines().count() - 1;
            output.push_str(&format!("{index}|effect:{label}\n"));
        }
    }
    output.push_str(&format!(
        "completion|{}\n",
        terminal(&report.trace.completion),
    ));
    Some(output)
}

#[must_use]
pub fn compare_class_exception_observable_stdout(
    report: &ClassExceptionSourceReport,
    supplied_clr: &str,
) -> ClassExceptionObservableParity {
    let mut mismatches = Vec::new();
    let source_model_replayed = replay_class_exception_flow(&report.steps)
        .as_ref()
        .is_ok_and(|trace| {
            trace.events == report.trace.events
                && trace.completion == report.trace.completion
                && !trace.clr_observed
                && !trace.native_ready
        });
    if !source_model_replayed {
        mismatches.push("recorded source trace diverges from Rust-only model".into());
    }
    let expected = expected_exception_observable_stdout(report, "clr");
    let supplied_clr_matches_source_model =
        source_model_replayed && expected.as_deref() == Some(supplied_clr);
    if !supplied_clr_matches_source_model {
        mismatches.push("supplied CLR recording differs from observable projection".into());
    }
    ClassExceptionObservableParity {
        schema: CLASS_EXCEPTION_OBSERVABLE_PARITY_SCHEMA,
        source_fingerprint: report.source_fingerprint.clone(),
        source_model_replayed,
        supplied_clr_matches_source_model,
        mismatches,
        caller_supplied_origin_label_only: true,
        clr_origin_authenticated: false,
        independent_clr_parity_verified: false,
        native_ready: false,
    }
}

pub fn build_class_exception_oracle_package(
    unit: &CsharpSourceUnit,
    report: &ClassExceptionSourceReport,
) -> Result<ClassExceptionOracleBundle, String> {
    let fresh = lower_class_exception_source(
        unit,
        &report.class_name,
        &report.member_name,
        report.member_kind == "constructor",
    )?;
    if fresh.source_fingerprint != report.source_fingerprint
        || fresh.qualified_class_name != report.qualified_class_name
        || fresh.steps != report.steps
        || fresh.trace.events != report.trace.events
        || fresh.trace.completion != report.trace.completion
    {
        return Err("oracle source, selected member or model steps no longer match".into());
    }
    let expected = expected_exception_observable_stdout(report, "rust_model")
        .ok_or("noncanonical source model output")?;
    let qualified = &report.qualified_class_name;
    if qualified.is_empty()
        || qualified.len() > 256
        || !qualified
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.'))
    {
        return Err("unresolved original C# namespace/class binding".into());
    }
    let invocation = if report.member_kind == "constructor" {
        format!("_ = new global::{qualified}();")
    } else if report.member_kind == "static_method" {
        format!(
            "result = \"return:\" + global::{qualified}.{}().ToString(global::System.Globalization.CultureInfo.InvariantCulture);",
            report.member_name,
        )
    } else {
        return Err("unsupported selected member kind for CLR oracle".into());
    };
    let template = r#"// C5.58: UNEXECUTED isolated CLR oracle. Copy of original input is unchanged.
// Run only in an explicitly authorized disposable, offline C# environment.
internal static class RustifyCsharpExceptionOracle
{
    private static int Main()
    {
        var previous = global::System.Console.Out;
        var captured = new global::System.IO.StringWriter(
            global::System.Globalization.CultureInfo.InvariantCulture);
        string result = "normal";
        try
        {
            global::System.Console.SetOut(captured);
            try
            {
                __SOURCE_INVOCATION__
            }
            catch (global::System.Exception exception)
            {
                result = "throw:" + exception.GetType().FullName;
            }
        }
        finally
        {
            global::System.Console.SetOut(previous);
        }

        string observed = captured.ToString().Replace("\r\n", "\n");
        if (observed.Length > 32768
            || (observed.Length > 0 && !observed.EndsWith("\n",
                global::System.StringComparison.Ordinal)))
        {
            global::System.Console.Error.WriteLine("noncanonical or oversized source output");
            return 3;
        }
        var lines = observed.Split('\n');
        for (int index = 0; index < lines.Length - 1; index++)
        {
            string label = lines[index];
            if (label.Length == 0 || label.Length > 128)
            {
                global::System.Console.Error.WriteLine("empty/oversized source marker");
                return 4;
            }
            foreach (char item in label)
            {
                if (!((item >= 'A' && item <= 'Z')
                    || (item >= 'a' && item <= 'z')
                    || (item >= '0' && item <= '9')
                    || item == '_' || item == ':' || item == '.'))
                {
                    global::System.Console.Error.WriteLine("unexpected source marker");
                    return 5;
                }
            }
        }
        global::System.Console.WriteLine("__SOURCE_PROTOCOL__|__SOURCE_FINGERPRINT__|clr");
        for (int index = 0; index < lines.Length - 1; index++)
        {
            global::System.Console.WriteLine(
                index.ToString(global::System.Globalization.CultureInfo.InvariantCulture)
                + "|effect:" + lines[index]);
        }
        global::System.Console.WriteLine("completion|" + result);
        return 0;
    }
}
"#;
    let original_harness_source = template
        .replace("__SOURCE_INVOCATION__", &invocation)
        .replace("__SOURCE_PROTOCOL__", CLASS_EXCEPTION_OBSERVABLE_PROTOCOL)
        .replace("__SOURCE_FINGERPRINT__", &report.source_fingerprint);
    let oracle_project_source = r#"<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net8.0</TargetFramework>
    <EnableDefaultCompileItems>false</EnableDefaultCompileItems>
    <StartupObject>RustifyCsharpExceptionOracle</StartupObject>
    <Nullable>enable</Nullable>
  </PropertyGroup>
  <ItemGroup>
    <Compile Include="OriginalSource.cs" />
    <Compile Include="OriginalHarness.cs" />
  </ItemGroup>
</Project>
"#;
    Ok(ClassExceptionOracleBundle {
        schema: CLASS_EXCEPTION_ORACLE_SCHEMA,
        source_fingerprint: report.source_fingerprint.clone(),
        original_source: unit.content.clone(),
        original_harness_source,
        oracle_project_source: oracle_project_source.into(),
        expected_model_stdout: expected,
        package_generated: true,
        clr_executed: false,
        clr_origin_authenticated: false,
        generated_rust_compiled: false,
        native_ready: false,
    })
}
