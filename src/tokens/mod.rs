//! Token definitions shared by the Javser lexer and parser.

mod token;

pub use token::{Token, TokenKind};

#[cfg(test)]
mod tests {
    use super::{Token, TokenKind};
    use crate::ast::{SourcePosition, SourceSpan};

    fn span() -> SourceSpan {
        SourceSpan::new(
            SourcePosition { line: 1, column: 1 },
            SourcePosition { line: 1, column: 4 },
        )
    }

    #[test]
    fn token_keeps_kind_lexeme_and_span() {
        let token = Token::new(TokenKind::Identifier, "age", span());
        assert_eq!(token.kind, TokenKind::Identifier);
        assert_eq!(token.lexeme, "age");
        assert_eq!(token.span.start.line, 1);
        assert_eq!(token.span.end.column, 4);
    }

    #[test]
    fn keywords_are_recognized_exactly() {
        assert_eq!(TokenKind::keyword("let"), Some(TokenKind::Let));
        assert_eq!(TokenKind::keyword("return"), Some(TokenKind::Return));
        assert_eq!(TokenKind::keyword("letter"), None);
    }

    #[test]
    fn token_kind_has_stable_display_names() {
        assert_eq!(TokenKind::Plus.as_str(), "+");
        assert_eq!(TokenKind::LeftBrace.as_str(), "{");
        assert_eq!(TokenKind::Identifier.as_str(), "identifier");
    }

    #[test]
    fn all_keywords_have_keyword_classification() {
        for (word, expected) in [
            ("let", TokenKind::Let),
            ("fn", TokenKind::Fn),
            ("if", TokenKind::If),
            ("else", TokenKind::Else),
            ("for", TokenKind::For),
            ("from", TokenKind::From),
            ("to", TokenKind::To),
            ("step", TokenKind::Step),
            ("while", TokenKind::While),
            ("loop", TokenKind::Loop),
            ("break", TokenKind::Break),
            ("continue", TokenKind::Continue),
            ("return", TokenKind::Return),
            ("and", TokenKind::And),
            ("or", TokenKind::Or),
            ("not", TokenKind::Not),
            ("true", TokenKind::True),
            ("false", TokenKind::False),
            ("null", TokenKind::Null),
            ("throw", TokenKind::Throw),
            ("try", TokenKind::Try),
            ("catch", TokenKind::Catch),
            ("finally", TokenKind::Finally),
            ("error", TokenKind::Error),
        ] {
            assert_eq!(TokenKind::keyword(word), Some(expected), "{word}");
        }
    }
}
