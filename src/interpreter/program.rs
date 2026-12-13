//! Complete direct AST interpreter execution engine.
use std::collections::HashMap;
use std::sync::{atomic::{AtomicU64, Ordering}, mpsc::{self, Receiver}, Mutex, OnceLock};


use crate::ast::{
    validate_program, AssignmentOperator, BinaryOperator, CatchClause, Expression,
    ExpressionKind, IfBranch, Parameter, Program, Statement, StatementKind, TypeName,
};
use crate::data_structures::JavserValue;
use crate::error_handling::{ErrorKind, JavserError, JavserResult, SourceLocation};
use crate::parser::parse_blocks;
use crate::runtime::{to_display_string, RuntimeContext, RuntimeValue};

use super::expressions::evaluate_expression_with;

const MAX_CALL_DEPTH: usize = 256;
static NEXT_ASYNC_TASK_ID: AtomicU64 = AtomicU64::new(1);
static ASYNC_TASKS: OnceLock<Mutex<HashMap<u64, Receiver<JavserResult<RuntimeValue>>>>> = OnceLock::new();
static LANGUAGE_ASYNC_RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

fn language_async_runtime() -> &'static tokio::runtime::Runtime {
    LANGUAGE_ASYNC_RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .max_blocking_threads(256)
            .thread_name("javser-async")
            .enable_all()
            .build()
            .expect("Javser async runtime could not be initialized")
    })
}

fn async_tasks() -> &'static Mutex<HashMap<u64, Receiver<JavserResult<RuntimeValue>>>> {
    ASYNC_TASKS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn await_task(task_id: u64) -> JavserResult<RuntimeValue> {
    let receiver = async_tasks().lock()
        .map_err(|_| JavserError::runtime("Async task registry is unavailable"))?
        .remove(&task_id)
        .ok_or_else(|| JavserError::runtime(format!("Unknown or already awaited async task {task_id}")))?;
    receiver.recv().map_err(|_| JavserError::runtime("Async task terminated without returning a result"))?
}

#[derive(Debug, Clone, PartialEq)]
struct FunctionDefinition {
    name: String,
    parameters: Vec<Parameter>,
    return_type: Option<TypeName>,
    body: Vec<Statement>,
    is_async: bool,
}

#[derive(Debug, Clone, PartialEq)]
enum Flow {
    Normal,
    Return(RuntimeValue),
    Break,
    Continue,
}

/// Direct AST interpreter. It executes parser-produced nodes without formatting
/// source code or routing through the legacy source runtime.
#[derive(Debug, Clone, PartialEq)]
pub struct AstInterpreter {
    context: RuntimeContext,
    step_limit: u64,
    executed_steps: u64,
    functions: HashMap<String, Vec<FunctionDefinition>>,
    call_stack: Vec<String>,
    debugger: Option<crate::debugger::Debugger>,
}

impl AstInterpreter {
    pub fn new() -> Self {
        Self::with_context(RuntimeContext::new(), super::DEFAULT_STEP_LIMIT)
    }

    pub fn with_context(context: RuntimeContext, step_limit: u64) -> Self {
        Self {
            context,
            step_limit: step_limit.max(1),
            executed_steps: 0,
            functions: HashMap::new(),
            call_stack: Vec::new(),
            debugger: None,
        }
    }

    pub fn context(&self) -> &RuntimeContext { &self.context }
    pub fn context_mut(&mut self) -> &mut RuntimeContext { &mut self.context }
    pub fn step_limit(&self) -> u64 { self.step_limit }
    pub fn executed_steps(&self) -> u64 { self.executed_steps }

    /// Attach an interactive debugger. Statements pause before execution.
    pub fn set_debugger(&mut self, debugger: crate::debugger::Debugger) {
        self.debugger = Some(debugger);
    }

    pub fn consume_step(&mut self) -> JavserResult<()> {
        if self.executed_steps >= self.step_limit {
            return Err(JavserError::runtime(format!(
                "Interpreter step limit ({}) exceeded", self.step_limit
            )));
        }
        self.executed_steps += 1;
        Ok(())
    }

