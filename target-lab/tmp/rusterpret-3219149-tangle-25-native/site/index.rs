use std::any::TypeId;

pub fn run() -> String {
    let boxed: Box<dyn c::Named> = a::boxed();
    let same = a::kind() == b::kind() && a::kind() == TypeId::of::<c::Shared>();
    format!("{} {} {} {same}", b::described(&a::Own), b::through(boxed.as_ref()), b::sum::<a::Own>())
}
