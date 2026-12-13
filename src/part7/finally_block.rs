//! Static validation for finally clauses.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinallyBlock {
    pub try_line: usize,
    pub catch_line: usize,
    pub finally_line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum TokenKind {
    Word(String),
    OpenBrace,
    CloseBrace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Token {
    kind: TokenKind,
    line: usize,
}

fn tokenize(source: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut line = 1;

    while i < chars.len() {
        match chars[i] {
            '\n' => { line += 1; i += 1; }
            '/' if chars.get(i + 1) == Some(&'/') => {
                i += 2;
                while i < chars.len() && chars[i] != '\n' { i += 1; }
            }
            '"' | '\'' => {
                let quote = chars[i];
                let start_line = line;
                i += 1;
                let mut closed = false;
                while i < chars.len() {
                    match chars[i] {
                        '\\' => {
                            i += 1;
                            if i < chars.len() {
                                if chars[i] == '\n' { line += 1; }
                                i += 1;
                            }
                        }
                        c if c == quote => { i += 1; closed = true; break; }
                        '\n' => { line += 1; i += 1; }
                        _ => i += 1,
                    }
                }
                if !closed {
                    return Err(format!("Unterminated string starting at line {}", start_line));
                }
            }
            '{' => { tokens.push(Token { kind: TokenKind::OpenBrace, line }); i += 1; }
            '}' => { tokens.push(Token { kind: TokenKind::CloseBrace, line }); i += 1; }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') { i += 1; }
                let word: String = chars[start..i].iter().collect();
                tokens.push(Token { kind: TokenKind::Word(word), line });
            }
            _ => i += 1,
        }
    }

    Ok(tokens)
}

struct Validator {
    tokens: Vec<Token>,
    index: usize,
    blocks: Vec<FinallyBlock>,
}

impl Validator {
    fn current_word(&self, expected: &str) -> bool {
        matches!(self.tokens.get(self.index).map(|t| &t.kind), Some(TokenKind::Word(word)) if word == expected)
    }

    fn consume_braced_body(&mut self, owner: &str) -> Result<(), String> {
        let Some(token) = self.tokens.get(self.index) else {
            return Err(format!("Expected '{{' after {}", owner));
        };
        if token.kind != TokenKind::OpenBrace {
            return Err(format!("Expected '{{' after {} at line {}", owner, token.line));
        }
        self.index += 1;
        self.parse_scope(true)
    }

    fn parse_try(&mut self, try_line: usize) -> Result<(), String> {
        self.index += 1;
        self.consume_braced_body("try")?;

        if !self.current_word("catch") {
            let line = self.tokens.get(self.index).map(|t| t.line).unwrap_or(try_line);
            return Err(format!("Expected 'catch' after try block at line {}", line));
        }
        let catch_line = self.tokens[self.index].line;
        self.index += 1;

        let Some(token) = self.tokens.get(self.index) else {
            return Err(format!("Expected catch variable at line {}", catch_line));
        };
        match &token.kind {
            TokenKind::Word(name) if name != "finally" && name != "try" && name != "catch" => self.index += 1,
            _ => return Err(format!("Expected catch variable after 'catch' at line {}", catch_line)),
        }
        self.consume_braced_body("catch")?;

        if self.current_word("finally") {
            let finally_line = self.tokens[self.index].line;
            self.index += 1;
            self.consume_braced_body("finally")?;
            self.blocks.push(FinallyBlock { try_line, catch_line, finally_line });
        }
        Ok(())
    }

    fn parse_scope(&mut self, stop_at_close: bool) -> Result<(), String> {
        while self.index < self.tokens.len() {
            match self.tokens[self.index].kind.clone() {
                TokenKind::Word(word) if word == "try" => {
                    let line = self.tokens[self.index].line;
                    self.parse_try(line)?;
                }
                TokenKind::Word(word) if word == "finally" => {
                    return Err(format!("Orphan 'finally' clause at line {}", self.tokens[self.index].line));
                }
                TokenKind::Word(word) if word == "catch" => {
                    return Err(format!("Orphan 'catch' clause at line {}", self.tokens[self.index].line));
                }
                TokenKind::OpenBrace => {
                    self.index += 1;
                    self.parse_scope(true)?;
                }
                TokenKind::CloseBrace => {
                    let line = self.tokens[self.index].line;
                    self.index += 1;
                    if stop_at_close { return Ok(()); }
                    return Err(format!("Unexpected '}}' at line {}", line));
                }
                _ => self.index += 1,
            }
        }
        if stop_at_close {
            return Err("Unclosed block: expected '}'".to_string());
        }
        Ok(())
    }
}

/// Validates try/catch/finally structures.
///
/// The current Javser grammar requires catch; finally is optional and follows it.
/// This performs static structure checks only.
pub fn validate_finally(source: &str) -> Result<Vec<FinallyBlock>, String> {
    let tokens = tokenize(source)?;
    let mut validator = Validator { tokens, index: 0, blocks: Vec::new() };
    validator.parse_scope(false)?;
    Ok(validator.blocks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_try_catch_finally() {
        let blocks = validate_finally("try { risky() } catch error { recover(error) } finally { cleanup() }").unwrap();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].try_line, 1);
        assert_eq!(blocks[0].finally_line, 1);
    }

    #[test]
    fn accepts_nested_finally_blocks() {
        let source = "try { try { work() } catch inner { fix() } finally { close_inner() } } catch outer { recover() } finally { close_outer() }";
        assert_eq!(validate_finally(source).unwrap().len(), 2);
    }

    #[test]
    fn allows_try_catch_without_finally() {
        assert!(validate_finally("try { work() } catch error { recover() }").unwrap().is_empty());
    }

    #[test]
    fn rejects_orphan_finally() {
        assert!(validate_finally("finally { cleanup() }").unwrap_err().contains("Orphan 'finally'"));
    }

    #[test]
    fn rejects_missing_finally_body() {
        assert!(validate_finally("try { work() } catch error { recover() } finally").unwrap_err().contains("Expected '{'"));
    }

    #[test]
    fn ignores_keywords_inside_comments_and_strings() {
        let source = r#"
            // finally { not_a_block() }
            let message = "finally { also_not_a_block() }";
            try { work() } catch error { print("catch finally") } finally { cleanup() }
        "#;
        assert_eq!(validate_finally(source).unwrap().len(), 1);
    }

    #[test]
    fn rejects_unclosed_finally_body() {
        assert!(validate_finally("try { work() } catch error { recover() } finally { cleanup()").unwrap_err().contains("Unclosed block"));
    }
}
