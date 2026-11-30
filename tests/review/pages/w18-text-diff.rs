use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::fmt::Write;

#[derive(Debug, Clone, PartialEq)]
enum Change<'a> {
    Same(&'a str),
    Removed(&'a str),
    Added(&'a str),
}
struct Diff;
impl Diff {
    fn lines<'a>(old: &'a str, new: &'a str) -> Vec<Change<'a>> {
        let (a, b): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
        let mut table = vec![vec![0u32; b.len() + 1]; a.len() + 1];
        for i in (0..a.len()).rev() {
            for j in (0..b.len()).rev() {
                table[i][j] = if a[i] == b[j] { table[i + 1][j + 1] + 1 } else { table[i + 1][j].max(table[i][j + 1]) };
            }
        }
        let (mut i, mut j) = (0, 0);
        let mut changes = Vec::new();
        while i < a.len() && j < b.len() {
            if a[i] == b[j] {
                changes.push(Change::Same(a[i]));
                i += 1;
                j += 1;
            } else if table[i + 1][j] >= table[i][j + 1] {
                changes.push(Change::Removed(a[i]));
                i += 1;
            } else {
                changes.push(Change::Added(b[j]));
                j += 1;
            }
        }
        changes.extend(a[i..].iter().map(|l| Change::Removed(l)));
        changes.extend(b[j..].iter().map(|l| Change::Added(l)));
        changes
    }
    fn html(changes: &[Change]) -> String {
        let escape = |t: &str| t.replace('&', "&amp;").replace('<', "&lt;");
        let mut out = String::from("<pre class=\"diff\">\n");
        let (mut old_line, mut new_line) = (0, 0);
        for change in changes {
            let (class, sign, text) = match change {
                Change::Same(t) => { old_line += 1; new_line += 1; ("same", ' ', t) }
                Change::Removed(t) => { old_line += 1; ("del", '-', t) }
                Change::Added(t) => { new_line += 1; ("ins", '+', t) }
            };
            let _ = writeln!(out, "<span class=\"{class}\">{:>3} {:>3} {sign} {}</span>", if sign == '+' { String::new() } else { old_line.to_string() }, if sign == '-' { String::new() } else { new_line.to_string() }, escape(text));
        }
        out + "</pre>"
    }
    fn unified(changes: &[Change], context: usize) -> String {
        let interesting: Vec<usize> = changes.iter().enumerate().filter(|(_, c)| !matches!(c, Change::Same(_))).map(|(i, _)| i).collect();
        let mut out = String::new();
        let mut shown_until = 0;
        for (n, &at) in interesting.iter().enumerate() {
            let from = at.saturating_sub(context).max(shown_until);
            if n == 0 || from > shown_until {
                let _ = writeln!(out, "@@ change {} @@", n + 1);
            }
            let to = (at + context + 1).min(changes.len());
            for change in &changes[from..to] {
                let _ = match change {
                    Change::Same(t) => writeln!(out, "  {t}"),
                    Change::Removed(t) => writeln!(out, "- {t}"),
                    Change::Added(t) => writeln!(out, "+ {t}"),
                };
            }
            shown_until = to;
        }
        out
    }
    fn distance(a: &str, b: &str) -> usize {
        let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
        let mut previous: Vec<usize> = (0..=b.len()).collect();
        for (i, ca) in a.iter().enumerate() {
            let mut current = vec![i + 1];
            for (j, cb) in b.iter().enumerate() {
                current.push((previous[j] + (ca != cb) as usize).min(previous[j + 1] + 1).min(current[j] + 1));
            }
            previous = current;
        }
        previous[b.len()]
    }
    fn similarity(a: &str, b: &str) -> f64 {
        let grams = |text: &str| -> BTreeMap<String, u32> {
            let padded: Vec<char> = format!("  {} ", text.to_lowercase()).chars().collect();
            padded.windows(3).fold(BTreeMap::new(), |mut map, w| {
                *map.entry(w.iter().collect()).or_insert(0) += 1;
                map
            })
        };
        let (ga, gb) = (grams(a), grams(b));
        let shared: u32 = ga.iter().map(|(gram, n)| (*n).min(gb.get(gram).copied().unwrap_or(0))).sum();
        let total: u32 = ga.values().sum::<u32>() + gb.values().sum::<u32>();
        if total == 0 { 1.0 } else { 2.0 * shared as f64 / total as f64 }
    }
    fn search<'a>(needle: &str, candidates: &[&'a str]) -> Vec<(&'a str, usize, f64)> {
        let mut ranked: Vec<(&str, usize, f64)> = candidates.iter().map(|c| (*c, Self::distance(&needle.to_lowercase(), &c.to_lowercase()), Self::similarity(needle, c))).collect();
        ranked.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.1.cmp(&b.1)).then_with(|| a.0.cmp(b.0)));
        ranked.truncate(5);
        ranked
    }
    fn words(old: &str, new: &str) -> String {
        let (a, b): (Vec<&str>, Vec<&str>) = (old.split_whitespace().collect(), new.split_whitespace().collect());
        let prefix = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
        let suffix = a[prefix..].iter().rev().zip(b[prefix..].iter().rev()).take_while(|(x, y)| x == y).count();
        format!("{} [-{}-] {{+{}+}} {}", a[..prefix].join(" "), a[prefix..a.len() - suffix].join(" "), b[prefix..b.len() - suffix].join(" "), a[a.len() - suffix..].join(" ")).trim().to_string()
    }
}

