use std::borrow::{Borrow, Cow};
use std::cell::RefCell;
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet};
use std::error::Error;
use std::fmt;
use std::hash::{BuildHasher, Hash, Hasher};
use std::rc::Rc;

thread_local! {
    static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}
fn log(text: String) {
    LOG.with_borrow_mut(|l| l.push(text));
}
fn drain() -> String {
    let lines = LOG.take();
    format!("{}:{}", lines.len(), lines.join(","))
}

#[derive(Debug)]
struct Key(i32);
impl PartialEq for Key {
    fn eq(&self, o: &Key) -> bool {
        log(format!("eq{}{}", self.0, o.0));
        self.0 % 10 == o.0 % 10
    }
}
impl Eq for Key {}
impl PartialOrd for Key {
    fn partial_cmp(&self, o: &Key) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Key {
    fn cmp(&self, o: &Key) -> Ordering {
        log(format!("cmp{}{}", self.0, o.0));
        (o.0 % 10).cmp(&(self.0 % 10))
    }
}
impl Hash for Key {
    fn hash<H: Hasher>(&self, h: &mut H) {
        log(format!("hash{}", self.0));
        (self.0 % 10).hash(h);
    }
}
impl Clone for Key {
    fn clone(&self) -> Key {
        log(format!("clone{}", self.0));
        Key(self.0 + 100)
    }
}
impl Default for Key {
    fn default() -> Key {
        log("default".to_string());
        Key(-1)
    }
}
impl Drop for Key {
    fn drop(&mut self) {
        log(format!("drop{}", self.0));
    }
}
#[derive(Default, Clone)]
struct Simple(u64);
impl Hasher for Simple {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = self.0.wrapping_mul(31).wrapping_add(*b as u64);
        }
    }
}
#[derive(Default, Clone)]
struct SimpleBuild;
impl BuildHasher for SimpleBuild {
    type Hasher = Simple;
    fn build_hasher(&self) -> Simple {
        Simple(7)
    }
}
#[derive(PartialEq, Eq, Hash, Debug)]
struct Name(String);
impl Borrow<str> for Name {
    fn borrow(&self) -> &str {
        log("borrow".to_string());
        &self.0
    }
}
#[derive(Debug)]
enum AppError {
    Parse(std::num::ParseIntError),
    Limit { value: i32, max: i32 },
    Wrapped(Box<dyn Error>),
}
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Parse(e) => write!(f, "parse: {e}"),
            AppError::Limit { value, max } => write!(f, "{value} is over {max}"),
            AppError::Wrapped(e) => write!(f, "wrapped: {e}"),
        }
    }
}
impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AppError::Parse(e) => Some(e),
            AppError::Limit { .. } => None,
            AppError::Wrapped(e) => Some(&**e),
        }
    }
}
impl From<std::num::ParseIntError> for AppError {
    fn from(e: std::num::ParseIntError) -> Self {
        AppError::Parse(e)
    }
}
fn parse_limited(text: &str, max: i32) -> Result<i32, AppError> {
    let value: i32 = text.parse()?;
    if value > max {
        return Err(AppError::Limit { value, max });
    }
    Ok(value)
}
fn boxed_error(text: &str) -> Result<i32, Box<dyn Error>> {
    let value = parse_limited(text, 10)?;
    if value == 7 {
        return Err("seven is unlucky".into());
    }
    if value == 8 {
        Err(format!("eight is {value}"))?;
    }
    if value == 9 {
        return Err(Box::new(AppError::Wrapped(Box::new(fmt::Error))));
    }
    Ok(value)
}
fn chain(e: &dyn Error) -> String {
    let mut parts = vec![e.to_string()];
    let mut current = e.source();
    while let Some(inner) = current {
        parts.push(inner.to_string());
        current = inner.source();
    }
    parts.join(" <- ")
}

