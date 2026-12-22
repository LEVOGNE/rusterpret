pub fn run() -> String {
    format!("{} {} {}", rusterpret_test_inner::level(), rusterpret_test_outer::outer(), a::value())
}
