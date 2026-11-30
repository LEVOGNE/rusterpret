use std::fmt::Debug;
use std::num::NonZeroU32;
use std::panic::Location;
use std::rc::Rc;

pub trait Shape: Clone + Debug + 'static {
    fn make(seed: u32) -> Self;
    fn mix(self, other: Self) -> Self;
}

macro_rules! integers {
    ($($type:ty),*) => {$(
        impl Shape for $type {
            fn make(seed: u32) -> $type {
                u64::from(seed).wrapping_mul(0x9E37_79B9_7F4A_7C15) as $type
            }

            fn mix(self, other: $type) -> $type {
                self.wrapping_mul(31).wrapping_add(other).rotate_left(3)
            }
        }
    )*};
}

integers!(u8, i16, u32, i64, i128, usize);

impl Shape for () {
    fn make(_: u32) {}

    fn mix(self, _: ()) {}
}

impl Shape for f32 {
    fn make(seed: u32) -> f32 {
        seed as f32 * 0.37 - 1.25
    }

    fn mix(self, other: f32) -> f32 {
        self * 1.5 - other
    }
}

impl Shape for f64 {
    fn make(seed: u32) -> f64 {
        f64::from(seed) * 0.37 - 1.25
    }

    fn mix(self, other: f64) -> f64 {
        self * 1.5 - other
    }
}

impl Shape for bool {
    fn make(seed: u32) -> bool {
        seed % 2 == 1
    }

    fn mix(self, other: bool) -> bool {
        self ^ !other
    }
}

impl Shape for char {
    fn make(seed: u32) -> char {
        char::from_u32(0x41 + seed.wrapping_mul(37) % 0x500).unwrap_or('?')
    }

    fn mix(self, other: char) -> char {
        char::from_u32((self as u32 + other as u32) % 0x2000 + 0x20).unwrap_or('!')
    }
}

impl Shape for (u8, u64) {
    fn make(seed: u32) -> (u8, u64) {
        (seed as u8, u64::from(seed).wrapping_mul(1_000_003))
    }

    fn mix(self, other: (u8, u64)) -> (u8, u64) {
        (
            self.0 ^ other.0.rotate_left(2),
            self.1.wrapping_add(other.1),
        )
    }
}

#[derive(Clone, Debug)]
pub struct Mixed {
    a: u16,
    b: f64,
    c: u8,
}

impl Shape for Mixed {
    fn make(seed: u32) -> Mixed {
        Mixed {
            a: (seed as u16).wrapping_mul(300),
            b: f64::from(seed) / 3.0,
            c: seed as u8,
        }
    }

    fn mix(self, other: Mixed) -> Mixed {
        Mixed {
            a: self.a.wrapping_add(other.a),
            b: self.b - other.b * 0.5,
            c: self.c ^ other.c,
        }
    }
}

impl Shape for Option<u32> {
    fn make(seed: u32) -> Option<u32> {
        (seed % 3 != 0).then(|| seed.wrapping_mul(7))
    }

    fn mix(self, other: Option<u32>) -> Option<u32> {
        self.or(other).map(|value| value.wrapping_add(1))
    }
}

#[derive(Clone, Debug)]
pub enum Figure {
    Circle(f64),
    Rect(u16, u16),
    Empty,
}

impl Shape for Figure {
    fn make(seed: u32) -> Figure {
        match seed % 3 {
            0 => Figure::Circle(f64::from(seed) + 0.5),
            1 => Figure::Rect(seed as u16, 7),
            _ => Figure::Empty,
        }
    }

    fn mix(self, other: Figure) -> Figure {
        match (self, other) {
            (Figure::Circle(r), Figure::Circle(s)) => Figure::Circle(r + s),
            (Figure::Rect(w, h), Figure::Rect(v, k)) => Figure::Rect(w.wrapping_add(k), h ^ v),
            (Figure::Empty, other) => other,
            (kept, _) => kept,
        }
    }
}

