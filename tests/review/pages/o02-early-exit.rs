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
fn check(v: i32) -> Result<i32, String> {
    println!("check {v}");
    if v % 3 == 0 { Err(format!("bad {v}")) } else { Ok(v) }
}
fn maybe(v: i32) -> Option<i32> {
    println!("maybe {v}");
    if v % 2 == 0 { None } else { Some(v) }
}
fn early(v: i32) -> i32 {
    let _a = make("a");
    if v > 5 {
        let _b = make("b");
        return v + take(make("returned argument"));
    }
    let _c = make("c");
    v
}
fn take(n: Noisy) -> i32 {
    println!("take {}", n.0);
    n.0.len() as i32
}
fn question(v: i32) -> Result<i32, String> {
    let _a = make("a");
    let first = check(v)?;
    let _b = make("b");
    let second = take(make("argument")) + check(first + 1)?;
    let _c = make("c");
    Ok(first + second + check(v + 2)?)
}
fn question_option(v: i32) -> Option<i32> {
    let _a = make("a");
    let n = maybe(v)? + maybe(take(make("argument")) + v)?;
    let _b = make("b");
    Some(n)
}
fn looping(v: i32) -> i32 {
    let _outside = make("outside");
    let mut total = 0;
    'outer: for i in 0..4 {
        let _per_i = make("per i");
        for j in 0..4 {
            let _per_j = make("per j");
            if j == 2 {
                continue 'outer;
            }
            if i == 2 {
                break 'outer;
            }
            total += i * 10 + j + v;
        }
    }
    let found = loop {
        let _in_loop = make("in loop");
        total += 1;
        if total % 4 == 0 {
            break make("break value");
        }
    };
    println!("found {}", found.0);
    total
}
fn tail(v: i32) -> usize {
    let local = make("local");
    let _ = &local;
    make("tail").0.len() + v as usize
}
fn in_closure(v: i32) -> Result<i32, String> {
    let inner = |w: i32| -> Result<i32, String> {
        let _g = make("closure guard");
        let n = check(w)?;
        Ok(n * 2)
    };
    let _a = make("a");
    let n = inner(v)?;
    let _b = make("b");
    Ok(inner(n + 1)? + 1)
}
fn let_else(v: Option<Noisy>) -> usize {
    let _a = make("a");
    let Some(n) = v else {
        let _b = make("in else");
        return 0;
    };
    println!("have {}", n.0);
    n.0.len()
}
fn nested_result(v: i32) -> Result<Option<i32>, String> {
    let _a = make("a");
    let r = check(v).map(maybe)?;
    let _b = make("b");
    Ok(r.map(|n| n + 1))
}
fn iterate(v: i32) -> Result<Vec<Noisy>, String> {
    let mut out = Vec::new();
    for (i, name) in ["i0", "i1", "i2", "i3"].into_iter().enumerate() {
        check(v + i as i32)?;
        out.push(make(name));
    }
    Ok(out)
}

pub fn run(x: i32) -> String {
    let v = x.rem_euclid(12);
    println!("== early");
    let a = early(v);
    println!("== question");
    let b = question(v);
    println!("== question_option");
    let c = question_option(v);
    println!("== looping");
    let d = looping(v);
    println!("== tail");
    let e = tail(v);
    println!("== in_closure");
    let f = in_closure(v);
    println!("== let_else");
    let g = let_else(if v % 2 == 0 { Some(make("given")) } else { None });
    println!("== nested_result");
    let h = nested_result(v);
    println!("== iterate");
    let i = iterate(v).map(|list| list.len());
    println!("== done");
    format!("{a} {b:?} {c:?} {d} {e} {f:?} {g} {h:?} {i:?}")
}
