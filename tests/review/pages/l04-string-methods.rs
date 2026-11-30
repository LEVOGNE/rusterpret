use std::fmt::Write;

fn show<T: std::fmt::Debug>(out: &mut String, label: &str, value: T) {
    let _ = writeln!(out, "{label}: {value:?}");
}
fn digest(text: &str) -> (usize, usize, u64) {
    (text.len(), text.chars().count(), text.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)))
}

pub fn run(x: i32) -> String {
    let seeds = ["Größe und Maß", "the quick brown fox", "日本語 text ünïcödé 😀", "", "a"];
    let seed = seeds[x.rem_euclid(5) as usize];
    let rounds = 40 + x.rem_euclid(7) as usize * 30;
    let mut out = String::new();
    let mut s = String::new();
    for i in 0..rounds {
        s.push_str(seed);
        s.push(char::from_u32(0x41 + (i as u32 * 37) % 0x2000).unwrap_or('?'));
        if i % 3 == 0 {
            s.insert(0, '→');
        }
        if i % 5 == 0 {
            let at = s.char_indices().nth(i).map_or(s.len(), |(at, _)| at);
            s.insert_str(at, "[mid]");
        }
    }
    show(&mut out, "built", (digest(&s), s.capacity() >= s.len()));
    let popped: String = (0..5).filter_map(|_| s.pop()).collect();
    show(&mut out, "pop", (popped, digest(&s)));
    let removed: String = (0..5).map(|i| { let at = s.char_indices().nth(i * 3).map_or(0, |(at, _)| at); s.remove(at) }).collect();
    show(&mut out, "remove", (removed, digest(&s)));
    let cut = s.char_indices().nth(s.chars().count() / 2).map_or(0, |(at, _)| at);
    let tail = s.split_off(cut);
    show(&mut out, "split_off", (digest(&s), digest(&tail)));
    let drained: String = { let end = tail.char_indices().nth(10).map_or(tail.len(), |(at, _)| at); let mut t = tail.clone(); let d: String = t.drain(..end).collect(); s.push_str(&t); d };
    show(&mut out, "drain", (drained, digest(&s)));
    s.retain(|c| c != 'e' && c != '→');
    show(&mut out, "retain", digest(&s));
    let range_end = s.char_indices().nth(6).map_or(s.len(), |(at, _)| at);
    s.replace_range(..range_end, "REPLACED-");
    let middle = s.char_indices().nth(20).map_or(s.len(), |(at, _)| at);
    s.replace_range(middle..middle, "⟨inserted⟩");
    show(&mut out, "replace_range", digest(&s));
    s.truncate(s.char_indices().nth(150).map_or(s.len(), |(at, _)| at));
    show(&mut out, "truncate", digest(&s));
    s.extend(['x', 'y', 'z']);
    s.extend(["ab", "cd"].iter().copied());
    s.extend(vec![String::from("ef"), String::from("gh")]);
    s.extend("ijk".chars().rev());
    s += "lmn";
    s += &String::from("opq");
    let joined = s.clone() + "-" + &tail + "-" + seed;
    show(&mut out, "extend and add", (digest(&s), digest(&joined)));
    show(&mut out, "concat join", (digest(&[seed, "|", &s].concat()), digest(&[seed, &s, "end"].join(", ")), digest(&vec![s.clone(); 3].join("\n"))));
    show(&mut out, "from", (String::from('c'), String::from("str"), String::from_iter(['a', 'b']), String::from_iter(["x", "y"]), "lit".to_owned(), "lit".to_string(), 'c'.to_string(), String::from(Box::<str>::from("boxed"))));
    let bytes = s.clone().into_bytes();
    show(&mut out, "bytes round trip", (bytes.len(), String::from_utf8(bytes.clone()).is_ok(), String::from_utf8_lossy(&bytes[..bytes.len().min(31)]).chars().count()));
    let utf16: Vec<u16> = s.encode_utf16().collect();
    show(&mut out, "utf16", (utf16.len(), String::from_utf16(&utf16).is_ok_and(|b| b == s), String::from_utf16_lossy(&utf16[..utf16.len().min(9)])));
    let boxed: Box<str> = s.clone().into_boxed_str();
    show(&mut out, "boxed", (boxed.len(), boxed.into_string() == s));
    let mut capacity = String::with_capacity(100);
    capacity.push_str("abc");
    capacity.reserve(1000);
    let reserved = capacity.capacity() >= 1003;
    capacity.shrink_to_fit();
    capacity.shrink_to(50);
    capacity.clear();
    show(&mut out, "capacity", (reserved, capacity.is_empty(), capacity.len()));
    let chars: Vec<char> = s.chars().collect();
    show(&mut out, "chars", (chars.len(), chars.iter().collect::<String>() == s, chars.iter().rev().take(5).collect::<String>(), chars.first(), chars.last()));
    show(&mut out, "char_indices", s.char_indices().step_by(17).map(|(i, c)| format!("{i}{c}")).collect::<Vec<_>>());
    show(&mut out, "as_str", (s.as_str().len(), s.as_bytes().len(), s.as_mut_str().len(), &s[..s.char_indices().nth(5).map_or(0, |(at, _)| at)]));
    let mut numbers = String::new();
    for i in 0..60 {
        write!(numbers, "{i},").unwrap();
        if i % 10 == 9 {
            writeln!(numbers).unwrap();
        }
    }
    show(&mut out, "write", digest(&numbers));
    show(&mut out, "format", digest(&format!("{s:?}")));
    show(&mut out, "compare", (s == joined, s < joined, s.cmp(&tail), s.eq_ignore_ascii_case(&s.to_ascii_uppercase()), s.starts_with("REPLACED"), s.as_str() > seed));
    let mut sorted: Vec<String> = s.split(|c: char| c.is_whitespace() || c == ']').map(String::from).filter(|w| !w.is_empty()).collect();
    sorted.sort();
    sorted.dedup();
    show(&mut out, "sorted words", (sorted.len(), sorted.first().cloned(), sorted.last().cloned(), sorted.binary_search(&"und".to_string()).is_ok()));
    let mut lower = sorted.clone();
    lower.sort_by_key(|w| w.to_lowercase());
    show(&mut out, "sort by lowercase", lower.iter().take(4).collect::<Vec<_>>());
    lower.sort_by(|a, b| b.chars().count().cmp(&a.chars().count()).then_with(|| a.cmp(b)));
    show(&mut out, "sort by length", lower.iter().take(3).collect::<Vec<_>>());
    let mut reversed = s.clone();
    reversed = reversed.chars().rev().collect();
    show(&mut out, "reverse twice", reversed.chars().rev().collect::<String>() == s);
    let (letters, others): (String, String) = s.chars().partition(|c| c.is_alphabetic());
    show(&mut out, "partition", (digest(&letters), digest(&others)));
    let mut taken = s.clone();
    let moved = std::mem::take(&mut taken);
    show(&mut out, "take", (taken.is_empty(), moved.len()));
    let leaked: &'static str = Box::leak(moved.into_boxed_str());
    show(&mut out, "leak", leaked.len());
    out
}