impl Shape for [u32; 3] {
    fn make(seed: u32) -> [u32; 3] {
        [seed, seed.wrapping_mul(2), seed ^ 0x55]
    }

    fn mix(self, other: [u32; 3]) -> [u32; 3] {
        [
            self[0].wrapping_add(other[2]),
            self[1] ^ other[1],
            self[2].wrapping_sub(other[0]),
        ]
    }
}

const WORDS: [&str; 5] = ["", "a", "zwei", "trois€", "ünf  "];

impl Shape for &'static str {
    fn make(seed: u32) -> &'static str {
        WORDS[seed as usize % WORDS.len()]
    }

    fn mix(self, other: &'static str) -> &'static str {
        if other.len() > self.len() {
            other
        } else {
            self
        }
    }
}

impl Shape for String {
    fn make(seed: u32) -> String {
        format!("s{seed}é")
    }

    fn mix(mut self, other: String) -> String {
        self.push_str(&other);
        if self.chars().count() > 24 {
            self = self.chars().rev().take(12).collect();
        }
        self
    }
}

impl Shape for Vec<u8> {
    fn make(seed: u32) -> Vec<u8> {
        (0..seed % 6).map(|value| value as u8 * 3).collect()
    }

    fn mix(mut self, other: Vec<u8>) -> Vec<u8> {
        self.extend(other);
        self.truncate(10);
        self
    }
}

impl Shape for Box<u64> {
    fn make(seed: u32) -> Box<u64> {
        Box::new(u64::from(seed).wrapping_mul(0x9E37_79B9))
    }

    fn mix(self, other: Box<u64>) -> Box<u64> {
        Box::new(self.rotate_left(5) ^ *other)
    }
}

impl Shape for [u64; 16] {
    fn make(seed: u32) -> [u64; 16] {
        std::array::from_fn(|index| (index as u64 + 1).wrapping_mul(u64::from(seed)))
    }

    fn mix(self, other: [u64; 16]) -> [u64; 16] {
        std::array::from_fn(|index| self[index].wrapping_add(other[15 - index]))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit;

impl Shape for Unit {
    fn make(_: u32) -> Unit {
        Unit
    }

    fn mix(self, _: Unit) -> Unit {
        Unit
    }
}

static NUMBERS: [u32; 4] = [11, 22, 33, 44];

impl Shape for Option<&'static u32> {
    fn make(seed: u32) -> Option<&'static u32> {
        (seed % 3 != 0).then(|| &NUMBERS[seed as usize % NUMBERS.len()])
    }

    fn mix(self, other: Option<&'static u32>) -> Option<&'static u32> {
        match (self, other) {
            (Some(left), Some(right)) => Some(left.max(right)),
            (left, right) => left.or(right),
        }
    }
}

impl Shape for Option<NonZeroU32> {
    fn make(seed: u32) -> Option<NonZeroU32> {
        NonZeroU32::new(seed % 4 * 9)
    }

    fn mix(self, other: Option<NonZeroU32>) -> Option<NonZeroU32> {
        self.or(other).map(|value| value.saturating_add(1))
    }
}

impl Shape for Rc<str> {
    fn make(seed: u32) -> Rc<str> {
        Rc::from(format!("r{seed}").as_str())
    }

    fn mix(self, other: Rc<str>) -> Rc<str> {
        Rc::from(format!(
            "{}{}",
            &self[..self.len().min(6)],
            &other[..other.len().min(6)]
        ))
    }
}

static TABLE: [i32; 6] = [-3, 0, 5, 8, 13, 21];

impl Shape for &'static [i32] {
    fn make(seed: u32) -> &'static [i32] {
        &TABLE[seed as usize % 3..]
    }

    fn mix(self, other: &'static [i32]) -> &'static [i32] {
        if self.len() <= other.len() {
            self
        } else {
            other
        }
    }
}

