struct Local;

pub fn run(x: i32) -> String {
    if x == 0 { module_path!().to_string() } else { std::any::type_name::<Local>().to_string() }
}
