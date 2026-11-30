use std::cell::{Cell, OnceCell, RefCell};
use std::collections::BTreeMap;

struct Config {
    name: String,
    level: u8,
}

thread_local! {
    static COUNTER: Cell<u32> = const { Cell::new(0) };
    static LAZY: Cell<i64> = Cell::new(compute(5));
    static TEXT: RefCell<String> = const { RefCell::new(String::new()) };
    static LIST: RefCell<Vec<i32>> = RefCell::new(vec![1, 2, 3]);
    static MAP: RefCell<BTreeMap<String, i32>> = RefCell::new(BTreeMap::new());
    static CONFIG: Config = Config { name: format!("cfg{}", compute(1)), level: 3 };
    static ONCE: OnceCell<String> = const { OnceCell::new() };
    static PLAIN: u64 = 99;
    static CONST_PLAIN: [u8; 4] = const { [1, 2, 3, 4] };
    static OPTION: Cell<Option<&'static str>> = const { Cell::new(None) };
    static UNIT: () = ();
    static FLOAT: Cell<f64> = const { Cell::new(1.5) };
    static BIG: RefCell<[u64; 40]> = const { RefCell::new([7; 40]) };
    static FUNCTION: Cell<fn(i32) -> i32> = const { Cell::new(double) };
    static BOXED: RefCell<Box<dyn Fn(i32) -> i32>> = RefCell::new(Box::new(|v| v + 1));
}

fn compute(v: i64) -> i64 {
    println!("compute {v}");
    v * 11
}
fn double(v: i32) -> i32 {
    v * 2
}
fn triple(v: i32) -> i32 {
    v * 3
}
fn bump() -> u32 {
    COUNTER.with(|c| {
        c.set(c.get() + 1);
        c.get()
    })
}
fn bump_by_pointer(f: fn() -> u32) -> u32 {
    f() + f()
}

pub fn run(x: i32) -> String {
    let s = x % 100;
    let mut out = Vec::new();
    out.push(COUNTER.get().to_string());
    COUNTER.set(5);
    out.push(COUNTER.get().to_string());
    out.push(COUNTER.replace(7).to_string());
    out.push(COUNTER.take().to_string());
    out.push(COUNTER.get().to_string());
    out.push(bump().to_string());
    out.push(bump_by_pointer(bump).to_string());
    let closure = || bump() + s as u32;
    out.push(closure().to_string());
    out.push((0..3).map(|_| bump()).sum::<u32>().to_string());
    println!("before lazy");
    out.push(LAZY.get().to_string());
    out.push(LAZY.get().to_string());
    LAZY.set(LAZY.get() + s as i64);
    out.push(LAZY.with(Cell::get).to_string());
    TEXT.with_borrow_mut(|t| t.push_str("hello"));
    TEXT.with_borrow_mut(|t| t.push_str(&s.to_string()));
    out.push(TEXT.with_borrow(|t| t.clone()));
    out.push(TEXT.with_borrow(String::len).to_string());
    out.push(TEXT.take());
    out.push(TEXT.with_borrow(String::len).to_string());
    out.push(TEXT.replace("replaced".to_string()));
    TEXT.set("set".to_string());
    out.push(TEXT.with(|t| t.borrow().to_uppercase()));
    LIST.with_borrow_mut(|l| l.push(s));
    LIST.with(|l| l.borrow_mut().retain(|v| v % 2 == 1));
    out.push(format!("{:?}", LIST.with_borrow(|l| l.clone())));
    out.push(format!("{:?}", LIST.take()));
    out.push(format!("{:?}", LIST.with_borrow(Vec::len)));
    for (i, word) in ["b", "a", "c", "a"].into_iter().enumerate() {
        MAP.with_borrow_mut(|m| *m.entry(word.to_string()).or_insert(0) += i as i32 + s);
    }
    out.push(format!("{:?}", MAP.with_borrow(|m| m.iter().map(|(k, v)| format!("{k}{v}")).collect::<Vec<_>>())));
    println!("before config");
    out.push(CONFIG.with(|c| format!("{}:{}", c.name, c.level)));
    out.push(CONFIG.with(|c| c.name.len()).to_string());
    out.push(ONCE.with(|o| o.get().is_none()).to_string());
    out.push(ONCE.with(|o| o.get_or_init(|| format!("once{s}")).clone()));
    out.push(ONCE.with(|o| o.get_or_init(|| "second".to_string()).clone()));
    out.push(PLAIN.with(|p| *p).to_string());
    out.push(CONST_PLAIN.with(|p| p.iter().map(|b| *b as u32).sum::<u32>()).to_string());
    out.push(format!("{:?}", OPTION.get()));
    OPTION.set(Some("some"));
    out.push(format!("{:?}", OPTION.take()));
    out.push(format!("{:?}", OPTION.get()));
    UNIT.with(|u| out.push(format!("{u:?}")));
    FLOAT.set(FLOAT.get() * s as f64);
    out.push(FLOAT.get().to_string());
    BIG.with_borrow_mut(|b| b[39] = s as u64);
    out.push(BIG.with_borrow(|b| b.iter().sum::<u64>()).to_string());
    out.push(FUNCTION.get()(s).to_string());
    FUNCTION.set(triple);
    out.push(FUNCTION.get()(s).to_string());
    FUNCTION.set(|v| v - 1);
    out.push(FUNCTION.with(|f| f.get()(s)).to_string());
    out.push(BOXED.with_borrow(|f| f(s)).to_string());
    BOXED.set(Box::new(move |v| v * s));
    out.push(BOXED.with_borrow(|f| f(4)).to_string());
    let old = BOXED.replace(Box::new(|v| -v));
    out.push((old(5) + BOXED.with_borrow(|f| f(5))).to_string());
    out.push(format!("{:?}", COUNTER.try_with(|c| c.get()).ok()));
    let nested = COUNTER.with(|c| LAZY.with(|l| TEXT.with_borrow(|t| c.get() as i64 + l.get() + t.len() as i64)));
    out.push(nested.to_string());
    let key: &'static std::thread::LocalKey<Cell<u32>> = &COUNTER;
    out.push(key.get().to_string());
    fn generic<T: Copy + 'static>(key: &'static std::thread::LocalKey<Cell<T>>) -> T {
        key.get()
    }
    out.push(format!("{} {}", generic(&COUNTER), generic(&FLOAT)));
    out.join(" ")
}
