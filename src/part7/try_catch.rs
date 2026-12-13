//! Part 7.3: static validation for try/catch blocks.

/// A validated source-level try/catch block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TryCatchBlock {
    pub error_name: String,
    pub try_line: usize,
    pub catch_line: usize,
}

/// Validate try/catch structure and return each discovered block.
/// This checks syntax shape only; it does not execute either block.
pub fn validate_try_catch(source: &str) -> Result<Vec<TryCatchBlock>, String> {
    let chars: Vec<char> = source.chars().collect();
    let mut blocks = Vec::new();
    let mut index = 0;

    while index < chars.len() {
        if starts_comment(&chars, index) {
            index = skip_line(&chars, index);
            continue;
        }
        if chars[index] == '"' || chars[index] == '\'' {
            index = skip_string(&chars, index)?;
            continue;
        }
        if is_word_at(&chars, index, "try") {
            let try_start = index;
            index += 3;
            index = skip_space_and_comments(&chars, index)?;
            if chars.get(index) != Some(&'{') {
                return Err(format!("Expected '{{' after try at line {}", line_at(&chars, try_start)));
            }
            let try_open = index;
            let try_close = matching_brace(&chars, try_open)?;
            let try_body: String = chars[try_open + 1..try_close].iter().collect();
            let try_line_offset = line_at(&chars, try_open + 1).saturating_sub(1);
            blocks.extend(validate_try_catch(&try_body)?.into_iter().map(|mut block| {
                block.try_line += try_line_offset;
                block.catch_line += try_line_offset;
                block
            }));
            index = try_close + 1;
            index = skip_space_and_comments(&chars, index)?;
            if !is_word_at(&chars, index, "catch") {
                return Err(format!("Expected catch block after try at line {}", line_at(&chars, try_start)));
            }
            let catch_start = index;
            index += 5;
            index = skip_space_and_comments(&chars, index)?;
            let name_start = index;
            while chars.get(index).is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_') {
                index += 1;
            }
            if name_start == index || chars[name_start].is_ascii_digit() {
                return Err(format!("Expected an error variable name after catch at line {}", line_at(&chars, catch_start)));
            }
            let error_name: String = chars[name_start..index].iter().collect();
            index = skip_space_and_comments(&chars, index)?;
            if chars.get(index) != Some(&'{') {
                return Err(format!("Expected '{{' after catch variable '{}' at line {}", error_name, line_at(&chars, catch_start)));
            }
            let catch_open = index;
            let catch_close = matching_brace(&chars, catch_open)?;
            let catch_body: String = chars[catch_open + 1..catch_close].iter().collect();
            let catch_line_offset = line_at(&chars, catch_open + 1).saturating_sub(1);
            blocks.extend(validate_try_catch(&catch_body)?.into_iter().map(|mut block| {
                block.try_line += catch_line_offset;
                block.catch_line += catch_line_offset;
                block
            }));
            index = catch_close + 1;
            blocks.push(TryCatchBlock {
                error_name,
                try_line: line_at(&chars, try_start),
                catch_line: line_at(&chars, catch_start),
            });
            continue;
        }
        if is_word_at(&chars, index, "catch") {
            return Err(format!("catch without a matching try at line {}", line_at(&chars, index)));
        }
        index += 1;
    }
    Ok(blocks)
}

fn is_word_char(ch: char) -> bool { ch.is_ascii_alphanumeric() || ch == '_' }

fn is_word_at(chars: &[char], index: usize, word: &str) -> bool {
    let end = index + word.len();
    if end > chars.len() || chars[index..end].iter().collect::<String>() != word { return false; }
    (index == 0 || !is_word_char(chars[index - 1]))
        && (end == chars.len() || !is_word_char(chars[end]))
}

fn starts_comment(chars: &[char], index: usize) -> bool {
    chars.get(index) == Some(&'/') && chars.get(index + 1) == Some(&'/')
}

fn skip_line(chars: &[char], mut index: usize) -> usize {
    while index < chars.len() && chars[index] != '\n' { index += 1; }
    index
}

fn skip_string(chars: &[char], start: usize) -> Result<usize, String> {
    let quote = chars[start];
    let mut index = start + 1;
    while index < chars.len() {
        if chars[index] == '\\' { index = (index + 2).min(chars.len()); continue; }
        if chars[index] == quote { return Ok(index + 1); }
        index += 1;
    }
    Err(format!("Unterminated string at line {}", line_at(chars, start)))
}

fn skip_space_and_comments(chars: &[char], mut index: usize) -> Result<usize, String> {
    loop {
        while chars.get(index).is_some_and(|c| c.is_whitespace()) { index += 1; }
        if starts_comment(chars, index) { index = skip_line(chars, index); continue; }
        return Ok(index);
    }
}

fn matching_brace(chars: &[char], open: usize) -> Result<usize, String> {
    let mut depth = 0usize;
    let mut index = open;
    while index < chars.len() {
        if starts_comment(chars, index) { index = skip_line(chars, index); continue; }
        if chars[index] == '"' || chars[index] == '\'' { index = skip_string(chars, index)?; continue; }
        match chars[index] {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 { return Ok(index); }
            }
            _ => {}
        }
        index += 1;
    }
    Err(format!("Unclosed block starting at line {}", line_at(chars, open)))
}

fn line_at(chars: &[char], index: usize) -> usize {
    chars[..index.min(chars.len())].iter().filter(|c| **c == '\n').count() + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_basic_try_catch() {
        let blocks = validate_try_catch("try {\n  risky()\n} catch error {\n  recover()\n}").unwrap();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].error_name, "error");
        assert_eq!((blocks[0].try_line, blocks[0].catch_line), (1, 3));
    }

    #[test]
    fn supports_nested_try_catch_blocks() {
        let source = "try {\n try { work() } catch inner { recover() }\n} catch outer { fallback() }";
        assert_eq!(validate_try_catch(source).unwrap().len(), 2);
    }

    #[test]
    fn rejects_try_without_catch() {
        assert!(validate_try_catch("try { work() }").unwrap_err().contains("Expected catch"));
    }

    #[test]
    fn rejects_catch_without_try() {
        assert!(validate_try_catch("catch error { recover() }").unwrap_err().contains("without a matching try"));
    }

    #[test]
    fn rejects_missing_error_name_and_braces() {
        assert!(validate_try_catch("try {} catch { }").unwrap_err().contains("error variable name"));
        assert!(validate_try_catch("try {} catch err recover()").unwrap_err().contains("Expected '{'"));
    }

    #[test]
    fn ignores_keywords_inside_comments_and_strings() {
        let source = "// try {} catch fake {}\nlet note = \"try { catch }\"\ntry {} catch err {}";
        assert_eq!(validate_try_catch(source).unwrap().len(), 1);
    }
}
