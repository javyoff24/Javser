use crate::ast::{
    AssignmentOperator, Expression, Program, SourcePosition, SourceSpan, Statement, StatementKind,
    TypeName,
};
use crate::lexer::lex;
use crate::parser::{parse_expression, ParseError};
use crate::tokens::TokenKind;

/// Parses a source file containing simple, line-oriented statements.
///
/// Block bodies, control-flow headers, and function declarations are added
/// by the later parser milestones.
pub fn parse_statements(source: &str) -> Result<Program, Vec<ParseError>> {
    let mut statements = Vec::new();
    let mut errors = Vec::new();

    for (line_index, line) in source.lines().enumerate() {
        let line_number = line_index + 1;
        let tokens = match lex(line) {
            Ok(tokens) => tokens,
            Err(line_errors) => {
                errors.extend(line_errors.into_iter().map(|mut error| {
                    error.span.start.line += line_index;
                    error.span.end.line += line_index;
                    ParseError { message: error.message, span: error.span }
                }));
                continue;
            }
        };

        let significant: Vec<_> = tokens.iter()
            .filter(|token| !matches!(token.kind, TokenKind::Newline | TokenKind::Eof))
            .collect();
        if significant.is_empty() {
            continue;
        }

        match parse_line_statement(line, line_number, &significant) {
            Ok(statement) => statements.push(statement),
            Err(mut line_errors) => errors.append(&mut line_errors),
        }
    }

    if errors.is_empty() {
        Ok(Program::new(statements))
    } else {
        Err(errors)
    }
}

fn parse_line_statement(
    line: &str,
    line_number: usize,
    tokens: &[&crate::tokens::Token],
) -> Result<Statement, Vec<ParseError>> {
    let first = tokens[0];
    let last = tokens[tokens.len() - 1];
    let statement_span = SourceSpan::new(
        SourcePosition { line: line_number, column: first.span.start.column },
        SourcePosition { line: line_number, column: last.span.end.column },
    );

    let kind = match first.kind {
        TokenKind::Let => parse_let(line, line_number, tokens)?,
        TokenKind::Return => {
            let expression = if tokens.len() == 1 {
                None
            } else {
                Some(parse_expression_from(line, line_number, tokens[1].span.start.column)?)
            };
            StatementKind::Return(expression)
        }
        TokenKind::Throw if tokens.len() > 1 => {
            StatementKind::Throw(parse_expression_from(line, line_number, tokens[1].span.start.column)?)
        }
        TokenKind::Throw => {
            return Err(vec![error_at("Expected an expression after 'throw'".into(), line_number, first.span)]);
        }
        TokenKind::Break if tokens.len() == 1 => StatementKind::Break,
        TokenKind::Continue if tokens.len() == 1 => StatementKind::Continue,
        TokenKind::Identifier if tokens.len() >= 3 => {
            if let Some(operator) = assignment_operator(tokens[1].kind) {
                let value = parse_expression_from(line, line_number, tokens[2].span.start.column)?;
                StatementKind::Assignment {
                    name: first.lexeme.clone(),
                    operator,
                    value,
                }
            } else {
                StatementKind::Expression(parse_expression_from(line, line_number, first.span.start.column)?)
            }
        }
        _ => StatementKind::Expression(parse_expression_from(line, line_number, first.span.start.column)?),
    };

    Ok(Statement::new(kind, statement_span))
}

fn parse_let(
    line: &str,
    line_number: usize,
    tokens: &[&crate::tokens::Token],
) -> Result<StatementKind, Vec<ParseError>> {
    if tokens.len() < 4 || tokens[1].kind != TokenKind::Identifier {
        return Err(vec![error_at("Expected 'let name = expression'".into(), line_number, tokens[0].span)]);
    }

    let mut equal_index = None;
    let mut declared_type = None;
    if tokens[2].kind == TokenKind::Colon {
        let annotation_end = tokens.iter().enumerate()
            .skip(3)
            .find(|(_, token)| token.kind == TokenKind::Equal)
            .map(|(index, _)| index);
        let Some(index) = annotation_end else {
            return Err(vec![error_at("Expected a type name followed by '='".into(), line_number, tokens[2].span)]);
        };
        if index == 3 {
            return Err(vec![error_at("Expected a type name after ':'".into(), line_number, tokens[2].span)]);
        }
        let chars: Vec<char> = line.chars().collect();
        let start = tokens[3].span.start.column.saturating_sub(1).min(chars.len());
        let end = tokens[index].span.start.column.saturating_sub(1).min(chars.len());
        let type_name: String = chars[start..end].iter().collect::<String>().trim().to_owned();
        if type_name.is_empty() {
            return Err(vec![error_at("Expected a type name after ':'".into(), line_number, tokens[2].span)]);
        }
        declared_type = Some(TypeName(type_name));
        equal_index = Some(index);
    } else if tokens[2].kind == TokenKind::Equal {
        equal_index = Some(2);
    }

    let equal_index = equal_index.ok_or_else(|| vec![
        error_at("Expected '=' after variable name".into(), line_number, tokens[2].span)
    ])?;
    if equal_index + 1 >= tokens.len() {
        return Err(vec![error_at("Expected an initializer expression".into(), line_number, tokens[equal_index].span)]);
    }

    let initializer = parse_expression_from(line, line_number, tokens[equal_index + 1].span.start.column)?;
    Ok(StatementKind::Let {
        name: tokens[1].lexeme.clone(),
        declared_type,
        initializer,
    })
}

