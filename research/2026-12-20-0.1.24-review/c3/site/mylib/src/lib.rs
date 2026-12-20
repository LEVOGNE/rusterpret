pub fn through() -> String { format!("{} {} {:?}", spots::file(), spots::tracked(), spots::here!()) }
pub fn boom() -> i32 { spots::index(&[1u8], 3) as i32 }
