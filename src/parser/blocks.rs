use crate::ast::{CatchClause, IfBranch, Parameter, Program, SourcePosition, SourceSpan, Statement, StatementKind, TypeName};
use crate::lexer::lex;
use crate::parser::{parse_expression, parse_statements, ParseError};
use crate::tokens::{Token, TokenKind};

/// Parses line-oriented Javser statements together with nested control-flow blocks.
/// A closing brace must be on its own line; opening braces may follow a header.
pub fn parse_blocks(source: &str) -> Result<Program, Vec<ParseError>> {
    let lines: Vec<&str> = source.lines().collect();
    let mut parser = BlockParser { lines, current: 0, errors: Vec::new() };
    let statements = parser.parse_body(false);
    if !parser.errors.is_empty() {
        return Err(parser.errors);
    }
    Ok(Program::new(statements))
}

struct BlockParser<'a> {
    lines: Vec<&'a str>,
    current: usize,
    errors: Vec<ParseError>,
}

impl BlockParser<'_> {
    fn parse_body(&mut self, expect_close: bool) -> Vec<Statement> {
        let mut statements = Vec::new();
        while self.current < self.lines.len() {
            let line_number = self.current + 1;
            let line = self.lines[self.current];
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with("//") {
                self.current += 1;
                continue;
            }
            if expect_close && (trimmed.starts_with("} else") || trimmed.starts_with("} catch") || trimmed.starts_with("} finally")) {
                // Leave the combined closing-brace/else header for parse_if.
                return statements;
            }
            if trimmed == "}" {
                self.current += 1;
                if expect_close { return statements; }
                self.errors.push(error("Unexpected closing '}'".into(), line_number, 1, line.len() + 1));
                continue;
            }

            match self.parse_control_header(line, line_number) {
                Ok(Some(statement)) => statements.push(statement),
                Ok(None) => match parse_statements(line) {
                    Ok(program) => {
                        if let Some(mut statement) = program.statements.into_iter().next() {
                            shift_statement_line(&mut statement, line_number);
                            statements.push(statement);
                        }
                        self.current += 1;
                    }
                    Err(errors) => {
                        self.errors.extend(errors.into_iter().map(|mut e| {
                            shift_error_line(&mut e, line_number);
                            e
                        }));
                        self.current += 1;
                    }
                },
                Err(errors) => {
                    self.errors.extend(errors);
                    self.current += 1;
                }
            }
        }
        if expect_close {
            let line = self.lines.len().max(1);
            self.errors.push(error("Unclosed block; expected '}'".into(), line, 1, 1));
        }
        statements
    }

    fn parse_control_header(
        &mut self,
        line: &str,
        line_number: usize,
    ) -> Result<Option<Statement>, Vec<ParseError>> {
        let tokens = lex(line).map_err(|errors| errors.into_iter().map(|e| ParseError {
            message: e.message,
            span: shift_span_line(e.span, line_number),
        }).collect::<Vec<_>>())?;
        let significant: Vec<&Token> = tokens.iter()
            .filter(|t| !matches!(t.kind, TokenKind::Newline | TokenKind::Eof))
            .collect();
        if significant.is_empty() { return Ok(None); }
        let first = significant[0];
        if !matches!(first.kind, TokenKind::If | TokenKind::While | TokenKind::Loop | TokenKind::For | TokenKind::Else | TokenKind::Fn | TokenKind::Async | TokenKind::Try) {
            return Ok(None);
        }
        if significant.last().map(|t| t.kind) != Some(TokenKind::LeftBrace) {
            return Err(vec![error("Expected '{' at the end of control-flow header".into(), line_number, first.span.start.column, line.len() + 1)]);
        }

        let start = first.span.start.column;
        let end_brace = significant.last().unwrap().span.start.column;
        // Consume the header before recursively parsing its body.
        self.current += 1;
        let kind = match first.kind {
            TokenKind::Fn | TokenKind::Async => self.parse_function(line, line_number, &significant)?,
            TokenKind::Try => self.parse_try(line, line_number, &significant)?,
            TokenKind::If => self.parse_if(line, line_number, &significant)?,
            TokenKind::While => {
                let condition = parse_expression_slice(line, first.span.end.column, end_brace, line_number)?;
                let body = self.parse_body(true);
                StatementKind::While { condition, body }
            }
            TokenKind::Loop => {
                if significant.len() != 2 {
                    return Err(vec![error("The 'loop' header does not take a condition".into(), line_number, first.span.end.column, end_brace)]);
                }
                let body = self.parse_body(true);
                StatementKind::Loop { body }
            }
            TokenKind::For => {
                let (variable, from, to, step) = parse_for_header(line, line_number, &significant)?;
                let body = self.parse_body(true);
                StatementKind::For { variable, start: from, end: to, step, body }
            }
            TokenKind::Else => {
                return Err(vec![error("'else' must immediately follow an 'if' block".into(), line_number, start, end_brace)]);
            }
            _ => unreachable!(),
        };
        let finish_line = self.current.max(line_number);
        let span = SourceSpan::new(
            SourcePosition { line: line_number, column: start },
            SourcePosition { line: finish_line, column: self.lines.get(finish_line.saturating_sub(1)).map_or(1, |s| s.len() + 1) },
        );
        Ok(Some(Statement::new(kind, span)))
    }

    fn parse_try(
        &mut self,
        line: &str,
        line_number: usize,
        tokens: &[&Token],
    ) -> Result<StatementKind, Vec<ParseError>> {
        if tokens.len() != 2 || tokens[1].kind != TokenKind::LeftBrace {
            return Err(vec![error("Expected 'try {'".into(), line_number, tokens[0].span.start.column, line.len() + 1)]);
        }

        let body = self.parse_body(true);
        let mut catches = Vec::new();
        let mut finally_body = None;

        loop {
            let Some(next_line) = self.lines.get(self.current).copied() else { break };
            let trimmed = next_line.trim();
            let header = if trimmed.starts_with('}') {
                trimmed[1..].trim_start()
            } else {
                trimmed
            };
            if !header.starts_with("catch") && !header.starts_with("finally") {
                break;
            }

            let header_line = self.current + 1;
            let header_offset = next_line.find(header).unwrap_or(0);
            let header_tokens = lex(header).map_err(|errors| errors.into_iter().map(|e| ParseError {
                message: e.message,
                span: shift_span_line(e.span, header_line),
            }).collect::<Vec<_>>())?;
            let significant: Vec<&Token> = header_tokens.iter()
                .filter(|token| !matches!(token.kind, TokenKind::Newline | TokenKind::Eof))
                .collect();
            if significant.last().map(|token| token.kind) != Some(TokenKind::LeftBrace) {
                return Err(vec![error("Expected '{' after catch/finally header".into(), header_line, header_offset + 1, next_line.len() + 1)]);
            }

            match significant[0].kind {
                TokenKind::Catch => {
                    let (error_name, error_type) = match significant.as_slice() {
                        [_, brace] if brace.kind == TokenKind::LeftBrace => (None, None),
                        [_, open, name, close, brace]
                            if open.kind == TokenKind::LeftParen
                                && name.kind == TokenKind::Identifier
                                && close.kind == TokenKind::RightParen
                                && brace.kind == TokenKind::LeftBrace => (Some(name.lexeme.clone()), None),
                        [_, open, name, colon, ty, close, brace]
                            if open.kind == TokenKind::LeftParen
                                && name.kind == TokenKind::Identifier
                                && colon.kind == TokenKind::Colon
                                && ty.kind == TokenKind::Identifier
                                && close.kind == TokenKind::RightParen
                                && brace.kind == TokenKind::LeftBrace => (Some(name.lexeme.clone()), Some(TypeName(ty.lexeme.clone()))),
                        _ => return Err(vec![error("Use 'catch {', 'catch (error) {' or 'catch (err: RuntimeError) {'".into(), header_line, header_offset + 1, next_line.len() + 1)]),
                    };
                    self.current += 1;
                    let catch_body = self.parse_body(true);
                    catches.push(CatchClause {
                        error_name,
                        error_type,
                        body: catch_body,
                        span: SourceSpan::new(
                            SourcePosition { line: header_line, column: header_offset + 1 },
                            SourcePosition { line: self.current.max(header_line), column: 1 },
                        ),
                    });
                }
                TokenKind::Finally => {
                    if significant.len() != 2 {
                        return Err(vec![error("Expected 'finally {'".into(), header_line, header_offset + 1, next_line.len() + 1)]);
                    }
                    self.current += 1;
                    finally_body = Some(self.parse_body(true));
                    break;
                }
                _ => break,
            }
        }

        if catches.is_empty() && finally_body.is_none() {
            return Err(vec![error("A try block requires catch or finally".into(), line_number, tokens[0].span.start.column, line.len() + 1)]);
        }
        Ok(StatementKind::Try { body, catches, finally_body })
    }

    fn parse_function(
        &mut self,
        line: &str,
        line_number: usize,
        tokens: &[&Token],
    ) -> Result<StatementKind, Vec<ParseError>> {
        let is_async = tokens.first().is_some_and(|token| token.kind == TokenKind::Async);
        let offset = if is_async { 2 } else { 1 };
        if (is_async && tokens.get(1).map(|token| token.kind) != Some(TokenKind::Fn))
            || tokens.len() < offset + 3
            || tokens[offset].kind != TokenKind::Identifier
            || tokens[offset + 1].kind != TokenKind::LeftParen
        {
            return Err(vec![error(
                "Expected 'fn name(parameters) -> type {' or 'async fn name(parameters) -> type {'".into(),
                line_number, tokens[0].span.start.column, line.len() + 1
            )]);
        }
        let close_index = tokens.iter().position(|token| token.kind == TokenKind::RightParen)
            .ok_or_else(|| vec![error("Expected ')' after function parameters".into(), line_number, 1, line.len() + 1)])?;
        if close_index <= offset + 1 {
            return Err(vec![error("Malformed function parameter list".into(), line_number, 1, line.len() + 1)]);
        }
        let return_type = if tokens.get(close_index + 1).map(|token| token.kind) == Some(TokenKind::Arrow) {
            if close_index + 3 != tokens.len() - 1 || tokens[close_index + 2].kind != TokenKind::Identifier {
                return Err(vec![error("Expected a return type followed by '{'".into(), line_number, tokens[close_index + 1].span.end.column, line.len() + 1)]);
            }
            Some(TypeName(tokens[close_index + 2].lexeme.clone()))
        } else {
            if close_index + 1 != tokens.len() - 1 || tokens[close_index + 1].kind != TokenKind::LeftBrace {
                return Err(vec![error("Expected '{' or '-> return_type {' after parameters".into(), line_number, tokens[close_index].span.end.column, line.len() + 1)]);
            }
            None
        };
        let parameters = parse_parameters(line, line_number, &tokens[offset + 2..close_index])?;
        let body = self.parse_body(true);
        if is_async {
            Ok(StatementKind::AsyncFunction {
                name: tokens[offset].lexeme.clone(),
                parameters,
                return_type,
                body,
            })
        } else {
            Ok(StatementKind::Function {
                name: tokens[offset].lexeme.clone(),
                parameters,
                return_type,
                body,
            })
        }
    }

    fn parse_if(
        &mut self,
        line: &str,
        line_number: usize,
        tokens: &[&Token],
    ) -> Result<StatementKind, Vec<ParseError>> {
        let brace_col = tokens.last().unwrap().span.start.column;
        let condition = parse_expression_slice(line, tokens[0].span.end.column, brace_col, line_number)?;
        let body = self.parse_body(true);
        let mut branches = vec![IfBranch {
            condition,
            body,
            span: SourceSpan::new(tokens[0].span.start, SourcePosition { line: self.current.max(line_number), column: 1 }),
        }];
        let mut else_branch = None;

        let header_indent = line.len() - line.trim_start().len();
        loop {
            let Some(next) = self.lines.get(self.current).copied() else { break };
            let next_indent = next.len() - next.trim_start().len();
            if next_indent != header_indent { break; }
            let trimmed = next.trim();
            let header = if trimmed.starts_with("} else") {
                trimmed.strip_prefix('}').unwrap().trim_start()
            } else if trimmed.starts_with("else") {
                trimmed
            } else {
                break;
            };
            let header_offset = next.find(header).unwrap_or(0);
            let else_tokens = lex(header).map_err(|errors| errors.into_iter().map(|e| ParseError {
                message: e.message,
                span: shift_span_line(e.span, self.current + 1),
            }).collect::<Vec<_>>())?;
            let sig: Vec<&Token> = else_tokens.iter()
                .filter(|t| !matches!(t.kind, TokenKind::Newline | TokenKind::Eof))
                .collect();
            let current_line = self.current + 1;
            if sig.last().map(|t| t.kind) != Some(TokenKind::LeftBrace) {
                return Err(vec![error("Expected '{' after else header".into(), current_line, header_offset + 1, next.len() + 1)]);
            }
            self.current += 1;
            if sig.first().map(|t| t.kind) == Some(TokenKind::Else) && sig.get(1).map(|t| t.kind) == Some(TokenKind::If) {
                let cond = parse_expression_slice(header, sig[1].span.end.column, sig.last().unwrap().span.start.column, current_line)?;
                let branch_body = self.parse_body(true);
                branches.push(IfBranch {
                    condition: cond,
                    body: branch_body,
                    span: SourceSpan::new(
                        SourcePosition { line: current_line, column: header_offset + sig[1].span.start.column },
                        SourcePosition { line: self.current.max(current_line), column: 1 },
                    ),
                });
            } else if sig.len() == 2 && sig[0].kind == TokenKind::Else {
                else_branch = Some(self.parse_body(true));
                break;
            } else {
                return Err(vec![error("Invalid else header; use 'else if condition {' or 'else {'".into(), current_line, header_offset + 1, next.len() + 1)]);
            }
        }
        Ok(StatementKind::If { branches, else_branch })
    }
}

