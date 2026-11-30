use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
enum Setting {
    Text(String),
    Integer(i64),
    Decimal(f64),
    Flag(bool),
    List(Vec<Setting>),
    Span(Duration),
    Size(u64),
}
#[derive(Debug, PartialEq)]
struct ConfigError {
    line: usize,
    kind: ErrorKind,
}
#[derive(Debug, PartialEq)]
enum ErrorKind {
    Section(String),
    Assignment(String),
    Duplicate(String),
    Unterminated,
    Reference(String),
    Cycle(String),
}
impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: ", self.line)?;
        match &self.kind {
            ErrorKind::Section(text) => write!(f, "malformed section header {text:?}"),
            ErrorKind::Assignment(text) => write!(f, "expected `key = value`, found {text:?}"),
            ErrorKind::Duplicate(key) => write!(f, "{key} is set twice"),
            ErrorKind::Unterminated => f.write_str("the text is not closed"),
            ErrorKind::Reference(name) => write!(f, "${{{name}}} does not exist"),
            ErrorKind::Cycle(name) => write!(f, "${{{name}}} refers to itself"),
        }
    }
}
struct Config {
    values: BTreeMap<String, (usize, String)>,
}
impl Config {
    fn parse(text: &str) -> Result<Config, ConfigError> {
        let mut values = BTreeMap::new();
        let mut section = String::new();
        let mut lines = text.lines().enumerate().map(|(i, l)| (i + 1, l));
        while let Some((line, raw)) = lines.next() {
            let content = raw.trim();
            if content.is_empty() || content.starts_with(['#', ';']) {
                continue;
            }
            if let Some(header) = content.strip_prefix('[') {
                section = header.strip_suffix(']').map(str::trim).filter(|name| !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '.' || c == '_')).ok_or_else(|| ConfigError { line, kind: ErrorKind::Section(content.to_string()) })?.to_string();
                continue;
            }
            let (key, value) = content.split_once('=').map(|(k, v)| (k.trim(), v.trim())).filter(|(k, _)| !k.is_empty() && !k.contains(' ')).ok_or_else(|| ConfigError { line, kind: ErrorKind::Assignment(content.to_string()) })?;
            let mut value = value.to_string();
            if let Some(opened) = value.strip_prefix("\"\"\"") {
                let mut collected = opened.to_string();
                loop {
                    if let Some(end) = collected.find("\"\"\"") {
                        collected.truncate(end);
                        break;
                    }
                    let (_, next) = lines.next().ok_or(ConfigError { line, kind: ErrorKind::Unterminated })?;
                    collected.push('\n');
                    collected.push_str(next);
                }
                value = collected.trim_matches('\n').to_string();
            } else if value.starts_with('"') {
                value = value.strip_prefix('"').and_then(|v| v.split_once('"')).map(|(inner, _)| inner.replace("\\n", "\n").replace("\\t", "\t")).ok_or(ConfigError { line, kind: ErrorKind::Unterminated })?;
            } else if let Some((before, _)) = value.split_once(" #") {
                value = before.trim_end().to_string();
            }
            let full = if section.is_empty() { key.to_string() } else { format!("{section}.{key}") };
            if values.insert(full.clone(), (line, value)).is_some() {
                return Err(ConfigError { line, kind: ErrorKind::Duplicate(full) });
            }
        }
        Ok(Config { values })
    }
    fn resolve(&self, key: &str, trail: &mut Vec<String>) -> Result<String, ConfigError> {
        let (line, raw) = self.values.get(key).ok_or_else(|| ConfigError { line: 0, kind: ErrorKind::Reference(key.to_string()) })?;
        if trail.iter().any(|seen| seen == key) {
            return Err(ConfigError { line: *line, kind: ErrorKind::Cycle(key.to_string()) });
        }
        trail.push(key.to_string());
        let mut out = String::new();
        let mut rest = raw.as_str();
        while let Some(start) = rest.find("${") {
            out.push_str(&rest[..start]);
            let Some(end) = rest[start..].find('}') else { break };
            let name = &rest[start + 2..start + end];
            let target = if self.values.contains_key(name) { name.to_string() } else { format!("{}.{name}", key.rsplit_once('.').map_or("", |(section, _)| section)) };
            out.push_str(&self.resolve(&target, trail).map_err(|e| ConfigError { line: *line, kind: e.kind })?);
            rest = &rest[start + end + 1..];
        }
        trail.pop();
        Ok(out + rest)
    }
    fn typed(text: &str) -> Setting {
        let lowered = text.to_ascii_lowercase();
        if let Some(inner) = text.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
            return Setting::List(inner.split(',').map(str::trim).filter(|p| !p.is_empty()).map(Self::typed).collect());
        }
        match lowered.as_str() {
            "true" | "yes" | "on" => return Setting::Flag(true),
            "false" | "no" | "off" => return Setting::Flag(false),
            _ => {}
        }
        if let Ok(n) = text.replace('_', "").parse::<i64>() {
            return Setting::Integer(n);
        }
        if let Some(hex) = lowered.strip_prefix("0x").and_then(|h| i64::from_str_radix(h, 16).ok()) {
            return Setting::Integer(hex);
        }
        if let Ok(d) = text.parse::<f64>() {
            return Setting::Decimal(d);
        }
        let split = lowered.find(|c: char| c.is_alphabetic()).unwrap_or(lowered.len());
        let (number, unit) = (lowered[..split].trim(), lowered[split..].trim());
        match (number.parse::<f64>(), unit) {
            (Ok(n), "ms") => Setting::Span(Duration::from_secs_f64(n / 1000.0)),
            (Ok(n), "s") => Setting::Span(Duration::from_secs_f64(n)),
            (Ok(n), "min") => Setting::Span(Duration::from_secs_f64(n * 60.0)),
            (Ok(n), "h") => Setting::Span(Duration::from_secs_f64(n * 3600.0)),
            (Ok(n), "b") => Setting::Size(n as u64),
            (Ok(n), "kb") => Setting::Size((n * 1024.0) as u64),
            (Ok(n), "mb") => Setting::Size((n * 1024.0 * 1024.0) as u64),
            (Ok(n), "gb") => Setting::Size((n * 1024.0 * 1024.0 * 1024.0) as u64),
            _ => Setting::Text(text.to_string()),
        }
    }
    fn report(&self) -> String {
        let mut by_section: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for key in self.values.keys() {
            let (section, name) = key.rsplit_once('.').unwrap_or(("", key));
            let line = match self.resolve(key, &mut Vec::new()) {
                Ok(text) => format!("{name:<14} = {:?}", Self::typed(&text)),
                Err(error) => format!("{name:<14} ! {error}"),
            };
            by_section.entry(section).or_default().push(line);
        }
        by_section.iter().map(|(section, lines)| format!("[{section}]\n  {}", lines.join("\n  "))).collect::<Vec<_>>().join("\n")
    }
}

