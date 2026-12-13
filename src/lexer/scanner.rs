use crate::ast::{SourcePosition, SourceSpan};
use crate::tokens::{Token, TokenKind};

/// A lexical error with a precise source range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub message: String,
    pub span: SourceSpan,
}

impl std::fmt::Display for LexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} at {}:{}",
            self.message, self.span.start.line, self.span.start.column
        )
    }
}

impl std::error::Error for LexError {}

/// Converts source text into tokens. Newlines and a final EOF token are preserved.
pub fn lex(source: &str) -> Result<Vec<Token>, Vec<LexError>> {
    Scanner::new(source).scan()
}

struct Scanner<'a> {
    source: &'a str,
    chars: Vec<char>,
    current: usize,
    line: usize,
    column: usize,
    tokens: Vec<Token>,
    errors: Vec<LexError>,
}

impl<'a> Scanner<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            chars: source.chars().collect(),
            current: 0,
            line: 1,
            column: 1,
            tokens: Vec::new(),
            errors: Vec::new(),
        }
    }

    fn scan(mut self) -> Result<Vec<Token>, Vec<LexError>> {
        while !self.is_at_end() {
            self.scan_one();
        }

        let position = self.position();
        self.tokens.push(Token::new(
            TokenKind::Eof,
            "",
            SourceSpan::point(position.line, position.column),
        ));

        if self.errors.is_empty() {
            Ok(self.tokens)
        } else {
            Err(self.errors)
        }
    }

    fn scan_one(&mut self) {
        let start = self.position();
        let ch = self.advance().expect("scanner checked end of input");

        match ch {
            ' ' | '\t' => {}
            '\r' => {
                if self.peek() == Some('\n') {
                    self.advance();
                }
                self.push(TokenKind::Newline, "\n", start);
            }
            '\n' => self.push(TokenKind::Newline, "\n", start),
            '/' if self.peek() == Some('/') => {
                while !matches!(self.peek(), None | Some('\n') | Some('\r')) {
                    self.advance();
                }
            }
            '"' => self.scan_string(start),
            '0'..='9' => self.scan_number(start),
            c if is_identifier_start(c) => self.scan_identifier(start),
            '+' => self.scan_optional_equal(start, TokenKind::Plus, TokenKind::PlusEqual),
            '?' if self.peek() == Some('?') => { self.advance(); self.push(TokenKind::QuestionQuestion, "??", start); }
            '?' if self.peek() == Some('.') => { self.advance(); self.push(TokenKind::OptionalDot, "?.", start); }
            '?' => self.push(TokenKind::Question, "?", start),
            '&' if self.peek() == Some('&') => { self.advance(); self.push(TokenKind::And, "&&", start); }
            '&' => self.push(TokenKind::Amp, "&", start),
            '|' if self.peek() == Some('|') => { self.advance(); self.push(TokenKind::Or, "||", start); }
            '|' => self.push(TokenKind::Pipe, "|", start),
            '^' => self.push(TokenKind::Caret, "^", start),
            '-' if self.peek() == Some('>') => {
                self.advance();
                self.push(TokenKind::Arrow, "->", start);
            }
            '-' => self.scan_optional_equal(start, TokenKind::Minus, TokenKind::MinusEqual),
            '*' => self.scan_optional_equal(start, TokenKind::Star, TokenKind::StarEqual),
            '/' => self.scan_optional_equal(start, TokenKind::Slash, TokenKind::SlashEqual),
            '%' => self.scan_optional_equal(start, TokenKind::Percent, TokenKind::PercentEqual),
            '=' if self.peek() == Some('=') => {
                self.advance();
                self.push(TokenKind::EqualEqual, "==", start);
            }
            '=' => self.push(TokenKind::Equal, "=", start),
            '!' if self.peek() == Some('=') => {
                self.advance();
                self.push(TokenKind::BangEqual, "!=", start);
            }
            '>' if self.peek() == Some('>') => { self.advance(); self.push(TokenKind::ShiftRight, ">>", start); }
            '>' => self.scan_optional_equal(start, TokenKind::Greater, TokenKind::GreaterEqual),
            '<' if self.peek() == Some('<') => { self.advance(); self.push(TokenKind::ShiftLeft, "<<", start); }
            '<' => self.scan_optional_equal(start, TokenKind::Less, TokenKind::LessEqual),
            ':' => self.push(TokenKind::Colon, ":", start),
            ',' => self.push(TokenKind::Comma, ",", start),
            '.' if self.peek() == Some('.') => {
                self.advance();
                if self.peek() == Some('=') { self.advance(); self.push(TokenKind::RangeInclusive, "..=", start); }
                else { self.push(TokenKind::Range, "..", start); }
            }
            '.' => self.push(TokenKind::Dot, ".", start),
            '(' => self.push(TokenKind::LeftParen, "(", start),
            ')' => self.push(TokenKind::RightParen, ")", start),
            '{' => self.push(TokenKind::LeftBrace, "{", start),
            '}' => self.push(TokenKind::RightBrace, "}", start),
            '[' => self.push(TokenKind::LeftBracket, "[", start),
            ']' => self.push(TokenKind::RightBracket, "]", start),
            other => self.error(format!("Unexpected character '{other}'"), start),
        }
    }

    fn scan_identifier(&mut self, start: SourcePosition) {
        while self.peek().is_some_and(is_identifier_continue) {
            self.advance();
        }
        let text = self.slice_from(start);
        let kind = TokenKind::keyword(&text).unwrap_or(TokenKind::Identifier);
        self.push(kind, &text, start);
    }

    fn scan_number(&mut self, start: SourcePosition) {
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.advance();
        }

        let mut kind = TokenKind::Integer;
        if self.peek() == Some('.')
            && self.peek_next().is_some_and(|c| c.is_ascii_digit())
        {
            kind = TokenKind::Float;
            self.advance();
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.advance();
            }
        }

        let text = self.slice_from(start);
        self.push(kind, &text, start);
    }

    fn scan_string(&mut self, start: SourcePosition) {
        let mut value = String::new();
        let mut terminated = false;

        while let Some(ch) = self.peek() {
            match ch {
                '"' => {
                    self.advance();
                    terminated = true;
                    break;
                }
                '\n' | '\r' => {
                    self.error("Unterminated string literal".to_owned(), start);
                    return;
                }
                '\\' => {
                    self.advance();
                    match self.advance() {
                        Some('n') => value.push('\n'),
                        Some('r') => value.push('\r'),
                        Some('t') => value.push('\t'),
                        Some('"') => value.push('"'),
                        Some('\\') => value.push('\\'),
                        Some(other) => {
                            self.error(format!("Unsupported escape sequence '\\{other}'"), start);
                            value.push(other);
                        }
                        None => break,
                    }
                }
                other => {
                    self.advance();
                    value.push(other);
                }
            }
        }

        if !terminated {
            self.error("Unterminated string literal".to_owned(), start);
            return;
        }

        self.push(TokenKind::String, value, start);
    }

    fn scan_optional_equal(
        &mut self,
        start: SourcePosition,
        single: TokenKind,
        combined: TokenKind,
    ) {
        let (kind, lexeme) = if self.peek() == Some('=') {
            self.advance();
            (combined, combined.as_str())
        } else {
            (single, single.as_str())
        };
        self.push(kind, lexeme, start);
    }

    fn push(&mut self, kind: TokenKind, lexeme: impl Into<String>, start: SourcePosition) {
        let end = self.position();
        self.tokens.push(Token::new(
            kind,
            lexeme,
            SourceSpan::new(start, end),
        ));
    }

    fn error(&mut self, message: String, start: SourcePosition) {
        self.errors.push(LexError {
            message,
            span: SourceSpan::new(start, self.position()),
        });
    }

    fn slice_from(&self, start: SourcePosition) -> String {
        // The scanner's character index is authoritative; this helper is only used
        // immediately after scanning a word/number, so recover it by matching the
        // source coordinates from the current scan's starting position.
        let mut line = 1usize;
        let mut column = 1usize;
        let mut start_index = 0usize;
        for (index, ch) in self.chars.iter().enumerate() {
            if line == start.line && column == start.column {
                start_index = index;
                break;
            }
            if *ch == '\n' {
                line += 1;
                column = 1;
            } else {
                column += 1;
            }
        }
        self.chars[start_index..self.current].iter().collect()
    }

    fn position(&self) -> SourcePosition {
        SourcePosition { line: self.line, column: self.column }
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.chars.len()
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.current).copied()
    }

    fn peek_next(&self) -> Option<char> {
        self.chars.get(self.current + 1).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.current += 1;
        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(ch)
    }
}

