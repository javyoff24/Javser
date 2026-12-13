//! Security primitives for backend applications. These helpers are defense-in-depth;
//! applications must still use parameterized SQL, TLS, and least-privilege permissions.
use std::path::{Path, PathBuf};

/// Compare secrets without early exit based on the first differing byte.
pub fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    let mut difference = left.len() ^ right.len();
    for index in 0..left.len().max(right.len()) {
        difference |= usize::from(left.get(index).copied().unwrap_or(0) ^ right.get(index).copied().unwrap_or(0));
    }
    difference == 0
}

/// Generate a URL-safe token using the operating system random source.
pub fn generate_token(byte_len: usize) -> Result<String, String> {
    if !(16..=256).contains(&byte_len) {
        return Err("Token length must be between 16 and 256 bytes".to_owned());
    }
    let mut bytes = vec![0u8; byte_len];
    getrandom::getrandom(&mut bytes).map_err(|error| format!("Secure random generator failed: {error}"))?;
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut output = String::with_capacity((byte_len * 4 + 2) / 3);
    for chunk in bytes.chunks(3) {
        let a = chunk[0] as usize;
        let b = chunk.get(1).copied().unwrap_or(0) as usize;
        let c = chunk.get(2).copied().unwrap_or(0) as usize;
        output.push(ALPHABET[a >> 2] as char);
        output.push(ALPHABET[((a & 3) << 4) | (b >> 4)] as char);
        if chunk.len() > 1 { output.push(ALPHABET[((b & 15) << 2) | (c >> 6)] as char); }
        if chunk.len() > 2 { output.push(ALPHABET[c & 63] as char); }
    }
    Ok(output)
}

/// Resolve an existing relative file inside a trusted root; rejects traversal and symlink escapes.
pub fn resolve_existing_path(root: impl AsRef<Path>, relative: impl AsRef<Path>) -> Result<PathBuf, String> {
    let root = root.as_ref().canonicalize().map_err(|e| format!("Invalid security root: {e}"))?;
    let relative = relative.as_ref();
    if relative.as_os_str().is_empty() || relative.is_absolute() {
        return Err("Path must be a non-empty relative path".to_owned());
    }
    if relative.components().any(|part| matches!(part, std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_))) {
        return Err("Path traversal is not allowed".to_owned());
    }
    let candidate = root.join(relative).canonicalize().map_err(|e| format!("Could not resolve path: {e}"))?;
    if !candidate.starts_with(&root) {
        return Err("Resolved path escapes the allowed root".to_owned());
    }
    Ok(candidate)
}

/// Validate an SQL identifier for safe interpolation (values must still use bind parameters).
pub fn validate_sql_identifier(value: &str) -> Result<&str, String> {
    let mut chars = value.chars();
    let valid_start = chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_');
    if !valid_start || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_') || value.len() > 128 {
        return Err("Invalid SQL identifier".to_owned());
    }
    Ok(value)
}

/// Reject CR/LF and control characters in values written to HTTP headers.
pub fn validate_header_value(value: &str) -> Result<&str, String> {
    if value.bytes().any(|b| b == b'\r' || b == b'\n' || b == 0 || (b < 0x20 && b != b'\t') || b == 0x7f) {
        return Err("HTTP header value contains forbidden control characters".to_owned());
    }
    Ok(value)
}

/// Replace common credential assignments before logging untrusted text.
pub fn redact_secrets(input: &str) -> String {
    let mut output = Vec::new();
    let mut redact_next = false;
    for token in input.split_whitespace() {
        if redact_next {
            output.push("[REDACTED]");
            redact_next = false;
            continue;
        }
        if token.eq_ignore_ascii_case("bearer") {
            output.push("Bearer");
            redact_next = true;
            continue;
        }
        if let Some((key, _)) = token.split_once('=') {
            if ["password", "passwd", "token", "api_key", "secret", "authorization"]
                .contains(&key.to_ascii_lowercase().as_str()) {
                output.push(if token.ends_with(',') { "api_key=[REDACTED]," } else { "[REDACTED]" });
                continue;
            }
        }
        output.push(token);
    }
    output.join(" ")
}
//! Security primitives for backend applications. These helpers are defense-in-depth;
//! applications must still use parameterized SQL, TLS, and least-privilege permissions.
use std::path::{Path, PathBuf};

/// Compare secrets without early exit based on the first differing byte.
pub fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    let mut difference = left.len() ^ right.len();
    for index in 0..left.len().max(right.len()) {
        difference |= usize::from(left.get(index).copied().unwrap_or(0) ^ right.get(index).copied().unwrap_or(0));
    }
    difference == 0
}

