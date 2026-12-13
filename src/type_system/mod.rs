//! Static type system and AST type checker for Javser.
use std::collections::HashMap;

use crate::ast::{
    AssignmentOperator, BinaryOperator, Expression, ExpressionKind, Literal, Program,
    Statement, StatementKind, UnaryOperator, SourceSpan,
};
use crate::parser::parse_blocks;

/// Types understood by the static checker.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Type {
    Any,
    String,
    Int,
    Float,
    Bool,
    Null,
    Array(Box<Type>),
    List(Box<Type>),
    Map(Box<Type>, Box<Type>),
    Task(Box<Type>),
    Object,
    Nullable(Box<Type>),
    Union(Vec<Type>),
    Unknown,
}

impl Type {
    /// Parse a type annotation such as `int`, `string?`, `int | null`,
    /// `Array<string>`, `List<int>`, or `Map<string, int>`.
    pub fn parse(name: &str) -> Result<Self, String> {
        let name = name.trim();
        if name.is_empty() { return Err("Type name cannot be empty".into()); }
        if let Some((left, right)) = split_top_level(name, '|') {
            let mut types = vec![Self::parse(left)?, Self::parse(right)?];
            types.sort_by_key(|ty| format!("{ty:?}"));
            types.dedup();
            return Ok(if types.len() == 1 { types.remove(0) } else { Self::Union(types) });
        }
        if let Some(inner) = name.strip_suffix('?') {
            return Ok(Self::Nullable(Box::new(Self::parse(inner)?)));
        }
        let lower = name.to_ascii_lowercase();
        match lower.as_str() {
            "any" | "dynamic" => return Ok(Self::Any),
            "string" | "str" => return Ok(Self::String),
            "int" | "integer" => return Ok(Self::Int),
            "float" | "number" => return Ok(Self::Float),
            "bool" | "boolean" => return Ok(Self::Bool),
            "null" => return Ok(Self::Null),
            "object" => return Ok(Self::Object),
            "unknown" => return Ok(Self::Unknown),
            _ => {}
        }
        if let Some((container, inner)) = generic_parts(name) {
            let args = split_generic_args(inner)?;
            return match container.to_ascii_lowercase().as_str() {
                "array" if args.len() == 1 => Ok(Self::Array(Box::new(Self::parse(args[0])?))),
                "list" if args.len() == 1 => Ok(Self::List(Box::new(Self::parse(args[0])?))),
                "map" if args.len() == 2 => Ok(Self::Map(Box::new(Self::parse(args[0])?), Box::new(Self::parse(args[1])?))),
                "task" if args.len() == 1 => Ok(Self::Task(Box::new(Self::parse(args[0])?))),
                "array" | "list" | "map" | "task" => Err(format!("Invalid type arguments for {container}")),
                _ => Err(format!("Unknown type '{name}'")),
            };
        }
        Err(format!("Unknown type '{name}'"))
    }

    pub fn name(&self) -> String {
        match self {
            Self::Any => "any".into(), Self::String => "string".into(),
            Self::Int => "int".into(), Self::Float => "float".into(),
            Self::Bool => "bool".into(), Self::Null => "null".into(),
            Self::Array(t) => format!("Array<{}>", t.name()),
            Self::List(t) => format!("List<{}>", t.name()),
            Self::Map(k, v) => format!("Map<{}, {}>", k.name(), v.name()),
            Self::Task(t) => format!("Task<{}>", t.name()),
            Self::Object => "object".into(),
            Self::Nullable(t) => format!("{}?", t.name()),
            Self::Union(items) => items.iter().map(Type::name).collect::<Vec<_>>().join(" | "),
            Self::Unknown => "unknown".into(),
        }
    }

    /// Whether a value of `actual` can be assigned to a variable of `expected`.
    pub fn accepts(&self, actual: &Type) -> bool {
        if self == &Type::Any || actual == &Type::Any || actual == &Type::Unknown || self == &Type::Unknown {
            return true;
        }
        if self == actual { return true; }
        match self {
            Type::Float => actual == &Type::Int,
            Type::Nullable(inner) => actual == &Type::Null || inner.accepts(actual),
            Type::Union(items) => items.iter().any(|item| item.accepts(actual)),
            Type::Object => matches!(actual, Type::Object | Type::Array(_) | Type::List(_) | Type::Map(_,_)),
            _ => false,
        }
    }
}

