use std::any::Any;
use std::fmt::Debug;
use std::rc::Rc;
use std::sync::Arc;

trait Base {
    fn base(&self) -> String;
    fn base_set(&mut self, v: i32) -> i32;
}
trait Left: Base {
    fn left(&self) -> String;
    fn left_more(&self, n: u8) -> String {
        format!("L{n}{}", self.left())
    }
}
trait Right: Base {
    fn right(&self) -> String;
    fn right_set(&mut self, v: i32) -> i32;
    fn right_box(self: Box<Self>) -> String;
    fn right_rc(self: Rc<Self>) -> String;
}
trait Conv<T> {
    fn conv(&self) -> T;
    fn conv_with(&self, other: T) -> (T, T);
}
trait Both: Left + Right + Conv<i32> + Conv<String> + Any {
    fn both(&self) -> String;
}
trait Top: Debug + Both + Send + Sync {
    fn top(&self) -> String;
    fn consume(self: Box<Self>) -> String;
}

#[derive(Debug)]
struct One {
    v: i32,
}
#[derive(Debug)]
struct Two {
    name: String,
    v: i32,
    pad: [u64; 3],
}

macro_rules! implement {
    ($t:ident, $tag:literal) => {
        impl Base for $t {
            fn base(&self) -> String {
                format!("{}base{}", $tag, self.v)
            }
            fn base_set(&mut self, v: i32) -> i32 {
                self.v += v;
                self.v
            }
        }
        impl Left for $t {
            fn left(&self) -> String {
                format!("{}left{}", $tag, self.v)
            }
        }
        impl Right for $t {
            fn right(&self) -> String {
                format!("{}right{}", $tag, self.v)
            }
            fn right_set(&mut self, v: i32) -> i32 {
                self.v *= v;
                self.v
            }
            fn right_box(self: Box<Self>) -> String {
                format!("{}rbox{}", $tag, self.v)
            }
            fn right_rc(self: Rc<Self>) -> String {
                format!("{}rrc{}", $tag, self.v)
            }
        }
        impl Conv<i32> for $t {
            fn conv(&self) -> i32 {
                self.v + 1
            }
            fn conv_with(&self, other: i32) -> (i32, i32) {
                (self.v, other)
            }
        }
        impl Conv<String> for $t {
            fn conv(&self) -> String {
                format!("{}conv{}", $tag, self.v)
            }
            fn conv_with(&self, other: String) -> (String, String) {
                (format!("{}", $tag), other)
            }
        }
        impl Both for $t {
            fn both(&self) -> String {
                format!("{}both{}", $tag, self.v)
            }
        }
        impl Top for $t {
            fn top(&self) -> String {
                format!("{}top{}", $tag, self.v)
            }
            fn consume(self: Box<Self>) -> String {
                format!("{}gone{}", $tag, self.v)
            }
        }
    };
}
implement!(One, "1");
implement!(Two, "2");

fn make(which: usize, v: i32) -> Box<dyn Top> {
    if which == 0 {
        Box::new(One { v })
    } else {
        Box::new(Two { name: "two".into(), v, pad: [7; 3] })
    }
}

fn by_ref(out: &mut Vec<String>, top: &dyn Top) {
    let both: &dyn Both = top;
    let left: &dyn Left = top;
    let right: &dyn Right = top;
    let base: &dyn Base = top;
    let base_l: &dyn Base = left;
    let base_r: &dyn Base = right;
    let base_b: &dyn Base = both;
    let left_b: &dyn Left = both;
    let right_b: &dyn Right = both;
    let ci: &dyn Conv<i32> = top;
    let cs: &dyn Conv<String> = top;
    let ci_b: &dyn Conv<i32> = both;
    let cs_b: &dyn Conv<String> = both;
    let any: &dyn Any = top;
    let any_b: &dyn Any = both;
    let dbg: &dyn Debug = top;
    out.push(top.top());
    out.push(both.both());
    out.push(left.left());
    out.push(left.left_more(3));
    out.push(right.right());
    out.push(base.base());
    out.push(base_l.base());
    out.push(base_r.base());
    out.push(base_b.base());
    out.push(left_b.left_more(4));
    out.push(right_b.right());
    out.push(ci.conv().to_string());
    out.push(cs.conv());
    out.push(format!("{:?}", ci_b.conv_with(5)));
    out.push(format!("{:?}", cs_b.conv_with("o".into())));
    out.push(format!("{dbg:?}"));
    out.push(format!("{}{}", any.is::<One>(), any.is::<Two>()));
    out.push(match (any_b.downcast_ref::<One>(), any_b.downcast_ref::<Two>()) {
        (Some(one), None) => format!("one{}", one.v),
        (None, Some(two)) => format!("two{}{}", two.name, two.pad[2]),
        _ => "neither".to_string(),
    });
    out.push(format!(
        "{}{}{}{}",
        std::mem::size_of_val(top),
        std::mem::size_of_val(right),
        std::mem::size_of_val(any),
        std::mem::align_of_val(cs)
    ));
}

