pub fn run(x: i32) -> String { format!("{x} {} {} {} {} {}", envy::v().len(), homey::v(), plainy::v(), versy::v(), top::v()) }
