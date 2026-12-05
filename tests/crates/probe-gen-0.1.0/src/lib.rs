pub trait Named {
    fn name(&self) -> String;

    fn twice(&self) -> String {
        format!("{}{}", self.name(), self.name())
    }
}

pub fn describe<N: Named>(named: &N) -> String {
    format!("<{}>", named.twice())
}

pub fn dynamic(named: &dyn Named) -> String {
    format!("[{}]", named.twice())
}

pub fn total<T, F: Fn(&T) -> i64>(items: &[T], weigh: F) -> i64 {
    items.iter().map(|item| weigh(item)).sum()
}

pub struct Holder<T>(pub T);

impl<T: std::fmt::Display> Holder<T> {
    pub fn show(&self) -> String {
        format!("holder({})", self.0)
    }
}

pub fn called(function: Box<dyn Fn(i32) -> i32>) -> i32 {
    function(5)
}

pub fn pointed(function: fn(i32) -> i32) -> i32 {
    function(6)
}

pub fn own_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[macro_export]
macro_rules! version {
    () => {
        env!("CARGO_PKG_VERSION")
    };
}

#[macro_export]
macro_rules! maybe {
    ($name:literal) => {
        option_env!($name)
    };
}
