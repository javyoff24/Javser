//! Cross-platform filesystem path utilities.
use std::path::{Component, Path, PathBuf};
pub fn join(parts: &[&str]) -> PathBuf { parts.iter().fold(PathBuf::new(), |mut path, part| { path.push(part); path }) }
pub fn normalize(path: &str) -> String {
    let mut out = PathBuf::new();
    for component in Path::new(path).components() {
        match component {
            Component::CurDir => {},
            Component::ParentDir => { out.pop(); },
            other => out.push(other.as_os_str()),
        }
    }
    out.to_string_lossy().into_owned()
}
pub fn extension(path: &str) -> Option<String> { Path::new(path).extension().map(|v| v.to_string_lossy().into_owned()) }
pub fn file_name(path: &str) -> Option<String> { Path::new(path).file_name().map(|v| v.to_string_lossy().into_owned()) }
pub fn parent(path: &str) -> Option<String> { Path::new(path).parent().map(|v| v.to_string_lossy().into_owned()) }
pub fn is_absolute(path: &str) -> bool { Path::new(path).is_absolute() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn inspects_paths() {
        assert_eq!(extension("src/main.rs").as_deref(), Some("rs"));
        assert_eq!(file_name("src/main.rs").as_deref(), Some("main.rs"));
        assert!(!is_absolute("src/main.rs"));
        assert_eq!(normalize("a/./b/../c"), "a/c");
    }
}
