struct Data {
    unsigned_bytes: [u8; 16],
    signed_bytes: [i8; 16],
    unsigned_halves: [u16; 8],
    signed_halves: [i16; 8],
    unsigned_words: [u32; 4],
    signed_words: [i32; 4],
}

impl Data {
    fn new(seed: i32) -> Data {
        let mut state = seed as u32 ^ 0x9e37_79b9;
        let mut next = move || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            state
        };
        let mut data = Data {
            unsigned_bytes: [0; 16],
            signed_bytes: [0; 16],
            unsigned_halves: [0; 8],
            signed_halves: [0; 8],
            unsigned_words: [0; 4],
            signed_words: [0; 4],
        };
        for value in &mut data.unsigned_bytes {
            *value = (next() >> 24) as u8;
        }
        for value in &mut data.signed_bytes {
            *value = (next() >> 24) as i8;
        }
        for value in &mut data.unsigned_halves {
            *value = (next() >> 16) as u16;
        }
        for value in &mut data.signed_halves {
            *value = (next() >> 16) as i16;
        }
        for value in &mut data.unsigned_words {
            *value = next();
        }
        for value in &mut data.signed_words {
            *value = next() as i32;
        }
        if seed % 5 == 0 {
            data.unsigned_bytes = [seed as u8; 16];
            data.signed_bytes[3] = i8::MIN;
            data.signed_halves[7] = i16::MAX;
            data.signed_words[0] = i32::MIN;
        }
        data
    }
}

#[cfg(target_arch = "aarch64")]
struct Reduce;

#[cfg(target_arch = "aarch64")]
impl Reduce {
    fn shown(seed: i32) -> String {
        use std::arch::aarch64::{
            vld1q_s8, vld1q_s16, vld1q_s32, vld1q_u8, vld1q_u16, vld1q_u32, vmaxvq_s8, vmaxvq_s16,
            vmaxvq_s32, vmaxvq_u8, vmaxvq_u16, vmaxvq_u32, vminvq_s8, vminvq_s16, vminvq_s32,
            vminvq_u8, vminvq_u16, vminvq_u32,
        };
        let data = Data::new(seed);
        unsafe {
            let unsigned_bytes = vld1q_u8(data.unsigned_bytes.as_ptr());
            let signed_bytes = vld1q_s8(data.signed_bytes.as_ptr());
            let unsigned_halves = vld1q_u16(data.unsigned_halves.as_ptr());
            let signed_halves = vld1q_s16(data.signed_halves.as_ptr());
            let unsigned_words = vld1q_u32(data.unsigned_words.as_ptr());
            let signed_words = vld1q_s32(data.signed_words.as_ptr());
            format!(
                "{} {} {} {} {} {} {} {} {} {} {} {}",
                vmaxvq_u8(unsigned_bytes),
                vminvq_u8(unsigned_bytes),
                vmaxvq_s8(signed_bytes),
                vminvq_s8(signed_bytes),
                vmaxvq_u16(unsigned_halves),
                vminvq_u16(unsigned_halves),
                vmaxvq_s16(signed_halves),
                vminvq_s16(signed_halves),
                vmaxvq_u32(unsigned_words),
                vminvq_u32(unsigned_words),
                vmaxvq_s32(signed_words),
                vminvq_s32(signed_words),
            )
        }
    }
}

#[cfg(not(target_arch = "aarch64"))]
struct Reduce;

#[cfg(not(target_arch = "aarch64"))]
impl Reduce {
    fn shown(seed: i32) -> String {
        let data = Data::new(seed);
        format!(
            "{} {} {} {} {} {} {} {} {} {} {} {}",
            data.unsigned_bytes.iter().max().unwrap_or(&0),
            data.unsigned_bytes.iter().min().unwrap_or(&0),
            data.signed_bytes.iter().max().unwrap_or(&0),
            data.signed_bytes.iter().min().unwrap_or(&0),
            data.unsigned_halves.iter().max().unwrap_or(&0),
            data.unsigned_halves.iter().min().unwrap_or(&0),
            data.signed_halves.iter().max().unwrap_or(&0),
            data.signed_halves.iter().min().unwrap_or(&0),
            data.unsigned_words.iter().max().unwrap_or(&0),
            data.unsigned_words.iter().min().unwrap_or(&0),
            data.signed_words.iter().max().unwrap_or(&0),
            data.signed_words.iter().min().unwrap_or(&0),
        )
    }
}

pub fn run(x: i32) -> String {
    let ascii = format!("{}", x).repeat(x.unsigned_abs() as usize % 70 + 1);
    format!(
        "{} {} {}",
        Reduce::shown(x),
        ascii.is_ascii(),
        format!("{ascii}é").is_ascii()
    )
}
