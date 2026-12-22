pub struct Kept; pub fn run() -> String { format!("{} {} v1", std::any::type_name::<Kept>(), module_path!()) }
fn main(){ println!("{}", run()); }
