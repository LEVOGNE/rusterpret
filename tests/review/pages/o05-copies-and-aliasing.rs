#[derive(Clone, Copy, Debug, PartialEq)]
struct Big {
    a: [u64; 8],
    tag: u8,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Small {
    a: u32,
    b: u32,
}
#[derive(Clone, Debug, PartialEq)]
struct Owned {
    name: String,
    list: Vec<u32>,
    big: Big,
}

fn bump(mut b: Big) -> u64 {
    b.a[0] += 1;
    b.tag += 1;
    b.a[0] + b.tag as u64
}
fn bump_return(mut b: Big) -> Big {
    b.a[0] += 100;
    b.a[7] = b.a[0];
    b
}
fn rotate(b: Big) -> Big {
    let mut out = Big { a: [0; 8], tag: 0 };
    for i in 0..8 {
        out.a[i] = b.a[(i + 1) % 8];
    }
    out.tag = b.tag;
    out
}
fn reverse_fresh(b: Big) -> Big {
    Big { a: [b.a[7], b.a[6], b.a[5], b.a[4], b.a[3], b.a[2], b.a[1], b.a[0]], tag: b.tag + 1 }
}
fn mix(a: Big, b: Big) -> Big {
    let mut out = a;
    for i in 0..8 {
        out.a[i] = a.a[i] * 10 + b.a[7 - i];
    }
    out
}
fn bump_small(mut s: Small) -> Small {
    s.a += 1;
    s.b = s.a * 2;
    s
}
fn swap_small(s: Small) -> Small {
    Small { a: s.b, b: s.a }
}
fn bump_array(mut a: [u64; 10]) -> [u64; 10] {
    for i in 1..10 {
        a[i] += a[i - 1];
    }
    a
}
fn bump_tuple(mut t: (u64, Big, u8)) -> (u64, Big, u8) {
    t.0 += 1;
    t.1.a[3] += 1;
    t.2 += 1;
    t
}
fn two_same(mut a: Big, mut b: Big) -> u64 {
    a.a[0] += 5;
    b.a[0] += 7;
    a.a[0] * 1000 + b.a[0]
}
fn rename(mut o: Owned) -> Owned {
    o.name.push('!');
    o.list.push(o.big.a[0] as u32);
    o.big.a[0] += 1;
    o
}
fn by_ref_and_value(r: &Big, mut v: Big) -> u64 {
    v.a[0] += 1000;
    r.a[0] * 10_000 + v.a[0]
}
fn by_mut_and_value(r: &mut Big, v: Big) -> u64 {
    r.a[0] += 1;
    r.a[1] = 77;
    v.a[0] * 100 + v.a[1]
}
fn write_then_read(out: &mut Big, input: Big) {
    out.a = [9; 8];
    out.tag = input.tag + input.a[0] as u8;
    out.a[0] = input.a[7];
}
trait Step {
    fn step(&self, b: Big) -> Big;
    fn consume(self, b: Big) -> Big;
}
impl Step for Big {
    fn step(&self, mut b: Big) -> Big {
        b.a[1] += self.a[1];
        b
    }
    fn consume(mut self, b: Big) -> Big {
        self.a[2] += b.a[2] + 1;
        self
    }
}

pub fn run(x: i32) -> String {
    let n = (x.rem_euclid(50)) as u64;
    let mut out = Vec::new();
    let original = Big { a: [n, 1, 2, 3, 4, 5, 6, 7], tag: 1 };
    let x1 = original;
    out.push(format!("{} {} {:?}", bump(x1), bump(x1), x1));
    let mut y = original;
    y = bump_return(y);
    y = bump_return(y);
    out.push(format!("{y:?}"));
    let mut r = original;
    for _ in 0..3 {
        r = rotate(r);
    }
    out.push(format!("{r:?}"));
    let mut f = original;
    f = reverse_fresh(f);
    f = reverse_fresh(reverse_fresh(reverse_fresh(f)));
    out.push(format!("{f:?}"));
    let mut m = original;
    m = mix(m, m);
    m = mix(m, original);
    m = mix(original, m);
    out.push(format!("{m:?}"));
    let mut s = Small { a: n as u32, b: 3 };
    s = bump_small(s);
    s = swap_small(s);
    s = swap_small(bump_small(s));
    out.push(format!("{s:?}"));
    let mut arr = [n; 10];
    arr = bump_array(arr);
    let kept = arr;
    arr = bump_array(arr);
    out.push(format!("{arr:?} {kept:?}"));
    let mut t = (n, original, 0u8);
    t = bump_tuple(t);
    let t_kept = t;
    t = bump_tuple(t);
    out.push(format!("{} {} {} {} {}", t.0, t.1.a[3], t.2, t_kept.0, t_kept.1.a[3]));
    out.push(two_same(original, original).to_string());
    let mut holder = (original, original);
    holder.0 = rotate(holder.0);
    holder.1 = mix(holder.0, holder.1);
    holder.0 = mix(holder.1, holder.0);
    out.push(format!("{:?}", holder));
    let mut list = [original; 3];
    list[0] = rotate(list[1]);
    list[1] = bump_return(list[1]);
    list[2] = mix(list[0], list[2]);
    let i = (n % 3) as usize;
    list[i] = rotate(list[i]);
    list[i] = mix(list[i], list[(i + 1) % 3]);
    out.push(format!("{:?}", list.map(|b| b.a.iter().sum::<u64>())));
    let mut boxed = Box::new(original);
    *boxed = rotate(*boxed);
    *boxed = bump_return(*boxed);
    out.push(format!("{:?}", boxed.a));
    let reference = &mut y;
    *reference = rotate(*reference);
    *reference = mix(*reference, *reference);
    out.push(format!("{:?}", y.a));
    let mut owned = Owned { name: "o".into(), list: vec![1], big: original };
    owned = rename(owned);
    owned = rename(rename(owned));
    owned.big = rotate(owned.big);
    out.push(format!("{} {:?} {:?}", owned.name, owned.list, owned.big.a));
    out.push(by_ref_and_value(&original, original).to_string());
    let mut target = original;
    let target_copy = target;
    out.push(by_mut_and_value(&mut target, target_copy).to_string());
    out.push(format!("{:?}", target.a));
    let mut w = original;
    let w_copy = w;
    write_then_read(&mut w, w_copy);
    out.push(format!("{w:?}"));
    let p: fn(Big) -> Big = rotate;
    let mut q = original;
    q = p(q);
    q = p(p(q));
    out.push(format!("{:?}", q.a));
    let c = |mut b: Big| {
        b.a[0] += n;
        b
    };
    let mut k = original;
    k = c(k);
    let k2 = c(k);
    out.push(format!("{:?} {:?}", k.a, k2.a));
    let d: &dyn Fn(Big) -> Big = &bump_return;
    let mut e = original;
    e = d(e);
    let e2 = d(e);
    out.push(format!("{:?} {:?}", e.a, e2.a));
    let mut st = original;
    st = st.step(st);
    st = st.consume(st);
    let dy: &dyn Step = &original;
    st = dy.step(st);
    out.push(format!("{:?}", st.a));
    let mut captured = original;
    let mut mutate_copy = move || {
        captured.a[0] += 1;
        captured.a[0]
    };
    out.push(format!("{} {} {}", mutate_copy(), mutate_copy(), captured.a[0]));
    let mut counter = 0u64;
    let mut next = || {
        counter += 1;
        counter
    };
    let pair = (next(), next(), next());
    out.push(format!("{pair:?}"));
    let mut z = 1;
    let sum = add3(z, {
        z += 10;
        z
    }, z);
    out.push(sum.to_string());
    let mut zb = original;
    let total = two_same(zb, {
        zb.a[0] += 50;
        zb
    });
    out.push(total.to_string());
    let (a, b) = (rotate(original), bump_return(original));
    let (a, b) = (b, a);
    out.push(format!("{} {}", a.a[0], b.a[0]));
    let mut sw1 = original;
    let mut sw2 = rotate(original);
    (sw1, sw2) = (sw2, sw1);
    std::mem::swap(&mut sw1, &mut sw2);
    sw1 = std::mem::replace(&mut sw2, sw1);
    out.push(format!("{:?} {:?}", sw1.a, sw2.a));
    out.join(" ")
}

fn add3(a: i32, b: i32, c: i32) -> i32 {
    a * 10_000 + b * 100 + c
}
