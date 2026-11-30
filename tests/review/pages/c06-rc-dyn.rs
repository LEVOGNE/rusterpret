use std::rc::Rc;

trait Speak {
    fn speak(&self) -> i32;
}
struct Dog(i32);
impl Speak for Dog {
    fn speak(&self) -> i32 {
        self.0 + 1
    }
}

pub fn run(x: i32) -> i32 {
    let rc: Rc<dyn Speak> = Rc::new(Dog(x));
    rc.speak()
}
