//! Part 7.6: custom error definitions and declarations.

use super::{ErrorKind, JavserError};

/// A named application-specific error before conversion to a Javser diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomError {
    name: String,
    message: String,
}

impl CustomError {
    /// Create a custom error. Names must be PascalCase identifiers.
    pub fn new(name: impl Into<String>, message: impl Into<String>) -> Result<Self, String> {
        let name = name.into();
        let mut chars = name.chars();
        let valid_first = chars.next().is_some_and(|c| c.is_ascii_uppercase());
        let valid_rest = chars.all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !valid_first || !valid_rest {
            return Err(format!("Invalid custom error name '{}': use a PascalCase identifier", name));
        }
        if matches!(name.as_str(), "Error" | "String" | "Int" | "Float" | "Bool" | "Null") {
            return Err(format!("'{}' is a reserved name and cannot be used for a custom error", name));
        }
        let message = message.into();
        if message.trim().is_empty() {
            return Err("Custom error message cannot be empty".to_string());
        }
        Ok(Self { name, message })
    }

    pub fn name(&self) -> &str { &self.name }

    pub fn message(&self) -> &str { &self.message }

    /// Convert this named error into the common diagnostic representation.
    pub fn into_javser_error(self) -> JavserError {
        JavserError::with_kind(ErrorKind::Custom(self.name), self.message)
    }
}

/// A custom error type declaration found in source code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomErrorDeclaration {
    pub name: String,
    pub line: usize,
}

/// Validate declarations written as: error DatabaseError
///
/// Declarations are one per line and names must be unique PascalCase identifiers.
/// This checks declaration shape only; it does not add source-level runtime types.
pub fn validate_custom_error_declarations(source: &str) -> Result<Vec<CustomErrorDeclaration>, String> {
    let mut declarations = Vec::new();
    let mut names = std::collections::HashSet::new();

    for (line_index, raw_line) in source.lines().enumerate() {
        let line_number = line_index + 1;
        let visible = strip_comment_and_strings(raw_line);
        let trimmed = visible.trim();
        if trimmed.is_empty() { continue; }

        let Some(rest) = trimmed.strip_prefix("error") else { continue; };
        if rest.chars().next().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }

        let name = rest.trim().split_once(" code ").map(|(name, _)| name.trim()).unwrap_or(rest.trim());
        if name.is_empty()
            || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            || !name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        {
            return Err(format!("Invalid custom error declaration at line {}", line_number));
        }
        if matches!(name, "Error" | "String" | "Int" | "Float" | "Bool" | "Null") {
            return Err(format!("'{}' is reserved and cannot be declared as a custom error at line {}", name, line_number));
        }
        if !names.insert(name.to_string()) {
            return Err(format!("Duplicate custom error declaration '{}' at line {}", name, line_number));
        }
        declarations.push(CustomErrorDeclaration { name: name.to_string(), line: line_number });
    }
    Ok(declarations)
}

fn strip_comment_and_strings(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut output = String::new();
    let mut index = 0;
    let mut quote = None;

    while index < chars.len() {
        let ch = chars[index];
        if let Some(active_quote) = quote {
            if ch == '\\' {
                index = (index + 2).min(chars.len());
                continue;
            }
            if ch == active_quote { quote = None; }
            index += 1;
            continue;
        }
        if ch == '"' || ch == '\'' {
            quote = Some(ch);
            index += 1;
            continue;
        }
        if ch == '/' && chars.get(index + 1) == Some(&'/') { break; }
        output.push(ch);
        index += 1;
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_named_custom_error() {
        let custom = CustomError::new("DatabaseError", "connection failed").unwrap();
        assert_eq!(custom.name(), "DatabaseError");
        assert_eq!(custom.message(), "connection failed");
    }

    #[test]
    fn converts_custom_error_to_javser_error() {
        let error = CustomError::new("AuthError", "token expired").unwrap().into_javser_error();
        assert_eq!(error.kind(), &ErrorKind::Custom("AuthError".into()));
        assert_eq!(error.code(), "E999");
        assert_eq!(error.message(), "token expired");
    }

    #[test]
    fn rejects_invalid_custom_error_names() {
        assert!(CustomError::new("databaseError", "failed").is_err());
        assert!(CustomError::new("Database-Error", "failed").is_err());
        assert!(CustomError::new("Error", "failed").is_err());
    }

    #[test]
    fn rejects_empty_custom_error_messages() {
        assert!(CustomError::new("DatabaseError", "  ").is_err());
    }

    #[test]
    fn validates_multiple_custom_error_declarations() {
        let source = "error DatabaseError\nerror AuthError\n";
        let declarations = validate_custom_error_declarations(source).unwrap();
        assert_eq!(declarations.len(), 2);
        assert_eq!(declarations[0].name, "DatabaseError");
        assert_eq!(declarations[1].line, 2);
    }

    #[test]
    fn rejects_duplicate_and_invalid_declarations() {
        assert!(validate_custom_error_declarations("error DatabaseError\nerror DatabaseError").unwrap_err().contains("Duplicate"));
        assert!(validate_custom_error_declarations("error databaseError").unwrap_err().contains("Invalid"));
    }

    #[test]
    fn accepts_declarations_with_diagnostic_codes() {
        let source = "error DatabaseError code \\\"E101\\\"";
        let declarations = validate_custom_error_declarations(source).unwrap();
        assert_eq!(declarations[0].name, "DatabaseError");
    }

    #[test]
    fn ignores_comments_and_strings() {
        let source = "// error FakeError\nlet text = \"error NotADeclaration\"\nerror RealError";
        let declarations = validate_custom_error_declarations(source).unwrap();
        assert_eq!(declarations.len(), 1);
        assert_eq!(declarations[0].name, "RealError");
    }
}
