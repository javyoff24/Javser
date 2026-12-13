//! Direct evaluation of AST expressions for the Part 10 interpreter.
use crate::ast::{BinaryOperator, Expression, ExpressionKind, Literal, UnaryOperator};
use crate::data_structures::JavserValue;
use crate::error_handling::{JavserError, JavserResult, SourceLocation};
use crate::runtime::{RuntimeContext, RuntimeValue};

/// Evaluate one expression against the supplied lexical runtime context.
/// Function calls are intentionally deferred to Part 10.7.
pub fn evaluate_expression(
    expression: &Expression,
    context: &RuntimeContext,
) -> JavserResult<RuntimeValue> {
    let mut unavailable = |name: &str, _arguments: Vec<RuntimeValue>| {
        Err(JavserError::runtime(format!(
            "Function '{}' cannot be called by the standalone expression evaluator; use AstInterpreter",
            name
        )))
    };
    evaluate_expression_with(expression, context, &mut unavailable)
}

/// Evaluate an expression and delegate named function calls to the supplied handler.
pub fn evaluate_expression_with<F>(
    expression: &Expression,
    context: &RuntimeContext,
    call_handler: &mut F,
) -> JavserResult<RuntimeValue>
where
    F: FnMut(&str, Vec<RuntimeValue>) -> JavserResult<RuntimeValue>,
{
    evaluate_inner(expression, context, call_handler)
}

fn evaluate_inner<F>(
    expression: &Expression,
    context: &RuntimeContext,
    call_handler: &mut F,
) -> JavserResult<RuntimeValue>
where
    F: FnMut(&str, Vec<RuntimeValue>) -> JavserResult<RuntimeValue>,
{
    let result = match &expression.kind {
        ExpressionKind::Literal(literal) => Ok(match literal {
            Literal::String(value) => JavserValue::String(value.clone()),
            Literal::Int(value) => JavserValue::Int(*value),
            Literal::Float(value) => JavserValue::Float(*value),
            Literal::Bool(value) => JavserValue::Bool(*value),
            Literal::Null => JavserValue::Null,
        }),
        ExpressionKind::Identifier(name) => context.get_variable(name).cloned(),
        ExpressionKind::Group(inner) => evaluate_inner(inner, context, call_handler),
        ExpressionKind::Await(_) => Err(JavserError::runtime("await requires the full AstInterpreter; standalone expression evaluation cannot wait for async tasks")),
        ExpressionKind::Unary { operator, operand } => {
            let value = evaluate_inner(operand, context, call_handler)?;
            evaluate_unary(*operator, value)
        }
        ExpressionKind::Binary { left, operator, right } => {
            let left_value = evaluate_inner(left, context, call_handler)?;
            // Logical operators short-circuit: the right side is evaluated only
            // when its value is needed to determine the result.
            match operator {
                BinaryOperator::And => match expect_bool(left_value, "left operand of 'and'")? {
                    false => Ok(JavserValue::Bool(false)),
                    true => Ok(JavserValue::Bool(expect_bool(
                        evaluate_inner(right, context, call_handler)?, "right operand of 'and'"
                    )?)),
                },
                BinaryOperator::Or => match expect_bool(left_value, "left operand of 'or'")? {
                    true => Ok(JavserValue::Bool(true)),
                    false => Ok(JavserValue::Bool(expect_bool(
                        evaluate_inner(right, context, call_handler)?, "right operand of 'or'"
                    )?)),
                },
                _ => {
                    let right_value = evaluate_inner(right, context, call_handler)?;
                    evaluate_binary(left_value, *operator, right_value)
                }
            }
        }
        ExpressionKind::Call { callee, arguments } => {
            let ExpressionKind::Identifier(name) = &callee.kind else {
                return Err(JavserError::runtime("Only named functions can be called"));
            };
            let mut values = Vec::with_capacity(arguments.len());
            for argument in arguments {
                values.push(evaluate_inner(argument, context, call_handler)?);
            }
            call_handler(name, values)
        },
    };
    result.map_err(|error| attach_location(error, expression))
}

fn evaluate_unary(operator: UnaryOperator, value: RuntimeValue) -> JavserResult<RuntimeValue> {
    match (operator, value) {
        (UnaryOperator::Not, JavserValue::Bool(value)) => Ok(JavserValue::Bool(!value)),
        (UnaryOperator::Not, value) => Err(type_error(format!(
            "Operator 'not' expects bool, found {}", value.type_name()
        ))),
        (UnaryOperator::Negate, JavserValue::Int(value)) => value
            .checked_neg()
            .map(JavserValue::Int)
            .ok_or_else(|| JavserError::runtime("Integer overflow in unary negation")),
        (UnaryOperator::Negate, JavserValue::Float(value)) => Ok(JavserValue::Float(-value)),
        (UnaryOperator::Negate, value) => Err(type_error(format!(
            "Unary '-' expects a number, found {}", value.type_name()
        ))),
    }
}

