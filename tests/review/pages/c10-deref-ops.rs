use std::cell::RefCell;
use std::ops::{
    Add, AddAssign, BitAnd, BitOr, BitXor, Deref, DerefMut, Div, Index, IndexMut, Mul, Neg, Not, Rem,
    Shl, Shr, Sub, SubAssign,
};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
struct V2 {
    x: i64,
    y: i64,
}
impl Add for V2 {
    type Output = V2;
    fn add(self, o: V2) -> V2 {
        V2 { x: self.x + o.x, y: self.y + o.y }
    }
}
impl<'a> Add<&'a V2> for &'a V2 {
    type Output = V2;
    fn add(self, o: &V2) -> V2 {
        V2 { x: self.x + o.x + 1, y: self.y + o.y + 1 }
    }
}
impl Add<i64> for V2 {
    type Output = V2;
    fn add(self, o: i64) -> V2 {
        V2 { x: self.x + o, y: self.y + o }
    }
}
impl Add<V2> for i64 {
    type Output = i64;
    fn add(self, o: V2) -> i64 {
        self + o.x + o.y
    }
}
impl Sub for V2 {
    type Output = V2;
    fn sub(self, o: V2) -> V2 {
        V2 { x: self.x - o.x, y: self.y - o.y }
    }
}
impl Mul<i64> for V2 {
    type Output = V2;
    fn mul(self, o: i64) -> V2 {
        V2 { x: self.x * o, y: self.y * o }
    }
}
impl Mul for V2 {
    type Output = i64;
    fn mul(self, o: V2) -> i64 {
        self.x * o.x + self.y * o.y
    }
}
impl Div<i64> for V2 {
    type Output = Option<V2>;
    fn div(self, o: i64) -> Option<V2> {
        if o == 0 { None } else { Some(V2 { x: self.x / o, y: self.y / o }) }
    }
}
impl Rem<i64> for V2 {
    type Output = (i64, i64);
    fn rem(self, o: i64) -> (i64, i64) {
        (self.x.rem_euclid(o), self.y.rem_euclid(o))
    }
}
impl Neg for V2 {
    type Output = V2;
    fn neg(self) -> V2 {
        V2 { x: -self.x, y: -self.y }
    }
}
impl Not for V2 {
    type Output = bool;
    fn not(self) -> bool {
        self.x == 0 && self.y == 0
    }
}
impl AddAssign for V2 {
    fn add_assign(&mut self, o: V2) {
        self.x += o.x;
        self.y += o.y;
    }
}
impl SubAssign<i64> for V2 {
    fn sub_assign(&mut self, o: i64) {
        self.x -= o;
        self.y -= o;
    }
}
impl BitAnd for V2 {
    type Output = V2;
    fn bitand(self, o: V2) -> V2 {
        V2 { x: self.x & o.x, y: self.y & o.y }
    }
}
impl BitOr for V2 {
    type Output = V2;
    fn bitor(self, o: V2) -> V2 {
        V2 { x: self.x | o.x, y: self.y | o.y }
    }
}
impl BitXor<()> for V2 {
    type Output = V2;
    fn bitxor(self, _: ()) -> V2 {
        V2 { x: self.y, y: self.x }
    }
}
impl Shl<u8> for V2 {
    type Output = V2;
    fn shl(self, o: u8) -> V2 {
        V2 { x: self.x << o, y: self.y }
    }
}
impl Shr<u8> for V2 {
    type Output = V2;
    fn shr(self, o: u8) -> V2 {
        V2 { x: self.x, y: self.y >> o }
    }
}
impl Index<usize> for V2 {
    type Output = i64;
    fn index(&self, i: usize) -> &i64 {
        if i == 0 { &self.x } else { &self.y }
    }
}
impl IndexMut<usize> for V2 {
    fn index_mut(&mut self, i: usize) -> &mut i64 {
        if i == 0 { &mut self.x } else { &mut self.y }
    }
}
impl Index<&str> for V2 {
    type Output = i64;
    fn index(&self, i: &str) -> &i64 {
        if i == "x" { &self.x } else { &self.y }
    }
}

