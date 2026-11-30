use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    Name(String),
    Operator(char),
    Open,
    Close,
    Comma,
}
#[derive(Debug, PartialEq)]
enum CalcError {
    Unexpected(char, usize),
    Number(String),
    Unbalanced,
    Stack(&'static str),
    Unknown(String),
    Arity { function: String, expected: usize, given: usize },
    Domain(String),
}
impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::Unexpected(c, at) => write!(f, "unexpected {c:?} at position {at}"),
            CalcError::Number(text) => write!(f, "{text:?} is not a number"),
            CalcError::Unbalanced => f.write_str("parentheses do not match"),
            CalcError::Stack(what) => write!(f, "malformed expression: {what}"),
            CalcError::Unknown(name) => write!(f, "unknown name {name}"),
            CalcError::Arity { function, expected, given } => write!(f, "{function} takes {expected} argument(s), {given} given"),
            CalcError::Domain(what) => write!(f, "not defined: {what}"),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
enum Step {
    Push(f64),
    Load(String),
    Binary(char),
    Negate,
    Call(String, usize),
}
struct Calculator {
    variables: BTreeMap<String, f64>,
}
impl Calculator {
    fn tokens(source: &str) -> Result<Vec<Token>, CalcError> {
        let mut tokens = Vec::new();
        let chars: Vec<(usize, char)> = source.char_indices().collect();
        let mut i = 0;
        while i < chars.len() {
            let (at, c) = chars[i];
            if c.is_whitespace() {
                i += 1;
            } else if c.is_ascii_digit() || c == '.' {
                let start = i;
                while i < chars.len() && (chars[i].1.is_ascii_digit() || chars[i].1 == '.' || chars[i].1 == '_' || (matches!(chars[i].1, 'e' | 'E') && i + 1 < chars.len() && (chars[i + 1].1.is_ascii_digit() || matches!(chars[i + 1].1, '+' | '-'))) || (matches!(chars[i].1, '+' | '-') && i > start && matches!(chars[i - 1].1, 'e' | 'E'))) {
                    i += 1;
                }
                let end = chars.get(i).map_or(source.len(), |(e, _)| *e);
                let text = source[at..end].replace('_', "");
                tokens.push(Token::Number(text.parse().map_err(|_| CalcError::Number(text.clone()))?));
            } else if c.is_alphabetic() {
                let start = i;
                while i < chars.len() && (chars[i].1.is_alphanumeric() || chars[i].1 == '_') {
                    i += 1;
                }
                tokens.push(Token::Name(chars[start..i].iter().map(|(_, c)| c).collect()));
            } else {
                tokens.push(match c {
                    '+' | '-' | '*' | '/' | '^' | '%' => Token::Operator(c),
                    '×' | '·' => Token::Operator('*'),
                    '÷' => Token::Operator('/'),
                    '−' => Token::Operator('-'),
                    '(' => Token::Open,
                    ')' => Token::Close,
                    ',' | ';' => Token::Comma,
                    other => return Err(CalcError::Unexpected(other, at)),
                });
                i += 1;
            }
        }
        Ok(tokens)
    }
    fn precedence(op: char) -> (u8, bool) {
        match op {
            '+' | '-' => (1, false),
            '*' | '/' | '%' => (2, false),
            '~' => (3, true),
            _ => (4, true),
        }
    }
    fn compile(tokens: &[Token]) -> Result<Vec<Step>, CalcError> {
        #[derive(Debug)]
        enum Pending {
            Operator(char),
            Open,
            Function(String, usize),
        }
        let mut output = Vec::new();
        let mut stack: Vec<Pending> = Vec::new();
        let mut previous: Option<&Token> = None;
        for (i, token) in tokens.iter().enumerate() {
            match token {
                Token::Number(n) => output.push(Step::Push(*n)),
                Token::Name(name) if tokens.get(i + 1) == Some(&Token::Open) => stack.push(Pending::Function(name.clone(), 1)),
                Token::Name(name) => output.push(Step::Load(name.clone())),
                Token::Operator(op) => {
                    let unary = matches!(previous, None | Some(Token::Operator(_) | Token::Open | Token::Comma));
                    let op = match (unary, *op) {
                        (true, '-') => '~',
                        (true, '+') => continue,
                        (true, _) => return Err(CalcError::Stack("operator without a left side")),
                        (false, op) => op,
                    };
                    let (level, right) = Self::precedence(op);
                    while let Some(Pending::Operator(top)) = stack.last() {
                        let (top_level, _) = Self::precedence(*top);
                        if top_level > level || (top_level == level && !right) {
                            output.push(if *top == '~' { Step::Negate } else { Step::Binary(*top) });
                            stack.pop();
                        } else {
                            break;
                        }
                    }
                    stack.push(Pending::Operator(op));
                }
                Token::Open => {
                    if !matches!(previous, Some(Token::Name(_))) {
                        stack.push(Pending::Open);
                    }
                }
                Token::Comma | Token::Close => loop {
                    match stack.pop() {
                        Some(Pending::Operator(op)) => output.push(if op == '~' { Step::Negate } else { Step::Binary(op) }),
                        Some(Pending::Open) if *token == Token::Close => break,
                        Some(Pending::Function(name, count)) if *token == Token::Close => {
                            let empty = matches!(previous, Some(Token::Open));
                            output.push(Step::Call(name, if empty { 0 } else { count }));
                            break;
                        }
                        Some(Pending::Function(name, count)) => {
                            stack.push(Pending::Function(name, count + 1));
                            break;
                        }
                        _ => return Err(CalcError::Unbalanced),
                    }
                },
            }
            previous = Some(token);
        }
        while let Some(pending) = stack.pop() {
            match pending {
                Pending::Operator(op) => output.push(if op == '~' { Step::Negate } else { Step::Binary(op) }),
                _ => return Err(CalcError::Unbalanced),
            }
        }
        Ok(output)
    }
    fn run(&self, steps: &[Step]) -> Result<f64, CalcError> {
        let mut stack: Vec<f64> = Vec::new();
        for step in steps {
            match step {
                Step::Push(n) => stack.push(*n),
                Step::Load(name) => stack.push(match name.as_str() {
                    "pi" | "π" => std::f64::consts::PI,
                    "e" => std::f64::consts::E,
                    other => *self.variables.get(other).ok_or_else(|| CalcError::Unknown(other.to_string()))?,
                }),
                Step::Negate => {
                    let value = stack.pop().ok_or(CalcError::Stack("nothing to negate"))?;
                    stack.push(-value);
                }
                Step::Binary(op) => {
                    let (b, a) = (stack.pop().ok_or(CalcError::Stack("missing right operand"))?, stack.pop().ok_or(CalcError::Stack("missing left operand"))?);
                    stack.push(match op {
                        '+' => a + b,
                        '-' => a - b,
                        '*' => a * b,
                        '/' if b == 0.0 => return Err(CalcError::Domain(format!("{a} / 0"))),
                        '/' => a / b,
                        '%' => a.rem_euclid(b),
                        _ => a.powf(b),
                    });
                }
                Step::Call(name, given) => {
                    if stack.len() < *given {
                        return Err(CalcError::Stack("missing arguments"));
                    }
                    let arguments = stack.split_off(stack.len() - given);
                    let unary: Option<fn(f64) -> f64> = match name.as_str() {
                        "sin" => Some(f64::sin),
                        "cos" => Some(f64::cos),
                        "tan" => Some(f64::tan),
                        "sqrt" | "ln" => None,
                        "abs" => Some(f64::abs),
                        "round" => Some(f64::round),
                        "floor" => Some(f64::floor),
                        "ceil" => Some(f64::ceil),
                        "exp" => Some(f64::exp),
                        _ => None,
                    };
                    let result = match (name.as_str(), arguments.as_slice(), unary) {
                        (_, [value], Some(function)) => function(*value),
                        ("sqrt", [value], _) if *value < 0.0 => return Err(CalcError::Domain(format!("sqrt({value})"))),
                        ("sqrt", [value], _) => value.sqrt(),
                        ("ln", [value], _) if *value <= 0.0 => return Err(CalcError::Domain(format!("ln({value})"))),
                        ("ln", [value], _) => value.ln(),
                        ("pow", [base, exponent], _) => base.powf(*exponent),
                        ("atan2", [y, x], _) => y.atan2(*x),
                        ("hypot", [a, b], _) => a.hypot(*b),
                        ("min", [first, rest @ ..], _) => rest.iter().copied().fold(*first, f64::min),
                        ("max", [first, rest @ ..], _) => rest.iter().copied().fold(*first, f64::max),
                        ("sum", values, _) => values.iter().sum(),
                        ("avg", values, _) if !values.is_empty() => values.iter().sum::<f64>() / values.len() as f64,
                        ("sqrt" | "ln" | "sin" | "cos" | "tan" | "abs" | "round" | "floor" | "ceil" | "exp", _, _) => return Err(CalcError::Arity { function: name.clone(), expected: 1, given: *given }),
                        ("pow" | "atan2" | "hypot", _, _) => return Err(CalcError::Arity { function: name.clone(), expected: 2, given: *given }),
                        _ => return Err(CalcError::Unknown(format!("{name}()"))),
                    };
                    stack.push(result);
                }
            }
        }
        match stack.as_slice() {
            [value] => Ok(*value),
            [] => Err(CalcError::Stack("nothing to compute")),
            _ => Err(CalcError::Stack("values left over")),
        }
    }
    fn evaluate(&self, source: &str) -> Result<f64, CalcError> {
        self.run(&Self::compile(&Self::tokens(source)?)?)
    }
}

pub fn run(x: i32) -> String {
    let calculator = Calculator { variables: BTreeMap::from([("x".to_string(), x as f64), ("rate".to_string(), 0.19), ("größe".to_string(), 1.82)]) };
    let expressions = [
        "1 + 2 * 3", "(1 + 2) * 3", "2 ^ 3 ^ 2", "-2 ^ 2", "(-2) ^ 2", "10 / 4 - 1", "10 % 3 + -10 % 3", "2 * -3", "--5", "+7 - +2", "1.5e3 + 2E-2 + 1_000", ".5 + 5.",
        "x * (1 + rate)", "round(x * rate * 100) / 100", "sqrt(x * x + 16)", "sin(pi / 2) + cos(0) + tan(0)", "ln(e ^ 3)", "exp(ln(10))", "max(1, x, 3, 7.5)", "min(4, x)", "sum(1, 2, 3, 4, x)", "avg(x, 2 * x, 3 * x)", "pow(2, 10) + hypot(3, 4) + atan2(1, 1)",
        "größe × 100 ÷ 2 − 1", "3 · π", "sum()", "abs(-x) + floor(-2.5) + ceil(-2.5) + round(-2.5)", "1 / 0", "sqrt(-4)", "ln(0)", "2 +", "* 2", "(1 + 2", "1 + 2)", "foo + 1", "foo(1)", "sin(1, 2)", "pow(2)", "3 $ 4", "1.2.3", "", "1 2", "max(,)", "((((((((((1))))))))))", "1e400 - 1e400", "0.1 + 0.2 - 0.3",
    ];
    expressions
        .iter()
        .map(|source| match calculator.evaluate(source) {
            Ok(value) => format!("{source:<42} = {value} ({value:.4e}, bits {:016x})", value.to_bits()),
            Err(error) => format!("{source:<42} ! {error} [{:?}]", Calculator::tokens(source).map(|t| t.len()).map_err(|e| e.to_string())),
        })
        .collect::<Vec<_>>()
        .join("\n")
}
