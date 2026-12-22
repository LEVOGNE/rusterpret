pub fn run() -> String {
    format!("{} {}", rusterpret_test_inner::read(a::made()), rusterpret_test_inner::read(rusterpret_test_outer::make(7)))
}
