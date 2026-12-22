mod helper;

pub fn run(x: i32) -> i32 {
    let spare = 1;
    let mut kept = x;
    helper::twice(kept)
}
