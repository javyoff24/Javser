#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    pub name: String,
    pub type_name: String,
}

/// Parses a comma-separated list such as `name: string, age: int`.
pub fn parse_parameters(source: &str) -> Result<Vec<Parameter>, String> {
    let source = source.trim();
    if source.is_empty() { return Ok(Vec::new()); }
    let mut parameters = Vec::new();
    for item in source.split(',') {
        let item = item.trim();
        if item.is_empty() { return Err("Missing parameter between commas".into()); }
        let (name, type_name) = item.split_once(':')
            .ok_or_else(|| format!("Parameter '{}' must have a type, for example name: string", item))?;
        let name = name.trim();
        let type_name = type_name.trim();
        if !valid_identifier(name) { return Err(format!("Invalid parameter name '{}'", name)); }
        if !matches!(type_name, "string" | "int" | "float" | "bool" | "null") {
            return Err(format!("Unknown parameter type '{}'", type_name));
        }
        if parameters.iter().any(|p: &Parameter| p.name == name) {
            return Err(format!("Parameter '{}' is declared more than once", name));
        }
        parameters.push(Parameter { name: name.to_string(), type_name: type_name.to_string() });
    }
    Ok(parameters)
}

fn valid_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {},
        _ => return false,
    }
    chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_multiple_typed_parameters() {
        let p = parse_parameters("name: string, age: int, active: bool").unwrap();
        assert_eq!(p.len(), 3);
        assert_eq!(p[1].type_name, "int");
    }
    #[test]
    fn accepts_empty_parameter_list() { assert!(parse_parameters(" ").unwrap().is_empty()); }
    #[test]
    fn rejects_missing_type() { assert!(parse_parameters("name").unwrap_err().contains("must have a type")); }
    #[test]
    fn rejects_unknown_type() { assert!(parse_parameters("x: custom").unwrap_err().contains("Unknown parameter type")); }
    #[test]
    fn rejects_duplicate_names() { assert!(parse_parameters("x: int, x: string").unwrap_err().contains("more than once")); }
    #[test]
    fn rejects_trailing_comma() { assert!(parse_parameters("x: int,").is_err()); }
}
