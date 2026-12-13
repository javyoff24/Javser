//! Source-level module and import resolver for Javser.
//!
//! Imports use paths relative to the importing file. Imported files are expanded
//! once in dependency-first order, and \`export fn\` is normalized to a function
//! declaration before parsing. The current module model shares one interpreter
//! namespace; module aliases and private symbol isolation are future work.
use std::collections::HashSet;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleError {
    pub message: String,
    pub path: Option<PathBuf>,
    pub line: Option<usize>,
}

impl ModuleError {
    fn new(message: impl Into<String>, path: Option<PathBuf>, line: Option<usize>) -> Self {
        Self { message: message.into(), path, line }
    }
}

impl fmt::Display for ModuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (&self.path, self.line) {
            (Some(path), Some(line)) => write!(f, "{}:{}: {}", path.display(), line, self.message),
            (Some(path), None) => write!(f, "{}: {}", path.display(), self.message),
            _ => write!(f, "{}", self.message),
        }
    }
}
impl std::error::Error for ModuleError {}

/// Resolve a source file and every imported module into one dependency-first source unit.
pub fn resolve_file(path: impl AsRef<Path>) -> Result<String, ModuleError> {
    let path = path.as_ref();
    let canonical = fs::canonicalize(path).map_err(|error| ModuleError::new(
        format!("Cannot open source file: {error}"), Some(path.to_path_buf()), None
    ))?;
    let mut resolver = Resolver::default();
    resolver.load_module(&canonical)
}

/// Resolve imports in an in-memory source string relative to \`base_dir\`.
pub fn resolve_source(source: &str, base_dir: impl AsRef<Path>) -> Result<String, ModuleError> {
    let mut resolver = Resolver::default();
    resolver.expand_source(source, base_dir.as_ref(), None, false)
}

#[derive(Default)]
struct Resolver {
    visited: HashSet<PathBuf>,
    stack: Vec<PathBuf>,
}

impl Resolver {
    fn load_module(&mut self, path: &Path) -> Result<String, ModuleError> {
        let canonical = fs::canonicalize(path).map_err(|error| ModuleError::new(
            format!("Cannot resolve imported module: {error}"), Some(path.to_path_buf()), None
        ))?;
        if self.stack.contains(&canonical) {
            let chain = self.stack.iter().chain(std::iter::once(&canonical))
                .map(|item| item.display().to_string()).collect::<Vec<_>>().join(" -> ");
            return Err(ModuleError::new(format!("Circular import detected: {chain}"), Some(canonical), None));
        }
        if self.visited.contains(&canonical) {
            return Ok(String::new());
        }

        let source = fs::read_to_string(&canonical).map_err(|error| ModuleError::new(
            format!("Cannot read module: {error}"), Some(canonical.clone()), None
        ))?;
        self.stack.push(canonical.clone());
        let parent = canonical.parent().unwrap_or_else(|| Path::new("."));
        let expanded = self.expand_source(&source, parent, Some(&canonical), true)?;
        self.stack.pop();
        self.visited.insert(canonical);
        Ok(expanded)
    }

    fn expand_source(
        &mut self,
        source: &str,
        base_dir: &Path,
        source_path: Option<&Path>,
        imported: bool,
    ) -> Result<String, ModuleError> {
        let mut output = String::new();
        for (index, line) in source.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with("//") {
                output.push_str(line);
                output.push('\n');
                continue;
            }

            let indentation = &line[..line.len() - line.trim_start().len()];
            if trimmed.starts_with("import") {
                if indentation.len() != 0 {
                    return Err(ModuleError::new(
                        "Imports are only allowed at module scope",
                        source_path.map(Path::to_path_buf), Some(index + 1)
                    ));
                }
                // Standard-library imports are declarations only: their functions
                // are built into the interpreter and need no filesystem expansion.
                if let Some(module_name) = parse_stdlib_import(trimmed) {
                    if !is_stdlib_module(module_name) {
                        return Err(ModuleError::new(format!("Unknown standard library module '{module_name}'"), source_path.map(Path::to_path_buf), Some(index + 1)));
                    }
                    output.push('\n');
                    continue;
                }
                let import_path = parse_import_path(trimmed).map_err(|message| ModuleError::new(
                    message, source_path.map(Path::to_path_buf), Some(index + 1)
                ))?;
                let target = base_dir.join(import_path);
                let dependency = self.load_module(&target).map_err(|mut error| {
                    if error.line.is_none() {
                        error.path = source_path.map(Path::to_path_buf);
                        error.line = Some(index + 1);
                    }
                    error
                })?;
                output.push_str(&dependency);
                continue;
            }

            if trimmed.starts_with("export") {
                if indentation.len() != 0 || !trimmed.starts_with("export fn ") {
                    return Err(ModuleError::new(
                        "Only top-level function declarations can be exported; use 'export fn name(...)'",
                        source_path.map(Path::to_path_buf), Some(index + 1)
                    ));
                }
                output.push_str(&trimmed["export ".len()..]);
                output.push('\n');
                continue;
            }

            if imported && trimmed.starts_with("fn ") {
                // Module-local functions share the current function namespace so
                // exported functions can call helper functions from the same file.
                output.push_str(line);
                output.push('\n');
                continue;
            }

            output.push_str(line);
            output.push('\n');
        }
        Ok(output)
    }
}

