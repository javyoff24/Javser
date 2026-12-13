//! Part 7.7: custom diagnostic code registration.
use std::collections::{HashMap, HashSet};
use super::{ErrorKind, JavserError};

/// Registry assigning stable diagnostic codes to custom error names.
/// Custom codes use E100..=E998. Built-in codes and E999 are reserved.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ErrorCodeRegistry {
    by_name: HashMap<String, String>,
    used_codes: HashSet<String>,
}

impl ErrorCodeRegistry {
    pub fn new() -> Self { Self::default() }

    pub fn register(&mut self, name: impl Into<String>, code: impl Into<String>) -> Result<(), String> {
        let name = name.into();
        let code = code.into();
        if name.is_empty()
            || !name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
            || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(format!("Invalid custom error name '{}'", name));
        }
        if !valid_custom_code(&code) {
            return Err(format!("Invalid custom error code '{}': expected E100 through E998", code));
        }
        if self.by_name.contains_key(&name) {
            return Err(format!("Custom error '{}' already has a registered code", name));
        }
        if self.used_codes.contains(&code) {
            return Err(format!("Custom error code '{}' is already in use", code));
        }
        self.used_codes.insert(code.clone());
        self.by_name.insert(name, code);
        Ok(())
    }

    pub fn code_for(&self, name: &str) -> Option<&str> {
        self.by_name.get(name).map(String::as_str)
    }

    pub fn apply(&self, error: JavserError) -> Result<JavserError, String> {
        let ErrorKind::Custom(name) = error.kind() else {
            return Err("A custom error code can only be applied to ErrorKind::Custom".into());
        };
        let code = self.code_for(name)
            .ok_or_else(|| format!("No diagnostic code registered for custom error '{}'", name))?;
        error.with_code(code)
    }
}

fn valid_custom_code(code: &str) -> bool {
    if code.len() != 4 || !code.starts_with('E') { return false; }
    let Some(number) = code.get(1..).and_then(|digits| digits.parse::<u16>().ok()) else {
        return false;
    };
    (100..=998).contains(&number)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorCodeDeclaration {
    pub name: String,
    pub code: String,
    pub line: usize,
}

/// Validate declarations written as: error DatabaseError code "E101".
/// Existing declarations without an explicit code remain valid and are ignored here.
pub fn validate_error_code_declarations(source: &str) -> Result<Vec<ErrorCodeDeclaration>, String> {
    let mut declarations = Vec::new();
    let mut names = HashSet::new();
    let mut codes = HashSet::new();

    for (index, raw_line) in source.lines().enumerate() {
        let line = index + 1;
        let visible = strip_comment(raw_line);
        let trimmed = visible.trim();
        let Some(rest) = trimmed.strip_prefix("error ") else { continue; };
        let Some((name, code_part)) = rest.split_once(" code ") else { continue; };
        let name = name.trim();
        let code_part = code_part.trim();
        if !code_part.starts_with('"') || !code_part.ends_with('"') || code_part.len() < 3 {
            return Err(format!("Expected a quoted diagnostic code at line {}", line));
        }
        let code = &code_part[1..code_part.len() - 1];

        if name.is_empty()
            || !name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
            || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(format!("Invalid custom error name at line {}", line));
        }
        if !valid_custom_code(code) {
            return Err(format!("Invalid custom error code '{}' at line {}: expected E100 through E998", code, line));
        }
        if !names.insert(name.to_string()) {
            return Err(format!("Duplicate custom error code declaration for '{}' at line {}", name, line));
        }
        if !codes.insert(code.to_string()) {
            return Err(format!("Diagnostic code '{}' is assigned more than once (line {})", code, line));
        }
        declarations.push(ErrorCodeDeclaration { name: name.to_string(), code: code.to_string(), line });
    }
    Ok(declarations)
}

fn strip_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut quoted = false;
    let mut escaped = false;
    for index in 0..bytes.len() {
        let byte = bytes[index];
        if escaped { escaped = false; continue; }
        if quoted && byte == b'\\' { escaped = true; continue; }
        if byte == b'"' { quoted = !quoted; continue; }
        if !quoted && byte == b'/' && bytes.get(index + 1) == Some(&b'/') {
            return &line[..index];
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_and_looks_up_custom_codes() {
        let mut registry = ErrorCodeRegistry::new();
        registry.register("DatabaseError", "E101").unwrap();
        assert_eq!(registry.code_for("DatabaseError"), Some("E101"));
    }

    #[test]
    fn rejects_reserved_or_malformed_codes() {
        let mut registry = ErrorCodeRegistry::new();
        assert!(registry.register("DatabaseError", "E001").is_err());
        assert!(registry.register("DatabaseError", "E999").is_err());
        assert!(registry.register("DatabaseError", "ABC").is_err());
        assert!(registry.register("DatabaseError", "E1000").is_err());
    }

    #[test]
    fn rejects_duplicate_names_and_codes() {
        let mut registry = ErrorCodeRegistry::new();
        registry.register("DatabaseError", "E101").unwrap();
        assert!(registry.register("DatabaseError", "E102").is_err());
        assert!(registry.register("NetworkError", "E101").is_err());
    }

    #[test]
    fn applies_registered_code_to_custom_diagnostic() {
        let mut registry = ErrorCodeRegistry::new();
        registry.register("DatabaseError", "E123").unwrap();
        let error = JavserError::with_kind(ErrorKind::Custom("DatabaseError".into()), "connection failed");
        let coded = registry.apply(error).unwrap();
        assert_eq!(coded.code(), "E123");
    }

    #[test]
    fn rejects_applying_custom_code_to_builtin_error() {
        let registry = ErrorCodeRegistry::new();
        assert!(registry.apply(JavserError::syntax("bad token")).is_err());
    }

    #[test]
    fn validates_source_code_declarations() {
        let source = "error DatabaseError code \"E101\"\nerror NetworkError code \"E102\"";
        let declarations = validate_error_code_declarations(source).unwrap();
        assert_eq!(declarations.len(), 2);
        assert_eq!(declarations[0].code, "E101");
    }

    #[test]
    fn rejects_duplicate_or_reserved_source_codes() {
        assert!(validate_error_code_declarations(
            "error DatabaseError code \"E101\"\nerror NetworkError code \"E101\""
        ).unwrap_err().contains("assigned more than once"));
        assert!(validate_error_code_declarations("error DatabaseError code \"E001\"")
            .unwrap_err().contains("Invalid custom error code"));
    }

    #[test]
    fn ignores_code_like_text_in_comments() {
        let source = "// error FakeError code \"E101\"\nerror RealError code \"E102\"";
        let declarations = validate_error_code_declarations(source).unwrap();
        assert_eq!(declarations.len(), 1);
        assert_eq!(declarations[0].name, "RealError");
    }
}
