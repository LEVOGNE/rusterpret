use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::Arc;

trait Shape {
    fn area(&self) -> i64;

    fn named(&self) -> String {
        format!("shape of {}", self.area())
    }
}

struct Square(i64);

impl Shape for Square {
    fn area(&self) -> i64 {
        self.0.wrapping_mul(self.0)
    }
}

trait Named {
    fn name(&self) -> String;
}

trait Measured {
    fn size(&self) -> i64;
}

trait Figure: Named + Measured {
    fn figure(&self) -> String {
        format!("{} of {}", self.name(), self.size())
    }
}

struct Disc(i64);

impl Named for Disc {
    fn name(&self) -> String {
        String::from("disc")
    }
}

impl Measured for Disc {
    fn size(&self) -> i64 {
        self.0
    }
}

impl Figure for Disc {}

struct Dot;

impl Shape for Dot {
    fn area(&self) -> i64 {
        0
    }

    fn named(&self) -> String {
        String::from("a dot")
    }
}

struct Unit;

impl Unit {
    fn scaled(self, value: i64) -> i64 {
        value.wrapping_mul(3)
    }

    fn mixed(_: (), left: i32, _: PhantomData<u8>, right: i32) -> i32 {
        left.wrapping_mul(100).wrapping_add(right)
    }

    fn plain(left: i32, right: i32) -> i32 {
        left.wrapping_sub(right)
    }
}

struct Table {
    steps: [fn(i64) -> i64; 3],
    join: fn(&str, &str) -> String,
}

static STEPS: [fn(i32) -> i32; 3] = [
    |value| value.wrapping_add(1),
    |value| value.wrapping_mul(2),
    |value| value.wrapping_sub(7),
];

thread_local! {
    static CALLS: Cell<u32> = const { Cell::new(0) };
    static SEEN: RefCell<Vec<i64>> = RefCell::new(vec![-1]);
    static NAMES: RefCell<String> = const { RefCell::new(String::new()) };
    static COUNTS: RefCell<BTreeMap<char, usize>> = RefCell::new(BTreeMap::from([('z', 26)]));
}

#[repr(align(64))]
struct Line([u8; 3]);

#[repr(align(4096))]
struct Sheet(u8);

struct Apply;

impl Apply {
    fn twice(step: fn(i64) -> i64, value: i64) -> i64 {
        step(step(value))
    }

    fn folded<F: Fn(i64, i64) -> i64>(fold: F, values: &[i64]) -> i64 {
        values.iter().fold(0, |sum, value| fold(sum, *value))
    }

    fn once<F: FnOnce(i32, i32) -> i32>(function: F, left: i32, right: i32) -> i32 {
        function(left, right)
    }

    fn chosen(which: i32) -> fn(i32, i32) -> i32 {
        match which.rem_euclid(3) {
            0 => |left, right| left.wrapping_add(right),
            1 => |left, right| left.wrapping_sub(right),
            _ => |left, right| left.wrapping_mul(right),
        }
    }

    fn queued(start: i64) -> i64 {
        let mut total = 0;
        let mut later: Vec<Box<dyn FnOnce(i64) -> i64>> = Vec::new();
        for step in 1..=4 {
            let name = format!("step {step}");
            later.push(Box::new(move |value| value * step + name.len() as i64));
        }
        later.push(Box::new(|value| value - 1));
        let mut count: Box<dyn FnMut(i64) -> i64> = Box::new(|value| {
            total += value;
            total
        });
        later
            .into_iter()
            .fold(start % 1000, |value, step| count(step(value)) % 100_000)
    }

    fn shared(value: i64) -> String {
        let add: Rc<dyn Fn(i64) -> i64> = Rc::new(move |other| other + value);
        let again = Rc::clone(&add);
        let shout: Arc<dyn Fn(&str) -> String + Send + Sync> = Arc::new(|text| text.to_uppercase());
        let shapes: [Rc<dyn Shape>; 2] = [Rc::new(Square(value % 1000)), Rc::new(Dot)];
        let slice: Rc<[i64]> = Rc::new([value, 2, 3]);
        let total: i64 = slice.iter().sum();
        let names: Vec<String> = shapes.iter().map(|shape| shape.named()).collect();
        format!(
            "{} {} {} {} {} {total}",
            add(1),
            again(2),
            Rc::strong_count(&add),
            shout("loud"),
            names.join("/")
        )
    }

    fn raised(value: i64) -> String {
        let figure: Box<dyn Figure> = Box::new(Disc(value % 1000));
        let shown = figure.figure();
        let size: &dyn Measured = &*figure;
        let name: &dyn Named = &*figure;
        let seen = format!("{} {}", name.name(), size.size());
        let own: Box<dyn Measured> = figure;
        format!("{shown} {seen} {}", own.size() + 1)
    }

    fn placed<T>(value: &T) -> usize {
        std::ptr::from_ref(value) as usize % align_of::<T>()
    }

