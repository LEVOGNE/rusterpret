use std::collections::HashMap;
use std::fmt;
use std::iter::Peekable;
use std::str::CharIndices;

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Ident(String),
    Number(f64),
    Text(String),
    Op(&'static str),
    Open,
    Close,
    Comma,
}
#[derive(Debug)]
enum Expr {
    Compare { field: String, op: &'static str, value: Literal },
    In { field: String, values: Vec<Literal> },
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
}
#[derive(Debug, Clone, PartialEq)]
enum Literal {
    Number(f64),
    Text(String),
    Bool(bool),
}
#[derive(Debug)]
enum QueryError {
    UnexpectedChar(char, usize),
    UnterminatedString(usize),
    Expected(&'static str, Option<Token>),
    UnknownField(String),
    TypeMismatch { field: String, op: &'static str },
    BadNumber(String),
}
impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QueryError::UnexpectedChar(c, at) => write!(f, "unexpected character {c:?} at {at}"),
            QueryError::UnterminatedString(at) => write!(f, "string starting at {at} is not terminated"),
            QueryError::Expected(what, Some(found)) => write!(f, "expected {what}, found {found:?}"),
            QueryError::Expected(what, None) => write!(f, "expected {what}, found the end of the query"),
            QueryError::UnknownField(name) => write!(f, "no field named `{name}`"),
            QueryError::TypeMismatch { field, op } => write!(f, "operator {op} cannot be used on `{field}`"),
            QueryError::BadNumber(text) => write!(f, "`{text}` is not a number"),
        }
    }
}
impl std::error::Error for QueryError {}

