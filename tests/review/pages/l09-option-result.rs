use std::fmt::Write;
use std::num::ParseIntError;

fn show<T: std::fmt::Debug>(out: &mut String, label: &str, value: T) {
    let _ = writeln!(out, "{label}: {value:?}");
}
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
struct Item {
    name: String,
    stock: u32,
}
fn find(id: i32) -> Option<Item> {
    (id % 3 != 0).then(|| Item { name: format!("item-{id}"), stock: (id.unsigned_abs() * 7) % 5 })
}
fn parse(text: &str) -> Result<i32, ParseIntError> {
    text.trim().parse()
}
fn checked(text: &str) -> Result<u8, String> {
    let n = parse(text).map_err(|e| format!("{text:?}: {e}"))?;
    u8::try_from(n).map_err(|e| format!("{n}: {e}"))
}

pub fn run(x: i32) -> String {
    let mut out = String::new();
    let some = find(x * 3 + 1);
    let none = find(x * 3);
    let texts = ["42", " -7 ", "300", "abc", "", "+5", "99999999999", "0x10", "1_000", "٣"];
    show(&mut out, "basic", (some.is_some(), none.is_none(), some.as_ref().is_some_and(|i| i.stock > 2), none.as_ref().is_none_or(|i| i.stock > 2)));
    show(&mut out, "map", (some.as_ref().map(|i| i.name.len()), none.as_ref().map(|i| i.stock), some.clone().map_or(0, |i| i.stock), none.clone().map_or_else(|| -1, |i| i.stock as i32)));
    show(&mut out, "and_then", (some.clone().and_then(|i| i.stock.checked_sub(3)), some.as_ref().and(Some(1)), none.as_ref().and(Some(1)), some.as_ref().filter(|i| i.name.ends_with('1'))));
    show(&mut out, "or", (none.clone().or(some.clone()).map(|i| i.name), none.clone().or_else(|| find(x + 1)).is_some(), some.clone().xor(none.clone()).is_some(), some.clone().xor(some.clone())));
    show(&mut out, "unwrap", (none.clone().unwrap_or_default(), none.clone().unwrap_or(Item { name: "fallback".into(), stock: 0 }).name, none.clone().unwrap_or_else(|| Item { name: x.to_string(), stock: 1 }), some.clone().expect("present").stock));
    show(&mut out, "ok_or", (some.clone().ok_or("missing").map(|i| i.stock), none.clone().ok_or("missing"), none.clone().ok_or_else(|| format!("no item {x}"))));
    show(&mut out, "zip", (some.clone().zip(Some(x)), some.clone().zip(none.clone()), Some((1, "a")).unzip(), None::<(u8, u8)>.unzip()));
    show(&mut out, "flatten", (Some(some.clone()).flatten().is_some(), Some(None::<u8>).flatten(), Some(Ok::<i32, String>(1)).transpose(), None::<Result<i32, String>>.transpose(), Some(Err::<i32, String>("e".into())).transpose()));
    show(&mut out, "copied", (Some(&x).copied(), Some(&some).cloned().flatten().map(|i| i.stock), Some(&mut 5).copied(), some.as_deref_like()));
    let mut slot: Option<Item> = None;
    let inserted = slot.get_or_insert_with(|| Item { name: "made".into(), stock: 9 }).stock;
    slot.as_mut().map(|i| i.stock += 1);
    let replaced = slot.replace(Item::default());
    let taken = slot.take();
    let again = slot.insert(Item { name: "again".into(), stock: 2 }).name.clone();
    let taken_if = slot.take_if(|i| i.stock == 2);
    let got = slot.get_or_insert(Item::default()).name.len().min(3);
    show(&mut out, "mutate", (inserted, replaced, taken, again, taken_if, got, slot));
    let text: Option<String> = Some(format!("text{x}"));
    let mut text_mut = text.clone();
    if let Some(inner) = text_mut.as_deref_mut() {
        inner.make_ascii_uppercase();
    }
    show(&mut out, "deref", (text.as_deref(), text.as_deref().map(str::len), text_mut, text.iter().count(), text.clone().into_iter().chain(None).chain(Some("z".to_string())).collect::<Vec<_>>()));
    show(&mut out, "compare", (some > none, some == some.clone(), Some(1) < Some(2), None < Some(i32::MIN), some.as_ref().map(|i| i.stock).max(none.as_ref().map(|i| i.stock)), Some(3).min(None), [Some(2), None, Some(1)].iter().flatten().sum::<i32>(), [Some(2), None, Some(1)].into_iter().max()));
    let mut inspected = Vec::new();
    let _ = some.as_ref().inspect(|i| inspected.push(i.stock));
    let _ = parse("x").inspect_err(|e| inspected.push(e.to_string().len() as u32));
    let _ = parse("12").inspect(|v| inspected.push(*v as u32));
    show(&mut out, "inspect", inspected);
    for text in texts {
        let parsed = parse(text);
        show(&mut out, text, (
            parsed.clone().ok(),
            parsed.clone().err().map(|e| e.to_string()),
            parsed.as_ref().map(|v| v * 2).unwrap_or(-1),
            parsed.clone().map_err(|e| e.kind().clone()),
            parsed.clone().and_then(|v| u8::try_from(v).map_err(|_| parse("").unwrap_err())).is_ok(),
            parsed.clone().or_else(|_| parse("0")),
            parsed.clone().unwrap_or_default(),
            parsed.as_ref().is_ok_and(|v| *v > 0),
            parsed.as_ref().is_err_and(|e| e.to_string().contains("digit")),
            parsed.clone().map_or(0, |v| v + 1),
            parsed.iter().count(),
            checked(text),
        ));
    }
    let collected: Result<Vec<i32>, ParseIntError> = texts[..3].iter().map(|t| parse(t)).collect();
    let failed: Result<Vec<i32>, ParseIntError> = texts.iter().map(|t| parse(t)).collect();
    let options: Option<Vec<u32>> = (1..5).map(|i| find(i * 3 + 1).map(|item| item.stock)).collect();
    let missing: Option<Vec<u32>> = (1..5).map(|i| find(i).map(|item| item.stock)).collect();
    let total: Result<i32, ParseIntError> = texts[..2].iter().map(|t| parse(t)).sum();
    let product: Option<u32> = [Some(2), Some(3), Some(x.unsigned_abs() % 7)].into_iter().product();
    let (good, bad): (Vec<_>, Vec<_>) = texts.iter().map(|t| checked(t)).partition(Result::is_ok);
    let first_error = texts.iter().map(|t| parse(t)).find_map(Result::err).map(|e| e.to_string());
    let lengths: Vec<usize> = texts.iter().filter_map(|t| parse(t).ok()).map(|v| v.to_string().len()).collect();
    show(&mut out, "collect", (collected, failed.map_err(|e| e.to_string()), options, missing, total, product));
    show(&mut out, "partition", (good.len(), bad.len(), good.into_iter().flatten().map(u32::from).sum::<u32>(), bad.into_iter().filter_map(Result::err).map(|e| e.len()).max(), first_error, lengths));
    let nested: Result<Option<i32>, String> = Ok(Some(x));
    let result: Result<i32, String> = if x % 2 == 0 { Ok(x) } else { Err(format!("odd {x}")) };
    show(&mut out, "result", (nested.clone().transpose(), result.clone().ok(), result.as_ref().err(), result.as_ref().map(|v| v + 1), result.as_ref().map_err(|e| e.len()), result.clone().unwrap_or_else(|e| e.len() as i32), result.as_ref().err().map(String::as_str), result.clone().and(Ok::<u8, String>(1)), result.clone().or(Err::<i32, u8>(2)), result.iter().next().copied(), result.clone().into_iter().count(), result.as_ref().copied().unwrap_or(0)));
    let chain = (|| -> Result<u32, Box<dyn std::error::Error>> {
        let a = parse(texts[x.rem_euclid(10) as usize])?;
        let b: u8 = a.try_into()?;
        let c = char::from_digit(b as u32 % 40, 36).ok_or("not a digit")?;
        let d = c.to_string().parse::<f64>()?;
        Ok(d as u32)
    })();
    show(&mut out, "question marks", chain.map_err(|e| e.to_string()));
    out
}

trait DerefLike {
    fn as_deref_like(&self) -> Option<usize>;
}
impl DerefLike for Option<Item> {
    fn as_deref_like(&self) -> Option<usize> {
        self.as_ref().map(|i| i.name.as_str()).map(str::len)
    }
}
