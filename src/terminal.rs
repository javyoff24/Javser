//! Small, dependency-free terminal styling helpers for the Javser CLI.
use std::io::{self, IsTerminal, Write};
const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const CYAN: &str = "\x1b[38;2;45;212;191m";
const GREEN: &str = "\x1b[38;2;74;222;128m";
const YELLOW: &str = "\x1b[38;2;250;204;21m";
const RED: &str = "\x1b[38;2;248;113;113m";
const MUTED: &str = "\x1b[38;2;148;163;184m";
fn paint(text: &str, style: &str, enabled: bool) -> String { if enabled { format!("{style}{text}{RESET}") } else { text.to_owned() } }
pub fn enabled() -> bool { io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none() && std::env::var("TERM").map(|v| v != "dumb").unwrap_or(true) }
pub fn banner() {
    let color = enabled();
    let line = paint("────────────────────────────────────────", MUTED, color);
    println!("\n{line}\n  {}  {}", paint(" JAVSER ", CYAN, color), paint("Backend programming language", BOLD, color));
    println!("{line}");
}
pub fn success(message: impl AsRef<str>) { let _ = writeln!(io::stdout().lock(), "{} {}", paint("✔", GREEN, enabled()), message.as_ref()); }
pub fn info(message: impl AsRef<str>) { let _ = writeln!(io::stdout().lock(), "{} {}", paint("›", CYAN, enabled()), message.as_ref()); }
pub fn warning(message: impl AsRef<str>) { let _ = writeln!(io::stdout().lock(), "{} {}", paint("!", YELLOW, enabled()), message.as_ref()); }
pub fn error(message: impl AsRef<str>) { let _ = writeln!(io::stderr().lock(), "{} {}", paint("✖", RED, io::stderr().is_terminal()), message.as_ref()); }
pub fn heading(message: impl AsRef<str>) { println!("{} {}", paint("◆", CYAN, enabled()), paint(message.as_ref(), BOLD, enabled())); }
pub fn key_value(key: &str, value: &str) { println!("  {} {}", paint(key, MUTED, enabled()), value); }
