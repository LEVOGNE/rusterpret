use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Sub};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Date {
    year: i32,
    month: u8,
    day: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}
#[derive(Debug, PartialEq)]
enum DateError {
    Format(String),
    Month(u32),
    Day { day: u32, month: u8, year: i32 },
}
impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DateError::Format(text) => write!(f, "`{text}` is not a date (expected YYYY-MM-DD)"),
            DateError::Month(month) => write!(f, "there is no month {month}"),
            DateError::Day { day, month, year } => write!(f, "{}-{:02} has no day {}", year, month, day),
        }
    }
}
impl Weekday {
    const ALL: [Weekday; 7] = [Weekday::Monday, Weekday::Tuesday, Weekday::Wednesday, Weekday::Thursday, Weekday::Friday, Weekday::Saturday, Weekday::Sunday];
    fn short(self) -> &'static str {
        ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"][self as usize]
    }
    fn name(self) -> &'static str {
        ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"][self as usize]
    }
}
impl Date {
    const MONTHS: [&'static str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
    fn new(year: i32, month: u32, day: u32) -> Result<Date, DateError> {
        if !(1..=12).contains(&month) {
            return Err(DateError::Month(month));
        }
        let date = Date { year, month: month as u8, day: 1 };
        if day == 0 || day > date.days_in_month() as u32 {
            return Err(DateError::Day { day, month: month as u8, year });
        }
        Ok(Date { day: day as u8, ..date })
    }
    fn is_leap(year: i32) -> bool {
        year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
    }
    fn days_in_month(self) -> u8 {
        match self.month {
            2 if Self::is_leap(self.year) => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }
    fn to_days(self) -> i64 {
        let y = self.year as i64 - (self.month <= 2) as i64;
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let m = self.month as i64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }
    fn from_days(days: i64) -> Date {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        Date { year: (yoe + era * 400 + (month <= 2) as i64) as i32, month, day }
    }
    fn weekday(self) -> Weekday {
        Weekday::ALL[(self.to_days() + 3).rem_euclid(7) as usize]
    }
    fn day_of_year(self) -> u16 {
        (self.to_days() - Date { month: 1, day: 1, ..self }.to_days() + 1) as u16
    }
    fn iso_week(self) -> (i32, u8) {
        let thursday = self + (3 - self.weekday() as i64);
        (thursday.year, ((thursday.day_of_year() - 1) / 7 + 1) as u8)
    }
    fn add_months(self, months: i32) -> Date {
        let total = self.year * 12 + self.month as i32 - 1 + months;
        let first = Date { year: total.div_euclid(12), month: total.rem_euclid(12) as u8 + 1, day: 1 };
        Date { day: self.day.min(first.days_in_month()), ..first }
    }
    fn easter(year: i32) -> Date {
        let (a, b, c) = (year % 19, year / 100, year % 100);
        let (d, e) = (b / 4, b % 4);
        let g = (8 * b + 13) / 25;
        let h = (19 * a + b - d - g + 15) % 30;
        let (i, k) = (c / 4, c % 4);
        let l = (32 + 2 * e + 2 * i - h - k) % 7;
        let m = (a + 11 * h + 19 * l) / 433;
        let month = (h + l - 7 * m + 90) / 25;
        let day = (h + l - 7 * m + 33 * month + 19) % 32;
        Date { year, month: month as u8, day: day as u8 }
    }
    fn long(self) -> String {
        format!("{}, {}. {} {}", self.weekday().name(), self.day, Self::MONTHS[self.month as usize - 1], self.year)
    }
}
impl Add<i64> for Date {
    type Output = Date;
    fn add(self, days: i64) -> Date {
        Date::from_days(self.to_days() + days)
    }
}
impl Sub for Date {
    type Output = i64;
    fn sub(self, other: Date) -> i64 {
        self.to_days() - other.to_days()
    }
}
impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}
impl FromStr for Date {
    type Err = DateError;
    fn from_str(text: &str) -> Result<Date, DateError> {
        let bad = || DateError::Format(text.to_string());
        let mut parts = text.trim().splitn(3, '-');
        let year = parts.next().and_then(|p| p.parse::<i32>().ok()).ok_or_else(bad)?;
        let month = parts.next().and_then(|p| p.parse::<u32>().ok()).ok_or_else(bad)?;
        let day = parts.next().and_then(|p| p.parse::<u32>().ok()).ok_or_else(bad)?;
        Date::new(year, month, day)
    }
}
struct Month {
    first: Date,
    holidays: Vec<(Date, &'static str)>,
}
impl Month {
    fn new(year: i32, month: u8) -> Month {
        let easter = Date::easter(year);
        let fixed = [(1, 1, "Neujahr"), (5, 1, "Tag der Arbeit"), (10, 3, "Tag der Deutschen Einheit"), (12, 25, "1. Weihnachtstag"), (12, 26, "2. Weihnachtstag")];
        let mut holidays: Vec<(Date, &'static str)> = fixed.iter().map(|(m, d, name)| (Date { year, month: *m, day: *d }, *name)).collect();
        holidays.extend([(easter + -2, "Karfreitag"), (easter + 1, "Ostermontag"), (easter + 39, "Christi Himmelfahrt"), (easter + 50, "Pfingstmontag")]);
        holidays.sort();
        Month { first: Date { year, month, day: 1 }, holidays }
    }
    fn render(&self, today: Date) -> String {
        let mut html = format!("<table class=\"calendar\">\n<caption>{} {}</caption>\n<tr><th>KW</th>", Date::MONTHS[self.first.month as usize - 1], self.first.year);
        html.extend(Weekday::ALL.iter().map(|d| format!("<th>{}</th>", d.short())));
        html.push_str("</tr>\n");
        let start = self.first + -(self.first.weekday() as i64);
        let weeks = (self.first.weekday() as usize + self.first.days_in_month() as usize).div_ceil(7);
        for week in 0..weeks {
            let monday = start + week as i64 * 7;
            html.push_str(&format!("<tr><td class=\"week\">{:>2}</td>", monday.iso_week().1));
            for offset in 0..7 {
                let date = monday + offset;
                let holiday = self.holidays.binary_search_by(|(d, _)| d.cmp(&date)).ok().map(|i| self.holidays[i].1);
                let mut classes = Vec::new();
                if date.month != self.first.month {
                    classes.push("other");
                }
                if matches!(date.weekday(), Weekday::Saturday | Weekday::Sunday) {
                    classes.push("weekend");
                }
                if holiday.is_some() {
                    classes.push("holiday");
                }
                match date.cmp(&today) {
                    Ordering::Less => classes.push("past"),
                    Ordering::Equal => classes.push("today"),
                    Ordering::Greater => {}
                }
                html.push_str(&format!("<td class=\"{}\"{}>{:>2}</td>", classes.join(" "), holiday.map(|h| format!(" data-holiday=\"{h}\"")).unwrap_or_default(), date.day));
            }
            html.push_str("</tr>\n");
        }
        html + "</table>"
    }
}

pub fn run(x: i32) -> String {
    let today = Date::from_days(19_000 + x as i64 * 37);
    match x.rem_euclid(8) {
        0 => Month::new(today.year, today.month).render(today),
        1 => (0..12).map(|m| Month::new(2024 + x / 8, m + 1).render(today).len().to_string()).collect::<Vec<_>>().join(","),
        2 => {
            let texts = ["2024-02-29", "2023-02-29", "1900-02-29", "2000-02-29", " 2024-12-31 ", "2024-13-01", "2024-00-10", "2024-04-31", "24-1-1", "2024/01/01", "", "2024-01", "-0044-03-15", "2024-1-x"];
            texts.iter().map(|t| match t.parse::<Date>() {
                Ok(date) => format!("{date} = {} (day {}, week {:?})", date.long(), date.day_of_year(), date.iso_week()),
                Err(error) => format!("error: {error}"),
            }).collect::<Vec<_>>().join("\n")
        }
        3 => (-3..=3).map(|k| {
            let moved = today.add_months(k * 7 + x);
            format!("{moved} {} {}", moved - today, moved.weekday().short())
        }).collect::<Vec<_>>().join(" | "),
        4 => (1583..2400).step_by(13).map(|y| Date::easter(y + x.rem_euclid(13)).to_string()).collect::<Vec<_>>().join(" "),
        5 => {
            let mut mismatches = 0;
            let mut checksum = 0i64;
            for days in (-800_000..800_000).step_by(997) {
                let date = Date::from_days(days + x as i64);
                mismatches += (date.to_days() != days + x as i64) as u32;
                checksum = checksum.wrapping_mul(31).wrapping_add(date.year as i64 * 372 + date.month as i64 * 31 + date.day as i64 + date.weekday() as i64);
            }
            format!("{mismatches} {checksum}")
        }
        6 => {
            let birthday = Date::new(1990 + x.rem_euclid(30), 2, 29).or_else(|_| Date::new(1990 + x.rem_euclid(30), 3, 1));
            let age = birthday.as_ref().map(|b| today.year - b.year - (((today.month, today.day) < (b.month, b.day)) as i32));
            format!("{birthday:?} {age:?} {:?}", birthday.as_ref().map(|b| (today - *b, b.weekday())))
        }
        _ => {
            let mut dates: Vec<Date> = (0..40).map(|i| Date::from_days(today.to_days() + (i * 7919 + x as i64 * 13) % 5000 - 2500)).collect();
            dates.sort_by(|a, b| b.cmp(a));
            dates.dedup_by_key(|d| (d.year, d.month));
            dates.iter().map(|d| d.long()).collect::<Vec<_>>().join("\n")
        }
    }
}
