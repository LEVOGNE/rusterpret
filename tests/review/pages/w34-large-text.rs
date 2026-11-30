use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;

fn corpus(seed: u32, words: usize) -> String {
    let stems = ["haus", "baum", "Größe", "maß", "straße", "über", "wasser", "feder", "tinte", "papier", "日本", "café", "naïve", "ZEIT", "Öl", "und", "der", "die", "das", "ein", "x"];
    let endings = ["", "", "", "e", "en", "er", "s", "ung", "lich", "heit"];
    let mut state = seed.wrapping_mul(2654435761).wrapping_add(5);
    let mut next = move |below: usize| {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 9) as usize % below
    };
    let mut text = String::with_capacity(words * 8);
    for i in 0..words {
        text.push_str(stems[next(stems.len())]);
        text.push_str(endings[next(endings.len())]);
        text.push_str(match next(40) {
            0 => ".\n",
            1 => ", ",
            2 => "!\r\n\r\n",
            3 => " — ",
            4 => "\t",
            5 if i % 7 == 0 => "  ",
            _ => " ",
        });
    }
    text
}
fn digest(text: &str) -> u64 {
    text.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

pub fn run(x: i32) -> String {
    let words = [50usize, 1000, 2500, 4000][x.rem_euclid(4) as usize];
    let text = corpus(x as u32 / 4, words);
    let mut out = String::new();
    let _ = writeln!(out, "{} bytes, {} chars, {} lines, {} paragraphs, digest {:016x}", text.len(), text.chars().count(), text.lines().count(), text.split("\r\n\r\n").count(), digest(&text));
    let tokens: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let mut frequency: HashMap<String, usize> = HashMap::new();
    for token in &tokens {
        *frequency.entry(token.to_lowercase()).or_insert(0) += 1;
    }
    let mut ranked: Vec<(&String, &usize)> = frequency.iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    let _ = writeln!(out, "{} tokens, {} distinct; top {:?}", tokens.len(), frequency.len(), ranked.iter().take(6).collect::<Vec<_>>());
    let mut by_length: BTreeMap<usize, HashSet<&str>> = BTreeMap::new();
    for token in &tokens {
        by_length.entry(token.chars().count()).or_default().insert(token);
    }
    let _ = writeln!(out, "lengths {:?}", by_length.iter().map(|(length, set)| (*length, set.len())).collect::<Vec<_>>());
    for needle in ["haus", "Größe", "straßen", "日本e", "der die", "und\t", ".\n", "!\r\n\r\n", " — ", "zzz", "x x x", "ZEITlich über", "é", "ß"] {
        let first = text.find(needle);
        let last = text.rfind(needle);
        let count = text.matches(needle).count();
        let _ = writeln!(out, "{needle:?}: {} {first:?} {last:?} {count} {}", text.contains(needle), text.split(needle).count() == count + 1);
    }
    let upper = text.to_uppercase();
    let lower = text.to_lowercase();
    let replaced = text.replace("ß", "ss").replace("\r\n", "\n").replace(char::is_whitespace, " ");
    let _ = writeln!(out, "upper {} {:016x}; lower {} {:016x}; replaced {} {:016x}; ascii {} {}", upper.len(), digest(&upper), lower.len(), digest(&lower), replaced.len(), digest(&replaced), text.is_ascii(), replaced.to_ascii_uppercase().is_ascii());
    let mut sorted: Vec<&str> = tokens.clone();
    sorted.sort_unstable();
    sorted.dedup();
    let caseless: Vec<String> = { let mut list: Vec<String> = sorted.iter().map(|w| w.to_lowercase()).collect(); list.sort(); list.dedup(); list };
    let _ = writeln!(out, "sorted {} / {}: {:?} … {:?}; found {:?} {:?}", sorted.len(), caseless.len(), &sorted[..sorted.len().min(4)], &sorted[sorted.len().saturating_sub(3)..], sorted.binary_search(&"papier"), caseless.binary_search_by(|w| w.as_str().cmp("größe")));
    let longest_line = text.lines().max_by_key(|l| l.chars().count()).unwrap_or("");
    let trimmed: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let rejoined = trimmed.join("\n");
    let _ = writeln!(out, "longest line {} chars; {} non-empty lines; rejoined {} {:016x}; reversed lines digest {:016x}", longest_line.chars().count(), trimmed.len(), rejoined.len(), digest(&rejoined), digest(&text.lines().rev().collect::<Vec<_>>().concat()));
    let capitalised: String = text.split(' ').map(|w| { let mut c = w.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str()) }).collect::<Vec<_>>().join(" ");
    let reversed: String = text.chars().rev().collect();
    let squeezed: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let _ = writeln!(out, "capitalised {:016x}; reversed {:016x} {}; squeezed {} {:016x}", digest(&capitalised), digest(&reversed), reversed.chars().rev().eq(text.chars()), squeezed.len(), digest(&squeezed));
    let positions: Vec<usize> = text.match_indices("über").map(|(i, _)| i).collect();
    let boundaries = text.char_indices().filter(|(_, c)| c.len_utf8() > 1).count();
    let utf16 = text.encode_utf16().count();
    let bytes_back = String::from_utf8(text.clone().into_bytes()).is_ok_and(|b| b == text);
    let _ = writeln!(out, "über at {:?}… ({}), {boundaries} multi-byte chars, {utf16} utf16 units, round trip {bytes_back}, lossy equal {}", &positions[..positions.len().min(5)], positions.len(), String::from_utf8_lossy(text.as_bytes()) == text);
    let escaped = text.replace('&', "&amp;").replace('<', "&lt;");
    let wrapped: Vec<String> = squeezed.split(' ').fold(vec![String::new()], |mut lines, word| {
        if lines.last().is_some_and(|l| l.chars().count() + word.chars().count() > 78) {
            lines.push(String::new());
        }
        if let Some(line) = lines.last_mut() {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        lines
    });
    let _ = writeln!(out, "escaped {}, wrapped into {} lines, widest {}, last {:?}", escaped.len(), wrapped.len(), wrapped.iter().map(|l| l.chars().count()).max().unwrap_or(0), wrapped.last().map(|l| l.chars().take(30).collect::<String>()));
    out
}
