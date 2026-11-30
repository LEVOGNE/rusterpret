use std::panic::Location;

trait Tracked {
    #[track_caller]
    fn tracked(&self) -> u32;
    #[track_caller]
    fn defaulted(&self) -> u32 {
        Location::caller().line()
    }
}
struct Thing;
impl Tracked for Thing {
    #[track_caller]
    fn tracked(&self) -> u32 {
        Location::caller().line()
    }
}
impl Tracked for i32 {
    fn tracked(&self) -> u32 {
        Location::caller().line() + *self as u32
    }
}
fn generic<T: Tracked>(t: &T) -> u32 {
    t.tracked() * 1000 + t.defaulted()
}

pub fn run(x: i32) -> u32 {
    match x {
        0 => Thing.tracked(),
        1 => Thing.defaulted(),
        2 => 5i32.tracked(),
        3 => generic(&Thing),
        4 => generic(&7),
        5 => {
            let f: fn(&Thing) -> u32 = <Thing as Tracked>::tracked;
            f(&Thing)
        }
        6 => {
            let f: fn(&i32) -> u32 = <i32 as Tracked>::tracked;
            f(&3)
        }
        7 => {
            let boxed: Box<dyn Tracked> = Box::new(9);
            boxed.tracked()
        }
        8 => {
            let dynamic: &dyn Tracked = &Thing;
            dynamic.defaulted()
        }
        _ => 0,
    }
}