fn is_identifier_start(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphabetic()
}

fn is_identifier_continue(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphanumeric()
}

#[cfg(test)]
mod tests {
    use super::lex;
    use crate::tokens::TokenKind as K;

    #[test]
    fn scans_keywords_identifiers_and_literals() {
        let tokens = lex("let age: int = 21\nlet name = \"Javy\"").unwrap();
        let kinds: Vec<K> = tokens.iter().map(|token| token.kind).collect();
        assert_eq!(
            kinds,
            vec![
                K::Let, K::Identifier, K::Colon, K::Identifier, K::Equal,
                K::Integer, K::Newline, K::Let, K::Identifier, K::Equal,
                K::String, K::Eof
            ]
        );
        assert_eq!(tokens[10].lexeme, "Javy");
    }

    #[test]
    fn scans_operators_using_longest_match() {
        let tokens = lex("x+=2==3 -> y!=4 && z").unwrap();
        assert!(tokens.iter().any(|token| token.kind == K::And));
        let tokens = lex("x+=2==3 -> y!=4").unwrap();
        let kinds: Vec<K> = tokens.iter().map(|token| token.kind).collect();
        assert_eq!(kinds, vec![
            K::Identifier, K::PlusEqual, K::Integer, K::EqualEqual, K::Integer,
            K::Arrow, K::Identifier, K::BangEqual, K::Integer, K::Eof
        ]);
    }

