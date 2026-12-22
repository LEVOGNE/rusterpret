use std::any::TypeId;

pub struct Own;

impl c::Named for Own {
    fn name(&self) -> String {
        String::from("own")
    }
}

impl c::Weighed for Own {
    const WEIGHT: i32 = 7;
}

pub fn boxed() -> Box<dyn c::Named> {
    Box::new(c::Shared)
}

pub fn kind() -> TypeId {
    TypeId::of::<c::Shared>()
}
