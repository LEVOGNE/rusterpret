use std::fmt::Debug;

fn dup<T: Clone>(v: &T) -> (T, T) {
    (v.clone(), Clone::clone(v))
}
fn add(a: i32, b: i32) -> i32 {
    a + b
}
fn call_twice<F: Fn(i32) -> i32 + Clone>(f: F, v: i32) -> i32 {
    let g = f.clone();
    f(v) + g(v + 1)
}
fn copy_it<T: Copy>(v: T) -> [T; 2] {
    [v, v]
}
fn show<T: Debug>(v: T) -> String {
    format!("{v:?}")
}
fn defaulted<T: Default + Debug>() -> String {
    format!("{:?}", T::default())
}

pub fn run(x: i32) -> String {
    let s = x % 1000;
    let mut out = Vec::new();
    let text = String::from("cap");
    let closure = move |v: i32| v + s + text.len() as i32;
    let (c1, c2) = dup(&closure);
    out.push((c1(1) + c2(2) + closure(3)).to_string());
    out.push(call_twice(closure.clone(), 5).to_string());
    let small = |v: i32| v * 2;
    let copies = copy_it(small);
    out.push((copies[0](s) + copies[1](1)).to_string());
    out.push(call_twice(small, 5).to_string());
    let by_ref_capture = {
        let base = &s;
        move |v: i32| v + *base
    };
    let copied = by_ref_capture;
    out.push((by_ref_capture(1) + copied(2)).to_string());
    let item = add;
    let (i1, i2) = dup(&item);
    out.push((i1(1, 2) + i2(3, 4)).to_string());
    let pointer: fn(i32, i32) -> i32 = add;
    let (p1, p2) = dup(&pointer);
    out.push((p1(1, 2) + p2(3, 4)).to_string());
    out.push(copy_it(pointer)[1](s, 1).to_string());
    let tuple = (s, String::from("t"), 2.5f32, (), [1u8, 2], Some('c'));
    let (t1, t2) = dup(&tuple);
    out.push(show((t1, t2)));
    let array = [String::from("a"), String::from("b"), s.to_string()];
    let (a1, a2) = dup(&array);
    out.push(show((a1, a2)));
    let nested = ((s, (s as u8, [s as i64; 3])), [(1u16, 'x'); 2]);
    out.push(show(dup(&nested)));
    let big = [[s; 8]; 8];
    out.push(dup(&big).1.iter().flatten().sum::<i32>().to_string());
    out.push(show(dup(&())));
    out.push(show(dup(&((), ((), ()), [(); 3]))));
    let empty: [String; 0] = [];
    out.push(show(dup(&empty)));
    let reference = &tuple;
    out.push(show(dup(&reference).0.1.len()));
    let raw: *const i32 = &s;
    out.push(unsafe { *dup(&raw).1 }.to_string());
    out.push(show(dup(&Some(Box::new(s)))));
    out.push(show(dup(&vec![Some(String::from("v")), None])));
    out.push(show(dup(&(1u128 << 100, -1i128, 'c', true, f64::MAX))));
    let boxed_closure: Box<dyn Fn(i32) -> i32> = Box::new(closure.clone());
    out.push(boxed_closure(0).to_string());
    out.push(defaulted::<(u8, String, Option<i32>, [bool; 3], ())>());
    out.push(defaulted::<[(i8, char); 2]>());
    out.push(show((1, "a", 2.0) == (1, "a", 2.0)));
    out.push(show((1, "a", 2.0).partial_cmp(&(1, "b", 0.0))));
    out.push(show([1, 2, 3].cmp(&[1, 2, 4])));
    out.push(show((s, 'a').max((s, 'b'))));
    let eq: fn(&(i32, u8), &(i32, u8)) -> bool = PartialEq::eq;
    out.push(show(eq(&(s, 1), &(s, 1))));
    let cl: fn(&(i32, String)) -> (i32, String) = Clone::clone;
    out.push(show(cl(&(s, "z".to_string()))));
    let cl_arr: fn(&[String; 2]) -> [String; 2] = Clone::clone;
    out.push(show(cl_arr(&["q".to_string(), "r".to_string()])));
    let cl_fn: fn(&fn(i32, i32) -> i32) -> fn(i32, i32) -> i32 = Clone::clone;
    out.push(cl_fn(&pointer)(s, 2).to_string());
    let df: fn() -> (u8, [i32; 2]) = Default::default;
    out.push(show(df()));
    let dr: fn(String) = drop;
    dr("gone".to_string());
    let dr2: fn((String, Vec<u8>)) = std::mem::drop;
    dr2(("a".into(), vec![1]));
    out.push(show(vec![(s, "a".to_string()); 3]));
    out.push(show([(s as u8, [1u16; 2]); 2].to_vec()));
    let hash_of = |v: &(i32, &str, [u8; 2])| {
        use std::hash::{Hash, Hasher};
        struct Sum(u64);
        impl Hasher for Sum {
            fn finish(&self) -> u64 {
                self.0
            }
            fn write(&mut self, bytes: &[u8]) {
                for b in bytes {
                    self.0 = self.0.wrapping_mul(31).wrapping_add(*b as u64);
                }
            }
        }
        let mut h = Sum(0);
        v.hash(&mut h);
        h.finish()
    };
    out.push(hash_of(&(s, "h", [1, 2])).to_string());
    out.join(" ")
}
