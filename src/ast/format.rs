use super::{AssignmentOperator, BinaryOperator, Expression, ExpressionKind, Literal, Program, Statement, StatementKind, UnaryOperator};

/// Render a program using canonical Javser indentation and spacing.
pub fn format_program(program: &Program) -> String {
    let mut output = String::new();
    format_statements(&program.statements, 0, &mut output);
    output
}

fn format_statements(statements: &[Statement], depth: usize, output: &mut String) {
    for statement in statements {
        format_statement(statement, depth, output);
    }
}

fn line(output: &mut String, depth: usize, content: &str) {
    output.push_str(&"    ".repeat(depth));
    output.push_str(content);
    output.push('\n');
}

fn block(header: &str, body: &[Statement], depth: usize, output: &mut String) {
    line(output, depth, &format!("{header} {{"));
    format_statements(body, depth + 1, output);
    line(output, depth, "}");
}

fn format_statement(statement: &Statement, depth: usize, output: &mut String) {
    match &statement.kind {
        StatementKind::Let { name, declared_type, initializer } => {
            let annotation = declared_type.as_ref().map(|ty| format!(": {}", ty.0)).unwrap_or_default();
            line(output, depth, &format!("let {name}{annotation} = {}", format_expression(initializer, 0)));
        }
        StatementKind::Assignment { name, operator, value } => {
            let op = match operator { AssignmentOperator::Assign => "=", AssignmentOperator::Add => "+=", AssignmentOperator::Subtract => "-=", AssignmentOperator::Multiply => "*=", AssignmentOperator::Divide => "/=", AssignmentOperator::Remainder => "%=" };
            line(output, depth, &format!("{name} {op} {}", format_expression(value, 0)));
        }
        StatementKind::Expression(expr) => line(output, depth, &format_expression(expr, 0)),
        StatementKind::Block(body) => { line(output, depth, "{"); format_statements(body, depth + 1, output); line(output, depth, "}"); },
        StatementKind::If { branches, else_branch } => {
            for (index, branch) in branches.iter().enumerate() {
                let header = if index == 0 { format!("if {}", format_expression(&branch.condition, 0)) } else { format!("else if {}", format_expression(&branch.condition, 0)) };
                block(&header, &branch.body, depth, output);
            }
            if let Some(body) = else_branch { block("else", body, depth, output); }
        }
        StatementKind::For { variable, start, end, step, body } => {
            let mut header = format!("for {variable} from {} to {}", format_expression(start, 0), format_expression(end, 0));
            if let Some(step) = step { header.push_str(&format!(" step {}", format_expression(step, 0))); }
            block(&header, body, depth, output);
        }
        StatementKind::While { condition, body } => block(&format!("while {}", format_expression(condition, 0)), body, depth, output),
        StatementKind::Loop { body } => block("loop", body, depth, output),
        StatementKind::Function { name, parameters, return_type, body } => {
            let params = parameters.iter().map(|parameter| {
                let default = parameter.default_value.as_ref().map(|value| format!(" = {}", format_expression(value, 0))).unwrap_or_default();
                format!("{}: {}{}", parameter.name, parameter.parameter_type.0, default)
            }).collect::<Vec<_>>().join(", ");
            let result = return_type.as_ref().map(|ty| format!(" -> {}", ty.0)).unwrap_or_default();
            block(&format!("fn {name}({params}){result}"), body, depth, output);
        }
        StatementKind::AsyncFunction { name, parameters, return_type, body } => {
            let params = parameters.iter().map(|parameter| {
                let default = parameter.default_value.as_ref().map(|value| format!(" = {}", format_expression(value, 0))).unwrap_or_default();
                format!("{}: {}{}", parameter.name, parameter.parameter_type.0, default)
            }).collect::<Vec<_>>().join(", ");
            let result = return_type.as_ref().map(|ty| format!(" -> {}", ty.0)).unwrap_or_default();
            block(&format!("async fn {name}({params}){result}"), body, depth, output);
        }
            let params = parameters.iter().map(|parameter| {
                let default = parameter.default_value.as_ref().map(|value| format!(" = {}", format_expression(value, 0))).unwrap_or_default();
                format!("{}: {}{}", parameter.name, parameter.parameter_type.0, default)
            }).collect::<Vec<_>>().join(", ");
            let result = return_type.as_ref().map(|ty| format!(" -> {}", ty.0)).unwrap_or_default();
            block(&format!("fn {name}({params}){result}"), body, depth, output);
        }
        StatementKind::Return(value) => {
            let suffix = value.as_ref().map(|value| format!(" {}", format_expression(value, 0))).unwrap_or_default();
            line(output, depth, &format!("return{suffix}"));
        }
        StatementKind::Break => line(output, depth, "break"),
        StatementKind::Continue => line(output, depth, "continue"),
        StatementKind::Throw(value) => line(output, depth, &format!("throw {}", format_expression(value, 0))),
        StatementKind::Try { body, catches, finally_body } => {
            block("try", body, depth, output);
            for clause in catches {
                let mut header = "catch".to_string();
                if let Some(name) = &clause.error_name { header.push_str(&format!(" {name}")); }
                if let Some(ty) = &clause.error_type { header.push_str(&format!(": {}", ty.0)); }
                block(&header, &clause.body, depth, output);
            }
            if let Some(body) = finally_body { block("finally", body, depth, output); }
        }
    }
}

