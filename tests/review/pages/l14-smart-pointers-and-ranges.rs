use std::borrow::{Borrow, Cow};
use std::cell::{Cell, LazyCell, OnceCell, Ref, RefCell, RefMut};
use std::fmt::Write;
use std::ops::{Bound, RangeBounds};
use std::rc::{Rc, Weak};
use std::sync::Arc;

fn show<T: std::fmt::Debug>(out: &mut String, label: &str, value: T) {
    let _ = writeln!(out, "{label}: {value:?}");
}
fn escape(text: &str) -> Cow<'_, str> {
    match text.find(['<', '>', '&']) {
        None => Cow::Borrowed(text),
        Some(first) => {
            let mut out = String::with_capacity(text.len() + 8);
            out.push_str(&text[..first]);
            for c in text[first..].chars() {
                match c {
                    '<' => out.push_str("&lt;"),
                    '>' => out.push_str("&gt;"),
                    '&' => out.push_str("&amp;"),
                    c => out.push(c),
                }
            }
            Cow::Owned(out)
        }
    }
}
fn normalise(mut items: Cow<'_, [i32]>) -> Cow<'_, [i32]> {
    if items.iter().any(|v| *v < 0) {
        items.to_mut().iter_mut().for_each(|v| *v = v.abs());
    }
    if !items.is_sorted() {
        items.to_mut().sort();
    }
    items
}
fn slice_by<R: RangeBounds<usize>>(items: &[i32], range: R) -> (usize, usize, bool) {
    let start = match range.start_bound() {
        Bound::Included(s) => *s,
        Bound::Excluded(s) => s + 1,
        Bound::Unbounded => 0,
    };
    let end = match range.end_bound() {
        Bound::Included(e) => e + 1,
        Bound::Excluded(e) => *e,
        Bound::Unbounded => items.len(),
    };
    (start, end, range.contains(&3))
}
#[derive(Debug)]
struct Node {
    name: String,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
    visits: Cell<u32>,
}
impl Node {
    fn new(name: &str) -> Rc<Node> {
        Rc::new(Node { name: name.to_string(), parent: RefCell::new(Weak::new()), children: RefCell::new(Vec::new()), visits: Cell::new(0) })
    }
    fn add(parent: &Rc<Node>, child: Rc<Node>) {
        *child.parent.borrow_mut() = Rc::downgrade(parent);
        parent.children.borrow_mut().push(child);
    }
    fn path(&self) -> String {
        self.visits.set(self.visits.get() + 1);
        match self.parent.borrow().upgrade() {
            Some(parent) => format!("{}/{}", parent.path(), self.name),
            None => self.name.clone(),
        }
    }
    fn count(&self) -> usize {
        1 + self.children.borrow().iter().map(|c| c.count()).sum::<usize>()
    }
}

pub fn run(x: i32) -> String {
    let mut out = String::new();
    let texts = ["plain text without markup", "a < b && c > d", "<p class=\"x\">Größe & Maß</p>", "", "trailing &"];
    for text in texts {
        let escaped = escape(text);
        show(&mut out, "escape", (matches!(escaped, Cow::Borrowed(_)), escaped.len(), escaped.as_ref(), escaped.clone().into_owned() == *escaped, escaped == text));
    }
    let mut cow: Cow<str> = Cow::Borrowed("borrowed");
    let before = matches!(cow, Cow::Borrowed(_));
    cow.to_mut().push_str(" then owned");
    cow += " and more";
    let from_string: Cow<str> = String::from("owned").into();
    let lossy = String::from_utf8_lossy(b"valid \xf0\x9f\x98\x80 and \xff invalid");
    let lossy_clean = String::from_utf8_lossy(b"all valid");
    show(&mut out, "cow str", (before, &cow, cow.len(), matches!(from_string, Cow::Owned(_)), &lossy, matches!(lossy, Cow::Owned(_)), matches!(lossy_clean, Cow::Borrowed(_)), cow.to_uppercase(), Cow::from("x") < Cow::from("y")));
    let data = [3, -1, 2, x % 7, 5];
    let sorted = [1, 2, 3, 4];
    let a = normalise(Cow::Borrowed(&data));
    let b = normalise(Cow::Borrowed(&sorted));
    let c = normalise(Cow::Owned(vec![9, 8, 7]));
    show(&mut out, "cow slice", (&a, matches!(a, Cow::Owned(_)), &b, matches!(b, Cow::Borrowed(_)), c.into_owned(), a.iter().sum::<i32>(), a.to_vec().len()));
    let borrowed: &str = cow.borrow();
    let owned: String = borrowed.to_owned();
    let list: Vec<i32> = data[..].to_owned();
    show(&mut out, "to_owned", (owned.len(), list.len(), <String as Borrow<str>>::borrow(&owned).len()));

    let root = Node::new("root");
    let branch = Node::new("branch");
    let leaf = Node::new("leaf");
    Node::add(&root, branch.clone());
    Node::add(&branch, leaf.clone());
    Node::add(&root, Node::new("other"));
    show(&mut out, "tree", (leaf.path(), branch.path(), root.count(), Rc::strong_count(&root), Rc::weak_count(&root), Rc::strong_count(&leaf), Rc::weak_count(&branch), root.visits.get(), branch.visits.get()));
    let weak_leaf = Rc::downgrade(&leaf);
    drop(leaf);
    let alive = weak_leaf.upgrade().map(|l| l.name.clone());
    branch.children.borrow_mut().clear();
    show(&mut out, "weak", (alive, weak_leaf.upgrade().is_none(), weak_leaf.strong_count(), weak_leaf.weak_count(), Weak::<Node>::new().upgrade().is_none(), Rc::ptr_eq(&root, &branch.parent.borrow().upgrade().unwrap_or_else(|| branch.clone()))));
    let mut shared = Rc::new(vec![1, 2, 3]);
    let other = Rc::clone(&shared);
    let unique_before = Rc::get_mut(&mut shared).is_some();
    Rc::make_mut(&mut shared).push(x);
    let unique_after = Rc::get_mut(&mut shared).map(|v| { v.push(99); v.len() });
    let unwrapped = Rc::try_unwrap(shared).map_err(|rc| Rc::strong_count(&rc));
    let still_shared = Rc::try_unwrap(Rc::clone(&other)).map_err(|rc| Rc::strong_count(&rc));
    let text: Rc<str> = Rc::from("shared text");
    let numbers: Rc<[i32]> = Rc::from(vec![x, 2, 3]);
    let cyclic = Rc::new_cyclic(|me: &Weak<RefCell<Vec<Weak<()>>>>| RefCell::new(vec![Weak::new(); me.strong_count() + 2]));
    show(&mut out, "rc", (unique_before, unique_after, unwrapped, still_shared, &other, Rc::unwrap_or_clone(other.clone()), Rc::into_inner(Rc::new(5)), text.len(), numbers.iter().sum::<i32>(), &text[..6], RefCell::borrow(&cyclic).len()));
    let arc = Arc::new(String::from("atomic"));
    let arc2 = Arc::clone(&arc);
    let mut arc3 = Arc::clone(&arc);
    Arc::make_mut(&mut arc3).push('!');
    show(&mut out, "arc", (Arc::strong_count(&arc), Arc::ptr_eq(&arc, &arc2), Arc::ptr_eq(&arc, &arc3), arc3.len(), Arc::try_unwrap(arc3.clone()).is_err(), Arc::downgrade(&arc).upgrade().is_some(), { let t: Arc<str> = Arc::from("text"); t.len() }, { let b: Arc<[u8]> = Arc::from(&b"bytes"[..]); b.len() }));

    let cell = RefCell::new(vec![1, 2, 3]);
    let first = Ref::map(cell.borrow(), |v| &v[0]);
    let both = (cell.try_borrow().is_ok(), cell.try_borrow_mut().is_err());
    let copy = Ref::clone(&first);
    drop((first, copy));
    {
        let mut last = RefMut::map(cell.borrow_mut(), |v| v.last_mut().unwrap_or_else(|| unreachable!()));
        *last += x;
    }
    let (head, tail) = Ref::map_split(cell.borrow(), |v| v.split_at(1));
    let split = (head.len(), tail.len());
    drop((head, tail));
    let old = cell.replace(vec![7]);
    let replaced = cell.replace_with(|v| v.iter().map(|n| n * 2).collect());
    cell.swap(&RefCell::new(vec![4, 4]));
    let taken = cell.take();
    cell.borrow_mut().extend([5, 6]);
    show(&mut out, "refcell", (both, split, old, replaced, taken, cell.borrow().len(), cell.clone().into_inner(), cell == RefCell::new(vec![5, 6]), format!("{cell:?}")));
    let counter = Cell::new(5);
    let previous = counter.replace(6);
    counter.set(counter.get() * 2);
    counter.update(|v| v + x);
    let swapped = Cell::new(100);
    counter.swap(&swapped);
    let text_cell = Cell::new(String::from("in a cell"));
    let taken = text_cell.take();
    let once: OnceCell<String> = OnceCell::new();
    let before = once.get().is_none();
    let value = once.get_or_init(|| format!("init {x}")).clone();
    let second = once.set("again".to_string()).is_err();
    let lazy = LazyCell::new(|| (0..10).map(|i| i * x).sum::<i32>());
    show(&mut out, "cell", (previous, counter.get(), swapped.get(), taken, text_cell.into_inner().is_empty(), before, value, second, *lazy, *lazy + 1, once.into_inner()));

    let boxed: Box<[i32]> = vec![5, 3, x, 1].into_boxed_slice();
    let mut copy = boxed.clone();
    copy.sort();
    let by_value: Vec<i32> = boxed.into_iter().map(|v| v * 2).collect();
    let from_slice: Box<[u8]> = Box::from(&b"slice"[..]);
    let from_array: Box<[u8]> = Box::new([1, 2, 3]);
    let collected: Box<[char]> = "chars".chars().rev().collect();
    let text: Box<str> = Box::from("boxed text");
    let from_string: Box<str> = String::from("owned").into_boxed_str();
    let default: Box<str> = Default::default();
    let empty: Box<[u64]> = Box::default();
    let error: Box<dyn std::error::Error> = "a text as an error".into();
    let error2: Box<dyn std::error::Error + Send + Sync> = String::from("a string as an error").into();
    show(&mut out, "boxes", (&copy, by_value, from_slice.len(), from_array.iter().sum::<u8>(), collected.iter().collect::<String>(), text.to_uppercase(), text.len(), String::from(from_string)));
    show(&mut out, "boxes 2", (default.is_empty(), empty.len(), error.to_string(), error2.to_string(), copy.into_vec().len(), text.into_string().into_bytes().into_boxed_slice().len()));

    let items = [10, 20, 30, 40, 50, 60];
    show(&mut out, "ranges", (&items[1..3], &items[..2], &items[4..], &items[..], &items[1..=2], &items[..=1], items.get(2..9), items.get(4..=5), items.get(6..), items.get(7..)));
    show(&mut out, "range bounds", (slice_by(&items, 1..4), slice_by(&items, ..), slice_by(&items, 2..=3), slice_by(&items, ..=5), slice_by(&items, 4..), slice_by(&items, (Bound::Excluded(2), Bound::Unbounded))));
    show(&mut out, "range methods", ((3..7).contains(&x), (0..0).is_empty(), (5..2).is_empty(), (1..=5).contains(&5), (1..=5).rev().collect::<Vec<_>>(), (0..20).step_by(7).collect::<Vec<_>>(), (10..0).len(), (0..=255u8).len(), (-3i8..=3).sum::<i8>(), ('a'..='e').collect::<String>(), ('x'..'z').count()));
    show(&mut out, "range edges", ((250u8..=255).map(u32::from).sum::<u32>(), (i64::MAX - 3..=i64::MAX).count(), (0..usize::MAX).nth(1000), (0..u64::MAX).step_by(1 << 62).collect::<Vec<_>>(), (1..=0).next(), (5..5).last(), (0..10).rev().step_by(4).collect::<Vec<_>>(), (0u128..5).map(|v| v * v).max(), (1..=3).fold(String::new(), |s, v| s + &v.to_string()), (0.0..1.0).contains(&0.5), ("a".."m").contains(&"hello")));
    let text = "héllo wörld";
    show(&mut out, "string ranges", (&text[..1], &text[1..3], text.get(1..2), text.get(..=1), &text[7..], text.char_indices().map(|(i, _)| i).collect::<Vec<_>>(), text[..].len(), &text[text.len()..]));
    let mut v: Vec<i32> = (0..10).collect();
    v.drain(2..=4);
    v.splice(..2, [100]);
    let part = v[1..].to_vec();
    v.truncate(3);
    v.extend_from_within(1..);
    show(&mut out, "vector ranges", (&v, part, v.iter().skip(1).rev().collect::<Vec<_>>(), v.range_sum(1..3)));
    out
}

trait RangeSum {
    fn range_sum(&self, range: std::ops::Range<usize>) -> i32;
}
impl RangeSum for Vec<i32> {
    fn range_sum(&self, range: std::ops::Range<usize>) -> i32 {
        self[range].iter().sum()
    }
}
