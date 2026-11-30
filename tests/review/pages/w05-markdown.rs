use std::borrow::Cow;
use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
enum Block {
    Heading(u8, String),
    Paragraph(String),
    Code { language: Option<String>, lines: Vec<String> },
    List { ordered: bool, items: Vec<String> },
    Quote(Vec<Block>),
    Rule,
    Table { header: Vec<String>, rows: Vec<Vec<String>> },
}
struct Markdown {
    references: BTreeMap<String, String>,
    headings: Vec<(u8, String, String)>,
}
impl Markdown {
    fn escape(text: &str) -> Cow<'_, str> {
        if !text.contains(['&', '<', '>', '"']) {
            return Cow::Borrowed(text);
        }
        let mut out = String::with_capacity(text.len() + 16);
        for c in text.chars() {
            match c {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                other => out.push(other),
            }
        }
        Cow::Owned(out)
    }
    fn slug(text: &str) -> String {
        let lowered = text.to_lowercase();
        let mut slug = String::new();
        for c in lowered.chars() {
            match c {
                'ä' => slug.push_str("ae"),
                'ö' => slug.push_str("oe"),
                'ü' => slug.push_str("ue"),
                'ß' => slug.push_str("ss"),
                c if c.is_alphanumeric() => slug.push(c),
                _ if !slug.ends_with('-') && !slug.is_empty() => slug.push('-'),
                _ => {}
            }
        }
        slug.trim_end_matches('-').to_string()
    }
    fn blocks(&mut self, lines: &[&str]) -> Vec<Block> {
        let mut blocks = Vec::new();
        let mut at = 0;
        while at < lines.len() {
            let line = lines[at];
            let trimmed = line.trim();
            if trimmed.is_empty() {
                at += 1;
            } else if let Some(rest) = trimmed.strip_prefix("```") {
                let language = Some(rest.trim().to_string()).filter(|l| !l.is_empty());
                let end = lines[at + 1..].iter().position(|l| l.trim() == "```").map_or(lines.len(), |p| at + 1 + p);
                blocks.push(Block::Code { language, lines: lines[at + 1..end].iter().map(|l| l.to_string()).collect() });
                at = end + 1;
            } else if trimmed.starts_with('#') {
                let level = trimmed.chars().take_while(|c| *c == '#').count().min(6) as u8;
                let title = trimmed.trim_start_matches('#').trim().trim_end_matches('#').trim_end().to_string();
                self.headings.push((level, Self::slug(&title), title.clone()));
                blocks.push(Block::Heading(level, title));
                at += 1;
            } else if trimmed.len() >= 3 && trimmed.chars().all(|c| c == '-' || c == '*' || c == ' ') && trimmed.matches(['-', '*']).count() >= 3 {
                blocks.push(Block::Rule);
                at += 1;
            } else if trimmed.starts_with('>') {
                let end = lines[at..].iter().position(|l| !l.trim_start().starts_with('>')).map_or(lines.len(), |p| at + p);
                let inner: Vec<&str> = lines[at..end].iter().map(|l| l.trim_start().trim_start_matches('>').strip_prefix(' ').unwrap_or_else(|| l.trim_start().trim_start_matches('>'))).collect();
                blocks.push(Block::Quote(self.blocks(&inner)));
                at = end;
            } else if let Some((ordered, _)) = Self::list_item(trimmed) {
                let mut items = Vec::new();
                while at < lines.len() {
                    match Self::list_item(lines[at].trim()) {
                        Some((kind, text)) if kind == ordered => items.push(text.to_string()),
                        None if lines[at].starts_with("  ") && !lines[at].trim().is_empty() => {
                            if let Some(last) = items.last_mut() {
                                last.push(' ');
                                last.push_str(lines[at].trim());
                            }
                        }
                        _ => break,
                    }
                    at += 1;
                }
                blocks.push(Block::List { ordered, items });
            } else if trimmed.starts_with('|') && lines.get(at + 1).is_some_and(|l| l.trim().starts_with("|-") || l.trim().starts_with("| -") || l.trim().starts_with("|:")) {
                let cells = |l: &str| l.trim().trim_matches('|').split('|').map(|c| c.trim().to_string()).collect::<Vec<_>>();
                let end = lines[at..].iter().position(|l| !l.trim().starts_with('|')).map_or(lines.len(), |p| at + p);
                blocks.push(Block::Table { header: cells(line), rows: lines[at + 2..end].iter().map(|l| cells(l)).collect() });
                at = end;
            } else if let Some((label, target)) = trimmed.strip_prefix('[').and_then(|r| r.split_once("]: ")) {
                self.references.insert(label.to_lowercase(), target.trim().to_string());
                at += 1;
            } else {
                let end = lines[at..].iter().position(|l| l.trim().is_empty() || l.trim().starts_with(['#', '>', '`']) || Self::list_item(l.trim()).is_some()).map_or(lines.len(), |p| at + p).max(at + 1);
                blocks.push(Block::Paragraph(lines[at..end].iter().map(|l| l.trim()).collect::<Vec<_>>().join("\n")));
                at = end;
            }
        }
        blocks
    }
    fn list_item(line: &str) -> Option<(bool, &str)> {
        if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")).or_else(|| line.strip_prefix("+ ")) {
            return Some((false, rest));
        }
        let digits = line.bytes().take_while(u8::is_ascii_digit).count();
        (digits > 0).then(|| line[digits..].strip_prefix(". ").or_else(|| line[digits..].strip_prefix(") "))).flatten().map(|rest| (true, rest))
    }
    fn inline(&self, text: &str) -> String {
        let mut out = String::new();
        let mut rest = text;
        while let Some(at) = rest.find(['*', '_', '`', '[', '\\', '<', '&', '>', '"']) {
            out.push_str(&rest[..at]);
            let tail = &rest[at..];
            let marker = tail.chars().next().unwrap_or(' ');
            let double = tail.starts_with("**") || tail.starts_with("__");
            let consumed = match marker {
                '\\' => tail.chars().nth(1).map(|c| {
                    out.push_str(&Self::escape(c.encode_utf8(&mut [0; 4])));
                    1 + c.len_utf8()
                }),
                '`' => tail[1..].find('`').map(|end| {
                    out.push_str(&format!("<code>{}</code>", Self::escape(&tail[1..1 + end])));
                    end + 2
                }),
                '*' | '_' if double => tail[2..].find(&tail[..2]).filter(|end| *end > 0).map(|end| {
                    out.push_str(&format!("<strong>{}</strong>", self.inline(&tail[2..2 + end])));
                    end + 4
                }),
                '*' | '_' => tail[1..].find(marker).filter(|end| *end > 0 && !tail[1..].starts_with(' ')).map(|end| {
                    out.push_str(&format!("<em>{}</em>", self.inline(&tail[1..1 + end])));
                    end + 2
                }),
                '[' => tail.find(']').and_then(|close| {
                    let label = &tail[1..close];
                    let after = &tail[close + 1..];
                    if let Some(inner) = after.strip_prefix('(').and_then(|a| a.split_once(')')).map(|(url, _)| url) {
                        out.push_str(&format!("<a href=\"{}\">{}</a>", Self::escape(inner), self.inline(label)));
                        Some(close + inner.len() + 3)
                    } else {
                        let url = self.references.get(&label.to_lowercase())?;
                        out.push_str(&format!("<a href=\"{}\">{}</a>", Self::escape(url), self.inline(label)));
                        Some(close + 1)
                    }
                }),
                _ => None,
            };
            let consumed = consumed.unwrap_or_else(|| {
                out.push_str(&Self::escape(&tail[..marker.len_utf8()]));
                marker.len_utf8()
            });
            rest = &tail[consumed..];
        }
        out.push_str(rest);
        out
    }
    fn html(&self, blocks: &[Block], out: &mut String) {
        for block in blocks {
            match block {
                Block::Heading(level, title) => out.push_str(&format!("<h{level} id=\"{}\">{}</h{level}>\n", Self::slug(title), self.inline(title))),
                Block::Paragraph(text) => out.push_str(&format!("<p>{}</p>\n", self.inline(text).replace("  \n", "<br>\n"))),
                Block::Code { language, lines } => {
                    let class = language.as_deref().map(|l| format!(" class=\"language-{}\"", Self::escape(l))).unwrap_or_default();
                    out.push_str(&format!("<pre><code{class}>{}</code></pre>\n", Self::escape(&lines.join("\n"))));
                }
                Block::List { ordered, items } => {
                    let tag = if *ordered { "ol" } else { "ul" };
                    out.push_str(&format!("<{tag}>\n"));
                    items.iter().for_each(|item| out.push_str(&format!("  <li>{}</li>\n", self.inline(item))));
                    out.push_str(&format!("</{tag}>\n"));
                }
                Block::Quote(inner) => {
                    out.push_str("<blockquote>\n");
                    self.html(inner, out);
                    out.push_str("</blockquote>\n");
                }
                Block::Rule => out.push_str("<hr>\n"),
                Block::Table { header, rows } => {
                    let row = |cells: &[String], tag: &str| cells.iter().map(|c| format!("<{tag}>{}</{tag}>", self.inline(c))).collect::<String>();
                    out.push_str(&format!("<table>\n<tr>{}</tr>\n", row(header, "th")));
                    rows.iter().for_each(|cells| out.push_str(&format!("<tr>{}</tr>\n", row(cells, "td"))));
                    out.push_str("</table>\n");
                }
            }
        }
    }
    fn convert(source: &str) -> String {
        let mut markdown = Markdown { references: BTreeMap::new(), headings: Vec::new() };
        let lines: Vec<&str> = source.lines().collect();
        let blocks = markdown.blocks(&lines);
        let mut out = String::new();
        if markdown.headings.len() > 2 {
            out.push_str("<nav>\n");
            for (level, slug, title) in &markdown.headings {
                out.push_str(&format!("{}<a href=\"#{slug}\">{}</a>\n", "  ".repeat(*level as usize - 1), Self::escape(title)));
            }
            out.push_str("</nav>\n");
        }
        markdown.html(&blocks, &mut out);
        out
    }
}

