use crate::ast::SourceSpan;

/// The syntactic category of one source token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenKind {
    // Values and names
    Identifier,
    Integer,
    Float,
    String,

    // Keywords
    Let,
    Fn,
    Async,
    Await,
    If,
    Else,
    For,
    From,
    To,
    Step,
    While,
    Loop,
    Break,
    Continue,
    Return,
    And,
    Or,
    Not,
    True,
    False,
    Null,
    Throw,
    Try,
    Catch,
    Finally,
    Error,
    Const, Mut, In, Is, Match, Struct, Enum, Trait, Impl, Import, Export, Pub, Defer,

    // Arithmetic operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,

    // Assignment operators
    Equal,
    PlusEqual,
    MinusEqual,
    StarEqual,
    SlashEqual,
    PercentEqual,

    // Comparison operators
    EqualEqual,
    BangEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,
    Question, QuestionQuestion, OptionalDot,
    Amp, Pipe, Caret, ShiftLeft, ShiftRight, Range, RangeInclusive,

    // Punctuation and delimiters
    Colon,
    Comma,
    Dot,
    Arrow,
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    LeftBracket,
    RightBracket,

    // Stream control
    Newline,
    Eof,
}

impl TokenKind {
    /// Converts a reserved word into its token kind.
    pub fn keyword(word: &str) -> Option<Self> {
        Some(match word {
            "let" => Self::Let,
            "fn" => Self::Fn,
            "async" => Self::Async,
            "await" => Self::Await,
            "if" => Self::If,
            "else" => Self::Else,
            "for" => Self::For,
            "from" => Self::From,
            "to" => Self::To,
            "step" => Self::Step,
            "while" => Self::While,
            "loop" => Self::Loop,
            "break" => Self::Break,
            "continue" => Self::Continue,
            "return" => Self::Return,
            "and" => Self::And,
            "or" => Self::Or,
            "not" => Self::Not,
            "true" => Self::True,
            "false" => Self::False,
            "null" => Self::Null,
            "throw" => Self::Throw,
            "try" => Self::Try,
            "catch" => Self::Catch,
            "finally" => Self::Finally,
            "error" => Self::Error,
            "const" => Self::Const, "mut" => Self::Mut, "in" => Self::In,
            "is" => Self::Is, "match" => Self::Match, "struct" => Self::Struct,
            "enum" => Self::Enum, "trait" => Self::Trait, "impl" => Self::Impl,
            "import" => Self::Import, "export" => Self::Export, "pub" => Self::Pub,
            "defer" => Self::Defer,
            _ => return None,
        })
    }

    /// Human-readable spelling used in diagnostics and tests.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Identifier => "identifier",
            Self::Integer => "integer",
            Self::Float => "float",
            Self::String => "string",
            Self::Let => "let",
            Self::Fn => "fn",
            Self::Async => "async",
            Self::Await => "await",
            Self::If => "if",
            Self::Else => "else",
            Self::For => "for",
            Self::From => "from",
            Self::To => "to",
            Self::Step => "step",
            Self::While => "while",
            Self::Loop => "loop",
            Self::Break => "break",
            Self::Continue => "continue",
            Self::Return => "return",
            Self::And => "and",
            Self::Or => "or",
            Self::Not => "not",
            Self::True => "true",
            Self::False => "false",
            Self::Null => "null",
            Self::Throw => "throw",
            Self::Try => "try",
            Self::Catch => "catch",
            Self::Finally => "finally",
            Self::Error => "error",
            Self::Const => "const", Self::Mut => "mut", Self::In => "in", Self::Is => "is",
            Self::Match => "match", Self::Struct => "struct", Self::Enum => "enum",
            Self::Trait => "trait", Self::Impl => "impl", Self::Import => "import",
            Self::Export => "export", Self::Pub => "pub", Self::Defer => "defer",
            Self::Plus => "+",
            Self::Minus => "-",
            Self::Star => "*",
            Self::Slash => "/",
            Self::Percent => "%",
            Self::Equal => "=",
            Self::PlusEqual => "+=",
            Self::MinusEqual => "-=",
            Self::StarEqual => "*=",
            Self::SlashEqual => "/=",
            Self::PercentEqual => "%=",
            Self::EqualEqual => "==",
            Self::BangEqual => "!=",
            Self::Greater => ">",
            Self::GreaterEqual => ">=",
            Self::Less => "<",
            Self::LessEqual => "<=",
            Self::Question => "?", Self::QuestionQuestion => "??", Self::OptionalDot => "?.",
            Self::Amp => "&", Self::Pipe => "|", Self::Caret => "^",
            Self::ShiftLeft => "<<", Self::ShiftRight => ">>",
            Self::Range => "..", Self::RangeInclusive => "..=",
            Self::Colon => ":",
            Self::Comma => ",",
            Self::Dot => ".",
            Self::Arrow => "->",
            Self::LeftParen => "(",
            Self::RightParen => ")",
            Self::LeftBrace => "{",
            Self::RightBrace => "}",
            Self::LeftBracket => "[",
            Self::RightBracket => "]",
            Self::Newline => "newline",
            Self::Eof => "end of file",
        }
    }
}

/// A token preserves its original source spelling and source range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub lexeme: String,
    pub span: SourceSpan,
}

impl Token {
    pub fn new(kind: TokenKind, lexeme: impl Into<String>, span: SourceSpan) -> Self {
        Self {
            kind,
            lexeme: lexeme.into(),
            span,
        }
    }
}
