use std::panic::{self, AssertUnwindSafe};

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
fn consume(n: Noisy) {
    println!("consume {}", n.0);
}
fn maybe(name: &'static str, yes: bool) -> Option<Noisy> {
    println!("maybe {name}");
    if yes { Some(Noisy(name)) } else { None }
}
fn check(n: &Noisy, yes: bool) -> bool {
    println!("check {}", n.0);
    yes
}
struct Three {
    a: Noisy,
    b: Noisy,
    c: Noisy,
}
enum Either {
    Left(Noisy, Noisy),
    Right { only: Noisy },
}

pub fn run(x: i32) -> i32 {
    let flag = x % 2 == 0;
    let third = x % 3 == 0;
    println!("== conditional move");
    {
        let a = make("a");
        let b = make("b");
        if flag {
            consume(a);
        }
        if third {
            consume(b);
        }
        println!("end of scope");
    }
    println!("== move in loop");
    {
        let mut slot = Some(make("slot"));
        for i in 0..3 {
            if i == x.rem_euclid(4) {
                if let Some(n) = slot.take() {
                    consume(n);
                }
            }
        }
        println!("end of loop, slot is some: {}", slot.is_some());
    }
    println!("== partial move");
    {
        let three = Three { a: make("ta"), b: make("tb"), c: make("tc") };
        if flag {
            consume(three.b);
        } else {
            let Three { a, .. } = three;
            consume(a);
        }
        println!("end of scope");
    }
    println!("== move out of box");
    {
        let boxed = Box::new(Three { a: make("ba"), b: make("bb"), c: make("bc") });
        let b = boxed.b;
        println!("moved field {}", b.0);
        let whole = Box::new(make("whole"));
        let inner = *whole;
        println!("moved out {}", inner.0);
        let pair = Box::new((make("p0"), make("p1")));
        let (first, _) = *pair;
        println!("first {}", first.0);
    }
    println!("== array patterns");
    {
        let array = [make("e0"), make("e1"), make("e2")];
        let [first, _, third_one] = array;
        println!("{} {}", first.0, third_one.0);
        let other = [make("f0"), make("f1"), make("f2"), make("f3")];
        if flag {
            let [head, rest @ ..] = other;
            println!("{} {}", head.0, rest.len());
        } else {
            let [.., last] = other;
            println!("{}", last.0);
        }
        println!("end of scope");
    }
    println!("== match moves");
    {
        let either = if flag { Either::Left(make("l0"), make("l1")) } else { Either::Right { only: make("r") } };
        match either {
            Either::Left(first, _) if third => consume(first),
            Either::Left(_, second) => consume(second),
            Either::Right { only } if third => consume(only),
            Either::Right { .. } => println!("right kept"),
        }
        println!("end of match scope");
    }
    println!("== let chains");
    {
        if let Some(a) = maybe("chain a", true)
            && check(&a, flag)
            && let Some(b) = maybe("chain b", third)
        {
            println!("both {} {}", a.0, b.0);
        } else {
            println!("else branch");
        }
        println!("after chain");
        let value = maybe("while", true);
        let mut rounds = 0;
        while let Some(n) = value.as_ref()
            && rounds < 2
        {
            rounds += 1;
            println!("round {rounds} {}", n.0);
        }
    }
    println!("== reassign and shadow");
    {
        let mut v = make("v1");
        if flag {
            v = make("v2");
        }
        let v = if third { v } else { make("v3") };
        println!("holding {}", v.0);
        let moved;
        if flag {
            moved = make("late init");
            println!("initialised {}", moved.0);
        }
        println!("end of scope");
    }
    println!("== unwinding with flags");
    {
        let result = panic::catch_unwind(AssertUnwindSafe(|| {
            let a = make("ua");
            let b = make("ub");
            let three = Three { a: make("uta"), b: make("utb"), c: make("utc") };
            if flag {
                consume(a);
            }
            consume(three.b);
            let boxed = Box::new(make("ubox"));
            if third {
                consume(*boxed);
            }
            if x >= 0 {
                panic!("with flags set");
            }
            consume(b);
        }));
        println!("caught {}", result.is_err());
    }
    println!("== closures and options");
    {
        let captured = make("captured");
        let other = make("other");
        let closure = move || {
            if flag {
                consume(captured);
            }
            println!("closure body ends");
        };
        if third {
            closure();
        }
        println!("after closure {}", other.0);
        let mut list = vec![make("l0"), make("l1"), make("l2")];
        let taken = if flag { Some(list.remove(1)) } else { None };
        let replaced = std::mem::replace(&mut list[0], make("l0 new"));
        println!("taken {} replaced {}", taken.is_some(), replaced.0);
    }
    println!("== end");
    x
}
