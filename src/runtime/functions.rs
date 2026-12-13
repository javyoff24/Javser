use crate::data_structures::JavserValue;
use crate::error_handling::{ErrorKind, JavserError, JavserResult};

use crate::functions::{parse_functions, Function};

use super::{evaluate_runtime_expression, RuntimeContext, RuntimeValue};

/// Execute a source-level function using expressions evaluated in the caller's context.
///
/// This first function-call milestone supports primitive arguments, typed parameters,
/// literal defaults, overload selection, and a single return expression. More complex
/// statement execution and nested calls are added in later runtime milestones.
pub fn execute_function_call(
    source: &str,
    function_name: &str,
    arguments: &[String],
    caller: &RuntimeContext,
) -> JavserResult<RuntimeValue> {
    let functions = parse_functions(source).map_err(JavserError::syntax)?;
    let evaluated_arguments = arguments
        .iter()
        .map(|expression| evaluate_runtime_expression(expression, caller))
        .collect::<JavserResult<Vec<_>>>()?;

    let function = select_function(function_name, &evaluated_arguments, &functions)?;
    let mut local = caller.clone();
    local.push_scope();

    for (index, parameter) in function.parameters.iter().enumerate() {
        let value = if let Some(value) = evaluated_arguments.get(index) {
            value.clone()
        } else {
            parse_default_value(parameter.default_value.as_deref().ok_or_else(|| {
                JavserError::runtime(format!(
                    "Missing argument for parameter '{}' in function '{}'",
                    parameter.name, function_name
                ))
            })?)?
        };
        validate_type(&parameter.type_name, &value).map_err(|message| {
            JavserError::type_error(format!(
                "Argument '{}' for function '{}': {}",
                parameter.name, function_name, message
            ))
        })?;
        local.define_variable(parameter.name.clone(), value)?;
    }

    let return_expression = function
        .body
        .lines()
        .map(strip_comment)
        .map(str::trim)
        .find_map(|line| line.strip_prefix("return")
            .filter(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace))
            .map(str::trim)
            .filter(|expression| !expression.is_empty()));

    let result = match return_expression {
        Some(expression) => evaluate_runtime_expression(expression, &local)?,
        None => RuntimeValue::Null,
    };

    if let Some(expected) = function.return_type.as_deref() {
        validate_type(expected, &result).map_err(|message| {
            JavserError::type_error(format!(
                "Return value of function '{}' does not match declared type '{}': {}",
                function_name, expected, message
            ))
        })?;
    }

    Ok(result)
}

fn select_function<'a>(
    name: &str,
    arguments: &[RuntimeValue],
    functions: &'a [Function],
) -> JavserResult<&'a Function> {
    let candidates: Vec<&Function> = functions.iter().filter(|function| function.name == name).collect();
    if candidates.is_empty() {
        return Err(JavserError::with_kind(
            ErrorKind::Name,
            format!("Function '{}' is not declared", name),
        ));
    }

    let matching: Vec<&Function> = candidates.into_iter().filter(|function| {
        let required = function.parameters.iter().filter(|p| p.default_value.is_none()).count();
        arguments.len() >= required
            && arguments.len() <= function.parameters.len()
            && arguments.iter().zip(&function.parameters)
                .all(|(value, parameter)| validate_type(&parameter.type_name, value).is_ok())
    }).collect();

    match matching.as_slice() {
        [function] => Ok(*function),
        [] => Err(JavserError::type_error(format!(
            "No matching overload or argument count for function '{}'",
            name
        ))),
        _ => Err(JavserError::type_error(format!(
            "Ambiguous overload for function '{}'",
            name
        ))),
    }
}

fn validate_type(expected: &str, value: &JavserValue) -> Result<(), String> {
    let actual = value.type_name();
    let matches = actual == expected || (expected == "float" && actual == "int");
    if matches {
        Ok(())
    } else {
        Err(format!("expected '{}', received '{}'", expected, actual))
    }
}

