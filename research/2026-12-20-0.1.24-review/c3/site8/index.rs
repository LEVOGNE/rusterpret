pub fn run(x: i32) -> String {
    match x {
        1 => outer::file().to_owned(),
        2 => outer::manifest().to_owned(),
        3 => outer::included().to_owned(),
        4 => include_str!("<outside>/outer-0.1.0/data.txt").to_owned(),
        5 => { outer::boom(&[1]); String::new() }
        _ => x.to_string(),
    }
}
