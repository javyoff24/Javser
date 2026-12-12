#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    pub name: String,
    pub type_name: String,
    pub default_value: Option<String>,
}

/// Parses typed parameters, including defaults: `name: string = "Guest"`.
pub fn parse_parameters(source: &str) -> Result<Vec<Parameter>, String> {
    let source = source.trim();
    if source.is_empty() { return Ok(Vec::new()); }

    let items = split_parameters(source)?;
    let mut parameters = Vec::new();
    let mut optional_seen = false;

    for item in items {
        let item = item.trim();
        if item.is_empty() { return Err("Missing parameter between commas".into()); }
        let (left, default_value) = match split_default(item) {
            Some((left, value)) => {
                let value = value.trim();
                if value.is_empty() { return Err(format!("Default value is missing for parameter '{}'", left.trim())); }
                (left.trim(), Some(value.to_string()))
            }
            None => (item, None),
        };
        let (name, type_name) = left.split_once(':')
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
        if default_value.is_some() { optional_seen = true; }
        else if optional_seen {
            return Err(format!("Required parameter '{}' cannot follow a parameter with a default value", name));
        }
        if let Some(value) = &default_value {
            if !literal_matches_type(value, type_name) {
                return Err(format!("Default value '{}' does not match type '{}' for parameter '{}'", value, type_name, name));
            }
        }
        parameters.push(Parameter { name: name.to_string(), type_name: type_name.to_string(), default_value });
    }
    Ok(parameters)
}

fn split_parameters(source: &str) -> Result<Vec<String>, String> {
    let mut items = Vec::new();
    let mut start = 0;
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in source.char_indices() {
        if in_string {
            if escaped { escaped = false; }
            else if ch == '\\\\' { escaped = true; }
            else if ch == '"' { in_string = false; }
        } else if ch == '"' { in_string = true; }
        else if ch == ',' {
            items.push(source[start..index].to_string());
            start = index + ch.len_utf8();
        }
    }
    if in_string { return Err("Unclosed string in parameter default".into()); }
    items.push(source[start..].to_string());
    Ok(items)
}

fn split_default(source: &str) -> Option<(&str, &str)> {
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in source.char_indices() {
        if in_string {
            if escaped { escaped = false; }
            else if ch == '\\\\' { escaped = true; }
            else if ch == '"' { in_string = false; }
        } else if ch == '"' { in_string = true; }
        else if ch == '=' { return Some((&source[..index], &source[index + 1..])); }
    }
    None
}

fn literal_matches_type(value: &str, type_name: &str) -> bool {
    match type_name {
        "string" => value.starts_with('"') && value.ends_with('"') && value.len() >= 2,
        "int" => value.parse::<i64>().is_ok(),
        "float" => value.parse::<f64>().is_ok(),
        "bool" => matches!(value, "true" | "false"),
        "null" => value == "null",
        _ => false,
    }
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
        assert_eq!(p[0].default_value, None);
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
    #[test]
    fn parses_default_parameter() {
        let p = parse_parameters("name: string = \"Guest\", age: int = 18").unwrap();
        assert_eq!(p[0].default_value.as_deref(), Some("\"Guest\""));
        assert_eq!(p[1].default_value.as_deref(), Some("18"));
    }
    #[test]
    fn allows_commas_inside_string_default() {
        let p = parse_parameters("message: string = \"hello, world\"").unwrap();
        assert_eq!(p[0].default_value.as_deref(), Some("\"hello, world\""));
    }
    #[test]
    fn rejects_default_type_mismatch() {
        assert!(parse_parameters("age: int = \"old\"").unwrap_err().contains("does not match"));
    }
    #[test]
    fn rejects_required_parameter_after_default() {
        assert!(parse_parameters("name: string = \"Guest\", age: int").unwrap_err().contains("cannot follow"));
    }
}
