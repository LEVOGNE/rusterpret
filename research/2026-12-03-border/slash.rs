use std::fs;
use std::os::unix::fs::symlink;
fn told<T: std::fmt::Debug>(r: std::io::Result<T>) -> String { match r { Ok(v) => format!("Ok({v:?})"), Err(e) => format!("Err({:?})", e.raw_os_error()) } }
fn fresh() {
    let _ = fs::remove_dir_all("w"); fs::create_dir_all("w/d").unwrap(); fs::create_dir_all("w/e").unwrap(); fs::write("w/f", "x").unwrap();
    symlink("d", "w/ld").unwrap(); symlink("e", "w/le").unwrap(); symlink("f", "w/lf").unwrap(); symlink("nichts", "w/lx").unwrap();
}
fn state() -> String {
    let mut names: Vec<String> = fs::read_dir("w").unwrap().map(|e| { let e = e.unwrap(); let k = e.file_type().unwrap(); format!("{}:{}", e.file_name().to_string_lossy(), if k.is_symlink() { "l" } else if k.is_dir() { "d" } else { "f" }) }).collect();
    names.sort(); names.join(",")
}
fn main() {
    let cases: Vec<(&str, Box<dyn Fn() -> String>)> = vec![
        ("unlink f/", Box::new(|| told(fs::remove_file("w/f/")))),
        ("unlink d/", Box::new(|| told(fs::remove_file("w/d/")))),
        ("unlink ld/", Box::new(|| told(fs::remove_file("w/ld/")))),
        ("unlink lf/", Box::new(|| told(fs::remove_file("w/lf/")))),
        ("unlink x/", Box::new(|| told(fs::remove_file("w/x/")))),
        ("rmdir f/", Box::new(|| told(fs::remove_dir("w/f/")))),
        ("rmdir ld/", Box::new(|| told(fs::remove_dir("w/ld/")))),
        ("rmdir le/", Box::new(|| told(fs::remove_dir("w/le/")))),
        ("rmdir x/", Box::new(|| told(fs::remove_dir("w/x/")))),
        ("mkdir f/", Box::new(|| told(fs::create_dir("w/f/")))),
        ("mkdir ld/", Box::new(|| told(fs::create_dir("w/ld/")))),
        ("mkdir lx/", Box::new(|| told(fs::create_dir("w/lx/")))),
        ("mkdir n/", Box::new(|| told(fs::create_dir("w/n/")))),
        ("symlink n/", Box::new(|| told(symlink("t", "w/n/")))),
        ("symlink f/", Box::new(|| told(symlink("t", "w/f/")))),
        ("link f n2/", Box::new(|| told(fs::hard_link("w/f", "w/n2/")))),
        ("link f/ n3", Box::new(|| told(fs::hard_link("w/f/", "w/n3")))),
        ("link lf/ n4", Box::new(|| told(fs::hard_link("w/lf/", "w/n4")))),
        ("rename f/ g", Box::new(|| told(fs::rename("w/f/", "w/g")))),
        ("rename f g/", Box::new(|| told(fs::rename("w/f", "w/g/")))),
        ("rename lf/ g", Box::new(|| told(fs::rename("w/lf/", "w/g")))),
        ("rename ld/ g", Box::new(|| told(fs::rename("w/ld/", "w/g")))),
        ("rename le/ g", Box::new(|| told(fs::rename("w/le/", "w/g")))),
        ("rename d e2/", Box::new(|| told(fs::rename("w/d", "w/e2/")))),
        ("rename d le/", Box::new(|| told(fs::rename("w/d", "w/le/")))),
        ("realpath f/", Box::new(|| told(fs::canonicalize("w/f/").map(|p| p.file_name().map(|n| n.to_owned()))))),
        ("realpath lf/", Box::new(|| told(fs::canonicalize("w/lf/").map(|p| p.file_name().map(|n| n.to_owned()))))),
        ("realpath x/", Box::new(|| told(fs::canonicalize("w/x/")))),
        ("stat f/", Box::new(|| told(fs::metadata("w/f/").map(|d| d.is_dir())))),
        ("lstat ld/", Box::new(|| told(fs::symlink_metadata("w/ld/").map(|d| d.is_dir())))),
        ("lstat lf/", Box::new(|| told(fs::symlink_metadata("w/lf/").map(|d| d.is_dir())))),
        ("readlink ld/", Box::new(|| told(fs::read_link("w/ld/")))),
        ("chmod f/", Box::new(|| { use std::os::unix::fs::PermissionsExt; told(fs::set_permissions("w/f/", fs::Permissions::from_mode(0o600))) })),
        ("opendir f/", Box::new(|| told(fs::read_dir("w/f/").map(|_| ())))),
        ("open f/", Box::new(|| told(fs::read("w/f/")))),
        ("create n/", Box::new(|| told(fs::write("w/n/", "x")))),
    ];
    for (name, case) in cases { fresh(); let result = case(); println!("{name}: {result} [{}]", state()); }
}
