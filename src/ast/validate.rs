use super::{Expression, ExpressionKind, Program, SourceSpan, Statement, StatementKind};
use std::collections::HashSet;

/// A structural problem found while validating an AST.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AstValidationError {
    pub code: &'static str,
    pub message: String,
    pub span: SourceSpan,
}

/// Validate structural rules that do not require type checking or name resolution.
pub fn validate_program(program: &Program) -> Result<(), Vec<AstValidationError>> {
    let mut errors = Vec::new();
    let mut function_signatures = HashSet::new();
    validate_statements(
        &program.statements,
        0,
        0,
        &mut function_signatures,
        &mut errors,
    );
    if errors.is_empty() { Ok(()) } else { Err(errors) }
}

fn validate_statements(
    statements: &[Statement],
    function_depth: usize,
    loop_depth: usize,
    signatures: &mut HashSet<String>,
    errors: &mut Vec<AstValidationError>,
) {
    for statement in statements {
        match &statement.kind {
            StatementKind::Let { name, initializer, .. } => {
                if name.trim().is_empty() { push(errors, "A001", "Variable name cannot be empty", statement.span); }
                validate_expression(initializer, errors);
            }
            StatementKind::Assignment { name, value, .. } => {
                if name.trim().is_empty() { push(errors, "A001", "Assignment target cannot be empty", statement.span); }
                validate_expression(value, errors);
            }
            StatementKind::Expression(expr) | StatementKind::Throw(expr) => validate_expression(expr, errors),
            StatementKind::Block(body) => validate_statements(body, function_depth, loop_depth, signatures, errors),
            StatementKind::If { branches, else_branch } => {
                if branches.is_empty() { push(errors, "A002", "If statement must contain at least one branch", statement.span); }
                for branch in branches {
                    validate_expression(&branch.condition, errors);
                    validate_statements(&branch.body, function_depth, loop_depth, signatures, errors);
                }
                if let Some(body) = else_branch {
                    validate_statements(body, function_depth, loop_depth, signatures, errors);
                }
            }
            StatementKind::For { variable, start, end, step, body } => {
                if variable.trim().is_empty() { push(errors, "A001", "Loop variable cannot be empty", statement.span); }
                validate_expression(start, errors);
                validate_expression(end, errors);
                if let Some(step) = step { validate_expression(step, errors); }
                validate_statements(body, function_depth, loop_depth + 1, signatures, errors);
            }
            StatementKind::While { condition, body } => {
                validate_expression(condition, errors);
                validate_statements(body, function_depth, loop_depth + 1, signatures, errors);
            }
            StatementKind::Loop { body } => validate_statements(body, function_depth, loop_depth + 1, signatures, errors),
            StatementKind::Function { name, parameters, body, .. } | StatementKind::AsyncFunction { name, parameters, body, .. } => {
                if name.trim().is_empty() { push(errors, "A003", "Function name cannot be empty", statement.span); }
                let mut parameter_names = HashSet::new();
                let mut optional_seen = false;
                let mut signature = format!("{name}(");
                for parameter in parameters {
                    if parameter.name.trim().is_empty() {
                        push(errors, "A004", "Parameter name cannot be empty", parameter.span);
                    }
                    if !parameter_names.insert(parameter.name.clone()) {
                        push(errors, "A005", format!("Duplicate parameter '{}'", parameter.name), parameter.span);
                    }
                    if parameter.default_value.is_some() {
                        optional_seen = true;
                        validate_expression(parameter.default_value.as_ref().unwrap(), errors);
                    } else if optional_seen {
                        push(errors, "A006", "Required parameter cannot follow a parameter with a default value", parameter.span);
                    }
                    signature.push_str(&parameter.parameter_type.0);
                    signature.push(';');
                }
                signature.push(')');
                if !signatures.insert(signature) {
                    push(errors, "A007", format!("Duplicate function signature '{}'", name), statement.span);
                }
                validate_statements(body, function_depth + 1, 0, signatures, errors);
            }
            StatementKind::Return(value) => {
                if function_depth == 0 { push(errors, "A008", "Return statement is only valid inside a function", statement.span); }
                if let Some(value) = value { validate_expression(value, errors); }
            }
            StatementKind::Break | StatementKind::Continue => {
                if loop_depth == 0 {
                    let keyword = if matches!(&statement.kind, StatementKind::Break) { "Break" } else { "Continue" };
                    push(errors, "A009", format!("{keyword} statement is only valid inside a loop"), statement.span);
                }
            }
            StatementKind::Try { body, catches, finally_body } => {
                validate_statements(body, function_depth, loop_depth, signatures, errors);
                let mut catch_names = HashSet::new();
                for clause in catches {
                    if let Some(name) = &clause.error_name {
                        if !catch_names.insert(name) {
                            push(errors, "A010", format!("Duplicate catch binding '{name}'"), clause.span);
                        }
                    }
                    validate_statements(&clause.body, function_depth, loop_depth, signatures, errors);
                }
                if let Some(body) = finally_body {
                    validate_statements(body, function_depth, loop_depth, signatures, errors);
                }
                if catches.is_empty() && finally_body.is_none() {
                    push(errors, "A011", "Try statement requires at least one catch or finally block", statement.span);
                }
            }
        }
    }
}

