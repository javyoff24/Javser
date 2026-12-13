use std::{error::Error, fmt};

/// Broad category assigned to a Javser diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ErrorKind {
    General,
    Syntax,
    Type,
    Runtime,
    Name,
    Import,
    Io,
    Validation,
    Custom(String),
}

impl ErrorKind {
    /// Stable diagnostic code for this category.
    pub fn code(&self) -> &str {
        match self {
            Self::General => "E000",
            Self::Syntax => "E001",
            Self::Type => "E002",
            Self::Runtime => "E003",
            Self::Name => "E004",
            Self::Import => "E005",
            Self::Io => "E006",
            Self::Validation => "E007",
            Self::Custom(_) => "E999",
        }
    }

    pub fn label(&self) -> &str {
        match self {
            Self::General => "GeneralError",
            Self::Syntax => "SyntaxError",
            Self::Type => "TypeError",
            Self::Runtime => "RuntimeError",
            Self::Name => "NameError",
            Self::Import => "ImportError",
            Self::Io => "IoError",
            Self::Validation => "ValidationError",
            Self::Custom(name) => name,
        }
    }
}

/// A source position associated with a Javser diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLocation {
    pub file: Option<String>,
    pub line: usize,
    pub column: usize,
}

impl SourceLocation {
    pub fn new(line: usize, column: usize) -> Self {
        Self { file: None, line, column }
    }

    pub fn in_file(file: impl Into<String>, line: usize, column: usize) -> Self {
        Self { file: Some(file.into()), line, column }
    }
}

/// A structured error that can be displayed to users or passed between compiler modules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavserError {
    kind: ErrorKind,
    message: String,
    location: Option<SourceLocation>,
    notes: Vec<String>,
    helps: Vec<String>,
    custom_code: Option<String>,
}

impl JavserError {
    pub fn new(message: impl Into<String>) -> Self {
        Self::with_kind(ErrorKind::General, message)
    }

    pub fn with_kind(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self { kind, message: message.into(), location: None, notes: Vec::new(), helps: Vec::new(), custom_code: None }
    }

    pub fn syntax(message: impl Into<String>) -> Self {
        Self::with_kind(ErrorKind::Syntax, message)
    }

    pub fn type_error(message: impl Into<String>) -> Self {
        Self::with_kind(ErrorKind::Type, message)
    }

    pub fn runtime(message: impl Into<String>) -> Self {
        Self::with_kind(ErrorKind::Runtime, message)
    }

    pub fn kind(&self) -> &ErrorKind {
        &self.kind
    }

    pub fn code(&self) -> &str {
        self.custom_code.as_deref().unwrap_or_else(|| self.kind.code())
    }

    /// Assign a dedicated code to a custom error. Codes E100..=E998 are reserved
    /// for application-defined errors; built-in categories cannot be overridden.
    pub fn with_code(mut self, code: impl Into<String>) -> Result<Self, String> {
        if !matches!(&self.kind, ErrorKind::Custom(_)) {
            return Err("Only custom error categories can receive a custom diagnostic code".into());
        }
        let code = code.into();
        let valid = code.len() == 4
            && code.starts_with('E')
            && code.get(1..).and_then(|digits| digits.parse::<u16>().ok())
                .is_some_and(|number| (100..=998).contains(&number));
        if !valid {
            return Err(format!("Invalid custom error code '{}': expected E100 through E998", code));
        }
        self.custom_code = Some(code);
        Ok(self)
    }

    pub fn at(mut self, location: SourceLocation) -> Self {
        self.location = Some(location);
        self
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    /// Attach actionable guidance to the diagnostic.
    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.helps.push(help.into());
        self
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn location(&self) -> Option<&SourceLocation> {
        self.location.as_ref()
    }

    pub fn notes(&self) -> &[String] {
        &self.notes
    }

    pub fn helps(&self) -> &[String] {
        &self.helps
    }
}

impl fmt::Display for JavserError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(location) = &self.location {
            if let Some(file) = &location.file {
                write!(formatter, "{}:{}:{}: {}", file, location.line, location.column, self.message)?;
            } else {
                write!(formatter, "{}:{}: {}", location.line, location.column, self.message)?;
            }
        } else {
            write!(formatter, "{}", self.message)?;
        }

