use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Debug)]
struct Counter {
    name: String,
    value: i64,
    extra: [u8; 3],
}

impl Counter {
    fn new(name: &str, value: i64) -> Self {
        Counter { name: name.to_string(), value, extra: [1, 2, 3] }
    }
    fn by_value(self) -> String {
        format!("{}={}", self.name, self.value)
    }
    fn by_ref(&self) -> i64 {
        self.value * 2
    }
    fn by_mut(&mut self, add: i64) -> &mut Self {
        self.value += add;
        self
    }
    fn boxed(self: Box<Self>) -> i64 {
        self.value + self.extra[2] as i64
    }
    fn shared(self: Rc<Self>) -> usize {
        Rc::strong_count(&self) * 100 + self.name.len()
    }
    fn atomic(self: Arc<Self>, more: u8) -> usize {
        Arc::strong_count(&self) * 100 + self.extra[1] as usize + more as usize
    }
    fn pinned(self: Pin<&mut Self>, add: i64) -> i64 {
        let this = self.get_mut();
        this.value += add;
        this.value
    }
    fn pinned_box(self: Pin<Box<Self>>) -> i64 {
        self.value - 1
    }
    fn ref_rc(self: &Rc<Self>) -> usize {
        Rc::strong_count(self) + self.value as usize % 7
    }
    fn ref_box(self: &Box<Self>) -> i64 {
        self.value + 1000
    }
    fn mut_box(self: &mut Box<Self>, add: i64) {
        self.value += add;
    }
}

#[derive(Clone, Copy)]
struct Zero;

impl Zero {
    fn by_value(self, a: i32) -> i32 {
        a + 1
    }
    fn by_ref(&self, a: i32, b: i32) -> i32 {
        a * 10 + b
    }
    fn by_mut(&mut self, a: u8, b: i64, c: u8) -> i64 {
        a as i64 * 10000 + b * 100 + c as i64
    }
    fn boxed(self: Box<Self>, a: i32) -> i32 {
        a - 1
    }
    fn shared(self: Rc<Self>, a: i32) -> i32 {
        a - 2
    }
    fn pinned(self: Pin<&mut Self>, a: i32) -> i32 {
        a - 3
    }
}

pub fn run(x: i32) -> String {
    let wide = x as i64;
    let mut out = Vec::new();
    let c = Counter::new("alpha", wide);
    out.push(c.clone().by_value());
    out.push(Counter::by_value(c.clone()));
    out.push(c.by_ref().to_string());
    out.push(Counter::by_ref(&c).to_string());
    let mut m = c.clone();
    m.by_mut(3).by_mut(4);
    Counter::by_mut(&mut m, 5);
    out.push(m.value.to_string());
    out.push(Box::new(c.clone()).boxed().to_string());
    out.push(Counter::boxed(Box::new(m.clone())).to_string());
    let rc = Rc::new(c.clone());
    out.push(rc.clone().shared().to_string());
    out.push(Counter::shared(Rc::clone(&rc)).to_string());
    out.push(rc.ref_rc().to_string());
    let arc = Arc::new(c.clone());
    out.push(arc.clone().atomic(9).to_string());
    out.push(Counter::atomic(arc, 1).to_string());
    let mut p = c.clone();
    out.push(Pin::new(&mut p).pinned(11).to_string());
    out.push(Counter::pinned(Pin::new(&mut p), 12).to_string());
    out.push(Box::pin(c.clone()).pinned_box().to_string());
    let mut b = Box::new(c.clone());
    out.push(b.ref_box().to_string());
    b.mut_box(77);
    out.push(b.ref_box().to_string());
    let mut z = Zero;
    out.push(z.by_value(x).to_string());
    out.push(z.by_ref(x, 3).to_string());
    out.push(z.by_mut(7, wide, 9).to_string());
    out.push(Box::new(z).boxed(x).to_string());
    out.push(Rc::new(z).shared(x).to_string());
    out.push(Pin::new(&mut z).pinned(x).to_string());
    let f1: fn(Zero, i32) -> i32 = Zero::by_value;
    let f2: fn(&Zero, i32, i32) -> i32 = Zero::by_ref;
    let f3: fn(&mut Zero, u8, i64, u8) -> i64 = Zero::by_mut;
    let f4: fn(Box<Zero>, i32) -> i32 = Zero::boxed;
    let f5: fn(Rc<Zero>, i32) -> i32 = Zero::shared;
    let f6: fn(Pin<&mut Zero>, i32) -> i32 = Zero::pinned;
    out.push(f1(z, x).to_string());
    out.push(f2(&z, x, 4).to_string());
    out.push(f3(&mut z, 1, wide, 2).to_string());
    out.push(f4(Box::new(z), x).to_string());
    out.push(f5(Rc::new(z), x).to_string());
    out.push(f6(Pin::new(&mut z), x).to_string());
    let g1: fn(Counter) -> String = Counter::by_value;
    let g2: fn(&Counter) -> i64 = Counter::by_ref;
    let g3: fn(Box<Counter>) -> i64 = Counter::boxed;
    let g4: fn(Rc<Counter>) -> usize = Counter::shared;
    let g5: for<'a> fn(&'a mut Counter, i64) -> &'a mut Counter = Counter::by_mut;
    let g6: fn(&str, i64) -> Counter = Counter::new;
    out.push(g1(c.clone()));
    out.push(g2(&c).to_string());
    out.push(g3(Box::new(c.clone())).to_string());
    out.push(g4(Rc::new(c.clone())).to_string());
    let mut n = g6("beta", wide + 1);
    g5(g5(&mut n, 1), 2);
    out.push(n.by_value());
    out.join(" ")
}
