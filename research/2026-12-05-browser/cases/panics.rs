use std::cell::RefCell;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

struct Panics;

impl Panics {
    fn deep(a: i64) -> i64 {
        let _outer = Noisy("outer");
        let inner = Noisy("inner");
        if a > 0 {
            panic!("value {a} came too far with {}", inner.0);
        }
        a
    }

    fn caught(a: i64) -> i64 {
        let outcome = std::panic::catch_unwind(|| Self::deep(a));
        match outcome {
            Ok(value) => value,
            Err(payload) => match payload.downcast_ref::<String>() {
                Some(text) => text.len() as i64,
                None => -1,
            },
        }
    }

    fn borrowed(a: i64) -> i64 {
        let cell = RefCell::new(a);
        let _first = cell.borrow_mut();
        let second = cell.borrow_mut();
        *second
    }
}

pub fn run(kind: u32, a: i64) -> i64 {
    let values = [10i64, 20, 30];
    match kind {
        0 => panic!("value {a} is not allowed"),
        1 => None::<i64>.unwrap(),
        2 => Err::<i64, String>(format!("bad {a}")).unwrap(),
        3 => None::<i64>.expect("a value was needed"),
        4 => values[a as usize],
        5 => values[a as usize..].len() as i64,
        6 => Panics::borrowed(a),
        7 => 100 / a,
        8 => i64::MIN / a,
        9 => {
            assert_eq!(a, 1, "the input must be one");
            a
        }
        10 => unreachable!("kind ten with {a}"),
        11 => i64::from("12x".parse::<i32>().unwrap()),
        12 => Panics::deep(a),
        13 => Panics::caught(a),
        14 => a.checked_add(i64::MAX).expect("the sum left the range"),
        15 => String::from_utf8(vec![0xff, a as u8]).unwrap().len() as i64,
        16 => std::char::from_digit(a as u32, 10).unwrap() as i64,
        17 => {
            let text = "grüße";
            text[a as usize..].len() as i64
        }
        _ => a,
    }
}
