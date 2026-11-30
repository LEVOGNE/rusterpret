use std::any::Any;
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::fmt::Debug;
use std::rc::{Rc, Weak};

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}
trait Speak {
    fn speak(&self) -> &'static str;
}
impl Speak for Noisy {
    fn speak(&self) -> &'static str {
        self.0
    }
}
struct Quiet(u8);
impl Speak for Quiet {
    fn speak(&self) -> &'static str {
        "quiet"
    }
}
struct Pair(Noisy, Noisy);
impl Speak for Pair {
    fn speak(&self) -> &'static str {
        "pair"
    }
}
struct Tail<T: ?Sized> {
    head: Noisy,
    tail: T,
}
struct Generic<T>(T, Noisy);
enum Choice {
    Empty,
    One(Noisy),
    Two(Noisy, Noisy),
    Boxed(Box<Choice>),
    List(Vec<Choice>),
}
struct Order {
    third: Noisy,
    first: Noisy,
    second: Noisy,
}
struct WithDrop {
    inner: Noisy,
    name: &'static str,
}
impl Drop for WithDrop {
    fn drop(&mut self) {
        println!("with drop {} (inner {})", self.name, self.inner.0);
    }
}
struct Node {
    name: &'static str,
    children: RefCell<Vec<Rc<Node>>>,
    parent: RefCell<Weak<Node>>,
}
impl Drop for Node {
    fn drop(&mut self) {
        println!("drop node {} (parent alive: {})", self.name, self.parent.borrow().upgrade().is_some());
    }
}

