use std::num::ParseIntError;

#[derive(Debug, Clone, PartialEq)]
struct Meters(i32);
#[derive(Debug, Clone, PartialEq)]
enum Problem {
    Missing,
    Bad(String),
    Code(i32, u8),
}

impl Meters {
    fn new(v: i32) -> Self {
        Meters(v)
    }
    fn half(self) -> Option<Self> {
        if self.0 % 2 == 0 { Some(Meters(self.0 / 2)) } else { None }
    }
    fn checked(self) -> Result<Self, Problem> {
        if self.0 >= 0 { Ok(self) } else { Err(Problem::Code(self.0, 1)) }
    }
    fn value(&self) -> i32 {
        self.0
    }
    fn into_value(self) -> i32 {
        self.0
    }
    fn fallback() -> Self {
        Meters(-1)
    }
    fn from_problem(p: Problem) -> Self {
        match p {
            Problem::Missing => Meters(-10),
            Problem::Bad(text) => Meters(text.len() as i32),
            Problem::Code(a, b) => Meters(a + b as i32),
        }
    }
    fn parse(text: &str) -> Result<Self, ParseIntError> {
        text.parse().map(Self::new)
    }
}

impl Problem {
    fn missing() -> Self {
        Problem::Missing
    }
    fn describe(&self) -> String {
        format!("{self:?}")
    }
    fn from_parse(e: ParseIntError) -> Self {
        Problem::Bad(e.to_string())
    }
}

impl From<ParseIntError> for Problem {
    fn from(e: ParseIntError) -> Self {
        Problem::Bad(format!("from:{e}"))
    }
}

fn chain(text: &str) -> Result<i32, Problem> {
    let m = Meters::parse(text)?;
    let m = m.checked()?;
    let h = m.half().ok_or_else(Problem::missing)?;
    Ok(h.into_value())
}

fn chain_option(v: i32) -> Option<i32> {
    let a = Meters::new(v).half()?;
    let b = a.half()?;
    Some(b.value())
}

fn double(v: i32) -> i32 {
    v * 2
}
fn text_len(s: String) -> usize {
    s.len()
}
fn positive(v: &i32) -> bool {
    *v > 0
}
fn zero() -> i32 {
    0
}
fn none_text() -> Option<String> {
    None
}
fn some_text() -> Option<String> {
    Some("alt".to_string())
}
fn to_err(v: i32) -> Result<i32, String> {
    Err(format!("e{v}"))
}
fn recover(e: String) -> Result<i32, String> {
    if e.len() < 4 { Ok(e.len() as i32) } else { Err(e + "!") }
}

