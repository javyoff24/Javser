use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    String(String),
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Int(i64),
    Float(f64),
    Bool(bool),
    String(String),
    Ident(String),
    Plus, Minus, Star, Slash, Percent,
    EqEq, NotEq, Greater, GreaterEq, Less, LessEq,
    And, Or, Not,
    LeftParen, RightParen,
    End,
}

struct Lexer {
    chars: Vec<char>,
    pos: usize,
}

impl Lexer {
    fn new(input: &str) -> Self {
        Self { chars: input.chars().collect(), pos: 0 }
    }

    fn peek(&self) -> Option<char> { self.chars.get(self.pos).copied() }

    fn advance(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += 1;
        Some(ch)
    }

    fn tokenize(mut self) -> Result<Vec<Token>, String> {
        let mut out = Vec::new();
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() { self.advance(); continue; }
            match ch {
                '+' => { self.advance(); out.push(Token::Plus); }
                '-' => { self.advance(); out.push(Token::Minus); }
                '*' => { self.advance(); out.push(Token::Star); }
                '/' => { self.advance(); out.push(Token::Slash); }
                '%' => { self.advance(); out.push(Token::Percent); }
                '(' => { self.advance(); out.push(Token::LeftParen); }
                ')' => { self.advance(); out.push(Token::RightParen); }
                '=' => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Token::EqEq); }
                    else { return Err("Use '==' for equality comparison".into()); }
                }
                '!' => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Token::NotEq); }
                    else { out.push(Token::Not); }
                }
                '>' => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Token::GreaterEq); }
                    else { out.push(Token::Greater); }
                }
                '<' => {
                    self.advance();
                    if self.peek() == Some('=') { self.advance(); out.push(Token::LessEq); }
                    else { out.push(Token::Less); }
                }
                '"' => {
                    self.advance();
                    let mut value = String::new();
                    let mut closed = false;
                    while let Some(c) = self.advance() {
                        match c {
                            '"' => { closed = true; break; }
                            '\\' => match self.advance() {
                                Some('n') => value.push('\n'),
                                Some('t') => value.push('\t'),
                                Some('"') => value.push('"'),
                                Some('\\') => value.push('\\'),
                                Some(other) => return Err(format!("Unsupported string escape: \\{}", other)),
                                None => return Err("Unterminated string escape".into()),
                            },
                            other => value.push(other),
                        }
                    }
                    if !closed { return Err("Unterminated string literal".into()); }
                    out.push(Token::String(value));
                }
                c if c.is_ascii_digit() => {
                    let start = self.pos;
                    while self.peek().is_some_and(|v| v.is_ascii_digit()) { self.advance(); }
                    if self.peek() == Some('.') && self.chars.get(self.pos + 1).is_some_and(|v| v.is_ascii_digit()) {
                        self.advance();
                        while self.peek().is_some_and(|v| v.is_ascii_digit()) { self.advance(); }
                    }
                    let raw: String = self.chars[start..self.pos].iter().collect();
                    if raw.contains('.') {
                        out.push(Token::Float(raw.parse().map_err(|_| "Invalid float literal")?));
                    } else {
                        out.push(Token::Int(raw.parse().map_err(|_| "Integer literal is out of range")?));
                    }
                }
                c if c.is_ascii_alphabetic() || c == '_' => {
                    let start = self.pos;
                    while self.peek().is_some_and(|v| v.is_ascii_alphanumeric() || v == '_') { self.advance(); }
                    let word: String = self.chars[start..self.pos].iter().collect();
                    out.push(match word.as_str() {
                        "true" => Token::Bool(true),
                        "false" => Token::Bool(false),
                        "and" => Token::And,
                        "or" => Token::Or,
                        "not" => Token::Not,
                        _ => Token::Ident(word),
                    });
                }
                other => return Err(format!("Unexpected character in expression: '{}'", other)),
            }
        }
        out.push(Token::End);
        Ok(out)
    }
}

struct Parser<'a> {
    tokens: Vec<Token>,
    pos: usize,
    variables: &'a HashMap<String, Value>,
}

impl<'a> Parser<'a> {
    fn new(tokens: Vec<Token>, variables: &'a HashMap<String, Value>) -> Self {
        Self { tokens, pos: 0, variables }
    }

    fn current(&self) -> &Token { &self.tokens[self.pos] }