fn by_mut(out: &mut Vec<String>, top: &mut dyn Top) {
    {
        let right: &mut dyn Right = top;
        out.push(right.right_set(3).to_string());
        let base: &mut dyn Base = right;
        out.push(base.base_set(1).to_string());
    }
    {
        let both: &mut dyn Both = top;
        let left: &mut dyn Left = both;
        let base: &mut dyn Base = left;
        out.push(base.base_set(2).to_string());
    }
    {
        let any: &mut dyn Any = top;
        if let Some(one) = any.downcast_mut::<One>() {
            one.v += 1000;
        }
        if let Some(two) = any.downcast_mut::<Two>() {
            two.v += 2000;
        }
    }
    out.push(top.top());
}

pub fn run(x: i32) -> String {
    let v = x % 100;
    let mut out = Vec::new();
    for which in 0..2 {
        let mut top = make(which, v);
        by_ref(&mut out, &*top);
        by_mut(&mut out, &mut *top);
        let right: Box<dyn Right> = make(which, v);
        out.push(right.right_box());
        let both: Box<dyn Both> = make(which, v);
        let right: Box<dyn Right> = both;
        let base: Box<dyn Base> = right;
        out.push(base.base());
        let cs: Box<dyn Conv<String>> = make(which, v);
        out.push(cs.conv());
        let any: Box<dyn Any> = make(which, v);
        out.push(match any.downcast::<Two>() {
            Ok(two) => format!("boxtwo{}", two.v),
            Err(other) => match other.downcast::<One>() {
                Ok(one) => format!("boxone{}", one.v),
                Err(_) => "boxnone".to_string(),
            },
        });
        out.push(make(which, v).consume());
        let rc: Rc<dyn Top> = Rc::from(make(which, v));
        let rc_right: Rc<dyn Right> = rc.clone();
        let rc_left: Rc<dyn Left> = rc.clone();
        let rc_ci: Rc<dyn Conv<i32>> = rc.clone();
        let rc_any: Rc<dyn Any> = rc.clone();
        let rc_base: Rc<dyn Base> = rc_right.clone();
        out.push(rc_right.right());
        out.push(rc_left.left());
        out.push(rc_ci.conv().to_string());
        out.push(rc_base.base());
        out.push(Rc::strong_count(&rc).to_string());
        out.push(rc_any.downcast::<One>().map(|o| o.v).unwrap_or(-5).to_string());
        drop(rc_left);
        drop(rc_ci);
        drop(rc_base);
        drop(rc);
        out.push(rc_right.right_rc());
        let arc: Arc<dyn Top> = Arc::from(make(which, v));
        let arc_right: Arc<dyn Right + Send + Sync> = arc.clone();
        let arc_cs: Arc<dyn Conv<String>> = arc.clone();
        let arc_any: Arc<dyn Any + Send + Sync> = arc.clone();
        out.push(arc_right.right());
        out.push(arc_cs.conv());
        out.push(arc_any.downcast::<Two>().map(|t| t.v).unwrap_or(-6).to_string());
        let raw: *const dyn Top = &*arc;
        let raw_right: *const dyn Right = raw;
        let raw_base: *const dyn Base = raw_right;
        let raw_cs = raw as *const dyn Conv<String>;
        let raw_any = raw as *const dyn Any;
        unsafe {
            out.push((*raw_right).right());
            out.push((*raw_base).base());
            out.push((*raw_cs).conv());
            out.push((*raw_any).is::<Two>().to_string());
        }
        let mut owned = make(which, v);
        let raw_mut: *mut dyn Top = &mut *owned;
        let raw_mut_right: *mut dyn Right = raw_mut;
        let raw_mut_base = raw_mut_right as *mut dyn Base;
        unsafe {
            out.push((*raw_mut_right).right_set(2).to_string());
            out.push((*raw_mut_base).base_set(7).to_string());
        }
        out.push(owned.top());
    }
    out.join(" ")
}