struct Wrapper<T> {
    inner: T,
    reads: RefCell<u32>,
}
impl<T> Deref for Wrapper<T> {
    type Target = T;
    fn deref(&self) -> &T {
        *self.reads.borrow_mut() += 1;
        &self.inner
    }
}
impl<T> DerefMut for Wrapper<T> {
    fn deref_mut(&mut self) -> &mut T {
        *self.reads.borrow_mut() += 100;
        &mut self.inner
    }
}
fn wrap<T>(inner: T) -> Wrapper<T> {
    Wrapper { inner, reads: RefCell::new(0) }
}
fn takes_str(s: &str) -> usize {
    s.len()
}
fn takes_slice(s: &[i64]) -> i64 {
    s.iter().sum()
}

struct Callable {
    f: Box<dyn Fn(i32) -> i32>,
}
impl Deref for Callable {
    type Target = dyn Fn(i32) -> i32;
    fn deref(&self) -> &Self::Target {
        &*self.f
    }
}

pub fn run(x: i32) -> String {
    let w = (x % 1000) as i64;
    let mut out = Vec::new();
    let a = V2 { x: w, y: 2 };
    let b = V2 { x: 5, y: -3 };
    out.push(format!("{:?}", a + b));
    out.push(format!("{:?}", &a + &b));
    out.push(format!("{:?}", a + 10));
    out.push(format!("{:?}", 10 + a));
    out.push(format!("{:?}", a - b));
    out.push(format!("{:?}", a * 3));
    out.push(format!("{:?}", a * b));
    out.push(format!("{:?}", a / 2));
    out.push(format!("{:?}", a / 0));
    out.push(format!("{:?}", a % 7));
    out.push(format!("{:?}", -a));
    out.push(format!("{:?}", !a));
    out.push(format!("{:?}", !(a - a)));
    let mut c = a;
    c += b;
    c -= 1;
    c[0] += 100;
    c[1] *= 2;
    out.push(format!("{:?} {} {} {}", c, c[0], c["x"], c["y"]));
    out.push(format!("{:?}", a & b));
    out.push(format!("{:?}", a | b));
    out.push(format!("{:?}", a ^ ()));
    out.push(format!("{:?}", a << 2));
    out.push(format!("{:?}", a >> 1));
    out.push(format!("{:?} {:?}", a == b, a.partial_cmp(&b)));
    out.push(format!("{}", a < b));
    let add: fn(V2, V2) -> V2 = <V2 as Add>::add;
    let neg: fn(V2) -> V2 = Neg::neg;
    let idx: fn(&V2, usize) -> &i64 = Index::index;
    out.push(format!("{:?} {:?} {}", add(a, b), neg(a), idx(&a, 1)));
    out.push(format!("{:?}", [a, b, a].into_iter().fold(V2 { x: 0, y: 0 }, Add::add)));
    out.push([1i64, 2, 3].iter().map(Neg::neg).map(|v: i64| v.to_string()).collect::<String>());
    let s = wrap(String::from("hello"));
    out.push(s.len().to_string());
    out.push(takes_str(&s).to_string());
    out.push(s.to_uppercase());
    out.push(s.reads.borrow().to_string());
    let mut v = wrap(vec![w, 2, 3]);
    v.push(4);
    v[0] += 1;
    out.push(takes_slice(&v).to_string());
    out.push(v.iter().map(|n| n * 2).sum::<i64>().to_string());
    out.push(v.reads.borrow().to_string());
    let nested = wrap(wrap(wrap(a)));
    out.push(nested.x.to_string());
    out.push((**nested).y.to_string());
    out.push(format!("{}{}{}", nested.reads.borrow(), nested.inner.reads.borrow(), nested.inner.inner.reads.borrow()));
    let rc = Rc::new(RefCell::new(wrap(Box::new(a))));
    rc.borrow_mut().x += 1;
    out.push(rc.borrow().x.to_string());
    out.push(rc.borrow().reads.borrow().to_string());
    let callable = Callable { f: Box::new(move |v| v + x % 10) };
    out.push(callable(5).to_string());
    out.push((*callable)(6).to_string());
    let wrapped_fn = wrap(|v: i64| v * 2);
    out.push(wrapped_fn(w).to_string());
    out.push((wrapped_fn.deref())(w).to_string());
    let wrapped_ptr = wrap(takes_str as fn(&str) -> usize);
    out.push(wrapped_ptr("four").to_string());
    out.join(" ")
}
