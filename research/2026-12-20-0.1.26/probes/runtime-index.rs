pub fn run(x: i32) -> String {
    let text = match x {
        1 => env!("CARGO_MANIFEST_DIR").to_owned(),
        2 => format!("{:?}", option_env!("OUT_DIR")),
        3 => file!().to_owned(),
        4 => format!("{} {} {:?}", mylib::file(), mylib::dir(), mylib::out()),
        5 => format!("{} {} {:?}", spot::file(), spot::dir(), spot::out()),
        6 => [i32::MAX, std::hint::black_box(1)].iter().sum::<i32>().to_string(),
        7 => format!("{:?}", char::from_digit(1, std::hint::black_box(99))),
        8 => {
            let f: fn() -> &'static std::panic::Location<'static> = std::panic::Location::caller;
            f().file().to_owned()
        }
        9 => format!("{:?}", std::env::current_dir()),
        10 => format!("{:?}", std::env::current_exe()),
        11 => format!("{:?}", std::env::temp_dir()),
        12 => format!("{:?}", std::fs::read("no-such-file.txt")),
        13 => format!("{:?}", std::fs::read("/no/such/file.txt")),
        _ => x.to_string(),
    };
    println!("P {text}");
    eprintln!("E {text}");
    text
}