pub fn run(x: i32) -> i32 {
    match x {
        0 => {
            let list: Vec<Box<dyn Speak>> = vec![Box::new(Noisy("a")), Box::new(Quiet(1)), Box::new(Pair(Noisy("p0"), Noisy("p1"))), Box::new(Noisy("z"))];
            println!("{}", list.iter().map(|s| s.speak()).collect::<Vec<_>>().join(","));
        }
        1 => {
            let any: Vec<Box<dyn Any>> = vec![Box::new(Noisy("any")), Box::new(5u8), Box::new(()), Box::new(Pair(Noisy("q0"), Noisy("q1")))];
            println!("{}", any.len());
            let mut any = any;
            let last = any.pop();
            println!("popped {}", last.is_some());
            let first = any.remove(0).downcast::<Noisy>();
            println!("downcast {}", first.is_ok());
        }
        2 => {
            let rc: Rc<dyn Speak> = Rc::new(Noisy("rc"));
            let second = Rc::clone(&rc);
            let weak = Rc::downgrade(&rc);
            drop(rc);
            println!("one dropped, weak alive: {}", weak.upgrade().is_some());
            drop(second);
            println!("both dropped, weak alive: {}", weak.upgrade().is_some());
        }
        3 => {
            let sized: Box<Tail<[Noisy; 2]>> = Box::new(Tail { head: Noisy("head"), tail: [Noisy("t0"), Noisy("t1")] });
            let unsized_tail: Box<Tail<[Noisy]>> = sized;
            println!("tail len {}", unsized_tail.tail.len());
        }
        4 => {
            let sized = Box::new(Tail { head: Noisy("head"), tail: Pair(Noisy("p0"), Noisy("p1")) });
            let dynamic: Box<Tail<dyn Speak>> = sized;
            println!("tail says {} after {}", dynamic.tail.speak(), dynamic.head.0);
        }
        5 => {
            let slice: Box<[Noisy]> = vec![Noisy("s0"), Noisy("s1"), Noisy("s2")].into_boxed_slice();
            let rc_slice: Rc<[Noisy]> = Rc::from(vec![Noisy("r0"), Noisy("r1")]);
            println!("{} {}", slice.len(), rc_slice.len());
        }
        6 => {
            let choices = vec![
                Choice::Empty,
                Choice::One(Noisy("one")),
                Choice::Two(Noisy("two a"), Noisy("two b")),
                Choice::Boxed(Box::new(Choice::One(Noisy("boxed")))),
                Choice::List(vec![Choice::One(Noisy("l0")), Choice::Empty, Choice::Two(Noisy("l1"), Noisy("l2"))]),
            ];
            println!("{}", choices.len());
        }
        7 => {
            let order = Order { first: Noisy("first"), second: Noisy("second"), third: Noisy("third") };
            let tuple = (Noisy("t0"), Noisy("t1"));
            let array = [Noisy("a0"), Noisy("a1")];
            let generic = Generic(Noisy("g0"), Noisy("g1"));
            println!("{}", order.first.0.len() + tuple.0.0.len() + array.len() + generic.0.0.len());
        }
        8 => {
            let with = WithDrop { inner: Noisy("inner"), name: "outer" };
            let boxed: Box<dyn Any> = Box::new(WithDrop { inner: Noisy("boxed inner"), name: "boxed outer" });
            println!("{}", with.name.len() + boxed.is::<WithDrop>() as usize);
        }
        9 => {
            let root = Rc::new(Node { name: "root", children: RefCell::new(Vec::new()), parent: RefCell::new(Weak::new()) });
            for name in ["left", "right"] {
                let child = Rc::new(Node { name, children: RefCell::new(Vec::new()), parent: RefCell::new(Rc::downgrade(&root)) });
                root.children.borrow_mut().push(child);
            }
            println!("{} {}", Rc::strong_count(&root), Rc::weak_count(&root));
        }
        10 => {
            let mut slot: Option<Box<dyn Speak>> = Some(Box::new(Noisy("first in slot")));
            slot = Some(Box::new(Pair(Noisy("pair0"), Noisy("pair1"))));
            println!("replaced");
            slot = None;
            println!("cleared {}", slot.is_none());
        }
        11 => unsafe {
            let raw = Box::into_raw(Box::new(Pair(Noisy("raw0"), Noisy("raw1"))));
            println!("raw says {}", (*raw).speak());
            std::ptr::drop_in_place(raw);
            println!("dropped in place");
            std::alloc::dealloc(raw.cast(), std::alloc::Layout::new::<Pair>());
            let dynamic: *mut dyn Speak = Box::into_raw(Box::new(Noisy("dyn raw")) as Box<dyn Speak>);
            drop(Box::from_raw(dynamic));
            let mut array = std::mem::ManuallyDrop::new([Noisy("m0"), Noisy("m1")]);
            std::ptr::drop_in_place(&mut array[..] as *mut [Noisy]);
            let read = std::ptr::read(&Noisy("read twice") as *const Noisy);
            std::mem::forget(read);
        },
        12 => {
            let mut map = BTreeMap::new();
            map.insert(2, Noisy("two"));
            map.insert(1, Noisy("one"));
            map.insert(3, Noisy("three"));
            let replaced = map.insert(2, Noisy("two again"));
            println!("replaced {}", replaced.is_some());
            drop(replaced);
            let mut deque = VecDeque::new();
            deque.push_back(Noisy("back"));
            deque.push_front(Noisy("front"));
            println!("{} {}", map.len(), deque.len());
        }
        13 => {
            let mut list = vec![Noisy("v0"), Noisy("v1"), Noisy("v2"), Noisy("v3"), Noisy("v4")];
            list.truncate(4);
            println!("truncated");
            let removed = list.swap_remove(0);
            println!("swap removed {}", removed.0);
            list.retain(|n| n.0 != "v1");
            println!("retained");
            let drained: Vec<Noisy> = list.drain(..1).collect();
            println!("drained {}", drained.len());
            list.clear();
            println!("cleared");
            list.push(Noisy("pushed"));
            list.insert(0, Noisy("inserted"));
            let _ = list.pop();
            println!("popped");
        }
        14 => {
            let debug: Box<dyn Debug> = Box::new(vec![Some(1), None]);
            let closure: Box<dyn Fn() -> usize> = {
                let a = Noisy("closure a");
                let b = Pair(Noisy("closure b0"), Noisy("closure b1"));
                Box::new(move || a.0.len() + b.speak().len())
            };
            let nested: Box<Box<Box<dyn Speak>>> = Box::new(Box::new(Box::new(Noisy("nested"))));
            let option: Option<Rc<RefCell<Box<dyn Speak>>>> = Some(Rc::new(RefCell::new(Box::new(Noisy("deep")))));
            println!("{debug:?} {} {} {}", closure(), nested.speak(), option.as_ref().map_or("", |o| o.borrow().speak()));
        }
        15 => {
            let shared = Rc::new(Noisy("shared"));
            let holders: Vec<Rc<Noisy>> = (0..3).map(|_| Rc::clone(&shared)).collect();
            drop(shared);
            println!("original handle gone, {} left", Rc::strong_count(&holders[0]));
            let unwrapped = Rc::try_unwrap(holders.into_iter().last().unwrap());
            println!("unwrapped {}", unwrapped.is_ok());
        }
        _ => {}
    }
    println!("end of run");
    x
}
