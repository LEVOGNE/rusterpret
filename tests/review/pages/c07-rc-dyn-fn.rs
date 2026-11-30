use std::rc::Rc;

pub fn run(x: i32) -> i32 {
    let rc: Rc<dyn Fn(i32) -> i32> = Rc::new(move |v| v + x);
    rc(1)
}
