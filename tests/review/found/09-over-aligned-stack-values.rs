#[repr(align(128))]
struct Wide(u8);

fn parameter(value: Wide) -> usize {
    &value as *const Wide as usize % 128
}

pub fn run(x: i32) -> usize {
    let value = Wide(x as u8);
    if x == 0 { &value as *const Wide as usize % 128 } else { parameter(value) }
}
