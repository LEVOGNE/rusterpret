pub fn run(x: i32) -> String {
    match x {
        0 => format!("{}", option_env!("RUSTERPRET_TOKEN").is_some()),
        1 => format!("{}", option_env!("RUSTERPRET_CACHE").is_some()),
        2 => format!("{}", option_env!("CARGO_PKG_NAME").is_some()),
        3 => format!("{}", option_env!("A_VARIABLE_THAT_IS_NOT_SET_ANYWHERE").is_some()),
        4 => concat!("a", 1, 2.5, true, 'c').to_string(),
        5 => stringify!(some + tokens(here)).to_string(),
        6 => format!("{}", cfg!(target_os = "linux") as u8 + cfg!(unix) as u8 + cfg!(target_endian = "little") as u8 + cfg!(panic = "unwind") as u8),
        7 => format!("{}", cfg!(debug_assertions)),
        8 => format!("{}", cfg!(target_feature = "sse2")),
        9 => format!("{}", cfg!(target_feature = "avx2")),
        10 => format!("{}", cfg!(target_has_atomic = "64")),
        11 => format!("{}", cfg!(feature = "anything")),
        12 => format!("{}", cfg!(target_env = "gnu")),
        13 => format!("{}", cfg!(rusterpret)),
        _ => String::new(),
    }
}