    /// Execute an already parsed and structurally validated program.
    /// Top-level functions are registered before execution, allowing forward calls.
    /// If a zero-argument main() exists, it is invoked automatically.
    pub fn execute(&mut self, program: &Program) -> JavserResult<Option<RuntimeValue>> {
        validate_program(program).map_err(|errors| {
            let first = &errors[0];
            JavserError::syntax(format!(
                "{} ({} at {}:{})",
                first.message, first.code, first.span.start.line, first.span.start.column
            ))
        })?;

        crate::type_system::check_program(program).map_err(|errors| {
            let message = errors.iter().map(ToString::to_string).collect::<Vec<_>>().join("\\n");
            if errors.iter().all(|error| matches!(error.code, "T002" | "T006")) {
                JavserError::with_kind(ErrorKind::Name, message)
            } else {
                JavserError::type_error(message)
            }
        })?;

        self.functions.clear();
        for statement in &program.statements {
            let definition = match &statement.kind {
                StatementKind::Function { name, parameters, return_type, body } => Some((name, parameters, return_type, body, false)),
                StatementKind::AsyncFunction { name, parameters, return_type, body } => Some((name, parameters, return_type, body, true)),
                _ => None,
            };
            if let Some((name, parameters, return_type, body, is_async)) = definition {
                self.functions.entry(name.clone()).or_default().push(FunctionDefinition {
                    name: name.clone(),
                    parameters: parameters.clone(),
                    return_type: return_type.clone(),
                    body: body.clone(),
                    is_async,
                });
            }
        }

        let statements: Vec<Statement> = program.statements.iter()
            .filter(|statement| !matches!(statement.kind, StatementKind::Function { .. } | StatementKind::AsyncFunction { .. }))
            .cloned()
            .collect();
        match self.execute_statements(&statements)? {
            Flow::Normal => {
                if let Some(main) = self.functions.get("main").and_then(|items| items.iter().find(|function| {
                    function.parameters.iter().all(|parameter| parameter.default_value.is_some())
                })).cloned() {
                    let result = self.call_function("main", Vec::new())?;
                    if main.is_async {
                        let JavserValue::Int(task_id) = result else {
                            return Err(JavserError::runtime("Async main did not produce a task handle"));
                        };
                        await_task(task_id as u64).map(Some)
                    } else {
                        Ok(Some(result))
                    }
                } else {
                    Ok(None)
                }
            }
            Flow::Return(_) => Err(JavserError::runtime("Return escaped the top-level program")),
            Flow::Break | Flow::Continue => Err(JavserError::runtime("Loop control escaped the top-level program")),
        }
    }

    /// Resolve imports relative to the current working directory, then execute source text.
    pub fn execute_source(&mut self, source: &str) -> JavserResult<Option<RuntimeValue>> {
        let base_dir = std::env::current_dir().map_err(|error| {
            JavserError::with_kind(ErrorKind::Io, format!("Cannot determine current directory: {error}"))
        })?;
        let expanded = crate::modules::resolve_source(source, base_dir).map_err(|error| {
            JavserError::with_kind(ErrorKind::Import, error.to_string())
        })?;
        self.execute_resolved_source(&expanded)
    }

    /// Load a source file, resolve its relative imports, and execute the combined program.
    pub fn execute_file(&mut self, path: impl AsRef<std::path::Path>) -> JavserResult<Option<RuntimeValue>> {
        let expanded = crate::modules::resolve_file(path).map_err(|error| {
            JavserError::with_kind(ErrorKind::Import, error.to_string())
        })?;
        self.execute_resolved_source(&expanded)
    }

    fn execute_resolved_source(&mut self, source: &str) -> JavserResult<Option<RuntimeValue>> {
        let program = parse_blocks(source).map_err(|errors| {
            let first = &errors[0];
            JavserError::syntax(format!(
                "{} at {}:{}",
                first.message, first.span.start.line, first.span.start.column
            ))
        })?;
        self.execute(&program)
    }

