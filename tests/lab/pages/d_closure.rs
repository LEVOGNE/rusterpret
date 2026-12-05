pub fn run() -> String {
    let doubled: i32 = (1..4).map(mylib::double).sum();
    let closed: i32 = (1..4).map(mylib::closure()).sum();
    let cloned = mylib::closure().clone();
    let boxed = mylib::boxed();
    let pointer = mylib::pointer();
    let once: Box<dyn FnOnce(i32) -> i32> = Box::new(mylib::closure());
    format!(
        "{doubled} {closed} {} {} {} {} {} {}",
        cloned(1),
        boxed(5),
        pointer(5),
        once(2),
        mylib::generic(|x| x * 3),
        mylib::scaled(5u8)
    )
}
