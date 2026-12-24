import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from miss38 import Small
BODY = '''use std::collections::HashMap;
use std::hint::black_box;

pub fn NAME(x: i32) -> usize {
    let shown = format!("{x}:{:?}:{:>5}", vec![x, x], "ab");
    let boxed: Vec<Box<dyn Fn(i32) -> i32>> = vec![Box::new(|v| v ^ 1), Box::new(|v| v ^ 2)];
    let applied: Vec<i32> = boxed.iter().map(|f| f(x)).collect();
    let mut words: Vec<String> = "delta alpha charlie bravo".split(' ').map(str::to_owned).collect();
    words.sort_by_key(|word| word.len());
    words.sort();
    let mut counts: HashMap<String, i32> = HashMap::new();
    for word in &words {
        *counts.entry(word.clone()).or_insert(0) ^= 1;
    }
    let failed: Result<i32, Box<dyn std::error::Error>> = "x".parse::<i32>().map_err(Into::into);
    let any: std::rc::Rc<dyn std::any::Any> = std::rc::Rc::new(black_box(5i32));
    let text = failed.map_or_else(|error| error.to_string(), |value| value.to_string());
    let option = words.iter().position(|word| word == "bravo").map(|at| at.min(9));
    shown.len() ^ applied.len() ^ counts.len() ^ text.len() ^ option.unwrap_or(0) ^ usize::from(any.is::<i32>())
}
'''
PAGE_CALL = BODY.replace("pub fn NAME(x: i32) -> usize {", "").replace("use std::collections::HashMap;\nuse std::hint::black_box;\n", "")
s = Small(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4])
off = lambda *names: "".join(f"\n[profile.dev.package.{name}]\noverflow-checks = false\n" for name in names)
libraries = {"a": BODY.replace("NAME", "work"), "b": BODY.replace("NAME", "work")}
calls = ["a::work(black_box(3))", "b::work(black_box(4))", "{ use std::collections::HashMap; let x = black_box(5i32);" + PAGE_CALL.rstrip().rstrip("}") + "}"]
only = sys.argv[5:]
for slot, (label, profile) in enumerate((("uniform", ""), ("a off", off("a")), ("b off", off("b")), ("a and b off", off("a", "b")), ("page off, a on", "\n[profile.dev]\noverflow-checks = false\n\n[profile.dev.package.a]\noverflow-checks = true\n"))):
    if only and label not in only:
        continue
    s.compare(f"ordinary code in the page and two libraries (format!, Box<dyn Fn>, sort, HashMap, dyn Error, Rc<dyn Any>): {label}", s.work / f"o{slot}", libraries, calls, profile, {})
