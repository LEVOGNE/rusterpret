pub fn run(x: i32) -> String {
    if x == 0 { format!("{:?}", std::any::TypeId::of::<String>()) } else { format!("{:?}", std::any::TypeId::of::<i32>()) }
}
