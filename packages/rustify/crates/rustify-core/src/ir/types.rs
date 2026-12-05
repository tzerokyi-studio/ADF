
use super::SymbolId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StringEncoding {
    Utf8,
    Utf16CodeUnits,
    UnicodeScalars,
    Bytes,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub name: String,
    pub ty: Type,
    pub optional: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Type {
    Void,
    Boolean,
    Integer {
        bits: u16,
        signed: bool,
    },
    Float {
        bits: u16,
    },
    BigInteger,
    String {
        encoding: StringEncoding,
    },
    Bytes,
    Array {
        element: Box<Type>,
    },
    Set {
        element: Box<Type>,
    },
    Map {
        key: Box<Type>,
        value: Box<Type>,
    },
    Tuple {
        elements: Vec<Type>,
    },
    Object {
        fields: Vec<Field>,
    },
    Union {
        variants: Vec<Type>,
    },
    Nullable {
        value: Box<Type>,
    },
    Function {
        parameters: Vec<Type>,
        returns: Box<Type>,
        is_async: bool,
    },
    Named {
        symbol: SymbolId,
        arguments: Vec<Type>,
    },
    Unknown {
        reason: String,
    },
}

impl Type {
    #[must_use]
    pub fn contains_unknown(&self) -> bool {
        match self {
            Self::Unknown { .. } => true,
            Self::Array { element } | Self::Set { element } => element.contains_unknown(),
            Self::Nullable { value } => value.contains_unknown(),
            Self::Map { key, value } => key.contains_unknown() || value.contains_unknown(),
            Self::Tuple { elements } => elements.iter().any(Self::contains_unknown),
            Self::Object { fields } => fields.iter().any(|f| f.ty.contains_unknown()),
            Self::Union { variants } => variants.iter().any(Self::contains_unknown),
            Self::Function {
                parameters,
                returns,
                ..
            } => parameters.iter().any(Self::contains_unknown) || returns.contains_unknown(),
            Self::Named { arguments, .. } => arguments.iter().any(Self::contains_unknown),
            _ => false,
        }
    }
}