fn evaluate_binary(left: RuntimeValue, operator: BinaryOperator, right: RuntimeValue) -> JavserResult<RuntimeValue> {
    use BinaryOperator::*;
    match operator {
        Equal => Ok(JavserValue::Bool(left == right)),
        NotEqual => Ok(JavserValue::Bool(left != right)),
        Add if matches!((&left, &right), (JavserValue::String(_), JavserValue::String(_))) => {
            if let (JavserValue::String(a), JavserValue::String(b)) = (left, right) {
                Ok(JavserValue::String(a + &b))
            } else { unreachable!() }
        }
        Greater | Less | GreaterEqual | LessEqual => compare_values(left, operator, right),
        BitAnd | BitOr | BitXor | ShiftLeft | ShiftRight => bitwise(left, operator, right),
        Add | Subtract | Multiply | Divide | Remainder => arithmetic(left, operator, right),
        And | Or => unreachable!("logical operators are handled with short-circuit evaluation"),
    }
}

fn bitwise(left: RuntimeValue, operator: BinaryOperator, right: RuntimeValue) -> JavserResult<RuntimeValue> {
    let (JavserValue::Int(a), JavserValue::Int(b)) = (left, right) else {
        return Err(type_error("Bitwise operators require int operands"));
    };
    let value = match operator {
        BinaryOperator::BitAnd => a & b,
        BinaryOperator::BitOr => a | b,
        BinaryOperator::BitXor => a ^ b,
        BinaryOperator::ShiftLeft => a.checked_shl(u32::try_from(b).unwrap_or(u32::MAX))
            .ok_or_else(|| JavserError::runtime("Invalid shift amount or integer overflow"))?,
        BinaryOperator::ShiftRight => a.checked_shr(u32::try_from(b).unwrap_or(u32::MAX))
            .ok_or_else(|| JavserError::runtime("Invalid shift amount"))?,
        _ => unreachable!(),
    };
    Ok(JavserValue::Int(value))
}

fn arithmetic(left: RuntimeValue, operator: BinaryOperator, right: RuntimeValue) -> JavserResult<RuntimeValue> {
    use BinaryOperator::*;
    let (a, b, both_int) = numeric_pair(&left, &right)?;
    if both_int {
        let (JavserValue::Int(a), JavserValue::Int(b)) = (left, right) else { unreachable!() };
        let value = match operator {
            Add => a.checked_add(b),
            Subtract => a.checked_sub(b),
            Multiply => a.checked_mul(b),
            Divide => {
                if b == 0 { return Err(JavserError::runtime("Division by zero")); }
                a.checked_div(b)
            }
            Remainder => {
                if b == 0 { return Err(JavserError::runtime("Remainder by zero")); }
                a.checked_rem(b)
            }
            _ => unreachable!(),
        };
        value.map(JavserValue::Int).ok_or_else(|| JavserError::runtime("Integer overflow during arithmetic operation"))
    } else {
        if matches!(operator, Divide | Remainder) && b == 0.0 {
            return Err(JavserError::runtime(if operator == Divide { "Division by zero" } else { "Remainder by zero" }));
        }
        let value = match operator {
            Add => a + b,
            Subtract => a - b,
            Multiply => a * b,
            Divide => a / b,
            Remainder => a % b,
            _ => unreachable!(),
        };
        if value.is_finite() { Ok(JavserValue::Float(value)) }
        else { Err(JavserError::runtime("Floating-point arithmetic produced a non-finite result")) }
    }
}

fn compare_values(left: RuntimeValue, operator: BinaryOperator, right: RuntimeValue) -> JavserResult<RuntimeValue> {
    let ordering = match (&left, &right) {
        (JavserValue::String(a), JavserValue::String(b)) => Some(a.cmp(b)),
        (JavserValue::Int(_) | JavserValue::Float(_), JavserValue::Int(_) | JavserValue::Float(_)) => {
            let (a, b, _) = numeric_pair(&left, &right)?;
            a.partial_cmp(&b)
        }
        _ => return Err(type_error(format!(
            "Cannot compare {} with {}", left.type_name(), right.type_name()
        ))),
    };
    let ordering = ordering.ok_or_else(|| type_error("Cannot order NaN values"))?;
    use std::cmp::Ordering;
    let result = match operator {
        BinaryOperator::Greater => ordering == Ordering::Greater,
        BinaryOperator::Less => ordering == Ordering::Less,
        BinaryOperator::GreaterEqual => ordering != Ordering::Less,
        BinaryOperator::LessEqual => ordering != Ordering::Greater,
        _ => unreachable!(),
    };
    Ok(JavserValue::Bool(result))
}

