use std::any::TypeId;

pub fn described<T: c::Named>(value: &T) -> String {
    value.name()
}

pub fn through(value: &dyn c::Named) -> String {
    value.name()
}

pub fn sum<T: c::Weighed>() -> i32 {
    T::WEIGHT + <c::Shared as c::Weighed>::WEIGHT
}

pub fn kind() -> TypeId {
    TypeId::of::<c::Shared>()
}
