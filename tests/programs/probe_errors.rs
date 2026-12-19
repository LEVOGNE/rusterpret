use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::hint::black_box;
use std::panic;

struct Shown;

impl fmt::Display for Shown {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        panic!("in display")
    }
}

trait Speaks {
    fn speak(&self, x: i32) -> i32;
    fn twice(&self, x: i32) -> i32 {
        self.speak(x) + black_box(i32::MAX)
    }
}

struct Dog;

impl Speaks for Dog {
    fn speak(&self, x: i32) -> i32 {
        panic!("dog {x}")
    }
}

struct Cat;

impl Speaks for Cat {
    fn speak(&self, x: i32) -> i32 {
        x
    }
}

struct Counting(i32);

impl Iterator for Counting {
    type Item = i32;
    fn next(&mut self) -> Option<i32> {
        self.0 += 1;
        if self.0 > 2 {
            panic!("iterator at {}", self.0);
        }
        Some(self.0)
    }
}

struct Falls;

impl Drop for Falls {
    fn drop(&mut self) {
        panic!("in drop");
    }
}

#[track_caller]
fn tracked_outer(x: i32) -> i32 {
    tracked_inner(x)
}

#[track_caller]
fn tracked_inner(x: i32) -> i32 {
    panic!("tracked {x}")
}

#[track_caller]
fn tracked_unwrap(value: Option<i32>) -> i32 {
    value.unwrap()
}

const fn folded(x: i32) -> i32 {
    x + i32::MAX
}

fn applied<F: Fn(i32) -> i32>(change: F, x: i32) -> i32 {
    change(x)
}

#[derive(Debug)]
struct Wide {
    first: i32,
    second: &'static str,
}

