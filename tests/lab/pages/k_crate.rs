use mylib::T;

pub fn run() -> String {
    let items = [T::new(1), T::new(2)];
    format!(
        "{} {} {} {} {} {} {}",
        probe_gen::describe(&T::new(3)),
        probe_gen::dynamic(&T::new(4)),
        probe_gen::total(&items, |t| t.weight()),
        probe_gen::total(&items, T::weight),
        probe_gen::Holder(T::new(5)).show(),
        probe_gen::called(mylib::boxed()),
        probe_gen::pointed(mylib::double)
    )
}