impl Shape for (Unit, u8, Unit) {
    fn make(seed: u32) -> (Unit, u8, Unit) {
        (Unit, seed as u8, Unit)
    }

    fn mix(self, other: (Unit, u8, Unit)) -> (Unit, u8, Unit) {
        (Unit, self.1 ^ other.1.rotate_left(1), Unit)
    }
}

impl Shape for Result<u8, String> {
    fn make(seed: u32) -> Result<u8, String> {
        if seed % 2 == 0 {
            Ok(seed as u8)
        } else {
            Err(format!("e{seed}"))
        }
    }

    fn mix(self, other: Result<u8, String>) -> Result<u8, String> {
        match (self, other) {
            (Ok(left), Ok(right)) => Ok(left.wrapping_add(right)),
            (Err(error), _) | (_, Err(error)) => Err(error),
        }
    }
}

pub struct Mixer(u8);

pub struct Plain;

pub trait Named {
    fn name(&self) -> String;
}

impl Named for Mixer {
    fn name(&self) -> String {
        format!("mixer {}", self.0)
    }
}

macro_rules! pattern {
    ($module:ident [$x:ident, $y:ident] ($($arg:ident : $type:ty),*) => $body:expr; ($($value:expr),*)) => {
        mod $module {
            use super::*;

            fn plain<T: Shape>($($arg: $type),*) -> T {
                $body
            }

            #[track_caller]
            fn tracked<T: Shape>($($arg: $type),*) -> (T, u32, u32) {
                let location = Location::caller();
                ($body, location.line(), location.column())
            }

            fn apply<T: Shape, F: Fn($($type),*) -> T>(function: F, $($arg: $type),*) -> T {
                function($($arg),*)
            }

            fn maker<T: Shape>(tag: u8) -> impl Fn($($type),*) -> T {
                move |$($arg: $type),*| ($body).mix(T::make(u32::from(tag)))
            }

            pub trait Combine<T> {
                fn combine(&self, $($arg: $type),*) -> T;
            }

            impl<T: Shape> Combine<T> for Mixer {
                fn combine(&self, $($arg: $type),*) -> T {
                    ($body).mix(T::make(u32::from(self.0)))
                }
            }

            impl<T: Shape> Combine<T> for Plain {
                fn combine(&self, $($arg: $type),*) -> T {
                    $body
                }
            }

            pub trait Both<T>: Named + Combine<T> {}

            impl<T: Shape> Both<T> for Mixer {}

            pub trait Consume<T> {
                fn consume(self: Box<Self>, $($arg: $type),*) -> T;
            }

            impl<T: Shape> Consume<T> for Mixer {
                fn consume(self: Box<Self>, $($arg: $type),*) -> T {
                    ($body).mix(T::make(u32::from(self.0) + 1))
                }
            }

            struct Holder<T: Shape> {
                function: fn($($type),*) -> T,
            }

            fn statically<T: Shape, C: Combine<T>>(combiner: &C, $($arg: $type),*) -> T {
                combiner.combine($($arg),*)
            }

            pub fn call<T: Shape>(kind: u32, $x: T, $y: T) -> String {
                let _ = (&$x, &$y);
                match kind {
                    0 => format!("{:?}", plain::<T>($($value),*)),
                    1 => {
                        let function: fn($($type),*) -> T = plain::<T>;
                        format!("{:?}", function($($value),*))
                    }
                    2 => {
                        let function: fn($($type),*) -> T = |$($arg),*| $body;
                        format!("{:?}", function($($value),*))
                    }
                    3 => format!("{:?}", apply(|$($arg: $type),*| $body, $($value),*)),
                    4 => {
                        let function: &dyn Fn($($type),*) -> T = &|$($arg: $type),*| $body;
                        format!("{:?}", function($($value),*))
                    }
                    5 => {
                        let (tag, unit) = (String::from("ab"), Unit);
                        let function = move |$($arg: $type),*| {
                            let Unit = unit;
                            ($body).mix(T::make(tag.len() as u32))
                        };
                        format!("{:?}", function($($value),*))
                    }
                    6 => {
                        let mut count = 0u32;
                        let mut counted = |$($arg: $type),*| {
                            count += 1;
                            $body
                        };
                        let function: &mut dyn FnMut($($type),*) -> T = &mut counted;
                        let result = function($($value),*);
                        format!("{result:?} {count}")
                    }
                    7 => {
                        let owned = String::from("abc");
                        let function: Box<dyn FnOnce($($type),*) -> T> =
                            Box::new(move |$($arg: $type),*| ($body).mix(T::make(owned.len() as u32)));
                        format!("{:?}", function($($value),*))
                    }
                    8 => format!("{:?}", statically(&Mixer(4), $($value),*)),
                    9 => {
                        let combiner: &dyn Combine<T> = &Mixer(5);
                        format!("{:?}", combiner.combine($($value),*))
                    }
                    10 => {
                        let combiner: &dyn Combine<T> = &Plain;
                        format!("{:?}", combiner.combine($($value),*))
                    }
                    11 => {
                        let combiner: Box<dyn Combine<T>> = Box::new(Mixer(6));
                        format!("{:?}", combiner.combine($($value),*))
                    }
                    12 => {
                        let combiner: Rc<dyn Combine<T>> = Rc::new(Mixer(7));
                        format!("{:?}", combiner.combine($($value),*))
                    }
                    13 => {
                        let both: &dyn Both<T> = &Mixer(8);
                        let combiner: &dyn Combine<T> = both;
                        format!("{} {:?}", both.name(), combiner.combine($($value),*))
                    }
                    14 => format!("{:?}", tracked::<T>($($value),*)),
                    15 => format!("{:?}", maker::<T>(9)($($value),*)),
                    16 => {
                        let table: [fn($($type),*) -> T; 2] = [plain::<T>, |$($arg),*| ($body).mix(T::make(2))];
                        format!("{:?}", table[1]($($value),*))
                    }
                    17 => {
                        let holder = Holder { function: plain::<T> };
                        format!("{:?}", (holder.function)($($value),*))
                    }
                    18 => {
                        let consumer: Box<dyn Consume<T>> = Box::new(Mixer(10));
                        format!("{:?}", consumer.consume($($value),*))
                    }
                    19 => {
                        let function: Rc<dyn Fn($($type),*) -> T> = Rc::new(|$($arg: $type),*| $body);
                        format!("{:?}", function($($value),*))
                    }
                    _ => String::from("no kind"),
                }
            }
        }
    };
}

