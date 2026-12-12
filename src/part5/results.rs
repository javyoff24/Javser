use super::calls::{extract_function_declarations, parse_function_calls, validate_function_calls};
use super::functions::parse_functions;
use super::overloading::resolve_overload;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionResult {
    pub variable_name: String,
    pub type_name: String,
    pub function_name: String,
    pub arguments: Vec<String>,
}

/// Parses declarations whose initializer is a function call:
/// let result: int = add(10, 20)
pub fn parse_function_results(source: &str) -> Result<Vec<FunctionResult>, String> {
    let mut results = Vec::new();

    for (line_index, raw_line) in source.lines().enumerate() {
        let line = strip_comment(raw_line).trim();
        if !line.starts_with("let ") { continue; }

        let declaration = &line[4..];
        let (left, right) = declaration.split_once('=')
            .ok_or_else(|| format!("Expected '=' in variable declaration on line {}", line_index + 1))?;
        let (name, type_name) = left.split_once(':')
            .ok_or_else(|| format!("Expected an explicit type for function result on line {}", line_index + 1))?;
        let variable_name = name.trim();
        let type_name = type_name.trim();
        if !valid_identifier(variable_name) {
            return Err(format!("Invalid variable name '{}' on line {}", variable_name, line_index + 1));
        }
        if !matches!(type_name, "string" | "int" | "float" | "bool" | "null") {
            return Err(format!("Unknown variable type '{}' on line {}", type_name, line_index + 1));
        }

        let expression = right.trim().trim_end_matches(';').trim();
        let calls = parse_function_calls(expression)?;
        if calls.len() != 1 {
            return Err(format!("Expected one function call in initializer on line {}", line_index + 1));
        }
        let call = &calls[0];
        let open = expression.find('(').ok_or_else(|| "Expected function call".to_string())?;
        let close = expression.rfind(')').ok_or_else(|| "Unclosed function call".to_string())?;
        if !expression[..open].trim().eq(&call.name) || !expression[close + 1..].trim().is_empty() {
            return Err(format!("Initializer on line {} must be a function call", line_index + 1));
        }

        results.push(FunctionResult {
            variable_name: variable_name.to_string(),
            type_name: type_name.to_string(),
            function_name: call.name.clone(),
            arguments: call.arguments.clone(),
        });
    }

    Ok(results)
}

/// Validates function-result assignments against declared function return types and call arity.
pub fn validate_function_results(source: &str) -> Result<Vec<FunctionResult>, String> {
    validate_function_calls(source)?;
    let declarations = extract_function_declarations(source)?;
    let functions = parse_functions(&declarations)?;
    let results = parse_function_results(source)?;

    for result in &results {
        let same_name = functions.iter().filter(|f| f.name == result.function_name).count();
        let function = if same_name > 1 {
            resolve_overload(&result.function_name, &result.arguments, &functions)?
        } else {
            functions.iter().find(|function| function.name == result.function_name)
                .ok_or_else(|| format!("Function '{}' is not declared", result.function_name))?
        };
        let return_type = function.return_type.as_deref()
            .ok_or_else(|| format!("Function '{}' must declare a return type before its result can be assigned", function.name))?;
        if return_type != result.type_name {
            return Err(format!(
                "Type mismatch for '{}': function '{}' returns {}, but variable is declared as {}",
                result.variable_name, function.name, return_type, result.type_name
            ));
        }
    }

    Ok(results)
}

fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    let mut escaped = false;
    let chars: Vec<char> = line.chars().collect();
    for i in 0..chars.len() {
        let ch = chars[i];
        if in_string {
            if escaped { escaped = false; }
            else if ch == '\\' { escaped = true; }
            else if ch == '"' { in_string = false; }
        } else if ch == '"' {
            in_string = true;
        } else if ch == '/' && chars.get(i + 1) == Some(&'/') {
            let byte_index: usize = chars[..i].iter().map(|c| c.len_utf8()).sum();
            return &line[..byte_index];
        }
    }
    line
}

fn valid_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    chars.next().is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "fn add(a: int, b: int) -> int { return a + b }\nfn main() {\n let result: int = add(10, 20)\n}";

    #[test]
    fn parses_function_result_assignment() {
        let results = parse_function_results(SOURCE).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].variable_name, "result");
        assert_eq!(results[0].type_name, "int");
        assert_eq!(results[0].function_name, "add");
        assert_eq!(results[0].arguments, vec!["10", "20"]);
    }

    #[test]
    fn validates_matching_return_type() {
        assert_eq!(validate_function_results(SOURCE).unwrap().len(), 1);
    }

    #[test]
    fn rejects_result_type_mismatch() {
        let source = SOURCE.replace("result: int", "result: string");
        assert!(validate_function_results(&source).unwrap_err().contains("Type mismatch"));
    }

    #[test]
    fn requires_function_return_type() {
        let source = "fn get_value() { return 10 }\nlet value: int = get_value()";
        assert!(validate_function_results(source).unwrap_err().contains("must declare a return type"));
    }

    #[test]
    fn checks_function_argument_count() {
        let source = SOURCE.replace("add(10, 20)", "add(10)");
        assert!(validate_function_results(&source).unwrap_err().contains("expects 2"));
    }

    #[test]
    fn parses_nested_call_arguments() {
        let source = "fn inner() -> int { return 1 }\nfn outer(value: int) -> int { return value }\nlet result: int = outer(inner())";
        let result = parse_function_results(source).unwrap();
        assert_eq!(result[0].arguments, vec!["inner()"]);
    }

    #[test]
    fn ignores_comments_and_non_call_declarations() {
        let source = "fn value() -> int { return 1 }\n// let fake: int = missing()\nlet actual: int = value()";
        assert_eq!(parse_function_results(source).unwrap().len(), 1);
    }
}