const GOOD: &str = "# Seite\ntitle = \"Größe & Maß\"\nport = 8_080\ndebug = yes\n\n[server]\nhost = localhost\nurl = http://${host}:${port}/${paths.base}\ntimeout = 2.5 s # Sekunden\nidle = 15min\nmax_body = 1.5 MB\nworkers = 0x10\nratio = 0.75\n\n[paths]\nbase = site\nstatic = ${base}/static\nupload = ${static}/upload\nallowed = [jpg, png, 10, true, 2 kb]\n\n[text]\nwelcome = \"\"\"\nHallo ${title}!\nZweite Zeile.\n\"\"\"\nempty =\nquote = \"with \\\"inner\\\" # not a comment\"\n\n[broken]\nmissing = ${nowhere}\nself = a ${self} b\nloop_a = ${loop_b}\nloop_b = ${loop_a}\nopen = ${never closed\n";

pub fn run(x: i32) -> String {
    let broken = ["[unclosed\nkey = 1", "key value", "a = 1\na = 2", "[s]\ntext = \"open", "x = \"\"\"\nnever closed", "= 5", "[bad name!]", "[]", "two words = 1"];
    match x.rem_euclid(4) {
        0 => Config::parse(GOOD).map_or_else(|e| e.to_string(), |c| c.report()),
        1 => broken.iter().map(|text| format!("{:?}: {}", text, Config::parse(text).map_or_else(|e| e.to_string(), |c| format!("ok, {} values", c.values.len())))).collect::<Vec<_>>().join("\n"),
        2 => ["42", "-7", "1_000_000", "0xff", "3.14", "1e3", "true", "Off", "250ms", "2 h", "1.5gb", "12 parsecs", "[1, [2], a]", "[]", "", "0x", "١٢٣", "NaN", "inf", "9223372036854775808"].iter().map(|text| format!("{text:?} -> {:?}", Config::typed(text))).collect::<Vec<_>>().join("\n"),
        _ => {
            let generated: String = (0..40 + x.rem_euclid(60)).map(|i| format!("[section{}]\nname = item{i}\nnext = ${{section{}.name}}-{i}\nsize = {} kb\n", i, (i + 1) % 40, i * 3)).collect();
            Config::parse(&generated).map_or_else(|e| e.to_string(), |c| { let report = c.report(); format!("{} values, {} bytes\n{}", c.values.len(), report.len(), report.lines().skip(x.rem_euclid(30) as usize).take(8).collect::<Vec<_>>().join("\n")) })
        }
    }
}
