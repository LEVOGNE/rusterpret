pub trait Named {
    fn name(&self) -> String;
}

pub trait Weighed {
    const WEIGHT: i32;
}

pub struct Shared;

impl Named for Shared {
    fn name(&self) -> String {
        String::from("common")
    }
}

impl Weighed for Shared {
    const WEIGHT: i32 = 100;
}