fn parse_default_value(source: &str) -> JavserResult<JavserValue> {
    let source = source.trim();
    if source == "null" { return Ok(JavserValue::Null); }
    if source == "true" { return Ok(JavserValue::Bool(true)); }
    if source == "false" { return Ok(JavserValue::Bool(false)); }
    if source.starts_with('"') && source.ends_with('"') && source.len() >= 2 {
        return Ok(JavserValue::String(decode_string(&source[1..source.len() - 1])));
    }
    if let Ok(value) = source.parse::<i64>() { return Ok(JavserValue::Int(value)); }
    if let Ok(value) = source.parse::<f64>() { return Ok(JavserValue::Float(value)); }
    Err(JavserError::syntax(format!("Unsupported default value '{}'", source)))
}

fn decode_string(source: &str) -> String {
    let mut result = String::new();
    let mut escaped = false;
    for ch in source.chars() {
        if escaped {
            result.push(match ch {
                'n' => '\n',
                't' => '\t',
                '"' => '"',
                '\\' => '\\',
                other => other,
            });
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else {
            result.push(ch);
        }
    }
    if escaped { result.push('\\'); }
    result
}

fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in line.char_indices() {
        if in_string {
            if escaped { escaped = false; }
            else if ch == '\\' { escaped = true; }
            else if ch == '"' { in_string = false; }
        } else if ch == '"' {
            in_string = true;
        } else if ch == '/' && line[index..].starts_with("//") {
            return &line[..index];
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_typed_function_with_runtime_arguments() {
        let source = "fn add(a: int, b: int) -> int {\n return a + b\n}";
        let mut caller = RuntimeContext::new();
        caller.define_variable("base", RuntimeValue::Int(10)).unwrap();
        let args = vec!["base".into(), "5 * 2".into()];
        assert_eq!(execute_function_call(source, "add", &args, &caller).unwrap(), RuntimeValue::Int(20));
    }

    #[test]
    fn applies_literal_default_arguments() {
        let source = "fn greet(name: string, title: string = \"Guest\") -> string {\n return title + \" \" + name\n}";
        let args = vec!["\"Javy\"".into()];
        assert_eq!(
            execute_function_call(source, "greet", &args, &RuntimeContext::new()).unwrap(),
            RuntimeValue::String("Guest Javy".into())
        );
    }

    #[test]
    fn selects_overload_using_runtime_argument_types() {
        let source = "fn show(value: int) -> string {\n return \"number\"\n}\nfn show(value: string) -> string {\n return \"text\"\n}";
        let args = vec!["\"hello\"".into()];
        assert_eq!(
            execute_function_call(source, "show", &args, &RuntimeContext::new()).unwrap(),
            RuntimeValue::String("text".into())
        );
    }

    #[test]
    fn rejects_argument_type_mismatch() {
        let source = "fn add(a: int) -> int {\n return a + 1\n}";
        let args = vec!["\"wrong\"".into()];
        assert_eq!(
            execute_function_call(source, "add", &args, &RuntimeContext::new()).unwrap_err().code(),
            "E002"
        );
    }

    #[test]
    fn caller_scope_is_not_modified_by_function_parameters() {
        let source = "fn double(value: int) -> int {\n return value * 2\n}";
        let mut caller = RuntimeContext::new();
        caller.define_variable("value", RuntimeValue::Int(7)).unwrap();
        let args = vec!["3".into()];
        assert_eq!(execute_function_call(source, "double", &args, &caller).unwrap(), RuntimeValue::Int(6));
        assert_eq!(caller.get_variable("value").unwrap(), &RuntimeValue::Int(7));
    }

    #[test]
    fn rejects_unknown_function_name() {
        assert_eq!(
            execute_function_call("", "missing", &[], &RuntimeContext::new()).unwrap_err().code(),
            "E004"
        );
    }
}
