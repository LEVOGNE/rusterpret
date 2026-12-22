use mylib::Sided;

const FOLDED: i32 = mylib::folded(3);
static HELD: i32 = mylib::folded(4);

pub fn run() -> String {
    let array = [1u8; mylib::STEP];
    let made: [i32; mylib::STEP] = std::array::from_fn(|index| index as i32 + 1);
    let chunks: Vec<i32> = [1, 2, 3, 4, 5, 6]
        .chunks(mylib::STEP)
        .map(|chunk| chunk.iter().sum())
        .collect();
    format!(
        "{} {} {chunks:?} {FOLDED} {HELD} {} {} {:?}",
        array.len(),
        made.iter().sum::<i32>(),
        <mylib::T as Sided>::SIDES,
        mylib::inlined(1),
        mylib::TABLE
    )
}