fn parse_parameters(line: &str, line_number: usize, tokens: &[&Token]) -> Result<Vec<Parameter>, Vec<ParseError>> {
    if tokens.is_empty() { return Ok(Vec::new()); }
    let mut groups: Vec<Vec<&Token>> = vec![Vec::new()];
    for token in tokens {
        if token.kind == TokenKind::Comma {
            groups.push(Vec::new());
        } else {
            groups.last_mut().unwrap().push(*token);
        }
    }
    let mut parameters = Vec::new();
    for group in groups {
        if group.len() < 3 || group[0].kind != TokenKind::Identifier || group[1].kind != TokenKind::Colon || group[2].kind != TokenKind::Identifier {
            return Err(vec![error("Expected parameter in the form 'name: type'".into(), line_number, group.first().map_or(1, |t| t.span.start.column), group.last().map_or(1, |t| t.span.end.column))]);
        }
        let default_index = group.iter().position(|t| t.kind == TokenKind::Equal);
        let default_value = if let Some(index) = default_index {
            if index != 3 || index + 1 >= group.len() {
                return Err(vec![error("Expected one default value after '='".into(), line_number, group[index].span.start.column, group.last().unwrap().span.end.column)]);
            }
            Some(parse_expression_slice(line, group[index + 1].span.start.column, group.last().unwrap().span.end.column, line_number)?)
        } else { None };
        parameters.push(Parameter {
            name: group[0].lexeme.clone(),
            parameter_type: TypeName(group[2].lexeme.clone()),
            default_value,
            span: SourceSpan::new(group[0].span.start, group.last().unwrap().span.end),
        });
    }
    Ok(parameters)
}

