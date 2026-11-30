fn factorial(n: u64) -> u64 {
    if n <= 1 { 1 } else { n.wrapping_mul(factorial(n - 1)) }
}
fn fib(n: u32) -> u64 {
    if n < 2 { n as u64 } else { fib(n - 1) + fib(n - 2) }
}
fn is_even(n: u32) -> bool {
    if n == 0 { true } else { is_odd(n - 1) }
}
fn is_odd(n: u32) -> bool {
    if n == 0 { false } else { is_even(n - 1) }
}
fn ackermann(m: u32, n: u32) -> u32 {
    if m == 0 {
        n + 1
    } else if n == 0 {
        ackermann(m - 1, 1)
    } else {
        ackermann(m - 1, ackermann(m, n - 1))
    }
}
fn through_pointer(f: fn(fn(u32) -> u32, u32) -> u32, n: u32) -> u32 {
    fn step(n: u32) -> u32 {
        n + 1
    }
    f(step, n)
}
fn apply_n(f: fn(u32) -> u32, n: u32) -> u32 {
    if n == 0 { 0 } else { f(apply_n(f, n - 1)) }
}
fn self_pointer(depth: u32, me: fn(u32, fn(u32) -> u32) -> u32, leaf: fn(u32) -> u32) -> u32 {
    if depth == 0 { leaf(7) } else { me(depth, leaf) + 1 }
}
fn bounce(depth: u32, leaf: fn(u32) -> u32) -> u32 {
    self_pointer(depth - 1, bounce, leaf)
}
fn fix<A: Copy, R>(f: &dyn Fn(&dyn Fn(A) -> R, A) -> R, a: A) -> R {
    f(&|b| fix(f, b), a)
}
fn sum_tree(t: &Tree) -> i64 {
    match t {
        Tree::Leaf(v) => *v,
        Tree::Node(l, r) => sum_tree(l) + sum_tree(r),
        Tree::Many(children) => children.iter().map(sum_tree).sum(),
    }
}
fn build(depth: u32, seed: i64) -> Tree {
    if depth == 0 {
        Tree::Leaf(seed)
    } else if depth % 3 == 0 {
        Tree::Many((0..3).map(|i| build(depth - 1, seed + i)).collect())
    } else {
        Tree::Node(Box::new(build(depth - 1, seed * 2)), Box::new(build(depth - 1, seed + 1)))
    }
}
enum Tree {
    Leaf(i64),
    Node(Box<Tree>, Box<Tree>),
    Many(Vec<Tree>),
}
trait Visit {
    fn visit(&self, depth: u32) -> u32;
}
struct Ping;
struct Pong(u32);
impl Visit for Ping {
    fn visit(&self, depth: u32) -> u32 {
        if depth == 0 { 1 } else { (&Pong(depth) as &dyn Visit).visit(depth - 1) + 1 }
    }
}
impl Visit for Pong {
    fn visit(&self, depth: u32) -> u32 {
        if depth == 0 { self.0 } else { (&Ping as &dyn Visit).visit(depth - 1) + self.0 }
    }
}
fn hanoi(n: u32, from: char, to: char, via: char, moves: &mut Vec<(char, char)>) {
    if n == 0 {
        return;
    }
    hanoi(n - 1, from, via, to, moves);
    moves.push((from, to));
    hanoi(n - 1, via, to, from, moves);
}
fn permutations(items: &mut Vec<u8>, k: usize, out: &mut Vec<String>) {
    if k == items.len() {
        out.push(String::from_utf8(items.clone()).unwrap());
        return;
    }
    for i in k..items.len() {
        items.swap(k, i);
        permutations(items, k + 1, out);
        items.swap(k, i);
    }
}
fn deep(n: u32, acc: u64) -> u64 {
    if n == 0 { acc } else { deep(n - 1, acc.wrapping_mul(31).wrapping_add(n as u64)) }
}

pub fn run(x: i32) -> String {
    let n = x.rem_euclid(12) as u32;
    let mut out = Vec::new();
    out.push(factorial(n as u64 + 5).to_string());
    out.push(fib(n + 8).to_string());
    out.push(format!("{}{}", is_even(n + 20), is_odd(n + 20)));
    out.push(ackermann(2, n).to_string());
    out.push(through_pointer(apply_n, n).to_string());
    out.push(self_pointer(n, bounce, |v| v * 2).to_string());
    out.push(fix(&|rec, k: u64| if k == 0 { 1 } else { k * rec(k - 1) }, n as u64).to_string());
    out.push(fix(&|rec, (a, b): (u64, u64)| if b == 0 { a } else { rec((b, a % b)) }, (n as u64 * 6 + 12, 18)).to_string());
    out.push(sum_tree(&build(n % 7, 1)).to_string());
    out.push(Ping.visit(n).to_string());
    out.push(Pong(3).visit(n + 1).to_string());
    let mut moves = Vec::new();
    hanoi(n % 6, 'a', 'c', 'b', &mut moves);
    out.push(format!("{}{:?}", moves.len(), moves.last()));
    let mut perms = Vec::new();
    permutations(&mut b"abcd".to_vec(), 0, &mut perms);
    out.push(perms[(n as usize * 2) % perms.len()].clone());
    out.push(deep(600, n as u64).to_string());
    struct Rec<'a> {
        f: &'a dyn Fn(&Rec, u32) -> u32,
    }
    let rec = Rec { f: &|rec, k| if k < 2 { k } else { (rec.f)(rec, k - 1) + (rec.f)(rec, k - 2) } };
    out.push((rec.f)(&rec, n + 5).to_string());
    fn collatz(v: u64, steps: u32) -> u32 {
        if v == 1 { steps } else if v % 2 == 0 { collatz(v / 2, steps + 1) } else { collatz(3 * v + 1, steps + 1) }
    }
    out.push(collatz(n as u64 + 27, 0).to_string());
    let table: [fn(u32, &[fn(u32) -> u32]) -> u32; 2] = [
        |k, _| k,
        |k, fs| fs.iter().map(|f| f(k)).sum(),
    ];
    out.push(table[1](n, &[|v| v + 1, |v| v * 2, |v| table_leaf(v)]).to_string());
    out.join(" ")
}

fn table_leaf(v: u32) -> u32 {
    if v == 0 { 0 } else { 1 + table_leaf(v / 2) }
}
