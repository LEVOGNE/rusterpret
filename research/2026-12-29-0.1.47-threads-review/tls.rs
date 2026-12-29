use std::cell::{Cell, RefCell};
use std::collections::HashMap;

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

thread_local! {
    static A: Cell<u64> = const { Cell::new(3) };
    static B: RefCell<Vec<Loud>> = RefCell::new(vec![Loud(1)]);
    static C: RefCell<HashMap<String, u32>> = RefCell::new(HashMap::new());
}

pub fn run(x: i32) -> String {
    let mut total = 0u64;
    for i in 0..x.max(1) as u64 * 50 {
        A.with(|a| a.set(a.get() + i));
        total += A.get();
    }
    B.with(|b| b.borrow_mut().push(Loud(2)));
    C.with(|c| c.borrow_mut().insert(String::from("k"), 7));
    let place = A.with(|a| a as *const _ as usize) != 0;
    let id = format!("{:?}", std::thread::current().id());
    format!("{total} {} {} {place} {id} {:?}", B.with(|b| b.borrow().len()), C.with(|c| c.borrow()["k"]), std::thread::current().name())
}
