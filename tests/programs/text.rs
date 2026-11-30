struct Search;

impl Search {
    const TEXT: &'static str = "The quick brown fox jumps over the lazy dog. Zwölf Boxkämpfer jagen Viktor quer über den großen Sylter Deich.";
    const NEEDLES: [&'static str; 10] = [
        "fox",
        "dog.",
        "Sylter Deich",
        "zz",
        "ox",
        "über den",
        "The quick brown fox jumps",
        "nothing here at all",
        "ä",
        "ch.",
    ];

    fn found(shift: usize) -> String {
        let long = Self::TEXT.repeat(3);
        let later = &long[shift % 40..];
        Self::NEEDLES
            .iter()
            .map(|needle| {
                format!(
                    "{}{}{:?}{:?}{:?}{}{}",
                    u8::from(Self::TEXT.contains(needle)),
                    u8::from(long.contains(needle)),
                    Self::TEXT.find(needle),
                    long.rfind(needle),
                    later.find(needle),
                    long.matches(needle).count(),
                    long.split(needle).count()
                )
            })
            .collect::<Vec<String>>()
            .join(" ")
    }

    fn plain(shift: usize) -> String {
        let long = Self::TEXT.repeat(3);
        let folded = long
            .replace("ö", "o")
            .replace("ä", "a")
            .replace("ü", "u")
            .replace("ß", "s");
        let cut = shift % 90;
        format!(
            "{} {} {} {} {} {} {}",
            Self::TEXT.is_ascii(),
            Self::TEXT[..40].is_ascii(),
            folded.is_ascii(),
            folded[cut..].is_ascii(),
            folded.as_bytes()[cut..cut + 64].is_ascii(),
            long.as_bytes()[cut..].is_ascii(),
            long.to_uppercase().contains("FOX JUMPS")
        )
    }
}

#[cfg(target_arch = "x86_64")]
struct Lanes;

#[cfg(target_arch = "x86_64")]
impl Lanes {
    fn shown(seed: i32) -> String {
        use std::arch::x86_64::{
            __m128i, _mm_add_epi8, _mm_add_epi32, _mm_adds_epu8, _mm_and_si128, _mm_cmpeq_epi8,
            _mm_cmpgt_epi8, _mm_cmplt_epi16, _mm_loadu_si128, _mm_max_epu8, _mm_min_epi16,
            _mm_movemask_epi8, _mm_or_si128, _mm_set1_epi8, _mm_set1_epi32, _mm_setzero_si128,
            _mm_slli_epi16, _mm_srli_epi32, _mm_storeu_si128, _mm_sub_epi16, _mm_subs_epi8,
            _mm_unpacklo_epi8, _mm_xor_si128,
        };
        let bytes: [u8; 16] = std::array::from_fn(|at| (at as i32 * 17 + seed) as u8);
        let other: [u8; 16] = std::array::from_fn(|at| (at as i32 * 29 - seed) as u8);
        let mut parts = Vec::new();
        unsafe {
            let left = _mm_loadu_si128(bytes.as_ptr().cast::<__m128i>());
            let right = _mm_loadu_si128(other.as_ptr().cast::<__m128i>());
            let mut kept = |value: __m128i| {
                let mut out = [0u8; 16];
                _mm_storeu_si128(out.as_mut_ptr().cast::<__m128i>(), value);
                parts.push(
                    out.iter()
                        .map(|byte| format!("{byte:02x}"))
                        .collect::<String>(),
                );
            };
            kept(_mm_add_epi8(left, right));
            kept(_mm_add_epi32(left, _mm_set1_epi32(seed)));
            kept(_mm_sub_epi16(left, right));
            kept(_mm_adds_epu8(left, right));
            kept(_mm_subs_epi8(left, right));
            kept(_mm_and_si128(left, right));
            kept(_mm_or_si128(left, _mm_set1_epi8(0x41)));
            kept(_mm_xor_si128(left, right));
            kept(_mm_cmpeq_epi8(left, _mm_set1_epi8(seed as i8)));
            kept(_mm_cmpgt_epi8(left, right));
            kept(_mm_cmplt_epi16(left, right));
            kept(_mm_max_epu8(left, right));
            kept(_mm_min_epi16(left, right));
            kept(_mm_slli_epi16(left, 3));
            kept(_mm_srli_epi32(left, 5));
            kept(_mm_unpacklo_epi8(left, right));
            let masks = [
                _mm_movemask_epi8(left),
                _mm_movemask_epi8(_mm_cmpgt_epi8(left, _mm_setzero_si128())),
                _mm_movemask_epi8(_mm_cmpeq_epi8(left, left)),
            ];
            parts.push(format!("{masks:?}"));
        }
        parts.join(" ")
    }
}

#[cfg(not(target_arch = "x86_64"))]
struct Lanes;

#[cfg(not(target_arch = "x86_64"))]
impl Lanes {
    fn shown(_seed: i32) -> String {
        String::new()
    }
}

pub fn run(x: i32) -> String {
    let shift = x.unsigned_abs() as usize;
    format!(
        "{} {} {}",
        Search::found(shift),
        Search::plain(shift),
        Lanes::shown(x)
    )
}
