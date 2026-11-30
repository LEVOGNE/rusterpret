use std::fmt::Write;

#[derive(Debug, Clone, PartialEq)]
enum Piece {
    Literal(char),
    Any,
    Class { negated: bool, ranges: Vec<(char, char)> },
    Start,
    End,
    Group(Vec<Vec<Unit>>),
}
#[derive(Debug, Clone, PartialEq)]
struct Unit {
    piece: Piece,
    minimum: usize,
    maximum: Option<usize>,
}
struct Pattern {
    alternatives: Vec<Vec<Unit>>,
}
impl Pattern {
    fn parse(source: &str) -> Result<Pattern, String> {
        let chars: Vec<char> = source.chars().collect();
        let mut at = 0;
        let alternatives = Self::alternatives(&chars, &mut at, 0)?;
        if at < chars.len() { Err(format!("unexpected {:?} at {at}", chars[at])) } else { Ok(Pattern { alternatives }) }
    }
    fn alternatives(chars: &[char], at: &mut usize, depth: usize) -> Result<Vec<Vec<Unit>>, String> {
        let mut alternatives = vec![Vec::new()];
        while let Some(&c) = chars.get(*at) {
            *at += 1;
            let piece = match c {
                ')' if depth > 0 => {
                    *at -= 1;
                    break;
                }
                '|' => {
                    alternatives.push(Vec::new());
                    continue;
                }
                '(' => {
                    let inner = Self::alternatives(chars, at, depth + 1)?;
                    if chars.get(*at) != Some(&')') {
                        return Err("missing )".to_string());
                    }
                    *at += 1;
                    Piece::Group(inner)
                }
                '.' => Piece::Any,
                '^' => Piece::Start,
                '$' => Piece::End,
                '[' => {
                    let negated = chars.get(*at) == Some(&'^');
                    *at += negated as usize;
                    let mut ranges = Vec::new();
                    loop {
                        match chars.get(*at).copied() {
                            None => return Err("missing ]".to_string()),
                            Some(']') if !ranges.is_empty() => break,
                            Some(low) => {
                                *at += 1;
                                if chars.get(*at) == Some(&'-') && chars.get(*at + 1).is_some_and(|c| *c != ']') {
                                    ranges.push((low, chars[*at + 1]));
                                    *at += 2;
                                } else {
                                    ranges.push((low, low));
                                }
                            }
                        }
                    }
                    *at += 1;
                    Piece::Class { negated, ranges }
                }
                '\\' => {
                    let escaped = chars.get(*at).copied().ok_or("pattern ends with \\")?;
                    *at += 1;
                    match escaped {
                        'd' => Piece::Class { negated: false, ranges: vec![('0', '9')] },
                        'w' => Piece::Class { negated: false, ranges: vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_'), ('\u{c0}', '\u{24f}')] },
                        's' => Piece::Class { negated: false, ranges: vec![(' ', ' '), ('\t', '\t'), ('\n', '\n')] },
                        other => Piece::Literal(other),
                    }
                }
                '*' | '+' | '?' | '{' => return Err(format!("nothing to repeat before {c:?}")),
                other => Piece::Literal(other),
            };
            let (minimum, maximum) = match chars.get(*at) {
                Some('*') => (0, None),
                Some('+') => (1, None),
                Some('?') => (0, Some(1)),
                Some('{') => {
                    let close = chars[*at..].iter().position(|c| *c == '}').ok_or("missing }")?;
                    let inner: String = chars[*at + 1..*at + close].iter().collect();
                    let (low, high) = inner.split_once(',').map_or((inner.as_str(), Some(inner.as_str())), |(l, h)| (l, if h.is_empty() { None } else { Some(h) }));
                    let bounds = (low.parse().map_err(|_| format!("bad repeat {inner:?}"))?, high.map(|h| h.parse().map_err(|_| format!("bad repeat {inner:?}"))).transpose()?);
                    *at += close;
                    bounds
                }
                _ => {
                    *at -= 1;
                    (1, Some(1))
                }
            };
            *at += 1;
            if let Some(last) = alternatives.last_mut() {
                last.push(Unit { piece, minimum, maximum });
            }
        }
        Ok(alternatives)
    }
    fn piece_at(piece: &Piece, text: &[char], at: usize, next: &mut dyn FnMut(usize) -> bool) -> bool {
        match piece {
            Piece::Start => at == 0 && next(at),
            Piece::End => at == text.len() && next(at),
            Piece::Group(alternatives) => alternatives.iter().any(|sequence| Self::sequence(sequence, text, at, next)),
            _ => {
                let Some(&c) = text.get(at) else { return false };
                let matched = match piece {
                    Piece::Literal(l) => *l == c,
                    Piece::Any => c != '\n',
                    Piece::Class { negated, ranges } => ranges.iter().any(|(low, high)| (*low..=*high).contains(&c)) != *negated,
                    _ => false,
                };
                matched && next(at + 1)
            }
        }
    }
    fn repeat(unit: &Unit, count: usize, text: &[char], at: usize, next: &mut dyn FnMut(usize) -> bool) -> bool {
        if unit.maximum.is_none_or(|max| count < max) {
            let mut more = |after: usize| after > at && Self::repeat(unit, count + 1, text, after, next);
            if Self::piece_at(&unit.piece, text, at, &mut more) {
                return true;
            }
        }
        count >= unit.minimum && next(at)
    }
    fn sequence(units: &[Unit], text: &[char], at: usize, next: &mut dyn FnMut(usize) -> bool) -> bool {
        match units.split_first() {
            None => next(at),
            Some((unit, rest)) => {
                let mut then = |after: usize| Self::sequence(rest, text, after, next);
                if unit.minimum == 1 && unit.maximum == Some(1) { Self::piece_at(&unit.piece, text, at, &mut then) } else { Self::repeat(unit, 0, text, at, &mut then) }
            }
        }
    }
    fn find(&self, text: &[char], from: usize) -> Option<(usize, usize)> {
        (from..=text.len()).find_map(|start| {
            let mut end = None;
            self.alternatives.iter().any(|sequence| {
                Self::sequence(sequence, text, start, &mut |after| {
                    end = Some(after);
                    true
                })
            });
            end.map(|end| (start, end))
        })
    }
    fn find_all(&self, text: &str) -> Vec<String> {
        let chars: Vec<char> = text.chars().collect();
        let mut found = Vec::new();
        let mut from = 0;
        while let Some((start, end)) = self.find(&chars, from) {
            found.push(chars[start..end].iter().collect());
            from = end.max(start + 1);
        }
        found
    }
    fn highlight(&self, text: &str) -> String {
        let chars: Vec<char> = text.chars().collect();
        let mut out = String::new();
        let mut from = 0;
        while let Some((start, end)) = self.find(&chars, from) {
            out.extend(&chars[from.min(start)..start]);
            if end > start {
                let _ = write!(out, "<mark>{}</mark>", chars[start..end].iter().collect::<String>());
            }
            from = end.max(start + 1);
            if end == start {
                out.extend(chars.get(start));
            }
        }
        out.extend(chars.get(from..).unwrap_or(&[]));
        out
    }
}
fn glob(pattern: &str, name: &str) -> bool {
    let (p, n): (Vec<char>, Vec<char>) = (pattern.chars().collect(), name.chars().collect());
    let (mut pi, mut ni, mut star, mut mark) = (0, 0, None, 0);
    while ni < n.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi].eq_ignore_ascii_case(&n[ni])) {
            pi += 1;
            ni += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ni;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    p[pi..].iter().all(|c| *c == '*')
}