pub fn run(x: i32) -> String {
    let s = x.rem_euclid(10);
    let mut out = Vec::new();
    {
        let mut map = BTreeMap::new();
        for k in [5, 3, 8, 13, s] {
            map.insert(Key(k), k);
        }
        out.push(format!("{:?}", map.values().collect::<Vec<_>>()));
        out.push(format!("{:?}", map.get(&Key(23))));
        out.push(format!("{:?}", map.range(Key(8)..Key(3)).map(|(k, _)| k.0).collect::<Vec<_>>()));
        out.push(format!("{:?}", map.remove(&Key(15))));
    }
    out.push(drain());
    {
        let mut map: HashMap<Key, i32, SimpleBuild> = HashMap::default();
        for k in [5, 3, 15, s] {
            *map.entry(Key(k)).or_insert(0) += k;
        }
        let mut pairs: Vec<_> = map.iter().map(|(k, v)| (k.0, *v)).collect();
        pairs.sort();
        out.push(format!("{pairs:?} {}", map.contains_key(&Key(25))));
        let set: HashSet<Key, SimpleBuild> = [Key(1), Key(11), Key(2)].into_iter().collect();
        out.push(set.len().to_string());
    }
    out.push(drain());
    {
        let list = vec![Key(1), Key(2)];
        let copy = list.clone();
        let repeated = vec![Key(3); 3];
        let mut resized = vec![Key(4)];
        resized.resize(3, Key(5));
        resized.resize_with(4, Key::default);
        let taken = std::mem::take(&mut resized[0]);
        let extended: Vec<Key> = list.iter().cloned().chain(copy.iter().cloned()).collect();
        out.push(format!("{} {} {} {} {}", copy[1].0, repeated[2].0, resized.len(), taken.0, extended.len()));
        out.push(format!("{} {}", list == copy, list.contains(&Key(12))));
        let mut deduped = vec![Key(1), Key(11), Key(2), Key(22), Key(3)];
        deduped.dedup();
        out.push(format!("{}", deduped.len()));
        let mut sorted = vec![Key(3), Key(1), Key(2)];
        sorted.sort();
        out.push(format!("{:?}", sorted.iter().map(|k| k.0).collect::<Vec<_>>()));
        out.push(format!("{:?} {:?}", sorted.iter().max().map(|k| k.0), sorted.binary_search(&Key(2)).is_ok()));
        let shared = Rc::new(Key(9));
        let mut second = Rc::clone(&shared);
        Rc::make_mut(&mut second).0 += 1;
        out.push(format!("{} {}", shared.0, second.0));
        let cow: Cow<[Key]> = Cow::Borrowed(&list);
        let owned = cow.into_owned();
        out.push(owned.len().to_string());
        let option: Option<Key> = None;
        out.push(option.unwrap_or_default().0.to_string());
        let tuple = (Key(1), Key(2));
        out.push(format!("{} {:?}", tuple == (Key(11), Key(12)), tuple.cmp(&(Key(1), Key(3)))));
    }
    out.push(drain());
    {
        let mut heap = BinaryHeap::new();
        for k in [4, 9, 1, s] {
            heap.push(Reverse(Key(k)));
        }
        let order: Vec<i32> = std::iter::from_fn(|| heap.pop().map(|Reverse(k)| k.0)).collect();
        out.push(format!("{order:?}"));
        let set: BTreeSet<Reverse<i32>> = [3, 1, 2].into_iter().map(|v| Reverse(v)).collect();
        out.push(format!("{:?}", set.iter().map(|r| r.0).collect::<Vec<_>>()));
    }
    out.push(drain());
    {
        let mut names: HashMap<Name, i32, SimpleBuild> = HashMap::default();
        names.insert(Name("alpha".into()), 1);
        names.insert(Name("beta".into()), 2);
        out.push(format!("{:?} {:?}", names.get("alpha"), names.get("gamma")));
        let mut tree: BTreeMap<String, i32> = BTreeMap::new();
        tree.insert("k".to_string(), s);
        out.push(format!("{:?} {:?}", tree.get("k"), tree.contains_key("z")));
    }
    out.push(drain());
    for text in ["5", "50", "x", "7", "8", "9"] {
        match boxed_error(text) {
            Ok(v) => out.push(format!("ok{v}")),
            Err(e) => {
                out.push(chain(&*e));
                out.push(format!("{}", e.downcast_ref::<AppError>().is_some()));
                out.push(format!("{e:?}"));
            }
        }
    }
    let direct = parse_limited("99", 5).unwrap_err();
    out.push(format!("{direct} {direct:?} {}", direct.source().is_none()));
    let as_dyn: &dyn Error = &direct;
    out.push(format!("{}", as_dyn.is::<AppError>()));
    out.join(" ")
}
