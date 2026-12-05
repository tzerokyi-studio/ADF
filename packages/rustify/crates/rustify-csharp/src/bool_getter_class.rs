use tree_sitter::{Node, Parser};

#[derive(Debug, Clone)]
pub struct BoolGetterClass {
    pub source_path: String,
    pub name: String,
    pub fields: Vec<String>,
    pub getters: Vec<BoolGetter>,
}

#[derive(Debug, Clone)]
pub struct BoolGetter {
    pub name: String,
    pub operands: Vec<(String, bool)>,
    pub and: bool,
}

fn ident(name: &str) -> bool {
    let mut ch = name.chars();
    name.len() <= 128
        && ch
            .next()
            .is_some_and(|x| x.is_ascii_alphabetic() || x == '_')
        && ch.all(|x| x.is_ascii_alphanumeric() || x == '_')
        && !matches!(
            name,
            "self" | "Self" | "type" | "match" | "fn" | "impl" | "mod" | "ref" | "use"
        )
}

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn collect_types<'t>(node: Node<'t>, types: &mut Vec<Node<'t>>) {
    for i in 0..node.named_child_count() {
        if let Some(child) = node.named_child(i as u32) {
            if matches!(
                child.kind(),
                "class_declaration"
                    | "struct_declaration"
                    | "record_declaration"
                    | "interface_declaration"
                    | "enum_declaration"
                    | "delegate_declaration"
            ) {
                types.push(child);
            } else {
                collect_types(child, types);
            }
        }
    }
}

fn parse_getter(text: &str, fields: &[String]) -> Result<(BoolGetter, String), String> {
    let body = text
        .strip_prefix("publicbool")
        .ok_or("nonpublic/nonbool computed getter")?;
    let (name, expr, bracketed) = if let Some((name, body)) = body.split_once("{get=>") {
        (
            name,
            body.strip_suffix(";}")
                .ok_or("getter body is not a single expression")?,
            true,
        )
    } else if let Some((name, expr)) = body.split_once("=>") {
        (
            name,
            expr.strip_suffix(';')
                .ok_or("getter expression is missing semicolon")?,
            false,
        )
    } else {
        return Err("property with setter or nontrivial accessor is not pure".into());
    };
    if !ident(name) || fields.iter().any(|f| f == name) {
        return Err("invalid or colliding bool getter name".into());
    }
    let and = expr.contains("&&");
    let or = expr.contains("||");
    if and && or {
        return Err("mixed &&/|| requires separate explicit precedence lowering".into());
    }
    let parts: Vec<&str> = expr
        .split(if and {
            "&&"
        } else if or {
            "||"
        } else {
            "\0"
        })
        .collect();
    if parts.is_empty() || parts.len() > 16 {
        return Err("bool getter expression width unsupported".into());
    }
    let mut operands = Vec::new();
    for part in parts {
        let (negated, raw) = if let Some(s) = part.strip_prefix('!') {
            (true, s)
        } else {
            (false, part)
        };
        let field = raw
            .strip_prefix("this.")
            .ok_or("getter contains unsupported expression")?;
        if !ident(field) || !fields.iter().any(|f| f == field) {
            return Err(format!("getter references unknown nonbool field {field}"));
        }
        operands.push((field.into(), negated));
    }
    let reconstructed_expr = operands
        .iter()
        .map(|(f, not)| format!("{}this.{f}", if *not { "!" } else { "" }))
        .collect::<Vec<_>>()
        .join(if and {
            "&&"
        } else if or {
            "||"
        } else {
            ""
        });
    let canonical = if bracketed {
        format!("publicbool{name}{{get=>{reconstructed_expr};}}")
    } else {
        format!("publicbool{name}=>{reconstructed_expr};")
    };
    Ok((
        BoolGetter {
            name: name.into(),
            operands,
            and,
        },
        canonical,
    ))
}

