use std::fmt::{self, Binary, Debug, Display, LowerExp, LowerHex, Octal, Pointer, UpperHex, Write as FmtWrite};
use std::io::Write as IoWrite;

struct Money(i64);
impl Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = format!("{}.{:02}", self.0 / 100, self.0.abs() % 100);
        f.pad(&text)
    }
}
struct Flags(u8);
impl Debug for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            write!(f, "Flags(\n    {:#010b}\n)", self.0)
        } else {
            write!(f, "Flags({:#b})", self.0)
        }
    }
}
impl Binary for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Binary::fmt(&self.0, f)
    }
}
impl LowerHex for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "flags:")?;
        LowerHex::fmt(&self.0, f)
    }
}
struct Inspect;
impl Display for Inspect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "w={:?} p={:?} fill={:?} plus={} minus={} alt={} zero={} align={}",
            f.width(),
            f.precision(),
            f.fill(),
            f.sign_plus(),
            f.sign_minus(),
            f.alternate(),
            f.sign_aware_zero_pad(),
            match f.align() {
                Some(fmt::Alignment::Left) => "left",
                Some(fmt::Alignment::Right) => "right",
                Some(fmt::Alignment::Center) => "center",
                None => "none",
            }
        )
    }
}
#[derive(Debug, Clone, PartialEq, Default)]
struct Deep {
    name: String,
    values: Vec<(u8, Option<char>)>,
    inner: Option<Box<Deep>>,
    unit: (),
    tuple: (i8, f32),
}
#[derive(Debug)]
enum Kind {
    Unit,
    Tuple(i32, String),
    Struct { a: u8, b: [bool; 2] },
}
struct Builder;
impl Debug for Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Builder").field("list", &[1, 2]).field("text", &"t").finish_non_exhaustive()?;
        f.write_str(" ")?;
        f.debug_tuple("T").field(&1).field(&Kind::Unit).finish()?;
        f.write_str(" ")?;
        f.debug_list().entries([1, 2, 3].iter().map(|v| v * 2)).finish()?;
        f.write_str(" ")?;
        f.debug_map().entries([("a", 1), ("b", 2)]).finish()?;
        f.write_str(" ")?;
        f.debug_set().entry(&'x').entry(&'y').finish()
    }
}
struct Counter(usize);
impl FmtWrite for Counter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.0 += s.len();
        if self.0 > 40 { Err(fmt::Error) } else { Ok(()) }
    }
}
struct Upper(Vec<u8>);
impl IoWrite for Upper {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let take = buf.len().min(3);
        self.0.extend(buf[..take].iter().map(|b| b.to_ascii_uppercase()));
        Ok(take)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.0.push(b'!');
        Ok(())
    }
}
fn takes_arguments(args: fmt::Arguments<'_>) -> String {
    format!("[{}|{:?}]", args, args.as_str())
}
fn through_dyn(items: &[&dyn Display]) -> String {
    items.iter().map(|d| format!("{d:>6}")).collect::<Vec<_>>().join("")
}
fn generic_format<T: Display + Debug + LowerHex + UpperHex + Octal + Binary + LowerExp>(v: T) -> String {
    format!("{v} {v:?} {v:x} {v:#X} {v:o} {v:#b} {v:e} {v:>8} {v:<8}| {v:^8} {v:+} {v:08}")
}

