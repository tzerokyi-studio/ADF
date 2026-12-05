
use super::{EffectSummary, StringEncoding};
use super::{SourceSpan, SymbolId, Type};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Literal {
    Null,
    Undefined,
    Boolean {
        value: bool,
    },
    Integer {
        decimal: String,
    },
    F64Bits {
        bits: u64,
    },
    String {
        value: String,
        encoding: StringEncoding,
    },
    Utf16 {
        units: Vec<u16>,
    },
    Bytes {
        value: Vec<u8>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Equal,
    StrictEqual,
    NotEqual,
    LessThan,
    GreaterThan,
    LessOrEqual,
    GreaterOrEqual,
    And,
    Or,
    NullCoalesce,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnaryOperator {
    Negate,
    Plus,
    LogicalNot,
    BitwiseNot,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectProperty {
    pub name: String,
    pub value: Expression,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expression {
    pub span: SourceSpan,
    pub ty: Type,
    pub effects: EffectSummary,
    pub kind: ExpressionKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NumericIntrinsic {
    Abs,
    Floor,
    Ceil,
    Trunc,
    Sqrt,
    Sign,
    Round,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NumericPredicate {
    IsFinite,
    IsNaN,
    IsInteger,
    IsSafeInteger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NumericAggregate {
    Max,
    Min,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ExpressionKind {
    Literal {
        value: Literal,
    },
    NumericIntrinsic {
        operation: NumericIntrinsic,
        value: Box<Expression>,
    },
    NumericPredicate {
        operation: NumericPredicate,
        value: Box<Expression>,
    },
    NumericAggregate {
        operation: NumericAggregate,
        values: Vec<Expression>,
    },
    Lambda {
        parameters: Vec<super::Parameter>,
        value: Box<Expression>,
    },
    NullableSome {
        value: Box<Expression>,
    },
    TypeOf {
        value: Box<Expression>,
    },
    Reference {
        symbol: SymbolId,
    },
    Unary {
        operator: UnaryOperator,
        operand: Box<Expression>,
    },
    Binary {
        operator: BinaryOperator,
        left: Box<Expression>,
        right: Box<Expression>,
    },
    Call {
        callee: Box<Expression>,
        arguments: Vec<Expression>,
    },
    Array {
        elements: Vec<Expression>,
    },
    ArrayIncludes {
        target: Box<Expression>,
        value: Box<Expression>,
    },
    ArrayIndexOf {
        target: Box<Expression>,
        value: Box<Expression>,
    },
    ArrayConcat {
        target: Box<Expression>,
        value: Box<Expression>,
    },
    ArrayMap {
        target: Box<Expression>,
        callback: Box<Expression>,
    },
    ArrayFilter {
        target: Box<Expression>,
        callback: Box<Expression>,
    },
    ArrayPredicate {
        target: Box<Expression>,
        callback: Box<Expression>,
        all: bool,
    },
    ArrayReduce {
        target: Box<Expression>,
        callback: Box<Expression>,
        initial: Box<Expression>,
    },
    ArraySlice {
        target: Box<Expression>,
        start: usize,
        end: Option<usize>,
    },
    ArrayJoin {
        target: Box<Expression>,
        separator: Box<Expression>,
    },
    Utf16CharCodeAt {
        target: Box<Expression>,
        index: usize,
    },
    Utf16Repeat {
        target: Box<Expression>,
        count: usize,
    },
    Utf16Pad {
        target: Box<Expression>,
        padding: Box<Expression>,
        target_length: usize,
        at_start: bool,
    },
    Utf16Trim {
        target: Box<Expression>,
        start: bool,
        end: bool,
    },
    Utf16Includes {
        target: Box<Expression>,
        value: Box<Expression>,
    },
    Utf16StartsWith {
        target: Box<Expression>,
        value: Box<Expression>,
    },
    Utf16EndsWith {
        target: Box<Expression>,
        value: Box<Expression>,
    },
    Utf16IndexOf {
        target: Box<Expression>,
        value: Box<Expression>,
    },
    Utf16Slice {
        target: Box<Expression>,
        start: usize,
        end: Option<usize>,
    },
    Utf16CharAt {
        target: Box<Expression>,
        index: usize,
    },
    Conditional {
        condition: Box<Expression>,
        consequent: Box<Expression>,
        alternate: Box<Expression>,
    },
    Object {
        properties: Vec<ObjectProperty>,
    },
    Field {
        target: Box<Expression>,
        name: String,
    },
    Index {
        target: Box<Expression>,
        index: Box<Expression>,
    },
    Await {
        value: Box<Expression>,
    },
    Unsupported {
        construct: String,
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Statement {
    pub span: SourceSpan,
    pub effects: EffectSummary,
    pub kind: StatementKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArrayMutationOperator {
    Push,
    Pop,
    Reverse,
    Shift,
    Unshift,
    Fill,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StatementKind {
    Let {
        symbol: SymbolId,
        ty: Type,
        value: Option<Expression>,
        mutable: bool,
    },
    Assign {
        target: Expression,
        value: Expression,
    },
    ArrayMutate {
        target: Expression,
        operation: ArrayMutationOperator,
        argument: Option<Expression>,
    },
    ArrayPushMany {
        target: Expression,
        values: Vec<Expression>,
    },
    ArrayCopyWithin {
        target: Expression,
        destination: usize,
        start: usize,
        end: Option<usize>,
    },
    ArraySpliceDelete {
        target: Expression,
        start: usize,
        delete_count: usize,
    },
    If {
        condition: Expression,
        then_branch: Vec<Statement>,
        else_branch: Vec<Statement>,
    },
    While {
        condition: Expression,
        body: Vec<Statement>,
    },
    DoWhile {
        body: Vec<Statement>,
        condition: Expression,
    },
    For {
        initializer: Option<Box<Statement>>,
        condition: Option<Expression>,
        step: Option<Box<Statement>>,
        body: Vec<Statement>,
    },
    ForOf {
        symbol: SymbolId,
        item_type: Type,
        source: Expression,
        body: Vec<Statement>,
    },
    Break,
    Continue,
    Return {
        value: Option<Expression>,
    },
    Throw {
        value: Expression,
    },
    Try {
        body: Vec<Statement>,
        catch_symbol: Option<SymbolId>,
        catch_body: Vec<Statement>,
        finally_body: Vec<Statement>,
    },
    Expression {
        value: Expression,
    },
    Block {
        statements: Vec<Statement>,
    },
    Unsupported {
        construct: String,
        reason: String,
    },
}
