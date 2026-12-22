pub const BASE: i32 = 1;

#[inline]
pub fn value<T: From<i32>>() -> T {
    T::from(BASE)
}
