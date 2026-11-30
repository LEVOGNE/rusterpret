use std::collections::BTreeMap;

#[derive(Debug, Default)]
struct Form {
    fields: BTreeMap<&'static str, String>,
}
#[derive(Debug, Default)]
struct Report {
    errors: BTreeMap<&'static str, Vec<String>>,
    cleaned: BTreeMap<&'static str, String>,
}
trait Check {
    fn check(&self, value: &str) -> Result<Option<String>, String>;
}
struct Required;
struct Length(usize, usize);
struct Email;
struct Iban;
struct Card;
struct Phone;
struct Password;
struct Postcode;
struct Birthday {
    today: (i32, u32, u32),
}
impl Check for Required {
    fn check(&self, value: &str) -> Result<Option<String>, String> {
        if value.trim().is_empty() { Err("darf nicht leer sein".into()) } else { Ok(Some(value.split_whitespace().collect::<Vec<_>>().join(" "))) }
    }
}
impl Check for Length {
    fn check(&self, value: &str) -> Result<Option<String>, String> {
        let count = value.chars().count();
        if count < self.0 { Err(format!("mindestens {} Zeichen ({count})", self.0)) } else if count > self.1 { Err(format!("höchstens {} Zeichen ({count})", self.1)) } else { Ok(None) }
    }
}
impl Check for Email {
    fn check(&self, value: &str) -> Result<Option<String>, String> {
        let (local, domain) = value.rsplit_once('@').ok_or("kein @ enthalten")?;
        if local.is_empty() || local.len() > 64 || local.starts_with('.') || local.ends_with('.') || local.contains("..") {
            return Err(format!("der Teil vor dem @ ist ungültig: {local:?}"));
        }
        if !local.chars().all(|c| c.is_ascii_alphanumeric() || "!#$%&'*+-/=?^_`{|}~.".contains(c)) {
            return Err("unerlaubte Zeichen vor dem @".into());
        }
        let labels: Vec<&str> = domain.split('.').collect();
        if labels.len() < 2 || labels.iter().any(|l| l.is_empty() || l.len() > 63 || l.starts_with('-') || l.ends_with('-') || !l.chars().all(|c| c.is_alphanumeric() || c == '-')) {
            return Err(format!("die Domain ist ungültig: {domain:?}"));
        }
        if labels.last().is_some_and(|tld| tld.len() < 2 || tld.chars().any(|c| c.is_ascii_digit())) {
            return Err("die Endung ist ungültig".into());
        }
        Ok(Some(format!("{local}@{}", domain.to_lowercase())))
    }
}
impl Check for Iban {
    fn check(&self, value: &str) -> Result<Option<String>, String> {
        let compact: String = value.chars().filter(|c| !c.is_whitespace()).flat_map(char::to_uppercase).collect();
        if !(15..=34).contains(&compact.len()) || !compact.is_ascii() {
            return Err(format!("falsche Länge ({})", compact.chars().count()));
        }
        let (head, tail) = compact.split_at(4);
        let digits: String = tail.chars().chain(head.chars()).map(|c| c.to_digit(36).map(|d| d.to_string()).ok_or(c)).collect::<Result<_, _>>().map_err(|c| format!("unerlaubtes Zeichen {c:?}"))?;
        let remainder = digits.as_bytes().chunks(9).fold(0u128, |r, chunk| {
            let part: u128 = std::str::from_utf8(chunk).ok().and_then(|t| t.parse().ok()).unwrap_or(0);
            (r * 10u128.pow(chunk.len() as u32) + part) % 97
        });
        if remainder != 1 {
            return Err(format!("Prüfsumme falsch (Rest {remainder})"));
        }
        Ok(Some(compact.as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join(" ")))
    }
}
impl Check for Card {
    fn check(&self, value: &str) -> Result<Option<String>, String> {
        let digits: Vec<u32> = value.chars().filter(|c| !matches!(c, ' ' | '-')).map(|c| c.to_digit(10).ok_or(format!("{c:?} ist keine Ziffer"))).collect::<Result<_, _>>()?;
        if !(12..=19).contains(&digits.len()) {
            return Err(format!("{} Ziffern", digits.len()));
        }
        let sum: u32 = digits.iter().rev().enumerate().map(|(i, d)| if i % 2 == 1 { (d * 2) % 10 + (d * 2) / 10 } else { *d }).sum();
        if sum % 10 != 0 {
            return Err(format!("Luhn-Prüfung fehlgeschlagen ({})", sum % 10));
        }
        let brand = match digits.as_slice() {
            [4, ..] => "Visa",
            [5, 1..=5, ..] => "Mastercard",
            [3, 4 | 7, ..] => "Amex",
            _ => "unbekannt",
        };
        Ok(Some(format!("{brand} •••• {}", digits[digits.len() - 4..].iter().map(|d| d.to_string()).collect::<String>())))
    }
}
impl Check for Phone {
    fn check(&self, value: &str) -> Result<Option<String>, String> {
        let mut digits: String = value.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect();
        if value.chars().any(|c| !(c.is_ascii_digit() || " +-/().".contains(c))) {
            return Err("enthält Buchstaben oder Sonderzeichen".into());
        }
        if let Some(rest) = digits.strip_prefix("00") {
            digits = format!("+{rest}");
        } else if let Some(rest) = digits.strip_prefix('0') {
            digits = format!("+49{rest}");
        }
        digits = digits.replacen("+490", "+49", 1);
        if !digits.starts_with('+') || digits.matches('+').count() != 1 || !(9..=16).contains(&digits.len()) {
            return Err(format!("keine gültige Nummer: {digits}"));
        }
        Ok(Some(digits))
    }
}
impl Check for Password {
    fn check(&self, value: &str) -> Result<Option<String>, String> {
        let classes = [value.chars().any(char::is_lowercase), value.chars().any(char::is_uppercase), value.chars().any(|c| c.is_numeric()), value.chars().any(|c| !c.is_alphanumeric())];
        let distinct = value.chars().collect::<std::collections::BTreeSet<_>>().len();
        let score = classes.iter().filter(|c| **c).count() * 2 + (value.chars().count() / 4).min(5) + (distinct / 5).min(3);
        let common = ["passwort", "password", "123456", "qwertz", "hallo"];
        if common.iter().any(|c| value.to_lowercase().contains(c)) {
            return Err("enthält ein häufiges Passwort".into());
        }
        if score < 9 { Err(format!("zu schwach (Stärke {score} von 16)")) } else { Ok(Some("•".repeat(value.chars().count()))) }
    }
}
impl Check for Postcode {
    fn check(&self, value: &str) -> Result<Option<String>, String> {
        let trimmed = value.trim();
        match trimmed.strip_prefix("D-").unwrap_or(trimmed).parse::<u32>() {
            Ok(code) if (1001..=99_998).contains(&code) && trimmed.strip_prefix("D-").unwrap_or(trimmed).len() == 5 => Ok(Some(format!("{code:05}"))),
            Ok(code) => Err(format!("{code} ist keine Postleitzahl")),
            Err(error) => Err(format!("keine Zahl: {error}")),
        }
    }
}
impl Check for Birthday {
    fn check(&self, value: &str) -> Result<Option<String>, String> {
        let parts: Vec<&str> = value.trim().split('.').collect();
        let [day, month, year] = parts.as_slice() else { return Err("erwartet TT.MM.JJJJ".into()) };
        let (day, month, year): (u32, u32, i32) = (day.parse().map_err(|_| "Tag ungültig")?, month.parse().map_err(|_| "Monat ungültig")?, year.parse().map_err(|_| "Jahr ungültig")?);
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let days = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        if !(1..=12).contains(&month) || day == 0 || day > days[month as usize - 1] {
            return Err(format!("den {day}.{month}.{year} gibt es nicht"));
        }
        let age = self.today.0 - year - ((self.today.1, self.today.2) < (month, day)) as i32;
        match age {
            i32::MIN..=-1 => Err("liegt in der Zukunft".into()),
            0..=17 => Err(format!("erst {age} Jahre alt")),
            18..=120 => Ok(Some(format!("{year:04}-{month:02}-{day:02} ({age})"))),
            _ => Err(format!("{age} Jahre sind unglaubwürdig")),
        }
    }
}
impl Form {
    fn validate(&self, rules: &[(&'static str, Vec<Box<dyn Check>>)]) -> Report {
        let mut report = Report::default();
        for (field, checks) in rules {
            let mut value = self.fields.get(field).cloned().unwrap_or_default();
            for check in checks {
                match check.check(&value) {
                    Ok(Some(cleaned)) => value = cleaned,
                    Ok(None) => {}
                    Err(message) => {
                        report.errors.entry(field).or_default().push(message);
                        if value.trim().is_empty() {
                            break;
                        }
                    }
                }
            }
            if !report.errors.contains_key(field) {
                report.cleaned.insert(field, value);
            }
        }
        report
    }
}

pub fn run(x: i32) -> String {
    let rules: Vec<(&'static str, Vec<Box<dyn Check>>)> = vec![
        ("name", vec![Box::new(Required), Box::new(Length(2, 40))]),
        ("email", vec![Box::new(Required), Box::new(Email)]),
        ("iban", vec![Box::new(Required), Box::new(Iban)]),
        ("card", vec![Box::new(Card)]),
        ("phone", vec![Box::new(Required), Box::new(Phone)]),
        ("password", vec![Box::new(Length(8, 64)), Box::new(Password)]),
        ("postcode", vec![Box::new(Postcode)]),
        ("birthday", vec![Box::new(Birthday { today: (2024, 6, 1 + x.rem_euclid(28) as u32) })]),
    ];
    let submissions: [&[(&str, &str)]; 6] = [
        &[("name", "  Zoë   Müller "), ("email", "Zoe.Mueller+shop@Example.ORG"), ("iban", "de89 3704 0044 0532 0130 00"), ("card", "4111 1111 1111 1111"), ("phone", "030 / 1234-5678"), ("password", "Größe&Maß2024!"), ("postcode", "10115"), ("birthday", "29.02.2000")],
        &[("name", "X"), ("email", "no-at-sign"), ("iban", "DE89 3704 0044 0532 0130 01"), ("card", "4111 1111 1111 1112"), ("phone", "call me"), ("password", "passwort123"), ("postcode", "1234"), ("birthday", "31.04.1990")],
        &[("name", ""), ("email", ".dot@x.de"), ("iban", "GB82 WEST 1234 5698 7654 32"), ("card", "5500-0000-0000-0004"), ("phone", "+49 (0)151 987654"), ("password", "short"), ("postcode", "D-01067"), ("birthday", "01.06.2010")],
        &[("name", "A very long name that just keeps going and going beyond forty"), ("email", "a@b..c"), ("iban", "FR14 2004 1010 0505 0001 3M02 606"), ("card", "3400 0000 0000 009"), ("phone", "0049 89 123456"), ("password", "aaaaaaaaaaaaaaaa"), ("postcode", "abcde"), ("birthday", "01.01.1850")],
        &[("email", "user@localhost"), ("iban", "DE89"), ("card", "12ab"), ("phone", "123"), ("password", "Tr0ub4dor&3"), ("postcode", "00000"), ("birthday", "2000-02-29")],
        &[("name", "日本 太郎"), ("email", "taro@例え.jp"), ("iban", "ÄE89 3704 0044 0532 0130 00"), ("card", ""), ("phone", "+81 3 1234 5678"), ("password", "correct horse battery staple"), ("postcode", " 99998 "), ("birthday", "15.06.2030")],
    ];
    let form = Form { fields: submissions[x.rem_euclid(6) as usize].iter().map(|(k, v)| (*k, v.to_string())).collect() };
    let report = form.validate(&rules);
    format!("{} errors in {} fields\n{:#?}\n{:#?}", report.errors.values().map(Vec::len).sum::<usize>(), report.errors.len(), report.errors, report.cleaned)
}
