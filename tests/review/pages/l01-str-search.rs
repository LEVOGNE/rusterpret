struct Check {
    sum: u64,
    cases: u32,
    wrong: Vec<String>,
}
impl Check {
    fn new() -> Check {
        Check { sum: 0xcbf29ce484222325, cases: 0, wrong: Vec::new() }
    }
    fn note(&mut self, value: u64) {
        self.sum = (self.sum ^ value).wrapping_mul(0x100000001b3);
        self.cases += 1;
    }
    fn same<T: PartialEq + std::fmt::Debug>(&mut self, what: &str, got: T, want: T, encoded: u64) {
        if got != want && self.wrong.len() < 5 {
            self.wrong.push(format!("{what}: got {got:?}, want {want:?}"));
        }
        self.note(encoded);
    }
    fn report(self) -> String {
        format!("{} cases, checksum {:016x}, wrong: {:?}", self.cases, self.sum, self.wrong)
    }
}
struct Text;
impl Text {
    fn make(seed: u32, length: usize, alphabet: &[&str]) -> String {
        let mut state = seed.wrapping_mul(2654435761).wrapping_add(1);
        let mut out = String::new();
        while out.len() < length {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let piece = alphabet[(state >> 16) as usize % alphabet.len()];
            if out.len() + piece.len() > length {
                out.push_str(&"x".repeat(length - out.len()));
            } else {
                out.push_str(piece);
            }
        }
        out
    }
    fn naive_find(haystack: &str, needle: &str) -> Option<usize> {
        let (h, n) = (haystack.as_bytes(), needle.as_bytes());
        if n.len() > h.len() {
            return None;
        }
        (0..=h.len() - n.len()).find(|i| &h[*i..*i + n.len()] == n)
    }
    fn naive_rfind(haystack: &str, needle: &str) -> Option<usize> {
        let (h, n) = (haystack.as_bytes(), needle.as_bytes());
        if n.len() > h.len() {
            return None;
        }
        (0..=h.len() - n.len()).rev().find(|i| &h[*i..*i + n.len()] == n)
    }
    fn naive_count(haystack: &str, needle: &str) -> usize {
        let mut count = 0;
        let mut from = 0;
        while let Some(at) = Self::naive_find(&haystack[from..], needle) {
            count += 1;
            from += at + needle.len();
        }
        count
    }
    fn lengths(part: usize) -> Vec<usize> {
        (0..=70).chain((71..=330).step_by(7)).chain([255, 256, 257, 511, 512, 513, 1000]).enumerate().filter(|(i, _)| i % 12 == part).map(|(_, length)| length).collect()
    }
    fn encode(value: Option<usize>) -> u64 {
        value.map_or(u64::MAX, |v| v as u64)
    }
}