fn parse_stdlib_import(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("import")?.trim();
    if rest.starts_with('"') { return None; }
    let name = rest.split_whitespace().next()?;
    if name.contains('.') || name.contains('/') { return None; }
    if rest[name.len()..].trim().is_empty() || rest[name.len()..].trim_start().starts_with("//") { Some(name) } else { None }
}

fn is_stdlib_module(name: &str) -> bool {
    matches!(name, "string" | "math" | "datetime" | "collections" | "json" | "path" | "crypto" | "http" | "database" | "config")
}

fn parse_import_path(line: &str) -> Result<&str, String> {
    let rest = line.strip_prefix("import").unwrap_or_default().trim();
    if !rest.starts_with('"') {
        return Err("Import syntax is: import \"relative/path.jvs\"".into());
    }
    let end = rest[1..].find('"').map(|index| index + 1)
        .ok_or_else(|| "Unterminated module path in import".to_string())?;
    let path = &rest[1..end];
    if path.trim().is_empty() {
        return Err("Module path cannot be empty".into());
    }
    let suffix = rest[end + 1..].trim();
    if !suffix.is_empty() && !suffix.starts_with("//") {
        return Err("Unexpected text after imported module path".into());
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct TestDir(PathBuf);
    impl TestDir {
        fn new() -> Self {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("javser-modules-{}-{id}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn write(&self, name: &str, source: &str) {
            let path = self.0.join(name);
            if let Some(parent) = path.parent() { fs::create_dir_all(parent).unwrap(); }
            fs::write(path, source).unwrap();
        }
    }
    impl Drop for TestDir {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    #[test]
    fn accepts_standard_library_imports_without_filesystem_lookup() {
        let dir = TestDir::new();
        let source = resolve_source(r#"import string
import math
fn main() {
 output(string.upper("hi"))
}
"#, &dir.0).unwrap();
        assert!(!source.contains("import string"));
        assert!(!source.contains("import math"));
        assert!(source.contains("string.upper"));
        assert!(resolve_source("import missing_stdlib\\n", &dir.0).unwrap_err().message.contains("Unknown standard library"));
    }

    #[test]
    fn resolves_relative_imports_and_normalizes_exports() {
        let dir = TestDir::new();
        dir.write("lib/math.jvs", "export fn add(a: int, b: int) -> int {\n return a + b\n}\n");
        dir.write("main.jvs", "import \"lib/math.jvs\"\nfn main() -> int {\n return add(2, 3)\n}\n");
        let source = resolve_file(dir.0.join("main.jvs")).unwrap();
        assert!(source.find("fn add").unwrap() < source.find("fn main").unwrap());
        assert!(!source.contains("import "));
        assert!(!source.contains("export "));
    }

    #[test]
    fn resolves_nested_imports_in_dependency_order() {
        let dir = TestDir::new();
        dir.write("base.jvs", "export fn base() -> int {\n return 4\n}\n");
        dir.write("middle.jvs", "import \"base.jvs\"\nexport fn middle() -> int {\n return base()\n}\n");
        dir.write("main.jvs", "import \"middle.jvs\"\nfn main() -> int {\n return middle()\n}\n");
        let source = resolve_file(dir.0.join("main.jvs")).unwrap();
        assert!(source.find("fn base").unwrap() < source.find("fn middle").unwrap());
        assert!(source.find("fn middle").unwrap() < source.find("fn main").unwrap());
    }

    #[test]
    fn loads_a_shared_module_only_once() {
        let dir = TestDir::new();
        dir.write("shared.jvs", "export fn value() -> int {\n return 1\n}\n");
        dir.write("main.jvs", "import \"shared.jvs\"\nimport \"shared.jvs\"\nfn main() -> int {\n return value()\n}\n");
        let source = resolve_file(dir.0.join("main.jvs")).unwrap();
        assert_eq!(source.matches("fn value").count(), 1);
    }

    #[test]
    fn detects_circular_imports() {
        let dir = TestDir::new();
        dir.write("a.jvs", "import \"b.jvs\"\n");
        dir.write("b.jvs", "import \"a.jvs\"\n");
        let error = resolve_file(dir.0.join("a.jvs")).unwrap_err();
        assert!(error.message.contains("Circular import"));
    }

    #[test]
    fn reports_missing_imports_with_source_location() {
        let dir = TestDir::new();
        dir.write("main.jvs", "import \"missing.jvs\"\n");
        let error = resolve_file(dir.0.join("main.jvs")).unwrap_err();
        assert_eq!(error.line, Some(1));
        assert!(error.message.contains("Cannot resolve"));
    }

    #[test]
    fn rejects_malformed_import_and_export_syntax() {
        let dir = TestDir::new();
        let error = resolve_source("import math.jvs\n", &dir.0).unwrap_err();
        assert!(error.message.contains("Import syntax"));
        let error = resolve_source("export let value = 1\n", &dir.0).unwrap_err();
        assert!(error.message.contains("Only top-level function"));
    }

    #[test]
    fn imports_can_be_resolved_from_in_memory_source() {
        let dir = TestDir::new();
        dir.write("math.jvs", "export fn answer() -> int {\n return 42\n}\n");
        let source = resolve_source("import \"math.jvs\"\nfn main() -> int {\n return answer()\n}\n", &dir.0).unwrap();
        assert!(source.contains("fn answer"));
        assert!(source.contains("fn main"));
    }
}
