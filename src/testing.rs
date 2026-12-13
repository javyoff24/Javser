//! Source-level test discovery and execution for Javser.
use std::{fs, path::{Path, PathBuf}};
use crate::interpreter::AstInterpreter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestResult {
    pub name: String,
    pub file: PathBuf,
    pub passed: bool,
    pub message: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TestReport {
    pub results: Vec<TestResult>,
}
impl TestReport {
    pub fn passed(&self) -> usize { self.results.iter().filter(|r| r.passed).count() }
    pub fn failed(&self) -> usize { self.results.len() - self.passed() }
    pub fn is_success(&self) -> bool { self.failed() == 0 && !self.results.is_empty() }
}

/// Extract named test blocks. Braces in strings and line comments are ignored.
pub fn extract_tests(source: &str) -> Result<Vec<(String, String)>, String> {
    let mut tests = Vec::new();
    let mut offset = 0usize;
    for line in source.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with("test ") {
            let rest = trimmed.strip_prefix("test ").unwrap().trim_start();
            if !rest.starts_with('"') { return Err("Test declaration must use: test \"name\" {".into()); }
            let quote_end = rest[1..].find('"').map(|i| i + 1).ok_or("Unterminated test name")?;
            let name = rest[1..quote_end].to_owned();
            let after_name = rest[quote_end + 1..].trim();
            if after_name != "{" { return Err(format!("Test '{name}' must end its declaration with '{{'")); }
            let open = offset + line.find('{').ok_or("Missing opening brace in test declaration")? + 1;
            let close = matching_brace(source, open).ok_or_else(|| format!("Test '{name}' has an unclosed block"))?;
            tests.push((name, source[open..close].to_owned()));
        }
        offset += line.len();
    }
    Ok(tests)
}
fn matching_brace(source: &str, start: usize) -> Option<usize> {
    let mut depth = 1usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut in_comment = false;
    let mut iter = source[start..].char_indices().peekable();
    while let Some((relative, ch)) = iter.next() {
        if in_comment { if ch == '\n' { in_comment = false; } continue; }
        if in_string {
            if escaped { escaped = false; continue; }
            if ch == '\\' { escaped = true; continue; }
            if ch == '"' { in_string = false; }
            continue;
        }
        if ch == '/' && iter.peek().is_some_and(|(_, next)| *next == '/') {
            iter.next(); in_comment = true; continue;
        }
        match ch {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => { depth -= 1; if depth == 0 { return Some(start + relative); } }
            _ => {}
        }
    }
    None
}
fn collect_files(path: &Path, output: &mut Vec<PathBuf>) -> Result<(), String> {
    if path.is_file() {
        if path.extension().is_some_and(|ext| ext == "jvs") { output.push(path.to_path_buf()); }
        return Ok(());
    }
    if !path.is_dir() { return Err(format!("Test path '{}' does not exist", path.display())); }
    for entry in fs::read_dir(path).map_err(|e| format!("Cannot read '{}': {e}", path.display()))? {
        let item = entry.map_err(|e| e.to_string())?.path();
        if item.is_dir() { collect_files(&item, output)?; }
        else if item.extension().is_some_and(|ext| ext == "jvs") { output.push(item); }
    }
    Ok(())
}
/// Run all test blocks in a .jvs file or recursively in a test directory.
pub fn run_tests(path: impl AsRef<Path>) -> Result<TestReport, String> {
    let path = path.as_ref();
    let mut files = Vec::new();
    collect_files(path, &mut files)?;
    files.sort();
    if files.is_empty() { return Err(format!("No .jvs test files found in '{}'", path.display())); }
    let mut report = TestReport::default();
    for file in files {
        let source = fs::read_to_string(&file).map_err(|e| format!("Cannot read '{}': {e}", file.display()))?;
        for (name, body) in extract_tests(&source).map_err(|e| format!("{}: {e}", file.display()))? {
            let test_source = format!("fn main() {{\n{body}\n}}\n");
            let mut interpreter = AstInterpreter::new();
            let result = interpreter.execute_source(&test_source);
            let (passed, message) = match result {
                Ok(_) => (true, None),
                Err(error) => (false, Some(error.to_string())),
            };
            report.results.push(TestResult { name, file: file.clone(), passed, message });
        }
    }
    Ok(report)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extracts_multiple_test_blocks_and_ignores_braces_in_strings_and_comments() {
        let source = "test \"one\" {\n let text: string = \"}\"\n // }\n assert(true)\n}\ntest \"two\" {\n assert_eq(1, 1)\n}\n";
        let tests = extract_tests(source).unwrap();
        assert_eq!(tests.len(), 2);
        assert_eq!(tests[0].0, "one");
        assert_eq!(tests[1].0, "two");
    }
    #[test]
    fn reports_malformed_test_blocks() {
        assert!(extract_tests("test broken {\n}\n").is_err());
        assert!(extract_tests("test \"missing\" {\n").is_err());
    }
    #[test]
    fn discovers_and_runs_javser_tests() {
        let root = std::env::temp_dir().join(format!("javser-tests-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("basic.jvs"), "test \"math\" {\n assert_eq(2 + 3, 5)\n}\ntest \"boolean\" {\n assert(true)\n}\n").unwrap();
        let report = run_tests(&root).unwrap();
        assert_eq!(report.passed(), 2);
        assert_eq!(report.failed(), 0);
        let _ = fs::remove_dir_all(root);
    }
    #[test]
    fn failed_assertion_is_reported_not_crashed() {
        let root = std::env::temp_dir().join(format!("javser-tests-fail-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("fail.jvs"), "test \"failure\" {\n assert_eq(1, 2)\n}\n").unwrap();
        let report = run_tests(&root).unwrap();
        assert_eq!(report.failed(), 1);
        assert!(report.results[0].message.as_deref().unwrap_or("").contains("Assertion failed"));
        let _ = fs::remove_dir_all(root);
    }
}
