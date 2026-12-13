#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReturnStatement {
    pub expression: String,
}

/// Extracts simple line-based return statements from a function body.
/// Expression parsing and return-type compatibility are handled in later milestones.
pub fn parse_return_statements(body: &str) -> Result<Vec<ReturnStatement>, String> {
    let mut returns = Vec::new();
    for (line_number, line) in body.lines().enumerate() {
        let code = line.split_once("//").map_or(line, |(code, _)| code).trim();
        if let Some(rest) = code.strip_prefix("return") {
            if rest.chars().next().is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_') {
                continue;
            }
            let expression = rest.trim();
            if expression.is_empty() {
                return Err(format!("'return' requires an expression at function line {}", line_number + 1));
            }
            returns.push(ReturnStatement { expression: expression.to_string() });
        }
    }
    Ok(returns)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_return_expression() {
        let values = parse_return_statements("return a + b").unwrap();
        assert_eq!(values[0].expression, "a + b");
    }

    #[test]
    fn ignores_return_word_inside_identifier() {
        assert!(parse_return_statements("return_value = 10").unwrap().is_empty());
    }

    #[test]
    fn rejects_empty_return() {
        assert!(parse_return_statements("return").unwrap_err().contains("requires an expression"));
    }

    #[test]
    fn ignores_return_in_comment() {
        assert!(parse_return_statements("// return 10").unwrap().is_empty());
    }
}