/// Generate a URL-safe token using the operating system random source.
pub fn generate_token(byte_len: usize) -> Result<String, String> {
    if !(16..=256).contains(&byte_len) {
        return Err("Token length must be between 16 and 256 bytes".to_owned());
    }
    let mut bytes = vec![0u8; byte_len];
    getrandom::getrandom(&mut bytes).map_err(|error| format!("Secure random generator failed: {error}"))?;
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut output = String::with_capacity((byte_len * 4 + 2) / 3);
    for chunk in bytes.chunks(3) {
        let a = chunk[0] as usize;
        let b = chunk.get(1).copied().unwrap_or(0) as usize;
        let c = chunk.get(2).copied().unwrap_or(0) as usize;
        output.push(ALPHABET[a >> 2] as char);
        output.push(ALPHABET[((a & 3) << 4) | (b >> 4)] as char);
        if chunk.len() > 1 { output.push(ALPHABET[((b & 15) << 2) | (c >> 6)] as char); }
        if chunk.len() > 2 { output.push(ALPHABET[c & 63] as char); }
    }
    Ok(output)
}

/// Resolve an existing relative file inside a trusted root; rejects traversal and symlink escapes.
pub fn resolve_existing_path(root: impl AsRef<Path>, relative: impl AsRef<Path>) -> Result<PathBuf, String> {
    let root = root.as_ref().canonicalize().map_err(|e| format!("Invalid security root: {e}"))?;
    let relative = relative.as_ref();
    if relative.as_os_str().is_empty() || relative.is_absolute() {
        return Err("Path must be a non-empty relative path".to_owned());
    }
    if relative.components().any(|part| matches!(part, std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_))) {
        return Err("Path traversal is not allowed".to_owned());
    }
    let candidate = root.join(relative).canonicalize().map_err(|e| format!("Could not resolve path: {e}"))?;
    if !candidate.starts_with(&root) {
        return Err("Resolved path escapes the allowed root".to_owned());
    }
    Ok(candidate)
}

/// Validate an SQL identifier for safe interpolation (values must still use bind parameters).
pub fn validate_sql_identifier(value: &str) -> Result<&str, String> {
    let mut chars = value.chars();
    let valid_start = chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_');
    if !valid_start || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_') || value.len() > 128 {
        return Err("Invalid SQL identifier".to_owned());
    }
    Ok(value)
}

/// Reject CR/LF and control characters in values written to HTTP headers.
pub fn validate_header_value(value: &str) -> Result<&str, String> {
    if value.bytes().any(|b| b == b'\r' || b == b'\n' || b == 0 || (b < 0x20 && b != b'\t') || b == 0x7f) {
        return Err("HTTP header value contains forbidden control characters".to_owned());
    }
    Ok(value)
}

/// Replace common credential assignments before logging untrusted text.
pub fn redact_secrets(input: &str) -> String {
    let mut output = Vec::new();
    for token in input.split_inclusive(char::is_whitespace) {
        let trimmed = token.trim_end_matches(char::is_whitespace);
        let suffix = &token[trimmed.len()..];
        let lower = trimmed.to_ascii_lowercase();
        if let Some((key, _)) = trimmed.split_once('=') {
            if ["password", "passwd", "token", "api_key", "secret", "authorization"].contains(&key.to_ascii_lowercase().as_str()) {
                output.push(format!("{key}=[REDACTED]{suffix}"));
                continue;
            }
        }
        if lower.starts_with("bearer ") {
            output.push(format!("Bearer [REDACTED]{suffix}"));
        } else {
            output.push(token.to_owned());
        }
    }
    output.concat()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn constant_time_comparison_checks_content_and_length() {
        assert!(constant_time_eq(b"same", b"same"));
        assert!(!constant_time_eq(b"same", b"Same"));
        assert!(!constant_time_eq(b"short", b"shorter"));
    }
    #[test] fn tokens_are_url_safe_and_random() {
        let a = generate_token(32).unwrap();
        let b = generate_token(32).unwrap();
        assert_eq!(a.len(), 43);
        assert!(a.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'));
        assert_ne!(a, b);
        assert!(generate_token(8).is_err());
    }
    #[test] fn sql_identifiers_are_strict() {
        assert_eq!(validate_sql_identifier("user_table").unwrap(), "user_table");
        assert!(validate_sql_identifier("users; DROP TABLE users").is_err());
        assert!(validate_sql_identifier("1users").is_err());
    }
    #[test] fn header_values_reject_injection() {
        assert!(validate_header_value("text/plain").is_ok());
        assert!(validate_header_value("ok\\r\\nInjected: yes").is_err());
    }
    #[test] fn secrets_are_redacted_from_logs() {
        let safe = redact_secrets("user=Javy api_key=abc Bearer xyz password=hunter2");
        assert!(safe.contains("user=Javy"));
        assert!(!safe.contains("abc"));
        assert!(!safe.contains("hunter2"));
        assert!(!safe.contains("Bearer xyz"));
    }
    #[test] fn path_resolution_blocks_traversal() {
        let root = std::env::temp_dir().join(format!("javser-security-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("safe.txt"), "ok").unwrap();
        assert!(resolve_existing_path(&root, "safe.txt").is_ok());
        assert!(resolve_existing_path(&root, "../escape.txt").is_err());
        assert!(resolve_existing_path(&root, "/etc/passwd").is_err());
        let _ = std::fs::remove_dir_all(root);
    }
}
