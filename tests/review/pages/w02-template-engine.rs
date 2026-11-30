use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Value>),
    Map(BTreeMap<String, Value>),
}
impl Value {
    fn truthy(&self) -> bool {
        match self {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::Number(n) => *n != 0.0,
            Value::Text(t) => !t.is_empty(),
            Value::List(l) => !l.is_empty(),
            Value::Map(m) => !m.is_empty(),
        }
    }
    fn lookup(&self, path: &str) -> Option<&Value> {
        path.split('.').try_fold(self, |value, part| match value {
            Value::Map(map) => map.get(part),
            Value::List(list) => part.parse::<usize>().ok().and_then(|i| list.get(i)),
            _ => None,
        })
    }
}
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Null => Ok(()),
            Value::Bool(b) => write!(f, "{b}"),
            Value::Number(n) if n.fract() == 0.0 && n.abs() < 1e15 => write!(f, "{}", *n as i64),
            Value::Number(n) => write!(f, "{n}"),
            Value::Text(t) => f.write_str(t),
            Value::List(l) => write!(f, "{}", l.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")),
            Value::Map(m) => write!(f, "{{{}}}", m.keys().cloned().collect::<Vec<_>>().join(",")),
        }
    }
}
#[derive(Debug)]
enum Node {
    Text(String),
    Print { path: String, filters: Vec<(String, Option<String>)> },
    If { path: String, negate: bool, then: Vec<Node>, otherwise: Vec<Node> },
    For { name: String, path: String, body: Vec<Node> },
}
#[derive(Debug)]
enum TemplateError {
    Unclosed(usize),
    UnknownTag(String),
    UnexpectedEnd(&'static str),
    UnknownFilter(String),
}
impl fmt::Display for TemplateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TemplateError::Unclosed(at) => write!(f, "tag opened at byte {at} is never closed"),
            TemplateError::UnknownTag(tag) => write!(f, "unknown tag `{tag}`"),
            TemplateError::UnexpectedEnd(what) => write!(f, "template ends inside {what}"),
            TemplateError::UnknownFilter(name) => write!(f, "unknown filter `{name}`"),
        }
    }
}
enum Token<'a> {
    Text(&'a str),
    Print(&'a str),
    Tag(&'a str),
}
struct Template {
    nodes: Vec<Node>,
}
impl Template {
    fn tokens(source: &str) -> Result<Vec<Token<'_>>, TemplateError> {
        let mut tokens = Vec::new();
        let mut rest = source;
        let mut offset = 0;
        while !rest.is_empty() {
            let next = rest.find("{{").into_iter().chain(rest.find("{%")).min();
            let Some(start) = next else {
                tokens.push(Token::Text(rest));
                break;
            };
            if start > 0 {
                tokens.push(Token::Text(&rest[..start]));
            }
            let print = rest[start..].starts_with("{{");
            let close = if print { "}}" } else { "%}" };
            let end = rest[start + 2..].find(close).ok_or(TemplateError::Unclosed(offset + start))?;
            let inner = rest[start + 2..start + 2 + end].trim();
            tokens.push(if print { Token::Print(inner) } else { Token::Tag(inner) });
            offset += start + end + 4;
            rest = &rest[start + end + 4..];
        }
        Ok(tokens)
    }
    fn parse(source: &str) -> Result<Template, TemplateError> {
        let tokens = Self::tokens(source)?;
        let mut position = 0;
        let nodes = Self::block(&tokens, &mut position, &[])?.0;
        Ok(Template { nodes })
    }
    fn block<'a>(tokens: &[Token<'a>], position: &mut usize, ends: &[&'static str]) -> Result<(Vec<Node>, Option<&'a str>), TemplateError> {
        let mut nodes = Vec::new();
        while let Some(token) = tokens.get(*position) {
            *position += 1;
            match token {
                Token::Text(text) => nodes.push(Node::Text((*text).to_string())),
                Token::Print(inner) => {
                    let mut parts = inner.split('|').map(str::trim);
                    let path = parts.next().unwrap_or("").to_string();
                    let filters = parts.map(|f| match f.split_once(':') {
                        Some((name, argument)) => (name.trim().to_string(), Some(argument.trim().trim_matches('"').to_string())),
                        None => (f.to_string(), None),
                    });
                    nodes.push(Node::Print { path, filters: filters.collect() });
                }
                Token::Tag(inner) => {
                    let words: Vec<&str> = inner.split_whitespace().collect();
                    match words.as_slice() {
                        [end] if ends.contains(end) => return Ok((nodes, Some(*end))),
                        ["if", path] | ["if", "not", path] => {
                            let (then, stop) = Self::block(tokens, position, &["else", "endif"])?;
                            let otherwise = if stop == Some("else") { Self::block(tokens, position, &["endif"])?.0 } else { Vec::new() };
                            nodes.push(Node::If { path: path.to_string(), negate: words.len() == 3, then, otherwise });
                        }
                        ["for", name, "in", path] => {
                            let (body, _) = Self::block(tokens, position, &["endfor"])?;
                            nodes.push(Node::For { name: name.to_string(), path: path.to_string(), body });
                        }
                        _ => return Err(TemplateError::UnknownTag(inner.to_string())),
                    }
                }
            }
        }
        if ends.is_empty() { Ok((nodes, None)) } else { Err(TemplateError::UnexpectedEnd(ends[ends.len() - 1])) }
    }
    fn render(&self, context: &Value) -> Result<String, TemplateError> {
        let mut out = String::new();
        Self::render_nodes(&self.nodes, context, &mut Vec::new(), &mut out)?;
        Ok(out)
    }
    fn resolve<'a>(path: &str, context: &'a Value, scopes: &'a [(String, Value)]) -> Option<&'a Value> {
        let (head, tail) = path.split_once('.').map_or((path, None), |(h, t)| (h, Some(t)));
        let base = scopes.iter().rev().find(|(name, _)| name == head).map(|(_, value)| value).or_else(|| context.lookup(head))?;
        match tail {
            Some(tail) => base.lookup(tail),
            None => Some(base),
        }
    }
    fn filter(text: String, name: &str, argument: Option<&str>) -> Result<String, TemplateError> {
        Ok(match name {
            "upper" => text.to_uppercase(),
            "lower" => text.to_lowercase(),
            "trim" => text.trim().to_string(),
            "title" => text.split(' ').map(|w| w.chars().take(1).flat_map(char::to_uppercase).chain(w.chars().skip(1)).collect::<String>()).collect::<Vec<_>>().join(" "),
            "length" => text.chars().count().to_string(),
            "reverse" => text.chars().rev().collect(),
            "escape" => text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"),
            "truncate" => {
                let limit = argument.and_then(|a| a.parse::<usize>().ok()).unwrap_or(10);
                if text.chars().count() > limit { text.chars().take(limit).collect::<String>() + "…" } else { text }
            }
            "default" if text.is_empty() => argument.unwrap_or("").to_string(),
            "default" => text,
            "pad" => format!("{:>1$}", text, argument.and_then(|a| a.parse().ok()).unwrap_or(0)),
            other => return Err(TemplateError::UnknownFilter(other.to_string())),
        })
    }
    fn render_nodes(nodes: &[Node], context: &Value, scopes: &mut Vec<(String, Value)>, out: &mut String) -> Result<(), TemplateError> {
        for node in nodes {
            match node {
                Node::Text(text) => out.push_str(text),
                Node::Print { path, filters } => {
                    let mut text = Self::resolve(path, context, scopes).map(|v| v.to_string()).unwrap_or_default();
                    for (name, argument) in filters {
                        text = Self::filter(text, name, argument.as_deref())?;
                    }
                    out.push_str(&text);
                }
                Node::If { path, negate, then, otherwise } => {
                    let truthy = Self::resolve(path, context, scopes).is_some_and(Value::truthy);
                    Self::render_nodes(if truthy != *negate { then } else { otherwise }, context, scopes, out)?;
                }
                Node::For { name, path, body } => {
                    let items = match Self::resolve(path, context, scopes) {
                        Some(Value::List(items)) => items.clone(),
                        _ => Vec::new(),
                    };
                    let count = items.len();
                    for (index, item) in items.into_iter().enumerate() {
                        let mut meta = BTreeMap::new();
                        meta.insert("index".to_string(), Value::Number(index as f64 + 1.0));
                        meta.insert("first".to_string(), Value::Bool(index == 0));
                        meta.insert("last".to_string(), Value::Bool(index + 1 == count));
                        scopes.push(("loop".to_string(), Value::Map(meta)));
                        scopes.push((name.clone(), item));
                        let result = Self::render_nodes(body, context, scopes, out);
                        scopes.truncate(scopes.len() - 2);
                        result?;
                    }
                }
            }
        }
        Ok(())
    }
}
fn context(seed: i32) -> Value {
    let product = |name: &str, price: f64, tags: &[&str]| {
        Value::Map(BTreeMap::from([
            ("name".to_string(), Value::Text(name.to_string())),
            ("price".to_string(), Value::Number(price)),
            ("tags".to_string(), Value::List(tags.iter().map(|t| Value::Text(t.to_string())).collect())),
            ("stock".to_string(), Value::Number(((seed.unsigned_abs() as usize + name.len()) % 4) as f64)),
        ]))
    };
    Value::Map(BTreeMap::from([
        ("title".to_string(), Value::Text("  Größen & <Preise>  ".to_string())),
        ("user".to_string(), Value::Map(BTreeMap::from([("name".to_string(), Value::Text("élodie de la tour".to_string())), ("admin".to_string(), Value::Bool(seed % 2 == 0))]))),
        ("products".to_string(), Value::List(vec![product("Füllfederhalter", 49.5, &["büro", "geschenk"]), product("Notizbuch A5", 12.0, &[]), product("Tintenfass «Königsblau» 30 ml", 7.25, &["tinte"])])),
        ("empty".to_string(), Value::List(Vec::new())),
        ("count".to_string(), Value::Number(seed as f64)),
        ("missing".to_string(), Value::Null),
    ]))
}

