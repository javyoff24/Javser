use super::{Expression, SourceSpan};

/// A declared type name. Built-in and future user-defined names share this form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeName(pub String);

/// A complete statement node with its source range.
#[derive(Debug, Clone, PartialEq)]
pub struct Statement {
    pub kind: StatementKind,
    pub span: SourceSpan,
}

impl Statement {
    pub const fn new(kind: StatementKind, span: SourceSpan) -> Self {
        Self { kind, span }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum StatementKind {
    Let {
        name: String,
        declared_type: Option<TypeName>,
        initializer: Expression,
    },
    Assignment {
        name: String,
        operator: AssignmentOperator,
        value: Expression,
    },
    Expression(Expression),
    Block(Vec<Statement>),
    If {
        branches: Vec<IfBranch>,
        else_branch: Option<Vec<Statement>>,
    },
    For {
        variable: String,
        start: Expression,
        end: Expression,
        step: Option<Expression>,
        body: Vec<Statement>,
    },
    While {
        condition: Expression,
        body: Vec<Statement>,
    },
    Loop {
        body: Vec<Statement>,
    },
    Function {
        name: String,
        parameters: Vec<Parameter>,
        return_type: Option<TypeName>,
        body: Vec<Statement>,
    },
    AsyncFunction {
        name: String,
        parameters: Vec<Parameter>,
        return_type: Option<TypeName>,
        body: Vec<Statement>,
    },
    Return(Option<Expression>),
    Break,
    Continue,
    Throw(Expression),
    Try {
        body: Vec<Statement>,
        catches: Vec<CatchClause>,
        finally_body: Option<Vec<Statement>>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct IfBranch {
    pub condition: Expression,
    pub body: Vec<Statement>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub parameter_type: TypeName,
    pub default_value: Option<Expression>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CatchClause {
    pub error_name: Option<String>,
    pub error_type: Option<TypeName>,
    pub body: Vec<Statement>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignmentOperator {
    Assign,
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
}
