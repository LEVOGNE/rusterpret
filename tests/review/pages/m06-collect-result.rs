pub fn run(x: i32) -> i32 {
    match x {
        0 => {
            let parsed: Result<Vec<i32>, std::num::ParseIntError> = ["1", "2"].iter().map(|t| t.parse::<i32>()).collect();
            parsed.map(|v| v.len() as i32).unwrap_or(-1)
        }
        1 => {
            let all: Option<Vec<i32>> = [Some(1), Some(2)].into_iter().collect();
            all.map(|v| v.len() as i32).unwrap_or(-1)
        }
        2 => {
            let total: Option<i32> = [Some(1), Some(x), None].into_iter().sum();
            total.unwrap_or(-1)
        }
        3 => {
            let product: Result<i32, String> = [Ok(2), Ok(x), Ok(3)].into_iter().product();
            product.unwrap_or(-1)
        }
        _ => x,
    }
}