    pub fn evaluate(&mut self, expression: &Expression) -> JavserResult<RuntimeValue> {
        self.consume_step()?;
        match &expression.kind {
            ExpressionKind::Literal(_) | ExpressionKind::Identifier(_) => {
                super::expressions::evaluate_expression(expression, &self.context)
            }
            ExpressionKind::Group(inner) => self.evaluate(inner),
            ExpressionKind::Await(inner) => {
                let handle = self.evaluate(inner)?;
                let JavserValue::Int(task_id) = handle else {
                    return Err(JavserError::type_error(format!("await expects an async task handle, found {}", handle.type_name())));
                };
                if task_id <= 0 { return Err(JavserError::runtime("Invalid async task handle")); }
                await_task(task_id as u64)
            },
            ExpressionKind::Call { callee, arguments } => {
                let ExpressionKind::Identifier(name) = &callee.kind else {
                    return Err(JavserError::runtime("Only named functions can be called"));
                };
                let mut values = Vec::with_capacity(arguments.len());
                for argument in arguments {
                    values.push(self.evaluate(argument)?);
                }
                self.call_function(name, values)
            }
            ExpressionKind::Unary { operator, operand } => {
                let value = self.evaluate(operand)?;
                let literal = Expression::new(
                    ExpressionKind::Literal(to_literal(&value)?),
                    operand.span,
                );
                let resolved = Expression::new(ExpressionKind::Unary {
                    operator: *operator,
                    operand: Box::new(literal),
                }, expression.span);
                super::expressions::evaluate_expression(&resolved, &self.context)
            }
            ExpressionKind::Binary { left, operator, right } => {
                let left_value = self.evaluate(left)?;
                // Preserve short-circuit behavior and observe side effects from
                // a function call before evaluating the right-hand expression.
                match (operator, &left_value) {
                    (BinaryOperator::And, JavserValue::Bool(false)) => return Ok(JavserValue::Bool(false)),
                    (BinaryOperator::Or, JavserValue::Bool(true)) => return Ok(JavserValue::Bool(true)),
                    (BinaryOperator::And | BinaryOperator::Or, JavserValue::Bool(_)) => {}
                    (BinaryOperator::And | BinaryOperator::Or, other) => {
                        return Err(JavserError::type_error(format!(
                            "Logical operator expects bool on the left, found {}", other.type_name()
                        )));
                    }
                    _ => {}
                }
                let right_value = self.evaluate(right)?;
                let left_literal = Expression::new(
                    ExpressionKind::Literal(to_literal(&left_value)?), left.span
                );
                let right_literal = Expression::new(
                    ExpressionKind::Literal(to_literal(&right_value)?), right.span
                );
                let resolved = Expression::new(ExpressionKind::Binary {
                    left: Box::new(left_literal),
                    operator: *operator,
                    right: Box::new(right_literal),
                }, expression.span);
                super::expressions::evaluate_expression(&resolved, &self.context)
            }
        }
    }

    fn execute_statements(&mut self, statements: &[Statement]) -> JavserResult<Flow> {
        for statement in statements {
            if let Some(debugger) = &self.debugger {
                let mut variables = Vec::new();
                for name in self.context.visible_variable_names() {
                    if let Ok(value) = self.context.get_variable(&name) {
                        variables.push((name, to_display_string(value).unwrap_or_else(|_| format!("{:?}", value))));
                    }
                }
                debugger.before_statement(crate::debugger::DebugEvent {
                    line: statement.span.start.line,
                    column: statement.span.start.column,
                    variables,
                    call_stack: self.call_stack.clone(),
                }).map_err(|error| self.at_statement(error, statement))?;
            }
            self.consume_step().map_err(|error| self.at_statement(error, statement))?;
            let flow = self.execute_statement(statement)
                .map_err(|error| self.at_statement(error, statement))?;
            if flow != Flow::Normal { return Ok(flow); }
        }
        Ok(Flow::Normal)
    }

