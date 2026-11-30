use std::any::Any;
use std::fmt::{self, Debug, Display};
use std::rc::Rc;

trait Node: Debug {
    fn eval(&self) -> i64;
    fn name(&self) -> String {
        format!("node{}", self.eval())
    }
    fn clone_box(&self) -> Box<dyn Node>;
    fn as_any(&self) -> &dyn Any;
    fn into_any(self: Box<Self>) -> Box<dyn Any>;
    fn visit(&self, visitor: &mut dyn FnMut(&dyn Node));
    fn combine(&self, other: &dyn Node) -> Box<dyn Node>;
}
#[derive(Debug, Clone)]
struct Leaf(i64);
#[derive(Debug, Clone, Copy)]
struct Zero;
#[derive(Debug)]
struct Sum(Vec<Box<dyn Node>>);

impl Node for Leaf {
    fn eval(&self) -> i64 {
        self.0
    }
    fn clone_box(&self) -> Box<dyn Node> {
        Box::new(self.clone())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
    fn visit(&self, visitor: &mut dyn FnMut(&dyn Node)) {
        visitor(self);
    }
    fn combine(&self, other: &dyn Node) -> Box<dyn Node> {
        Box::new(Leaf(self.0 * 10 + other.eval()))
    }
}
impl Node for Zero {
    fn eval(&self) -> i64 {
        0
    }
    fn name(&self) -> String {
        "zero".to_string()
    }
    fn clone_box(&self) -> Box<dyn Node> {
        Box::new(*self)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
    fn visit(&self, visitor: &mut dyn FnMut(&dyn Node)) {
        visitor(self);
    }
    fn combine(&self, other: &dyn Node) -> Box<dyn Node> {
        other.clone_box()
    }
}
impl Node for Sum {
    fn eval(&self) -> i64 {
        self.0.iter().map(|n| n.eval()).sum()
    }
    fn clone_box(&self) -> Box<dyn Node> {
        Box::new(Sum(self.0.iter().map(|n| n.clone_box()).collect()))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
    fn visit(&self, visitor: &mut dyn FnMut(&dyn Node)) {
        visitor(self);
        for child in &self.0 {
            child.visit(visitor);
        }
    }
    fn combine(&self, other: &dyn Node) -> Box<dyn Node> {
        let mut parts: Vec<Box<dyn Node>> = self.0.iter().map(|n| n.clone_box()).collect();
        parts.push(other.clone_box());
        Box::new(Sum(parts))
    }
}
impl<T: Node + ?Sized> Node for Box<T> {
    fn eval(&self) -> i64 {
        (**self).eval() + 1000
    }
    fn clone_box(&self) -> Box<dyn Node> {
        (**self).clone_box()
    }
    fn as_any(&self) -> &dyn Any {
        (**self).as_any()
    }
    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        (*self).into_any()
    }
    fn visit(&self, visitor: &mut dyn FnMut(&dyn Node)) {
        (**self).visit(visitor);
    }
    fn combine(&self, other: &dyn Node) -> Box<dyn Node> {
        (**self).combine(other)
    }
}
impl Node for i64 {
    fn eval(&self) -> i64 {
        *self
    }
    fn clone_box(&self) -> Box<dyn Node> {
        Box::new(*self)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
    fn visit(&self, visitor: &mut dyn FnMut(&dyn Node)) {
        visitor(self);
    }
    fn combine(&self, other: &dyn Node) -> Box<dyn Node> {
        Box::new(*self - other.eval())
    }
}
impl Node for fn() -> i64 {
    fn eval(&self) -> i64 {
        self()
    }
    fn clone_box(&self) -> Box<dyn Node> {
        Box::new(*self)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
    fn visit(&self, visitor: &mut dyn FnMut(&dyn Node)) {
        visitor(self);
    }
    fn combine(&self, other: &dyn Node) -> Box<dyn Node> {
        other.clone_box()
    }
}
impl<const N: usize> Node for [i64; N] {
    fn eval(&self) -> i64 {
        self.iter().sum::<i64>() * N as i64
    }
    fn clone_box(&self) -> Box<dyn Node> {
        Box::new(*self)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
    fn visit(&self, visitor: &mut dyn FnMut(&dyn Node)) {
        visitor(self);
    }
    fn combine(&self, other: &dyn Node) -> Box<dyn Node> {
        Box::new(self.map(|v| v + other.eval()))
    }
}
impl dyn Node {
    fn doubled(&self) -> i64 {
        self.eval() * 2
    }
    fn is<T: Any>(&self) -> bool {
        self.as_any().is::<T>()
    }
}
impl PartialEq for dyn Node {
    fn eq(&self, other: &dyn Node) -> bool {
        self.eval() == other.eval()
    }
}
impl Display for dyn Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{}={}>", self.name(), self.eval())
    }
}
trait Extra {
    fn extra(&self) -> String;
}
impl<T: Node + ?Sized> Extra for T {
    fn extra(&self) -> String {
        format!("extra:{}", self.eval())
    }
}
fn total(nodes: &[&dyn Node]) -> i64 {
    nodes.iter().map(|n| n.eval()).sum()
}
fn seven() -> i64 {
    7
}

pub fn run(x: i32) -> String {
    let s = (x % 100) as i64;
    let mut out = Vec::new();
    let leaf = Leaf(s);
    let sum = Sum(vec![Box::new(Leaf(1)), Box::new(Zero), Box::new(Sum(vec![Box::new(Leaf(s)), Box::new(5i64)]))]);
    let pointer: fn() -> i64 = seven;
    let array = [s, 2, 3];
    let boxed_dyn: Box<dyn Node> = Box::new(Leaf(9));
    let double_boxed: Box<dyn Node> = Box::new(Box::new(Leaf(4)) as Box<dyn Node>);
    out.push(format!("{} {} {}", (&pointer as &dyn Node).name(), (&pointer as &dyn Node).combine(&leaf), pointer.clone_box().eval()));
    let nodes: Vec<&dyn Node> = vec![&leaf, &Zero, &sum, &s, &array, &boxed_dyn, &double_boxed, &[] as &[i64; 0]];
    out.push(total(&nodes).to_string());
    for node in &nodes {
        out.push(format!("{}:{}:{}:{}", node.name(), node.doubled(), node, node.extra()));
        out.push(format!("{:?}", node.clone_box()));
        out.push(format!("{}{}{}", node.is::<Leaf>(), node.is::<Sum>(), node.is::<i64>()));
        let mut seen = Vec::new();
        node.visit(&mut |n| seen.push(n.eval()));
        out.push(format!("{seen:?}"));
        out.push(format!("{}", node.combine(&leaf)));
        out.push(format!("{}", leaf.combine(*node)));
        out.push(format!("{}", **node == *boxed_dyn));
    }
    let any = sum.clone_box().into_any();
    out.push(match any.downcast::<Sum>() {
        Ok(sum) => format!("sum of {}", sum.0.len()),
        Err(_) => "not a sum".to_string(),
    });
    let any = double_boxed.into_any();
    out.push(format!("{}", any.is::<Leaf>()));
    let shared: Rc<dyn Node> = Rc::new(Sum(vec![Box::new(array), Box::new(Zero)]));
    let again = Rc::clone(&shared);
    out.push(format!("{} {} {}", shared, again.extra(), Rc::strong_count(&shared)));
    let callbacks: Vec<(&str, Box<dyn Fn(&dyn Node) -> String>)> = vec![
        ("name", Box::new(|n| n.name())),
        ("eval", Box::new(|n| n.eval().to_string())),
        ("debug", Box::new(|n| format!("{n:?}"))),
        ("combined", Box::new(move |n| n.combine(&Leaf(s)).name())),
    ];
    for (label, callback) in &callbacks {
        out.push(format!("{label}={}", callback(&*shared)));
    }
    out.join(" ")
}
