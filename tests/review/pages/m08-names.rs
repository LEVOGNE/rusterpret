struct Local;
mod inner {
    pub struct Deep;
    pub fn path() -> &'static str {
        module_path!()
    }
}
fn name_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}
fn function() {}

pub fn run(x: i32) -> String {
    match x {
        0 => file!().to_string(),
        1 => module_path!().to_string(),
        2 => inner::path().to_string(),
        3 => std::any::type_name::<Local>().to_string(),
        4 => std::any::type_name::<inner::Deep>().to_string(),
        5 => name_of(&|| 1).to_string(),
        6 => name_of(&function).to_string(),
        7 => std::any::type_name::<Option<Vec<Local>>>().to_string(),
        8 => std::any::type_name::<(i32, &str, [u8; 3])>().to_string(),
        9 => std::any::type_name::<dyn Fn(i32) -> i32>().to_string(),
        10 => std::panic::Location::caller().file().to_string(),
        11 => format!("{}:{}:{}", file!(), line!(), column!()),
        12 => name_of(&run).to_string(),
        13 => std::any::type_name_of_val(&Local).to_string(),
        _ => String::new(),
    }
}
