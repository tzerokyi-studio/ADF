use rustify_core::ir::SourceSpan;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const CLASS_VM_SCHEMA: &str = "rustify/csharp-class-vm@1";
const MAX_OBJECTS: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum VmType {
    Int32,
    Boolean,
    Reference(String),
    Void,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum VmValue {
    Int32(i32),
    Boolean(bool),
    Reference(Option<u64>),
    Void,
}

#[derive(Debug, Clone, Serialize)]
pub struct VmField {
    pub name: String,
    pub ty: VmType,
    pub initializer: Option<VmExpr>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct VmParameter {
    pub name: String,
    pub ty: VmType,
}

#[derive(Debug, Clone, Serialize)]
pub struct VmCallable {
    pub name: String,
    pub parameters: Vec<VmParameter>,
    pub returns: VmType,
    pub body: Vec<VmStatement>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct VmClass {
    pub qualified_name: String,
    pub fields: Vec<VmField>,
    pub constructor: Option<VmCallable>,
    pub methods: Vec<VmCallable>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum VmExpr {
    Int32 {
        value: i32,
    },
    Boolean {
        value: bool,
    },
    Null,
    This,
    Parameter {
        name: String,
    },
    Field {
        name: String,
    },
    Add {
        left: Box<VmExpr>,
        right: Box<VmExpr>,
    },
    Subtract {
        left: Box<VmExpr>,
        right: Box<VmExpr>,
    },
    GreaterThan {
        left: Box<VmExpr>,
        right: Box<VmExpr>,
    },
    LessThan {
        left: Box<VmExpr>,
        right: Box<VmExpr>,
    },
    GreaterEqual {
        left: Box<VmExpr>,
        right: Box<VmExpr>,
    },
    LessEqual {
        left: Box<VmExpr>,
        right: Box<VmExpr>,
    },
    Equal {
        left: Box<VmExpr>,
        right: Box<VmExpr>,
    },
    NotEqual {
        left: Box<VmExpr>,
        right: Box<VmExpr>,
    },
    ReferenceEquals {
        left: Box<VmExpr>,
        right: Box<VmExpr>,
    },
    Not {
        operand: Box<VmExpr>,
    },
    Negate {
        operand: Box<VmExpr>,
    },
    Conditional {
        condition: Box<VmExpr>,
        when_true: Box<VmExpr>,
        when_false: Box<VmExpr>,
    },
    And {
        left: Box<VmExpr>,
        right: Box<VmExpr>,
    },
    Or {
        left: Box<VmExpr>,
        right: Box<VmExpr>,
    },
    Invoke {
        method: String,
        args: Vec<VmExpr>,
    },
    NewSelf {
        args: Vec<VmExpr>,
        initializers: Vec<VmMemberInit>,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct VmMemberInit {
    pub storage: String,
    pub value: VmExpr,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum VmStatement {
    SetField {
        name: String,
        value: VmExpr,
    },
    Invoke {
        method: String,
        args: Vec<VmExpr>,
    },
    If {
        condition: VmExpr,
        then_body: Vec<VmStatement>,
        else_body: Vec<VmStatement>,
    },
    Return {
        value: Option<VmExpr>,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct VmObject {
    pub identity: u64,
    pub type_name: String,
    pub fields: BTreeMap<String, VmValue>,
}

#[derive(Debug, Clone, Serialize)]
pub struct VmEvent {
    pub kind: String,
    pub identity: Option<u64>,
    pub member: String,
    pub value: Option<VmValue>,
}

#[derive(Debug, Clone, Serialize)]
pub struct VmFault {
    pub code: String,
    pub reason: String,
}

impl VmFault {
    fn new(code: &str, reason: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            reason: reason.into(),
        }
    }
}

pub struct ClassVm {
    class: VmClass,
    heap: BTreeMap<u64, VmObject>,
    next_id: u64,
    events: Vec<VmEvent>,
    active_calls: usize,
}

impl ClassVm {
    #[must_use]
    pub fn new(class: VmClass) -> Self {
        Self {
            class,
            heap: BTreeMap::new(),
            next_id: 1,
            events: Vec::new(),
            active_calls: 0,
        }
    }

    #[must_use]
    pub fn class(&self) -> &VmClass {
        &self.class
    }

    #[must_use]
    pub fn events(&self) -> &[VmEvent] {
        &self.events
    }

    #[must_use]
    pub fn objects(&self) -> &BTreeMap<u64, VmObject> {
        &self.heap
    }

    fn field(&self, name: &str) -> Result<&VmField, VmFault> {
        self.class
            .fields
            .iter()
            .find(|field| field.name == name)
            .ok_or_else(|| VmFault::new("unknown_field", format!("unknown field {name}")))
    }

    fn accepts(&self, ty: &VmType, value: &VmValue) -> Result<bool, VmFault> {
        match (ty, value) {
            (VmType::Int32, VmValue::Int32(_))
            | (VmType::Boolean, VmValue::Boolean(_))
            | (VmType::Void, VmValue::Void) => Ok(true),
            (VmType::Reference(expected), VmValue::Reference(Some(id))) => {
                let found = self
                    .heap
                    .get(id)
                    .ok_or_else(|| VmFault::new("invalid_handle", "object identity is absent"))?;
                Ok(&found.type_name == expected)
            }
            (VmType::Reference(_), VmValue::Reference(None)) => Ok(true),
            _ => Ok(false),
        }
    }

    fn check_type(&self, ty: &VmType, value: &VmValue) -> Result<(), VmFault> {
        if self.accepts(ty, value)? {
            Ok(())
        } else {
            Err(VmFault::new(
                "type_mismatch",
                format!("expected {ty:?}, got {value:?}"),
            ))
        }
    }

    fn get_object(&self, id: u64) -> Result<&VmObject, VmFault> {
        self.heap
            .get(&id)
            .ok_or_else(|| VmFault::new("invalid_handle", format!("missing object identity {id}")))
    }

    pub fn read_field(&self, receiver: Option<u64>, name: &str) -> Result<VmValue, VmFault> {
        let id = receiver
            .ok_or_else(|| VmFault::new("null_reference", "null instance field receiver"))?;
        let object = self.get_object(id)?;
        object
            .fields
            .get(name)
            .cloned()
            .ok_or_else(|| VmFault::new("unknown_field", format!("field {name} not found")))
    }

    pub fn write_field(
        &mut self,
        receiver: Option<u64>,
        name: &str,
        value: VmValue,
    ) -> Result<(), VmFault> {
        let id = receiver
            .ok_or_else(|| VmFault::new("null_reference", "null instance field receiver"))?;
        self.get_object(id)?;
        let field_ty = self.field(name)?.ty.clone();
        self.check_type(&field_ty, &value)?;
        let Some(object) = self.heap.get_mut(&id) else {
            return Err(VmFault::new(
                "invalid_handle",
                "object identity disappeared",
            ));
        };
        object.fields.insert(name.into(), value.clone());
        self.events.push(VmEvent {
            kind: "field_write".into(),
            identity: Some(id),
            member: name.into(),
            value: Some(value),
        });
        Ok(())
    }

    #[must_use]
    pub fn reference_equals(a: &VmValue, b: &VmValue) -> Option<bool> {
        if let (VmValue::Reference(a), VmValue::Reference(b)) = (a, b) {
            Some(a == b)
        } else {
            None
        }
    }

    fn evaluate(
        &mut self,
        receiver: u64,
        parameters: &BTreeMap<String, VmValue>,
        expr: &VmExpr,
    ) -> Result<VmValue, VmFault> {
        match expr {
            VmExpr::Int32 { value } => Ok(VmValue::Int32(*value)),
            VmExpr::Boolean { value } => Ok(VmValue::Boolean(*value)),
            VmExpr::Null => Ok(VmValue::Reference(None)),
            VmExpr::This => Ok(VmValue::Reference(Some(receiver))),
            VmExpr::Parameter { name } => parameters.get(name).cloned().ok_or_else(|| {
                VmFault::new("unknown_parameter", format!("unknown parameter {name}"))
            }),
            VmExpr::Field { name } => self.read_field(Some(receiver), name),
            VmExpr::NewSelf { args, initializers } => {
                if args.len() > 16 || initializers.len() > 32 {
                    return Err(VmFault::new(
                        "capacity",
                        "nested class allocation exceeds bounded constructor/member inputs",
                    ));
                }
                let mut values = Vec::new();
                for arg in args {
                    values.push(self.evaluate(receiver, parameters, arg)?);
                }
                let id = self.allocate(&values)?;
                for initializer in initializers {
                    let attempted = (|| -> Result<(), VmFault> {
                        let value = self.evaluate(receiver, parameters, &initializer.value)?;
                        self.write_field(Some(id), &initializer.storage, value)
                    })();
                    if let Err(fault) = attempted {
                        self.abandon_unpublished(id);
                        return Err(fault);
                    }
                }
                Ok(VmValue::Reference(Some(id)))
            }
            VmExpr::Invoke { method, args } => {
                if args.len() > 16 {
                    return Err(VmFault::new(
                        "too_many_args",
                        "method call has over 16 args",
                    ));
                }
                let mut evaluated = Vec::new();
                for arg in args {
                    evaluated.push(self.evaluate(receiver, parameters, arg)?);
                }
                self.call(Some(receiver), method, &evaluated)
            }
            VmExpr::Not { operand } => match self.evaluate(receiver, parameters, operand)? {
                VmValue::Boolean(value) => Ok(VmValue::Boolean(!value)),
                _ => Err(VmFault::new("type_mismatch", "logical ! needs a Boolean")),
            },
            VmExpr::Negate { operand } => match self.evaluate(receiver, parameters, operand)? {
                VmValue::Int32(value) => Ok(VmValue::Int32(value.wrapping_neg())),
                _ => Err(VmFault::new("type_mismatch", "unary - needs an int32")),
            },
            VmExpr::Conditional {
                condition,
                when_true,
                when_false,
            } => {
                let branch = match self.evaluate(receiver, parameters, condition)? {
                    VmValue::Boolean(true) => when_true,
                    VmValue::Boolean(false) => when_false,
                    _ => {
                        return Err(VmFault::new(
                            "type_mismatch",
                            "ternary condition needs an exact bool",
                        ));
                    }
                };
                self.evaluate(receiver, parameters, branch)
            }
            VmExpr::And { left, right } => match self.evaluate(receiver, parameters, left)? {
                VmValue::Boolean(false) => Ok(VmValue::Boolean(false)),
                VmValue::Boolean(true) => match self.evaluate(receiver, parameters, right)? {
                    VmValue::Boolean(value) => Ok(VmValue::Boolean(value)),
                    _ => Err(VmFault::new(
                        "type_mismatch",
                        "logical && right must be Boolean",
                    )),
                },
                _ => Err(VmFault::new(
                    "type_mismatch",
                    "logical && left must be Boolean",
                )),
            },
            VmExpr::Or { left, right } => match self.evaluate(receiver, parameters, left)? {
                VmValue::Boolean(true) => Ok(VmValue::Boolean(true)),
                VmValue::Boolean(false) => match self.evaluate(receiver, parameters, right)? {
                    VmValue::Boolean(value) => Ok(VmValue::Boolean(value)),
                    _ => Err(VmFault::new(
                        "type_mismatch",
                        "logical || right must be Boolean",
                    )),
                },
                _ => Err(VmFault::new(
                    "type_mismatch",
                    "logical || left must be Boolean",
                )),
            },
            VmExpr::Add { left, right } | VmExpr::Subtract { left, right } => {
                let a = self.evaluate(receiver, parameters, left)?;
                let b = self.evaluate(receiver, parameters, right)?;
                match (a, b) {
                    (VmValue::Int32(a), VmValue::Int32(b)) => {
                        Ok(VmValue::Int32(if matches!(expr, VmExpr::Add { .. }) {
                            a.wrapping_add(b)
                        } else {
                            a.wrapping_sub(b)
                        }))
                    }
                    _ => Err(VmFault::new("type_mismatch", "arithmetic requires int32")),
                }
            }
            VmExpr::GreaterThan { left, right }
            | VmExpr::LessThan { left, right }
            | VmExpr::GreaterEqual { left, right }
            | VmExpr::LessEqual { left, right } => {
                let a = self.evaluate(receiver, parameters, left)?;
                let b = self.evaluate(receiver, parameters, right)?;
                match (a, b) {
                    (VmValue::Int32(a), VmValue::Int32(b)) => Ok(VmValue::Boolean(match expr {
                        VmExpr::GreaterThan { .. } => a > b,
                        VmExpr::LessThan { .. } => a < b,
                        VmExpr::GreaterEqual { .. } => a >= b,
                        VmExpr::LessEqual { .. } => a <= b,
                        _ => unreachable!(),
                    })),
                    _ => Err(VmFault::new("type_mismatch", "comparison requires int32")),
                }
            }
            VmExpr::Equal { left, right } | VmExpr::NotEqual { left, right } => {
                let a = self.evaluate(receiver, parameters, left)?;
                let b = self.evaluate(receiver, parameters, right)?;
                match (&a, &b) {
                    (VmValue::Int32(_), VmValue::Int32(_))
                    | (VmValue::Boolean(_), VmValue::Boolean(_)) => {
                        Ok(VmValue::Boolean(if matches!(expr, VmExpr::Equal { .. }) {
                            a == b
                        } else {
                            a != b
                        }))
                    }
                    _ => Err(VmFault::new(
                        "unresolved_operator",
                        "class == is not ReferenceEquals",
                    )),
                }
            }
            VmExpr::ReferenceEquals { left, right } => {
                let a = self.evaluate(receiver, parameters, left)?;
                let b = self.evaluate(receiver, parameters, right)?;
                Self::reference_equals(&a, &b)
                    .map(VmValue::Boolean)
                    .ok_or_else(|| {
                        VmFault::new("type_mismatch", "ReferenceEquals requires references")
                    })
            }
        }
    }

    fn arguments(
        &self,
        callable: &VmCallable,
        args: &[VmValue],
    ) -> Result<BTreeMap<String, VmValue>, VmFault> {
        if callable.parameters.len() != args.len() {
            return Err(VmFault::new(
                "arity_mismatch",
                format!(
                    "{} expects {} arguments",
                    callable.name,
                    callable.parameters.len()
                ),
            ));
        }
        let mut frame = BTreeMap::new();
        for (param, value) in callable.parameters.iter().zip(args) {
            self.check_type(&param.ty, value)?;
            if frame.insert(param.name.clone(), value.clone()).is_some() {
                return Err(VmFault::new("duplicate_parameter", param.name.clone()));
            }
        }
        Ok(frame)
    }

    fn execute_statements(
        &mut self,
        receiver: u64,
        parameters: &BTreeMap<String, VmValue>,
        statements: &[VmStatement],
        depth: usize,
    ) -> Result<Option<VmValue>, VmFault> {
        if depth > 16 {
            return Err(VmFault::new(
                "capacity",
                "nested conditional depth exceeds 16",
            ));
        }
        for statement in statements {
            match statement {
                VmStatement::SetField { name, value } => {
                    let value = self.evaluate(receiver, parameters, value)?;
                    self.write_field(Some(receiver), name, value)?;
                }
                VmStatement::Invoke { method, args } => {
                    let mut evaluated = Vec::new();
                    for arg in args {
                        evaluated.push(self.evaluate(receiver, parameters, arg)?);
                    }
                    let _ = self.call(Some(receiver), method, &evaluated)?;
                }
                VmStatement::If {
                    condition,
                    then_body,
                    else_body,
                } => {
                    let selected = match self.evaluate(receiver, parameters, condition)? {
                        VmValue::Boolean(true) => then_body,
                        VmValue::Boolean(false) => else_body,
                        _ => {
                            return Err(VmFault::new(
                                "type_mismatch",
                                "if condition needs Boolean",
                            ));
                        }
                    };
                    if let Some(returned) =
                        self.execute_statements(receiver, parameters, selected, depth + 1)?
                    {
                        return Ok(Some(returned));
                    }
                }
                VmStatement::Return { value } => {
                    let result = match value {
                        Some(expr) => self.evaluate(receiver, parameters, expr)?,
                        None => VmValue::Void,
                    };
                    return Ok(Some(result));
                }
            }
        }
        Ok(None)
    }

    fn run_body(
        &mut self,
        receiver: u64,
        callable: &VmCallable,
        parameters: &BTreeMap<String, VmValue>,
    ) -> Result<VmValue, VmFault> {
        if self.active_calls >= 16 {
            return Err(VmFault::new(
                "call_depth",
                "nested method call depth exceeds 16",
            ));
        }
        self.active_calls += 1;
        let result = (|| {
            self.events.push(VmEvent {
                kind: "call".into(),
                identity: Some(receiver),
                member: callable.name.clone(),
                value: None,
            });
            let result = self
                .execute_statements(receiver, parameters, &callable.body, 0)?
                .unwrap_or(VmValue::Void);
            self.check_type(&callable.returns, &result)?;
            self.events.push(VmEvent {
                kind: "return".into(),
                identity: Some(receiver),
                member: callable.name.clone(),
                value: Some(result.clone()),
            });
            Ok(result)
        })();
        self.active_calls -= 1;
        result
    }

    pub fn allocate(&mut self, args: &[VmValue]) -> Result<u64, VmFault> {
        if self.heap.len() >= MAX_OBJECTS || self.next_id == u64::MAX {
            return Err(VmFault::new(
                "capacity",
                "bounded evaluator object cap reached",
            ));
        }
        let constructor = self.class.constructor.clone();
        let frame = match &constructor {
            Some(ctor) => self.arguments(ctor, args)?,
            None if args.is_empty() => BTreeMap::new(),
            None => {
                return Err(VmFault::new(
                    "arity_mismatch",
                    "implicit constructor has no args",
                ));
            }
        };
        let id = self.next_id;
        self.next_id += 1;
        let mut slots = BTreeMap::new();
        for field in &self.class.fields {
            let default = match &field.ty {
                VmType::Int32 => VmValue::Int32(0),
                VmType::Boolean => VmValue::Boolean(false),
                VmType::Reference(_) => VmValue::Reference(None),
                VmType::Void => return Err(VmFault::new("invalid_field_type", "void field")),
            };
            if slots.insert(field.name.clone(), default).is_some() {
                return Err(VmFault::new("duplicate_field", field.name.clone()));
            }
        }
        self.heap.insert(
            id,
            VmObject {
                identity: id,
                type_name: self.class.qualified_name.clone(),
                fields: slots,
            },
        );
        self.events.push(VmEvent {
            kind: "allocate".into(),
            identity: Some(id),
            member: self.class.qualified_name.clone(),
            value: None,
        });
        let built = (|| -> Result<(), VmFault> {
            for field in self.class.fields.clone() {
                if let Some(expr) = field.initializer {
                    let value = self.evaluate(id, &BTreeMap::new(), &expr)?;
                    self.write_field(Some(id), &field.name, value)?;
                }
            }
            if let Some(ctor) = constructor {
                self.run_body(id, &ctor, &frame)?;
            }
            Ok(())
        })();
        if let Err(fault) = built {
            self.abandon_unpublished(id);
            return Err(fault);
        }
        Ok(id)
    }

    pub(crate) fn abandon_unpublished(&mut self, id: u64) {
        if self.heap.remove(&id).is_some() {
            self.events.push(VmEvent {
                kind: "abandon_unpublished".into(),
                identity: Some(id),
                member: self.class.qualified_name.clone(),
                value: None,
            });
        }
    }

    pub fn call(
        &mut self,
        receiver: Option<u64>,
        method_name: &str,
        args: &[VmValue],
    ) -> Result<VmValue, VmFault> {
        let id = receiver.ok_or_else(|| VmFault::new("null_reference", "null method receiver"))?;
        self.get_object(id)?;
        let methods = self
            .class
            .methods
            .iter()
            .filter(|method| method.name == method_name)
            .cloned()
            .collect::<Vec<_>>();
        if methods.len() != 1 {
            return Err(VmFault::new(
                "unresolved_method",
                format!(
                    "expected one exactly bound method {method_name}, found {}",
                    methods.len()
                ),
            ));
        }
        let method = &methods[0];
        let frame = self.arguments(method, args)?;
        self.run_body(id, method, &frame)
    }
}
