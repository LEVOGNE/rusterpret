use std::any::Any;
use std::fmt::{Debug, Display};
use std::pin::Pin;
use std::rc::Rc;

trait Named {
    fn name(&self) -> String;
    fn shout(&self) -> String {
        self.name().to_uppercase()
    }
}

trait Shape: Named + Debug {
    fn area(&self) -> i64;
    fn scale(&mut self, by: i64);
    fn describe(&self) -> String {
        format!("{}:{}", self.name(), self.area())
    }
    fn consume(self: Box<Self>) -> i64;
    fn shared(self: Rc<Self>) -> usize;
    fn pinned(self: Pin<&mut Self>, add: i64) -> i64;
    fn generic<T: Display>(&self, v: T) -> String
    where
        Self: Sized,
    {
        format!("{}+{v}", self.name())
    }
    fn many(&self, a: u8, b: (), c: i64, d: &str, e: u128, f: bool) -> String {
        format!("{a}{b:?}{c}{d}{e}{f}{}", self.area())
    }
}

#[derive(Debug)]
struct Square(i64);
#[derive(Debug)]
struct Rect {
    w: i64,
    h: i64,
    label: String,
}
#[derive(Debug)]
struct Point;

impl Named for Square {
    fn name(&self) -> String {
        "square".into()
    }
}
impl Named for Rect {
    fn name(&self) -> String {
        self.label.clone()
    }
    fn shout(&self) -> String {
        format!("RECT {}", self.label)
    }
}
impl Named for Point {
    fn name(&self) -> String {
        "point".into()
    }
}
impl Shape for Square {
    fn area(&self) -> i64 {
        self.0 * self.0
    }
    fn scale(&mut self, by: i64) {
        self.0 *= by;
    }
    fn consume(self: Box<Self>) -> i64 {
        self.0
    }
    fn shared(self: Rc<Self>) -> usize {
        Rc::strong_count(&self)
    }
    fn pinned(self: Pin<&mut Self>, add: i64) -> i64 {
        self.get_mut().0 += add;
        add
    }
}
impl Shape for Rect {
    fn area(&self) -> i64 {
        self.w * self.h
    }
    fn scale(&mut self, by: i64) {
        self.w *= by;
        self.h *= by;
    }
    fn describe(&self) -> String {
        format!("rect {}x{}", self.w, self.h)
    }
    fn consume(self: Box<Self>) -> i64 {
        self.w + self.h + self.label.len() as i64
    }
    fn shared(self: Rc<Self>) -> usize {
        Rc::strong_count(&self) + 10
    }
    fn pinned(self: Pin<&mut Self>, add: i64) -> i64 {
        let this = self.get_mut();
        this.w += add;
        this.w
    }
}
impl Shape for Point {
    fn area(&self) -> i64 {
        0
    }
    fn scale(&mut self, _: i64) {}
    fn consume(self: Box<Self>) -> i64 {
        -1
    }
    fn shared(self: Rc<Self>) -> usize {
        Rc::strong_count(&self) + 20
    }
    fn pinned(self: Pin<&mut Self>, add: i64) -> i64 {
        -add
    }
}

fn up(shape: &dyn Shape) -> &dyn Named {
    shape
}
fn up_box(shape: Box<dyn Shape>) -> Box<dyn Named> {
    shape
}
fn generic_named<N: Named + ?Sized>(n: &N) -> String {
    n.shout()
}
fn as_any(values: &[Box<dyn Any>]) -> String {
    let mut out = Vec::new();
    for value in values {
        if let Some(v) = value.downcast_ref::<i32>() {
            out.push(format!("i32:{v}"));
        } else if let Some(v) = value.downcast_ref::<String>() {
            out.push(format!("string:{v}"));
        } else if let Some(v) = value.downcast_ref::<&'static str>() {
            out.push(format!("str:{v}"));
        } else if value.is::<()>() {
            out.push("unit".to_string());
        } else if let Some(v) = value.downcast_ref::<Square>() {
            out.push(format!("{v:?}"));
        } else if let Some(v) = value.downcast_ref::<fn(i32) -> i32>() {
            out.push(format!("fn:{}", v(1)));
        } else {
            out.push("unknown".to_string());
        }
    }
    out.join(",")
}

pub fn run(x: i32) -> String {
    let wide = (x % 1000) as i64;
    let mut out = Vec::new();
    let mut shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Square(wide)),
        Box::new(Rect { w: wide, h: 3, label: "wide".into() }),
        Box::new(Point),
    ];
    for shape in shapes.iter_mut() {
        out.push(shape.describe());
        shape.scale(2);
        out.push(shape.area().to_string());
        out.push(shape.name());
        out.push(shape.shout());
        out.push(up(&**shape).shout());
        out.push(generic_named(&**shape));
        out.push(generic_named(up(&**shape)));
        out.push(shape.many(1, (), -2, "s", 3, true));
        out.push(format!("{shape:?}"));
    }
    let named: Vec<Box<dyn Named>> = shapes.into_iter().map(up_box).collect();
    out.push(named.iter().map(|n| n.name()).collect::<Vec<_>>().join("/"));
    let consumed: Vec<Box<dyn Shape>> = vec![
        Box::new(Square(wide)),
        Box::new(Rect { w: wide, h: 3, label: "wide".into() }),
        Box::new(Point),
    ];
    out.push(consumed.into_iter().map(|s| s.consume().to_string()).collect::<Vec<_>>().join("/"));
    let rcs: Vec<Rc<dyn Shape>> = vec![
        Rc::new(Square(wide)),
        Rc::new(Rect { w: wide, h: 3, label: "wide".into() }),
        Rc::new(Point),
    ];
    for rc in &rcs {
        out.push(rc.clone().shared().to_string());
        out.push(<dyn Shape>::shared(Rc::clone(rc)).to_string());
    }
    let mut sq = Square(wide);
    let mut rect = Rect { w: wide, h: 3, label: "wide".into() };
    let mut pt = Point;
    let (pa, pb, pc) = (Pin::new(&mut sq), Pin::new(&mut rect), Pin::new(&mut pt));
    let pins: Vec<Pin<&mut dyn Shape>> = vec![pa, pb, pc];
    for pin in pins {
        out.push(pin.pinned(5).to_string());
    }
    let mut pinned_box: Pin<Box<dyn Shape>> = Box::pin(Square(1));
    out.push(pinned_box.as_mut().pinned(8).to_string());
    out.push(pinned_box.area().to_string());
    out.push(sq.generic(1.5));
    out.push(rect.generic("t"));
    out.push(Shape::describe(&sq));
    out.push(<Rect as Shape>::describe(&rect));
    out.push(<dyn Shape as Shape>::describe(&pt));
    out.push(<dyn Named>::shout(&rect));
    let anys: Vec<Box<dyn Any>> = vec![
        Box::new(x),
        Box::new(String::from("owned")),
        Box::new("static"),
        Box::new(()),
        Box::new(Square(2)),
        Box::new((|v| v + 1) as fn(i32) -> i32),
        Box::new(1u8),
    ];
    out.push(as_any(&anys));
    let any: Box<dyn Any> = Box::new(wide);
    out.push(match any.downcast::<i32>() {
        Ok(_) => "wrong".to_string(),
        Err(back) => match back.downcast::<i64>() {
            Ok(v) => format!("i64 {v}"),
            Err(_) => "lost".to_string(),
        },
    });
    let as_dbg: &dyn Debug = &rect;
    out.push(format!("{as_dbg:?}"));
    out.join(" ")
}