fn parse_for_header(line: &str, line_number: usize, tokens: &[&Token]) -> Result<(String, crate::ast::Expression, crate::ast::Expression, Option<crate::ast::Expression>), Vec<ParseError>> {
    if tokens.len() < 6 || tokens[1].kind != TokenKind::Identifier || tokens[2].kind != TokenKind::From {
        return Err(vec![error("Expected 'for name from start to end {'".into(), line_number, tokens[0].span.start.column, line.len() + 1)]);
    }
    let to_index = tokens.iter().position(|t| t.kind == TokenKind::To)
        .ok_or_else(|| vec![error("Expected 'to' in for range".into(), line_number, 1, line.len() + 1)])?;
    let step_index = tokens.iter().position(|t| t.kind == TokenKind::Step);
    let brace_index = tokens.len() - 1;
    let start = parse_expression_slice(line, tokens[2].span.end.column, tokens[to_index].span.start.column, line_number)?;
    let end_limit = step_index.map(|i| tokens[i].span.start.column).unwrap_or(tokens[brace_index].span.start.column);
    let end = parse_expression_slice(line, tokens[to_index].span.end.column, end_limit, line_number)?;
    let step = if let Some(i) = step_index {
        Some(parse_expression_slice(line, tokens[i].span.end.column, tokens[brace_index].span.start.column, line_number)?)
    } else { None };
    Ok((tokens[1].lexeme.clone(), start, end, step))
}

