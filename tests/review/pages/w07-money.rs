use std::collections::BTreeMap;
use std::fmt;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Mul, Neg, Sub};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
struct Money {
    cents: i64,
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum Rounding {
    HalfUp,
    HalfEven,
    Down,
    Up,
}
#[derive(Debug, PartialEq)]
enum MoneyError {
    Empty,
    Malformed(String),
    TooManyDecimals(usize),
    Overflow,
}
impl fmt::Display for MoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MoneyError::Empty => f.write_str("no amount given"),
            MoneyError::Malformed(text) => write!(f, "cannot read `{text}` as an amount"),
            MoneyError::TooManyDecimals(n) => write!(f, "{n} decimals, at most 2 allowed"),
            MoneyError::Overflow => f.write_str("the amount is too large"),
        }
    }
}
impl Money {
    fn divide(numerator: i128, denominator: i128, rounding: Rounding) -> i128 {
        let quotient = numerator.div_euclid(denominator);
        let remainder = numerator.rem_euclid(denominator);
        let twice = remainder * 2;
        let up = match rounding {
            Rounding::Down => numerator < 0 && remainder != 0 && false,
            Rounding::Up => remainder != 0,
            Rounding::HalfUp => twice >= denominator,
            Rounding::HalfEven => twice > denominator || (twice == denominator && quotient % 2 != 0),
        };
        quotient + up as i128
    }
    fn percent(self, basis_points: i64, rounding: Rounding) -> Money {
        Money { cents: Self::divide(self.cents as i128 * basis_points as i128, 10_000, rounding) as i64 }
    }
    fn split(self, parts: usize) -> Vec<Money> {
        let base = self.cents.div_euclid(parts as i64);
        let extra = self.cents.rem_euclid(parts as i64) as usize;
        (0..parts).map(|i| Money { cents: base + (i < extra) as i64 }).collect()
    }
    fn allocate(self, weights: &[u32]) -> Vec<Money> {
        let total: u64 = weights.iter().map(|w| *w as u64).sum();
        let mut shares: Vec<Money> = weights.iter().map(|w| Money { cents: (self.cents as i128 * *w as i128).div_euclid(total as i128) as i64 }).collect();
        let mut left = self.cents - shares.iter().map(|m| m.cents).sum::<i64>();
        let mut order: Vec<usize> = (0..weights.len()).collect();
        order.sort_by_key(|i| std::cmp::Reverse(((self.cents as i128 * weights[*i] as i128).rem_euclid(total as i128), weights[*i])));
        for index in order.into_iter().cycle() {
            if left == 0 {
                break;
            }
            shares[index].cents += 1;
            left -= 1;
        }
        shares
    }
    fn words(self) -> String {
        const ONES: [&str; 20] = ["null", "ein", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun", "zehn", "elf", "zwölf", "dreizehn", "vierzehn", "fünfzehn", "sechzehn", "siebzehn", "achtzehn", "neunzehn"];
        const TENS: [&str; 10] = ["", "", "zwanzig", "dreißig", "vierzig", "fünfzig", "sechzig", "siebzig", "achtzig", "neunzig"];
        fn below_thousand(n: u64) -> String {
            let mut text = String::new();
            if n >= 100 {
                text.push_str(ONES[(n / 100) as usize]);
                text.push_str("hundert");
            }
            match n % 100 {
                0 => {}
                r if r < 20 => text.push_str(ONES[r as usize]),
                r if r % 10 == 0 => text.push_str(TENS[(r / 10) as usize]),
                r => {
                    text.push_str(ONES[(r % 10) as usize]);
                    text.push_str("und");
                    text.push_str(TENS[(r / 10) as usize]);
                }
            }
            text
        }
        let whole = (self.cents / 100).unsigned_abs();
        let mut parts = Vec::new();
        for (scale, singular, plural) in [(1_000_000_000u64, "eine Milliarde", "Milliarden"), (1_000_000, "eine Million", "Millionen"), (1000, "eintausend", "tausend"), (1, "", "")] {
            let count = whole / scale % 1000;
            match (count, scale) {
                (0, _) => {}
                (1, 1) => parts.push("eins".to_string()),
                (1, _) => parts.push(singular.to_string()),
                (_, 1) => parts.push(below_thousand(count)),
                (_, 1000) => parts.push(below_thousand(count) + plural),
                _ => parts.push(format!("{} {plural}", below_thousand(count))),
            }
        }
        if parts.is_empty() {
            parts.push("null".to_string());
        }
        format!("{}{} Euro und {:02}/100", if self.cents < 0 { "minus " } else { "" }, parts.join(" ").replace("tausend ", "tausend"), self.cents.unsigned_abs() % 100)
    }
}
impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let digits = (self.cents / 100).unsigned_abs().to_string();
        let separator = if f.alternate() { '\'' } else { '.' };
        let mut whole = String::new();
        for (i, chunk) in digits.as_bytes().rchunks(3).rev().enumerate() {
            if i > 0 {
                whole.push(separator);
            }
            whole.push_str(std::str::from_utf8(chunk).unwrap_or("?"));
        }
        let sign = if self.cents < 0 { "-" } else if f.sign_plus() { "+" } else { "" };
        let text = format!("{sign}{whole},{:02} €", self.cents.unsigned_abs() % 100);
        match f.width() {
            Some(width) => write!(f, "{text:>width$}"),
            None => f.write_str(&text),
        }
    }
}
impl FromStr for Money {
    type Err = MoneyError;
    fn from_str(text: &str) -> Result<Money, MoneyError> {
        let cleaned: String = text.trim().trim_end_matches('€').trim_start_matches("EUR").trim().chars().filter(|c| !matches!(*c, '.' | '\'' | ' ' | '\u{a0}')).collect();
        if cleaned.is_empty() {
            return Err(MoneyError::Empty);
        }
        let (negative, digits) = match cleaned.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, cleaned.strip_prefix('+').unwrap_or(&cleaned)),
        };
        let (whole, fraction) = digits.split_once(',').unwrap_or((digits, ""));
        if whole.is_empty() && fraction.is_empty() || !whole.bytes().chain(fraction.bytes()).all(|b| b.is_ascii_digit()) {
            return Err(MoneyError::Malformed(text.to_string()));
        }
        if fraction.len() > 2 {
            return Err(MoneyError::TooManyDecimals(fraction.len()));
        }
        let whole: i64 = if whole.is_empty() { 0 } else { whole.parse().map_err(|_| MoneyError::Overflow)? };
        let fraction: i64 = format!("{fraction:0<2}").parse().map_err(|_| MoneyError::Malformed(text.to_string()))?;
        let cents = whole.checked_mul(100).and_then(|w| w.checked_add(fraction)).ok_or(MoneyError::Overflow)?;
        Ok(Money { cents: if negative { -cents } else { cents } })
    }
}
impl Add for Money {
    type Output = Money;
    fn add(self, o: Money) -> Money {
        Money { cents: self.cents + o.cents }
    }
}
impl Sub for Money {
    type Output = Money;
    fn sub(self, o: Money) -> Money {
        Money { cents: self.cents - o.cents }
    }
}
impl Neg for Money {
    type Output = Money;
    fn neg(self) -> Money {
        Money { cents: -self.cents }
    }
}
impl Mul<i64> for Money {
    type Output = Money;
    fn mul(self, n: i64) -> Money {
        Money { cents: self.cents * n }
    }
}
impl AddAssign for Money {
    fn add_assign(&mut self, o: Money) {
        self.cents += o.cents;
    }
}
impl Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        iter.fold(Money::default(), Add::add)
    }
}
impl<'a> Sum<&'a Money> for Money {
    fn sum<I: Iterator<Item = &'a Money>>(iter: I) -> Money {
        iter.copied().sum()
    }
}
struct Line {
    name: &'static str,
    unit: Money,
    quantity: i64,
    vat_basis_points: i64,
}
fn invoice(seed: i64) -> String {
    let lines = [
        Line { name: "Füllfederhalter „Meisterstück“", unit: Money { cents: 12_999 + seed * 7 }, quantity: 1 + seed % 3, vat_basis_points: 1900 },
        Line { name: "Tintenpatronen (8 Stück)", unit: Money { cents: 349 }, quantity: 12, vat_basis_points: 1900 },
        Line { name: "Fachbuch: Rust für Web-Seiten", unit: Money { cents: 4_490 }, quantity: 2, vat_basis_points: 700 },
        Line { name: "Versand", unit: Money { cents: 495 }, quantity: 1, vat_basis_points: 1900 },
        Line { name: "Rabatt Treuekunde", unit: Money { cents: -1_000 - seed }, quantity: 1, vat_basis_points: 1900 },
    ];
    let mut out = format!("{:<34}{:>6}{:>16}{:>16}\n{}\n", "Artikel", "Menge", "Einzel", "Gesamt", "─".repeat(72));
    let mut by_rate: BTreeMap<i64, Money> = BTreeMap::new();
    for line in &lines {
        let total = line.unit * line.quantity;
        *by_rate.entry(line.vat_basis_points).or_default() += total;
        out.push_str(&format!("{:<34.34}{:>6}{:>16}{:>16}\n", line.name, line.quantity, line.unit, total));
    }
    let net: Money = by_rate.values().sum();
    out.push_str(&format!("{}\n{:<56}{:>16}\n", "─".repeat(72), "Netto", net));
    let mut gross = net;
    for (rate, base) in &by_rate {
        let vat = base.percent(*rate, Rounding::HalfUp);
        gross += vat;
        out.push_str(&format!("{:<56}{:>16}\n", format!("USt {}.{}% auf {}", rate / 100, rate % 100 / 10, base), vat));
    }
    out.push_str(&format!("{:<56}{:>+16}\n{}\n", "Brutto", gross, gross.words()));
    out.push_str(&format!("3 Raten: {:?}\n", gross.split(3).iter().map(Money::to_string).collect::<Vec<_>>()));
    out.push_str(&format!("Anteile 50/30/20: {:?}", gross.allocate(&[50, 30, 20]).iter().map(|m| format!("{m:#}")).collect::<Vec<_>>()));
    out
}

