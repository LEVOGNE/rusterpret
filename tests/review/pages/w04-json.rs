use std::collections::BTreeMap;
use std::fmt::{self, Write};

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}
#[derive(Debug, PartialEq)]
struct ParseError {
    message: String,
    line: usize,
    column: usize,
}
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at line {}, column {}", self.message, self.line, self.column)
    }
}
impl From<&str> for Json {
    fn from(text: &str) -> Json {
        Json::Text(text.to_string())
    }
}
impl From<f64> for Json {
    fn from(n: f64) -> Json {
        Json::Number(n)
    }
}
impl From<i64> for Json {
    fn from(n: i64) -> Json {
        Json::Number(n as f64)
    }
}
impl From<bool> for Json {
    fn from(b: bool) -> Json {
        Json::Bool(b)
    }
}
impl<T: Into<Json>> From<Vec<T>> for Json {
    fn from(items: Vec<T>) -> Json {
        Json::Array(items.into_iter().map(Into::into).collect())
    }
}
impl<T: Into<Json>> From<Option<T>> for Json {
    fn from(item: Option<T>) -> Json {
        item.map_or(Json::Null, Into::into)
    }
}
impl<const N: usize> From<[(&str, Json); N]> for Json {
    fn from(pairs: [(&str, Json); N]) -> Json {
        Json::Object(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }
}
impl Json {
    fn write_text(out: &mut String, text: &str) {
        out.push('"');
        for c in text.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if (c as u32) < 0x20 => write!(out, "\\u{:04x}", c as u32).unwrap(),
                c => out.push(c),
            }
        }
        out.push('"');
    }
    fn write(&self, out: &mut String, indent: Option<usize>, depth: usize) {
        let newline = |out: &mut String, depth: usize| {
            if let Some(width) = indent {
                out.push('\n');
                out.extend(std::iter::repeat_n(' ', width * depth));
            }
        };
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Number(n) if n.is_finite() => write!(out, "{n}").unwrap(),
            Json::Number(_) => out.push_str("null"),
            Json::Text(text) => Self::write_text(out, text),
            Json::Array(items) if items.is_empty() => out.push_str("[]"),
            Json::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    newline(out, depth + 1);
                    item.write(out, indent, depth + 1);
                }
                newline(out, depth);
                out.push(']');
            }
            Json::Object(map) if map.is_empty() => out.push_str("{}"),
            Json::Object(map) => {
                out.push('{');
                for (i, (key, value)) in map.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    newline(out, depth + 1);
                    Self::write_text(out, key);
                    out.push_str(if indent.is_some() { ": " } else { ":" });
                    value.write(out, indent, depth + 1);
                }
                newline(out, depth);
                out.push('}');
            }
        }
    }
    fn compact(&self) -> String {
        let mut out = String::new();
        self.write(&mut out, None, 0);
        out
    }
    fn pretty(&self) -> String {
        let mut out = String::new();
        self.write(&mut out, Some(2), 0);
        out
    }
    fn pointer(&self, path: &str) -> Option<&Json> {
        path.split('/').skip(1).try_fold(self, |value, part| match value {
            Json::Object(map) => map.get(&part.replace("~1", "/").replace("~0", "~")),
            Json::Array(items) => items.get(part.parse::<usize>().ok()?),
            _ => None,
        })
    }
}
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn parse(source: &'a str) -> Result<Json, ParseError> {
        let mut reader = Reader { bytes: source.as_bytes(), at: 0 };
        let value = reader.value(0)?;
        reader.space();
        if reader.at < reader.bytes.len() { Err(reader.error("unexpected text after the value")) } else { Ok(value) }
    }
    fn error(&self, message: &str) -> ParseError {
        let before = &self.bytes[..self.at.min(self.bytes.len())];
        let line = before.iter().filter(|b| **b == b'\n').count() + 1;
        let column = before.iter().rev().take_while(|b| **b != b'\n').count() + 1;
        ParseError { message: message.to_string(), line, column }
    }
    fn space(&mut self) {
        while self.bytes.get(self.at).is_some_and(|b| b.is_ascii_whitespace()) {
            self.at += 1;
        }
    }
    fn expect(&mut self, word: &str, value: Json) -> Result<Json, ParseError> {
        if self.bytes[self.at..].starts_with(word.as_bytes()) {
            self.at += word.len();
            Ok(value)
        } else {
            Err(self.error("unknown word"))
        }
    }
    fn value(&mut self, depth: usize) -> Result<Json, ParseError> {
        if depth > 40 {
            return Err(self.error("nested too deeply"));
        }
        self.space();
        match self.bytes.get(self.at).copied() {
            None => Err(self.error("unexpected end")),
            Some(b'n') => self.expect("null", Json::Null),
            Some(b't') => self.expect("true", Json::Bool(true)),
            Some(b'f') => self.expect("false", Json::Bool(false)),
            Some(b'"') => self.text().map(Json::Text),
            Some(b'[') => {
                self.at += 1;
                let mut items = Vec::new();
                loop {
                    self.space();
                    if items.is_empty() && self.bytes.get(self.at) == Some(&b']') {
                        break;
                    }
                    items.push(self.value(depth + 1)?);
                    self.space();
                    match self.bytes.get(self.at).copied() {
                        Some(b',') => self.at += 1,
                        Some(b']') => break,
                        _ => return Err(self.error("expected `,` or `]`")),
                    }
                }
                self.at += 1;
                Ok(Json::Array(items))
            }
            Some(b'{') => {
                self.at += 1;
                let mut map = BTreeMap::new();
                loop {
                    self.space();
                    if map.is_empty() && self.bytes.get(self.at) == Some(&b'}') {
                        break;
                    }
                    if self.bytes.get(self.at) != Some(&b'"') {
                        return Err(self.error("expected a key"));
                    }
                    let key = self.text()?;
                    self.space();
                    if self.bytes.get(self.at) != Some(&b':') {
                        return Err(self.error("expected `:`"));
                    }
                    self.at += 1;
                    let value = self.value(depth + 1)?;
                    if map.insert(key, value).is_some() {
                        return Err(self.error("duplicate key"));
                    }
                    self.space();
                    match self.bytes.get(self.at).copied() {
                        Some(b',') => self.at += 1,
                        Some(b'}') => break,
                        _ => return Err(self.error("expected `,` or `}`")),
                    }
                }
                self.at += 1;
                Ok(Json::Object(map))
            }
            Some(b'-' | b'0'..=b'9') => {
                let start = self.at;
                while self.bytes.get(self.at).is_some_and(|b| matches!(*b, b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')) {
                    self.at += 1;
                }
                let text = std::str::from_utf8(&self.bytes[start..self.at]).unwrap_or("");
                text.parse::<f64>().map(Json::Number).map_err(|_| self.error("malformed number"))
            }
            Some(_) => Err(self.error("unexpected character")),
        }
    }
    fn hex4(&mut self) -> Result<u32, ParseError> {
        let digits = self.bytes.get(self.at..self.at + 4).and_then(|d| std::str::from_utf8(d).ok()).ok_or_else(|| self.error("short escape"))?;
        let code = u32::from_str_radix(digits, 16).map_err(|_| self.error("bad escape digits"))?;
        self.at += 4;
        Ok(code)
    }
    fn text(&mut self) -> Result<String, ParseError> {
        self.at += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let byte = *self.bytes.get(self.at).ok_or_else(|| self.error("unterminated string"))?;
            self.at += 1;
            match byte {
                b'"' => break,
                b'\\' => {
                    let escape = *self.bytes.get(self.at).ok_or_else(|| self.error("unterminated escape"))?;
                    self.at += 1;
                    let c = match escape {
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'"' | b'\\' | b'/' => escape as char,
                        b'u' => {
                            let high = self.hex4()?;
                            let code = if (0xd800..0xdc00).contains(&high) && self.bytes[self.at..].starts_with(b"\\u") {
                                self.at += 2;
                                let low = self.hex4()?;
                                0x10000 + ((high - 0xd800) << 10) + (low.wrapping_sub(0xdc00) & 0x3ff)
                            } else {
                                high
                            };
                            char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER)
                        }
                        _ => return Err(self.error("unknown escape")),
                    };
                    out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                }
                0..0x20 => return Err(self.error("control character in a string")),
                other => out.push(other),
            }
        }
        String::from_utf8(out).map_err(|_| self.error("invalid UTF-8"))
    }
}
fn sample(seed: i32) -> Json {
    let order = |id: i64, total: f64, items: Vec<&str>| Json::from([("id", id.into()), ("total", total.into()), ("items", items.into()), ("paid", (id % 2 == 0).into()), ("note", (id % 3 == 0).then_some("gift \"wrapped\"\n\ttab").into())]);
    Json::from([
        ("shop", "Bücher & Café «Zum Löwen»".into()),
        ("open", true.into()),
        ("rating", 4.75.into()),
        ("visits", (seed as i64 * 1_000_003).into()),
        ("orders", vec![order(1, 19.99, vec!["Tee", "Kaffee"]), order(2, 0.1 + 0.2, vec![]), order(3, 1e21, vec!["日本語", "\u{1F600}", "a/b~c"])].into()),
        ("limits", vec![Json::from(f64::MAX), Json::from(5e-324), Json::from(-0.0), Json::from(f64::NAN), Json::from(1.0e15), Json::from(123456789012345680.0)].into()),
        ("empty", Json::from([("list", Json::Array(vec![])), ("map", Json::Object(BTreeMap::new())), ("a/b", Json::Null)])),
        ("control", "\u{1}\u{1f}\u{7f}".into()),
    ])
}

