use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, VecDeque};

struct Farewell(&'static str);
impl Drop for Farewell {
    fn drop(&mut self) {
        print!("[{}]", self.0);
    }
}

#[derive(Debug)]
struct Custom {
    code: i32,
    text: &'static str,
}

fn zero(x: i32) -> i32 {
    x - x
}

pub fn run(x: i32) -> i32 {
    print!("before {x}, ");
    let _kept = Farewell("unwinding");
    let v = vec![1, 2, 3];
    let i = x as usize;
    let z = zero(x);
    match x {
        0 => panic!("plain"),
        1 => panic!("formatted {x} {:?} {:>5}", "s", 1.5),
        2 => v[i + 5],
        3 => Option::unwrap(None::<i32>),
        4 => Option::expect(None::<i32>, "an expectation"),
        5 => Result::unwrap(Err::<i32, _>(Custom { code: x, text: "t" })),
        6 => Result::expect(Err::<i32, _>("why"), "context"),
        7 => Result::unwrap_err(Ok::<i32, i32>(x)),
        8 => x / z,
        9 => x % z,
        10 => i32::MAX - 8 + x,
        11 => (i32::MIN + 11 - x) - 1,
        12 => x * (i32::MAX / 2),
        13 => -(i32::MIN + z),
        14 => 1 << (x + 18),
        15 => (i32::MIN + z) / (z - 1),
        16 => {
            assert!(x < 3, "x was {x}");
            0
        }
        17 => {
            assert_eq!(x, 3, "they differ by {}", x - 3);
            0
        }
        18 => {
            assert_ne!(x, 18);
            0
        }
        19 => {
            assert!(v.is_empty());
            0
        }
        20 => unreachable!("state {x}"),
        21 => todo!(),
        22 => unimplemented!("not yet {}", x),
        23 => {
            let cell = RefCell::new(1);
            let _a = cell.borrow_mut();
            let b = cell.borrow();
            *b
        }
        24 => {
            let cell = RefCell::new(1);
            let _a = cell.borrow();
            let b = cell.borrow_mut();
            *b
        }
        25 => {
            let text = "häh";
            text[..2].len() as i32
        }
        26 => v[1..i].len() as i32,
        27 => v[2..1 + z as usize].len() as i32,
        28 => {
            let mut m = v.clone();
            m.remove(i)
        }
        29 => {
            let map = BTreeMap::from([(1, 2)]);
            map[&x]
        }
        30 => {
            let map = HashMap::from([(1, 2)]);
            map[&x]
        }
        31 => {
            let mut a = [0u8; 4];
            a.copy_from_slice(&[1, 2, 3][..]);
            a[0] as i32
        }
        32 => v.split_at(i).0.len() as i32,
        33 => v.chunks(z as usize).count() as i32,
        34 => (0..10).step_by(z as usize).count() as i32,
        35 => String::from_utf8(vec![0xff, 0xfe]).unwrap_or_else(|e| panic!("{e}")).len() as i32,
        36 => i32::from_str_radix("zz", 10).unwrap_or_else(|e| panic!("parse: {e}")),
        37 => {
            let d: VecDeque<i32> = VecDeque::new();
            d[i]
        }
        38 => char::from_digit(1, 40).map_or(0, |c| c as i32),
        39 => {
            let mut m = v.clone();
            m.insert(i, 1);
            0
        }
        40 => {
            let mut m = v.clone();
            m.swap_remove(i);
            0
        }
        41 => {
            let mut m = v.clone();
            m.drain(2..i);
            0
        }
        42 => std::panic::panic_any(Custom { code: x, text: "payload" }),
        43 => std::panic::panic_any(String::from("a string payload")),
        44 => std::panic::panic_any(x),
        45 => {
            let b: Box<dyn std::any::Any + Send> = Box::new("boxed str");
            std::panic::resume_unwind(b)
        }
        46 => (x as u8 + 210) as i32,
        47 => (z as usize - 1) as i32,
        48 => i32::try_from(u64::MAX).map_err(|e| panic!("{e:?}")).unwrap_or(0),
        49 => (x as u32).pow(7) as i32,
        50 => x.abs_diff(z).checked_sub(51).map(|v| v as i32).expect("fifty"),
        51 => {
            debug_assert!(x == 0, "debug assertion {x}");
            0
        }
        52 => {
            let r: Result<i32, std::fmt::Error> = Err(std::fmt::Error);
            Result::unwrap(r)
        }
        53 => {
            let s = String::from("abc");
            s.as_str()[i..].len() as i32
        }
        54 => {
            let a = [1u8, 2, 3];
            let n: usize = 7 + z as usize;
            a[n] as i32
        }
        55 => {
            let b: Box<[i32]> = vec![1, 2].into_boxed_slice();
            b[i]
        }
        56 => {
            let s: &[i32] = &v;
            *s.first().filter(|f| **f > 5).unwrap_or_else(|| panic!("multi\nline\nmessage"))
        }
        57 => "x".repeat(usize::MAX).len() as i32,
        58 => {
            let arr: [i32; 2] = v[..].try_into().unwrap_or_else(|e| panic!("{e}"));
            arr[0]
        }
        59 => std::iter::repeat(1u8).take(300).sum::<u8>() as i32,
        60 => [100u8, 100, 100].iter().product::<u8>() as i32,
        _ => x,
    }
}
