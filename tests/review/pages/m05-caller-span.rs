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

#[track_caller]
fn free_line(_: i32) -> u32 {
    Location::caller().line()
}

pub fn run(x: i32) -> u32 {
    let thing = Thing;
    match x {
        0 => thing.column(),
        1 => thing
            .same()
            .same()
            .line(),
        2 => thing.same().same().column(),
        3 => Thing::column(&thing),
        4 => free_line(
            x,
        ),
        5 => {
            let value: Option<u32> = None;
            value
                .or(None)
                .unwrap()
        }
        6 => {
            let value: Result<u32, String> = Err("no".to_string());
            value.map(|v| v + 1).expect("wanted a number")
        }
        7 => {
            let list = vec![1u32, 2];
            list
                .iter()
                .map(|v| v + 1)
                .nth(5)
                .unwrap()
        }
        _ => 0,
    }
}