pub fn run(x: i32) -> String {
    let s = x % 1000;
    let mut out = Vec::new();
    out.push(format!("{}|{:>10}|{:<10}|{:^10}|{:*^11}|{:07}", Money(s as i64 * 7), Money(1234), Money(-5), Money(99), Money(100000), Money(1)));
    out.push(format!("{:?} {:#?} {:b} {:#x} {:>12x}", Flags(5), Flags(5), Flags(6), Flags(255), Flags(16)));
    out.push(format!("{}", Inspect));
    out.push(format!("{:>+#012.3}", Inspect));
    out.push(format!("{:_<5}", Inspect));
    out.push(format!("{:^-1$.2$}", Inspect, 7, 2));
    let width = 9;
    let precision = 2;
    out.push(format!("{:width$.precision$}|{:>1$}|{:.*}|{:w2$}|{0:.p2$}", 3.14159, 6, 3, 2.71828, 1.5, w2 = 4, p2 = 0));
    out.push(format!("{0} {1} {0} {name} {name:?} {}", "a", "b", name = "n"));
    let deep = Deep { name: "d".into(), values: vec![(1, Some('a')), (2, None)], inner: Some(Box::new(Deep::default())), unit: (), tuple: (-1, 0.5) };
    out.push(format!("{deep:?}"));
    out.push(format!("{deep:#?}"));
    out.push(format!("{:?} {:?} {:?}", Kind::Unit, Kind::Tuple(s, "t".into()), Kind::Struct { a: 1, b: [true, false] }));
    out.push(format!("{:#?}", Kind::Struct { a: 1, b: [true, false] }));
    out.push(format!("{Builder:?}"));
    out.push(format!("{Builder:#?}"));
    let mut counter = Counter(0);
    let first = write!(counter, "{} and {}", "some text", s);
    let second = write!(counter, "{:>30}", "long enough to fail");
    out.push(format!("{first:?} {second:?} {}", counter.0));
    let mut upper = Upper(Vec::new());
    write!(upper, "hello {}", "world").unwrap();
    upper.flush().unwrap();
    writeln!(upper, "{s}").unwrap();
    out.push(String::from_utf8(upper.0).unwrap());
    out.push(takes_arguments(format_args!("static only")));
    out.push(takes_arguments(format_args!("with {} argument", s)));
    out.push(through_dyn(&[&s, &"str", &'c', &1.5, &true, &Money(250), &String::from("own")]));
    out.push(generic_format(s));
    out.push(generic_format(s as u8));
    out.push(generic_format(s as i64 * 1_000_000_007));
    out.push(generic_format(u128::MAX - s as u128));
    out.push(format!("{:e} {:E} {:.3e} {:10.2} {:+} {:?} {:?} {:?}", 1234.5f64, 0.00012f32, 123456.0f64, -1.005, 0.0, f64::NAN, -f64::INFINITY, 1e21));
    out.push(format!("{:?} {:?} {:?} {:?} {}", 0.1 + 0.2, 1.0f32 / 3.0, f64::MIN_POSITIVE, 1e-7, 100000000.0f32));
    out.push(format!("{:?} {:?} {} {:?}", 'a', '\n', '\u{1F600}', "tab\t\"quote\" \u{7f} é"));
    out.push(format!("{:5}|{:<5}|{:^5}|{:>5}|{:05}|{:#06x}|{:#o}", true, 'x', "ab", 1u8, -3i8, 255, 8));
    out.push(format!("{:?} {:?} {:?}", (1,), ((),), [[0u8; 2]; 2]));
    out.push(format!("{:?} {:?}", Some(&Some(Box::new(3))), Ok::<&str, ()>("r")));
    out.push(format!("{:3?}|{:<4?}|{:#06x?}|{:02X?}", 1, Some(2), 255, [10u8, 11]));
    let mut text = String::new();
    for (i, word) in ["a", "b", "c"].iter().enumerate() {
        write!(text, "{i}={word};").unwrap();
    }
    writeln!(text).unwrap();
    text.write_char('z').unwrap();
    text.write_fmt(format_args!("{:>3}", 7)).unwrap();
    out.push(text);
    let pointer: &dyn Pointer = &&s;
    out.push(format!("{}", format!("{pointer:p}").starts_with("0x")));
    out.push(s.to_string() + &1.5f32.to_string() + &'c'.to_string() + &true.to_string() + &"s".to_string() + &String::from("t").to_string());
    out.push(format!("{}", format_args!("{}{}", format_args!("{}", 1), format_args!("{:?}", "2"))));
    out.join(" ")
}
