pub fn run(case: i32) -> String {
    if case >= 7 {
        std::panic::set_hook(Box::new(|info| {
            let at = info.location().unwrap();
            let text = info.payload().downcast_ref::<&str>().unwrap();
            println!("F8HOOK|{}|{}|{}|{}", at.file(), at.line(), at.column(), text);
        }));
        if case == 14 { return invoke(0); }
        let _ = std::panic::catch_unwind(|| invoke(case - 7));
        return String::from("caught");
    }
    invoke(case)
}

fn invoke(case: i32) -> String {
    match case {
        0 => mylib::tracked(),
        1 => mylib::ordinary(),
        3 => mylib::relay(),
        4 => tracked_page(),
        5 => mylib::ordinary_macro(),
        6 => mylib::ordinary_closure(),
        _ => {
            let call: fn() -> String = mylib::tracked;
            call()
        }
    }
}

#[track_caller]
fn tracked_page() -> String {
    std::panic::panic_any("F8 local panic")
}
