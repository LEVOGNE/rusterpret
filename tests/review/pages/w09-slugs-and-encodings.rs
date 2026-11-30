use std::collections::BTreeMap;
use std::fmt::Write;

struct Slug;
impl Slug {
    fn fold(c: char) -> Option<&'static str> {
        Some(match c {
            'ä' | 'æ' => "ae",
            'ö' | 'ø' | 'œ' => "oe",
            'ü' => "ue",
            'ß' => "ss",
            'à' | 'á' | 'â' | 'ã' | 'å' | 'ā' => "a",
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ę' => "e",
            'ì' | 'í' | 'î' | 'ï' | 'ı' => "i",
            'ò' | 'ó' | 'ô' | 'õ' | 'ō' => "o",
            'ù' | 'ú' | 'û' | 'ū' => "u",
            'ç' | 'ć' | 'č' => "c",
            'ñ' | 'ń' => "n",
            'ś' | 'š' => "s",
            'ź' | 'ż' | 'ž' => "z",
            'ł' => "l",
            'ý' | 'ÿ' => "y",
            'ð' => "d",
            'þ' => "th",
            '&' => "and",
            '@' => "at",
            '€' => "euro",
            _ => return None,
        })
    }
    fn make(title: &str, limit: usize) -> String {
        let mut slug = String::new();
        for c in title.chars().flat_map(char::to_lowercase) {
            if c.is_ascii_alphanumeric() {
                slug.push(c);
            } else if let Some(folded) = Self::fold(c) {
                if c == '&' || c == '@' || c == '€' {
                    if !slug.ends_with('-') && !slug.is_empty() {
                        slug.push('-');
                    }
                    slug.push_str(folded);
                    slug.push('-');
                } else {
                    slug.push_str(folded);
                }
            } else if !slug.ends_with('-') && !slug.is_empty() {
                slug.push('-');
            }
        }
        let trimmed = slug.trim_matches('-');
        match trimmed.char_indices().nth(limit) {
            Some((at, _)) => trimmed[..at].rsplit_once('-').map_or(&trimmed[..at], |(head, _)| head).to_string(),
            None => trimmed.to_string(),
        }
    }
    fn unique(titles: &[&str]) -> Vec<String> {
        let mut seen: BTreeMap<String, u32> = BTreeMap::new();
        titles
            .iter()
            .map(|title| {
                let base = Self::make(title, 40);
                let count = seen.entry(base.clone()).and_modify(|n| *n += 1).or_insert(1);
                if *count == 1 { base } else { format!("{base}-{count}") }
            })
            .collect()
    }
}
struct Html;
impl Html {
    const ENTITIES: [(&'static str, char); 12] = [("amp", '&'), ("lt", '<'), ("gt", '>'), ("quot", '"'), ("apos", '\''), ("nbsp", '\u{a0}'), ("copy", '©'), ("euro", '€'), ("auml", 'ä'), ("ouml", 'ö'), ("uuml", 'ü'), ("szlig", 'ß')];
    fn escape(text: &str) -> String {
        text.chars().fold(String::with_capacity(text.len()), |mut out, c| {
            match c {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                '\'' => out.push_str("&#39;"),
                c if c.is_control() && c != '\n' && c != '\t' => {
                    let _ = write!(out, "&#x{:x};", c as u32);
                }
                c => out.push(c),
            }
            out
        })
    }
    fn unescape(text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(at) = rest.find('&') {
            out.push_str(&rest[..at]);
            rest = &rest[at..];
            let decoded = rest[1..].find(';').filter(|end| *end <= 10).and_then(|end| {
                let name = &rest[1..1 + end];
                let c = if let Some(hex) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
                    u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
                } else if let Some(decimal) = name.strip_prefix('#') {
                    decimal.parse().ok().and_then(char::from_u32)
                } else {
                    Self::ENTITIES.iter().find(|(entity, _)| *entity == name).map(|(_, c)| *c)
                };
                c.map(|c| (c, end + 2))
            });
            match decoded {
                Some((c, used)) => {
                    out.push(c);
                    rest = &rest[used..];
                }
                None => {
                    out.push('&');
                    rest = &rest[1..];
                }
            }
        }
        out + rest
    }
    fn strip_tags(text: &str) -> String {
        let mut out = String::new();
        let mut depth = 0u32;
        for c in text.chars() {
            match c {
                '<' => depth += 1,
                '>' if depth > 0 => depth -= 1,
                c if depth == 0 => out.push(c),
                _ => {}
            }
        }
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}
struct Url;
impl Url {
    fn encode(text: &str) -> String {
        let mut out = String::new();
        for byte in text.bytes() {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
                b' ' => out.push('+'),
                other => {
                    let _ = write!(out, "%{other:02X}");
                }
            }
        }
        out
    }
    fn decode(text: &str) -> Result<String, String> {
        let bytes = text.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut at = 0;
        while at < bytes.len() {
            match bytes[at] {
                b'+' => out.push(b' '),
                b'%' => {
                    let hex = bytes.get(at + 1..at + 3).and_then(|h| std::str::from_utf8(h).ok()).ok_or_else(|| format!("truncated escape at {at}"))?;
                    out.push(u8::from_str_radix(hex, 16).map_err(|e| format!("bad escape %{hex} at {at}: {e}"))?);
                    at += 2;
                }
                other => out.push(other),
            }
            at += 1;
        }
        String::from_utf8(out).map_err(|e| format!("not UTF-8 after {} bytes", e.utf8_error().valid_up_to()))
    }
    fn query(text: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
        let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for pair in text.trim_start_matches('?').split('&').filter(|p| !p.is_empty()) {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            map.entry(Self::decode(key)?).or_default().push(Self::decode(value)?);
        }
        Ok(map)
    }
}
struct Base64;
impl Base64 {
    const TABLE: &'static [u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    fn encode(data: &[u8]) -> String {
        let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
        for chunk in data.chunks(3) {
            let n = chunk.iter().fold(0u32, |n, b| n << 8 | *b as u32) << (8 * (3 - chunk.len()));
            for i in 0..4 {
                if i <= chunk.len() {
                    out.push(Self::TABLE[(n >> (18 - 6 * i) & 63) as usize] as char);
                } else {
                    out.push('=');
                }
            }
        }
        out
    }
    fn decode(text: &str) -> Option<Vec<u8>> {
        let clean: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
        if clean.len() % 4 != 0 {
            return None;
        }
        let mut out = Vec::with_capacity(clean.len() / 4 * 3);
        for chunk in clean.chunks(4) {
            let padding = chunk.iter().rev().take_while(|b| **b == b'=').count();
            if padding > 2 {
                return None;
            }
            let mut n = 0u32;
            for byte in &chunk[..4 - padding] {
                n = n << 6 | Self::TABLE.iter().position(|t| t == byte)? as u32;
            }
            n <<= 6 * padding;
            out.extend_from_slice(&n.to_be_bytes()[1..4 - padding]);
        }
        Some(out)
    }
    fn hex(data: &[u8]) -> String {
        data.iter().map(|b| format!("{b:02x}")).collect()
    }
    fn unhex(text: &str) -> Option<Vec<u8>> {
        (text.len() % 2 == 0).then(|| (0..text.len()).step_by(2).map(|i| text.get(i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok())).collect::<Option<Vec<u8>>>()).flatten()
    }
}

