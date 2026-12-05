use std::env;
use std::fs;
use std::path::Path;

struct Item {
    attributes: Vec<String>,
    header: String,
    body: Vec<String>,
}

impl Item {
    const MEMBERS: [&'static str; 6] = [
        "fn ",
        "const ",
        "pub fn ",
        "pub const ",
        "type ",
        "async fn ",
    ];

    fn split(lines: &[String], indent: usize, starts: &[&str]) -> Vec<Item> {
        let prefix = " ".repeat(indent);
        let mut items = Vec::new();
        let mut current: Option<Item> = None;
        let mut pending = Vec::new();
        for line in lines {
            let level = line
                .strip_prefix(&prefix)
                .filter(|rest| !rest.is_empty() && !rest.starts_with(' '));
            let attribute = level.is_some_and(|rest| rest.starts_with('#'));
            let closer = level.is_some_and(|rest| rest.starts_with(['}', ')', ']']));
            let begins = level.is_some_and(|rest| {
                !attribute
                    && !closer
                    && (starts.is_empty() || starts.iter().any(|start| rest.starts_with(start)))
            });
            if attribute || begins {
                items.extend(current.take());
            }
            if attribute {
                pending.push(line.clone());
            } else if begins {
                current = Some(Item {
                    attributes: std::mem::take(&mut pending),
                    header: line.clone(),
                    body: Vec::new(),
                });
            } else if let Some(item) = current.as_mut() {
                item.body.push(line.clone());
            }
        }
        items.extend(current);
        for item in &mut items {
            while item.body.last().is_some_and(|line| line.trim().is_empty()) {
                item.body.pop();
            }
        }
        items
    }

    fn named(&self, name: &str) -> bool {
        self.header.trim_start().starts_with(name)
    }

    fn text(&self) -> String {
        let lines = self
            .attributes
            .iter()
            .chain([&self.header])
            .chain(&self.body);
        lines.fold(String::new(), |text, line| text + line + "\n")
    }

    fn without(&self, dropped: impl Fn(&Item) -> bool) -> (Item, usize) {
        let (closing, inner) = self
            .body
            .split_last()
            .unwrap_or_else(|| panic!("`{}` has no body", self.header));
        let members = Self::split(inner, 4, &Self::MEMBERS);
        let before = members.len();
        let kept: Vec<Item> = members
            .into_iter()
            .filter(|member| !dropped(member))
            .collect();
        let removed = before - kept.len();
        let mut body = Vec::new();
        for member in &kept {
            body.extend(member.attributes.iter().cloned());
            body.push(member.header.clone());
            body.extend(member.body.iter().cloned());
            body.push(String::new());
        }
        body.pop();
        body.push(closing.clone());
        let item = Item {
            attributes: self.attributes.clone(),
            header: self.header.clone(),
            body,
        };
        (item, removed)
    }
}

struct Extract {
    items: Vec<Item>,
}

