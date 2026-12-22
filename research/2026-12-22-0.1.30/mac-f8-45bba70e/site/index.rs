pub fn run(case: i32) -> String {
    if case >= 3 {
        std::panic::set_hook(Box::new(|info| {
            let at = info.location().unwrap();
            let text = info.payload().downcast_ref::<&str>().unwrap();
            println!("F8HOOK|{}|{}|{}|{}", at.file(), at.line(), at.column(), text);
        }));
        let _ = std::panic::catch_unwind(|| invoke(case - 3));
        return String::from("caught");
    }
    invoke(case)
}

fn invoke(case: i32) -> String {
    match case {
        0 => mylib::tracked(),
        1 => mylib::ordinary(),
        _ => {
            let call: fn() -> String = mylib::tracked;
            call()
        }
    }
}
