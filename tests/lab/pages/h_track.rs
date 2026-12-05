pub fn run() -> String {
    let caught = std::panic::catch_unwind(|| mylib::refuse(true));
    let message = match caught {
        Ok(value) => value.to_string(),
        Err(payload) => payload
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| payload.downcast_ref::<&str>().map(|text| text.to_string()))
            .unwrap_or_default(),
    };
    format!("{} {} {message}", mylib::line(), mylib::refuse(false))
}
