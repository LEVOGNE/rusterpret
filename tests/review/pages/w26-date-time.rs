use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Stamp {
    seconds: i64,
    nanos: u32,
    offset_minutes: i16,
}
#[derive(Debug, PartialEq)]
enum StampError {
    Shape(&'static str),
    Field { name: &'static str, text: String },
    Range { name: &'static str, value: i64, max: i64 },
}
impl fmt::Display for StampError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StampError::Shape(what) => write!(f, "expected {what}"),
            StampError::Field { name, text } => write!(f, "{name} {text:?} is not a number"),
            StampError::Range { name, value, max } => write!(f, "{name} {value} is out of range (max {max})"),
        }
    }
}
struct Civil {
    year: i64,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    weekday: u32,
    day_of_year: u32,
}
impl Stamp {
    fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
        let y = year - (month <= 2) as i64;
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let doy = (153 * (month as i64 + if month > 2 { -3 } else { 9 }) + 2) / 5 + day as i64 - 1;
        era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
    }
    fn civil(self) -> Civil {
        let local = self.seconds + self.offset_minutes as i64 * 60;
        let days = local.div_euclid(86_400);
        let of_day = local.rem_euclid(86_400) as u32;
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
        let year = yoe + era * 400 + (month <= 2) as i64;
        Civil { year, month, day: (doy - (153 * mp + 2) / 5 + 1) as u32, hour: of_day / 3600, minute: of_day / 60 % 60, second: of_day % 60, weekday: (days + 3).rem_euclid(7) as u32, day_of_year: (days - Self::days_from_civil(year, 1, 1) + 1) as u32 }
    }
    fn format(self, pattern: &str) -> String {
        const DAYS: [&str; 7] = ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"];
        const MONTHS: [&str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
        let c = self.civil();
        let mut out = String::new();
        let mut chars = pattern.chars();
        while let Some(ch) = chars.next() {
            if ch != '%' {
                out.push(ch);
                continue;
            }
            match chars.next() {
                Some('Y') => out.push_str(&format!("{:04}", c.year)),
                Some('m') => out.push_str(&format!("{:02}", c.month)),
                Some('d') => out.push_str(&format!("{:02}", c.day)),
                Some('e') => out.push_str(&c.day.to_string()),
                Some('H') => out.push_str(&format!("{:02}", c.hour)),
                Some('I') => out.push_str(&format!("{:02}", (c.hour + 11) % 12 + 1)),
                Some('p') => out.push_str(if c.hour < 12 { "AM" } else { "PM" }),
                Some('M') => out.push_str(&format!("{:02}", c.minute)),
                Some('S') => out.push_str(&format!("{:02}", c.second)),
                Some('f') => out.push_str(&format!("{:03}", self.nanos / 1_000_000)),
                Some('A') => out.push_str(DAYS[c.weekday as usize]),
                Some('a') => out.push_str(&DAYS[c.weekday as usize][..2]),
                Some('B') => out.push_str(MONTHS[c.month as usize - 1]),
                Some('b') => out.extend(MONTHS[c.month as usize - 1].chars().take(3)),
                Some('j') => out.push_str(&format!("{:03}", c.day_of_year)),
                Some('s') => out.push_str(&self.seconds.to_string()),
                Some('z') => out.push_str(&format!("{}{:02}:{:02}", if self.offset_minutes < 0 { '-' } else { '+' }, self.offset_minutes.abs() / 60, self.offset_minutes.abs() % 60)),
                Some('%') => out.push('%'),
                Some(other) => {
                    out.push('%');
                    out.push(other);
                }
                None => out.push('%'),
            }
        }
        out
    }
    fn relative(self, now: Stamp) -> String {
        let delta = now.seconds - self.seconds;
        let (amount, past) = (delta.unsigned_abs(), delta >= 0);
        let (count, unit) = match amount {
            0..=44 => return "gerade eben".to_string(),
            45..=89 => (1, "Minute"),
            90..=2699 => ((amount + 30) / 60, "Minute"),
            2700..=5399 => (1, "Stunde"),
            5400..=79_199 => ((amount + 1800) / 3600, "Stunde"),
            79_200..=129_599 => (1, "Tag"),
            129_600..=2_591_999 => ((amount + 43_200) / 86_400, "Tag"),
            2_592_000..=31_535_999 => (((amount + 1_296_000) / 2_592_000).max(1), "Monat"),
            _ => (amount / 31_536_000, "Jahr"),
        };
        let plural = match (unit, count) {
            (_, 1) => unit.to_string(),
            ("Tag" | "Monat" | "Jahr", _) if past => format!("{unit}en"),
            ("Tag" | "Monat" | "Jahr", _) => format!("{unit}e{}", if past { "n" } else { "" }),
            _ => format!("{unit}n"),
        };
        if past { format!("vor {count} {plural}") } else { format!("in {count} {plural}") }
    }
}
impl FromStr for Stamp {
    type Err = StampError;
    fn from_str(text: &str) -> Result<Stamp, StampError> {
        let text = text.trim();
        let (date, rest) = text.split_once(['T', 't', ' ']).unwrap_or((text, "00:00:00Z"));
        let number = |name: &'static str, part: Option<&str>, max: i64| -> Result<i64, StampError> {
            let part = part.ok_or(StampError::Shape("YYYY-MM-DDThh:mm:ss"))?;
            let value: i64 = part.parse().map_err(|_| StampError::Field { name, text: part.to_string() })?;
            if value > max || value < 0 { Err(StampError::Range { name, value, max }) } else { Ok(value) }
        };
        let mut parts = date.splitn(3, '-');
        let (year, month, day) = (number("year", parts.next(), 9999)?, number("month", parts.next(), 12)?, number("day", parts.next(), 31)?);
        if month == 0 || day == 0 {
            return Err(StampError::Range { name: "month or day", value: 0, max: 31 });
        }
        let zone_at = rest.find(['Z', 'z', '+', '-']);
        let (time, zone) = zone_at.map_or((rest, ""), |at| rest.split_at(at));
        let (clock, fraction) = time.split_once('.').unwrap_or((time, ""));
        let mut parts = clock.splitn(3, ':');
        let (hour, minute, second) = (number("hour", parts.next(), 23)?, number("minute", parts.next(), 59)?, number("second", parts.next().or(Some("0")), 60)?);
        let nanos = if fraction.is_empty() { 0 } else { format!("{fraction:0<9.9}").parse::<u32>().map_err(|_| StampError::Field { name: "fraction", text: fraction.to_string() })? };
        let offset_minutes = match zone {
            "" | "Z" | "z" => 0,
            zone => {
                let sign = if zone.starts_with('-') { -1 } else { 1 };
                let digits = zone[1..].replace(':', "");
                if digits.len() != 4 && digits.len() != 2 {
                    return Err(StampError::Shape("an offset like +02:00"));
                }
                let hours = number("offset hours", digits.get(..2), 14)?;
                let minutes = number("offset minutes", digits.get(2..).filter(|m| !m.is_empty()).or(Some("0")), 59)?;
                (sign * (hours * 60 + minutes)) as i16
            }
        };
        let seconds = Self::days_from_civil(year, month as u32, day as u32) * 86_400 + hour * 3600 + minute * 60 + second - offset_minutes as i64 * 60;
        Ok(Stamp { seconds, nanos, offset_minutes })
    }
}

