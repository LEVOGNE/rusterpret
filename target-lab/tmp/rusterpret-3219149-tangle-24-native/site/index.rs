pub fn run() -> String {
    {
        let _first = a::Guard("a");
        let _second = b::Guard("b");
        c::note("body");
    }
    c::taken()
}
