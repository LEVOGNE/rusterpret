pub fn run(x: i32) -> i32 {
    let list = [1, 2, 3, 4];
    match x {
        0 => {
            let make: fn(i32) -> Option<i32> = Some;
            make(x).unwrap()
        }
        1 => [1, 2].iter().copied().map(Some).flatten().sum(),
        2 => {
            let parsed: Result<Vec<i32>, std::num::ParseIntError> = ["1", "2"].iter().map(|t| t.parse::<i32>()).collect();
            parsed.map(|v| v.len() as i32).unwrap_or(-1)
        }
        3 => {
            let all: Option<Vec<i32>> = [Some(1), Some(2)].into_iter().collect();
            all.map(|v| v.len() as i32).unwrap_or(-1)
        }
        4 => list.iter().cycle().skip(6).next().copied().unwrap_or(0),
        5 => list.iter().chain(list.iter()).nth(5).copied().unwrap_or(0),
        _ => x,
    }
}