pub fn run(x: i32) -> String {
    let now = Stamp { seconds: 1_717_245_000 + x as i64 * 7919, nanos: 0, offset_minutes: 120 };
    let inputs = [
        "2024-06-01T12:30:00Z", "2024-06-01T12:30:00+02:00", "2024-02-29 23:59:59.5-0330", "1970-01-01T00:00:00Z", "1969-12-31T23:59:59Z", "2000-01-01", "2038-01-19T03:14:08Z", "0001-01-01T00:00:00Z", "9999-12-31T23:59:59.999999999+14:00",
        "2024-06-01T12:30", "2024-6-1T1:2:3z", "2024-13-01T00:00:00Z", "2024-06-01T24:00:00Z", "2024-06-01T12:30:00+2", "2024-06-01T12:xx:00Z", "junk", "", "2024-06-01T12:30:00.12345678901Z", "2024-00-10T00:00:00Z",
    ];
    match x.rem_euclid(3) {
        0 => inputs
            .iter()
            .map(|text| match text.parse::<Stamp>() {
                Ok(stamp) => format!("{text:<40} {} | {} | {}", stamp.format("%A, %e. %B %Y, %H:%M:%S.%f %z"), stamp.format("%a %d.%m.%Y %I:%M %p (Tag %j, %s) 100%%"), stamp.relative(now)),
                Err(error) => format!("{text:<40} ! {error}"),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        1 => [-63_072_000i64, -5_400_000, -100_000, -86_400, -7200, -3600, -600, -60, -10, 0, 10, 50, 100, 3000, 7000, 80_000, 200_000, 3_000_000, 40_000_000, 400_000_000]
            .iter()
            .map(|delta| {
                let then = Stamp { seconds: now.seconds + delta, ..now };
                format!("{delta:>11}: {} ({})", then.relative(now), then.format("%d.%m.%Y %H:%M"))
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => (0..40)
            .map(|i| {
                let stamp = Stamp { seconds: (i as i64 - 20) * 123_456_789 + x as i64 * 86_399, nanos: (i * 37_000_000) % 1_000_000_000, offset_minutes: ((i * 45) % 1560) as i16 - 720 };
                let text = stamp.format("%Y-%m-%dT%H:%M:%S.%f%z");
                let back = text.parse::<Stamp>().map(|b| (b.seconds == stamp.seconds, b.offset_minutes == stamp.offset_minutes));
                format!("{text} {back:?} {}", stamp.format("%b %j %a"))
            })
            .collect::<Vec<_>>()
            .join("\n"),
    }
}