fn parse_expression_slice(line: &str, start_column: usize, end_column: usize, line_number: usize) -> Result<crate::ast::Expression, Vec<ParseError>> {
    let chars: Vec<char> = line.chars().collect();
    let start = start_column.saturating_sub(1).min(chars.len());
    let end = end_column.saturating_sub(1).min(chars.len());
    if start >= end {
        return Err(vec![error("Expected an expression".into(), line_number, start_column, end_column)]);
    }
    let source: String = chars[start..end].iter().collect();
    parse_expression(source.trim()).map_err(|errors| errors.into_iter().map(|mut e| {
        e.span.start.line = line_number;
        e.span.end.line = line_number;
        e.span.start.column += start_column - 1;
        e.span.end.column += start_column - 1;
        e
    }).collect())
}

fn shift_statement_line(statement: &mut Statement, line: usize) {
    statement.span.start.line += line - 1;
    statement.span.end.line += line - 1;
}

fn shift_span_line(mut span: SourceSpan, line: usize) -> SourceSpan {
    span.start.line += line - 1;
    span.end.line += line - 1;
    span
}

fn shift_error_line(error: &mut ParseError, line: usize) {
    error.span = shift_span_line(error.span, line);
}

fn error(message: String, line: usize, start: usize, end: usize) -> ParseError {
    ParseError {
        message,
        span: SourceSpan::new(
            SourcePosition { line, column: start },
            SourcePosition { line, column: end.max(start) },
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::parse_blocks;
    use crate::ast::StatementKind;

    #[test]
    fn parses_nested_blocks_and_if_else_chain() {
        let source = "if age >= 18 {\n    if active {\n        let status = 1\n    }\n} else if age >= 13 {\n    let status = 2\n} else {\n    let status = 3\n}";
        let program = parse_blocks(source).unwrap();
        assert_eq!(program.statements.len(), 1);
        let StatementKind::If { branches, else_branch } = &program.statements[0].kind else { panic!("expected if"); };
        assert_eq!(branches.len(), 2);
        assert!(else_branch.is_some());
        assert!(matches!(&branches[0].body[0].kind, StatementKind::If { .. }));
    }

    #[test]
    fn parses_while_loop_and_for_range_with_step() {
        let source = "while count < 5 {\n    count += 1\n}\nloop {\n    break\n}\nfor i from 5 to 1 step -1 {\n    continue\n}";
        let program = parse_blocks(source).unwrap();
        assert_eq!(program.statements.len(), 3);
        assert!(matches!(&program.statements[0].kind, StatementKind::While { .. }));
        assert!(matches!(&program.statements[1].kind, StatementKind::Loop { .. }));
        assert!(matches!(&program.statements[2].kind, StatementKind::For { step: Some(_), .. }));
    }

    #[test]
    fn parses_function_signatures_defaults_and_bodies() {
        let source = "fn add(a: int, b: int = 2) -> int {\n    let total = a + b\n    return total\n}\nfn main() -> int {\n    return add(3)\n}";
        let program = parse_blocks(source).unwrap();
        assert_eq!(program.statements.len(), 2);
        let StatementKind::Function { name, parameters, return_type, body } = &program.statements[0].kind else { panic!("expected function") };
        assert_eq!(name, "add");
        assert_eq!(parameters.len(), 2);
        assert!(parameters[1].default_value.is_some());
        assert_eq!(return_type.as_ref().unwrap().0, "int");
        assert_eq!(body.len(), 2);
        let StatementKind::Function { parameters, .. } = &program.statements[1].kind else { panic!("expected main") };
        assert!(parameters.is_empty());
    }

    #[test]
    fn parses_async_function_declaration() {
        let program = parse_blocks("async fn load(value: int) -> int {\\n    return value\\n}").unwrap();
        assert!(matches!(&program.statements[0].kind, StatementKind::AsyncFunction { name, parameters, .. } if name == "load" && parameters.len() == 1));
    }

    #[test]
    fn parses_function_without_return_type() {
        let program = parse_blocks("fn main() {\n    let answer: int = 42\n}\n").unwrap();
        let StatementKind::Function { name, return_type, body, .. } = &program.statements[0].kind else { panic!("expected function"); };
        assert_eq!(name, "main");
        assert!(return_type.is_none());
        assert_eq!(body.len(), 1);
    }

    #[test]
    fn rejects_malformed_function_signatures() {
        assert!(parse_blocks("fn broken(a int) -> int {\n}\n").is_err());
        assert!(parse_blocks("fn broken(a: int) int {\n}\n").is_err());
        assert!(parse_blocks("fn broken(a: int = ) -> int {\n}\n").is_err());
    }

    #[test]
    fn reports_unclosed_and_unexpected_braces() {
        assert!(parse_blocks("if true {\nlet x = 1").is_err());
        assert!(parse_blocks("}\nlet x = 1").is_err());
    }

    #[test]
    fn reports_missing_control_flow_expressions() {
        assert!(parse_blocks("if {\n}\n").is_err());
        assert!(parse_blocks("for i from 1 {\n}\n").is_err());
    }

    #[test]
    fn parses_try_catch_and_finally_blocks() {
        let source = "try {\n    throw \"failed\"\n} catch (err: RuntimeError) {\n    let handled = true\n} finally {\n    let cleaned = true\n}";
        let program = parse_blocks(source).unwrap();
        let StatementKind::Try { body, catches, finally_body } = &program.statements[0].kind else {
            panic!("expected try statement");
        };
        assert_eq!(body.len(), 1);
        assert_eq!(catches.len(), 1);
        assert_eq!(catches[0].error_name.as_deref(), Some("err"));
        assert_eq!(catches[0].error_type.as_ref().map(|ty| ty.0.as_str()), Some("RuntimeError"));
        assert!(finally_body.is_some());
    }

    #[test]
    fn parses_try_with_finally_without_catch() {
        let program = parse_blocks("try {\n    let value = 1\n} finally {\n    let cleaned = true\n}").unwrap();
        assert!(matches!(&program.statements[0].kind, StatementKind::Try { catches, finally_body: Some(_), .. } if catches.is_empty()));
    }
}