    fn execute_statement(&mut self, statement: &Statement) -> JavserResult<Flow> {
        match &statement.kind {
            StatementKind::Let { name, declared_type, initializer } => {
                let value = self.evaluate(initializer)?;
                if let Some(expected) = declared_type {
                    self.ensure_type(&value, &expected.0)?;
                }
                self.context.define_variable(name.clone(), value)?;
                Ok(Flow::Normal)
            }
            StatementKind::Assignment { name, operator, value } => {
                let right = self.evaluate(value)?;
                let assigned = match operator {
                    AssignmentOperator::Assign => right,
                    compound => {
                        let current = self.context.get_variable(name)?.clone();
                        let binary = match compound {
                            AssignmentOperator::Add => BinaryOperator::Add,
                            AssignmentOperator::Subtract => BinaryOperator::Subtract,
                            AssignmentOperator::Multiply => BinaryOperator::Multiply,
                            AssignmentOperator::Divide => BinaryOperator::Divide,
                            AssignmentOperator::Remainder => BinaryOperator::Remainder,
                            AssignmentOperator::Assign => unreachable!(),
                        };
                        let left = Expression::new(
                            ExpressionKind::Literal(to_literal(&current)?),
                            statement.span,
                        );
                        let combined = Expression::new(ExpressionKind::Binary {
                            left: Box::new(left),
                            operator: binary,
                            right: Box::new(Expression::new(
                                ExpressionKind::Literal(to_literal(&right)?),
                                value.span,
                            )),
                        }, statement.span);
                        self.evaluate(&combined)?
                    }
                };
                self.context.assign_variable(name, assigned)?;
                Ok(Flow::Normal)
            }
            StatementKind::Expression(expression) => {
                let _ = self.evaluate(expression)?;
                Ok(Flow::Normal)
            }
            StatementKind::Block(body) => self.execute_scoped(body),
            StatementKind::If { branches, else_branch } => {
                for branch in branches {
                    if self.evaluate_condition(&branch.condition)? {
                        return self.execute_scoped(&branch.body);
                    }
                }
                if let Some(body) = else_branch { self.execute_scoped(body) } else { Ok(Flow::Normal) }
            }
            StatementKind::For { variable, start, end, step, body } => {
                let start = expect_int(self.evaluate(start)?, "for-loop start")?;
                let end = expect_int(self.evaluate(end)?, "for-loop end")?;
                let step = match step {
                    Some(expression) => expect_int(self.evaluate(expression)?, "for-loop step")?,
                    None => 1,
                };
                if step == 0 { return Err(JavserError::runtime("For-loop step cannot be zero")); }
                self.context.push_scope();
                let result = (|| {
                    self.context.define_variable(variable.clone(), JavserValue::Int(start))?;
                    let mut current = start;
                    let mut last = Flow::Normal;
                    while if step > 0 { current <= end } else { current >= end } {
                        self.consume_step()?;
                        self.context.assign_variable(variable, JavserValue::Int(current))?;
                        match self.execute_scoped(body)? {
                            Flow::Normal | Flow::Continue => {}
                            Flow::Break => break,
                            returned @ Flow::Return(_) => { last = returned; break; }
                        }
                        match current.checked_add(step) {
                            Some(next) => current = next,
                            None => break,
                        }
                    }
                    Ok(last)
                })();
                let pop = self.context.pop_scope();
                match (result, pop) {
                    (Err(error), _) => Err(error),
                    (Ok(_), Err(error)) => Err(error),
                    (Ok(flow), Ok(())) => Ok(flow),
                }
            }
            StatementKind::While { condition, body } => {
                loop {
                    self.consume_step()?;
                    if !self.evaluate_condition(condition)? { break; }
                    match self.execute_scoped(body)? {
                        Flow::Normal | Flow::Continue => {}
                        Flow::Break => break,
                        returned @ Flow::Return(_) => return Ok(returned),
                    }
                }
                Ok(Flow::Normal)
            }
            StatementKind::Loop { body } => {
                loop {
                    self.consume_step()?;
                    match self.execute_scoped(body)? {
                        Flow::Normal | Flow::Continue => {}
                        Flow::Break => break,
                        returned @ Flow::Return(_) => return Ok(returned),
                    }
                }
                Ok(Flow::Normal)
            }
            StatementKind::Function { .. } | StatementKind::AsyncFunction { .. } => Ok(Flow::Normal),
            StatementKind::Return(value) => {
                let value = match value { Some(expression) => self.evaluate(expression)?, None => JavserValue::Null };
                Ok(Flow::Return(value))
            }
            StatementKind::Break => Ok(Flow::Break),
            StatementKind::Continue => Ok(Flow::Continue),
            StatementKind::Throw(expression) => {
                let value = self.evaluate(expression)?;
                Err(JavserError::runtime(to_display_string(&value)?))
            }
            StatementKind::Try { body, catches, finally_body } => {
                self.execute_try(body, catches, finally_body.as_deref())
            }
        }
    }

