pub fn generated() -> String { format!("{} {}", file!(), std::panic::Location::caller()) }
