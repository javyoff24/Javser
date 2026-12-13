//! Interactive source-level debugger for the direct AST interpreter.
use std::{
    collections::BTreeSet,
    io::{self, Write},
    sync::{Arc, Mutex},
};

use crate::error_handling::{JavserError, JavserResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebugEvent {
    pub line: usize,
    pub column: usize,
    pub variables: Vec<(String, String)>,
    pub call_stack: Vec<String>,
}

#[derive(Debug, Default)]
struct DebuggerState {
    breakpoints: BTreeSet<usize>,
    step_mode: bool,
    pause_on_start: bool,
}

/// Shared debugger controller. Clones share breakpoint and stepping state.
#[derive(Clone, Default)]
pub struct Debugger {
    state: Arc<Mutex<DebuggerState>>,
}

impl std::fmt::Debug for Debugger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let state = self.state.lock().map_err(|_| std::fmt::Error)?;
        f.debug_struct("Debugger")
            .field("breakpoints", &state.breakpoints)
            .field("step_mode", &state.step_mode)
            .field("pause_on_start", &state.pause_on_start)
            .finish()
    }
}

impl PartialEq for Debugger {
    fn eq(&self, other: &Self) -> bool { Arc::ptr_eq(&self.state, &other.state) }
}
impl Eq for Debugger {}

impl Debugger {
    /// Create a debugger that pauses at the first executable statement.
    pub fn interactive() -> Self {
        Self {
            state: Arc::new(Mutex::new(DebuggerState {
                breakpoints: BTreeSet::new(),
                step_mode: false,
                pause_on_start: true,
            })),
        }
    }

    pub fn add_breakpoint(&self, line: usize) -> JavserResult<()> {
        if line == 0 { return Err(JavserError::runtime("Breakpoint lines start at 1")); }
        self.state.lock().map_err(|_| JavserError::runtime("Debugger state is unavailable"))?
            .breakpoints.insert(line);
        Ok(())
    }

    pub fn remove_breakpoint(&self, line: usize) -> JavserResult<bool> {
        Ok(self.state.lock().map_err(|_| JavserError::runtime("Debugger state is unavailable"))?
            .breakpoints.remove(&line))
    }

    pub fn breakpoints(&self) -> JavserResult<Vec<usize>> {
        Ok(self.state.lock().map_err(|_| JavserError::runtime("Debugger state is unavailable"))?
            .breakpoints.iter().copied().collect())
    }

    pub fn before_statement(&self, event: DebugEvent) -> JavserResult<()> {
        let should_pause = {
            let mut state = self.state.lock().map_err(|_| JavserError::runtime("Debugger state is unavailable"))?;
            let pause = state.pause_on_start || state.step_mode || state.breakpoints.contains(&event.line);
            state.pause_on_start = false;
            if pause { state.step_mode = false; }
            pause
        };
        if !should_pause { return Ok(()); }

        println!("\nPaused at {}:{} (before statement)", event.line, event.column);
        if !event.call_stack.is_empty() {
            println!("Call stack: {}", event.call_stack.join(" -> "));
        }
        loop {
            print!("(javser-debug) ");
            io::stdout().flush().map_err(|e| JavserError::runtime(format!("Debugger output failed: {e}")))?;
            let mut command = String::new();
            if io::stdin().read_line(&mut command).map_err(|e| JavserError::runtime(format!("Debugger input failed: {e}")))? == 0 {
                return Err(JavserError::runtime("Debugger input closed"));
            }
            let mut words = command.split_whitespace();
            match words.next().unwrap_or("") {
                "c" | "continue" | "run" => return Ok(()),
                "s" | "step" => {
                    self.state.lock().map_err(|_| JavserError::runtime("Debugger state is unavailable"))?.step_mode = true;
                    return Ok(());
                }
                "b" | "break" => {
                    let line = parse_line(words.next())?;
                    self.add_breakpoint(line)?;
                    println!("Breakpoint set at line {line}");
                }
                "d" | "delete" => {
                    let line = parse_line(words.next())?;
                    if self.remove_breakpoint(line)? { println!("Breakpoint removed from line {line}"); }
                    else { println!("No breakpoint at line {line}"); }
                }
                "breakpoints" | "bl" => {
                    let lines = self.breakpoints()?;
                    if lines.is_empty() { println!("No breakpoints set"); }
                    else { println!("Breakpoints: {}", lines.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")); }
                }
                "vars" => {
                    if event.variables.is_empty() { println!("No visible variables"); }
                    for (name, value) in &event.variables { println!("{name} = {value}"); }
                }
                "where" => {
                    println!("Current location: {}:{}", event.line, event.column);
                    if event.call_stack.is_empty() { println!("Call stack: <top-level>"); }
                    else { println!("Call stack: {}", event.call_stack.join(" -> ")); }
                }
                "help" | "h" => print_help(),
                "q" | "quit" => return Err(JavserError::runtime("Execution stopped by debugger")),
                "" => {}
                other => println!("Unknown debugger command '{other}'. Type 'help'."),
            }
        }
    }
}

fn parse_line(value: Option<&str>) -> JavserResult<usize> {
    value.and_then(|v| v.parse::<usize>().ok())
        .filter(|line| *line > 0)
        .ok_or_else(|| JavserError::runtime("Expected a positive source line number"))
}

fn print_help() {
    println!("Debugger commands:");
    println!("  break <line>   Set a breakpoint");
    println!("  delete <line>  Remove a breakpoint");
    println!("  breakpoints    List breakpoints");
    println!("  step           Execute the next statement, then pause");
    println!("  continue       Continue until a breakpoint");
    println!("  vars           Inspect variables visible before this statement");
    println!("  where          Show source position and call stack");
    println!("  quit           Stop the program");
    println!("  help           Show this help");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manages_breakpoints_in_sorted_order() {
        let debugger = Debugger::default();
        debugger.add_breakpoint(12).unwrap();
        debugger.add_breakpoint(3).unwrap();
        debugger.add_breakpoint(12).unwrap();
        assert_eq!(debugger.breakpoints().unwrap(), vec![3, 12]);
        assert!(debugger.remove_breakpoint(3).unwrap());
        assert!(!debugger.remove_breakpoint(3).unwrap());
    }

    #[test]
    fn rejects_zero_line_breakpoints() {
        assert!(Debugger::default().add_breakpoint(0).is_err());
    }

    #[test]
    fn clones_share_breakpoint_state() {
        let debugger = Debugger::default();
        let clone = debugger.clone();
        debugger.add_breakpoint(8).unwrap();
        assert_eq!(clone.breakpoints().unwrap(), vec![8]);
    }
}
