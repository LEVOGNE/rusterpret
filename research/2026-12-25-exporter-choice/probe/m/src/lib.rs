pub fn pointer<T: Into<u8> + Copy>() -> fn(T) -> u8 { |t| t.into() }