    fn execute_scoped(&mut self, statements: &[Statement]) -> JavserResult<Flow> {
        self.context.push_scope();
        let result = self.execute_statements(statements);
        let pop_result = self.context.pop_scope();
        match (result, pop_result) {
            (Err(error), _) => Err(error),
            (Ok(_), Err(error)) => Err(error),
            (Ok(flow), Ok(())) => Ok(flow),
        }
    }

    fn execute_try(
        &mut self,
        body: &[Statement],
        catches: &[CatchClause],
        finally_body: Option<&[Statement]>,
    ) -> JavserResult<Flow> {
        let mut outcome = match self.execute_scoped(body) {
            Ok(flow) => Ok(flow),
            Err(error) => {
                if let Some(clause) = catches.iter().find(|clause| catch_matches(clause, &error)) {
                    self.context.push_scope();
                    let caught = (|| {
                        if let Some(name) = &clause.error_name {
                            self.context.define_variable(name.clone(), JavserValue::String(error.to_string()))?;
                        }
                        self.execute_statements(&clause.body)
                    })();
                    let pop = self.context.pop_scope();
                    match (caught, pop) {
                        (Err(error), _) => Err(error),
                        (Ok(_), Err(error)) => Err(error),
                        (Ok(flow), Ok(())) => Ok(flow),
                    }
                } else { Err(error) }
            }
        };

        if let Some(finally_body) = finally_body {
            match self.execute_scoped(finally_body) {
                Ok(Flow::Normal) => {}
                Ok(flow) => outcome = Ok(flow),
                Err(error) => outcome = Err(error),
            }
        }
        outcome
    }

    fn evaluate_condition(&mut self, expression: &Expression) -> JavserResult<bool> {
        match self.evaluate(expression)? {
            JavserValue::Bool(value) => Ok(value),
            other => Err(JavserError::type_error(format!(
                "Condition must evaluate to bool, found {}", other.type_name()
            ))),
        }
    }

    fn call_function(&mut self, name: &str, arguments: Vec<RuntimeValue>) -> JavserResult<RuntimeValue> {
        self.consume_step()?;
        if self.call_stack.len() >= MAX_CALL_DEPTH {
            return Err(JavserError::runtime(format!("Maximum function call depth ({MAX_CALL_DEPTH}) exceeded")));
        }
        if crate::builtins::is_builtin(name) {
            return crate::builtins::call(name, arguments);
        }
        let candidates = self.functions.get(name).cloned().ok_or_else(|| {
            JavserError::with_kind(ErrorKind::Name, format!("Undefined function '{}'", name))
        })?;
        let arity_matches: Vec<FunctionDefinition> = candidates.into_iter().filter(|function| {
            let required = function.parameters.iter().filter(|p| p.default_value.is_none()).count();
            arguments.len() >= required && arguments.len() <= function.parameters.len()
        }).collect();
        if arity_matches.is_empty() {
            return Err(JavserError::runtime(format!(
                "No overload of '{}' accepts {} argument(s)", name, arguments.len()
            )));
        }
        let definition = arity_matches.iter().find(|function| {
            function.parameters.iter().zip(arguments.iter())
                .all(|(parameter, value)| value_matches_type(value, &parameter.parameter_type.0))
        }).cloned().unwrap_or_else(|| arity_matches[0].clone());

        if definition.is_async {
            let task_id = NEXT_ASYNC_TASK_ID.fetch_add(1, Ordering::Relaxed);
            if task_id > i64::MAX as u64 {
                return Err(JavserError::runtime("Async task handle limit exceeded"));
            }
            let (sender, receiver) = mpsc::channel();
            async_tasks().lock()
                .map_err(|_| JavserError::runtime("Async task registry is unavailable"))?
                .insert(task_id, receiver);
            let mut task_interpreter = self.clone();
            let task_name = name.to_owned();
            language_async_runtime().spawn_blocking(move || {
                let result = task_interpreter.call_function_body(&task_name, definition, arguments);
                let _ = sender.send(result);
            });
            Ok(JavserValue::Int(task_id as i64))
        } else {
            self.call_function_body(name, definition, arguments)
        }
    }