impl Extract {
    const SOURCE: &'static str = "../../src/main.rs";
    const SETTING: &'static str = "RUSTERPRET_BROWSER_ADDRESSES";
    const CUT: &'static str = "cut";
    const FIRST: &'static str = "struct Packet(Vec<u8>);";
    const LAST: &'static str = "impl<'p> Machine<'p> {";
    const ALSO: [&'static str; 13] = [
        "struct Seen {",
        "wire!(struct Seen {",
        "enum Trouble {",
        "wire!(enum Trouble {",
        "impl Trouble {",
        "enum Outcome {",
        "wire!(enum Outcome {",
        "struct Job {",
        "wire!(struct Job {",
        "impl Job {",
        "struct Verdict {",
        "wire!(struct Verdict {",
        "impl<T: Wire> Wire for Option<T> {",
    ];
    const DROPPED: [&'static str; 10] = [
        "struct Found {",
        "impl Fault {",
        "struct Opened {",
        "struct Listing {",
        "struct Reach {",
        "impl Reach {",
        "enum Way {",
        "struct Walk<'f> {",
        "impl<'f> Walk<'f> {",
        "struct Files {",
    ];
    const CONSTANTS: [&'static str; 1] = ["impl Files {"];
    const MEMBERS: [(&'static str, &'static str, usize); 7] = [
        ("impl Platform {", "fn created(", 2),
        ("impl Platform {", "fn current(", 1),
        ("impl<'p> Machine<'p> {", "fn born(", 1),
        ("impl<'p> Machine<'p> {", "fn described_apple(", 1),
        ("impl<'p> Machine<'p> {", "fn described(", 1),
        ("impl Trouble {", "fn status(", 1),
        ("impl Trouble {", "fn response(", 1),
    ];
    const REPLACED: [(&'static str, &'static str, usize); 3] = [
        ("        let () = Fault::LAID_OUT;\n", "", 1),
        ("std::process::id()", "Guest::process()", 3),
        (
            "let full = io::Error::from_raw_os_error(code).to_string();",
            "let full = Guest::error_text(code)?;",
            1,
        ),
    ];
    const NARROW: [(&'static str, &'static str, usize); 11] = [
        (
            "address.wrapping_sub(Self::BASE) as usize",
            "Guest::place(address)",
            1,
        ),
        (
            "Fault::Access((index as u64).wrapping_add(Self::BASE))",
            "Fault::Access(Guest::address(index))",
            2,
        ),
        (
            "(word(self, 0)? as usize).checked_mul(word(self, 1)? as usize)",
            "Guest::product(word(self, 0)?, word(self, 1)?)",
            1,
        ),
        (")? as usize", ")?.fit()", 21),
        (
            "self.bytes(Self::place(address), size as usize)?",
            "self.bytes(Self::place(address), size.fit())?",
            1,
        ),
        (
            "self.release(address, length as usize, align as usize);",
            "self.release(address, length.fit(), align.fit());",
            1,
        ),
        (
            "(count as usize).saturating_mul(size as usize)",
            "count.fit().saturating_mul(size as usize)",
            2,
        ),
        (
            "offset + 16 <= size as usize",
            "offset + 16 <= size.fit()",
            1,
        ),
        (
            "if top + frame > self.heap.start {",
            "if top.saturating_add(frame) > self.heap.start {",
            1,
        ),
        (
            "Self::place(address).wrapping_add(offset)",
            "Self::place(address).saturating_add(offset)",
            1,
        ),
        (
            "self.word(place + 8)? as i64",
            "self.word(place.saturating_add(8))? as i64",
            1,
        ),
    ];

    fn read(path: &Path) -> Extract {
        let text = fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        let lines: Vec<String> = text.lines().map(String::from).collect();
        Extract {
            items: Item::split(&lines, 0, &[]),
        }
    }

    fn position(&self, name: &str) -> usize {
        let found: Vec<usize> = (0..self.items.len())
            .filter(|index| self.items[*index].named(name))
            .collect();
        match found[..] {
            [only] => only,
            _ => panic!(
                "`{name}` names {} items of {}, and the recipe needs exactly one",
                found.len(),
                Self::SOURCE
            ),
        }
    }

    fn chosen(&self) -> Vec<Item> {
        let (first, last) = (self.position(Self::FIRST), self.position(Self::LAST));
        let dropped: Vec<usize> = Self::DROPPED
            .iter()
            .map(|name| self.position(name))
            .collect();
        let also = Self::ALSO.iter().map(|name| self.position(name));
        let taken = (first..=last)
            .filter(|index| !dropped.contains(index))
            .chain(also);
        taken
            .map(|index| self.trimmed(&self.items[index]))
            .collect()
    }

    fn trimmed(&self, item: &Item) -> Item {
        let mut item = Item {
            attributes: item.attributes.clone(),
            header: item.header.clone(),
            body: item.body.clone(),
        };
        if Self::CONSTANTS.iter().any(|name| item.named(name)) {
            item = item.without(|member| !member.named("const ")).0;
        }
        for (owner, member, count) in Self::MEMBERS {
            if !item.named(owner) {
                continue;
            }
            let (kept, removed) = item.without(|found| found.named(member));
            assert!(
                removed == count,
                "`{owner}` has {removed} members `{member}`, and the recipe expects {count}"
            );
            item = kept;
        }
        item
    }

    fn replaced(mut text: String, changes: &[(&str, &str, usize)]) -> String {
        for (from, to, count) in changes {
            let found = text.matches(from).count();
            assert!(
                found == *count,
                "`{from}` stands {found} times in the taken part of {}, and the recipe expects {count}",
                Self::SOURCE
            );
            text = text.replace(from, to);
        }
        text
    }

    fn text(&self, narrow: bool) -> String {
        let text = self
            .chosen()
            .iter()
            .fold(String::new(), |text, item| text + &item.text() + "\n");
        let text = Self::replaced(text, &Self::REPLACED);
        match narrow {
            true => Self::replaced(text, &Self::NARROW),
            false => text,
        }
    }

    fn write() {
        let folder = env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
        let source = Path::new(&folder).join(Self::SOURCE);
        let narrow = env::var(Self::SETTING).map_or(true, |value| value != Self::CUT);
        let text = Self::read(&source).text(narrow);
        let out = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
        fs::write(Path::new(&out).join("engine.rs"), text).expect("the engine must be written");
        println!("cargo:rerun-if-changed={}", source.display());
        println!(
            "cargo:rustc-env=RUSTERPRET_BROWSER_HOST={}",
            env::var("TARGET").expect("cargo sets TARGET")
        );
        println!("cargo:rerun-if-changed=build.rs");
        println!("cargo:rerun-if-env-changed={}", Self::SETTING);
    }
}

fn main() {
    Extract::write();
}