pattern!(single [x, y] (a: T) => a.mix(T::make(7)); (x));
pattern!(pair [x, y] (a: T, b: T) => a.mix(b); (x, y));
pattern!(unit_first [x, y] (z: Unit, a: T, b: T) => { let Unit = z; a.mix(b) }; (Unit, x, y));
pattern!(empty_inside [x, y] (a: T, z: (), b: T, n: u8) => { let () = z; a.mix(b).mix(T::make(u32::from(n))) }; (x, (), y, 3));
pattern!(scattered [x, y] (n: u128, a: T, f: f32, b: T, c: char) => a.mix(T::make(n as u32)).mix(b).mix(T::make(f as u32)).mix(T::make(c as u32)); ((1 << 100) | 9, x, 2.5, y, 'q'));
pattern!(large [x, y] (a: T, big: [u64; 12], b: T) => a.mix(T::make(big[11] as u32)).mix(b); (x, [7; 12], y));
pattern!(borrowed [x, y] (s: &str, a: &T, b: T) => a.clone().mix(b).mix(T::make(s.len() as u32)); ("four", &x, y));
pattern!(sliced [x, y] (a: T, rest: &[u8], b: T) => a.mix(T::make(rest.iter().map(|value| u32::from(*value)).sum())).mix(b); (x, &[1, 2, 3], y));
pattern!(boxed [x, y] (a: Box<T>, b: T, z: Unit) => { let Unit = z; (*a).mix(b) }; (Box::new(x), y, Unit));
pattern!(tupled [x, y] (both: (T, T), k: i8) => { let (a, b) = both; if k < 0 { b.mix(a) } else { a.mix(b) } }; ((x, y), -1));