fn split_top_level(input: &str, delimiter: char) -> Option<(&str, &str)> {
    let mut depth = 0usize;
    for (index, ch) in input.char_indices() {
        match ch { '<' | '(' => depth += 1, '>' | ')' => depth = depth.saturating_sub(1), _ => {} }
        if ch == delimiter && depth == 0 {
            return Some((input[..index].trim(), input[index + ch.len_utf8()..].trim()));
        }
    }
    None
}
fn generic_parts(input: &str) -> Option<(&str, &str)> {
    let open = input.find('<')?;
    input.ends_with('>').then(|| (input[..open].trim(), &input[open + 1..input.len() - 1]))
}
fn split_generic_args(input: &str) -> Result<Vec<&str>, String> {
    let mut args = Vec::new(); let mut depth = 0usize; let mut start = 0usize;
    for (index, ch) in input.char_indices() {
        match ch { '<' => depth += 1, '>' => depth = depth.saturating_sub(1), ',' if depth == 0 => { args.push(input[start..index].trim()); start = index + 1; }, _ => {} }
    }
    args.push(input[start..].trim());
    if args.iter().any(|arg| arg.is_empty()) { return Err("Empty generic type argument".into()); }
    Ok(args)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeDiagnostic {
    pub code: &'static str,
    pub message: String,
    pub span: SourceSpan,
}
impl std::fmt::Display for TypeDiagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} at {}:{}: {}", self.code, self.span.start.line, self.span.start.column, self.message)
    }
}
impl std::error::Error for TypeDiagnostic {}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TypeCheckReport {
    pub declarations: usize,
    pub assignments: usize,
    pub expressions: usize,
    pub function_calls: usize,
    pub functions: usize,
    pub diagnostics: Vec<TypeDiagnostic>,
}
impl TypeCheckReport { pub fn is_valid(&self) -> bool { self.diagnostics.is_empty() } }

#[derive(Debug, Clone)]
struct FunctionSignature {
    parameters: Vec<Type>,
    required: usize,
    return_type: Type,
    is_async: bool,
    span: SourceSpan,
}

#[derive(Debug, Clone)]
pub struct TypeChecker {
    scopes: Vec<HashMap<String, Type>>,
    functions: HashMap<String, Vec<FunctionSignature>>,
    report: TypeCheckReport,
    return_type: Option<Type>,
    loop_depth: usize,
}
impl Default for TypeChecker { fn default() -> Self { Self::new() } }

