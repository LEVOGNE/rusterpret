use std::ops::Index;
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
    if x == 0 {
        let dynamic: &dyn Tracked = &Thing;
        dynamic.tracked()
    } else {
        let list = vec![1u32, 2, 3];
        let dynamic: &dyn Index<usize, Output = u32> = &list;
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| dynamic[7]));
        caught.is_err() as u32
    }
}
