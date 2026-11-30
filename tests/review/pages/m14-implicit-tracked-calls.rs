use std::cell::Cell;
use std::fmt;
use std::ops::{AddAssign, Deref, DerefMut, IndexMut, Index, Not};
use std::panic::Location;

thread_local! {
    static SEEN: Cell<u32> = const { Cell::new(0) };
}
#[track_caller]
fn note() {
    let l = Location::caller();
    SEEN.set(l.line() * 1000 + l.column());
}
fn seen() -> u32 {
    SEEN.replace(0)
}

struct Probe(i32);
struct ProbeError;
impl From<ProbeError> for String {
    #[track_caller]
    fn from(_: ProbeError) -> String {
        note();
        "converted".to_string()
    }
}
impl Deref for Probe {
    type Target = i32;
    #[track_caller]
    fn deref(&self) -> &i32 {
        note();
        &self.0
    }
}
impl DerefMut for Probe {
    #[track_caller]
    fn deref_mut(&mut self) -> &mut i32 {
        note();
        &mut self.0
    }
}
impl AddAssign<i32> for Probe {
    #[track_caller]
    fn add_assign(&mut self, o: i32) {
        note();
        self.0 += o;
    }
}
impl PartialEq for Probe {
    #[track_caller]
    fn eq(&self, o: &Probe) -> bool {
        note();
        self.0 == o.0
    }
}
impl PartialOrd for Probe {
    #[track_caller]
    fn partial_cmp(&self, o: &Probe) -> Option<std::cmp::Ordering> {
        note();
        self.0.partial_cmp(&o.0)
    }
}
impl Not for Probe {
    type Output = bool;
    #[track_caller]
    fn not(self) -> bool {
        note();
        self.0 == 0
    }
}
impl Index<u8> for Probe {
    type Output = i32;
    #[track_caller]
    fn index(&self, _: u8) -> &i32 {
        note();
        &self.0
    }
}
impl IndexMut<u8> for Probe {
    #[track_caller]
    fn index_mut(&mut self, _: u8) -> &mut i32 {
        note();
        &mut self.0
    }
}
impl fmt::Display for Probe {
    #[track_caller]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        note();
        write!(f, "{}", self.0)
    }
}
impl Drop for Probe {
    #[track_caller]
    fn drop(&mut self) {
        if self.0 == -99 {
            note();
        }
    }
}
struct Steps(u8);
impl Iterator for Steps {
    type Item = u8;
    #[track_caller]
    fn next(&mut self) -> Option<u8> {
        note();
        if self.0 == 0 {
            None
        } else {
            self.0 -= 1;
            Some(self.0)
        }
    }
}
struct Many;
impl IntoIterator for Many {
    type Item = u8;
    type IntoIter = Steps;
    #[track_caller]
    fn into_iter(self) -> Steps {
        note();
        Steps(0)
    }
}
trait Plain {
    fn plain(&self) -> u32;
}
impl Plain for Probe {
    #[track_caller]
    fn plain(&self) -> u32 {
        let l = Location::caller();
        l.line() * 1000 + l.column()
    }
}
fn question() -> Result<i32, String> {
    let r: Result<i32, ProbeError> = Err(ProbeError);
    let v = r?;
    Ok(v)
}
#[track_caller]
fn closure_inside() -> u32 {
    let inner = || {
        let l = Location::caller();
        l.line() * 1000 + l.column()
    };
    inner()
}
#[track_caller]
fn generic_tracked<T: fmt::Debug>(_: T) -> u32 {
    let l = Location::caller();
    l.line() * 1000 + l.column()
}
#[track_caller]
const fn const_tracked() -> u32 {
    Location::caller().line()
}
const FROM_CONST: u32 = const_tracked();

pub fn run(x: i32) -> u32 {
    let mut probe = Probe(x);
    let other = Probe(x + 1);
    match x {
        0 => {
            let _ = question();
            seen()
        }
        1 => {
            let _n: i32 = *probe;
            seen()
        }
        2 => {
            let _n = probe.abs();
            seen()
        }
        3 => {
            *probe = 5;
            seen()
        }
        4 => {
            probe += 1;
            seen()
        }
        5 => {
            let _ = probe == other;
            seen()
        }
        6 => {
            let _ = probe < other;
            seen()
        }
        7 => {
            let _ = !probe;
            seen()
        }
        8 => {
            let _ = probe[0];
            seen()
        }
        9 => {
            probe[0] = 3;
            seen()
        }
        10 => {
            let _ = format!("{probe}");
            seen()
        }
        11 => {
            let _ = probe.to_string();
            seen()
        }
        12 => {
            for _ in Steps(1) {}
            seen()
        }
        13 => {
            for _ in Many {}
            seen()
        }
        14 => {
            {
                let _dropped = Probe(-99);
            }
            seen()
        }
        15 => {
            drop(Probe(-99));
            seen()
        }
        16 => probe.plain(),
        17 => Plain::plain(&probe),
        18 => {
            let dynamic: &dyn Plain = &probe;
            dynamic.plain()
        }
        19 => closure_inside(),
        20 => generic_tracked(x),
        21 => generic_tracked::<&str>("t"),
        22 => FROM_CONST + const_tracked(),
        23 => {
            let _ = Steps(2).map(|v| v + 1).count();
            seen()
        }
        24 => {
            let _ = probe != other;
            seen()
        }
        25 => {
            let _ = probe >= other;
            seen()
        }
        _ => 0,
    }
}
