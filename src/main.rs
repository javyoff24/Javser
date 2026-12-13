use std::{collections::HashMap, env, fs, process};
use javser::{ast, parser};

mod security;
mod terminal;
mod updater;
mod logging;
mod operators;
pub mod backend;
mod conditions;
pub mod loops;
pub mod functions;
pub mod data_structures;
pub mod error_handling;
pub mod runtime;

#[derive(Debug, Clone, PartialEq)]
enum Value {
    String(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Null,
}

impl Value {
    fn type_name(&self) -> &'static str {
        match self {
            Value::String(_) => "string",
            Value::Int(_) => "int",
            Value::Float(_) => "float",
            Value::Bool(_) => "bool",
            Value::Null => "null",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Variable {
    name: String,
    value: Value,
}

#[derive(Debug, Clone, PartialEq)]
enum TokenKind {
    Let,
    Ident(String),
    Colon,
    Equal,
    String(String),
    Number(String),
    True,
    False,
    Null,
    Newline,
    Eof,
}

#[derive(Debug, Clone)]
struct Token {
    kind: TokenKind,
    line: usize,
    column: usize,
}

struct Lexer {
    chars: Vec<char>,
    index: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    fn new(source: &str) -> Self {
        Self { chars: source.chars().collect(), index: 0, line: 1, column: 1 }
    }

    fn current(&self) -> Option<char> {
        self.chars.get(self.index).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.current()?;
        self.index += 1;
        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(ch)
    }

    fn token(&self, kind: TokenKind, line: usize, column: usize) -> Token {
        Token { kind, line, column }
    }

    fn tokenize(mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();
        while let Some(ch) = self.current() {
            let line = self.line;
            let column = self.column;
            match ch {
                ' ' | '\t' | '\r' => { self.advance(); }
                '\n' | ';' => {
                    self.advance();
                    tokens.push(self.token(TokenKind::Newline, line, column));
                }
                '/' if self.chars.get(self.index + 1) == Some(&'/') => {
                    while let Some(c) = self.current() {
                        if c == '\n' { break; }
                        self.advance();
                    }
                }
                ':' => { self.advance(); tokens.push(self.token(TokenKind::Colon, line, column)); }
                '=' => { self.advance(); tokens.push(self.token(TokenKind::Equal, line, column)); }
                '"' => {
                    self.advance();
                    let mut value = String::new();
                    let mut closed = false;
                    while let Some(c) = self.current() {
                        match c {
                            '"' => { self.advance(); closed = true; break; }
                            '\\' => {
                                self.advance();
                                match self.advance() {
                                    Some('n') => value.push('\n'),
                                    Some('t') => value.push('\t'),
                                    Some('"') => value.push('"'),
                                    Some('\\') => value.push('\\'),
                                    Some(other) => return Err(format!("Unsupported escape '\\{}' at {}:{}", other, self.line, self.column)),
                                    None => break,
                                }
                            }
                            '\n' => return Err(format!("Unterminated string at {}:{}", line, column)),
                            other => { value.push(other); self.advance(); }
                        }
                    }
                    if !closed { return Err(format!("Unterminated string at {}:{}", line, column)); }
                    tokens.push(self.token(TokenKind::String(value), line, column));
                }
                c if c.is_ascii_digit() => {
                    let start = self.index;
                    while self.current().is_some_and(|v| v.is_ascii_digit()) { self.advance(); }
                    if self.current() == Some('.') && self.chars.get(self.index + 1).is_some_and(|v| v.is_ascii_digit()) {
                        self.advance();
                        while self.current().is_some_and(|v| v.is_ascii_digit()) { self.advance(); }
                    }
                    let number: String = self.chars[start..self.index].iter().collect();
                    tokens.push(self.token(TokenKind::Number(number), line, column));
                }
                c if c.is_ascii_alphabetic() || c == '_' => {
                    let start = self.index;
                    while self.current().is_some_and(|v| v.is_ascii_alphanumeric() || v == '_') { self.advance(); }
                    let word: String = self.chars[start..self.index].iter().collect();
                    let kind = match word.as_str() {
                        "let" => TokenKind::Let,
                        "true" => TokenKind::True,
                        "false" => TokenKind::False,
                        "null" => TokenKind::Null,
                        _ => TokenKind::Ident(word),
                    };
                    tokens.push(self.token(kind, line, column));
                }
                other => return Err(format!("Unexpected character '{}' at {}:{}", other, line, column)),
            }
        }
        tokens.push(self.token(TokenKind::Eof, self.line, self.column));
        Ok(tokens)
    }
}

struct Parser {
    tokens: Vec<Token>,
    index: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self { Self { tokens, index: 0 } }

    fn current(&self) -> &Token { &self.tokens[self.index] }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.index].clone();
        if !matches!(token.kind, TokenKind::Eof) { self.index += 1; }
        token
    }

