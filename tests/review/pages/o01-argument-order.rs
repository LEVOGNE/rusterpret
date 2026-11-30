use std::ops::{Add, AddAssign, Index, IndexMut, Mul};

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}
fn make(name: &'static str) -> Noisy {
    println!("make {name}");
    Noisy(name)
}
fn number(name: &str, v: i32) -> i32 {
    println!("number {name}");
    v
}
fn take2(a: Noisy, b: Noisy) -> i32 {
    println!("in take2 {} {}", a.0, b.0);
    2
}
fn take3(_: Noisy, b: Noisy, _: Noisy) -> Noisy {
    println!("in take3");
    b
}
fn take_ref(a: &Noisy, b: Noisy, c: &Noisy) -> usize {
    println!("in take_ref {} {} {}", a.0, b.0, c.0);
    a.0.len() + b.0.len() + c.0.len()
}
fn pick(name: &str) -> fn(i32, i32) -> i32 {
    println!("pick {name}");
    |a, b| a * 10 + b
}
fn pick_closure(name: &'static str) -> impl Fn(i32, i32) -> i32 {
    println!("pick closure {name}");
    move |a, b| a * 100 + b + name.len() as i32
}

#[derive(Debug, Clone, Copy)]
struct Num(i32);
impl Add for Num {
    type Output = Num;
    fn add(self, o: Num) -> Num {
        println!("add {} {}", self.0, o.0);
        Num(self.0 + o.0)
    }
}
impl Mul for Num {
    type Output = Num;
    fn mul(self, o: Num) -> Num {
        println!("mul {} {}", self.0, o.0);
        Num(self.0 * o.0)
    }
}
impl AddAssign for Num {
    fn add_assign(&mut self, o: Num) {
        println!("add_assign {} {}", self.0, o.0);
        self.0 += o.0;
    }
}
fn num(v: i32) -> Num {
    println!("num {v}");
    Num(v)
}
struct Table(Vec<Num>, Vec<i32>);
impl Index<usize> for Table {
    type Output = Num;
    fn index(&self, i: usize) -> &Num {
        println!("index {i}");
        &self.0[i]
    }
}
impl IndexMut<usize> for Table {
    fn index_mut(&mut self, i: usize) -> &mut Num {
        println!("index_mut {i}");
        &mut self.0[i]
    }
}
fn at(i: usize) -> usize {
    println!("at {i}");
    i
}
struct Pair {
    first: Noisy,
    second: Noisy,
    third: i32,
}
struct Recv(&'static str);
impl Recv {
    fn method(&self, a: i32, b: i32) -> i32 {
        println!("method on {}", self.0);
        a - b
    }
    fn consume(self, a: Noisy) -> i32 {
        println!("consume {} {}", self.0, a.0);
        1
    }
    fn chain(&mut self, name: &'static str) -> &mut Self {
        println!("chain {} -> {name}", self.0);
        self.0 = name;
        self
    }
}
impl Drop for Recv {
    fn drop(&mut self) {
        println!("drop recv {}", self.0);
    }
}
fn recv(name: &'static str) -> Recv {
    println!("recv {name}");
    Recv(name)
}

pub fn run(x: i32) -> i32 {
    match x {
        0 => take2(make("a"), make("b")),
        1 => {
            let kept = take3(make("a"), make("b"), make("c"));
            println!("after take3");
            kept.0.len() as i32
        }
        2 => take_ref(&make("a"), make("b"), &make("c")) as i32,
        3 => pick("p")(number("a", 1), number("b", 2)),
        4 => pick_closure("q")(number("a", 1), number("b", 2)),
        5 => recv("r").method(number("a", 5), number("b", 3)),
        6 => recv("r").consume(make("a")),
        7 => (num(1) + num(2) * num(3) + num(4)).0,
        8 => {
            let mut t = Table(vec![Num(1), Num(2), Num(3)], vec![10, 20, 30]);
            t[at(1)] += num(5);
            t.1[at(2)] += number("rhs", 7);
            let s = t[at(0)] + t[at(1)];
            s.0 + t.1[2]
        }
        9 => {
            let p = Pair { third: number("third", 3), second: make("second"), first: make("first") };
            println!("built");
            p.third
        }
        10 => {
            let t = (make("t0"), number("t1", 1), make("t2"));
            let a = [make("a0"), make("a1")];
            println!("built");
            t.1 + a.len() as i32
        }
        11 => {
            let mut v = vec![1, 2, 3];
            v.push(v.len() as i32);
            let n = v.len();
            v[n - 1] += v[0];
            v.iter().sum()
        }
        12 => {
            let mut r = recv("start");
            r.chain("one").chain("two").method(number("a", 9), number("b", 1))
        }
        13 => {
            let _ = make("ignored");
            let _kept = make("kept");
            let _ = &make("temporary reference");
            println!("end of block");
            13
        }
        14 => {
            let mut slot = make("old");
            println!("before assignment");
            slot = make("new");
            println!("after assignment");
            slot.0.len() as i32
        }
        15 => {
            let outer = make("outer");
            let n = {
                let _inner = make("inner");
                make("tail temporary").0.len() as i32
            };
            println!("after block {}", outer.0);
            n
        }
        16 => {
            match make("scrutinee").0.len() {
                9 => println!("arm nine"),
                _ => println!("arm other"),
            }
            println!("after match");
            if let Some(n) = Some(make("if let")).as_ref().map(|n| n.0.len()) {
                println!("then {n}");
            } else {
                println!("else");
            }
            println!("after if let");
            16
        }
        17 => {
            let closure = {
                let a = make("captured a");
                let b = make("captured b");
                move || a.0.len() + b.0.len()
            };
            println!("closure built");
            let n = closure();
            println!("closure called");
            drop(closure);
            println!("closure dropped");
            n as i32
        }
        18 => {
            let once: Box<dyn FnOnce() -> i32> = {
                let a = make("moved into once");
                Box::new(move || {
                    let inner = a;
                    println!("once runs");
                    inner.0.len() as i32
                })
            };
            let unused: Box<dyn FnOnce() -> i32> = {
                let a = make("never called");
                Box::new(move || a.0.len() as i32)
            };
            let n = once();
            println!("once done");
            drop(unused);
            n
        }
        19 => {
            let v = vec![make("v0"), make("v1"), make("v2")];
            let mut it = v.into_iter();
            let first = it.next();
            println!("took first");
            drop(it);
            println!("dropped rest");
            first.map_or(0, |n| n.0.len() as i32)
        }
        20 => {
            let a = make("a");
            let b = make("b");
            let pair = Pair { first: a, second: b, third: 0 };
            let Pair { second, .. } = pair;
            println!("partially moved");
            second.0.len() as i32
        }
        _ => 0,
    }
}