pub fn run(x: i32) -> String {
    let titles = ["Über die Größe von Maßkrügen & Bierfässern", "  Crème brûlée — à la façon de ma grand-mère!  ", "100 % Łódź: żółć, gęślą jaźń", "Ærøskøbing/Þingvellir", "user@example.org pays 5 € (five)", "日本語のタイトル only", "C++ vs. C# vs. F#: a --- comparison", "Über die Größe von Maßkrügen & Bierfässern", "", "A very long title that goes on and on and on until it is finally cut somewhere in the middle of a word", "über die größe von maßkrügen & bierfässern"];
    let samples = ["<a href=\"x?a=1&b=2\">Tom & Jerry's</a>", "plain", "1 < 2 > 0 \u{1}\u{7f} tab\tline\n", "&lt;p&gt;Gr&ouml;&szlig;e &amp; Ma&#223; &#x20AC;5 &copy; &unknown; &#xZZ; & alone &amp", "<p>Some <b>bold</b> and <i>nested <u>tags</u></i>.</p>\n<script>if (a < b) alert(1)</script> tail"];
    let urls = ["name=Zoë+M%C3%BCller&city=K%C3%B6ln&tag=a&tag=b&empty=&flag", "?q=100%25+sure&x=%E6%97%A5%E6%9C%AC", "broken=%zz", "cut=%E6%97", "bad=%ff%fe", "a=1&&b=2&=novalue&a=3"];
    let mut out = String::new();
    match x.rem_euclid(5) {
        0 => {
            for (title, unique) in titles.iter().zip(Slug::unique(&titles)) {
                let _ = writeln!(out, "{:?} -> {:?} / {:?} / {unique:?}", title, Slug::make(title, 60), Slug::make(title, 12 + x.rem_euclid(7) as usize));
            }
        }
        1 => {
            for sample in samples {
                let escaped = Html::escape(sample);
                let _ = writeln!(out, "{escaped}\n  back: {}\n  unescaped: {}\n  text: {}", Html::unescape(&escaped) == sample, Html::unescape(sample), Html::strip_tags(sample));
            }
        }
        2 => {
            for url in urls {
                let _ = writeln!(out, "{url} -> {:?}", Url::query(url));
            }
            for text in ["Zoë Müller & Söhne / 100%", "日本語 😀", "safe-chars_only.~", "", " + "] {
                let encoded = Url::encode(text);
                let _ = writeln!(out, "{text:?} -> {encoded} -> {:?}", Url::decode(&encoded));
            }
        }
        3 => {
            for length in 0..40usize {
                let data: Vec<u8> = (0..length).map(|i| (i * 37 + x as usize * 11) as u8).collect();
                let encoded = Base64::encode(&data);
                let _ = writeln!(out, "{length:>2} {encoded} {} {}", Base64::decode(&encoded).as_deref() == Some(&data[..]), Base64::unhex(&Base64::hex(&data)).as_deref() == Some(&data[..]));
            }
            for text in ["SGVsbG8sIFdlbHQh", "R3LDtsOfZSAmIE1hw58=", "8J+YgA==", "not base64!", "QUJD\nREVG", "QQ=", "===="] {
                let _ = writeln!(out, "{text:?} -> {:?}", Base64::decode(text).map(|d| String::from_utf8_lossy(&d).into_owned()));
            }
        }
        _ => {
            let long = "Größe & <Maß> ".repeat(60 + x.rem_euclid(9) as usize);
            let escaped = Html::escape(&long);
            let encoded = Url::encode(&long);
            let base = Base64::encode(long.as_bytes());
            let _ = write!(out, "{} {} {} {} {} {} {}", escaped.len(), Html::unescape(&escaped) == long, encoded.len(), Url::decode(&encoded).as_deref() == Ok(long.as_str()), base.len(), Base64::decode(&base).is_some_and(|d| d == long.as_bytes()), Slug::make(&long, 50));
        }
    }
    out
}
