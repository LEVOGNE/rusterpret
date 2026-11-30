fn is_even(v: &i32) -> bool {
    v % 2 == 0
}
fn square(v: i32) -> i32 {
    v * v
}
fn square_ref(v: &i32) -> i32 {
    v * v
}
fn add(a: i32, b: i32) -> i32 {
    a + b
}
fn add_ref(a: i32, b: &i32) -> i32 {
    a + b
}
fn cmp_rev(a: &i32, b: &i32) -> std::cmp::Ordering {
    b.cmp(a)
}
fn key(v: &i32) -> i32 {
    (v % 5).abs()
}
fn pair_sum((a, b): (i32, i32)) -> i32 {
    a * 10 + b
}
fn expand(v: i32) -> Vec<i32> {
    vec![v; (v.unsigned_abs() % 3) as usize]
}
fn expand_iter(v: i32) -> std::ops::Range<i32> {
    0..v.rem_euclid(4)
}
fn running(state: &mut i32, v: i32) -> Option<i32> {
    *state += v;
    if *state > 1000 { None } else { Some(*state) }
}
fn small(v: &i32) -> bool {
    *v < 50
}
fn window_sum(w: &[i32]) -> i32 {
    w.iter().sum()
}
fn first_char(s: &str) -> Option<char> {
    s.chars().next()
}
fn show(v: Vec<i32>) -> String {
    format!("{v:?}")
}

struct Number;
impl Number {
    fn triple(v: i32) -> i32 {
        v * 3
    }
    fn keep(v: &i32) -> bool {
        v % 3 != 0
    }
}

