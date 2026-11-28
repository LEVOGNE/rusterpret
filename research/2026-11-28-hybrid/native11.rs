#[path = "user11.rs"]
mod user11;

use std::sync::{Arc, Mutex};

fn main() {
    let caught = Arc::new(Mutex::new(String::new()));
    let sink = Arc::clone(&caught);
    std::panic::set_hook(Box::new(move |info| {
        let location = info.location().map(|place| format!("{}:{}:{}", place.file(), place.line(), place.column())).unwrap_or_default();
        let message = info
            .payload_as_str()
            .map(String::from)
            .unwrap_or_else(|| String::from("(no text)"));
        *sink.lock().expect("lock") = format!("panicked at {location}:\n{message}");
    }));
    for x in 0..=6 {
        let result = std::panic::catch_unwind(|| user11::run(x));
        match result {
            Ok(value) => println!("x={x} native: {value}"),
            Err(_) => println!("x={x} native: {}", caught.lock().expect("lock").replace('\n', " | ")),
        }
    }
}