pub fn run(x: i32) -> String {
    let documents = [
        r#"{"a": [1, 2.5, -3e2, 1E-2, 0], "b": {"c": null, "d": [true, false]}, "e": "x\nyé😀\/"}"#,
        "[]",
        "  [ [ ] , { } , [ { \"k\" : [ ] } ] ]  ",
        r#"{"a": 1, "a": 2}"#,
        "[1, 2,\n  3,\n  oops]",
        r#"{"key" 1}"#,
        r#""unterminated"#,
        "[1 2]",
        "{\"deep\": [[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[[1]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]}",
        r#"["\u00zz"]"#,
        "1.5.5",
        r#"{"n": 123456789012345678901234567890, "tiny": 1e-400, "huge": 1e400, "neg": -0}"#,
    ];
    let value = sample(x);
    match x.rem_euclid(16) {
        0 => value.compact(),
        1 => value.pretty(),
        2 => format!("{:?} {:?} {:?} {:?}", value.pointer("/orders/2/items/0"), value.pointer("/empty/a~1b"), value.pointer("/orders/9"), value.pointer("/rating").map(Json::compact)),
        3 => {
            let text = value.pretty();
            let back = Reader::parse(&text);
            format!("{} {}", back.as_ref().is_ok_and(|b| b.compact() == Reader::parse(&value.compact()).map(|v| v.compact()).unwrap_or_default()), back.map(|b| b.compact().len()).unwrap_or(0))
        }
        n => match Reader::parse(documents[(n as usize - 4) % documents.len()]) {
            Ok(parsed) => format!("{}\n{}", parsed.compact(), parsed.pretty()),
            Err(error) => format!("error: {error}"),
        },
    }
}
