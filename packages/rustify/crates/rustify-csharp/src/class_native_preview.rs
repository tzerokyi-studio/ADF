use crate::{ClassVmLowerReport, VmCallable, VmClass, VmExpr, VmStatement, VmType};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const CLASS_NATIVE_PREVIEW_SCHEMA: &str = "rustify/csharp-class-native-preview@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassNativePreview {
    pub schema: &'static str,
    pub source_class: String,
    pub rust_type_name: String,
    pub rust_source: String,
    pub native_ready: bool,
    pub generated_rust_compiled: bool,
    pub clr_parity_verified: bool,
    pub gc_semantics_verified: bool,
}

fn identifier(name: &str) -> Result<(), String> {
    let mut chars = name.chars();
    if name.len() > 128
        || !chars
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        || !chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
    {
        return Err(format!(
            "cannot emit unsafe/non-ASCII Rust identifier {name:?}"
        ));
    }
    Ok(())
}

fn rust_class(name: &str) -> Result<String, String> {
    let mut out = String::from("Csharp");
    for part in name.split('.') {
        identifier(part)?;
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.push(first.to_ascii_uppercase());
            out.extend(chars);
        }
    }
    Ok(out)
}

fn ty(ty: &VmType, class: &str) -> Result<String, String> {
    match ty {
        VmType::Int32 => Ok("i32".into()),
        VmType::Boolean => Ok("bool".into()),
        VmType::Void => Ok("()".into()),
        VmType::Reference(name) if name == class => {
            Ok(format!("Option<Rc<RefCell<{}>>>", rust_class(class)?))
        }
        VmType::Reference(_) => Err("external or polymorphic reference type unsupported".into()),
    }
}

fn expr(value: &VmExpr, _class: &str) -> Result<String, String> {
    Ok(match value {
        VmExpr::Int32 { value } => {
            format!("({value}_i32)")
        }
        VmExpr::Boolean { value } => value.to_string(),
        VmExpr::Null => "None".into(),
        VmExpr::This => "Some(Rc::clone(receiver))".into(),
        VmExpr::Parameter { name } => {
            identifier(name)?;
            format!("p_{name}.clone()")
        }
        VmExpr::Field { name } => {
            identifier(name)?;
            format!("receiver.borrow().field_{name}.clone()")
        }
        VmExpr::NewSelf { args, initializers } => {
            if args.len() > 16 || initializers.len() > 32 {
                return Err("bounded self-allocation exceeds constructor/member cap".into());
            }
            let args = args
                .iter()
                .map(|arg| expr(arg, _class))
                .collect::<Result<Vec<_>, _>>()?
                .join(", ");
            if initializers.is_empty() {
                format!("Some(Self::new({args}))")
            } else {
                let mut built = format!("{{ let __rustify_created = Self::new({args});\n");
                for (index, init) in initializers.iter().enumerate() {
                    identifier(&init.storage)?;
                    built.push_str(&format!(
                        "    let __init_{index} = {};\n    Self::write_{}(&__rustify_created, __init_{index});\n",
                        expr(&init.value, _class)?, init.storage,
                    ));
                }
                built.push_str("    Some(__rustify_created) }");
                built
            }
        }
        VmExpr::Invoke { method, args } => {
            identifier(method)?;
            if args.len() > 16 {
                return Err("instance call exceeds 16 parameters".into());
            }
            let args = args
                .iter()
                .map(|arg| expr(arg, _class))
                .collect::<Result<Vec<_>, _>>()?
                .join(", ");
            if args.is_empty() {
                format!("Self::method_{method}(receiver)")
            } else {
                format!("Self::method_{method}(receiver, {args})")
            }
        }
        VmExpr::Not { operand } => format!("(!({}))", expr(operand, _class)?),
        VmExpr::Negate { operand } => format!("({}).wrapping_neg()", expr(operand, _class)?),
        VmExpr::Conditional {
            condition,
            when_true,
            when_false,
        } => format!(
            "(if {} {{ {} }} else {{ {} }})",
            expr(condition, _class)?,
            expr(when_true, _class)?,
            expr(when_false, _class)?,
        ),
        VmExpr::And { left, right } => {
            format!("(({}) && ({}))", expr(left, _class)?, expr(right, _class)?)
        }
        VmExpr::Or { left, right } => {
            format!("(({}) || ({}))", expr(left, _class)?, expr(right, _class)?)
        }
        VmExpr::Add { left, right } => format!(
            "({}).wrapping_add({})",
            expr(left, _class)?,
            expr(right, _class)?
        ),
        VmExpr::Subtract { left, right } => format!(
            "({}).wrapping_sub({})",
            expr(left, _class)?,
            expr(right, _class)?
        ),
        VmExpr::GreaterThan { left, right } => {
            format!("({} > {})", expr(left, _class)?, expr(right, _class)?)
        }
        VmExpr::LessThan { left, right } => {
            format!("({} < {})", expr(left, _class)?, expr(right, _class)?)
        }
        VmExpr::GreaterEqual { left, right } => {
            format!("({} >= {})", expr(left, _class)?, expr(right, _class)?)
        }
        VmExpr::LessEqual { left, right } => {
            format!("({} <= {})", expr(left, _class)?, expr(right, _class)?)
        }
        VmExpr::Equal { left, right } => {
            format!("({} == {})", expr(left, _class)?, expr(right, _class)?)
        }
        VmExpr::NotEqual { left, right } => {
            format!("({} != {})", expr(left, _class)?, expr(right, _class)?)
        }
        VmExpr::ReferenceEquals { left, right } => format!(
            "rustify_reference_equals(&({}), &({}))",
            expr(left, _class)?,
            expr(right, _class)?
        ),
    })
}

