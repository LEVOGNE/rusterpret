use std::fmt::Debug;
use std::rc::Rc;

trait Describe {
    fn describe(&self) -> String;
    fn twice(&self) -> String {
        format!("{0}{0}", self.describe())
    }
}
impl Describe for i32 {
    fn describe(&self) -> String {
        format!("i32:{self}")
    }
}
impl Describe for &i32 {
    fn describe(&self) -> String {
        format!("ref:{self}")
    }
}
impl Describe for &mut i32 {
    fn describe(&self) -> String {
        format!("mut:{self}")
    }
}
impl Describe for str {
    fn describe(&self) -> String {
        format!("str:{self}")
    }
}
impl Describe for String {
    fn describe(&self) -> String {
        format!("string:{self}")
    }
}
impl<T: Describe> Describe for [T] {
    fn describe(&self) -> String {
        format!("slice[{}]", self.iter().map(|t| t.describe()).collect::<Vec<_>>().join(","))
    }
}
impl<T: Describe, const N: usize> Describe for [T; N] {
    fn describe(&self) -> String {
        format!("array{N}[{}]", self.iter().map(|t| t.describe()).collect::<Vec<_>>().join(","))
    }
}
impl<T: Describe> Describe for Vec<T> {
    fn describe(&self) -> String {
        format!("vec{}", self.len())
    }
    fn twice(&self) -> String {
        "vec twice".to_string()
    }
}
impl<T: Describe + ?Sized> Describe for Box<T> {
    fn describe(&self) -> String {
        format!("box({})", (**self).describe())
    }
}
impl<A: Describe, B: Describe> Describe for (A, B) {
    fn describe(&self) -> String {
        format!("({};{})", self.0.describe(), self.1.describe())
    }
}
impl Describe for () {
    fn describe(&self) -> String {
        "unit".to_string()
    }
}
impl Describe for fn(i32) -> i32 {
    fn describe(&self) -> String {
        format!("fn->{}", self(1))
    }
}
impl<T: Describe> Describe for Option<T> {
    fn describe(&self) -> String {
        match self {
            Some(t) => format!("some({})", t.describe()),
            None => "none".to_string(),
        }
    }
}
impl Describe for dyn Debug {
    fn describe(&self) -> String {
        format!("dyn:{self:?}")
    }
}

struct Wrapper(i32);
impl Wrapper {
    fn describe(&self) -> String {
        format!("inherent:{}", self.0)
    }
    fn value(&self) -> i32 {
        self.0
    }
}
impl Describe for Wrapper {
    fn describe(&self) -> String {
        format!("trait:{}", self.0)
    }
}
trait Other {
    fn describe(&self) -> String;
    fn value(&self) -> i32;
}
impl Other for Wrapper {
    fn describe(&self) -> String {
        format!("other:{}", self.0)
    }
    fn value(&self) -> i32 {
        -self.0
    }
}
trait ByValue {
    fn take(self) -> String;
}
impl ByValue for Wrapper {
    fn take(self) -> String {
        "by value".to_string()
    }
}
impl ByValue for &Wrapper {
    fn take(self) -> String {
        "by ref".to_string()
    }
}
impl ByValue for &mut Wrapper {
    fn take(self) -> String {
        "by mut".to_string()
    }
}
trait Convert<T> {
    fn convert(&self) -> T;
}
impl Convert<i64> for Wrapper {
    fn convert(&self) -> i64 {
        self.0 as i64 * 2
    }
}
impl Convert<String> for Wrapper {
    fn convert(&self) -> String {
        format!("w{}", self.0)
    }
}
impl Convert<(u8, bool)> for Wrapper {
    fn convert(&self) -> (u8, bool) {
        (self.0 as u8, self.0 > 0)
    }
}
trait Named {
    const NAME: &'static str;
    fn name(&self) -> &'static str {
        Self::NAME
    }
    fn make() -> Self
    where
        Self: Sized;
}
impl Named for u8 {
    const NAME: &'static str = "u8";
    fn make() -> u8 {
        8
    }
}
impl Named for bool {
    const NAME: &'static str = "bool";
    fn make() -> bool {
        true
    }
    fn name(&self) -> &'static str {
        if *self { "yes" } else { "no" }
    }
}
fn make_pair<A: Named + Debug, B: Named + Debug>() -> String {
    let (a, b) = (A::make(), B::make());
    format!("{}={a:?} {}={b:?} {} {}", A::NAME, B::NAME, a.name(), b.name())
}
fn generic_describe<T: Describe + ?Sized>(t: &T) -> String {
    t.describe() + "|" + &t.twice()
}

