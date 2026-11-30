use std::cmp::Ordering;
use std::collections::hash_map::DefaultHasher;
use std::ffi::{CStr, CString, OsStr, OsString};
use std::fmt::Write;
use std::hash::{BuildHasher, BuildHasherDefault, Hash, Hasher};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4};
use std::num::{NonZeroU8, NonZeroU32, Saturating, Wrapping};
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

macro_rules! show {
    ($out:expr, $label:expr, ($($item:expr),+ $(,)?)) => {{
        let _ = write!($out, "{}:", $label);
        $(let _ = write!($out, " {:?}", $item);)+
        let _ = writeln!($out);
    }};
    ($out:expr, $label:expr, $item:expr) => {{
        let _ = writeln!($out, "{}: {:?}", $label, $item);
    }};
}
fn hash_of<T: Hash + ?Sized>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}
#[derive(Hash, PartialEq, Eq, PartialOrd, Ord, Debug, Clone)]
struct Key {
    id: u32,
    name: String,
    tags: Vec<&'static str>,
    kind: Kind,
}
#[derive(Hash, PartialEq, Eq, PartialOrd, Ord, Debug, Clone, Copy)]
enum Kind {
    Plain,
    Sized(u8),
    Named { width: u16, height: u16 },
}

fn addresses(out: &mut String) {
    for text in ["127.0.0.1", "0.0.0.0", "255.255.255.255", "192.168.1.300", "10.0.0", "1.2.3.4.5", "01.2.3.4", " 1.2.3.4", "::1", "::", "2001:db8::8a2e:370:7334", "2001:0db8:0000:0000:0000:8a2e:0370:7334", "fe80::1%eth0", "::ffff:192.0.2.128", "1:2:3:4:5:6:7:8", "1:2:3:4:5:6:7:8:9", "g::1", "[::1]", ""] {
        let parsed = text.parse::<IpAddr>();
        show!(out, text, parsed.as_ref().map(|ip| (ip.to_string(), ip.is_loopback(), ip.is_ipv4(), ip.is_unspecified(), ip.is_multicast())).map_err(|e| e.to_string()));
    }
    for text in ["127.0.0.1:8080", "[::1]:443", "example.org:80", "1.2.3.4:99999", "1.2.3.4", "[2001:db8::1]:0", ":80"] {
        show!(out, text, text.parse::<SocketAddr>().map(|a| (a.ip().to_string(), a.port(), a.is_ipv6(), a.to_string())).map_err(|e| e.to_string()));
    }
    let v4 = Ipv4Addr::new(192, 168, 7, 42);
    let v6 = Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0xff00, 0x42, 0x8329);
    show!(out, "v4", (v4.octets(), u32::from(v4), Ipv4Addr::from(0x0a000001), v4.is_private(), v4.is_link_local(), v4.is_broadcast(), v4.to_ipv6_mapped().to_string(), v4 < Ipv4Addr::LOCALHOST, format!("{v4:>18}|{v4:<18}|")));
    show!(out, "v6", (v6.segments(), v6.to_string(), u128::from(v6), v6.to_ipv4(), Ipv6Addr::LOCALHOST.to_string(), Ipv6Addr::from(1u128 << 100).to_string(), v6.octets()[15], format!("{v6:?}")));
    let mut list: Vec<IpAddr> = ["10.0.0.2", "::1", "10.0.0.10", "9.255.0.1", "fe80::2", "10.0.0.1"].iter().filter_map(|t| t.parse().ok()).collect();
    list.sort();
    show!(out, "sorted", list.iter().map(ToString::to_string).collect::<Vec<_>>());
    show!(out, "socket", (SocketAddrV4::new(v4, 8080).to_string(), SocketAddr::from((v4, 80)).port(), SocketAddr::from(([0, 0, 0, 0, 0, 0, 0, 1], 53)).to_string()));
}
fn paths(out: &mut String) {
    for text in ["/var/www/html/index.html", "relative/dir/file.tar.gz", "file", ".hidden", "/", "", "a/./b/../c/", "C:\\not\\unix", "/trailing/slash/", "dir/.bashrc", "../up/../../x.RS", "/usr//lib///x86_64-linux-gnu", "name.with.many.dots.txt", "noext.", "ünïcödé/日本語.txt"] {
        let path = Path::new(text);
        show!(out, text, (path.file_name(), path.extension(), path.file_stem(), path.parent(), path.is_absolute(), path.components().count(), path.has_root()));
        show!(out, " edits", (path.with_extension("bak"), path.with_file_name("other.md"), path.join("child/x"), path.join("/abs"), path.strip_prefix("/var").ok(), path.starts_with("/var/www"), path.ends_with("index.html"), path.ancestors().count()));
        show!(out, " parts", path.components().map(|c| match c {
            Component::RootDir => "ROOT".to_string(),
            Component::CurDir => "CUR".to_string(),
            Component::ParentDir => "PARENT".to_string(),
            Component::Normal(part) => part.to_string_lossy().into_owned(),
            Component::Prefix(_) => "PREFIX".to_string(),
        }).collect::<Vec<_>>());
    }
    let mut built = PathBuf::from("/srv");
    built.push("site");
    built.push("pages/");
    built.push("index.rs");
    let display = built.display().to_string();
    built.set_extension("html");
    let popped = built.pop();
    built.set_file_name("renamed");
    let collected: PathBuf = ["a", "b", "c.txt"].iter().collect();
    show!(out, "pathbuf", (display, popped, &built, built.to_str(), collected, built.iter().count(), PathBuf::from("x/y").cmp(&PathBuf::from("x/z")), Path::new("a/b") == Path::new("a//b/"), built.as_os_str().len()));
    let os: OsString = OsString::from("os string ü");
    show!(out, "os", (os.len(), os.to_str(), os.to_string_lossy().into_owned(), OsStr::new("x.y").to_ascii_uppercase(), os.eq_ignore_ascii_case("OS STRING ü"), os.into_string().ok()));
    let c_string = CString::new("with terminator").map(|c| (c.as_bytes().len(), c.as_bytes_with_nul().len(), c.to_str().map(str::to_owned).ok()));
    let inner_nul = CString::new("in\0side").map_err(|e| (e.nul_position(), e.to_string()));
    let c_str = CStr::from_bytes_with_nul(b"hello\0").map(|c| (c.to_bytes().len(), c.to_string_lossy().into_owned(), c.count_bytes()));
    let until = CStr::from_bytes_until_nul(b"cut\0here\0").map(|c| c.to_str().map(str::to_owned).ok());
    show!(out, "c strings", (c_string, inner_nul.err(), c_str.ok(), until.ok(), CStr::from_bytes_with_nul(b"no terminator").is_err(), c"literal".to_bytes().len()));
}
fn durations(out: &mut String, x: i32) {
    let list = [Duration::ZERO, Duration::from_nanos(1), Duration::from_nanos(999), Duration::from_micros(1), Duration::from_micros(1500), Duration::from_millis(1), Duration::from_millis(999), Duration::from_millis(1001), Duration::from_secs(1), Duration::from_secs(59), Duration::from_secs(3600), Duration::from_secs_f64(1.5), Duration::from_secs_f64(0.000_123_456_789), Duration::from_secs_f32(2.75), Duration::new(86_400 * 365, 123_456_789), Duration::MAX, Duration::from_millis(x.unsigned_abs() as u64 * 37)];
    for d in list {
        show!(out, "duration", (format!("{d:?}"), format!("{d:.2?}"), format!("{d:10.1?}|{d:<12?}|{d:+?}"), d.as_secs(), d.subsec_millis(), d.subsec_nanos(), d.as_millis(), d.as_secs_f64(), d.as_secs_f32(), d.is_zero()));
    }
    let a = Duration::from_millis(1500);
    let b = Duration::from_micros(700_001);
    show!(out, "arithmetic", (a + b, a - b, a * 3, a / 7, a.mul_f64(1.25), a.div_f64(0.3), a.checked_sub(a * 2), a.saturating_sub(a * 2), a.checked_add(Duration::MAX), a.abs_diff(b), a.div_duration_f64(b), [a, b, a].iter().sum::<Duration>(), a.max(b), a.cmp(&b)));
    let epoch = UNIX_EPOCH + Duration::from_secs(1_700_000_000 + x.unsigned_abs() as u64);
    let later = epoch + Duration::from_millis(86_400_123);
    show!(out, "system time", (later.duration_since(epoch), epoch.duration_since(later).map_err(|e| e.duration()), later.duration_since(UNIX_EPOCH).map(|d| d.as_secs() / 86_400), epoch.checked_sub(Duration::from_secs(u64::MAX)).is_none(), later > epoch, SystemTime::UNIX_EPOCH == UNIX_EPOCH));
}
fn hashing(out: &mut String, x: i32) {
    let key = Key { id: x as u32, name: "Größe".to_string(), tags: vec!["a", "bb"], kind: Kind::Named { width: 3, height: 4 } };
    show!(out, "hash", (hash_of(&x), hash_of("text"), hash_of(&String::from("text")), hash_of(&[1u8, 2, 3][..]), hash_of(&(1u8, 'c', true)), hash_of(&key), hash_of(&Some(5i64)), hash_of(&None::<i64>), hash_of(&vec![Kind::Plain, Kind::Sized(3)]), hash_of(&()), hash_of(&u128::MAX), hash_of(&"long text ".repeat(50))));
    let builder: BuildHasherDefault<DefaultHasher> = BuildHasherDefault::default();
    let mut manual = builder.build_hasher();
    manual.write(b"bytes");
    manual.write_u8(1);
    manual.write_u32(2);
    manual.write_u64(3);
    manual.write_usize(4);
    manual.write_i64(-5);
    show!(out, "manual", (manual.finish(), builder.hash_one("text") == hash_of("text"), builder.hash_one(key.clone()) == hash_of(&key)));
    let mut buckets = [0u32; 16];
    for i in 0..4000u32 {
        buckets[(hash_of(&format!("user-{i}")) % 16) as usize] += 1;
    }
    show!(out, "buckets", buckets);
    let other = Key { id: key.id + 1, ..key.clone() };
    show!(out, "ordering", (key.cmp(&other), key == other, key.clone().max(other.clone()).id, Kind::Plain < Kind::Sized(0), Kind::Sized(9) < Kind::Named { width: 0, height: 0 }, Ordering::Less.reverse(), Ordering::Equal.then(Ordering::Greater), Ordering::Less.then_with(|| Ordering::Greater), Ordering::Greater.is_ge(), 1.5f64.total_cmp(&f64::NAN), "a".cmp("B"), (1, "b").cmp(&(1, "a")), [1, 2][..].partial_cmp(&[1, 2, 0][..]), std::cmp::max_by_key(-3, 2, |v: &i32| v.abs()), std::cmp::min_by(1.5, 0.5, |a: &f64, b: &f64| a.total_cmp(b))));
}
fn numbers(out: &mut String, x: i32) {
    let w = Wrapping(250u8) + Wrapping(x as u8);
    let s = Saturating(250u8) + Saturating(x as u8);
    let nz = NonZeroU32::new(x.unsigned_abs()).map(|n| (n.get(), n.leading_zeros(), n.checked_mul(n).map(NonZeroU32::get), n.is_power_of_two()));
    show!(out, "wrappers", (w, w * w, -Wrapping(1i8), Wrapping(i32::MAX) + Wrapping(1), s, s - Saturating(255), Saturating(i8::MIN) - Saturating(1), nz, NonZeroU8::new(0), NonZeroU8::MAX, std::mem::size_of::<Option<NonZeroU32>>(), "7".parse::<NonZeroU8>().ok(), "0".parse::<NonZeroU8>().map_err(|e| e.to_string())));
    let a = (x as i128).pow(3) * 1_000_000_007_000_000_009 + 12345;
    let b = (x as u128 + 3) << 97 | 0xdead_beef_cafe;
    show!(out, "wide signed", (a, a / 1_000_000_007, a % 1_000_000_007, a.rem_euclid(97), a.div_euclid(-97), a >> 65, a << 3, a.abs(), a.signum(), a.count_ones(), a.leading_zeros(), a.trailing_zeros(), a.checked_mul(a), a.wrapping_mul(a), a.overflowing_add(i128::MAX).1));
    show!(out, "wide unsigned", (b, b / 10u128.pow(19), b % 10u128.pow(19), b.isqrt(), b.ilog10(), b.ilog2(), b.count_zeros(), b.swap_bytes(), b.reverse_bits(), b.rotate_left(77), b.wrapping_pow(2).checked_add(1), b.checked_pow(2), b.saturating_mul(b), b as f64, b as f32, (b as f64) as u128 == b));
    show!(out, "wide bytes", (b.to_be_bytes(), u128::from_le_bytes(b.to_le_bytes()) == b, i128::from_be_bytes(a.to_be_bytes()) == a, a as u64, a as i64, a as u8, b as i128, (a as f64) as i128, u128::MAX as f32, i128::MIN as f64, f64::MAX as u128, -1.0f64 as u128, f64::NAN as i128, 1e40f64 as i128));
    let bytes = (x as u32).wrapping_mul(2654435761);
    show!(out, "bytes", (bytes.to_be_bytes(), bytes.to_le_bytes(), u32::from_be_bytes([1, 2, 3, 4]), u16::from_le_bytes([0x34, 0x12]), i64::from_ne_bytes((x as i64).to_ne_bytes()), u64::from_be_bytes(*b"8 bytes!"), f64::from_bits(0x4009_21fb_5444_2d18), 1.5f32.to_bits(), f32::from_be_bytes([0x40, 0x49, 0x0f, 0xdb]), f64::to_le_bytes(-2.5)));
    show!(out, "casts", (x as u8, x as i8, x as u16 as i16, x as i64 as u64, x as f32, x as f64 / 3.0, (x as f64 * 1e10) as i32, 300.7f32 as u8, -5.9f64 as i8 as u8, x as usize as isize, x as u8 as char, 'é' as u8, '😀' as u32 as u16, true as i32 + false as i32, (x > 0) as u8, i8::MIN as i128, u8::MAX as i8));
    show!(out, "integer methods", (x.pow(2), x.checked_pow(9), x.abs_diff(-x), x.unsigned_abs().isqrt(), (x.unsigned_abs() + 1).ilog2(), (x.unsigned_abs() + 1).ilog(3), x.rem_euclid(7), x.div_euclid(7), x.clamp(-5, 5), x.midpoint(100), (x.unsigned_abs()).next_power_of_two(), (x.unsigned_abs() + 1).next_multiple_of(8), (x.unsigned_abs()).div_ceil(7), x.checked_neg(), x.checked_shl(40), x.wrapping_shl(40), x.rotate_left(13), x.cast_unsigned(), x.is_positive()));
}

pub fn run(x: i32) -> String {
    let mut out = String::new();
    match x.rem_euclid(5) {
        0 => addresses(&mut out),
        1 => paths(&mut out),
        2 => durations(&mut out, x),
        3 => hashing(&mut out, x),
        _ => numbers(&mut out, x),
    }
    out
}