    fn call_function_body(
        &mut self,
        name: &str,
        definition: FunctionDefinition,
        arguments: Vec<RuntimeValue>,
    ) -> JavserResult<RuntimeValue> {
        self.call_stack.push(name.to_owned());
        self.context.push_scope();
        let result = (|| {
            for (index, parameter) in definition.parameters.iter().enumerate() {
                let value = if let Some(value) = arguments.get(index) {
                    value.clone()
                } else if let Some(default) = &parameter.default_value {
                    self.evaluate(default)?
                } else {
                    return Err(JavserError::runtime(format!("Missing argument '{}'", parameter.name)));
                };
                self.ensure_type(&value, &parameter.parameter_type.0)?;
                self.context.define_variable(parameter.name.clone(), value)?;
            }

            let flow = self.execute_statements(&definition.body)?;
            let returned = match flow {
                Flow::Return(value) => value,
                Flow::Normal => JavserValue::Null,
                Flow::Break | Flow::Continue => return Err(JavserError::runtime("Loop control escaped a function body")),
            };
            if let Some(return_type) = &definition.return_type {
                self.ensure_type(&returned, &return_type.0).map_err(|error| {
                    error.with_note(format!("while returning from function '{}'", definition.name))
                })?;
            }
            Ok(returned)
        })();
        let pop = self.context.pop_scope();
        self.call_stack.pop();
        match (result, pop) {
            (Err(error), _) => Err(error),
            (Ok(_), Err(error)) => Err(error),
            (Ok(value), Ok(())) => Ok(value),
        }
    }

    fn ensure_type(&self, value: &RuntimeValue, expected: &str) -> JavserResult<()> {
        let valid = match expected {
            "string" => matches!(value, JavserValue::String(_)),
            "int" => matches!(value, JavserValue::Int(_)),
            "float" => matches!(value, JavserValue::Float(_) | JavserValue::Int(_)),
            "bool" => matches!(value, JavserValue::Bool(_)),
            "null" => matches!(value, JavserValue::Null),
            "array" => matches!(value, JavserValue::Array(_)),
            "list" => matches!(value, JavserValue::List(_)),
            "object" => matches!(value, JavserValue::Object(_)),
            "map" => matches!(value, JavserValue::Map(_)),
            task if task.starts_with("Task<") && task.ends_with(">") => matches!(value, JavserValue::Int(id) if *id > 0),
            _ => return Err(JavserError::type_error(format!("Unknown runtime type '{}'", expected))),
        };
        if valid { Ok(()) } else {
            Err(JavserError::type_error(format!(
                "Type mismatch: expected {}, found {}", expected, value.type_name()
            )))
        }
    }

    fn at_statement(&self, error: JavserError, statement: &Statement) -> JavserError {
        if error.location().is_some() || statement.span.start.line == 0 || statement.span.start.column == 0 {
            error
        } else {
            error.at(SourceLocation::new(statement.span.start.line, statement.span.start.column))
        }
    }
}

impl Default for AstInterpreter {
    fn default() -> Self { Self::new() }
}

/// Execute parsed AST nodes with a fresh interpreter and return its final context.
pub fn execute_ast(
    program: &Program,
    context: RuntimeContext,
    step_limit: u64,
) -> JavserResult<(AstInterpreter, Option<RuntimeValue>)> {
    let mut interpreter = AstInterpreter::with_context(context, step_limit);
    let result = interpreter.execute(program)?;
    Ok((interpreter, result))
}

/// Parse and execute a complete source file with the direct AST interpreter.
pub fn execute_ast_source(
    source: &str,
    context: RuntimeContext,
    step_limit: u64,
) -> JavserResult<(AstInterpreter, Option<RuntimeValue>)> {
    let mut interpreter = AstInterpreter::with_context(context, step_limit);
    let result = interpreter.execute_source(source)?;
    Ok((interpreter, result))
}

fn value_matches_type(value: &RuntimeValue, expected: &str) -> bool {
    match expected {
        "string" => matches!(value, JavserValue::String(_)),
        "int" => matches!(value, JavserValue::Int(_)),
        "float" => matches!(value, JavserValue::Float(_) | JavserValue::Int(_)),
        "bool" => matches!(value, JavserValue::Bool(_)),
        "null" => matches!(value, JavserValue::Null),
        "array" => matches!(value, JavserValue::Array(_)),
        "list" => matches!(value, JavserValue::List(_)),
        "object" => matches!(value, JavserValue::Object(_)),
        "map" => matches!(value, JavserValue::Map(_)),
        task if task.starts_with("Task<") && task.ends_with(">") => matches!(value, JavserValue::Int(id) if *id > 0),
        _ => false,
    }
}

