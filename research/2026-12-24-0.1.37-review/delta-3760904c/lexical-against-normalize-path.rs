use std::path::{Component, Path, PathBuf};
pub fn normalize_path(path: &Path) -> PathBuf {
    let mut components = path.components().peekable();
    let mut ret = if let Some(c @ Component::Prefix(..)) = components.peek().cloned() {
        components.next();
        PathBuf::from(c.as_os_str())
    } else {
        PathBuf::new()
    };

    for component in components {
        match component {
            Component::Prefix(..) => unreachable!(),
            Component::RootDir => {
                ret.push(Component::RootDir);
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if ret.ends_with(Component::ParentDir) {
                    ret.push(Component::ParentDir);
                } else {
                    let popped = ret.pop();
                    if !popped && !ret.has_root() {
                        ret.push(Component::ParentDir);
                    }
                }
            }
            Component::Normal(c) => {
                ret.push(c);
            }
        }
    }
    ret
}
struct C;
impl C {
    fn lexical(path: &Path) -> PathBuf {
        use std::path::Component;
        let mut plain = PathBuf::new();
        for part in path.components() {
            match part {
                Component::CurDir => {}
                Component::ParentDir => match plain.components().next_back() {
                    Some(Component::Normal(_)) => {
                        plain.pop();
                    }
                    Some(Component::RootDir | Component::Prefix(_)) => {}
                    _ => plain.push(Component::ParentDir),
                },
                other => plain.push(other),
            }
        }
        plain
    }
}
fn main() {
    let cases = ["..", "../..", "a/../..", "/..", "/../..", "/a/../../b", "./", "./a/./b", "a//b", "", ".", "a/..", "a/../../b/..", "../a/../..", "../site/../cargo-home", "/x/y/../../..", "a/b/../../../c", "//a", "/a/b/c/../../..", "a/./../b", "../../a/b/../c", "/./..", "./..", "a/b/..//..", "x/../.."];
    let mut same = 0;
    for case in cases {
        let (c, r) = (normalize_path(Path::new(case)), C::lexical(Path::new(case)));
        if c == r { same += 1 } else { println!("DIFFERENT {case:?}: cargo {c:?} rusterpret {r:?}") }
    }
    println!("{same} of {} the same", cases.len());
}