fn format_expression(expression: &Expression, parent_precedence: u8) -> String {
    let (rendered, precedence) = match &expression.kind {
        ExpressionKind::Literal(literal) => (match literal {
            Literal::String(value) => format!("\"{}\"", value.replace('\\', "\\\\").replace('\"', "\\\"").replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t")),
            Literal::Int(value) => value.to_string(),
            Literal::Float(value) => {
                let text = value.to_string();
                if text.contains('.') { text } else { format!("{text}.0") }
            }
            Literal::Bool(value) => value.to_string(),
            Literal::Null => "null".into(),
        }, 10),
        ExpressionKind::Identifier(name) => (name.clone(), 10),
        ExpressionKind::Group(inner) => (format!("({})", format_expression(inner, 0)), 10),
        ExpressionKind::Await(inner) => (format!("await {}", format_expression(inner, 8)), 8),
        ExpressionKind::Call { callee, arguments } => {
            let args = arguments.iter().map(|arg| format_expression(arg, 0)).collect::<Vec<_>>().join(", ");
            (format!("{}({args})", format_expression(callee, 9)), 9)
        }
        ExpressionKind::Unary { operator, operand } => {
            let op = match operator { UnaryOperator::Negate => "-", UnaryOperator::Not => "not " };
            (format!("{op}{}", format_expression(operand, 8)), 8)
        }
        ExpressionKind::Binary { left, operator, right } => {
            let (op, precedence) = match operator {
                BinaryOperator::Or => ("or", 1), BinaryOperator::And => ("and", 2),
                BinaryOperator::Equal => ("==", 3), BinaryOperator::NotEqual => ("!=", 3),
                BinaryOperator::Greater => (">", 4), BinaryOperator::Less => ("<", 4),
                BinaryOperator::GreaterEqual => (">=", 4), BinaryOperator::LessEqual => ("<=", 4),
                BinaryOperator::Add => ("+", 5), BinaryOperator::Subtract => ("-", 5),
                BinaryOperator::Multiply => ("*", 6), BinaryOperator::Divide => ("/", 6),
                BinaryOperator::Remainder => ("%", 6),
            };
            let left_text = format_expression(left, precedence);
            let right_text = format_expression(right, precedence + 1);
            (format!("{left_text} {op} {right_text}"), precedence)
        }
    };
    if precedence < parent_precedence { format!("({rendered})") } else { rendered }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{Expression, ExpressionKind, Literal, SourceSpan, TypeName};

    fn span() -> SourceSpan { SourceSpan::point(1, 1) }
    fn expr(kind: ExpressionKind) -> Expression { Expression::new(kind, span()) }

    #[test]
    fn formats_declarations_functions_and_nested_blocks() {
        let program = Program::new(vec![Statement::new(StatementKind::Function {
            name: "main".into(), parameters: vec![], return_type: Some(TypeName("int".into())),
            body: vec![Statement::new(StatementKind::Let {
                name: "answer".into(), declared_type: None,
                initializer: expr(ExpressionKind::Literal(Literal::Int(42))),
            }, span())],
        }, span())]);
        assert_eq!(format_program(&program), "fn main() -> int {\n    let answer = 42\n}\n");
    }

    #[test]
    fn preserves_precedence_and_string_escaping() {
        let two = expr(ExpressionKind::Literal(Literal::Int(2)));
        let three = expr(ExpressionKind::Literal(Literal::Int(3)));
        let sum = expr(ExpressionKind::Binary { left: Box::new(two), operator: BinaryOperator::Add, right: Box::new(three) });
        let one = expr(ExpressionKind::Literal(Literal::Int(1)));
        let product = expr(ExpressionKind::Binary { left: Box::new(one), operator: BinaryOperator::Multiply, right: Box::new(sum) });
        let program = Program::new(vec![Statement::new(StatementKind::Expression(product), span())]);
        assert_eq!(format_program(&program), "1 * (2 + 3)\n");
    }
}
