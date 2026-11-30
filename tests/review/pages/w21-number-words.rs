use std::fmt::Write;

struct Roman;
impl Roman {
    const TABLE: [(u32, &'static str); 13] = [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")];
    fn encode(mut n: u32) -> Option<String> {
        if n == 0 || n > 3999 {
            return None;
        }
        let mut out = String::new();
        for (value, digits) in Self::TABLE {
            while n >= value {
                out.push_str(digits);
                n -= value;
            }
        }
        Some(out)
    }
    fn decode(text: &str) -> Option<u32> {
        let mut rest = text.trim();
        let mut total = 0;
        for (value, digits) in Self::TABLE {
            let mut repeats = 0;
            while let Some(after) = rest.strip_prefix(digits) {
                rest = after;
                total += value;
                repeats += 1;
                if repeats > 3 {
                    return None;
                }
            }
        }
        (rest.is_empty() && total > 0 && Self::encode(total).as_deref() == Some(text.trim())).then_some(total)
    }
}
struct Words;
impl Words {
    const SMALL: [&'static str; 20] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
    const TENS: [&'static str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    const SCALES: [&'static str; 7] = ["", " thousand", " million", " billion", " trillion", " quadrillion", " quintillion"];
    fn hundreds(n: u64) -> String {
        let mut parts = Vec::new();
        if n >= 100 {
            parts.push(format!("{} hundred", Self::SMALL[(n / 100) as usize]));
        }
        match n % 100 {
            0 => {}
            r @ 1..=19 => parts.push(Self::SMALL[r as usize].to_string()),
            r if r % 10 == 0 => parts.push(Self::TENS[(r / 10) as usize].to_string()),
            r => parts.push(format!("{}-{}", Self::TENS[(r / 10) as usize], Self::SMALL[(r % 10) as usize])),
        }
        parts.join(" and ")
    }
    fn cardinal(n: i64) -> String {
        if n == 0 {
            return "zero".to_string();
        }
        let mut groups = Vec::new();
        let mut rest = n.unsigned_abs();
        let mut scale = 0;
        while rest > 0 {
            if rest % 1000 != 0 {
                groups.push(format!("{}{}", Self::hundreds(rest % 1000), Self::SCALES[scale]));
            }
            rest /= 1000;
            scale += 1;
        }
        groups.reverse();
        format!("{}{}", if n < 0 { "minus " } else { "" }, groups.join(", "))
    }
    fn ordinal(n: u64) -> String {
        let suffix = match (n % 10, n % 100) {
            (_, 11..=13) => "th",
            (1, _) => "st",
            (2, _) => "nd",
            (3, _) => "rd",
            _ => "th",
        };
        format!("{n}{suffix}")
    }
}
struct Human;
impl Human {
    fn bytes(n: u64) -> String {
        const UNITS: [&str; 7] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];
        let mut value = n as f64;
        let mut unit = 0;
        while value >= 1024.0 && unit < UNITS.len() - 1 {
            value /= 1024.0;
            unit += 1;
        }
        if unit == 0 { format!("{n} B") } else { format!("{value:.*} {}", if value < 10.0 { 2 } else if value < 100.0 { 1 } else { 0 }, UNITS[unit]) }
    }
    fn duration(seconds: u64) -> String {
        let parts = [(seconds / 86_400, "d"), (seconds / 3600 % 24, "h"), (seconds / 60 % 60, "min"), (seconds % 60, "s")];
        let shown: Vec<String> = parts.iter().skip_while(|(n, _)| *n == 0).take(2).filter(|(n, _)| *n > 0).map(|(n, unit)| format!("{n} {unit}")).collect();
        if shown.is_empty() { "0 s".to_string() } else { shown.join(" ") }
    }
    fn grouped(n: i128, separator: char) -> String {
        let digits = n.unsigned_abs().to_string();
        let mut out = String::with_capacity(digits.len() * 4 / 3 + 1);
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i) % 3 == 0 {
                out.push(separator);
            }
            out.push(c);
        }
        if n < 0 { format!("-{out}") } else { out }
    }
    fn radix(mut n: u128, base: u32) -> String {
        if n == 0 {
            return "0".to_string();
        }
        let mut digits = Vec::new();
        while n > 0 {
            digits.push(char::from_digit((n % base as u128) as u32, base).unwrap_or('?'));
            n /= base as u128;
        }
        digits.iter().rev().collect()
    }
}
struct Big {
    digits: Vec<u32>,
}
impl Big {
    const BASE: u64 = 1_000_000_000;
    fn from(n: u32) -> Big {
        Big { digits: vec![n] }
    }
    fn multiply(&mut self, factor: u32) {
        let mut carry = 0u64;
        for digit in self.digits.iter_mut() {
            let product = *digit as u64 * factor as u64 + carry;
            *digit = (product % Self::BASE) as u32;
            carry = product / Self::BASE;
        }
        while carry > 0 {
            self.digits.push((carry % Self::BASE) as u32);
            carry /= Self::BASE;
        }
    }
    fn add(&mut self, other: &Big) {
        let mut carry = 0u64;
        for i in 0..self.digits.len().max(other.digits.len()) {
            if i == self.digits.len() {
                self.digits.push(0);
            }
            let sum = self.digits[i] as u64 + other.digits.get(i).copied().unwrap_or(0) as u64 + carry;
            self.digits[i] = (sum % Self::BASE) as u32;
            carry = sum / Self::BASE;
        }
        if carry > 0 {
            self.digits.push(carry as u32);
        }
    }
    fn text(&self) -> String {
        let mut out = self.digits.last().map_or(String::new(), |d| d.to_string());
        for digit in self.digits.iter().rev().skip(1) {
            let _ = write!(out, "{digit:09}");
        }
        out
    }
}
fn primes(limit: usize) -> Vec<usize> {
    let mut sieve = vec![true; limit + 1];
    sieve[0] = false;
    if limit >= 1 {
        sieve[1] = false;
    }
    let mut i = 2;
    while i * i <= limit {
        if sieve[i] {
            (i * i..=limit).step_by(i).for_each(|multiple| sieve[multiple] = false);
        }
        i += 1;
    }
    sieve.iter().enumerate().filter(|(_, is_prime)| **is_prime).map(|(n, _)| n).collect()
}

