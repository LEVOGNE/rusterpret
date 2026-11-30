use std::panic::Location;

struct Thing;
impl Thing {
    #[track_caller]
    fn line(&self) -> u32 {
        Location::caller().line()
    }
    #[track_caller]
    fn column(&self) -> u32 {
        Location::caller().column()
    }
    fn same(&self) -> &Self {
        self
    }
}

pub fn run(x: i32) -> u32 {
    let thing = Thing;
    match x {
        0 => thing.column(),
        1 => thing
            .same()
            .line(),
        2 => {
            let value: Option<u32> = None;
            value
                .or(None)
                .unwrap()
        }
        _ => 0,
    }
}