fn body(
    statements: &[VmStatement],
    class: &str,
    out: &mut String,
    indent: &str,
) -> Result<(), String> {
    for (index, statement) in statements.iter().enumerate() {
        match statement {
            VmStatement::SetField { name, value } => {
                identifier(name)?;
                out.push_str(&format!(
                    "{indent}let __new_value_{index} = {};\n",
                    expr(value, class)?
                ));
                out.push_str(&format!(
                    "{indent}receiver.borrow_mut().field_{name} = __new_value_{index};\n"
                ));
            }
            VmStatement::Invoke { method, args } => {
                let rendered = expr(
                    &VmExpr::Invoke {
                        method: method.clone(),
                        args: args.clone(),
                    },
                    class,
                )?;
                out.push_str(&format!("{indent}{rendered};\n"));
            }
            VmStatement::If {
                condition,
                then_body,
                else_body,
            } => {
                out.push_str(&format!("{indent}if {} {{\n", expr(condition, class)?));
                let nested_indent = format!("{indent}    ");
                body(then_body, class, out, &nested_indent)?;
                if else_body.is_empty() {
                    out.push_str(&format!("{indent}}}\n"));
                } else {
                    out.push_str(&format!("{indent}}} else {{\n"));
                    body(else_body, class, out, &nested_indent)?;
                    out.push_str(&format!("{indent}}}\n"));
                }
            }
            VmStatement::Return { value } => {
                if let Some(value) = value {
                    out.push_str(&format!("{indent}return {};\n", expr(value, class)?));
                } else {
                    out.push_str(&format!("{indent}return;\n"));
                }
            }
        }
    }
    Ok(())
}

fn contains_return(statements: &[VmStatement]) -> bool {
    statements.iter().any(|statement| match statement {
        VmStatement::Return { .. } => true,
        VmStatement::If {
            then_body,
            else_body,
            ..
        } => contains_return(then_body) || contains_return(else_body),
        VmStatement::SetField { .. } | VmStatement::Invoke { .. } => false,
    })
}

#[derive(Debug, Clone)]
enum NativeCallSite {
    Member(String),
    NewSelf,
}

fn collect_expr_calls(value: &VmExpr, sites: &mut Vec<NativeCallSite>) {
    match value {
        VmExpr::Invoke { method, args } => {
            sites.push(NativeCallSite::Member(method.clone()));
            for arg in args {
                collect_expr_calls(arg, sites);
            }
        }
        VmExpr::NewSelf { args, initializers } => {
            sites.push(NativeCallSite::NewSelf);
            for arg in args {
                collect_expr_calls(arg, sites);
            }
            for init in initializers {
                collect_expr_calls(&init.value, sites);
            }
        }
        VmExpr::Not { operand } | VmExpr::Negate { operand } => collect_expr_calls(operand, sites),
        VmExpr::Conditional {
            condition,
            when_true,
            when_false,
        } => {
            collect_expr_calls(condition, sites);
            collect_expr_calls(when_true, sites);
            collect_expr_calls(when_false, sites);
        }
        VmExpr::Add { left, right }
        | VmExpr::Subtract { left, right }
        | VmExpr::GreaterThan { left, right }
        | VmExpr::LessThan { left, right }
        | VmExpr::GreaterEqual { left, right }
        | VmExpr::LessEqual { left, right }
        | VmExpr::Equal { left, right }
        | VmExpr::NotEqual { left, right }
        | VmExpr::ReferenceEquals { left, right }
        | VmExpr::And { left, right }
        | VmExpr::Or { left, right } => {
            collect_expr_calls(left, sites);
            collect_expr_calls(right, sites);
        }
        VmExpr::Int32 { .. }
        | VmExpr::Boolean { .. }
        | VmExpr::Null
        | VmExpr::This
        | VmExpr::Parameter { .. }
        | VmExpr::Field { .. } => {}
    }
}