pub fn run(x: i32) -> String {
    let mut out = String::new();
    match x.rem_euclid(6) {
        0 => {
            for n in [1, 4, 9, 14, 40, 90, 400, 1994, 2024, 3888, 3999, 0, 4000, x.unsigned_abs() % 4000] {
                let roman = Roman::encode(n);
                let _ = writeln!(out, "{n}: {roman:?} -> {:?}", roman.as_deref().and_then(Roman::decode));
            }
            let _ = writeln!(out, "{:?}", ["XLII", "IIII", "IC", "MMXXIV", "", "mcm", " XIV ", "VX", "MMMM"].map(Roman::decode));
        }
        1 => {
            for n in [0, 1, 11, 19, 20, 21, 99, 100, 101, 110, 999, 1000, 1001, 12_345, 1_000_000, 1_000_001, 987_654_321, i64::MAX, i64::MIN, -42, x as i64 * 1_000_003] {
                let _ = writeln!(out, "{}: {}", Human::grouped(n as i128, ','), Words::cardinal(n));
            }
        }
        2 => {
            let _ = writeln!(out, "{}", (0..=125u64).map(Words::ordinal).collect::<Vec<_>>().join(" "));
            for n in [0, 1, 1023, 1024, 1536, 10_240, 1_048_576, 123_456_789, u32::MAX as u64, 1 << 40, u64::MAX, x.unsigned_abs() as u64 * 4099] {
                let _ = writeln!(out, "{n} = {} = {}", Human::bytes(n), Human::duration(n / 1000));
            }
        }
        3 => {
            for n in [0u128, 1, 255, 256, 65_535, 1_000_000, u64::MAX as u128, u128::MAX, x.unsigned_abs() as u128 * 0x1_0000_0001] {
                let _ = writeln!(out, "{} | {} | {} | {} | {} | {}", Human::grouped(n as i128, '.'), Human::radix(n, 2), Human::radix(n, 8), Human::radix(n, 16), Human::radix(n, 36), Human::radix(n, 7));
            }
        }
        4 => {
            let mut factorial = Big::from(1);
            let mut previous = Big::from(0);
            let mut fibonacci = Big::from(1);
            for n in 1..=(60 + x.rem_euclid(200) as u32) {
                factorial.multiply(n);
                let current = Big { digits: fibonacci.digits.clone() };
                fibonacci.add(&previous);
                previous = current;
            }
            let text = factorial.text();
            let _ = write!(out, "{} digits, digit sum {}, {}…{}\nfibonacci {}\n2^200 = {}", text.len(), text.bytes().map(|b| (b - b'0') as u32).sum::<u32>(), &text[..12], &text[text.len() - 12..], fibonacci.text(), { let mut power = Big::from(1); (0..200).for_each(|_| power.multiply(2)); power.text() });
        }
        _ => {
            let list = primes(2000 + x.rem_euclid(50_000) as usize);
            let twins = list.windows(2).filter(|w| w[1] - w[0] == 2).count();
            let gap = list.windows(2).map(|w| (w[1] - w[0], w[0])).max();
            let _ = write!(out, "{} primes, last {:?}, {twins} twin pairs, largest gap {gap:?}, sum {}, {:?}", list.len(), list.last(), list.iter().sum::<usize>(), list.iter().rev().take(5).collect::<Vec<_>>());
        }
    }
    out
}