pub fn run(x: i32) -> i32 {
    let zero = black_box(0);
    let items = black_box(vec![1, 2, 3]);
    let text = black_box("é");
    let none: Option<i32> = black_box(None);
    match x {
        1 => items[black_box(0)..=black_box(usize::MAX)].len() as i32,
        2 => items[black_box(3)..black_box(2)].len() as i32,
        3 => items.split_at(black_box(9)).0.len() as i32,
        4 => (black_box(7i128) / black_box(0i128)) as i32,
        5 => (black_box(i128::MIN) / black_box(-1i128)) as i32,
        6 => (black_box(250u8) + black_box(10u8)) as i32,
        7 => (black_box(i64::MAX) * black_box(2i64)) as i32,
        8 => (black_box(0usize) - black_box(1usize)) as i32,
        9 => (-black_box(i16::MIN)) as i32,
        10 => (black_box(1u128) << black_box(200u32)) as i32,
        11 => (black_box(isize::MIN) % black_box(-1isize)) as i32,
        12 => [i32::MAX, x].iter().sum(),
        13 => black_box(10i32).pow(black_box(40)),
        14 => black_box(i32::MIN).abs(),
        15 => {
            let cell = RefCell::new(1);
            let _held = cell.borrow_mut();
            *cell.borrow_mut()
        }
        16 => tracked_outer(x),
        17 => tracked_unwrap(none),
        18 => {
            let speaker: Box<dyn Speaks> = black_box(Box::new(Dog));
            speaker.speak(x)
        }
        19 => {
            let mut total = 0;
            for item in Counting(0) {
                total += item;
            }
            total
        }
        20 => panic::panic_any(42i32),
        21 => panic::panic_any(String::from("owned payload")),
        22 => todo!(),
        23 => unimplemented!("later {x}"),
        24 => {
            assert_ne!(x, 24, "equal {}", x);
            0
        }
        25 => {
            assert_eq!(x, zero, "with a message {}", x);
            0
        }
        26 => {
            debug_assert!(x == zero);
            0
        }
        27 => {
            let bad: Result<i32, Wide> = black_box(Err(Wide {
                first: 1,
                second: "two\nlines",
            }));
            bad.expect("wide")
        }
        28 => Some(x).map(|_| none.unwrap()).unwrap_or(0),
        29 => {
            let map: HashMap<&str, i32> = HashMap::new();
            map[black_box("missing")]
        }
        30 => {
            let queue: VecDeque<i32> = VecDeque::new();
            queue[black_box(4)]
        }
        31 => text[..black_box(1)].len() as i32,
        32 => {
            let mut items = items;
            items.remove(black_box(9))
        }
        33 => {
            let mut target = [0; 2];
            target.copy_from_slice(&items);
            target[0]
        }
        34 => items.chunks(black_box(0)).count() as i32,
        35 => u32::from_str_radix("1", black_box(99)).unwrap_or(0) as i32,
        36 => black_box("12x").parse::<i32>().unwrap(),
        37 => {
            let _falls = Falls;
            x
        }
        38 => {
            let joined = std::thread::spawn(move || -> i32 { panic!("in thread {x}") }).join();
            joined.unwrap()
        }
        39 => {
            let caught = panic::catch_unwind(|| black_box(i32::MAX) + black_box(1));
            black_box(caught.is_err());
            std::process::abort()
        }
        40 => {
            let caught = panic::catch_unwind(|| black_box(i32::MAX) + black_box(1));
            black_box(caught.is_err());
            std::process::exit(5)
        }
        41 => {
            panic::set_hook(Box::new(|info| {
                eprintln!("own hook: {info}");
            }));
            panic!("hooked {x}")
        }
        42 => panic!("{}", black_box("first:\nsecond:\nthird")),
        43 => unreachable!(),
        44 => {
            assert!(black_box(false));
            0
        }
        45 => folded(black_box(x)),
        46 => applied(|value| black_box(value) / zero, x),
        47 => black_box(x).wrapping_div(zero),
        48 => black_box(1u32).checked_div(black_box(0)).unwrap() as i32,
        49 => (black_box(1u64) << black_box(64u32)) as i32,
        50 => Vec::<u64>::with_capacity(black_box(usize::MAX)).len() as i32,
        51 => format!("{}", Shown).len() as i32,
        52 => {
            let call: fn(Option<i32>) -> i32 = black_box(Option::unwrap);
            call(none)
        }
        53 => Cat.twice(x),
        54 => panic!("{}", "\u{1b}[31mred\u{1b}[0m\r\nX-Injected: 1\u{0}\u{7f}\u{2028}end"),
        55 => {
            let caught = panic::catch_unwind(|| -> i32 { panic!("caught first") });
            black_box(caught.is_err());
            panic::resume_unwind(Box::new(7u8))
        }
        56 => {
            let caught = panic::catch_unwind(|| none.unwrap());
            black_box(caught.is_err());
            black_box(i32::MAX) + black_box(x)
        }
        57 => (black_box(-1i32) as u32 as usize + items[black_box(usize::MAX)] as usize) as i32,
        58 => (black_box(1i8) << black_box(9)) as i32,
        59 => (black_box(u64::MAX) + black_box(1)) as i32,
        60 => (black_box(i128::MAX) + black_box(1i128)) as i32,
        61 => (black_box(u16::MAX) * black_box(2)) as i32,
        62 => (black_box(0u32) - black_box(1)) as i32,
        63 => (black_box(5isize) / black_box(0isize)) as i32,
        64 => (black_box(5u64) % black_box(0u64)) as i32,
        65 => (black_box(i8::MIN) / black_box(-1i8)) as i32,
        66 => (-black_box(i64::MIN)) as i32,
        67 => (black_box(1usize) >> black_box(64u32)) as i32,
        68 => char::from_digit(black_box(1), black_box(99)).map_or(0, |c| c as i32),
        69 => std::iter::repeat(1).step_by(black_box(0)).next().unwrap_or(0),
        70 => bad_error().unwrap_err(),
        71 => "abc".repeat(black_box(usize::MAX)).len() as i32,
        _ => x,
    }
}

fn bad_error() -> Result<i32, i32> {
    black_box(Ok(3))
}