pub fn run(x: i32) -> String {
    let text = "Kontakt: zoe.mueller@example.org, Tel. +49 (0)30 1234-5678 oder 0151/987654; Größe 12,5 cm × 3 cm; Preis 1.299,00 € am 01.06.2024 um 14:30 Uhr. Siehe https://example.org/pfad?a=1&b=2 und http://test.de.\nZweite Zeile: ABC-123, abc_def, ÄÖÜ, 2024-06-01.";
    let patterns = [r"\d+", r"[a-z.]+@[a-z.]+\.[a-z]{2,}", r"\d{2}\.\d{2}\.\d{4}", r"https?://[^ ]+[a-z0-9]", r"(\d+[.,])*\d+ (€|cm)", r"\w+", r"^Kontakt", r"\d$", r"[A-ZÄÖÜ]{3}", r"(ab|cd)+e?", r"Z.*e", r"\+?\d[\d ()/-]{6,}\d", r"x*", r"[^a-zA-Z0-9 ]", r"(a|b|c){2}(_|-)", r"\s\d{2}:\d{2}\s", "(unclosed", "[a-", "*oops", r"a{2,1", r"\"];
    let files = ["index.html", "INDEX.HTM", "style.min.css", "notes.txt", "Größe.TXT", "archive.tar.gz", ".hidden", "a", ""];
    let globs = ["*.html", "*.htm*", "*.min.*", "?", "*", "*.t?t", "index.*", "*.TXT", "**a**", "", "a*b*c", ".*"];
    match x.rem_euclid(3) {
        0 => patterns
            .iter()
            .map(|source| match Pattern::parse(source) {
                Ok(pattern) => {
                    let found = pattern.find_all(text);
                    format!("{source:<34} {} matches: {:?}", found.len(), found.iter().take(8).collect::<Vec<_>>())
                }
                Err(error) => format!("{source:<34} error: {error}"),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        1 => {
            let pattern = Pattern::parse(patterns[(x / 3).rem_euclid(16) as usize]).map_err(|e| e.to_string());
            match pattern {
                Ok(pattern) => format!("{:?}\n{}", pattern.alternatives, pattern.highlight(text)),
                Err(error) => error,
            }
        }
        _ => globs.iter().map(|g| format!("{g:<8} {:?}", files.iter().filter(|f| glob(g, f)).collect::<Vec<_>>())).collect::<Vec<_>>().join("\n"),
    }
}