fn collect_statement_calls(statements: &[VmStatement], sites: &mut Vec<NativeCallSite>) {
    for step in statements {
        match step {
            VmStatement::SetField { value, .. } => collect_expr_calls(value, sites),
            VmStatement::Invoke { method, args } => {
                sites.push(NativeCallSite::Member(method.clone()));
                for arg in args {
                    collect_expr_calls(arg, sites);
                }
            }
            VmStatement::If {
                condition,
                then_body,
                else_body,
            } => {
                collect_expr_calls(condition, sites);
                collect_statement_calls(then_body, sites);
                collect_statement_calls(else_body, sites);
            }
            VmStatement::Return { value: Some(value) } => collect_expr_calls(value, sites),
            VmStatement::Return { value: None } => {}
        }
    }
}

fn verify_call_graph(class: &VmClass) -> Result<(), String> {
    let mut graph: BTreeMap<String, Vec<NativeCallSite>> = BTreeMap::new();
    for callable in &class.methods {
        if graph.contains_key(&callable.name) {
            return Err("unresolved overloaded method names".into());
        }
        let mut dependencies = Vec::new();
        collect_statement_calls(&callable.body, &mut dependencies);
        graph.insert(callable.name.clone(), dependencies);
    }
    fn check(
        name: &str,
        graph: &BTreeMap<String, Vec<NativeCallSite>>,
        active: &mut BTreeSet<String>,
        depth: usize,
        constructing: bool,
    ) -> Result<(), String> {
        if depth > 16 {
            return Err("generated native method chain exceeds depth 16".into());
        }
        if !active.insert(name.into()) {
            return Err("recursive instance method graph cannot be emitted without an exact CLR stack model".into());
        }
        let dependencies = graph
            .get(name)
            .ok_or_else(|| format!("unresolved call target {name:?} in native class"))?;
        for site in dependencies {
            match site {
                NativeCallSite::Member(name) => {
                    check(name, graph, active, depth + 1, constructing)?
                }
                NativeCallSite::NewSelf if constructing => {
                    return Err(
                        "constructor-to-new cycle cannot be emitted without CLR stack proof".into(),
                    );
                }
                NativeCallSite::NewSelf => {}
            }
        }
        active.remove(name);
        Ok(())
    }
    for name in graph.keys() {
        check(name, &graph, &mut BTreeSet::new(), 1, false)?;
    }
    for field in &class.fields {
        if let Some(initializer) = &field.initializer {
            let mut dependencies = Vec::new();
            collect_expr_calls(initializer, &mut dependencies);
            if dependencies
                .iter()
                .any(|site| matches!(site, NativeCallSite::NewSelf))
            {
                return Err("field initializer self-allocation cannot be emitted".into());
            }
            for site in dependencies {
                if let NativeCallSite::Member(name) = site {
                    check(&name, &graph, &mut BTreeSet::new(), 1, true)?;
                }
            }
        }
    }
    if let Some(constructor) = &class.constructor {
        let mut dependencies = Vec::new();
        collect_statement_calls(&constructor.body, &mut dependencies);
        for site in dependencies {
            match site {
                NativeCallSite::Member(name) => {
                    check(&name, &graph, &mut BTreeSet::new(), 1, true)?
                }
                NativeCallSite::NewSelf => {
                    return Err(
                        "constructor directly allocating its own type creates recursion".into(),
                    );
                }
            }
        }
    }
    Ok(())
}

fn params(callable: &VmCallable, class: &str) -> Result<String, String> {
    callable
        .parameters
        .iter()
        .map(|p| {
            identifier(&p.name)?;
            ty(&p.ty, class).map(|rendered| format!("p_{}: {rendered}", p.name))
        })
        .collect::<Result<Vec<_>, String>>()
        .map(|v| v.join(", "))
}

