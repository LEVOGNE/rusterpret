pub struct Inner; pub fn file() -> String { format!("{} {}", file!(), std::panic::Location::caller()) }