impl TypeChecker {
    pub fn new() -> Self {
        Self { scopes: vec![HashMap::new()], functions: HashMap::new(), report: TypeCheckReport::default(), return_type: None, loop_depth: 0 }
    }
    pub fn check(program: &Program) -> Result<TypeCheckReport, Vec<TypeDiagnostic>> {
        let mut checker = Self::new();
        checker.check_program(program);
        if checker.report.diagnostics.is_empty() { Ok(checker.report) } else { Err(checker.report.diagnostics) }
    }
    pub fn check_source(source: &str) -> Result<TypeCheckReport, Vec<String>> {
        let program = parse_blocks(source).map_err(|errors| errors.into_iter().map(|e| format!("{} at {}:{}", e.message, e.span.start.line, e.span.start.column)).collect::<Vec<String>>())?;
        Self::check(&program).map_err(|errors| errors.into_iter().map(|e| e.to_string()).collect())
    }
    fn diagnostic(&mut self, code: &'static str, message: impl Into<String>, span: SourceSpan) {
        self.report.diagnostics.push(TypeDiagnostic { code, message: message.into(), span });
    }
    fn check_program(&mut self, program: &Program) {
        // Register signatures before checking bodies so forward calls are valid.
        for statement in &program.statements {
            if let StatementKind::Function { name, parameters, return_type, .. } | StatementKind::AsyncFunction { name, parameters, return_type, .. } = &statement.kind {
                let mut parameter_types = Vec::new(); let mut required = 0;
                for parameter in parameters {
                    match Type::parse(&parameter.parameter_type.0) {
                        Ok(ty) => parameter_types.push(ty),
                        Err(message) => { self.diagnostic("T001", message, parameter.span); parameter_types.push(Type::Any); }
                    }
                    if parameter.default_value.is_none() { required += 1; }
                }
                let result = match return_type {
                    Some(name) => Type::parse(&name.0).unwrap_or_else(|message| { self.diagnostic("T001", message, statement.span); Type::Any }),
                    None => Type::Any,
                };
                let duplicate = self.functions.get(name).is_some_and(|signatures| {
                    signatures.iter().any(|sig| sig.parameters == parameter_types && sig.required == required)
                });
                if duplicate {
                    self.diagnostic("T008", format!("Duplicate function signature '{name}'"), statement.span);
                } else {
                    self.functions.entry(name.clone()).or_default().push(FunctionSignature {
                        parameters: parameter_types, required, return_type: result,
                        is_async: matches!(statement.kind, StatementKind::AsyncFunction { .. }), span: statement.span
                    });
                }
                self.report.functions += 1;
            }
        }
        // Check module-level declarations first so functions can reference globals
        // regardless of whether the function appears before or after the declaration.
        for statement in &program.statements {
            if !matches!(&statement.kind, StatementKind::Function { .. } | StatementKind::AsyncFunction { .. }) {
                self.check_statement(statement);
            }
        }
        for statement in &program.statements {
            if matches!(&statement.kind, StatementKind::Function { .. } | StatementKind::AsyncFunction { .. }) {
                self.check_function(statement);
            }
        }
    }
    fn check_function(&mut self, statement: &Statement) {
        let (StatementKind::Function { parameters, return_type, body, .. } | StatementKind::AsyncFunction { parameters, return_type, body, .. }) = &statement.kind else { return };
        let previous_return = self.return_type.clone();
        self.return_type = return_type.as_ref().and_then(|name| Type::parse(&name.0).ok());
        self.scopes.push(HashMap::new());
        for parameter in parameters {
            let ty = Type::parse(&parameter.parameter_type.0).unwrap_or(Type::Any);
            self.scopes.last_mut().unwrap().insert(parameter.name.clone(), ty.clone());
            if let Some(default) = &parameter.default_value {
                let actual = self.check_expression(default);
                self.require_assignable(&ty, &actual, default.span, "default parameter");
            }
        }
        for child in body { self.check_statement(child); }
        self.scopes.pop();
        self.return_type = previous_return;
    }
    fn check_statement(&mut self, statement: &Statement) {
        match &statement.kind {
            StatementKind::Let { name, declared_type, initializer } => {
                let actual = self.check_expression(initializer);
                let ty = if let Some(annotation) = declared_type {
                    match Type::parse(&annotation.0) {
                        Ok(expected) => { self.require_assignable(&expected, &actual, initializer.span, "variable initializer"); expected }
                        Err(message) => { self.diagnostic("T001", message, statement.span); Type::Any }
                    }
                } else { actual };
                if self.scopes.last().is_some_and(|scope| scope.contains_key(name)) {
                    self.diagnostic("T009", format!("Variable '{name}' is already declared in this scope"), statement.span);
                } else {
                    self.scopes.last_mut().unwrap().insert(name.clone(), ty);
                }
                self.report.declarations += 1;
            }
            StatementKind::Assignment { name, operator, value } => {
                let actual = self.check_expression(value);
                let Some(expected) = self.lookup(name) else { self.diagnostic("T002", format!("Unknown variable '{name}'"), statement.span); return; };
                if *operator == AssignmentOperator::Assign {
                    self.require_assignable(&expected, &actual, value.span, "assignment");
                } else {
                    let target = if *operator == AssignmentOperator::Add && expected == Type::String {
                        Type::String
                    } else if expected == Type::Float {
                        Type::Float
                    } else {
                        Type::Int
                    };
                    if !matches!(expected, Type::Int | Type::Float | Type::Any) && target != Type::String {
                        self.diagnostic("T003", format!("Compound assignment is not supported for {}", expected.name()), statement.span);
                    }
                    self.require_assignable(&expected, &target, statement.span, "compound assignment");
                    if !matches!(actual, Type::Int | Type::Float | Type::Any) && !(target == Type::String && actual == Type::String) {
                        self.diagnostic("T003", format!("Invalid right operand type {} for compound assignment", actual.name()), value.span);
                    }
                }
                self.report.assignments += 1;
            }
            StatementKind::Expression(expression) => { self.check_expression(expression); self.report.expressions += 1; }
            StatementKind::Block(body) => self.check_scoped(body),
            StatementKind::If { branches, else_branch } => {
                for branch in branches {
                    let ty = self.check_expression(&branch.condition);
                    self.require_assignable(&Type::Bool, &ty, branch.condition.span, "if condition");
                    self.check_scoped(&branch.body);
                }
                if let Some(body) = else_branch { self.check_scoped(body); }
            }
            StatementKind::For { variable, start, end, step, body } => {
                for expr in [start, end].into_iter().chain(step.iter()) {
                    let ty = self.check_expression(expr);
                    self.require_assignable(&Type::Int, &ty, expr.span, "for-loop range");
                }
                self.scopes.push(HashMap::from([(variable.clone(), Type::Int)]));
                self.loop_depth += 1; for child in body { self.check_statement(child); } self.loop_depth -= 1;
                self.scopes.pop();
            }
            StatementKind::While { condition, body } => {
                let ty = self.check_expression(condition);
                self.require_assignable(&Type::Bool, &ty, condition.span, "while condition");
                self.loop_depth += 1; self.check_scoped(body); self.loop_depth -= 1;
            }
            StatementKind::Loop { body } => { self.loop_depth += 1; self.check_scoped(body); self.loop_depth -= 1; }
            StatementKind::Return(value) => {
                let actual = value.as_ref().map(|expr| self.check_expression(expr)).unwrap_or(Type::Null);
                if let Some(expected) = self.return_type.clone() {
                    self.require_assignable(&expected, &actual, value.as_ref().map_or(statement.span, |expr| expr.span), "return value");
                }
            }
            StatementKind::Break | StatementKind::Continue => {
                if self.loop_depth == 0 { self.diagnostic("T010", "Loop control used outside a loop", statement.span); }
            }
            StatementKind::Throw(expression) => { self.check_expression(expression); }
            StatementKind::Try { body, catches, finally_body } => {
                self.check_scoped(body);
                for clause in catches {
                    self.scopes.push(HashMap::new());
                    if let Some(name) = &clause.error_name { self.scopes.last_mut().unwrap().insert(name.clone(), Type::Any); }
                    if let Some(ty) = &clause.error_type {
                        if !matches!(ty.0.as_str(), "RuntimeError" | "Error" | "any" | "string") {
                            self.diagnostic("T001", format!("Unknown catch error type '{}'", ty.0), clause.span);
                        }
                    }
                    for child in &clause.body { self.check_statement(child); }
                    self.scopes.pop();
                }
                if let Some(body) = finally_body { self.check_scoped(body); }
            }
            StatementKind::Function { .. } | StatementKind::AsyncFunction { .. } => {}
        }
    }
    fn check_scoped(&mut self, statements: &[Statement]) {
        self.scopes.push(HashMap::new());
        for statement in statements { self.check_statement(statement); }
        self.scopes.pop();
    }
    fn lookup(&self, name: &str) -> Option<Type> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name).cloned())
    }
    fn require_assignable(&mut self, expected: &Type, actual: &Type, span: SourceSpan, context: &str) {
        if !expected.accepts(actual) {
            self.diagnostic("T003", format!("Type mismatch in {context}: expected {}, found {}", expected.name(), actual.name()), span);
        }
    }
    fn check_expression(&mut self, expression: &Expression) -> Type {
        match &expression.kind {
            ExpressionKind::Literal(literal) => match literal {
                Literal::String(_) => Type::String, Literal::Int(_) => Type::Int,
                Literal::Float(_) => Type::Float, Literal::Bool(_) => Type::Bool, Literal::Null => Type::Null,
            },
            ExpressionKind::Identifier(name) => self.lookup(name).unwrap_or_else(|| {
                self.diagnostic("T002", format!("Unknown variable '{name}'"), expression.span); Type::Any
            }),
            ExpressionKind::Group(inner) => self.check_expression(inner),
            ExpressionKind::Await(inner) => {
                let task_type = self.check_expression(inner);
                match task_type {
                    Type::Task(result) => *result,
                    Type::Any => Type::Any,
                    other => {
                        self.diagnostic("T011", format!("await expects Task<T>, found {}", other.name()), expression.span);
                        Type::Any
                    }
                }
            },
            ExpressionKind::Unary { operator, operand } => {
                let ty = self.check_expression(operand);
                match operator {
                    UnaryOperator::Not => { self.require_assignable(&Type::Bool, &ty, operand.span, "'not' operand"); Type::Bool }
                    UnaryOperator::Negate => {
                        if !matches!(ty, Type::Int | Type::Float | Type::Any) { self.diagnostic("T003", format!("Unary '-' expects a number, found {}", ty.name()), operand.span); }
                        ty
                    }
                }
            }
            ExpressionKind::Binary { left, operator, right } => {
                let left_ty = self.check_expression(left);
                let right_ty = self.check_expression(right);
                match operator {
                    BinaryOperator::And | BinaryOperator::Or => {
                        self.require_assignable(&Type::Bool, &left_ty, left.span, "logical operator");
                        self.require_assignable(&Type::Bool, &right_ty, right.span, "logical operator");
                        Type::Bool
                    }
                    BinaryOperator::BitAnd | BinaryOperator::BitOr | BinaryOperator::BitXor | BinaryOperator::ShiftLeft | BinaryOperator::ShiftRight => {
                        self.require_assignable(&Type::Int, &left_ty, left.span, "bitwise operator");
                        self.require_assignable(&Type::Int, &right_ty, right.span, "bitwise operator");
                        Type::Int
                    }
                    BinaryOperator::Equal | BinaryOperator::NotEqual => {
                        if !left_ty.accepts(&right_ty) && !right_ty.accepts(&left_ty) {
                            self.diagnostic("T004", format!("Cannot compare {} with {}", left_ty.name(), right_ty.name()), expression.span);
                        }
                        Type::Bool
                    }
                    BinaryOperator::Greater | BinaryOperator::Less | BinaryOperator::GreaterEqual | BinaryOperator::LessEqual => {
                        if !matches!(left_ty, Type::Int | Type::Float | Type::Any) || !matches!(right_ty, Type::Int | Type::Float | Type::Any) {
                            self.diagnostic("T004", "Ordering comparisons require numeric operands", expression.span);
                        }
                        Type::Bool
                    }
                    BinaryOperator::Add if left_ty == Type::String && right_ty == Type::String => Type::String,
                    BinaryOperator::Add | BinaryOperator::Subtract | BinaryOperator::Multiply | BinaryOperator::Divide | BinaryOperator::Remainder => {
                        if !matches!(left_ty, Type::Int | Type::Float | Type::Any) || !matches!(right_ty, Type::Int | Type::Float | Type::Any) {
                            self.diagnostic("T003", format!("Arithmetic operator expects numbers, found {} and {}", left_ty.name(), right_ty.name()), expression.span);
                            Type::Any
                        } else if left_ty == Type::Float || right_ty == Type::Float { Type::Float } else { Type::Int }
                    }
                }
            }
            ExpressionKind::Call { callee, arguments } => {
                let ExpressionKind::Identifier(name) = &callee.kind else {
                    self.diagnostic("T005", "Only named functions can be called", callee.span); return Type::Any;
                };
                let argument_types: Vec<Type> = arguments.iter().map(|argument| self.check_expression(argument)).collect();
                self.report.function_calls += 1;
                let candidates = self.functions.get(name).cloned().unwrap_or_default();
                let matching = candidates.iter().find(|signature| {
                    argument_types.len() >= signature.required && argument_types.len() <= signature.parameters.len()
                        && argument_types.iter().zip(&signature.parameters).all(|(actual, expected)| expected.accepts(actual))
                });
                if let Some(signature) = matching {
                    if signature.is_async { Type::Task(Box::new(signature.return_type.clone())) }
                    else { signature.return_type.clone() }
                }
                else if candidates.is_empty() && crate::builtins::is_builtin(name) {
                    let expected = crate::builtins::return_type(name).unwrap_or("any");
                    match Type::parse(expected) { Ok(ty) => ty, Err(_) => Type::Any }
                } else if candidates.is_empty() {
                    self.diagnostic("T006", format!("Unknown function '{name}'"), expression.span); Type::Any
                } else {
                    self.diagnostic("T007", format!("No overload of '{name}' accepts ({})", argument_types.iter().map(Type::name).collect::<Vec<_>>().join(", ")), expression.span); Type::Any
                }
            }
        }
    }
}