pub fn run(x: i32) -> String {
    let s = x % 100;
    let mut out = Vec::new();
    let some = Some(s);
    let none: Option<i32> = None;
    out.push(format!("{:?}", some.map(Meters::new)));
    out.push(format!("{:?}", some.map(Meters)));
    out.push(format!("{:?}", none.map(Meters::new)));
    out.push(format!("{:?}", some.map(double).map(Meters::new).and_then(Meters::half)));
    out.push(format!("{:?}", some.map(Meters::new).as_ref().map(Meters::value)));
    out.push(format!("{:?}", some.map(Meters::new).map(Meters::into_value)));
    out.push(format!("{:?}", none.map(Meters::new).unwrap_or_else(Meters::fallback)));
    out.push(format!("{:?}", some.map(Meters::new).unwrap_or_else(Meters::fallback)));
    out.push(format!("{:?}", none.map(Meters::new).ok_or_else(Problem::missing)));
    out.push(format!("{:?}", some.map(Meters::new).ok_or_else(Problem::missing)));
    out.push(format!("{:?}", some.map(Meters::new).ok_or(Problem::Missing).and_then(Meters::checked)));
    out.push(format!("{:?}", some.filter(positive)));
    out.push(format!("{:?}", some.map_or(-1, double)));
    out.push(format!("{:?}", none.map_or(-1, double)));
    out.push(format!("{:?}", none.map_or_else(zero, double)));
    out.push(format!("{:?}", some.map_or_else(zero, double)));
    out.push(format!("{:?}", none.unwrap_or_else(zero)));
    out.push(format!("{:?}", none.unwrap_or_default()));
    out.push(format!("{:?}", none_text().or_else(some_text)));
    out.push(format!("{:?}", some_text().or_else(none_text).map(text_len)));
    out.push(format!("{:?}", some_text().map(String::into_bytes).map(|b| b.len())));
    out.push(format!("{:?}", some_text().as_deref().map(str::len)));
    out.push(format!("{:?}", some_text().as_ref().map(String::len)));
    out.push(format!("{:?}", some_text().as_deref().map(str::to_owned).map(text_len)));
    out.push(format!("{:?}", some.zip(some_text()).map(|(a, b)| format!("{a}{b}"))));
    out.push(format!("{:?}", some.xor(none)));
    out.push(format!("{:?}", some.and_then(chain_option)));
    out.push(format!("{:?}", Some(s * 4).and_then(chain_option)));
    out.push(format!("{:?}", some.is_some_and(|v| v > 3)));
    out.push(format!("{:?}", none.is_none_or(|v: i32| v > 3)));
    out.push(format!("{:?}", some.into_iter().chain(none).map(double).collect::<Vec<_>>()));
    let mut slot: Option<Meters> = None;
    slot.get_or_insert_with(Meters::fallback).0 += s;
    out.push(format!("{:?}", slot));
    out.push(format!("{:?}", slot.take().map(Meters::into_value)));
    out.push(format!("{:?}", slot.replace(Meters(3))));
    out.push(format!("{:?}", slot.insert(Meters(4)).value()));
    for text in ["12", "-12", "13", "x", ""] {
        out.push(format!("{:?}", chain(text)));
        out.push(format!("{:?}", Meters::parse(text).map_err(Problem::from_parse).map(Meters::into_value)));
        out.push(format!("{:?}", Meters::parse(text).map_err(Problem::from).and_then(Meters::checked)));
        out.push(format!("{:?}", Meters::parse(text).map_err(Problem::from).unwrap_or_else(Meters::from_problem)));
        out.push(format!("{:?}", Meters::parse(text).ok().and_then(Meters::half)));
        out.push(format!("{:?}", Meters::parse(text).as_ref().map(Meters::value).map_err(ToString::to_string)));
        out.push(format!("{:?}", Meters::parse(text).is_ok_and(|m| m.0 > 0)));
        out.push(format!("{:?}", Meters::parse(text).map_or_else(|e| e.to_string().len() as i32, Meters::into_value)));
    }
    let ok: Result<i32, String> = Ok(s);
    out.push(format!("{:?}", ok.clone().and_then(to_err)));
    out.push(format!("{:?}", ok.clone().and_then(to_err).or_else(recover)));
    out.push(format!("{:?}", ok.clone().map(double).map_err(text_len)));
    out.push(format!("{:?}", ok.clone().and_then(to_err).map_err(text_len)));
    out.push(format!("{:?}", ok.clone().and_then(to_err).unwrap_or_else(|e| e.len() as i32)));
    out.push(format!("{:?}", ok.clone().iter().map(|v| v + 1).collect::<Vec<_>>()));
    out.push(format!("{:?}", ok.clone().ok().map(Meters).ok_or(Problem::Bad("b".into())).map_err(|p| p.describe())));
    out.push(format!("{:?}", Problem::Code(s, 3).describe()));
    let make: fn(i32, u8) -> Problem = Problem::Code;
    let make_bad: fn(String) -> Problem = Problem::Bad;
    out.push(format!("{:?}{:?}", make(s, 7), make_bad("m".into())));
    out.push(format!("{:?}", ["a", "bb"].iter().map(ToString::to_string).map(Problem::Bad).collect::<Vec<_>>()));
    out.push(format!("{:?}", (0..3).zip(5u8..).map(|(a, b)| Problem::Code(a, b)).collect::<Vec<_>>()));
    out.join(" ")
}
