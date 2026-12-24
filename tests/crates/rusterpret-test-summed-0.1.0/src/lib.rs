use std::hint::black_box;

pub fn summed(values: &[u8]) -> u8 {
    values.iter().sum()
}

pub fn added(value: u8) -> u8 {
    value + black_box(200)
}