fn emit(class: &VmClass) -> Result<String, String> {
    let native = rust_class(&class.qualified_name)?;
    let mut names = BTreeSet::new();
    for field in &class.fields {
        identifier(&field.name)?;
        if field.ty != VmType::Int32 && field.ty != VmType::Boolean {
            return Err("preview requires int/bool instance fields; self-reference fields would have unresolved GC/cycle semantics".into());
        }
        if !names.insert(field.name.as_str()) {
            return Err("duplicate field name".into());
        }
    }
    let mut methods = BTreeSet::new();
    for method in &class.methods {
        identifier(&method.name)?;
        if !methods.insert(method.name.as_str()) {
            return Err("unbound overload; cannot emit duplicate method name".into());
        }
    }
    let mut source = format!(
        "// GENERATED PREVIEW ONLY: CLR parity, GC and class readiness UNVERIFIED.\n         #![allow(unused_parens)] // Parentheses preserve conservative source operator precedence.\n         // Single-thread, closed-world, no finalizers/threads/reflection/weak refs.\n         use std::cell::RefCell;\nuse std::rc::Rc;\n\n         pub type {native}Handle = Option<Rc<RefCell<{native}>>>;\n         #[allow(non_snake_case)]\npub struct {native} {{\n"
    );
    for field in &class.fields {
        source.push_str(&format!(
            "    field_{}: {},\n",
            field.name,
            ty(&field.ty, &class.qualified_name)?
        ));
    }
    source.push_str("}\n\n");
    source.push_str(&format!(
        "pub fn rustify_reference_equals(\n    a: &{native}Handle,\n    b: &{native}Handle,\n) -> bool {{\n    match (a, b) {{\n        (None, None) => true,\n        (Some(a), Some(b)) => Rc::ptr_eq(a, b),\n        _ => false,\n    }}\n}}\n\n"
    ));
    source.push_str(&format!(
        "#[allow(non_snake_case, unused_variables, clippy::clone_on_copy)]\nimpl {native} {{\n"
    ));
    let args = match &class.constructor {
        Some(ctor) => params(ctor, &class.qualified_name)?,
        None => String::new(),
    };
    source.push_str(&format!("    pub fn new({args}) -> Rc<RefCell<Self>> {{\n"));
    source.push_str("        let handle = Rc::new(RefCell::new(Self {\n");
    for field in &class.fields {
        let default = if field.ty == VmType::Int32 {
            "0"
        } else {
            "false"
        };
        source.push_str(&format!("            field_{}: {default},\n", field.name));
    }
    source.push_str("        }));\n        {\n            let receiver = &handle;\n");
    for (index, field) in class.fields.iter().enumerate() {
        if let Some(init) = &field.initializer {
            source.push_str(&format!(
                "            let __init_{index} = {};\n",
                expr(init, &class.qualified_name)?
            ));
            source.push_str(&format!(
                "            receiver.borrow_mut().field_{} = __init_{index};\n",
                field.name
            ));
        }
    }
    if let Some(ctor) = &class.constructor {
        if contains_return(&ctor.body) {
            return Err("constructor early return is outside native preview subset".into());
        }
        body(
            &ctor.body,
            &class.qualified_name,
            &mut source,
            "            ",
        )?;
    }
    source.push_str("        }\n        handle\n    }\n");
    for field in &class.fields {
        source.push_str(&format!(
            "    pub fn read_{}(receiver: &Rc<RefCell<Self>>) -> {} {{\n        receiver.borrow().field_{}.clone()\n    }}\n",
            field.name, ty(&field.ty, &class.qualified_name)?, field.name,
        ));
        source.push_str(&format!(
            "    pub fn write_{}(receiver: &Rc<RefCell<Self>>, value: {}) {{\n        receiver.borrow_mut().field_{} = value;\n    }}\n",
            field.name, ty(&field.ty, &class.qualified_name)?, field.name,
        ));
    }
    for method in &class.methods {
        let args = params(method, &class.qualified_name)?;
        let args = if args.is_empty() {
            String::new()
        } else {
            format!(", {args}")
        };
        source.push_str(&format!(
            "    pub fn method_{}(receiver: &Rc<RefCell<Self>>{args}) -> {} {{\n",
            method.name,
            ty(&method.returns, &class.qualified_name)?,
        ));
        body(&method.body, &class.qualified_name, &mut source, "        ")?;
        source.push_str("    }\n");
    }
    source.push_str("}\n");
    Ok(source)
}

pub fn emit_reference_class_preview(
    lower: &ClassVmLowerReport,
) -> Result<ClassNativePreview, String> {
    if !lower.executable_subset_lowered || !lower.blockers.is_empty() {
        return Err("C# class VM lowering is incomplete or blocked".into());
    }
    let class = lower.class.as_ref().ok_or("bounded C# class IR missing")?;
    verify_call_graph(class)?;
    Ok(ClassNativePreview {
        schema: CLASS_NATIVE_PREVIEW_SCHEMA,
        source_class: class.qualified_name.clone(),
        rust_type_name: rust_class(&class.qualified_name)?,
        rust_source: emit(class)?,
        native_ready: false,
        generated_rust_compiled: false,
        clr_parity_verified: false,
        gc_semantics_verified: false,
    })
}