fn validate_expression(expression: &Expression, errors: &mut Vec<AstValidationError>) {
    match &expression.kind {
        ExpressionKind::Unary { operand, .. } | ExpressionKind::Group(operand) | ExpressionKind::Await(operand) => validate_expression(operand, errors),
        ExpressionKind::Binary { left, right, .. } => {
            validate_expression(left, errors);
            validate_expression(right, errors);
        }
        ExpressionKind::Call { callee, arguments } => {
            validate_expression(callee, errors);
            for argument in arguments { validate_expression(argument, errors); }
        }
        ExpressionKind::Literal(_) | ExpressionKind::Identifier(_) => {}
    }
}

fn push(errors: &mut Vec<AstValidationError>, code: &'static str, message: impl Into<String>, span: SourceSpan) {
    errors.push(AstValidationError { code, message: message.into(), span });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{Expression, ExpressionKind, Literal, Parameter, TypeName};

    fn span() -> SourceSpan { SourceSpan::point(1, 1) }
    fn int() -> Expression { Expression::new(ExpressionKind::Literal(Literal::Int(1)), span()) }
    fn stmt(kind: StatementKind) -> Statement { Statement::new(kind, span()) }

    #[test]
    fn accepts_valid_function_and_loop_control() {
        let function = stmt(StatementKind::Function {
            name: "main".into(), parameters: vec![], return_type: None,
            body: vec![stmt(StatementKind::Loop { body: vec![stmt(StatementKind::Break)] })],
        });
        assert!(validate_program(&Program::new(vec![function])).is_ok());
    }

    #[test]
    fn rejects_return_outside_function_and_break_outside_loop() {
        let program = Program::new(vec![stmt(StatementKind::Return(None)), stmt(StatementKind::Break)]);
        let errors = validate_program(&program).unwrap_err();
        assert_eq!(errors.len(), 2);
        assert_eq!(errors[0].code, "A008");
        assert_eq!(errors[1].code, "A009");
    }

    #[test]
    fn rejects_duplicate_parameters_and_required_after_default() {
        let parameter = |name: &str, default_value| Parameter {
            name: name.into(), parameter_type: TypeName("int".into()), default_value, span: span(),
        };
        let function = stmt(StatementKind::Function {
            name: "f".into(),
            parameters: vec![parameter("x", Some(int())), parameter("x", None)],
            return_type: None, body: vec![],
        });
        let errors = validate_program(&Program::new(vec![function])).unwrap_err();
        assert!(errors.iter().any(|error| error.code == "A005"));
        assert!(errors.iter().any(|error| error.code == "A006"));
    }

    #[test]
    fn rejects_duplicate_function_signatures() {
        let make = || stmt(StatementKind::Function { name: "run".into(), parameters: vec![], return_type: None, body: vec![] });
        let errors = validate_program(&Program::new(vec![make(), make()])).unwrap_err();
        assert!(errors.iter().any(|error| error.code == "A007"));
    }
}
