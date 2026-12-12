use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    pub body: String,
}

/// Parses Part 5.1 function declarations with an empty parameter list.
pub fn parse_functions(source: &str) -> Result<Vec<Function>, String> {
    let chars: Vec<char> = source.chars().collect();
    let mut index = 0;
    let mut functions = Vec::new();
    let mut names = HashSet::new();

    while index < chars.len() {
        skip_space_and_comments(&chars, &mut index);
        if index >= chars.len() { break; }
        if !consume_keyword(&chars, &mut index, "fn") {
            return Err(format!("Expected 'fn' declaration near character {}", index + 1));
        }
        skip_whitespace(&chars, &mut index);
        let name = parse_identifier(&chars, &mut index)
            .ok_or_else(|| format!("Expected function name near character {}", index + 1))?;
        if !names.insert(name.clone()) {
            return Err(format!("Function '{}' is already declared", name));
        }
        skip_whitespace(&chars, &mut index);
        expect_char(&chars, &mut index, '(', "Expected '(' after function name")?;
        skip_whitespace(&chars, &mut index);
        expect_char(&chars, &mut index, ')', "Part 5.1 functions do not accept parameters yet; expected ')'")?;
        skip_whitespace(&chars, &mut index);
        expect_char(&chars, &mut index, '{', "Expected '{' before function body")?;

        let body_start = index;
        let mut depth = 1usize;
        let mut in_string = false;
        let mut escaped = false;
        let mut in_line_comment = false;
        while index < chars.len() && depth > 0 {
            let ch = chars[index];
            let next = chars.get(index + 1).copied();
            if in_line_comment {
                if ch == '\n' { in_line_comment = false; }
                index += 1;
                continue;
            }
            if in_string {
                if escaped { escaped = false; }
                else if ch == '\\' { escaped = true; }
                else if ch == '"' { in_string = false; }
                index += 1;
                continue;
            }
            if ch == '/' && next == Some('/') {
                in_line_comment = true;
                index += 2;
                continue;
            }
            if ch == '"' { in_string = true; index += 1; continue; }
            if ch == '{' { depth += 1; }
            else if ch == '}' { depth -= 1; }
            index += 1;
        }
        if depth != 0 { return Err(format!("Unclosed body for function '{}'", name)); }
        let body_end = index - 1;
        let body: String = chars[body_start..body_end].iter().collect();
        functions.push(Function { name, body });
    }
    Ok(functions)
}

pub fn validate_functions(source: &str) -> Result<(), String> {
    parse_functions(source).map(|_| ())
}

fn skip_whitespace(chars: &[char], index: &mut usize) {
    while chars.get(*index).is_some_and(|ch| ch.is_whitespace()) { *index += 1; }
}

fn skip_space_and_comments(chars: &[char], index: &mut usize) {
    loop {
        skip_whitespace(chars, index);
        if chars.get(*index) == Some(&'/') && chars.get(*index + 1) == Some(&'/') {
            while chars.get(*index).is_some_and(|ch| *ch != '\n') { *index += 1; }
        } else { break; }
    }
}

fn consume_keyword(chars: &[char], index: &mut usize, keyword: &str) -> bool {
    let word: Vec<char> = keyword.chars().collect();
    if chars.get(*index..*index + word.len()) != Some(word.as_slice()) { return false; }
    let after = chars.get(*index + word.len()).copied();
    if after.is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_') { return false; }
    *index += word.len();
    true
}

fn parse_identifier(chars: &[char], index: &mut usize) -> Option<String> {
    let first = chars.get(*index).copied()?;
    if !(first.is_ascii_alphabetic() || first == '_') { return None; }
    let start = *index;
    *index += 1;
    while chars.get(*index).is_some_and(|ch| ch.is_ascii_alphanumeric() || *ch == '_') { *index += 1; }
    Some(chars[start..*index].iter().collect())
}

fn expect_char(chars: &[char], index: &mut usize, expected: char, message: &str) -> Result<(), String> {
    if chars.get(*index) == Some(&expected) { *index += 1; Ok(()) }
    else { Err(format!("{} near character {}", message, *index + 1)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_empty_function() {
        let functions = parse_functions("fn greet() { }").unwrap();
        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].name, "greet");
    }

    #[test]
    fn parses_multiple_functions_and_nested_blocks() {
        let functions = parse_functions("fn first() { if true { loop { break } } }\nfn second() { }").unwrap();
        assert_eq!(functions.len(), 2);
        assert_eq!(functions[1].name, "second");
    }

    #[test]
    fn ignores_braces_inside_strings_and_comments() {
        assert!(validate_functions("fn sample() { let text = \"}\"; // }\n}").is_ok());
    }

    #[test]
    fn rejects_parameters_in_part_5_1() {
        let error = validate_functions("fn greet(name) { }").unwrap_err();
        assert!(error.contains("do not accept parameters"));
    }

    #[test]
    fn rejects_duplicate_function_names() {
        let error = validate_functions("fn run() {} fn run() {}").unwrap_err();
        assert!(error.contains("already declared"));
    }

    #[test]
    fn rejects_missing_body_brace() {
        let error = validate_functions("fn run() {").unwrap_err();
        assert!(error.contains("Unclosed body"));
    }

    #[test]
    fn rejects_non_function_top_level_content() {
        assert!(validate_functions("let x: 1").is_err());
    }
}