pub fn lower_bool_getter_class(path: &str, source: &str) -> Result<BoolGetterClass, String> {
    if !path.ends_with(".cs") || source.len() > 1024 * 1024 {
        return Err("bounded C# class source required".into());
    }
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .map_err(|e| format!("C# parser unavailable: {e}"))?;
    let tree = parser.parse(source, None).ok_or("empty C# tree")?;
    let root = tree.root_node();
    if root.has_error() {
        return Err("C# parse errors".into());
    }
    let mut types = Vec::new();
    collect_types(root, &mut types);
    if types.len() != 1 || types[0].kind() != "class_declaration" {
        return Err("requires exactly one nonnested C# class".into());
    }
    let node = types[0];
    let name = node
        .child_by_field_name("name")
        .ok_or("C# class name missing")?
        .utf8_text(source.as_bytes())
        .map_err(|_| "invalid class name")?;
    if !ident(name) {
        return Err("unsafe class identifier".into());
    }
    let raw = node
        .utf8_text(source.as_bytes())
        .map_err(|_| "bad class span")?;
    let open = raw.find('{').ok_or("no C# class body")?;
    if compact(&raw[..open]) != format!("publicclass{name}") {
        return Err("inheritance, attributes, type parameters, and modifiers unsupported".into());
    }
    let body = node.child_by_field_name("body").ok_or("missing body")?;
    if body.kind() != "declaration_list" {
        return Err("unexpected class body".into());
    }
    let mut fields = Vec::new();
    let mut getters = Vec::new();
    let mut reconstructed = String::from("{");
    let mut cursor = body.walk();
    for child in body.named_children(&mut cursor) {
        let text = compact(
            child
                .utf8_text(source.as_bytes())
                .map_err(|_| "bad member span")?,
        );
        match child.kind() {
            "field_declaration" => {
                let name = text
                    .strip_prefix("publicbool")
                    .and_then(|v| v.strip_suffix(';'))
                    .ok_or("only uninitialized public bool fields are supported")?;
                if !ident(name)
                    || fields.iter().any(|n| n == name)
                    || getters.iter().any(|g: &BoolGetter| g.name == name)
                {
                    return Err("invalid/duplicate bool field".into());
                }
                fields.push(name.to_owned());
                reconstructed.push_str(&format!("publicbool{name};"));
            }
            "property_declaration" => {
                let (getter, exact) = parse_getter(&text, &fields)?;
                if getters.iter().any(|g: &BoolGetter| g.name == getter.name) {
                    return Err("duplicate bool getter".into());
                }
                reconstructed.push_str(&exact);
                getters.push(getter);
            }
            _ => {
                return Err(format!(
                    "unsupported side-effecting member {}",
                    child.kind()
                ));
            }
        }
        if fields.len() > 64 || getters.len() > 32 {
            return Err("bounded class field/getter limit exceeded".into());
        }
    }
    reconstructed.push('}');
    if fields.is_empty() || getters.is_empty() || compact(&raw[open..]) != reconstructed {
        return Err("class has unparsed tokens, reordered members or no useful behavior".into());
    }
    Ok(BoolGetterClass {
        source_path: path.into(),
        name: name.into(),
        fields,
        getters,
    })
}

impl BoolGetterClass {
    pub fn emit_rust(&self) -> String {
        let state = format!("{}State", self.name);
        let mut s = format!(
            "// Source: {}. CLR GC/finalizer parity unverified.\n\
             use std::cell::RefCell;\nuse std::rc::Rc;\n\
             #[derive(Debug, Default)]\nstruct {state} {{\n",
            self.source_path
        );
        for f in &self.fields {
            s.push_str(&format!("    {f}: bool,\n"));
        }
        s.push_str(&format!(
            "}}\n#[derive(Clone, Debug)]\npub struct {} {{ state: Rc<RefCell<{state}>> }}\n\
             impl {} {{\n    pub fn new() -> Self {{ Self {{ state: Rc::new(RefCell::new({state}::default())) }} }}\n\
             pub fn same_instance(&self, other: &Self) -> bool {{ Rc::ptr_eq(&self.state, &other.state) }}\n",
            self.name, self.name
        ));
        for f in &self.fields {
            s.push_str(&format!(
                "    pub fn get_{f}(&self) -> bool {{ self.state.borrow().{f} }}\n\
                 pub fn set_{f}(&self, value: bool) {{ self.state.borrow_mut().{f} = value; }}\n"
            ));
        }
        for p in &self.getters {
            let join = if p.and { " && " } else { " || " };
            let expression = p
                .operands
                .iter()
                .map(|(f, not)| format!("{}self.get_{f}()", if *not { "!" } else { "" }))
                .collect::<Vec<_>>()
                .join(join);
            s.push_str(&format!(
                "    pub fn {}(&self) -> bool {{ {expression} }}\n",
                p.name
            ));
        }
        s.push_str(&format!(
            "}}\nimpl Default for {} {{ fn default() -> Self {{ Self::new() }} }}\n",
            self.name
        ));
        s
    }
}
