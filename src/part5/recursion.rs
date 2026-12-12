use std::collections::{HashMap, HashSet};

use super::calls::{extract_function_declarations, parse_function_calls};
use super::functions::parse_functions;

/// Returns function names that participate in direct or mutual recursion.
pub fn find_recursive_functions(source: &str) -> Result<Vec<String>, String> {
    let declarations = extract_function_declarations(source)?;
    let functions = super::functions::parse_functions(&declarations)?;
    let declared: HashSet<String> = functions.iter().map(|f| f.name.clone()).collect();
    let mut graph: HashMap<String, Vec<String>> = HashMap::new();

    for function in &functions {
        let calls = parse_function_calls(&function.body)?;
        let edges = calls.into_iter()
            .filter(|call| declared.contains(&call.name))
            .map(|call| call.name)
            .collect();
        graph.insert(function.name.clone(), edges);
    }

    let mut recursive = Vec::new();
    for name in &declared {
        if reaches(name, name, &graph, &mut HashSet::new(), true) {
            recursive.push(name.clone());
        }
    }
    recursive.sort();
    Ok(recursive)
}

fn reaches(
    current: &str,
    target: &str,
    graph: &HashMap<String, Vec<String>>,
    visited: &mut HashSet<String>,
    first: bool,
) -> bool {
    if !first && current == target { return true; }
    if !visited.insert(current.to_string()) { return false; }
    graph.get(current).into_iter().flatten()
        .any(|next| reaches(next, target, graph, visited, false))
}

/// Validates function declarations and call syntax, including recursive calls.
pub fn validate_recursion(source: &str) -> Result<Vec<String>, String> {
    super::calls::validate_function_calls(source)?;
    find_recursive_functions(source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_direct_recursion() {
        let source = "fn countdown(n: int) { if n > 0 { countdown(n - 1) } }";
        assert_eq!(find_recursive_functions(source).unwrap(), vec!["countdown"]);
    }

    #[test]
    fn detects_mutual_recursion() {
        let source = "fn even(n: int) { odd(n) } fn odd(n: int) { even(n) }";
        assert_eq!(find_recursive_functions(source).unwrap(), vec!["even", "odd"]);
    }

    #[test]
    fn ignores_non_recursive_functions() {
        let source = "fn first() { second() } fn second() { }";
        assert!(find_recursive_functions(source).unwrap().is_empty());
    }

    #[test]
    fn validates_recursive_call_arguments() {
        let source = "fn countdown(n: int) { countdown(n - 1) }";
        assert!(validate_recursion(source).is_err());
    }
}