pub fn run(x: i32) -> String {
    let s = x % 100;
    let mut out = Vec::new();
    let mut m = s;
    out.push(s.describe());
    out.push((&s).describe());
    out.push((&&s).describe());
    out.push((&mut m).describe());
    out.push(Describe::describe(&s));
    out.push(Describe::describe(&&s));
    out.push(<i32 as Describe>::describe(&s));
    out.push(<&i32 as Describe>::describe(&&s));
    out.push("lit".describe());
    out.push(String::from("owned").describe());
    out.push(String::from("owned").as_str().describe());
    out.push([s, 2].describe());
    out.push([s, 2][..].describe());
    out.push(vec![s, 2].describe());
    out.push(vec![s, 2].as_slice().describe());
    out.push(vec![s, 2].twice());
    out.push([[s]; 2].describe());
    out.push(Box::new(s).describe());
    out.push(Box::new([s]).describe());
    out.push((Box::new([s, 1]) as Box<[i32]>).describe());
    out.push(Box::<str>::from("boxed").describe());
    out.push((s, "t").describe_pair());
    out.push(((), (s, ())).describe());
    out.push(().twice());
    out.push((i32::abs as fn(i32) -> i32).describe());
    out.push(Some(Some(s)).describe());
    out.push(None::<()>.describe());
    out.push((&s as &dyn Debug).describe());
    out.push(Rc::new(s).describe());
    out.push(Rc::new(vec![s]).describe());
    out.push(generic_describe(&s));
    out.push(generic_describe("g"));
    out.push(generic_describe(&[s][..]));
    out.push(generic_describe(&vec![Some(s)]));
    out.push(generic_describe::<dyn Debug>(&"d"));
    let mut w = Wrapper(s);
    out.push(w.describe());
    out.push(Describe::describe(&w));
    out.push(Other::describe(&w));
    out.push(<Wrapper as Other>::describe(&w));
    out.push(w.twice());
    out.push(w.value().to_string());
    out.push(Other::value(&w).to_string());
    out.push((&w).take());
    out.push((&mut w).take());
    out.push(ByValue::take(&w));
    let r = &w;
    out.push(r.take());
    let i: i64 = w.convert();
    let t: String = w.convert();
    let p: (u8, bool) = w.convert();
    out.push(format!("{i} {t} {p:?} {}", Convert::<i64>::convert(&w) + 1));
    out.push(<Wrapper as Convert<String>>::convert(&w));
    out.push(w.take());
    out.push(make_pair::<u8, bool>());
    out.push(make_pair::<bool, u8>());
    out.push(format!("{} {}", 5u8.name(), false.name()));
    let parsed: (i32, f64, bool, char, String) =
        ("12".parse().unwrap_or(0), "1.5".parse().unwrap_or(0.0), "true".parse().unwrap_or(false), "c".parse().unwrap_or('x'), "s".parse().unwrap_or_default());
    out.push(format!("{parsed:?}"));
    let converted: (i64, f64, String, Vec<u8>, Box<str>, Option<i32>, Rc<str>) =
        (s.into(), s.into(), "a".into(), "bc".into(), "d".into(), s.into(), "e".into());
    out.push(format!("{converted:?}"));
    let sums: (i32, i64, f64, u8) = ([1, 2].iter().sum(), [1i64, 2].iter().sum(), [1.5, 2.0].iter().sum(), [1u8, 2].into_iter().sum());
    out.push(format!("{sums:?}"));
    let defaults: (i32, String, Vec<u8>, Option<i32>, (bool, char), [u8; 3]) = Default::default();
    out.push(format!("{defaults:?}"));
    out.join(" ")
}

trait DescribePair {
    fn describe_pair(&self) -> String;
}
impl DescribePair for (i32, &str) {
    fn describe_pair(&self) -> String {
        format!("pair({},{})", self.0.describe(), self.1.describe())
    }
}