fn numeric_pair(left: &RuntimeValue, right: &RuntimeValue) -> JavserResult<(f64, f64, bool)> {
    let both_int = matches!((left, right), (JavserValue::Int(_), JavserValue::Int(_)));
    let number = |value: &RuntimeValue| match value {
        JavserValue::Int(value) => Ok(*value as f64),
        JavserValue::Float(value) => Ok(*value),
        other => Err(type_error(format!("Expected a number, found {}", other.type_name()))),
    };
    Ok((number(left)?, number(right)?, both_int))
}

fn expect_bool(value: RuntimeValue, operand: &str) -> JavserResult<bool> {
    match value {
        JavserValue::Bool(value) => Ok(value),
        other => Err(type_error(format!("{} must be bool, found {}", operand, other.type_name()))),
    }
}

fn type_error(message: impl Into<String>) -> JavserError {
    JavserError::type_error(message)
}

fn attach_location(error: JavserError, expression: &Expression) -> JavserError {
    let span = expression.span;
    if span.start.line == 0 || span.start.column == 0 { return error; }
    error.at(SourceLocation::new(span.start.line, span.start.column))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{SourceSpan};

    fn expr(kind: ExpressionKind) -> Expression {
        Expression::new(kind, SourceSpan::point(1, 1))
    }
    fn int(value: i64) -> Expression { expr(ExpressionKind::Literal(Literal::Int(value))) }
    fn bool_lit(value: bool) -> Expression { expr(ExpressionKind::Literal(Literal::Bool(value))) }
    fn binary(left: Expression, operator: BinaryOperator, right: Expression) -> Expression {
        expr(ExpressionKind::Binary { left: Box::new(left), operator, right: Box::new(right) })
    }

    #[test]
    fn evaluates_all_literal_kinds() {
        let context = RuntimeContext::new();
        assert_eq!(evaluate_expression(&expr(ExpressionKind::Literal(Literal::String("hi".into()))), &context).unwrap(), JavserValue::String("hi".into()));
        assert_eq!(evaluate_expression(&int(8), &context).unwrap(), JavserValue::Int(8));
        assert_eq!(evaluate_expression(&expr(ExpressionKind::Literal(Literal::Float(1.5))), &context).unwrap(), JavserValue::Float(1.5));
        assert_eq!(evaluate_expression(&bool_lit(true), &context).unwrap(), JavserValue::Bool(true));
        assert_eq!(evaluate_expression(&expr(ExpressionKind::Literal(Literal::Null)), &context).unwrap(), JavserValue::Null);
    }

    #[test]
    fn reads_identifiers_from_runtime_context() {
        let mut context = RuntimeContext::new();
        context.define_variable("age", JavserValue::Int(21)).unwrap();
        let expression = expr(ExpressionKind::Identifier("age".into()));
        assert_eq!(evaluate_expression(&expression, &context).unwrap(), JavserValue::Int(21));
    }

    #[test]
    fn evaluates_integer_arithmetic_and_precedence_ast() {
        let context = RuntimeContext::new();
        let expression = binary(int(10), BinaryOperator::Add, binary(int(5), BinaryOperator::Multiply, int(2)));
        assert_eq!(evaluate_expression(&expression, &context).unwrap(), JavserValue::Int(20));
        assert_eq!(evaluate_expression(&binary(int(9), BinaryOperator::Remainder, int(4)), &context).unwrap(), JavserValue::Int(1));
    }

    #[test]
    fn supports_mixed_numeric_arithmetic_and_string_concatenation() {
        let context = RuntimeContext::new();
        let mixed = binary(int(2), BinaryOperator::Add, expr(ExpressionKind::Literal(Literal::Float(0.5))));
        assert_eq!(evaluate_expression(&mixed, &context).unwrap(), JavserValue::Float(2.5));
        let joined = binary(expr(ExpressionKind::Literal(Literal::String("jav".into()))), BinaryOperator::Add, expr(ExpressionKind::Literal(Literal::String("ser".into()))));
        assert_eq!(evaluate_expression(&joined, &context).unwrap(), JavserValue::String("javser".into()));
    }

    #[test]
    fn evaluates_comparisons_and_equality() {
        let context = RuntimeContext::new();
        assert_eq!(evaluate_expression(&binary(int(3), BinaryOperator::Less, int(4)), &context).unwrap(), JavserValue::Bool(true));
        assert_eq!(evaluate_expression(&binary(int(3), BinaryOperator::Equal, expr(ExpressionKind::Literal(Literal::Float(3.0)))), &context).unwrap(), JavserValue::Bool(false));
        assert_eq!(evaluate_expression(&binary(int(4), BinaryOperator::GreaterEqual, int(4)), &context).unwrap(), JavserValue::Bool(true));
    }

    #[test]
    fn evaluates_unary_and_logical_operators() {
        let context = RuntimeContext::new();
        let not = expr(ExpressionKind::Unary { operator: UnaryOperator::Not, operand: Box::new(bool_lit(false)) });
        let neg = expr(ExpressionKind::Unary { operator: UnaryOperator::Negate, operand: Box::new(int(5)) });
        assert_eq!(evaluate_expression(&not, &context).unwrap(), JavserValue::Bool(true));
        assert_eq!(evaluate_expression(&neg, &context).unwrap(), JavserValue::Int(-5));
        assert_eq!(evaluate_expression(&binary(bool_lit(true), BinaryOperator::And, bool_lit(false)), &context).unwrap(), JavserValue::Bool(false));
        assert_eq!(evaluate_expression(&binary(bool_lit(false), BinaryOperator::Or, bool_lit(true)), &context).unwrap(), JavserValue::Bool(true));
    }

    #[test]
    fn logical_operators_short_circuit() {
        let context = RuntimeContext::new();
        let missing = expr(ExpressionKind::Identifier("missing".into()));
        let and = binary(bool_lit(false), BinaryOperator::And, missing.clone());
        let or = binary(bool_lit(true), BinaryOperator::Or, missing);
        assert_eq!(evaluate_expression(&and, &context).unwrap(), JavserValue::Bool(false));
        assert_eq!(evaluate_expression(&or, &context).unwrap(), JavserValue::Bool(true));
    }

    #[test]
    fn evaluates_bitwise_and_shift_operators() {
        let context = RuntimeContext::new();
        assert_eq!(evaluate_expression(&binary(int(6), BinaryOperator::BitAnd, int(3)), &context).unwrap(), JavserValue::Int(2));
        assert_eq!(evaluate_expression(&binary(int(4), BinaryOperator::BitOr, int(1)), &context).unwrap(), JavserValue::Int(5));
        assert_eq!(evaluate_expression(&binary(int(7), BinaryOperator::BitXor, int(3)), &context).unwrap(), JavserValue::Int(4));
        assert_eq!(evaluate_expression(&binary(int(3), BinaryOperator::ShiftLeft, int(2)), &context).unwrap(), JavserValue::Int(12));
        assert_eq!(evaluate_expression(&binary(int(12), BinaryOperator::ShiftRight, int(2)), &context).unwrap(), JavserValue::Int(3));
        assert!(evaluate_expression(&binary(int(1), BinaryOperator::BitAnd, bool_lit(true)), &context).is_err());
    }

    #[test]
    fn reports_division_by_zero_and_integer_overflow() {
        let context = RuntimeContext::new();
        assert!(evaluate_expression(&binary(int(4), BinaryOperator::Divide, int(0)), &context).unwrap_err().message().contains("zero"));
        assert!(evaluate_expression(&binary(int(i64::MAX), BinaryOperator::Add, int(1)), &context).unwrap_err().message().contains("overflow"));
    }

    #[test]
    fn reports_type_errors_and_unknown_identifiers() {
        let context = RuntimeContext::new();
        let wrong = binary(bool_lit(true), BinaryOperator::Add, int(1));
        assert_eq!(evaluate_expression(&wrong, &context).unwrap_err().code(), "E002");
        let missing = expr(ExpressionKind::Identifier("unknown".into()));
        assert_eq!(evaluate_expression(&missing, &context).unwrap_err().code(), "E004");
    }

    #[test]
    fn reports_source_location_and_defers_function_calls() {
        let context = RuntimeContext::new();
        let wrong = expr(ExpressionKind::Unary { operator: UnaryOperator::Not, operand: Box::new(int(1)) });
        let error = evaluate_expression(&wrong, &context).unwrap_err();
        assert_eq!(error.location().map(|location| (location.line, location.column)), Some((1, 1)));
        let call = expr(ExpressionKind::Call { callee: Box::new(expr(ExpressionKind::Identifier("f".into()))), arguments: vec![] });
        assert!(evaluate_expression(&call, &context).unwrap_err().message().contains("use AstInterpreter"));
    }
}