pub fn run(x: i32) -> String {
    let s = x % 100;
    let data: Vec<i32> = (0..12).map(|i| (i * 7 + s) % 23 - 5).collect();
    let mut out = Vec::new();
    let pf: fn(i32) -> i32 = square;
    let pr: fn(&i32) -> bool = is_even;
    out.push(show(data.iter().copied().map(square).collect()));
    out.push(show(data.iter().map(square_ref).collect()));
    out.push(show(data.iter().copied().map(pf).collect()));
    out.push(show(data.iter().copied().map(|v| v - s).collect()));
    out.push(show(data.iter().copied().map(Number::triple).collect()));
    out.push(show(data.iter().copied().map(i32::abs).collect()));
    out.push(show(data.iter().copied().filter(is_even).collect()));
    out.push(show(data.iter().copied().filter(pr).collect()));
    out.push(show(data.iter().copied().filter(Number::keep).collect()));
    out.push(show(data.iter().copied().filter(|v| *v > s % 7).collect()));
    out.push(data.iter().copied().fold(0, add).to_string());
    out.push(data.iter().fold(0, add_ref).to_string());
    out.push(data.iter().copied().fold(1i32, i32::wrapping_mul).to_string());
    out.push(data.iter().copied().fold(0, |a, b| a * 2 % 1000 + b).to_string());
    out.push(format!("{:?}", data.iter().copied().reduce(i32::max)));
    out.push(format!("{:?}", data.iter().copied().reduce(add)));
    let mut sorted = data.clone();
    sorted.sort_by(cmp_rev);
    out.push(show(sorted.clone()));
    sorted.sort_by(|a, b| a.cmp(b));
    out.push(show(sorted.clone()));
    sorted.sort_by(i32::cmp);
    out.push(show(sorted.clone()));
    sorted.sort_by_key(key);
    out.push(show(sorted.clone()));
    sorted.sort_by_key(|v| std::cmp::Reverse(*v));
    out.push(show(sorted.clone()));
    sorted.sort_unstable_by_key(|v| (v % 3, *v));
    out.push(show(sorted.clone()));
    sorted.sort_by_cached_key(|v| v.to_string());
    out.push(show(sorted.clone()));
    sorted.dedup_by_key(|v| *v / 4);
    out.push(show(sorted.clone()));
    out.push(format!("{:?}", data.iter().find(|v| **v > 10)));
    out.push(format!("{:?}", data.iter().copied().find(is_even)));
    out.push(format!("{:?}", data.iter().position(|v| *v == data[5])));
    out.push(format!("{:?}", data.iter().copied().find_map(|v| if v > 3 { Some(v * 2) } else { None })));
    out.push(format!("{}{}", data.iter().any(is_even), data.iter().all(small)));
    out.push(format!("{}", data.iter().copied().any(|v| v == s)));
    out.push(show(data.iter().copied().zip(data.iter().copied().skip(1)).map(pair_sum).collect()));
    out.push(show(data.iter().zip(data.iter().rev()).map(|(a, b)| a - b).collect()));
    out.push(show(data.iter().copied().flat_map(expand).collect()));
    out.push(show(data.iter().copied().flat_map(expand_iter).collect()));
    out.push(show(data.iter().copied().flat_map(|v| [v, -v]).take(7).collect()));
    out.push(show(data.iter().copied().scan(0, running).collect()));
    out.push(show(data.iter().copied().scan(1, |st, v| { *st = (*st * 3 + v) % 101; Some(*st) }).collect()));
    out.push(show(data.iter().copied().take_while(small).collect()));
    out.push(show(data.iter().copied().skip_while(|v| *v != data[4]).collect()));
    out.push(show(data.iter().copied().map_while(|v| if v != data[6] { Some(v + 1) } else { None }).collect()));
    out.push(show(data.iter().copied().chain(data.iter().copied().map(square)).filter(is_even).collect()));
    out.push(show(data.iter().copied().rev().map(Number::triple).collect()));
    out.push(show(data.iter().rev().skip(2).step_by(3).copied().collect()));
    out.push(show(data.windows(3).map(window_sum).collect()));
    out.push(show(data.windows(2).map(|w| w[1] - w[0]).collect()));
    out.push(show(data.chunks(5).map(window_sum).collect()));
    out.push(show(data.chunks_exact(4).map(|c| c.iter().copied().max().unwrap()).collect()));
    out.push(show(data.rchunks(5).map(|c| c.len() as i32).collect()));
    out.push(format!("{:?}", data.iter().copied().max_by_key(key)));
    out.push(format!("{:?}", data.iter().copied().min_by(cmp_rev)));
    out.push(format!("{:?}", data.iter().copied().max_by(|a, b| key(a).cmp(&key(b)))));
    out.push(format!("{:?}", data.iter().copied().partition::<Vec<_>, _>(is_even)));
    out.push(show(data.iter().copied().inspect(|_| ()).enumerate().map(|(i, v)| i as i32 * v).collect()));
    out.push(show(data.iter().copied().filter_map(|v| v.checked_rem(v - 3)).collect()));
    out.push(show(data.iter().copied().skip(1).peekable().collect()));
    let words = ["apple", "", "cherry", "date"];
    out.push(format!("{:?}", words.iter().copied().map(first_char).collect::<Vec<_>>()));
    out.push(format!("{:?}", words.iter().copied().filter_map(first_char).collect::<String>()));
    out.push(format!("{:?}", words.iter().copied().map(str::len).collect::<Vec<_>>()));
    out.push(format!("{:?}", words.iter().copied().map(str::to_uppercase).collect::<Vec<_>>()));
    out.push(format!("{:?}", words.iter().map(ToString::to_string).collect::<Vec<_>>()));
    out.push(format!("{:?}", words.iter().copied().map(String::from).map(String::into_bytes).map(|b| b.len()).sum::<usize>()));
    out.push(format!("{:?}", words.iter().copied().map(str::is_empty).collect::<Vec<_>>()));
    let mut grid = vec![vec![3, 1], vec![2], vec![], vec![9, 8, 7]];
    grid.iter_mut().for_each(|row| row.sort());
    grid.sort_by_key(Vec::len);
    out.push(format!("{grid:?}"));
    out.push(format!("{:?}", grid.iter().map(Vec::len).collect::<Vec<_>>()));
    out.push(format!("{:?}", grid.into_iter().flatten().map(i64::from).sum::<i64>()));
    let mut retained = data.clone();
    retained.retain(is_even);
    out.push(show(retained));
    let total: i32 = std::iter::successors(Some(s + 1), |v| if *v < 200 { Some(v * 2) } else { None }).sum();
    out.push(total.to_string());
    out.push(show(std::iter::repeat_with(|| s).take(3).collect()));
    let mut n = 0;
    out.push(show(std::iter::from_fn(|| { n += 1; if n < 5 { Some(n * s) } else { None } }).collect()));
    out.push(format!("{:?}", data.iter().copied().try_fold(0i32, |a, b| a.checked_add(b))));
    out.push(format!("{:?}", data.iter().copied().try_fold(0i8, |a, b| a.checked_add(b as i8))));
    out.push(format!("{:?}", data.binary_search_by(|p| p.cmp(&3))));
    out.push(format!("{:?}", data.iter().copied().map(i64::from).map((i64::pow as fn(i64, u32) -> i64).clone_fn(2)).sum::<i64>()));
    out.join(" ")
}

trait CloneFn {
    fn clone_fn(self, p: u32) -> Box<dyn Fn(i64) -> i64>;
}
impl CloneFn for fn(i64, u32) -> i64 {
    fn clone_fn(self, p: u32) -> Box<dyn Fn(i64) -> i64> {
        Box::new(move |v| self(v, p))
    }
}
