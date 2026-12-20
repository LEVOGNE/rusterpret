use std::sync::Mutex;
static SEEN: Mutex<String> = Mutex::new(String::new());
fn caught<T>(work: impl FnOnce() -> T + std::panic::UnwindSafe) -> String {
    std::panic::set_hook(Box::new(|info| {
        *SEEN.lock().unwrap() = format!("{info}");
    }));
    let _ = std::panic::catch_unwind(work);
    let _ = std::panic::take_hook();
    SEEN.lock().unwrap().clone()
}
#[track_caller]
fn mine(_: i32) -> String { format!("{}", std::panic::Location::caller()) }
pub fn run(x: i32) -> String {
    match x {
        1 => spots::file().to_owned(),
        2 => format!("{:?} {:?}", spots::LOC, spots::CLOC),
        3 => spots::STAT.to_owned(),
        4 => spots::tracked(),
        5 => spots::closure(),
        6 => spots::pointer(),
        7 => spots::dynamic(),
        8 => spots::mapped(),
        9 => caught(|| spots::unwrap(None)),
        10 => caught(|| spots::expect(None)),
        11 => caught(|| spots::index(&[1], 9)),
        12 => caught(|| spots::overflow(x)),
        13 => caught(|| spots::divide(x)),
        14 => caught(|| spots::asserted(x)),
        15 => caught(spots::unreach),
        16 => caught(spots::todo),
        17 => caught(spots::refcell),
        18 => spots::debugged(x).to_string(),
        19 => spots::included().to_owned(),
        20 => spots::envs(),
        21 => format!("{:?}", spots::here!()),
        22 => spots::bt(),
        23 => spots::hexed(),
        24 => spots::reversed(),
        25 => spots::length().to_string(),
        26 => spots::typed().to_owned(),
        27 => spots::sub::file(),
        28 => spots::odd::file().to_owned(),
        29 => spots::generated(),
        30 => mylib::through(),
        31 => caught(mylib::boom),
        32 => Some(1).map(mine).unwrap(),
        33 => { let f: fn(i32) -> String = mine; f(1) }
        34 => caught(|| Vec::<i32>::with_capacity(usize::MAX)),
        35 => caught(|| std::thread::Builder::new().name("a\0b".into()).spawn(|| ()).map(|_| ())),
        36 => caught(|| "x".parse::<i32>().unwrap()),
        37 => caught(|| i32::from_str_radix("1", std::hint::black_box(99))),
        38 => caught(|| String::from("é").split_at(1).0.len()),
        39 => caught(|| [1, 2, 3].copy_from_slice(std::hint::black_box(&[1][..]))),
        40 => caught(|| std::time::Instant::now() - std::time::Duration::MAX),
        41 => { spots::index(&[1], 9); String::new() }
        42 => include_str!("<cargo-home>/vendor/spots-0.1.0/data.txt").to_owned(),
        _ => x.to_string(),
    }
}