    #[test]
    fn scans_extended_language_keywords_and_longest_match_operators() {
        let tokens = lex("const mut in is match struct enum trait impl import export pub defer ?? ?. .. ..= << >> & | ^ ? && ||").unwrap();
        let kinds: Vec<K> = tokens.iter().map(|token| token.kind).collect();
        assert_eq!(kinds, vec![
            K::Const, K::Mut, K::In, K::Is, K::Match, K::Struct, K::Enum, K::Trait,
            K::Impl, K::Import, K::Export, K::Pub, K::Defer, K::QuestionQuestion,
            K::OptionalDot, K::Range, K::RangeInclusive, K::ShiftLeft, K::ShiftRight,
            K::Amp, K::Pipe, K::Caret, K::Question, K::And, K::Or, K::Eof
        ]);
    }

    #[test]
    fn handles_decimal_numbers_and_unary_minus_separately() {
        let tokens = lex("-12 3.14 7.").unwrap();
        let kinds: Vec<K> = tokens.iter().map(|token| token.kind).collect();
        assert_eq!(kinds, vec![K::Minus, K::Integer, K::Float, K::Integer, K::Dot, K::Eof]);
    }

    #[test]
    fn decodes_supported_string_escapes() {
        let tokens = lex(r#""line\nnext \"ok\"""#).unwrap();
        assert_eq!(tokens[0].kind, K::String);
        assert_eq!(tokens[0].lexeme, "line\nnext \"ok\"");
    }

    #[test]
    fn skips_line_comments_but_keeps_following_newline() {
        let tokens = lex("let x = 1 // comment\nlet y = 2").unwrap();
        assert!(tokens.iter().any(|token| token.kind == K::Newline));
        assert_eq!(tokens.iter().filter(|token| token.kind == K::Let).count(), 2);
    }

    #[test]
    fn reports_unexpected_characters_and_unterminated_strings() {
        let errors = lex("let x = @\nlet y = \"broken").unwrap_err();
        assert!(errors.iter().any(|error| error.message.contains("Unexpected character")));
        assert!(errors.iter().any(|error| error.message.contains("Unterminated string")));
        assert_eq!(errors[0].span.start.line, 1);
    }

    #[test]
    fn tracks_multiline_source_positions() {
        let tokens = lex("let a = 1\nlet b = 2").unwrap();
        let second_let = tokens.iter().find(|token| token.kind == K::Let && token.span.start.line == 2).unwrap();
        assert_eq!(second_let.span.start.column, 1);
    }
}
