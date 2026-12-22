use std::any::TypeId;

pub fn run() -> String {
    let same = TypeId::of::<old::Kind>() == TypeId::of::<new::Kind>();
    format!("{} {} {} {same}", old::value(), new::value(), a::value())
}