struct Lexer<'a> {
    source: &'a str,
    chars: Peekable<CharIndices<'a>>,
}
impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        Lexer { source, chars: source.char_indices().peekable() }
    }
    fn tokens(mut self) -> Result<Vec<Token>, QueryError> {
        let mut tokens = Vec::new();
        while let Some(&(at, c)) = self.chars.peek() {
            if c.is_whitespace() {
                self.chars.next();
            } else if c.is_alphabetic() || c == '_' {
                let end = self.take_while(|c| c.is_alphanumeric() || c == '_' || c == '.');
                tokens.push(Token::Ident(self.source[at..end].to_string()));
            } else if c.is_ascii_digit() || (c == '-' && self.source[at + 1..].starts_with(|n: char| n.is_ascii_digit())) {
                self.chars.next();
                let end = self.take_while(|c| c.is_ascii_digit() || c == '.' || c == 'e' || c == '_');
                let text = self.source[at..end].replace('_', "");
                tokens.push(Token::Number(text.parse().map_err(|_| QueryError::BadNumber(text.clone()))?));
            } else if c == '\'' || c == '"' {
                self.chars.next();
                let mut text = String::new();
                loop {
                    match self.chars.next() {
                        Some((_, q)) if q == c => break,
                        Some((_, '\\')) => text.extend(self.chars.next().map(|(_, escaped)| escaped)),
                        Some((_, other)) => text.push(other),
                        None => return Err(QueryError::UnterminatedString(at)),
                    }
                }
                tokens.push(Token::Text(text));
            } else {
                let rest = &self.source[at..];
                let op = ["<=", ">=", "!=", "=", "<", ">", "~"].into_iter().find(|op| rest.starts_with(op));
                let token = match (op, c) {
                    (Some(op), _) => Token::Op(op),
                    (None, '(') => Token::Open,
                    (None, ')') => Token::Close,
                    (None, ',') => Token::Comma,
                    _ => return Err(QueryError::UnexpectedChar(c, at)),
                };
                for _ in 0..op.map_or(1, str::len) {
                    self.chars.next();
                }
                tokens.push(token);
            }
        }
        Ok(tokens)
    }
    fn take_while(&mut self, keep: impl Fn(char) -> bool) -> usize {
        while let Some(&(at, c)) = self.chars.peek() {
            if !keep(c) {
                return at;
            }
            self.chars.next();
        }
        self.source.len()
    }
}
struct Parser {
    tokens: std::vec::IntoIter<Token>,
    peeked: Option<Token>,
}
impl Parser {
    fn parse(source: &str) -> Result<Expr, QueryError> {
        let mut parser = Parser { tokens: Lexer::new(source).tokens()?.into_iter(), peeked: None };
        let expr = parser.or()?;
        match parser.next() {
            None => Ok(expr),
            found => Err(QueryError::Expected("`and`, `or` or the end", found)),
        }
    }
    fn peek(&mut self) -> Option<&Token> {
        if self.peeked.is_none() {
            self.peeked = self.tokens.next();
        }
        self.peeked.as_ref()
    }
    fn next(&mut self) -> Option<Token> {
        self.peeked.take().or_else(|| self.tokens.next())
    }
    fn keyword(&mut self, word: &str) -> bool {
        let found = matches!(self.peek(), Some(Token::Ident(name)) if name.eq_ignore_ascii_case(word));
        if found {
            self.next();
        }
        found
    }
    fn or(&mut self) -> Result<Expr, QueryError> {
        let mut left = self.and()?;
        while self.keyword("or") {
            left = Expr::Or(Box::new(left), Box::new(self.and()?));
        }
        Ok(left)
    }
    fn and(&mut self) -> Result<Expr, QueryError> {
        let mut left = self.unary()?;
        while self.keyword("and") {
            left = Expr::And(Box::new(left), Box::new(self.unary()?));
        }
        Ok(left)
    }
    fn unary(&mut self) -> Result<Expr, QueryError> {
        if self.keyword("not") {
            return Ok(Expr::Not(Box::new(self.unary()?)));
        }
        match self.next() {
            Some(Token::Open) => {
                let inner = self.or()?;
                match self.next() {
                    Some(Token::Close) => Ok(inner),
                    found => Err(QueryError::Expected("`)`", found)),
                }
            }
            Some(Token::Ident(field)) => {
                if self.keyword("in") {
                    let mut values = Vec::new();
                    match self.next() {
                        Some(Token::Open) => {}
                        found => return Err(QueryError::Expected("`(`", found)),
                    }
                    loop {
                        values.push(self.literal()?);
                        match self.next() {
                            Some(Token::Comma) => continue,
                            Some(Token::Close) => break,
                            found => return Err(QueryError::Expected("`,` or `)`", found)),
                        }
                    }
                    return Ok(Expr::In { field, values });
                }
                match self.next() {
                    Some(Token::Op(op)) => Ok(Expr::Compare { field, op, value: self.literal()? }),
                    found => Err(QueryError::Expected("an operator", found)),
                }
            }
            found => Err(QueryError::Expected("a field or `(`", found)),
        }
    }
    fn literal(&mut self) -> Result<Literal, QueryError> {
        match self.next() {
            Some(Token::Number(n)) => Ok(Literal::Number(n)),
            Some(Token::Text(t)) => Ok(Literal::Text(t)),
            Some(Token::Ident(word)) if word == "true" || word == "false" => Ok(Literal::Bool(word == "true")),
            found => Err(QueryError::Expected("a value", found)),
        }
    }
}
type Row = HashMap<&'static str, Literal>;
impl Expr {
    fn matches(&self, row: &Row) -> Result<bool, QueryError> {
        Ok(match self {
            Expr::And(a, b) => a.matches(row)? && b.matches(row)?,
            Expr::Or(a, b) => a.matches(row)? || b.matches(row)?,
            Expr::Not(inner) => !inner.matches(row)?,
            Expr::In { field, values } => {
                let actual = row.get(field.as_str()).ok_or_else(|| QueryError::UnknownField(field.clone()))?;
                values.contains(actual)
            }
            Expr::Compare { field, op, value } => {
                let actual = row.get(field.as_str()).ok_or_else(|| QueryError::UnknownField(field.clone()))?;
                match (actual, value, *op) {
                    (Literal::Number(a), Literal::Number(b), "<") => a < b,
                    (Literal::Number(a), Literal::Number(b), "<=") => a <= b,
                    (Literal::Number(a), Literal::Number(b), ">") => a > b,
                    (Literal::Number(a), Literal::Number(b), ">=") => a >= b,
                    (Literal::Text(a), Literal::Text(b), "~") => a.to_lowercase().contains(&b.to_lowercase()),
                    (Literal::Text(a), Literal::Text(b), "<") => a < b,
                    (Literal::Text(a), Literal::Text(b), ">") => a > b,
                    (a, b, "=") => a == b,
                    (a, b, "!=") => a != b,
                    _ => return Err(QueryError::TypeMismatch { field: field.clone(), op: *op }),
                }
            }
        })
    }
}
fn rows() -> Vec<Row> {
    let people = [
        ("Ada Lovelace", 36.0, "London", true),
        ("Björn Ångström", 52.0, "Göteborg", false),
        ("Chloé Dupont", 29.0, "Paris", true),
        ("Dmitri Ivanov", 41.5, "Berlin", true),
        ("Élodie Lefèvre", 33.0, "Berlin", false),
        ("Fatima al-Sayed", 47.0, "Zürich", true),
        ("Günther Größe", 61.0, "München", false),
        ("Hiroshi Tanaka", 25.0, "Berlin", true),
    ];
    people
        .into_iter()
        .map(|(name, age, city, active)| {
            HashMap::from([("name", Literal::Text(name.to_string())), ("age", Literal::Number(age)), ("city", Literal::Text(city.to_string())), ("active", Literal::Bool(active))])
        })
        .collect()
}

pub fn run(x: i32) -> String {
    let queries = [
        "age > 30 and (city = 'Berlin' or name ~ 'a')",
        "not active = true or age <= 25",
        "city in ('Berlin', \"Zürich\", 'Paris') and age >= 33 and age < 47.5",
        "name ~ 'É' or name ~ 'ö' OR city ~ 'ÜN'",
        "city != 'Berlin' AND NOT (age > 40 AND active = false)",
        "name > 'D' and name < 'G'",
        "age in (25, 36, 1_000) or name = 'It\\'s'",
        "age > 'old'",
        "salary > 10",
        "age > 30 and",
        "age >> 3",
        "city = 'unterminated",
        "(age > 30",
        "age = 3 # comment",
        "age in (1, 2",
        "age = -41.5e0 or age = -3",
    ];
    let source = queries[x.rem_euclid(queries.len() as i32) as usize];
    let report = Parser::parse(source).and_then(|expr| {
        let mut names = Vec::new();
        for row in rows() {
            if expr.matches(&row)? {
                if let Some(Literal::Text(name)) = row.get("name") {
                    names.push(name.clone());
                }
            }
        }
        Ok(format!("{} rows: {}\n{expr:?}", names.len(), names.join("; ")))
    });
    match report {
        Ok(text) => format!("{source}\n{text}"),
        Err(error) => format!("{source}\nerror: {error}"),
    }
}
