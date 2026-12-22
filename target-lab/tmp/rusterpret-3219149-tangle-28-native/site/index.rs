pub fn run() -> String {
    let point = a::made();
    format!("{} {} {}", c::sum(&point), std::mem::size_of::<c::Point>(), a::listed().len())
}