    fn take(&mut self) -> Token {
        let token = self.tokens[self.pos].clone();
        if token != Token::End { self.pos += 1; }
        token
    }

    fn parse(&mut self) -> Result<Value, String> {
        let value = self.parse_or()?;
        if self.current() != &Token::End {
            return Err(format!("Unexpected token after expression: {:?}", self.current()));
        }
        Ok(value)
    }

    fn parse_or(&mut self) -> Result<Value, String> {
        let mut left = self.parse_and()?;
        while self.current() == &Token::Or {
            self.take();
            let right = self.parse_and()?;
            left = Value::Bool(as_bool(left)? || as_bool(right)?);
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Value, String> {
        let mut left = self.parse_equality()?;
        while self.current() == &Token::And {
            self.take();
            let right = self.parse_equality()?;
            left = Value::Bool(as_bool(left)? && as_bool(right)?);
        }
        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Value, String> {
        let mut left = self.parse_comparison()?;
        loop {
            let op = self.current().clone();
            if op != Token::EqEq && op != Token::NotEq { break; }
            self.take();
            let right = self.parse_comparison()?;
            let equal = left == right;
            left = Value::Bool(if op == Token::EqEq { equal } else { !equal });
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Value, String> {
        let mut left = self.parse_term()?;
        loop {
            let op = self.current().clone();
            if !matches!(op, Token::Greater | Token::GreaterEq | Token::Less | Token::LessEq) { break; }
            self.take();
            let right = self.parse_term()?;
            let ordering = compare(&left, &right)?;
            left = Value::Bool(match op {
                Token::Greater => ordering > 0,
                Token::GreaterEq => ordering >= 0,
                Token::Less => ordering < 0,
                Token::LessEq => ordering <= 0,
                _ => unreachable!(),
            });
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Value, String> {
        let mut left = self.parse_factor()?;
        loop {
            let op = self.current().clone();
            if op != Token::Plus && op != Token::Minus { break; }
            self.take();
            let right = self.parse_factor()?;
            left = arithmetic(left, right, &op)?;
        }
        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<Value, String> {
        let mut left = self.parse_unary()?;
        loop {
            let op = self.current().clone();
            if op != Token::Star && op != Token::Slash && op != Token::Percent { break; }
            self.take();
            let right = self.parse_unary()?;
            left = arithmetic(left, right, &op)?;
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Value, String> {
        if self.current() == &Token::Minus {
            self.take();
            return match self.parse_unary()? {
                Value::Int(v) => v.checked_neg().map(Value::Int).ok_or_else(|| "Integer overflow".into()),
                Value::Float(v) => Ok(Value::Float(-v)),
                _ => Err("Unary '-' requires a number".into()),
            };
        }
        if self.current() == &Token::Not {
            self.take();
            return Ok(Value::Bool(!as_bool(self.parse_unary()?)?));
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Value, String> {
        match self.take() {
            Token::Int(v) => Ok(Value::Int(v)),
            Token::Float(v) => Ok(Value::Float(v)),
            Token::Bool(v) => Ok(Value::Bool(v)),
            Token::String(v) => Ok(Value::String(v)),
            Token::Ident(name) => self.variables.get(&name).cloned()
                .ok_or_else(|| format!("Unknown variable '{}'", name)),
            Token::LeftParen => {
                let value = self.parse_or()?;
                if self.take() != Token::RightParen { return Err("Expected ')'".into()); }
                Ok(value)
            }
            token => Err(format!("Expected a value, found {:?}", token)),
        }
    }
}

fn as_bool(value: Value) -> Result<bool, String> {
    if let Value::Bool(v) = value { Ok(v) }
    else { Err("Logical operators require boolean values".into()) }
}

fn number(value: Value) -> Result<f64, String> {
    match value {
        Value::Int(v) => Ok(v as f64),
        Value::Float(v) => Ok(v),
        _ => Err("Arithmetic operators require numbers".into()),
    }
}

fn arithmetic(left: Value, right: Value, op: &Token) -> Result<Value, String> {
    if op == &Token::Plus {
        if let (Value::String(a), Value::String(b)) = (&left, &right) {
            return Ok(Value::String(format!("{}{}", a, b)));
        }
    }
    match (left, right) {
        (Value::Int(a), Value::Int(b)) => match op {
            Token::Plus => a.checked_add(b).map(Value::Int).ok_or_else(|| "Integer overflow".into()),
            Token::Minus => a.checked_sub(b).map(Value::Int).ok_or_else(|| "Integer overflow".into()),
            Token::Star => a.checked_mul(b).map(Value::Int).ok_or_else(|| "Integer overflow".into()),
            Token::Slash if b == 0 => Err("Division by zero".into()),
            Token::Slash if a % b == 0 => Ok(Value::Int(a / b)),
            Token::Slash => Ok(Value::Float(a as f64 / b as f64)),
            Token::Percent if b == 0 => Err("Division by zero".into()),
            Token::Percent => Ok(Value::Int(a % b)),
            _ => unreachable!(),
        },
        (a, b) => {
            let x = number(a)?;
            let y = number(b)?;
            if (op == &Token::Slash || op == &Token::Percent) && y == 0.0 {
                return Err("Division by zero".into());
            }
            let result = match op {
                Token::Plus => x + y,
                Token::Minus => x - y,
                Token::Star => x * y,
                Token::Slash => x / y,
                Token::Percent => x % y,
                _ => unreachable!(),
            };
            if !result.is_finite() { return Err("Numeric result is not finite".into()); }
            Ok(Value::Float(result))
        }
    }
}

fn compare(left: &Value, right: &Value) -> Result<i8, String> {
    let ordering = match (left, right) {
        (Value::Int(a), Value::Int(b)) => a.cmp(b),
        (Value::Float(a), Value::Float(b)) => a.partial_cmp(b).ok_or("Cannot compare NaN")?,
        (Value::Int(a), Value::Float(b)) => (*a as f64).partial_cmp(b).ok_or("Cannot compare NaN")?,
        (Value::Float(a), Value::Int(b)) => a.partial_cmp(&(*b as f64)).ok_or("Cannot compare NaN")?,
        (Value::String(a), Value::String(b)) => a.cmp(b),
        _ => return Err("Cannot compare values of these types".into()),
    };
    Ok(match ordering { std::cmp::Ordering::Less => -1, std::cmp::Ordering::Equal => 0, std::cmp::Ordering::Greater => 1 })
}

pub fn evaluate(expression: &str, variables: &HashMap<String, Value>) -> Result<Value, String> {
    let tokens = Lexer::new(expression).tokenize()?;
    Parser::new(tokens, variables).parse()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(source: &str) -> Value {
        evaluate(source, &HashMap::new()).unwrap()
    }

    #[test]
    fn arithmetic_precedence_and_parentheses() {
        assert_eq!(eval("10 + 5 * 2"), Value::Int(20));
        assert_eq!(eval("(10 + 5) * 2"), Value::Int(30));
    }

    #[test]
    fn integer_division_promotes_when_needed() {
        assert_eq!(eval("8 / 2"), Value::Int(4));
        assert_eq!(eval("7 / 2"), Value::Float(3.5));
    }

    #[test]
    fn supports_remainder_and_unary_minus() {
        assert_eq!(eval("-10 % 3"), Value::Int(-1));
    }

    #[test]
    fn supports_comparisons() {
        assert_eq!(eval("10 >= 10"), Value::Bool(true));
        assert_eq!(eval("3 != 4"), Value::Bool(true));
        assert_eq!(eval("\"a\" < \"b\""), Value::Bool(true));
    }

    #[test]
    fn supports_logical_operators() {
        assert_eq!(eval("true and not false"), Value::Bool(true));
        assert_eq!(eval("false or true"), Value::Bool(true));
    }

    #[test]
    fn supports_string_concatenation() {
        assert_eq!(eval("\"Hello \" + \"Javser\""), Value::String("Hello Javser".into()));
    }

    #[test]
    fn resolves_variables() {
        let mut vars = HashMap::new();
        vars.insert("a".into(), Value::Int(10));
        vars.insert("b".into(), Value::Int(5));
        assert_eq!(evaluate("a * 2 + b", &vars).unwrap(), Value::Int(25));
    }

    #[test]
    fn rejects_division_by_zero_and_type_errors() {
        assert!(evaluate("5 / 0", &HashMap::new()).unwrap_err().contains("zero"));
        assert!(evaluate("true + 1", &HashMap::new()).is_err());
    }
}