fn parse_expression_from(
    line: &str,
    line_number: usize,
    start_column: usize,
) -> Result<Expression, Vec<ParseError>> {
    let expression_source: String = line.chars().skip(start_column.saturating_sub(1)).collect();
    parse_expression(&expression_source).map_err(|errors| errors.into_iter().map(|mut error| {
        error.span.start.line += line_number - 1;
        error.span.end.line += line_number - 1;
        error.span.start.column += start_column - 1;
        error.span.end.column += start_column - 1;
        error
    }).collect())
}

fn assignment_operator(kind: TokenKind) -> Option<AssignmentOperator> {
    Some(match kind {
        TokenKind::Equal => AssignmentOperator::Assign,
        TokenKind::PlusEqual => AssignmentOperator::Add,
        TokenKind::MinusEqual => AssignmentOperator::Subtract,
        TokenKind::StarEqual => AssignmentOperator::Multiply,
        TokenKind::SlashEqual => AssignmentOperator::Divide,
        TokenKind::PercentEqual => AssignmentOperator::Remainder,
        _ => return None,
    })
}

fn error_at(message: String, line: usize, span: SourceSpan) -> ParseError {
    ParseError {
        message,
        span: SourceSpan::new(
            SourcePosition { line, column: span.start.column },
            SourcePosition { line, column: span.end.column },
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::parse_statements;
    use crate::ast::{AssignmentOperator, ExpressionKind, Literal, StatementKind, TypeName};

    #[test]
    fn parses_inferred_and_typed_variable_declarations() {
        let program = parse_statements("let count = 3\nlet name: string = \"Javy\"").unwrap();
        assert_eq!(program.statements.len(), 2);
        assert!(matches!(&program.statements[0].kind, StatementKind::Let { name, declared_type: None, initializer } if name == "count" && initializer.kind == ExpressionKind::Literal(Literal::Int(3))));
        assert!(matches!(&program.statements[1].kind, StatementKind::Let { name, declared_type: Some(TypeName(ty)), .. } if name == "name" && ty == "string"));
    }

    #[test]
    fn parses_generic_task_type_annotations() {
        let program = parse_statements("let pending: Task<int> = task").unwrap();
        assert!(matches!(&program.statements[0].kind, StatementKind::Let {
            declared_type: Some(TypeName(name)), ..
        } if name == "Task<int>"));
    }

    #[test]
    fn parses_simple_and_compound_assignments() {
        let program = parse_statements("count = count + 1\ncount += 2\ncount %= 3").unwrap();
        assert!(matches!(&program.statements[0].kind, StatementKind::Assignment { operator: AssignmentOperator::Assign, .. }));
        assert!(matches!(&program.statements[1].kind, StatementKind::Assignment { operator: AssignmentOperator::Add, .. }));
        assert!(matches!(&program.statements[2].kind, StatementKind::Assignment { operator: AssignmentOperator::Remainder, .. }));
    }

    #[test]
    fn parses_return_break_continue_and_expression_statements() {
        let program = parse_statements("return 42\nreturn\nbreak\ncontinue\nprocess").unwrap();
        assert!(matches!(program.statements[0].kind, StatementKind::Return(Some(_))));
        assert!(matches!(program.statements[1].kind, StatementKind::Return(None)));
        assert!(matches!(program.statements[2].kind, StatementKind::Break));
        assert!(matches!(&program.statements[3].kind, StatementKind::Continue));
        assert!(matches!(&program.statements[4].kind, StatementKind::Expression(_)));
    }

    #[test]
    fn skips_blank_lines_and_preserves_line_numbers() {
        let program = parse_statements("\nlet x = 1\n\nreturn x").unwrap();
        assert_eq!(program.statements.len(), 2);
        assert_eq!(program.statements[1].span.start.line, 4);
    }

    #[test]
    fn reports_invalid_statements_with_source_locations() {
        let errors = parse_statements("let = 2\nreturn 1 +").unwrap_err();
        assert_eq!(errors.len(), 2);
        assert_eq!(errors[0].span.start.line, 1);
        assert_eq!(errors[1].span.start.line, 2);
    }
}