    fn error(&self, message: &str) -> String {
        format!("{} at {}:{}", message, self.current().line, self.current().column)
    }

    fn expect_colon(&mut self) -> Result<(), String> {
        if matches!(&self.current().kind, TokenKind::Colon) { self.advance(); Ok(()) }
        else { Err(self.error("Expected ':' after variable name")) }
    }

    fn parse_value(&mut self) -> Result<Value, String> {
        let token = self.advance();
        match token.kind {
            TokenKind::String(v) => Ok(Value::String(v)),
            TokenKind::Number(v) if v.contains('.') => v.parse::<f64>().map(Value::Float).map_err(|_| format!("Invalid float at {}:{}", token.line, token.column)),
            TokenKind::Number(v) => v.parse::<i64>().map(Value::Int).map_err(|_| format!("Integer is out of range at {}:{}", token.line, token.column)),
            TokenKind::True => Ok(Value::Bool(true)),
            TokenKind::False => Ok(Value::Bool(false)),
            TokenKind::Null => Ok(Value::Null),
            _ => Err(format!("Expected a literal value at {}:{}", token.line, token.column)),
        }
    }

    fn parse(mut self) -> Result<Vec<Variable>, String> {
        let mut variables = Vec::new();
        while !matches!(&self.current().kind, TokenKind::Eof) {
            if matches!(&self.current().kind, TokenKind::Newline) { self.advance(); continue; }
            if !matches!(&self.current().kind, TokenKind::Let) {
                return Err(self.error("Expected 'let' declaration"));
            }
            self.advance();
            let name_token = self.advance();
            let name = match name_token.kind {
                TokenKind::Ident(name) => name,
                _ => return Err(format!("Expected variable name at {}:{}", name_token.line, name_token.column)),
            };
            self.expect_colon()?;

            let explicit_type = match &self.current().kind {
                TokenKind::Ident(name) => Some(name.clone()),
                _ => None,
            };
            if explicit_type.is_some() {
                self.advance();
                if !matches!(&self.current().kind, TokenKind::Equal) {
                    return Err(self.error("Expected '=' after explicit type"));
                }
                self.advance();
            }

            let value = self.parse_value()?;
            if let Some(expected) = explicit_type {
                let valid = match expected.as_str() {
                    "string" => matches!(&value, Value::String(_)),
                    "int" => matches!(&value, Value::Int(_)),
                    "float" => matches!(&value, Value::Float(_) | Value::Int(_)),
                    "bool" => matches!(&value, Value::Bool(_)),
                    "null" => matches!(&value, Value::Null),
                    _ => return Err(format!("Unknown type '{}' at {}:{}", expected, name_token.line, name_token.column)),
                };
                if !valid {
                    return Err(format!("Type mismatch for '{}': expected {}, found {}", name, expected, value.type_name()));
                }
            }

            if variables.iter().any(|v: &Variable| v.name == name) {
                return Err(format!("Variable '{}' is already declared at {}:{}", name, name_token.line, name_token.column));
            }
            variables.push(Variable { name, value });

            if !matches!(&self.current().kind, TokenKind::Newline | TokenKind::Eof) {
                return Err(self.error("Expected a new line or ';' after declaration"));
            }
        }
        Ok(variables)
    }
}

fn check_source(source: &str) -> Result<Vec<Variable>, String> {
    let tokens = Lexer::new(source).tokenize()?;
    Parser::new(tokens).parse()
}

fn print_help() {
    println!("Javser {} — backend programming language", env!("CARGO_PKG_VERSION"));
    println!();
    println!("Usage:");
    println!("  javser check <file.jvs>");
    println!("  javser check-types <file.jvs>");
    println!("  javser run <file.jvs>");
    println!("  javser run-ast <file.jvs>");
    println!("  javser run-legacy <file.jvs>");
    println!("  javser serve <server.jvs>");
    println!("  javser check-server <server.jvs>");
    println!("  javser db-query <database.sqlite> <sql>");
    println!("  javser db-exec <database.sqlite> <sql>");
    println!("  javser run-vars <file.jvs>");
    println!("  javser run-if <file.jvs>");
    println!("  javser run-loops <file.jvs>");
    println!("  javser eval-runtime <expression>");
    println!("  javser eval <expression>");
    println!("  javser condition <boolean-expression>");
    println!("  javser validate-flow <file.jvs>");
    println!("  javser validate-loops <file.jvs>");
    println!("  javser validate-functions <file.jvs>");
    println!("  javser validate-function-calls <file.jvs>");
    println!("  javser validate-function-results <file.jvs>");
    println!("  javser validate-recursion <file.jvs>");
    println!("  javser validate-scopes <file.jvs>");
    println!("  javser validate-nested-calls <file.jvs>");
    println!("  javser validate-all-functions <file.jvs>");
    println!("  javser validate-try-catch <file.jvs>");
    println!("  javser validate-throw <file.jvs>");
    println!("  javser validate-finally <file.jvs>");
    println!("  javser validate-custom-errors <file.jvs>");
    println!("  javser validate-error-codes <file.jvs>");
    println!("  javser init [project-name]");
    println!("  javser install <name> <local-path>");
    println!("  javser install <name@version>");
    println!("  javser remove <name>");
    println!("  javser update [--check | --yes]");
    println!("  javser packages update");
    println!("  javser packages");
    println!("  javser test [tests-directory | test-file.jvs]");
    println!("  javser debug <file.jvs>");
    println!("  javser range <start..end | start..=end>");
    println!("  javser --version");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cwd = env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    let pm_result = match args.get(1).map(String::as_str) {
        Some("init") => {
            let name = args.get(2).cloned().or_else(|| cwd.file_name().map(|s| s.to_string_lossy().into_owned())).unwrap_or_else(|| "javser_app".into());
            Some(javser::package_manager::init_project(&cwd, &name).map(|_| println!("Javser project initialized: {name}")))
        }
        Some("install") if args.len() == 4 => Some(javser::package_manager::install_local(&cwd, &args[2], &args[3]).map(|_| println!("Installed local package: {}", args[2]))),
        Some("install") if args.len() == 3 => Some(javser::package_manager::install_registry(&cwd, &args[2]).map(|_| println!("Installed package: {}", args[2]))),
        Some("remove") if args.len() == 3 => Some(javser::package_manager::remove(&cwd, &args[2]).map(|_| println!("Removed package: {}", args[2]))),
        Some("update") if args.len() <= 4 => Some(updater::update(args.iter().any(|a| a == "--yes"), args.iter().any(|a| a == "--quiet"))),
        Some("packages") if args.len() == 3 && args[2] == "update" => Some(javser::package_manager::update(&cwd).map(|n| terminal::success(format!("Updated {n} package(s)")))),
        Some("packages") if args.len() == 2 => Some(javser::package_manager::list(&cwd).map(|lock| {
            if lock.packages.is_empty() { println!("No installed packages"); }
            for (name, package) in lock.packages { println!("{name} {} ({})", package.version, package.source); }
        })),
        _ => None,
    };
    if let Some(result) = pm_result {
        if let Err(error) = result { terminal::error(format!("Javser command failed: {error}")); process::exit(1); }
        return;
    }
    if args.get(1).map(String::as_str) == Some("test") && args.len() <= 3 {
        let test_path = args.get(2).map(std::path::PathBuf::from).unwrap_or_else(|| cwd.join("tests"));
        match javser::testing::run_tests(&test_path) {
            Ok(report) => {
                for result in &report.results {
                    if result.passed { println!("  PASS  {} ({})", result.name, result.file.display()); }
                    else { println!("  FAIL  {} ({})", result.name, result.file.display()); if let Some(message) = &result.message { println!("        {message}"); } }
                }
                println!("\nJavser tests: {} passed, {} failed, {} total", report.passed(), report.failed(), report.results.len());
                if !report.is_success() { process::exit(1); }
            }
            Err(error) => { eprintln!("Javser test error: {error}"); process::exit(1); }
        }
        return;
    }
    if args.len() == 2 && (args[1] == "--version" || args[1] == "-V") {
        terminal::banner();
        terminal::key_value("Version", env!("CARGO_PKG_VERSION"));
        terminal::success("Javser CLI is ready.");
        return;
    }
    if args.len() == 2 && (args[1] == "--help" || args[1] == "-h") {
        print_help();
        return;
    }
    if args.len() == 3 && args[1] == "check-server" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        match backend::parse_server(&source) {
            Ok(config) => println!("Javser: valid HTTP server — {} route(s), {} middleware(s), address {}", config.routes.len(), config.middlewares.len(), config.address),
            Err(error) => { eprintln!("Javser server error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "serve" {
        if let Err(error) = backend::serve_file(&args[2]) {
            eprintln!("Javser server error: {}", error);
            process::exit(1);
        }
        return;
    }
    if args.len() == 4 && (args[1] == "db-query" || args[1] == "db-exec") {
        let database = match javser::database::Database::open(&args[2]) {
            Ok(database) => database,
            Err(error) => { eprintln!("Javser database error: {}", error); process::exit(1); }
        };
        if args[1] == "db-query" {
            match database.query(&args[3], &[]) {
                Ok(rows) => println!("{}", serde_json::to_string_pretty(&rows).unwrap_or_else(|_| "[]".to_owned())),
                Err(error) => { eprintln!("Javser database error: {}", error); process::exit(1); }
            }
        } else {
            match database.execute(&args[3], &[]) {
                Ok(count) => println!("Javser: {} row(s) affected", count),
                Err(error) => { eprintln!("Javser database error: {}", error); process::exit(1); }
            }
        }
        return;
    }
    if args.len() == 3 && args[1] == "range" {
        let spec = &args[2];
        let (start_text, end_text, inclusive) = if let Some((a, b)) = spec.split_once("..=") {
            (a, b, true)
        } else if let Some((a, b)) = spec.split_once("..") {
            (a, b, false)
        } else {
            eprintln!("Use a range such as 1..5 or 1..=5");
            process::exit(2);
        };
        let start = start_text.parse::<i64>().unwrap_or_else(|_| {
            eprintln!("Invalid range start"); process::exit(2)
        });
        let end = end_text.parse::<i64>().unwrap_or_else(|_| {
            eprintln!("Invalid range end"); process::exit(2)
        });
        match loops::run_range(start, end, inclusive, |value| {
            println!("{}", value);
            Ok(loops::LoopControl::Continue)
        }) {
            Ok(count) => println!("Completed: {} iteration(s)", count),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "validate-throw" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        match error_handling::validate_throw(&source) {
            Ok(statements) => println!("Javser: valid throw statements — {} statement(s)", statements.len()),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "validate-error-codes" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        match error_handling::validate_error_code_declarations(&source) {
            Ok(codes) => println!("Javser: valid custom diagnostic codes — {} code(s)", codes.len()),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "validate-custom-errors" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        match error_handling::validate_custom_error_declarations(&source) {
            Ok(errors) => println!("Javser: valid custom error declarations — {} type(s)", errors.len()),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "validate-finally" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        if let Err(error) = error_handling::validate_try_catch(&source) {
            eprintln!("Javser error: {}", error);
            process::exit(1);
        }
        match error_handling::validate_finally(&source) {
            Ok(blocks) => println!("Javser: valid finally structure — {} block(s)", blocks.len()),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "validate-function-errors" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        match error_handling::validate_function_error_integration(&source) {
            Ok(report) => println!(
                "Javser: valid function error integration — {} function(s) throwing, {} throw statement(s), {} try/catch block(s)",
                report.functions_with_throw.len(), report.throw_statements, report.try_catch_blocks
            ),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "validate-try-catch" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        match error_handling::validate_try_catch(&source) {
            Ok(blocks) => println!("Javser: valid try/catch structure — {} block(s)", blocks.len()),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "validate-all-functions" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        match functions::validate_all_functions(&source) {
            Ok(report) => println!(
                "Javser: all function checks passed — {} function(s), {} call(s), {} result assignment(s), {} recursive function(s)",
                report.functions.len(), report.calls.len(), report.results.len(), report.recursive_functions.len()
            ),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "validate-nested-calls" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        match functions::validate_nested_function_calls(&source) {
            Ok(calls) => println!("Javser: valid nested function calls — {} call(s)", calls.len()),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "validate-scopes" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        match functions::validate_local_scopes(&source) {
            Ok(()) => println!("Javser: valid function-local scopes"),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "validate-recursion" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        match functions::validate_recursion(&source) {
            Ok(names) if names.is_empty() => println!("Javser: no recursive functions found"),
            Ok(names) => println!("Javser: recursive functions — {}", names.join(", ")),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "validate-functions" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        match functions::validate_functions(&source) {
            Ok(()) => println!("Javser: valid function declarations"),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "validate-function-results" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        match functions::validate_function_results(&source) {
            Ok(results) => println!("Javser: valid function result assignments — {} assignment(s)", results.len()),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "validate-function-calls" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        match functions::validate_function_calls(&source) {
            Ok(calls) => println!("Javser: valid function calls — {} call(s)", calls.len()),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "validate-loops" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        match loops::validate_loops(&source) {
            Ok(()) => println!("Javser: valid loop structure"),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "condition" {
        match conditions::evaluate_condition(&args[2], &HashMap::new()) {
            Ok(value) => println!("{}", value),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "validate-flow" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        match conditions::validate_conditions(&source) {
            Ok(()) => println!("Javser: valid conditional structure"),
            Err(error) => { eprintln!("Javser error: {}", error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "eval-runtime" {
        let context = runtime::RuntimeContext::new();
        match runtime::evaluate_runtime_expression(&args[2], &context)
            .and_then(|value| runtime::to_display_string(&value))
        {
            Ok(value) => println!("{}", value),
            Err(error) => { eprintln!("Javser error [{}]: {}", error.code(), error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "check-types" {
        let source = match javser::modules::resolve_file(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Javser import error: {}", error); process::exit(1); }
        };
        match javser::type_system::check_source(&source) {
            Ok(report) => println!(
                "Javser: type check passed — {} declaration(s), {} function(s), {} call(s)",
                report.declarations, report.functions, report.function_calls
            ),
            Err(errors) => {
                for error in errors { eprintln!("Javser type error: {}", error); }
                process::exit(1);
            }
        }
        return;
    }
    if args.len() == 3 && args[1] == "debug" {
        let mut interpreter = javser::interpreter::AstInterpreter::new();
        interpreter.set_debugger(javser::debugger::Debugger::interactive());
        match interpreter.execute_file(&args[2]) {
            Ok(result) => {
                println!("Javser debugger: program finished");
                println!("Interpreter steps: {}", interpreter.executed_steps());
                if let Some(value) = result {
                    println!("=> {}", javser::runtime::to_display_string(&value).unwrap_or_else(|_| format!("{:?}", value)));
                }
            }
            Err(error) => { eprintln!("Javser debugger [{}]: {}", error.code(), error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && (args[1] == "run" || args[1] == "run-ast") {
        let mut interpreter = javser::interpreter::AstInterpreter::new();
        match interpreter.execute_file(&args[2]) {
            Ok(result) => {
                println!("Javser: direct AST program executed successfully");
                println!("Interpreter steps: {}", interpreter.executed_steps());
                if let Some(value) = result {
                    println!("=> {}", javser::runtime::to_display_string(&value).unwrap_or_else(|_| format!("{:?}", value)));
                }
                for name in interpreter.context().visible_variable_names() {
                    if let Ok(value) = interpreter.context().get_variable(&name) {
                        println!("{} = {}", name, javser::runtime::to_display_string(value).unwrap_or_else(|_| format!("{:?}", value)));
                    }
                }
            }
            Err(error) => { eprintln!("Javser error [{}]: {}", error.code(), error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "run-legacy" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        let mut context = runtime::RuntimeContext::new();
        match runtime::execute_program(&source, &mut context) {
            Ok(report) => {
                println!("Javser: program executed successfully");
                println!("Declarations: {}", report.declarations_executed);
                println!("Function calls: {}", report.function_calls);
                for value in report.function_results { println!("=> {}", value); }
            }
            Err(error) => { eprintln!("Javser error [{}]: {}", error.code(), error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "run-loops" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        let mut context = runtime::RuntimeContext::new();
        match runtime::execute_loops(&source, &mut context) {
            Ok(count) => println!("Javser runtime: executed {} variable declaration(s) in loop program", count),
            Err(error) => { eprintln!("Javser error [{}]: {}", error.code(), error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "run-if" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        let mut context = runtime::RuntimeContext::new();
        match runtime::execute_conditionals(&source, &mut context) {
            Ok(count) => println!("Javser runtime: executed {} variable declaration(s)", count),
            Err(error) => { eprintln!("Javser error [{}]: {}", error.code(), error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "run-vars" {
        let source = match fs::read_to_string(&args[2]) {
            Ok(source) => source,
            Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
        };
        let mut context = runtime::RuntimeContext::new();
        match runtime::execute_variable_declarations(&source, &mut context) {
            Ok(count) => println!("Javser runtime: executed {} variable declaration(s)", count),
            Err(error) => { eprintln!("Javser error [{}]: {}", error.code(), error); process::exit(1); }
        }
        return;
    }
    if args.len() == 3 && args[1] == "eval" {
        match operators::evaluate(&args[2], &HashMap::new()) {
            Ok(value) => println!("{:?}", value),
            Err(error) => {
                eprintln!("Javser error: {}", error);
                process::exit(1);
            }
        }
        return;
    }

    if args.len() != 3 || args[1] != "check" {
        print_help();
        process::exit(2);
    }

    let path = &args[2];
    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("Could not read '{}': {}", path, error);
            process::exit(1);
        }
    };

    match check_source(&source) {
        Ok(variables) => terminal::success(format!("Valid source — {} variable declaration(s)", variables.len())),
        Err(error) => {
            eprintln!("Javser error: {}", error);
            process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_inferred_primitive_values() {
        let vars = check_source("let text: \"hello\"\nlet count: 12\nlet price: 2.5\nlet active: true\nlet empty: null").unwrap();
        assert_eq!(vars.len(), 5);
        assert_eq!(vars[0].value.type_name(), "string");
        assert_eq!(vars[1].value.type_name(), "int");
        assert_eq!(vars[2].value.type_name(), "float");
        assert_eq!(vars[3].value.type_name(), "bool");
        assert_eq!(vars[4].value.type_name(), "null");
    }

    #[test]
    fn accepts_explicit_types() {
        let vars = check_source("let title: string = \"Javser\"\nlet count: int = 7\nlet ratio: float = 1.5\nlet ready: bool = false").unwrap();
        assert_eq!(vars.len(), 4);
    }

    #[test]
    fn rejects_type_mismatch() {
        let error = check_source("let count: int = \"seven\"").unwrap_err();
        assert!(error.contains("Type mismatch"));
    }

    #[test]
    fn rejects_duplicate_variables() {
        let error = check_source("let a: 1\nlet a: 2").unwrap_err();
        assert!(error.contains("already declared"));
    }

    #[test]
    fn rejects_unknown_type() {
        let error = check_source("let item: custom = 1").unwrap_err();
        assert!(error.contains("Unknown type"));
    }
}