const OLD: &str = "fn main() {\n    let name = \"Welt\";\n    println!(\"Hallo, {name}!\");\n    let x = 1 < 2;\n    // Kommentar\n    for i in 0..3 {\n        work(i);\n    }\n}\n\nfn work(i: u32) {\n    todo!()\n}\n";
const NEW: &str = "fn main() {\n    let name = \"Größe & Maß\";\n    println!(\"Hallo, {name}!\");\n    let x = 1 < 2;\n    for i in 0..5 {\n        work(i);\n        log(i);\n    }\n}\n\n/// Arbeitet.\nfn work(i: u32) {\n    println!(\"{i}\");\n}\n";

pub fn run(x: i32) -> String {
    let cities = ["Berlin", "Bern", "Bremen", "Bergen", "Bielefeld", "Köln", "München", "Münster", "Nürnberg", "Zürich", "Hamburg", "Frankfurt am Main", "Düsseldorf", "Saarbrücken", "Würzburg"];
    match x.rem_euclid(6) {
        0 => Diff::html(&Diff::lines(OLD, NEW)),
        1 => Diff::unified(&Diff::lines(OLD, NEW), x.rem_euclid(4) as usize),
        2 => {
            let rotated: String = NEW.lines().cycle().skip(x.rem_euclid(9) as usize).take(14).map(|l| format!("{l}\n")).collect();
            let (older, newer) = (OLD.repeat(3), NEW.to_string() + &rotated + OLD);
            let changes = Diff::lines(&older, &newer);
            format!("{} same, {} removed, {} added\n{}", changes.iter().filter(|c| matches!(c, Change::Same(_))).count(), changes.iter().filter(|c| matches!(c, Change::Removed(_))).count(), changes.iter().filter(|c| matches!(c, Change::Added(_))).count(), Diff::unified(&changes, 1))
        }
        3 => ["berlin", "Munchen", "nurnberg", "frankfurt", "Koeln", "zurich", "brmen", "", "xyz", "Ham burg", "münchen"].iter().map(|needle| format!("{needle:?}: {}", Diff::search(needle, &cities).iter().map(|(city, distance, score)| format!("{city} ({distance}, {score:.3})")).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join("\n"),
        4 => [("kitten", "sitting"), ("", "abc"), ("Größe", "Grösse"), ("日本語", "日本"), ("flaw", "lawn"), ("same", "same"), ("a", "b"), ("Donaudampfschiff", "Donaudampfschifffahrt")].iter().map(|(a, b)| format!("{a} / {b}: {} {:.4} {}", Diff::distance(a, b), Diff::similarity(a, b), Diff::distance(b, a) == Diff::distance(a, b))).collect::<Vec<_>>().join("\n"),
        _ => [("the quick brown fox jumps", "the quick red fox jumps"), ("a b c", "a b c"), ("eins zwei", "drei vier"), ("start middle end", "start end"), ("", "new text"), ("x y z", "x q r s z")].iter().map(|(a, b)| Diff::words(a, b)).collect::<Vec<_>>().join("\n"),
    }
}
