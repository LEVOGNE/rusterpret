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
struct Config {
    first: Noisy,
    second: Noisy,
    third: Noisy,
    number: i32,
}
fn base() -> Config {
    Config { first: make("base first"), second: make("base second"), third: make("base third"), number: 1 }
}
fn pass(n: Noisy) -> Noisy {
    println!("pass {}", n.0);
    n
}
fn pair(a: Noisy, b: Noisy) -> (Noisy, Noisy) {
    println!("pair {} {}", a.0, b.0);
    (b, a)
}
fn pick(first: bool, a: Noisy, b: Noisy) -> Noisy {
    if first { a } else { b }
}
fn length(n: &Noisy) -> usize {
    n.0.len()
}
struct Wrapper<'a>(&'a Noisy);
impl Drop for Wrapper<'_> {
    fn drop(&mut self) {
        println!("drop wrapper of {}", (self.0).0);
    }
}
fn wrap(n: &Noisy) -> Wrapper<'_> {
    println!("wrap {}", n.0);
    Wrapper(n)
}

pub fn run(x: i32) -> usize {
    let flag = x % 2 == 0;
    println!("== struct update");
    {
        let updated = Config { second: make("new second"), number: x, ..base() };
        println!("updated {} {} {} {}", updated.first.0, updated.second.0, updated.third.0, updated.number);
        let kept = base();
        let partly = Config { first: make("new first"), ..kept };
        println!("partly {} {}", partly.first.0, partly.third.0);
    }
    println!("== returned values");
    {
        let a = pass(pass(make("twice passed")));
        let (b, c) = pair(make("left"), make("right"));
        let d = pick(flag, make("picked a"), make("picked b"));
        println!("{} {} {} {}", a.0, b.0, c.0, d.0);
        let _ = pass(make("discarded result"));
        pass(make("statement result"));
        println!("end of scope");
    }
    println!("== temporaries in arguments");
    let total = {
        let n = length(&make("temporary argument")) + length(&pass(make("passed temporary")));
        println!("sum computed");
        let w = wrap(&make("wrapped temporary")).0.0.len();
        println!("wrapper statement done");
        n + w
    };
    println!("== temporaries in conditions");
    {
        if length(&make("in if condition")) > 3 {
            println!("inside if");
        }
        while length(&make("in while condition")) < 3 {}
        match length(&make("in match scrutinee")) {
            n if n > length(&make("in guard")) => println!("guard true"),
            _ => println!("guard false"),
        }
        let value = if flag { length(&make("then temporary")) } else { length(&make("else temporary")) };
        println!("value {value}");
        for i in 0..length(&make("in range bound")).min(2) {
            println!("iteration {i}");
        }
    }
    println!("== nested blocks and shadowing");
    {
        let v = make("outer v");
        let v = {
            let inner = make("inner");
            let _ = &inner;
            pick(flag, v, inner)
        };
        println!("holding {}", v.0);
        let v = make("shadow");
        let _keep = (make("tuple a"), make("tuple b"));
        let (_, second) = (make("pattern a"), make("pattern b"));
        println!("{} {}", v.0, second.0);
    }
    println!("== closures as arguments");
    {
        let apply = |f: &dyn Fn(Noisy) -> Noisy, n: Noisy| f(n);
        let result = apply(&|n| pass(n), make("through closure"));
        let boxed: Box<dyn FnOnce(Noisy) -> usize> = Box::new(|n| length(&n));
        let n = boxed(make("into boxed once"));
        println!("{} {n}", result.0);
    }
    println!("== end");
    total
}
