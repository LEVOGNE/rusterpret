use std::borrow::Cow;
use std::fmt::Write;

fn show<T: std::fmt::Debug>(out: &mut String, label: &str, value: T) {
    let _ = writeln!(out, "{label}: {value:?}");
}
fn sample(kind: i32) -> String {
    let base = match kind {
        0 => "  The quick brown fox — jumps over the lazy dog.\tÄpfel, Öl & Übermut: 3 × 4 = 12; naïve café № 5.\r\n",
        1 => "ΑΒΓΔ αβγδ ΣΊΣΥΦΟΣ σίσυφος ὈΔΥΣΣΕΎΣ; İstanbul ığdır DİYARBAKIR; ǅ ǆ ß ẞ ﬁ ﬂ ŉ ǰ ΐ ԥ Ꙁ ａｂｃ ＡＢＣ\n",
        2 => "line one\nline two\r\nline three\rstill three\n\nlast without newline",
        3 => "日本語のテキスト。全角スペース　と half-width ｶﾀｶﾅ、emoji 😀👨‍👩‍👧 and flags 🇩🇪🇯🇵, math 𝔸𝕓𝕔 ∑∏√.\u{2028}next",
        _ => "",
    };
    base.repeat(if kind == 4 { 0 } else { 5 })
}

pub fn run(x: i32) -> String {
    let text = sample(x.rem_euclid(5));
    let t = text.as_str();
    let mut out = String::new();
    show(&mut out, "len", (t.len(), t.chars().count(), t.is_empty(), t.is_ascii()));
    show(&mut out, "trim", (t.trim().len(), t.trim_start().len(), t.trim_end().len(), t.trim_ascii().len()));
    show(&mut out, "trim_matches", t.trim_matches(|c: char| !c.is_alphanumeric()).len());
    show(&mut out, "trim_start_matches", t.trim_start_matches(' ').trim_start_matches("The").len());
    show(&mut out, "trim_end_matches", t.trim_end_matches(['\n', '\r', '.']).len());
    show(&mut out, "to_uppercase", t.to_uppercase());
    show(&mut out, "to_lowercase", t.to_lowercase());
    show(&mut out, "to_ascii_uppercase", t.to_ascii_uppercase().len());
    show(&mut out, "to_ascii_lowercase", t.to_ascii_lowercase() == t.to_lowercase());
    show(&mut out, "eq_ignore_ascii_case", t.eq_ignore_ascii_case(&t.to_ascii_uppercase()));
    show(&mut out, "lines", t.lines().map(str::len).collect::<Vec<_>>());
    show(&mut out, "lines rev", t.lines().rev().take(3).collect::<Vec<_>>());
    show(&mut out, "split_whitespace", t.split_whitespace().count());
    show(&mut out, "split_whitespace last", t.split_whitespace().next_back());
    show(&mut out, "split_ascii_whitespace", t.split_ascii_whitespace().map(str::len).max());
    show(&mut out, "words longest", t.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).max_by_key(|w| w.chars().count()));
    show(&mut out, "split str", t.split(", ").count());
    show(&mut out, "rsplit", t.rsplit(' ').take(4).collect::<Vec<_>>());
    show(&mut out, "splitn", t.splitn(4, ' ').map(str::len).collect::<Vec<_>>());
    show(&mut out, "rsplitn", t.rsplitn(3, ['.', '。']).map(str::len).collect::<Vec<_>>());
    show(&mut out, "split_terminator", t.split_terminator('\n').count());
    show(&mut out, "split_inclusive", t.split_inclusive(['.', '\n']).map(str::len).collect::<Vec<_>>());
    show(&mut out, "split_once", t.split_once(": ").map(|(a, b)| (a.len(), b.len())));
    show(&mut out, "rsplit_once", t.rsplit_once(' ').map(|(a, b)| (a.len(), b)));
    show(&mut out, "split_at", t.char_indices().nth(7).map(|(i, _)| t.split_at(i)).map(|(a, b)| (a, b.len())));
    show(&mut out, "split_at_checked", (t.split_at_checked(1).is_some(), t.split_at_checked(3).is_some(), t.split_at_checked(t.len() + 1).is_some()));
    show(&mut out, "get", (t.get(0..4), t.get(1..3), t.get(2..), t.get(..t.len().min(5)), t.get(5..2)));
    show(&mut out, "is_char_boundary", (0..t.len().min(40)).filter(|i| !t.is_char_boundary(*i)).collect::<Vec<_>>());
    show(&mut out, "floor/ceil boundary", (0..t.len().min(12)).map(|i| (t.floor_char_boundary(i), t.ceil_char_boundary(i))).collect::<Vec<_>>());
    show(&mut out, "char_indices", t.char_indices().filter(|(_, c)| c.len_utf8() > 2).take(6).collect::<Vec<_>>());
    show(&mut out, "chars rev", t.chars().rev().take(12).collect::<String>());
    show(&mut out, "bytes", t.bytes().map(|b| b as u64).sum::<u64>());
    show(&mut out, "bytes rev", t.bytes().rev().position(|b| b == b' '));
    show(&mut out, "find char", (t.find('o'), t.find('ß'), t.find('😀'), t.rfind('e'), t.find(char::is_whitespace), t.rfind(char::is_numeric)));
    show(&mut out, "find str", (t.find("fox"), t.find("Σ"), t.rfind("ne"), t.find(""), t.rfind(""), t.find("zzz")));
    show(&mut out, "contains", (t.contains("lazy"), t.contains("日本"), t.contains('×'), t.contains(char::is_uppercase), t.contains(&['q', 'ｂ'][..]), t.contains("")));
    show(&mut out, "starts/ends", (t.starts_with("  The"), t.starts_with(char::is_alphabetic), t.ends_with('\n'), t.ends_with("line"), t.starts_with(""), t.ends_with(['x', '.', 't'])));
    show(&mut out, "strip", (t.strip_prefix("  ").map(str::len), t.strip_suffix("\r\n").map(str::len), t.strip_prefix('Α').map(str::len), t.strip_suffix(char::is_whitespace).map(str::len)));
    show(&mut out, "matches", (t.matches("o").count(), t.matches(char::is_uppercase).count(), t.rmatches("the").count(), t.matches(|c: char| c.is_ascii_digit()).collect::<String>()));
    show(&mut out, "match_indices", t.match_indices("er").take(5).collect::<Vec<_>>());
    show(&mut out, "rmatch_indices", t.rmatch_indices(char::is_uppercase).take(5).collect::<Vec<_>>());
    show(&mut out, "replace", t.replace("o", "0").replace(' ', "_").replace(char::is_uppercase, "^").len());
    show(&mut out, "replacen", t.replacen("e", "E", 3).chars().take(30).collect::<String>());
    show(&mut out, "repeat", t.repeat(2).len());
    show(&mut out, "escape_debug", t.escape_debug().take(80).collect::<String>());
    show(&mut out, "escape_default", t.escape_default().take(80).collect::<String>());
    show(&mut out, "escape_unicode", t.escape_unicode().take(40).collect::<String>());
    show(&mut out, "encode_utf16", (t.encode_utf16().count(), t.encode_utf16().filter(|u| (0xd800..0xe000).contains(u)).count()));
    show(&mut out, "cmp", (t.cmp(&t.to_lowercase()), t < "a", t.partial_cmp("The"), t == t.to_string(), t.to_string() == t, t.eq(t)));
    show(&mut out, "min max chars", (t.chars().min(), t.chars().max(), t.chars().filter(|c| !c.is_ascii()).count()));
    show(&mut out, "parse", (t.trim().parse::<i32>().is_err(), t.split(' ').filter_map(|w| w.parse::<u8>().ok()).collect::<Vec<_>>()));
    show(&mut out, "char_indices rev nth", t.char_indices().rev().nth(3));
    show(&mut out, "char classes", (
        t.chars().filter(|c| c.is_alphabetic()).count(),
        t.chars().filter(|c| c.is_numeric()).count(),
        t.chars().filter(|c| c.is_whitespace()).count(),
        t.chars().filter(|c| c.is_uppercase()).count(),
        t.chars().filter(|c| c.is_lowercase()).count(),
        t.chars().filter(|c| c.is_control()).count(),
        t.chars().filter(|c| c.is_ascii_punctuation()).count(),
        t.chars().filter(|c| c.is_alphanumeric()).count(),
    ));
    let cow: Cow<str> = if t.contains('\t') { Cow::Owned(t.replace('\t', "    ")) } else { Cow::Borrowed(t) };
    show(&mut out, "cow", (matches!(cow, Cow::Owned(_)), cow.len(), cow.as_ref() == t, cow.clone().into_owned().len()));
    let mut owned = text.clone();
    owned.make_ascii_uppercase();
    show(&mut out, "make_ascii_uppercase", owned.chars().take(20).collect::<String>());
    owned.make_ascii_lowercase();
    show(&mut out, "make_ascii_lowercase", owned == t.to_ascii_lowercase());
    show(&mut out, "char by char upper", t.chars().flat_map(char::to_uppercase).collect::<String>() == t.to_uppercase());
    show(&mut out, "char by char lower", t.chars().flat_map(char::to_lowercase).collect::<String>() == t.to_lowercase());
    show(&mut out, "title", t.split(' ').map(|w| { let mut c = w.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().chain(c.flat_map(char::to_lowercase)).collect()) }).take(12).collect::<Vec<_>>());
    out
}
