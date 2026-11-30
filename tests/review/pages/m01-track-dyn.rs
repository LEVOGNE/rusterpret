use std::panic::Location;

trait Tracked {
    #[track_caller]
    fn tracked(&self) -> u32;
}
struct Thing;
impl Tracked for Thing {
    #[track_caller]
    fn tracked(&self) -> u32 {
        Location::caller().line()
    }
}

pub fn run(x: i32) -> u32 {
    let dynamic: &dyn Tracked = &Thing;
    dynamic.tracked() + x as u32
}
