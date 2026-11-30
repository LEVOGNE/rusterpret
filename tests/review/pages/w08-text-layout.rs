use std::fmt::Write;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Align {
    Left,
    Right,
    Center,
    Justify,
}
struct Layout {
    width: usize,
}
impl Layout {
    fn display_width(text: &str) -> usize {
        text.chars()
            .map(|c| match c as u32 {
                0x0300..=0x036f | 0x200b..=0x200f | 0xfe00..=0xfe0f => 0,
                0x1100..=0x115f | 0x2e80..=0xa4cf | 0xac00..=0xd7a3 | 0xf900..=0xfaff | 0xff00..=0xff60 | 0x1f300..=0x1faff => 2,
                _ => 1,
            })
            .sum()
    }
    fn wrap(&self, text: &str) -> Vec<String> {
        let mut lines = Vec::new();
        for paragraph in text.split('\n') {
            let mut line = String::new();
            let mut used = 0;
            for word in paragraph.split_whitespace() {
                let mut word = word;
                loop {
                    let width = Self::display_width(word);
                    let needed = if line.is_empty() { width } else { used + 1 + width };
                    if needed <= self.width {
                        if !line.is_empty() {
                            line.push(' ');
                        }
                        line.push_str(word);
                        used = needed;
                        break;
                    }
                    if !line.is_empty() {
                        lines.push(std::mem::take(&mut line));
                        used = 0;
                        continue;
                    }
                    let mut taken = 0;
                    let cut = word.char_indices().find(|(_, c)| {
                        taken += Self::display_width(c.encode_utf8(&mut [0; 4]));
                        taken > self.width.saturating_sub(1)
                    });
                    let at = cut.map_or(word.len(), |(i, _)| i).max(word.chars().next().map_or(0, char::len_utf8));
                    lines.push(format!("{}-", &word[..at]));
                    word = &word[at..];
                    if word.is_empty() {
                        break;
                    }
                }
            }
            lines.push(line);
        }
        lines
    }
    fn pad(&self, line: &str, align: Align, last: bool) -> String {
        let free = self.width.saturating_sub(Self::display_width(line));
        match align {
            Align::Left => format!("{line}{}", " ".repeat(free)),
            Align::Right => format!("{}{line}", " ".repeat(free)),
            Align::Center => format!("{}{line}{}", " ".repeat(free / 2), " ".repeat(free - free / 2)),
            Align::Justify => {
                let words: Vec<&str> = line.split(' ').collect();
                if last || words.len() < 2 {
                    return self.pad(line, Align::Left, true);
                }
                let gaps = words.len() - 1;
                let mut out = String::new();
                for (i, word) in words.iter().enumerate() {
                    out.push_str(word);
                    if i < gaps {
                        out.push_str(&" ".repeat(1 + free / gaps + (i < free % gaps) as usize));
                    }
                }
                out
            }
        }
    }
    fn block(&self, text: &str, align: Align) -> String {
        let lines = self.wrap(text);
        let count = lines.len();
        let mut out = String::new();
        for (i, line) in lines.iter().enumerate() {
            let last = i + 1 == count || lines[i + 1].is_empty() || line.is_empty();
            writeln!(out, "|{}|", self.pad(line, align, last)).unwrap();
        }
        out
    }
    fn truncate(text: &str, width: usize) -> String {
        if Self::display_width(text) <= width {
            return text.to_string();
        }
        let mut used = 0;
        let end = text.char_indices().find(|(_, c)| {
            used += Self::display_width(c.encode_utf8(&mut [0; 4]));
            used > width.saturating_sub(1)
        });
        format!("{}…", text[..end.map_or(text.len(), |(i, _)| i)].trim_end())
    }
    fn table(rows: &[Vec<String>], aligns: &[Align]) -> String {
        let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
        let widths: Vec<usize> = (0..columns).map(|c| rows.iter().filter_map(|r| r.get(c)).map(|cell| Self::display_width(cell)).max().unwrap_or(0)).collect();
        let border = |left: &str, middle: &str, right: &str| format!("{left}{}{right}\n", widths.iter().map(|w| "─".repeat(w + 2)).collect::<Vec<_>>().join(middle));
        let mut out = border("┌", "┬", "┐");
        for (i, row) in rows.iter().enumerate() {
            out.push('│');
            for (c, width) in widths.iter().enumerate() {
                let cell = row.get(c).map_or("", String::as_str);
                let layout = Layout { width: *width };
                let _ = write!(out, " {} │", layout.pad(cell, aligns.get(c).copied().unwrap_or(Align::Left), true));
            }
            out.push('\n');
            if i == 0 {
                out.push_str(&border("├", "┼", "┤"));
            }
        }
        out + &border("└", "┴", "┘")
    }
}

const TEXT: &str = "Die Straßenbahn fährt über die Brücke, während Zoë und François im Café sitzen und über Æsthetik, Größe und Maß diskutieren. Donaudampfschifffahrtsgesellschaftskapitänsmütze ist ein sehr langes Wort.\n\n日本語のテキストは幅が二倍です。 Mixed 文字 and Latin text, emoji 😀🎉 too. Combining: e\u{301}a\u{308}o\u{302} (éäô) and zero\u{200b}width.\nKurz.";

pub fn run(x: i32) -> String {
    let width = 12 + x.rem_euclid(9) as usize * 6;
    let layout = Layout { width };
    match x.rem_euclid(7) {
        0 => layout.block(TEXT, Align::Left),
        1 => layout.block(TEXT, Align::Right),
        2 => layout.block(TEXT, Align::Center),
        3 => layout.block(TEXT, Align::Justify),
        4 => TEXT.split(['.', ',', '\n']).map(str::trim).filter(|s| !s.is_empty()).map(|s| format!("{:>3} {:>3} {:>3} {}", s.len(), s.chars().count(), Layout::display_width(s), Layout::truncate(s, width / 2))).collect::<Vec<_>>().join("\n"),
        5 => {
            let rows: Vec<Vec<String>> = vec![
                vec!["Name".into(), "Stadt".into(), "Betrag".into(), "Notiz".into()],
                vec!["Zoë Müller".into(), "Köln".into(), format!("{:.2}", 1234.5 + x as f64), "—".into()],
                vec!["田中 宏".into(), "東京".into(), format!("{:.2}", 99.999), "日本語 😀".into()],
                vec!["O'Brien".into(), "Baile Átha Cliath".into(), format!("{:.2}", -0.004)],
                vec!["".into(), "x".into(), format!("{:.2}", 1e9 / 3.0), "e\u{301}".into(), "extra".into()],
            ];
            Layout::table(&rows, &[Align::Left, Align::Center, Align::Right, Align::Left])
        }
        _ => {
            let std_padding = ["ab", "日本", "é", "e\u{301}", "😀", ""].iter().map(|s| format!("[{s:<6}|{s:>6}|{s:^6}|{s:*^7}|{s:.1}|{:6.2}]", s)).collect::<Vec<_>>();
            std_padding.join("\n")
        }
    }
}
