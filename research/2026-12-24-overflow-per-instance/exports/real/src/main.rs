fn main() {
    let mut v: smallvec::SmallVec<[u8; 4]> = smallvec::SmallVec::new();
    v.push(1);
    let value: serde_json::Value = serde_json::from_str("[1, 2]").unwrap();
    println!("{} {} {} {:?}", strsim::hamming("ab", "ac").unwrap(), v.len(), value, memchr::memchr(b'a', b"xa"));
}
