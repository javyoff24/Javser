//! Abstract syntax tree (AST) types for Javser source programs.
//!
//! This module defines syntax-tree data structures only. Tokenization and
//! parsing are introduced in the following Part 9 milestones.

mod expression;
mod source;
mod statement;

pub use expression::{BinaryOperator, Expression, ExpressionKind, Literal, UnaryOperator};
pub use source::{SourcePosition, SourceSpan};
pub use statement::{
    AssignmentOperator, CatchClause, IfBranch, Parameter, Statement, StatementKind, TypeName,
};

/// A parsed Javser source file.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Program {
    pub statements: Vec<Statement>,
}

impl Program {
    pub fn new(statements: Vec<Statement>) -> Self {
        Self { statements }
    }

    pub fn is_empty(&self) -> bool {
        self.statements.is_empty()
    }

    pub fn statement_count(&self) -> usize {
        self.statements.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span() -> SourceSpan {
        SourceSpan::point(1, 1)
    }

    #[test]
    fn creates_an_empty_program() {
        let program = Program::default();
        assert!(program.is_empty());
        assert_eq!(program.statement_count(), 0);
    }

    #[test]
    fn stores_variable_declaration_and_source_location() {
        let expression = Expression::new(
            ExpressionKind::Literal(Literal::Int(42)),
            span(),
        );
        let statement = Statement::new(
            StatementKind::Let {
                name: "answer".into(),
                declared_type: Some(TypeName("int".into())),
                initializer: expression,
            },
            span(),
        );
        let program = Program::new(vec![statement.clone()]);

        assert_eq!(program.statement_count(), 1);
        assert_eq!(program.statements[0], statement);
        assert_eq!(program.statements[0].span.start.line, 1);
    }

    #[test]
    fn represents_nested_binary_expressions() {
        let left = Expression::new(
            ExpressionKind::Literal(Literal::Int(2)),
            span(),
        );
        let right = Expression::new(
            ExpressionKind::Literal(Literal::Int(3)),
            span(),
        );
        let expression = Expression::new(
            ExpressionKind::Binary {
                left: Box::new(left),
                operator: BinaryOperator::Multiply,
                right: Box::new(right),
            },
            span(),
        );

        assert!(matches!(expression.kind, ExpressionKind::Binary { .. }));
    }

    #[test]
    fn represents_function_and_control_flow_nodes() {
        let function = Statement::new(
            StatementKind::Function {
                name: "main".into(),
                parameters: Vec::new(),
                return_type: None,
                body: vec![Statement::new(StatementKind::Return(None), span())],
            },
            span(),
        );
        assert!(matches!(function.kind, StatementKind::Function { .. }));
    }

    #[test]
    fn source_span_keeps_exclusive_end_position() {
        let range = SourceSpan::new(
            SourcePosition { line: 2, column: 3 },
            SourcePosition { line: 2, column: 8 },
        );
        assert_eq!(range.end.column, 8);
    }
}
