use crate::ast::{BinaryOperator, Expression, ExpressionKind, Literal, SourceSpan, UnaryOperator};
use crate::lexer::{lex, LexError};
use crate::tokens::{Token, TokenKind};

/// A syntax error produced while parsing an expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
    pub span: SourceSpan,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} at {}:{}", self.message, self.span.start.line, self.span.start.column)
    }
}

impl std::error::Error for ParseError {}

impl From<LexError> for ParseError {
    fn from(error: LexError) -> Self {
        Self { message: error.message, span: error.span }
    }
}

/// Parses exactly one expression from source text.
pub fn parse_expression(source: &str) -> Result<Expression, Vec<ParseError>> {
    let tokens = lex(source).map_err(|errors| errors.into_iter().map(ParseError::from).collect::<Vec<_>>())?;
    Parser::new(tokens).parse()
}

struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self { Self { tokens, current: 0 } }

    fn parse(mut self) -> Result<Expression, Vec<ParseError>> {
        while self.matches(TokenKind::Newline) {}
        let expression = self.parse_precedence(1)?;
        while self.matches(TokenKind::Newline) {}
        if !self.check(TokenKind::Eof) {
            return Err(vec![self.error_here(format!("Unexpected token '{}'", self.peek().kind.as_str()))]);
        }
        Ok(expression)
    }

    // Precedence climbing: or < and < equality < comparison < additive < multiplicative.
    fn parse_precedence(&mut self, min_precedence: u8) -> Result<Expression, Vec<ParseError>> {
        let mut left = self.parse_unary()?;
        loop {
            let Some((precedence, operator)) = binary_operator(self.peek().kind) else { break };
            if precedence < min_precedence { break; }
            let operator_token = self.advance().clone();
            let right = self.parse_precedence(precedence + 1)?;
            let span = SourceSpan::new(left.span.start, right.span.end);
            let _ = operator_token;
            left = Expression::new(ExpressionKind::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
            }, span);
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expression, Vec<ParseError>> {
        if self.matches(TokenKind::Await) {
            let token = self.previous().clone();
            let operand = self.parse_unary()?;
            let span = SourceSpan::new(token.span.start, operand.span.end);
            return Ok(Expression::new(ExpressionKind::Await(Box::new(operand)), span));
        }
        if self.matches(TokenKind::Minus) || self.matches(TokenKind::Not) {
            let token = self.previous().clone();
            let operator = if token.kind == TokenKind::Minus { UnaryOperator::Negate } else { UnaryOperator::Not };
            let operand = self.parse_unary()?;
            let span = SourceSpan::new(token.span.start, operand.span.end);
            return Ok(Expression::new(ExpressionKind::Unary { operator, operand: Box::new(operand) }, span));
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expression, Vec<ParseError>> {
        let token = self.advance().clone();
        let mut expression = match token.kind {
            TokenKind::Integer => {
                let value = token.lexeme.parse::<i64>().map_err(|_| vec![ParseError {
                    message: "Integer literal is outside the supported range".into(), span: token.span,
                }])?;
                Expression::new(ExpressionKind::Literal(Literal::Int(value)), token.span)
            }
            TokenKind::Float => {
                let value = token.lexeme.parse::<f64>().map_err(|_| vec![ParseError {
                    message: "Invalid float literal".into(), span: token.span,
                }])?;
                Expression::new(ExpressionKind::Literal(Literal::Float(value)), token.span)
            }
            TokenKind::String => Expression::new(ExpressionKind::Literal(Literal::String(token.lexeme)), token.span),
            TokenKind::True => Expression::new(ExpressionKind::Literal(Literal::Bool(true)), token.span),
            TokenKind::False => Expression::new(ExpressionKind::Literal(Literal::Bool(false)), token.span),
            TokenKind::Null => Expression::new(ExpressionKind::Literal(Literal::Null), token.span),
            TokenKind::Identifier => Expression::new(ExpressionKind::Identifier(token.lexeme), token.span),
            TokenKind::LeftParen => {
                let inner = self.parse_precedence(1)?;
                if !self.matches(TokenKind::RightParen) {
                    return Err(vec![self.error_here("Expected ')' after expression".into())]);
                }
                let end = self.previous().span.end;
                Expression::new(ExpressionKind::Group(Box::new(inner)), SourceSpan::new(token.span.start, end))
            }
            TokenKind::Eof => return Err(vec![ParseError {
                message: "Expected an expression, found end of file".into(), span: token.span,
            }]),
            _ => return Err(vec![ParseError {
                message: format!("Expected an expression, found '{}'", token.kind.as_str()), span: token.span,
            }]),
        };
        // Dotted names are standard-library namespaces, e.g. string.upper(...).
        while self.matches(TokenKind::Dot) {
            let member = self.advance().clone();
            if member.kind != TokenKind::Identifier {
                return Err(vec![ParseError { message: "Expected a member name after '.'".into(), span: member.span }]);
            }
            let ExpressionKind::Identifier(ref current) = expression.kind else {
                return Err(vec![ParseError { message: "Member access is only supported on module names".into(), span: expression.span }]);
            };
            expression = Expression::new(
                ExpressionKind::Identifier(format!("{current}.{}", member.lexeme)),
                SourceSpan::new(expression.span.start, member.span.end),
            );
        }
        while self.matches(TokenKind::LeftParen) {
            let mut arguments = Vec::new();
            if !self.check(TokenKind::RightParen) {
                loop {
                    arguments.push(self.parse_precedence(1)?);
                    if !self.matches(TokenKind::Comma) { break; }
                }
            }
            if !self.matches(TokenKind::RightParen) {
                return Err(vec![self.error_here("Expected ')' after function arguments".into())]);
            }
            let end = self.previous().span.end;
            expression = Expression::new(ExpressionKind::Call {
                callee: Box::new(expression.clone()),
                arguments,
            }, SourceSpan::new(expression.span.start, end));
        }
        Ok(expression)
    }

    fn peek(&self) -> &Token { &self.tokens[self.current] }
    fn previous(&self) -> &Token { &self.tokens[self.current - 1] }
    fn check(&self, kind: TokenKind) -> bool { self.peek().kind == kind }
    fn matches(&mut self, kind: TokenKind) -> bool {
        if self.check(kind) { self.advance(); true } else { false }
    }
    fn advance(&mut self) -> &Token {
        let index = self.current;
        if self.current + 1 < self.tokens.len() { self.current += 1; }
        &self.tokens[index]
    }
    fn error_here(&self, message: String) -> ParseError {
        ParseError { message, span: self.peek().span }
    }
}

fn binary_operator(kind: TokenKind) -> Option<(u8, BinaryOperator)> {
    Some(match kind {
        TokenKind::Or => (1, BinaryOperator::Or),
        TokenKind::And => (2, BinaryOperator::And),
        TokenKind::Pipe => (3, BinaryOperator::BitOr),
        TokenKind::Caret => (4, BinaryOperator::BitXor),
        TokenKind::Amp => (5, BinaryOperator::BitAnd),
        TokenKind::EqualEqual => (6, BinaryOperator::Equal),
        TokenKind::BangEqual => (6, BinaryOperator::NotEqual),
        TokenKind::Greater => (7, BinaryOperator::Greater),
        TokenKind::GreaterEqual => (7, BinaryOperator::GreaterEqual),
        TokenKind::Less => (7, BinaryOperator::Less),
        TokenKind::LessEqual => (7, BinaryOperator::LessEqual),
        TokenKind::ShiftLeft => (8, BinaryOperator::ShiftLeft),
        TokenKind::ShiftRight => (8, BinaryOperator::ShiftRight),
        TokenKind::Plus => (9, BinaryOperator::Add),
        TokenKind::Minus => (9, BinaryOperator::Subtract),
        TokenKind::Star => (10, BinaryOperator::Multiply),
        TokenKind::Slash => (10, BinaryOperator::Divide),
        TokenKind::Percent => (10, BinaryOperator::Remainder),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::parse_expression;
    use crate::ast::{BinaryOperator as B, ExpressionKind as E, Literal, UnaryOperator};

    #[test]
    fn multiplication_has_higher_precedence_than_addition() {
        let ast = parse_expression("10 + 5 * 2").unwrap();
        let E::Binary { left, operator: B::Add, right } = ast.kind else { panic!("expected addition") };
        assert_eq!(left.kind, E::Literal(Literal::Int(10)));
        assert!(matches!(right.kind, E::Binary { operator: B::Multiply, .. }));
    }

    #[test]
    fn parentheses_override_precedence() {
        let ast = parse_expression("(10 + 5) * 2").unwrap();
        let E::Binary { left, operator: B::Multiply, .. } = ast.kind else { panic!("expected multiplication") };
        assert!(matches!(left.kind, E::Group(_)));
    }

    #[test]
    fn parses_logical_and_comparison_precedence() {
        let ast = parse_expression("age >= 18 and active or not blocked").unwrap();
        let E::Binary { operator: B::Or, left, .. } = ast.kind else { panic!("expected or") };
        assert!(matches!(left.kind, E::Binary { operator: B::And, .. }));
    }

    #[test]
    fn parses_literals_and_unary_operators() {
        assert!(matches!(parse_expression("-12").unwrap().kind, E::Unary { operator: UnaryOperator::Negate, .. }));
        assert_eq!(parse_expression("true").unwrap().kind, E::Literal(Literal::Bool(true)));
        assert_eq!(parse_expression("\"hi\"").unwrap().kind, E::Literal(Literal::String("hi".into())));
    }

    #[test]
    fn rejects_missing_operands_and_trailing_tokens() {
        assert!(parse_expression("1 +").is_err());
        assert!(parse_expression("1 2").is_err());
        assert!(parse_expression("(1 + 2").is_err());
    }

    #[test]
    fn parses_nested_and_chained_function_calls() {
        let ast = parse_expression("outer(inner(2), 3)").unwrap();
        let E::Call { callee, arguments } = ast.kind else { panic!("expected call") };
        assert!(matches!(callee.kind, E::Identifier(ref name) if name == "outer"));
        assert_eq!(arguments.len(), 2);
        assert!(matches!(arguments[0].kind, E::Call { .. }));
        assert!(matches!(parse_expression("factory()(1)").unwrap().kind, E::Call { .. }));
    }

    #[test]
    fn parses_namespaced_standard_library_calls() {
        let ast = parse_expression(r#"string.upper("javser")"#).unwrap();
        let E::Call { callee, arguments } = ast.kind else { panic!("expected call") };
        assert!(matches!(callee.kind, E::Identifier(ref name) if name == "string.upper"));
        assert_eq!(arguments.len(), 1);
    }

    #[test]
    fn parses_await_prefix_expression() {
        let ast = parse_expression("await load_data()").unwrap();
        assert!(matches!(ast.kind, E::Await(inner) if matches!(inner.kind, E::Call { .. })));
    }

    #[test]
    fn parses_symbolic_logical_and_bitwise_precedence() {
        let logical = parse_expression("true && false || true").unwrap();
        assert!(matches!(logical.kind, E::Binary { operator: B::Or, left, .. }
            if matches!(left.kind, E::Binary { operator: B::And, .. })));

        let bitwise = parse_expression("1 | 2 ^ 3 & 4").unwrap();
        assert!(matches!(bitwise.kind, E::Binary { operator: B::BitOr, right, .. }
            if matches!(right.kind, E::Binary { operator: B::BitXor, .. })));
        assert!(matches!(parse_expression("8 << 1 + 2").unwrap().kind,
            E::Binary { operator: B::ShiftLeft, right, .. }
            if matches!(right.kind, E::Binary { operator: B::Add, .. })));
    }

    #[test]
    fn preserves_source_spans() {
        let ast = parse_expression("10 + 2").unwrap();
        assert_eq!(ast.span.start.column, 1);
        assert_eq!(ast.span.end.column, 7);
    }
}