pub const SHAPES: u32 = 28;
pub const PATTERNS: u32 = 10;
pub const KINDS: u32 = 20;
pub const SEEDS: u32 = 4;

fn through<T: Shape>(pattern: u32, kind: u32, seed: u32) -> String {
    let (x, y) = (T::make(seed * 2 + 1), T::make(seed * 5 + 2));
    match pattern {
        0 => single::call(kind, x, y),
        1 => pair::call(kind, x, y),
        2 => unit_first::call(kind, x, y),
        3 => empty_inside::call(kind, x, y),
        4 => scattered::call(kind, x, y),
        5 => large::call(kind, x, y),
        6 => borrowed::call(kind, x, y),
        7 => sliced::call(kind, x, y),
        8 => boxed::call(kind, x, y),
        9 => tupled::call(kind, x, y),
        _ => String::from("no pattern"),
    }
}

pub fn code(shape: u32, pattern: u32, kind: u32, seed: u32) -> i32 {
    (((shape * 16 + pattern) * 32 + kind) * 4 + seed) as i32
}

pub fn cases() -> Vec<i32> {
    let mut all = Vec::new();
    for shape in 0..SHAPES {
        for pattern in 0..PATTERNS {
            for kind in 0..KINDS {
                for seed in 0..SEEDS {
                    all.push(code(shape, pattern, kind, seed));
                }
            }
        }
    }
    all
}

pub fn run(x: i32) -> String {
    let code = x as u32;
    let (shape, pattern, kind, seed) = (code >> 11, (code >> 7) & 15, (code >> 2) & 31, code & 3);
    match shape {
        0 => through::<()>(pattern, kind, seed),
        1 => through::<u8>(pattern, kind, seed),
        2 => through::<i16>(pattern, kind, seed),
        3 => through::<u32>(pattern, kind, seed),
        4 => through::<i64>(pattern, kind, seed),
        5 => through::<i128>(pattern, kind, seed),
        6 => through::<usize>(pattern, kind, seed),
        7 => through::<f32>(pattern, kind, seed),
        8 => through::<f64>(pattern, kind, seed),
        9 => through::<bool>(pattern, kind, seed),
        10 => through::<char>(pattern, kind, seed),
        11 => through::<(u8, u64)>(pattern, kind, seed),
        12 => through::<Mixed>(pattern, kind, seed),
        13 => through::<Option<u32>>(pattern, kind, seed),
        14 => through::<Figure>(pattern, kind, seed),
        15 => through::<[u32; 3]>(pattern, kind, seed),
        16 => through::<&'static str>(pattern, kind, seed),
        17 => through::<String>(pattern, kind, seed),
        18 => through::<Vec<u8>>(pattern, kind, seed),
        19 => through::<Box<u64>>(pattern, kind, seed),
        20 => through::<[u64; 16]>(pattern, kind, seed),
        21 => through::<Unit>(pattern, kind, seed),
        22 => through::<Option<&'static u32>>(pattern, kind, seed),
        23 => through::<Option<NonZeroU32>>(pattern, kind, seed),
        24 => through::<Rc<str>>(pattern, kind, seed),
        25 => through::<&'static [i32]>(pattern, kind, seed),
        26 => through::<(Unit, u8, Unit)>(pattern, kind, seed),
        27 => through::<Result<u8, String>>(pattern, kind, seed),
        _ => String::from("no shape"),
    }
}