pub fn check_program(program: &Program) -> Result<TypeCheckReport, Vec<TypeDiagnostic>> {
    TypeChecker::check(program)
}
pub fn check_source(source: &str) -> Result<TypeCheckReport, Vec<String>> {
    TypeChecker::check_source(source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn parses_primitive_and_alias_types() {
        assert_eq!(Type::parse("integer").unwrap(), Type::Int);
        assert_eq!(Type::parse("number").unwrap(), Type::Float);
        assert_eq!(Type::parse("boolean").unwrap(), Type::Bool);
        assert_eq!(Type::parse("str").unwrap(), Type::String);
    }
    #[test] fn parses_nullable_union_and_generic_types() {
        assert_eq!(Type::parse("int?").unwrap(), Type::Nullable(Box::new(Type::Int)));
        assert!(Type::parse("int | string | null").is_ok());
        assert_eq!(Type::parse("Array<string>").unwrap(), Type::Array(Box::new(Type::String)));
        assert_eq!(Type::parse("Map<string, int>").unwrap(), Type::Map(Box::new(Type::String), Box::new(Type::Int)));
        assert_eq!(Type::parse("Task<int>").unwrap(), Type::Task(Box::new(Type::Int)));
    }
    #[test] fn rejects_unknown_or_malformed_types() {
        assert!(Type::parse("Widget").is_err());
        assert!(Type::parse("Array<>").is_err());
        assert!(Type::parse("Map<int>").is_err());
    }
    #[test] fn allows_int_to_float_widening_but_not_narrowing() {
        assert!(Type::Float.accepts(&Type::Int));
        assert!(!Type::Int.accepts(&Type::Float));
    }
    #[test] fn nullable_and_union_types_accept_matching_values() {
        assert!(Type::Nullable(Box::new(Type::Int)).accepts(&Type::Null));
        assert!(Type::Nullable(Box::new(Type::Int)).accepts(&Type::Int));
        assert!(Type::Union(vec![Type::Int, Type::String]).accepts(&Type::String));
    }
    #[test]
    fn checks_async_task_and_await_types() {
        let source = r#"async fn load(id: int) -> int {
    return id
}
fn main() -> int {
    let task: Task<int> = load(7)
    return await task
}"#;
        let report = check_source(source).unwrap();
        assert_eq!(report.functions, 2);
    }

    #[test]
    fn rejects_await_on_non_task_type() {
        let errors = check_source(r#"fn main() {
    let value = await 7
}"#).unwrap_err();
        assert!(errors.iter().any(|error| error.contains("T011")));
    }

    #[test] fn checks_valid_variables_and_inference() {
        let report = check_source("let count: int = 3\nlet total = count + 4\nlet title: string = \"Javser\"").unwrap();
        assert_eq!(report.declarations, 3);
    }
    #[test] fn rejects_incompatible_initializer() {
        let errors = check_source("let count: int = \"three\"").unwrap_err();
        assert!(errors.iter().any(|e| e.contains("T003")));
    }
    #[test] fn detects_unknown_identifiers() {
        let errors = check_source("let total = missing + 1").unwrap_err();
        assert!(errors.iter().any(|e| e.contains("T002")));
    }
    #[test] fn validates_conditions_and_loop_ranges() {
        assert!(check_source("if 1 {\n}\n").is_err());
        assert!(check_source("for i from 1.5 to 5 {\n}\n").is_err());
        assert!(check_source("while true {\n}\n").is_ok());
    }
    #[test] fn validates_function_arguments_and_return_types() {
        let source = "fn add(a: int, b: int) -> int {\n return a + b\n}\nfn main() -> int {\n return add(2, 3)\n}";
        assert!(check_source(source).is_ok());
        let wrong = "fn add(a: int) -> int {\n return \"bad\"\n}";
        assert!(check_source(wrong).is_err());
    }
    #[test] fn resolves_overloads_and_default_arguments() {
        let source = "fn greet(name: string, title: string = \"Guest\") -> string {\n return title + name\n}\nfn main() -> string {\n return greet(\"Javser\")\n}";
        assert!(check_source(source).is_ok());
    }
    #[test]
    fn checks_bitwise_operators_require_integer_operands() {
        assert!(check_source("let mask = 6 & 3").is_ok());
        assert!(check_source("let mask = 6 << 2").is_ok());
        assert!(check_source("let mask = true & false").is_err());
    }

    #[test] fn checks_assignments_and_compound_assignments() {
        assert!(check_source("let count: int = 1\ncount = 2").is_ok());
        assert!(check_source("let count: int = 1\ncount = \"two\"").is_err());
        assert!(check_source("let count: int = 1\ncount += \"two\"").is_err());
    }
    #[test] fn checks_nested_scopes_and_loop_control() {
        assert!(check_source("if true {\n let value = 1\n}\n").is_ok());
        assert!(check_source("break").is_err());
        assert!(check_source("loop {\n break\n}\n").is_ok());
    }
    #[test] fn checks_try_catch_bindings_and_finally_blocks() {
        let source = "try {\n throw \"bad\"\n} catch (err: RuntimeError) {\n let handled = true\n} finally {\n let done = true\n}";
        assert!(check_source(source).is_ok());
    }
    #[test] fn reports_duplicate_declarations_in_same_scope() {
        assert!(check_source("let x = 1\nlet x = 2").is_err());
        assert!(check_source("let x = 1\nif true {\n let x = 2\n}").is_ok());
    }
}
