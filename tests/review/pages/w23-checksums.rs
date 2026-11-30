use std::collections::{BTreeMap, BinaryHeap};
use std::cmp::Reverse;
use std::fmt::Write;

struct Digest;
impl Digest {
    fn crc32(data: &[u8]) -> u32 {
        let table: Vec<u32> = (0..256u32).map(|i| (0..8).fold(i, |c, _| if c & 1 == 1 { 0xedb88320 ^ (c >> 1) } else { c >> 1 })).collect();
        !data.iter().fold(!0u32, |crc, byte| table[((crc ^ *byte as u32) & 0xff) as usize] ^ (crc >> 8))
    }
    fn adler32(data: &[u8]) -> u32 {
        let (a, b) = data.iter().fold((1u32, 0u32), |(a, b), byte| {
            let a = (a + *byte as u32) % 65_521;
            (a, (b + a) % 65_521)
        });
        b << 16 | a
    }
    fn fnv1a(data: &[u8]) -> u64 {
        data.iter().fold(0xcbf29ce484222325, |hash, byte| (hash ^ *byte as u64).wrapping_mul(0x100000001b3))
    }
    fn sha256(data: &[u8]) -> String {
        const K: [u32; 64] = [
            0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa,
            0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3,
            0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
        ];
        let mut state: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
        let mut message = data.to_vec();
        message.push(0x80);
        while message.len() % 64 != 56 {
            message.push(0);
        }
        message.extend_from_slice(&(data.len() as u64 * 8).to_be_bytes());
        for block in message.chunks_exact(64) {
            let mut w = [0u32; 64];
            for (i, word) in block.chunks_exact(4).enumerate() {
                w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
            }
            for i in 16..64 {
                let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
                let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
                w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
            }
            let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
            for i in 0..64 {
                let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
                let choice = (e & f) ^ (!e & g);
                let t1 = h.wrapping_add(s1).wrapping_add(choice).wrapping_add(K[i]).wrapping_add(w[i]);
                let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
                let majority = (a & b) ^ (a & c) ^ (b & c);
                let t2 = s0.wrapping_add(majority);
                (h, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t1), c, b, a, t1.wrapping_add(t2));
            }
            for (slot, value) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
                *slot = slot.wrapping_add(value);
            }
        }
        state.iter().map(|word| format!("{word:08x}")).collect()
    }
    fn md5(data: &[u8]) -> String {
        let shifts: [u32; 64] = [7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21];
        let constants: Vec<u32> = (0..64).map(|i| ((i as f64 + 1.0).sin().abs() * 4294967296.0) as u32).collect();
        let mut state: [u32; 4] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476];
        let mut message = data.to_vec();
        message.push(0x80);
        while message.len() % 64 != 56 {
            message.push(0);
        }
        message.extend_from_slice(&(data.len() as u64 * 8).to_le_bytes());
        for block in message.chunks_exact(64) {
            let words: Vec<u32> = block.chunks_exact(4).map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]])).collect();
            let [mut a, mut b, mut c, mut d] = state;
            for i in 0..64 {
                let (f, g) = match i / 16 {
                    0 => ((b & c) | (!b & d), i),
                    1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                    2 => (b ^ c ^ d, (3 * i + 5) % 16),
                    _ => (c ^ (b | !d), (7 * i) % 16),
                };
                let rotated = a.wrapping_add(f).wrapping_add(constants[i]).wrapping_add(words[g]).rotate_left(shifts[i]);
                (a, d, c, b) = (d, c, b, b.wrapping_add(rotated));
            }
            state = [state[0].wrapping_add(a), state[1].wrapping_add(b), state[2].wrapping_add(c), state[3].wrapping_add(d)];
        }
        state.iter().flat_map(|word| word.to_le_bytes()).map(|byte| format!("{byte:02x}")).collect()
    }
}
struct Packer;
impl Packer {
    fn run_length(data: &[u8]) -> Vec<(u8, u8)> {
        data.chunk_by(|a, b| a == b).flat_map(|run| run.chunks(255).map(|part| (part.len() as u8, part[0]))).collect()
    }
    fn expand(runs: &[(u8, u8)]) -> Vec<u8> {
        runs.iter().flat_map(|(count, byte)| std::iter::repeat_n(*byte, *count as usize)).collect()
    }
    fn huffman(data: &[u8]) -> (BTreeMap<u8, String>, usize) {
        #[derive(PartialEq, Eq, PartialOrd, Ord)]
        enum Tree {
            Leaf(u8),
            Node(Box<Tree>, Box<Tree>),
        }
        fn assign(tree: &Tree, prefix: String, codes: &mut BTreeMap<u8, String>) {
            match tree {
                Tree::Leaf(byte) => {
                    codes.insert(*byte, if prefix.is_empty() { "0".to_string() } else { prefix });
                }
                Tree::Node(left, right) => {
                    assign(left, format!("{prefix}0"), codes);
                    assign(right, format!("{prefix}1"), codes);
                }
            }
        }
        let mut frequency: BTreeMap<u8, usize> = BTreeMap::new();
        data.iter().for_each(|byte| *frequency.entry(*byte).or_default() += 1);
        let mut heap: BinaryHeap<Reverse<(usize, u32, Tree)>> = frequency.iter().enumerate().map(|(order, (byte, count))| Reverse((*count, order as u32, Tree::Leaf(*byte)))).collect();
        let mut order = 1000;
        while heap.len() > 1 {
            let (Some(Reverse(a)), Some(Reverse(b))) = (heap.pop(), heap.pop()) else { break };
            order += 1;
            heap.push(Reverse((a.0 + b.0, order, Tree::Node(Box::new(a.2), Box::new(b.2)))));
        }
        let mut codes = BTreeMap::new();
        if let Some(Reverse((_, _, tree))) = heap.pop() {
            assign(&tree, String::new(), &mut codes);
        }
        let bits = data.iter().map(|byte| codes[byte].len()).sum();
        (codes, bits)
    }
    fn lz(data: &[u8]) -> Vec<(u16, u8, u8)> {
        let mut out = Vec::new();
        let mut at = 0;
        while at < data.len() {
            let window = at.saturating_sub(255);
            let (mut best_length, mut best_offset) = (0usize, 0usize);
            for start in window..at {
                let length = data[start..].iter().zip(&data[at..]).take(200).take_while(|(a, b)| a == b).count().min(data.len() - at - 1);
                if length > best_length {
                    (best_length, best_offset) = (length, at - start);
                }
            }
            out.push((best_offset as u16, best_length as u8, data[at + best_length]));
            at += best_length + 1;
        }
        out
    }
    fn unlz(tokens: &[(u16, u8, u8)]) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        for (offset, length, next) in tokens {
            let start = out.len() - *offset as usize;
            for i in 0..*length as usize {
                out.push(out[start + i]);
            }
            out.push(*next);
        }
        out
    }
}