        for note in &self.notes {
            write!(formatter, "\n  note: {}", note)?;
        }
        Ok(())
    }
}

impl Error for JavserError {}

/// Standard result type used by Javser compiler and runtime modules.
pub type JavserResult<T> = Result<T, JavserError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_and_displays_an_unlocated_error() {
        let error = JavserError::new("something went wrong");
        assert_eq!(error.message(), "something went wrong");
        assert_eq!(error.to_string(), "something went wrong");
        assert!(error.location().is_none());
        assert_eq!(error.code(), "E000");
    }

    #[test]
    fn displays_source_location() {
        let error = JavserError::new("unexpected token").at(SourceLocation::new(4, 9));
        assert_eq!(error.to_string(), "4:9: unexpected token");
    }

    #[test]
    fn displays_file_and_source_location() {
        let error = JavserError::new("unknown name")
            .at(SourceLocation::in_file("app.jvs", 2, 5));
        assert_eq!(error.to_string(), "app.jvs:2:5: unknown name");
    }

    #[test]
    fn displays_notes_after_the_main_message() {
        let error = JavserError::new("type mismatch")
            .with_note("expected int")
            .with_note("found string");
        assert_eq!(error.to_string(), "type mismatch\n  note: expected int\n  note: found string");
        assert_eq!(error.notes().len(), 2);
    }

    #[test]
    fn supports_standard_error_and_result_alias() {
        fn returns_error() -> JavserResult<()> {
            Err(JavserError::new("failure"))
        }
        let error = returns_error().unwrap_err();
        let standard_error: &dyn Error = &error;
        assert_eq!(standard_error.to_string(), "failure");
    }

    #[test]
    fn built_in_error_kinds_have_stable_codes() {
        let cases = [
            (ErrorKind::Syntax, "E001", "SyntaxError"),
            (ErrorKind::Type, "E002", "TypeError"),
            (ErrorKind::Runtime, "E003", "RuntimeError"),
            (ErrorKind::Name, "E004", "NameError"),
            (ErrorKind::Import, "E005", "ImportError"),
            (ErrorKind::Io, "E006", "IoError"),
            (ErrorKind::Validation, "E007", "ValidationError"),
        ];
        for (kind, code, label) in cases {
            assert_eq!(kind.code(), code);
            assert_eq!(kind.label(), label);
        }
    }

    #[test]
    fn convenience_constructors_assign_the_expected_kind() {
        assert_eq!(JavserError::syntax("bad token").kind(), &ErrorKind::Syntax);
        assert_eq!(JavserError::type_error("wrong type").kind(), &ErrorKind::Type);
        assert_eq!(JavserError::runtime("failed").kind(), &ErrorKind::Runtime);
    }

    #[test]
    fn custom_error_can_receive_a_dedicated_code() {
        let error = JavserError::with_kind(ErrorKind::Custom("DatabaseError".into()), "failed")
            .with_code("E123").unwrap();
        assert_eq!(error.code(), "E123");
        assert_eq!(error.kind(), &ErrorKind::Custom("DatabaseError".into()));
    }

    #[test]
    fn custom_code_cannot_override_builtin_or_reserved_codes() {
        assert!(JavserError::syntax("bad").with_code("E123").is_err());
        assert!(JavserError::with_kind(ErrorKind::Custom("XError".into()), "bad")
            .with_code("E001").is_err());
        assert!(JavserError::with_kind(ErrorKind::Custom("XError".into()), "bad")
            .with_code("E999").is_err());
    }

    #[test]
    fn custom_error_kinds_keep_their_label() {
        let kind = ErrorKind::Custom("DatabaseError".into());
        assert_eq!(kind.label(), "DatabaseError");
        assert_eq!(kind.code(), "E999");
    }
}
