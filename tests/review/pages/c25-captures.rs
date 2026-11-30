use std::cell::{Cell, RefCell};
use std::rc::Rc;

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}
struct Record {
    id: u32,
    name: String,
    tags: Vec<String>,
    position: (i32, i32),
    guard: Noisy,
}
#[repr(C, packed)]
struct Packed {
    a: u8,
    b: u32,
    c: u16,
}
struct Widget {
    count: i32,
    label: String,
    history: Vec<i32>,
}
impl Widget {
    fn bump_by(&mut self, step: i32) -> impl FnMut() -> i32 + '_ {
        move || {
            self.count += step;
            self.history.push(self.count);
            self.count
        }
    }
    fn labeller(&self) -> impl Fn(&str) -> String + '_ {
        |suffix| format!("{}{}{}", self.label, suffix, self.count)
    }
    fn into_reader(self) -> impl FnOnce() -> (String, usize) {
        move || (self.label, self.history.len())
    }
    fn sum_with<F: Fn(i32) -> i32>(&self, f: F) -> i32 {
        self.history.iter().map(|v| f(*v) + self.count).sum()
    }
}
fn call_recursive(f: &mut dyn FnMut(u32) -> u32, depth: u32) -> u32 {
    if depth == 0 { f(0) } else { f(depth) + call_recursive(f, depth - 1) }
}
fn make_counter_pair() -> (impl FnMut() -> u32, impl Fn() -> u32) {
    let shared = Rc::new(Cell::new(0));
    let reader = Rc::clone(&shared);
    (
        move || {
            shared.set(shared.get() + 1);
            shared.get()
        },
        move || reader.get(),
    )
}

pub fn run(x: i32) -> String {
    let s = x % 100;
    let mut out = Vec::new();
    let mut record = Record { id: 7, name: "rec".into(), tags: vec!["a".into()], position: (s, 2), guard: Noisy("record guard") };
    {
        let read_id = || record.id + 1;
        let mut push_tag = |tag: &str| record.tags.push(tag.to_string());
        let mut move_x = || {
            record.position.0 += 10;
            record.position.0
        };
        let read_y = || record.position.1;
        push_tag("b");
        out.push(format!("{} {} {} {}", read_id(), move_x(), read_y(), move_x()));
        push_tag("c");
    }
    out.push(format!("{:?} {:?}", record.tags, record.position));
    let take_name = move || {
        let name = record.name;
        let tags = record.tags;
        format!("{name}{}", tags.len())
    };
    println!("before take_name");
    out.push(take_name());
    println!("after take_name");
    out.push(format!("{} {}", record.id, record.guard.0));
    let packed = Packed { a: 1, b: s as u32, c: 3 };
    let read_packed = || {
        let b = packed.b;
        let c = packed.c;
        b + c as u32 + packed.a as u32
    };
    out.push(read_packed().to_string());
    let nested = ((1, Noisy("nested first")), (String::from("second"), [s, 2, 3]));
    let take_part = move || nested.1.0.len() as i32 + nested.1.1[0];
    out.push(take_part().to_string());
    println!("after take_part");
    let boxed = Box::new((String::from("boxed"), s));
    let read_boxed = || boxed.0.len() as i32 + boxed.1;
    out.push(read_boxed().to_string());
    let reference = &mut (s, String::from("through reference"));
    let mut through = || {
        reference.0 += 1;
        reference.1.push('!');
        reference.1.len() as i32 + reference.0
    };
    out.push(format!("{} {}", through(), through()));
    let mut widget = Widget { count: s, label: "w".into(), history: vec![1, 2] };
    {
        let mut bump = widget.bump_by(5);
        bump();
        bump();
    }
    out.push(format!("{} {:?}", widget.count, widget.history));
    out.push(widget.labeller()("-"));
    out.push(widget.sum_with(|v| v * 2).to_string());
    let offset = 3;
    out.push(widget.sum_with(move |v| v + offset).to_string());
    out.push(format!("{:?}", widget.into_reader()()));
    let mut total = 0;
    out.push(call_recursive(&mut |d| { total += d; total }, 5).to_string());
    out.push(total.to_string());
    let (mut increment, read) = make_counter_pair();
    increment();
    increment();
    out.push(format!("{} {}", read(), increment()));
    let log = RefCell::new(Vec::new());
    let record_event = |name: &str| log.borrow_mut().push(name.to_string());
    let with_events = |n: i32| {
        record_event("start");
        let result = n * 2;
        record_event("end");
        result
    };
    out.push(with_events(s).to_string());
    out.push(log.borrow().join("+"));
    let mut state = (0u8, 0u16, 0u32, 0u64, String::new());
    let mut touch_all = || {
        state.0 += 1;
        state.1 += 2;
        state.2 += 3;
        state.3 += 4;
        state.4.push('x');
    };
    touch_all();
    touch_all();
    out.push(format!("{state:?}"));
    let big = [s as u64; 64];
    let by_copy = move |i: usize| big[i] + i as u64;
    let by_ref = |i: usize| big[i] * 2;
    out.push(format!("{} {} {}", by_copy(3), by_ref(4), std::mem::size_of_val(&by_copy)));
    let guard_a = Noisy("guard a");
    let guard_b = Noisy("guard b");
    let keeps_b = move || guard_b.0.len();
    let only_ref_a = || guard_a.0.len();
    out.push(format!("{} {}", keeps_b(), only_ref_a()));
    drop(keeps_b);
    println!("keeps_b dropped");
    let shadow = 1;
    let first = move || shadow;
    let shadow = 2;
    let second = move || shadow;
    out.push(format!("{} {}", first(), second()));
    let mut optional = Some(Noisy("in option"));
    let mut take_once = || optional.take().map(|n| n.0.len());
    out.push(format!("{:?} {:?}", take_once(), take_once()));
    let matrix = vec![vec![s, 2], vec![3, 4]];
    let matrix_ref = &matrix;
    let cell_at = |r: usize| move |c: usize| matrix_ref[r][c];
    out.push(format!("{} {}", cell_at(0)(1), cell_at(1)(0)));
    let strings = vec![String::from("x"), String::from("yy")];
    let lengths: Vec<Box<dyn Fn() -> usize + '_>> = strings.iter().map(|t| Box::new(move || t.len()) as Box<dyn Fn() -> usize>).collect();
    out.push(lengths.iter().map(|f| f()).sum::<usize>().to_string());
    println!("end of run");
    out.join(" ")
}
