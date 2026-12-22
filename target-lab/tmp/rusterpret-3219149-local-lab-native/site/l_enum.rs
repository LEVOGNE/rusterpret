use mylib::E;

pub fn run() -> String {
    let list = [E::pick(1), E::pick(2)];
    let shown: Vec<String> = list
        .iter()
        .map(|e| match e {
            E::A(x) => format!("a{x}"),
            other => format!("o{}", other.score()),
        })
        .collect();
    format!("{} {}", shown.join(","), std::mem::size_of::<E>())
}