    fn moved(line: Line, sheet: Sheet) -> usize {
        Self::placed(&line) + Self::placed(&sheet) + line.0.len() + usize::from(sheet.0)
    }

    fn aligned(seed: u8) -> String {
        let (line, sheet) = (Line([seed; 3]), Sheet(seed));
        let boxed = Box::new(Line([1; 3]));
        let listed: Vec<Sheet> = (2..4).map(Sheet).collect();
        format!(
            "{} {} {} {} {}",
            Self::placed(&line),
            Self::placed(&sheet),
            Self::placed(&*boxed),
            Self::placed(&listed[1]),
            Self::moved(line, sheet)
        )
    }

    fn counted(text: &str) -> String {
        COUNTS.with(|counts| {
            let mut counts = counts.borrow_mut();
            for letter in text.chars() {
                *counts.entry(letter).or_default() += 1;
            }
            counts
                .iter()
                .map(|(letter, count)| format!("{letter}{count}"))
                .collect()
        })
    }
}

pub fn run(x: i32) -> String {
    CALLS.with(|calls| calls.set(0));
    SEEN.with(|seen| seen.borrow_mut().truncate(1));
    NAMES.with(|names| names.borrow_mut().clear());
    COUNTS.with(|counts| counts.borrow_mut().retain(|letter, _| *letter == 'z'));
    let wide = i64::from(x);
    let none: fn() -> i32 = || 17;
    let one: fn(i32) -> i32 = |value| value.wrapping_add(1);
    let two: fn(i32, i32) -> i32 = |left, right| left.wrapping_mul(10).wrapping_add(right);
    let three: fn(u8, i64, u128) -> u128 = |small, middle, large| {
        u128::from(small) + (middle as u128 % 1000) * 1000 + large * 1_000_000
    };
    let text: fn(&str, usize) -> String = |text, times| text.repeat(times);
    let pair: fn((i32, bool), ()) -> i32 =
        |(value, flag), ()| if flag { value } else { value.wrapping_neg() };
    let mixed: fn((), i32, PhantomData<u8>, i32) -> i32 = Unit::mixed;
    let closed: fn((), i32, PhantomData<u8>, i32) -> i32 =
        |(), left, _, right| left.wrapping_sub(right);
    let table = Table {
        steps: [
            |value| value + 5,
            |value| value.wrapping_mul(value),
            |value| value.wrapping_neg(),
        ],
        join: |left, right| format!("{left}-{right}"),
    };
    let boxed: Box<dyn Fn(i32) -> i32> = Box::new(|value| value ^ 0x55);
    let once: Box<dyn FnOnce(i32) -> i32> = Box::new(|value| value / 2);
    let kept = wide * 3;
    let holding: Box<dyn FnOnce(i64) -> i64> = Box::new(move |value| value + kept);
    let dynamic: &dyn Fn(i32, i32) -> i32 = &|left, right| left.max(right);
    CALLS.with(|calls| calls.set(calls.get() + 1));
    SEEN.with(|seen| seen.borrow_mut().extend([wide, wide * 2]));
    NAMES.with(|names| names.borrow_mut().push_str("seen"));
    CALLS.with(|calls| calls.set(calls.get() + 1));
    let seen = SEEN.with(|seen| seen.borrow().iter().sum::<i64>());
    let names = NAMES.with(|names| names.borrow().len());
    [
        none().to_string(),
        one(x).to_string(),
        two(x, 3).to_string(),
        three(x as u8, wide, 5).to_string(),
        text("ab", (x.unsigned_abs() % 4) as usize),
        pair((x, x % 2 == 0), ()).to_string(),
        mixed((), x, PhantomData, 9).to_string(),
        closed((), x, PhantomData, 9).to_string(),
        Unit.scaled(wide).to_string(),
        table
            .steps
            .iter()
            .fold(wide, |value, step| step(value))
            .to_string(),
        (table.join)("left", "right"),
        STEPS.iter().fold(x, |value, step| step(value)).to_string(),
        Apply::twice(|value| value * 3 + 1, wide).to_string(),
        Apply::folded(|sum, value| sum * 2 + value, &[wide, 1, 2]).to_string(),
        Apply::chosen(x)(x, 4).to_string(),
        Apply::once(two, x, 6).to_string(),
        Apply::once(Unit::plain, x, 6).to_string(),
        Apply::once(Apply::chosen(x), x, 6).to_string(),
        boxed(x).to_string(),
        once(x).to_string(),
        holding(1).to_string(),
        Apply::queued(wide).to_string(),
        dynamic(x, 20).to_string(),
        CALLS.with(Cell::get).to_string(),
        seen.to_string(),
        names.to_string(),
        Apply::shared(wide),
        Apply::aligned(x as u8),
        Apply::raised(wide),
        Apply::counted("banana"),
        Apply::counted("band"),
    ]
    .join(" ")
}
