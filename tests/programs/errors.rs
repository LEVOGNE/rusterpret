use std::cell::RefCell;
use std::hint::black_box;
use std::panic;

struct Loud;

impl Drop for Loud {
    fn drop(&mut self) {
        panic!("second");
    }
}

fn generic<T: std::ops::Add<Output = T>>(left: T, right: T) -> T {
    left + right
}

fn nested(x: i32) -> i32 {
    black_box(x) + i32::MAX
}

fn outer(x: i32) -> i32 {
    let through = |value: i32| nested(value) + 1;
    through(x)
}

pub fn run(x: i32) -> i32 {
    let zero = black_box(0);
    let items = black_box(vec![1, 2, 3]);
    let text = black_box("é");
    let none: Option<i32> = black_box(None);
    let bad: Result<i32, String> = black_box(Err(String::from("no")));
    let fine: Result<i32, String> = black_box(Ok(1));
    match x {
        1 => panic!("boom {x}"),
        2 => black_box(i32::MAX) + x,
        3 => black_box(i32::MIN) - x,
        4 => black_box(i32::MAX) * x,
        5 => -black_box(i32::MIN),
        6 => 1 << black_box(40),
        7 => 1 >> black_box(40),
        8 => black_box(i32::MIN) / black_box(-1),
        9 => black_box(i32::MIN) % black_box(-1),
        10 => x / zero,
        11 => x % zero,
        12 => items[x as usize],
        13 => items[black_box(2)..black_box(9)].len() as i32,
        14 => text[black_box(1)..].len() as i32,
        15 => none.unwrap(),
        16 => none.expect("nothing there"),
        17 => bad.unwrap(),
        18 => bad.expect("no number"),
        19 => fine.unwrap_err().len() as i32,
        20 => {
            assert!(x == zero, "not zero");
            0
        }
        21 => {
            assert_eq!(x, zero);
            0
        }
        22 => unreachable!("never {x}"),
        23 => {
            let cell = RefCell::new(1);
            let _held = cell.borrow_mut();
            *cell.borrow()
        }
        24 => [1, 2].iter().map(|item| item + black_box(i32::MAX)).sum(),
        25 => generic(black_box(i32::MAX), x),
        26 => outer(x),
        27 => items
            .iter()
            .copied()
            .nth(9)
            .unwrap_or_else(|| panic!("no item {x}")),
        28 => String::from_utf8(vec![0xff])
            .map(|text| text.len() as i32)
            .unwrap(),
        29 => "abc".split_at(black_box(9)).0.len() as i32,
        30 => panic::catch_unwind(|| nested(1)).unwrap_or(7),
        31 => {
            let _loud = Loud;
            panic!("first")
        }
        32 => panic::resume_unwind(Box::new("carried")),
        33 => std::process::exit(3),
        34 => std::process::abort(),
        35 => panic!("a <b>bold</b> message\nof two lines: {}", "\"quoted\""),
        36 => {
            let caught = panic::catch_unwind(|| nested(1)).is_err();
            if caught { std::process::abort() } else { x }
        }
        37 => {
            let first = panic::catch_unwind(|| nested(1)).is_err();
            let second = panic::catch_unwind(|| outer(1)).is_err();
            panic!("the third after {first} and {second}")
        }
        38 => {
            let caught = panic::catch_unwind(|| nested(1)).is_err();
            std::process::exit(if caught { 5 } else { 6 })
        }
        39 => panic::panic_any(42i32),
        40 => panic::panic_any(String::from("owned payload")),
        41 => panic::panic_any("static payload"),
        42 => panic::resume_unwind(Box::new(7u8)),
        43 => black_box(10i32).pow(black_box(40)),
        44 => black_box(i32::MAX).strict_add(x),
        45 => black_box(i32::MIN).strict_sub(x),
        46 => black_box(i32::MAX).strict_mul(x),
        47 => black_box(i32::MIN).strict_neg(),
        48 => black_box(i32::MIN).strict_rem(black_box(-1)),
        49 => black_box(1i32).strict_shl(black_box(40)),
        50 => black_box(1i32).strict_shr(black_box(40)),
        51 => black_box(10i32).strict_pow(black_box(40)),
        52 => black_box(x).strict_div(zero),
        53 => black_box(i32::MIN).strict_div(black_box(-1)),
        54 => {
            let map = std::collections::HashMap::from([("there", 1)]);
            map[black_box("missing")]
        }
        _ => x,
    }
}