fn strings(check: &mut Check, alphabet: &[&str], seed: u32, part: usize) {
    let needle_lengths = [1usize, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 15, 16, 17, 20, 31, 32, 33, 40, 64, 65];
    for length in Text::lengths(part) {
        let haystack = Text::make(seed + length as u32, length, alphabet);
        for (round, needle_length) in needle_lengths.iter().copied().enumerate() {
            if needle_length > length + 2 {
                continue;
            }
            let start = (length.saturating_sub(needle_length)) * (round % 5) / 4;
            let mut start = start.min(length);
            while !haystack.is_char_boundary(start) {
                start -= 1;
            }
            let mut end = (start + needle_length).min(length);
            while !haystack.is_char_boundary(end) {
                end += 1;
            }
            let present = haystack[start..end].to_string();
            let absent = format!("{}#", &present);
            let shifted = Text::make(seed + 7 + round as u32, needle_length, alphabet);
            for needle in [&present, &absent, &shifted] {
                let found = haystack.find(needle.as_str());
                check.same("find", found, Text::naive_find(&haystack, needle), Text::encode(found));
                let last = haystack.rfind(needle.as_str());
                check.same("rfind", last, Text::naive_rfind(&haystack, needle), Text::encode(last));
                let contained = haystack.contains(needle.as_str());
                check.same("contains", contained, found.is_some(), contained as u64);
                if !needle.is_empty() {
                    let count = haystack.matches(needle.as_str()).count();
                    check.same("matches", count, Text::naive_count(&haystack, needle), count as u64);
                    let pieces = haystack.split(needle.as_str()).count();
                    check.same("split", pieces, count + 1, pieces as u64);
                }
            }
        }
    }
}
fn chars(check: &mut Check, alphabet: &[&str], targets: &[char], seed: u32, part: usize) {
    for length in Text::lengths(part) {
        let haystack = Text::make(seed + length as u32, length, alphabet);
        for target in targets {
            let first = haystack.find(*target);
            let want = haystack.char_indices().find(|(_, c)| c == target).map(|(i, _)| i);
            check.same("find char", first, want, Text::encode(first));
            let last = haystack.rfind(*target);
            let want = haystack.char_indices().filter(|(_, c)| c == target).last().map(|(i, _)| i);
            check.same("rfind char", last, want, Text::encode(last));
            let count = haystack.matches(*target).count();
            check.same("matches char", count, haystack.chars().filter(|c| c == target).count(), count as u64);
            check.same("contains char", haystack.contains(*target), first.is_some(), 1);
            let pieces: Vec<&str> = haystack.split(*target).collect();
            check.same("split char", pieces.len(), count + 1, pieces.iter().map(|p| p.len() as u64).sum());
            let reverse: Vec<&str> = haystack.rsplit(*target).collect();
            check.same("rsplit char", reverse.len(), count + 1, reverse.first().map_or(0, |p| p.len() as u64));
            let trimmed = haystack.trim_matches(*target);
            check.note(trimmed.len() as u64);
            let once = haystack.split_once(*target).map(|(a, b)| (a.len(), b.len()));
            check.same("split_once", once.map(|(a, _)| a), first, once.map_or(0, |(a, b)| (a * 1000 + b) as u64));
        }
        let set = [targets[0], targets[targets.len() - 1]];
        let by_set = haystack.find(set);
        let want = haystack.char_indices().find(|(_, c)| set.contains(c)).map(|(i, _)| i);
        check.same("find set", by_set, want, Text::encode(by_set));
        let by_closure = haystack.rfind(|c: char| c.is_uppercase() || c == targets[0]);
        let want = haystack.char_indices().filter(|(_, c)| c.is_uppercase() || *c == targets[0]).last().map(|(i, _)| i);
        check.same("rfind closure", by_closure, want, Text::encode(by_closure));
    }
}
fn edges(check: &mut Check, alphabet: &[&str], seed: u32, part: usize) {
    for length in Text::lengths(part) {
        let haystack = Text::make(seed + length as u32, length, alphabet);
        for cut in [0, 1, 2, 3, 7, 8, 15, 16, 17, 31, 32, 33, 63, 64, 65, 100, 200] {
            let mut cut = cut.min(length);
            while !haystack.is_char_boundary(cut) {
                cut -= 1;
            }
            let (head, tail) = haystack.split_at(cut);
            check.same("starts_with", haystack.starts_with(head), true, head.len() as u64);
            check.same("ends_with", haystack.ends_with(tail), true, tail.len() as u64);
            check.same("strip_prefix", haystack.strip_prefix(head), Some(tail), 1);
            check.same("strip_suffix", haystack.strip_suffix(tail), Some(head), 2);
            let other = format!("{head}\u{1}");
            check.same("starts_with other", haystack.starts_with(other.as_str()), false, 3);
            check.same("strip other", haystack.strip_suffix(other.as_str()), None, 4);
            let indices: Vec<usize> = haystack.match_indices(alphabet[0]).map(|(i, _)| i).collect();
            let reverse: Vec<usize> = haystack.rmatch_indices(alphabet[0]).map(|(i, _)| i).collect();
            check.same("rmatch_indices", reverse.iter().rev().copied().collect::<Vec<_>>(), indices.clone(), indices.iter().map(|i| *i as u64).sum());
            let limited: Vec<&str> = haystack.splitn(3, alphabet[1]).collect();
            check.same("splitn", limited.concat().len() + (limited.len() - 1) * alphabet[1].len(), haystack.len(), limited.len() as u64);
            let limited: Vec<&str> = haystack.rsplitn(4, alphabet[0]).collect();
            check.same("rsplitn", limited.concat().len() + (limited.len() - 1) * alphabet[0].len(), haystack.len(), limited.len() as u64);
            let replaced = haystack.replace(alphabet[0], "<>");
            check.same("replace", replaced.len(), haystack.len() - indices.len() * alphabet[0].len() + indices.len() * 2, replaced.len() as u64);
            let once = haystack.replacen(alphabet[1], "", 2);
            check.note(once.len() as u64);
            let inclusive: Vec<&str> = haystack.split_inclusive(alphabet[0]).collect();
            check.same("split_inclusive", inclusive.concat(), haystack.clone(), inclusive.len() as u64);
            let terminated = haystack.split_terminator(alphabet[0]).count();
            check.note(terminated as u64);
        }
    }
}

pub fn run(x: i32) -> String {
    let ascii = ["ab", "abc", "a", "b", " ", "ba", "cab", "x"];
    let words = ["the ", "quick ", "brown ", "fox ", "jumps ", "over ", "lazy ", "dog. ", "The ", "\n"];
    let mixed = ["ä", "ö", "日本", "a", "b", " ", "😀", "é", "ab", "ß"];
    let binary = ["a", "a", "a", "a", "a", "a", "a", "b"];
    let mut check = Check::new();
    let part = (x / 10).rem_euclid(12) as usize;
    match x.rem_euclid(10) {
        0 => strings(&mut check, &ascii, 1, part),
        1 => strings(&mut check, &words, 2, part),
        2 => strings(&mut check, &mixed, 3, part),
        3 => strings(&mut check, &binary, 4, part),
        4 => chars(&mut check, &ascii, &['a', 'c', 'x', 'z'], 5, part),
        5 => chars(&mut check, &words, &[' ', 'T', '.', '\n', 'q'], 6, part),
        6 => chars(&mut check, &mixed, &['ä', '本', '😀', 'ß', 'a', 'é', 'z'], 7, part),
        7 => edges(&mut check, &ascii, 8, part),
        8 => edges(&mut check, &words, 9, part),
        _ => edges(&mut check, &mixed, 10, part),
    }
    check.report()
}
