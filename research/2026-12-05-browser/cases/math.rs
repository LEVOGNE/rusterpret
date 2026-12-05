struct Sample(u64);

impl Sample {
    fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        let share = (self.bits() >> 11) as f64 / (1u64 << 53) as f64;
        low + (high - low) * share
    }

    fn single(&mut self, low: f32, high: f32) -> f32 {
        self.between(f64::from(low), f64::from(high)) as f32
    }
}

struct Math;

impl Math {
    pub const COUNT: u32 = 40;

    fn value(function: u32, sample: &mut Sample) -> u64 {
        match function {
            0 => sample.between(-10.0, 10.0).sin().to_bits(),
            1 => sample.between(-10.0, 10.0).cos().to_bits(),
            2 => sample.between(-1.5, 1.5).tan().to_bits(),
            3 => sample.between(-1.0, 1.0).asin().to_bits(),
            4 => sample.between(-1.0, 1.0).acos().to_bits(),
            5 => sample.between(-50.0, 50.0).atan().to_bits(),
            6 => sample.between(-20.0, 20.0).sinh().to_bits(),
            7 => sample.between(-20.0, 20.0).cosh().to_bits(),
            8 => sample.between(-5.0, 5.0).tanh().to_bits(),
            9 => sample.between(-1000.0, 1000.0).asinh().to_bits(),
            10 => sample.between(1.0, 1000.0).acosh().to_bits(),
            11 => sample.between(-0.999, 0.999).atanh().to_bits(),
            12 => sample.between(-700.0, 700.0).exp().to_bits(),
            13 => sample.between(-1000.0, 1000.0).exp2().to_bits(),
            14 => sample.between(-30.0, 30.0).exp_m1().to_bits(),
            15 => sample.between(1e-9, 1e9).ln().to_bits(),
            16 => sample.between(1e-9, 1e9).log10().to_bits(),
            17 => sample.between(1e-9, 1e9).log2().to_bits(),
            18 => sample.between(-0.999, 1e6).ln_1p().to_bits(),
            19 => sample.between(-1e9, 1e9).cbrt().to_bits(),
            20 => sample.between(0.0, 1e12).sqrt().to_bits(),
            21 => {
                let base = sample.between(0.0, 50.0);
                base.powf(sample.between(-8.0, 8.0)).to_bits()
            }
            22 => {
                let above = sample.between(-100.0, 100.0);
                above.atan2(sample.between(-100.0, 100.0)).to_bits()
            }
            23 => {
                let side = sample.between(-1e6, 1e6);
                side.hypot(sample.between(-1e6, 1e6)).to_bits()
            }
            24 => {
                let base = sample.between(-3.0, 3.0);
                base.powi((sample.bits() % 41) as i32 - 20).to_bits()
            }
            25 => {
                let first = sample.between(-1e3, 1e3);
                let second = sample.between(-1e3, 1e3);
                first.mul_add(second, sample.between(-1e6, 1e6)).to_bits()
            }
            26 => sample.between(1.0, 60.0).log(sample.between(2.0, 9.0)).to_bits(),
            27 => {
                let (sine, cosine) = sample.between(-1e6, 1e6).sin_cos();
                sine.to_bits() ^ cosine.to_bits().rotate_left(1)
            }
            28 => sample.between(1e5, 1e15).sin().to_bits(),
            29 => sample.between(-1e-5, 1e-5).exp().to_bits(),
            30 => u64::from(sample.single(-10.0, 10.0).sin().to_bits()),
            31 => u64::from(sample.single(-10.0, 10.0).cos().to_bits()),
            32 => u64::from(sample.single(-80.0, 80.0).exp().to_bits()),
            33 => u64::from(sample.single(1e-6, 1e6).ln().to_bits()),
            34 => {
                let base = sample.single(0.0, 50.0);
                u64::from(base.powf(sample.single(-8.0, 8.0)).to_bits())
            }
            35 => u64::from(sample.single(-5.0, 5.0).tanh().to_bits()),
            36 => u64::from(sample.single(-1e6, 1e6).cbrt().to_bits()),
            37 => {
                let above = sample.single(-100.0, 100.0);
                u64::from(above.atan2(sample.single(-100.0, 100.0)).to_bits())
            }
            38 => sample.between(-1e9, 1e9).round().to_bits() ^ sample.between(-1e9, 1e9).floor().to_bits(),
            _ => (sample.between(-1e9, 1e9) % sample.between(-1e3, 1e3)).to_bits(),
        }
    }
}

pub fn run(function: u32, start: u64, count: u32) -> u64 {
    let mut sum = 0u64;
    for index in start..start + u64::from(count) {
        let mut sample = Sample(index.wrapping_mul(0x2545_f491_4f6c_dd1d) ^ u64::from(function) << 56);
        sum = sum.rotate_left(5) ^ Math::value(function % Math::COUNT, &mut sample);
    }
    sum
}