fn catch_matches(clause: &CatchClause, error: &JavserError) -> bool {
    match &clause.error_type {
        None => true,
        Some(expected) => {
            expected.0 == "Error"
                || expected.0 == error.kind().label()
                || expected.0 == error.code()
        }
    }
}

fn to_literal(value: &RuntimeValue) -> JavserResult<crate::ast::Literal> {
    use crate::ast::Literal;
    match value {
        JavserValue::String(value) => Ok(Literal::String(value.clone())),
        JavserValue::Int(value) => Ok(Literal::Int(*value)),
        JavserValue::Float(value) => Ok(Literal::Float(*value)),
        JavserValue::Bool(value) => Ok(Literal::Bool(*value)),
        JavserValue::Null => Ok(Literal::Null),
        _ => Err(JavserError::type_error("Compound assignment is not supported for collection values")),
    }
}

fn expect_int(value: RuntimeValue, description: &str) -> JavserResult<i64> {
    match value {
        JavserValue::Int(value) => Ok(value),
        other => Err(JavserError::type_error(format!(
            "{} must be int, found {}", description, other.type_name()
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(source: &str) -> AstInterpreter {
        let mut interpreter = AstInterpreter::new();
        interpreter.execute_source(source).unwrap();
        interpreter
    }

    #[test]
    fn executes_imported_module_functions_from_a_source_file() {
        use std::fs;
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let directory = std::env::temp_dir().join(format!(
            "javser-interpreter-import-{}-{}",
            std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("math.jvs"),
            "export fn add(a: int, b: int) -> int {\n return a + b\n}\n"
        ).unwrap();
        fs::write(directory.join("main.jvs"),
            "import \"math.jvs\"\nfn main() -> int {\n return add(20, 22)\n}\n"
        ).unwrap();

        let mut interpreter = AstInterpreter::new();
        let result = interpreter.execute_file(directory.join("main.jvs")).unwrap();
        assert_eq!(result, Some(JavserValue::Int(42)));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn executes_standard_library_imports_and_namespaced_calls() {
        let mut interpreter = AstInterpreter::new();
        let result = interpreter.execute_source(r#"import string
import math
import crypto
fn main() -> string {
 let upper: string = string.upper("javser")
 let root: float = math.sqrt(81)
 let digest: string = crypto.sha256("abc")
 return upper + "-" + to_string(root) + "-" + substring(digest, 0, 8)
}"#).unwrap();
        assert_eq!(result, Some(JavserValue::String("JAVSER-9-ba7816bf".into())));
    }

    #[test]
    fn executes_json_and_datetime_standard_library_calls() {
        let mut interpreter = AstInterpreter::new();
        let result = interpreter.execute_source(r#"import json
import datetime
fn main() -> bool {
 let encoded: string = json.stringify(42)
 return json.is_valid(encoded) and len(datetime.now()) > 10
}"#).unwrap();
        assert_eq!(result, Some(JavserValue::Bool(true)));
    }

    #[test]
    fn executes_variables_and_compound_assignments_directly_from_ast() {
        let interpreter = run("let count: int = 2\ncount += 3\ncount *= 4");
        assert_eq!(interpreter.context().get_variable("count").unwrap(), &JavserValue::Int(20));
    }

    #[test]
    fn executes_if_else_and_nested_scopes() {
        let interpreter = run("let age: int = 20\nif age >= 18 {\n let label: string = \"adult\"\n} else {\n let label: string = \"minor\"\n}");
        assert_eq!(interpreter.context().get_variable("age").unwrap(), &JavserValue::Int(20));
        assert!(interpreter.context().get_variable("label").is_err());
    }

    #[test]
    fn executes_for_while_and_loop_control() {
        let interpreter = run("let total: int = 0\nfor i from 1 to 5 {\n total += i\n}\nlet count: int = 0\nwhile count < 3 {\n count += 1\n}\nloop {\n break\n}");
        assert_eq!(interpreter.context().get_variable("total").unwrap(), &JavserValue::Int(15));
        assert_eq!(interpreter.context().get_variable("count").unwrap(), &JavserValue::Int(3));
    }

    #[test]
    fn executes_functions_and_nested_calls() {
        let interpreter = run("fn add(a: int, b: int) -> int {\n return a + b\n}\nfn twice(value: int) -> int {\n return add(value, value)\n}\nfn main() {\n let answer: int = twice(21)\n}");
        assert_eq!(interpreter.context().scope_depth(), 1);
    }

    #[test]
    fn selects_function_overloads_by_runtime_argument_types() {
        let mut interpreter = AstInterpreter::new();
        let result = interpreter.execute_source("fn choose(value: int) -> int {\n return 1\n}\nfn choose(value: string) -> int {\n return 2\n}\nfn main() -> int {\n return choose(\"hello\") + choose(7)\n}").unwrap();
        assert_eq!(result, Some(JavserValue::Int(3)));
    }

    #[test]
    fn function_side_effects_are_visible_to_later_expression_operands() {
        let mut interpreter = AstInterpreter::new();
        let result = interpreter.execute_source("let counter: int = 0\nfn increment() -> int {\n counter += 1\n return counter\n}\nfn main() -> int {\n return increment() + counter\n}").unwrap();
        assert_eq!(result, Some(JavserValue::Int(2)));
    }


    #[test]
    fn supports_default_arguments_and_recursion() {
        let interpreter = run("fn sum(n: int, acc: int = 0) -> int {\n if n <= 0 {\n return acc\n }\n return sum(n - 1, acc + n)\n}\nfn main() {\n let result: int = sum(5)\n}");
        assert_eq!(interpreter.context().scope_depth(), 1);
    }

    #[test]
    fn executes_try_catch_throw_and_finally() {
        let interpreter = run("let result: int = 0\ntry {\n throw \"failure\"\n} catch (err: RuntimeError) {\n result = 1\n} finally {\n result += 2\n}");
        assert_eq!(interpreter.context().get_variable("result").unwrap(), &JavserValue::Int(3));
    }

    #[test]
    fn executes_async_functions_and_awaits_concurrent_results() {
        let mut interpreter = AstInterpreter::new();
        let result = interpreter.execute_source(r#"async fn square(value: int) -> int {
    return value * value
}
fn main() -> int {
    let first = square(5)
    let second = square(6)
    return await first + await second
}"#).unwrap();
        assert_eq!(result, Some(JavserValue::Int(61)));
    }

    #[test]
    fn async_main_is_automatically_awaited() {
        let mut interpreter = AstInterpreter::new();
        let result = interpreter.execute_source(r#"async fn main() -> int {
    return 42
}"#).unwrap();
        assert_eq!(result, Some(JavserValue::Int(42)));
    }

    #[test]
    fn rejects_awaiting_a_non_task_value() {
        let mut interpreter = AstInterpreter::new();
        let error = interpreter.execute_source(r#"fn main() {
    let result = await 42
}"#).unwrap_err();
        assert_eq!(error.code(), "E002");
    }

    #[test]
    fn executes_return_values_from_main() {
        let mut interpreter = AstInterpreter::new();
        let result = interpreter.execute_source("fn main() -> int {\n return 42\n}").unwrap();
        assert_eq!(result, Some(JavserValue::Int(42)));
    }

    #[test]
    fn automatically_invokes_main_with_only_default_parameters() {
        let mut interpreter = AstInterpreter::new();
        let result = interpreter.execute_source("fn main(code: int = 7) -> int {\n return code\n}").unwrap();
        assert_eq!(result, Some(JavserValue::Int(7)));
    }


    #[test]
    fn enforces_step_limit_and_prevents_infinite_loops() {
        let mut interpreter = AstInterpreter::with_context(RuntimeContext::new(), 20);
        assert!(interpreter.execute_source("loop {\n continue\n}").unwrap_err().message().contains("step limit"));
    }

    #[test]
    fn reports_typed_errors_for_invalid_conditions_and_unknown_functions() {
        let mut interpreter = AstInterpreter::new();
        assert_eq!(interpreter.execute_source("if 1 {\n}\n").unwrap_err().code(), "E002");
        let mut interpreter = AstInterpreter::new();
        assert_eq!(interpreter.execute_source("fn main() {\n missing()\n}").unwrap_err().code(), "E004");
    }
}