pub fn run(x: i32) -> String {
    let templates = [
        "<h1>{{ title | trim | escape }}</h1>\n<p>Hello {{ user.name | title }}{% if user.admin %} (admin){% else %} (guest){% endif %}!</p>",
        "<ul>\n{% for p in products %}  <li class=\"{% if loop.first %}first{% endif %}{% if loop.last %}last{% endif %}\">{{ loop.index }}. {{ p.name | upper }} — {{ p.price }} €{% if not p.stock %} <em>sold out</em>{% endif %}\n    {% for t in p.tags %}<span>#{{ t }}</span>{% if not loop.last %}, {% endif %}{% endfor %}</li>\n{% endfor %}</ul>",
        "{{ products.0.name | truncate: 6 }} / {{ products.2.name | truncate: 12 | reverse }} / {{ products.1.tags.0 | default: \"keine\" }} / {{ missing | default: \"n/a\" }} / {{ count | pad: 8 }} / {{ products.2.name | length }}",
        "{% for e in empty %}never{% endfor %}{% if empty %}no{% else %}empty list{% endif %} {{ user }} {{ products.9.name }}|{{ title | lower }}|",
        "broken {{ title ",
        "{% if user.admin %}unclosed",
        "{% include other %}",
        "{{ title | shout }}",
    ];
    let source = templates[x.rem_euclid(templates.len() as i32) as usize];
    match Template::parse(source).and_then(|t| t.render(&context(x))) {
        Ok(html) => html,
        Err(error) => format!("template error: {error}"),
    }
}