pub fn run(x: i32) -> String {
    match x.rem_euclid(6) {
        0 => invoice(x as i64 / 6),
        1 => ["12,50", "1.234,56 €", "-0,05", "+7", "EUR 1'000'000,00", ",5", "3,", "12,345", "abc", "", "  ", "12.5", "92233720368547758,07", "92233720368547758,08", "1e3", "١٢,٥٠", "−5,00"]
            .iter()
            .map(|t| match t.parse::<Money>() {
                Ok(m) => format!("{t:?} -> {m} ({})", m.cents),
                Err(e) => format!("{t:?} -> {e}"),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        2 => {
            let mut lines = Vec::new();
            for cents in [5i64, 15, 25, 35, -5, -15, -25, 1, 49, 50, 51, 250, 349, 999_999_999_999] {
                let m = Money { cents: cents + x as i64 / 6 };
                lines.push(format!("{m:>20} 12,5%: up {} even {} down {} ceil {}", m.percent(1250, Rounding::HalfUp), m.percent(1250, Rounding::HalfEven), m.percent(1250, Rounding::Down), m.percent(1250, Rounding::Up)));
            }
            lines.join("\n")
        }
        3 => (0..40).map(|i| Money { cents: (i as i64 * 7_654_321_987 + x as i64) % 2_000_000_000_00 - 500_000_000_00 }.words()).collect::<Vec<_>>().join("\n"),
        4 => {
            let amount = Money { cents: 10_000 + x as i64 };
            let parts: Vec<String> = (1..=13).map(|n| format!("{n}: {}", amount.split(n).iter().map(|m| m.cents.to_string()).collect::<Vec<_>>().join("+"))).collect();
            let shares = amount.allocate(&[1, 1, 1, 7, 13, 29, 0, 101]);
            format!("{}\n{:?} = {}", parts.join("\n"), shares.iter().map(|m| m.cents).collect::<Vec<_>>(), shares.iter().sum::<Money>())
        }
        _ => {
            let balance = (1..=120).fold(Money { cents: 25_000_000 + x as i64 }, |balance, month| {
                let interest = balance.percent(29, Rounding::HalfEven);
                balance + interest - Money { cents: 150_000 + month * 11 }
            });
            format!("{balance} {balance:#} {balance:+} {balance:>30}| {:?}", balance.max(Money::default()).min(Money { cents: 99 }))
        }
    }
}
