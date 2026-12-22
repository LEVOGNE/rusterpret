use std::any::TypeId;

pub fn run() -> String {
    let same = TypeId::of::<one::Kind>() == TypeId::of::<two::Kind>();
    format!("{} {} {same}", one::value(), two::value())
}