const DOCUMENT: &str = "# Über das Projekt — Größe & Maß

Ein *kleiner* Absatz mit **fettem Text**, `Code <b>` und einem [Link](https://example.org/?a=1&b=2).
Zweite Zeile mit einem [Verweis][Ref] und \\*keiner\\* Hervorhebung, 5 * 3 = 15 und a_b_c.
Harter Umbruch davor.

## Liste der Dinge

- Erstens: __wichtig__
- Zweitens mit `code`
  und einer Fortsetzung
- Drittens <script>alert(1)</script>

1. Eins
2. Zwei
3) Drei

> Ein Zitat mit *Betonung*
> über zwei Zeilen
>
> - und einer Liste
> - darin

```rust
fn main() { println!(\"<&>\"); }
```

| Name | Wert |
|------|-----:|
| α    | 1,5  |
| **β** | `2`  |

---

### Schluß

Text nach der Linie. Ünïcödé: 日本語のテキスト, emoji 😀 und \"Anführungszeichen\".

[ref]: https://example.com/verweis
";

pub fn run(x: i32) -> String {
    match x.rem_euclid(6) {
        0 => Markdown::convert(DOCUMENT),
        1 => Markdown::convert(&DOCUMENT.lines().rev().collect::<Vec<_>>().join("\n")),
        2 => Markdown::convert(&DOCUMENT.repeat(4)).len().to_string(),
        3 => Markdown::convert("plain *unclosed and `unclosed and [no link] and **bold only"),
        4 => Markdown::convert(&format!("# {}\n\n{}", "long ".repeat(60), "word *em* ".repeat(80))),
        _ => DOCUMENT.split("\n\n").map(|part| format!("{:?}", Markdown { references: BTreeMap::new(), headings: Vec::new() }.blocks(&part.lines().collect::<Vec<_>>()))).collect::<Vec<_>>().join("\n"),
    }
}