pub fn run(x: i32) -> String {
    let texts = ["", "a", "abc", "message digest", "The quick brown fox jumps over the lazy dog", "Größe & Maß — 日本語 😀", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"];
    let mut out = String::new();
    match x.rem_euclid(4) {
        0 => {
            for text in texts {
                let data = text.as_bytes();
                let _ = writeln!(out, "{text:?}\n  crc32 {:08x} adler32 {:08x} fnv1a {:016x}\n  md5 {}\n  sha256 {}", Digest::crc32(data), Digest::adler32(data), Digest::fnv1a(data), Digest::md5(data), Digest::sha256(data));
            }
        }
        1 => {
            for length in [55, 56, 57, 63, 64, 65, 119, 120, 127, 128, 1000, 5000 + x.rem_euclid(100) as usize] {
                let data: Vec<u8> = (0..length).map(|i| (i * 31 + x as usize) as u8).collect();
                let _ = writeln!(out, "{length}: {:08x} {:08x} {} {}", Digest::crc32(&data), Digest::adler32(&data), Digest::md5(&data), Digest::sha256(&data));
            }
        }
        2 => {
            let source = "abracadabra alakazam abracadabra — hocus pocus, hocus pocus! ".repeat(3 + x.rem_euclid(5) as usize) + &"z".repeat(600);
            let data = source.as_bytes();
            let runs = Packer::run_length(data);
            let (codes, bits) = Packer::huffman(data);
            let tokens = Packer::lz(data);
            let _ = writeln!(out, "{} bytes; run-length {} pairs, back {}; huffman {} symbols, {bits} bits ({:.1}%), shortest {:?}; lz {} tokens, back {}", data.len(), runs.len(), Packer::expand(&runs) == data, codes.len(), bits as f64 / (data.len() * 8) as f64 * 100.0, codes.iter().min_by_key(|(byte, code)| (code.len(), **byte)).map(|(byte, code)| (*byte as char, code.as_str())), tokens.len(), Packer::unlz(&tokens) == data);
            let _ = writeln!(out, "{:?}\n{:?}", &runs[runs.len().saturating_sub(4)..], &tokens[..tokens.len().min(12)]);
        }
        _ => {
            let mut state = Digest::sha256(x.to_string().as_bytes());
            for round in 0..40 {
                state = Digest::sha256(format!("{state}{round}").as_bytes());
            }
            let chain = Digest::md5(state.as_bytes());
            let _ = write!(out, "{state} {chain} {:08x} {:?}", Digest::crc32(chain.as_bytes()), Packer::huffman(chain.as_bytes()).1);
        }
    }
    out
}
