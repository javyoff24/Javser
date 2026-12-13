use super::functions::Function;

pub fn infer_argument_type(expression: &str) -> Option<&'static str> {
    let value = expression.trim();
    if value == "true" || value == "false" { return Some("bool"); }
    if value == "null" { return Some("null"); }
    if value.starts_with('"') && value.ends_with('"') && value.len() >= 2 { return Some("string"); }
    if value.parse::<i64>().is_ok() { return Some("int"); }
    if value.parse::<f64>().is_ok() && value.contains('.') { return Some("float"); }
    None
}

pub fn resolve_overload<'a>(name: &str, arguments: &[String], functions: &'a [Function]) -> Result<&'a Function, String> {
    let candidates: Vec<&Function> = functions.iter().filter(|f| f.name == name).collect();
    if candidates.is_empty() { return Err(format!("Function '{}' is not declared", name)); }
    let inferred: Vec<&str> = arguments.iter().map(|arg| infer_argument_type(arg)
        .ok_or_else(|| format!("Cannot infer argument type for '{}' when resolving overloaded function '{}'", arg, name)))
        .collect::<Result<_, _>>()?;
    let matching: Vec<&Function> = candidates.into_iter().filter(|f| {
        let required = super::defaults::required_parameter_count(&f.parameters);
        arguments.len() >= required && arguments.len() <= f.parameters.len()
            && f.parameters.iter().take(arguments.len()).zip(inferred.iter())
                .all(|(parameter, actual)| parameter.type_name == *actual)
    }).collect();
    match matching.as_slice() {
        [function] => Ok(*function),
        [] => Err(format!("No matching overload found for '{}({})'", name, inferred.join(", "))),
        _ => Err(format!("Ambiguous overload for function '{}'", name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::functions::parse_functions;

    #[test]
    fn infers_literal_types() {
        assert_eq!(infer_argument_type("12"), Some("int"));
        assert_eq!(infer_argument_type("2.5"), Some("float"));
        assert_eq!(infer_argument_type("\"hi\""), Some("string"));
        assert_eq!(infer_argument_type("true"), Some("bool"));
        assert_eq!(infer_argument_type("null"), Some("null"));
    }

    #[test]
    fn resolves_overloads_by_argument_type() {
        let functions = parse_functions("fn show(x: int) {} fn show(x: string) {}").unwrap();
        assert_eq!(resolve_overload("show", &vec!["\"hello\"".into()], &functions).unwrap().parameters[0].type_name, "string");
        assert_eq!(resolve_overload("show", &vec!["7".into()], &functions).unwrap().parameters[0].type_name, "int");
    }

    #[test]
    fn rejects_unmatched_overload() {
        let functions = parse_functions("fn show(x: int) {} fn show(x: string) {}").unwrap();
        assert!(resolve_overload("show", &vec!["true".into()], &functions).unwrap_err().contains("No matching overload"));
    }
}