#[track_caller]
pub fn tracked() -> String {
    std::panic::panic_any("F8 local panic")
}

pub fn ordinary() -> String {
    std::panic::panic_any("F8 local panic")
}

pub fn relay() -> String {
    tracked()
}

macro_rules! ordinary_panic {
    () => { std::panic::panic_any("F8 local panic") }
}

pub fn ordinary_macro() -> String {
    ordinary_panic!()
}

pub fn ordinary_closure() -> String {
    let fire = || std::panic::panic_any("F8 local panic");
    fire()
}
