use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fmt::Debug;
use std::hash::Hash;

struct Lru<K, V> {
    capacity: usize,
    order: VecDeque<K>,
    values: HashMap<K, V>,
    hits: u64,
    misses: u64,
    evicted: Vec<K>,
}
impl<K: Hash + Eq + Clone + Debug, V> Lru<K, V> {
    fn new(capacity: usize) -> Self {
        Lru { capacity, order: VecDeque::with_capacity(capacity), values: HashMap::with_capacity(capacity), hits: 0, misses: 0, evicted: Vec::new() }
    }
    fn touch(&mut self, key: &K) {
        if let Some(at) = self.order.iter().position(|k| k == key) {
            self.order.remove(at);
        }
        self.order.push_back(key.clone());
    }
    fn get(&mut self, key: &K) -> Option<&V> {
        if self.values.contains_key(key) {
            self.hits += 1;
            self.touch(key);
            self.values.get(key)
        } else {
            self.misses += 1;
            None
        }
    }
    fn put(&mut self, key: K, value: V) -> Option<V> {
        let old = self.values.insert(key.clone(), value);
        self.touch(&key);
        while self.order.len() > self.capacity {
            if let Some(oldest) = self.order.pop_front() {
                self.values.remove(&oldest);
                self.evicted.push(oldest);
            }
        }
        old
    }
    fn get_or_insert_with(&mut self, key: K, make: impl FnOnce(&K) -> V) -> &V {
        if !self.values.contains_key(&key) {
            self.misses += 1;
            let value = make(&key);
            self.put(key.clone(), value);
        } else {
            self.hits += 1;
            self.touch(&key);
        }
        &self.values[&key]
    }
}
struct Memo<A, R> {
    function: std::rc::Rc<dyn Fn(&mut Memo<A, R>, A) -> R>,
    known: BTreeMap<A, R>,
    calls: u64,
}
impl<A: Ord + Clone, R: Clone> Memo<A, R> {
    fn call(&mut self, argument: A) -> R {
        if let Some(result) = self.known.get(&argument) {
            return result.clone();
        }
        self.calls += 1;
        let function = std::rc::Rc::clone(&self.function);
        let result = function(self, argument.clone());
        self.known.insert(argument, result.clone());
        result
    }
}
struct Bucket {
    capacity: u32,
    tokens: u32,
    refill_every_ms: u64,
    last_refill: u64,
}
impl Bucket {
    fn allow(&mut self, now_ms: u64, cost: u32) -> Result<u32, u64> {
        let periods = (now_ms.saturating_sub(self.last_refill)) / self.refill_every_ms;
        if periods > 0 {
            self.tokens = self.capacity.min(self.tokens.saturating_add(periods.min(u32::MAX as u64) as u32));
            self.last_refill += periods * self.refill_every_ms;
        }
        if self.tokens >= cost {
            self.tokens -= cost;
            Ok(self.tokens)
        } else {
            Err(self.last_refill + (cost - self.tokens) as u64 * self.refill_every_ms - now_ms)
        }
    }
}
struct Window {
    span_ms: u64,
    limit: usize,
    hits: HashMap<String, VecDeque<u64>>,
}
impl Window {
    fn hit(&mut self, client: &str, now_ms: u64) -> (bool, usize) {
        let times = self.hits.entry(client.to_string()).or_default();
        while times.front().is_some_and(|t| t + self.span_ms <= now_ms) {
            times.pop_front();
        }
        let allowed = times.len() < self.limit;
        if allowed {
            times.push_back(now_ms);
        }
        (allowed, times.len())
    }
}

pub fn run(x: i32) -> String {
    let mut out = Vec::new();
    let mut cache: Lru<String, usize> = Lru::new(3 + x.rem_euclid(4) as usize);
    let pages = ["/", "/blog", "/", "/shop", "/about", "/", "/blog/größe", "/shop", "/contact", "/", "/blog", "/imprint", "/shop", "/"];
    let mut rendered = Vec::new();
    for (i, page) in pages.iter().cycle().take(40).enumerate() {
        let key = if i % 9 == 8 { format!("{page}?page={i}") } else { page.to_string() };
        let length = *cache.get_or_insert_with(key, |k| {
            rendered.push(k.clone());
            k.len() * 100 + i
        });
        if i % 13 == 0 {
            cache.put("/pinned".to_string(), length);
        }
    }
    let looked_up: Vec<Option<usize>> = ["/", "/missing", "/shop"].iter().map(|k| cache.get(&k.to_string()).copied()).collect();
    let mut kept: Vec<&String> = cache.values.keys().collect();
    kept.sort();
    out.push(format!("lru: hits {} misses {} rendered {} evicted {} kept {kept:?} order {:?} lookups {looked_up:?}", cache.hits, cache.misses, rendered.len(), cache.evicted.len(), cache.order));
    let mut fibonacci: Memo<u32, u128> = Memo { function: std::rc::Rc::new(|memo, n| if n < 2 { n as u128 } else { memo.call(n - 1) + memo.call(n - 2) }), known: BTreeMap::new(), calls: 0 };
    out.push(format!("fib: {} {} {} after {} calls", fibonacci.call(30), fibonacci.call(150 + x.rem_euclid(30) as u32), fibonacci.call(10), fibonacci.calls));
    let mut paths: Memo<(u32, u32), u64> = Memo { function: std::rc::Rc::new(|memo, (r, c)| if r == 0 || c == 0 { 1 } else { memo.call((r - 1, c)) + memo.call((r, c - 1)) }), known: BTreeMap::new(), calls: 0 };
    out.push(format!("paths: {} {} after {} calls, {} known", paths.call((16, 16)), paths.call((10, 3 + x.rem_euclid(12) as u32)), paths.calls, paths.known.len()));
    let mut collatz: Memo<u64, u32> = Memo { function: std::rc::Rc::new(|memo, n| if n == 1 { 0 } else { 1 + memo.call(if n % 2 == 0 { n / 2 } else { 3 * n + 1 }) }), known: BTreeMap::new(), calls: 0 };
    let longest = (1..300u64).map(|n| (collatz.call(n), n)).max();
    out.push(format!("collatz: {longest:?} with {} entries", collatz.known.len()));
    let mut bucket = Bucket { capacity: 5, tokens: 5, refill_every_ms: 200, last_refill: 0 };
    let mut clock = 0u64;
    let decisions: Vec<String> = (0..30u64).map(|i| {
        clock += (i * 37 + x.unsigned_abs() as u64) % 150;
        match bucket.allow(clock, 1 + (i % 4 == 0) as u32) {
            Ok(left) => format!("{clock}:ok({left})"),
            Err(wait) => format!("{clock}:wait {wait}"),
        }
    }).collect();
    out.push(decisions.join(" "));
    let mut window = Window { span_ms: 1000, limit: 3, hits: HashMap::new() };
    let mut verdicts = Vec::new();
    for i in 0..36u64 {
        let client = ["10.0.0.1", "10.0.0.2", "::1"][(i % 3) as usize];
        let (allowed, count) = window.hit(client, i * 137 + (i % 5) * 400);
        verdicts.push(format!("{}{}{count}", &client[client.len() - 1..], if allowed { '+' } else { '-' }));
    }
    let mut clients: Vec<(&String, usize)> = window.hits.iter().map(|(k, v)| (k, v.len())).collect();
    clients.sort();
    out.push(format!("{} {clients:?}", verdicts.join(" ")));
    out.join("\n")
}
