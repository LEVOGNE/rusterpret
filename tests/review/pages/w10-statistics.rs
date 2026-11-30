use std::collections::BTreeMap;
use std::fmt::Write;

#[derive(Debug, Clone, PartialEq)]
struct Summary {
    count: usize,
    mean: f64,
    median: f64,
    modes: Vec<f64>,
    variance: f64,
    deviation: f64,
    minimum: f64,
    maximum: f64,
    quartiles: (f64, f64, f64),
    skewness: f64,
}
struct Series {
    values: Vec<f64>,
}
impl Series {
    fn generate(seed: u32, count: usize, kind: u32) -> Series {
        let mut state = seed.wrapping_mul(2654435761).wrapping_add(17);
        let mut uniform = move || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 8) as f64 / (1u32 << 24) as f64
        };
        let values = (0..count)
            .map(|i| match kind {
                0 => (uniform() * 1000.0).round() / 10.0,
                1 => (0..12).map(|_| uniform()).sum::<f64>() * 10.0 - 10.0,
                2 => -(1.0 - uniform()).ln() * 25.0,
                3 => (i as f64 * 0.7).sin() * 50.0 + uniform() * 5.0 + i as f64 * 0.3,
                _ => (uniform() * 6.0).floor() + 1.0,
            })
            .collect();
        Series { values }
    }
    fn sorted(&self) -> Vec<f64> {
        let mut sorted = self.values.clone();
        sorted.sort_by(f64::total_cmp);
        sorted
    }
    fn percentile(sorted: &[f64], p: f64) -> f64 {
        if sorted.is_empty() {
            return f64::NAN;
        }
        let rank = p / 100.0 * (sorted.len() - 1) as f64;
        let (low, high) = (rank.floor() as usize, rank.ceil() as usize);
        sorted[low] + (sorted[high] - sorted[low]) * (rank - low as f64)
    }
    fn summary(&self) -> Option<Summary> {
        let sorted = self.sorted();
        let count = sorted.len();
        if count == 0 {
            return None;
        }
        let mean = sorted.iter().sum::<f64>() / count as f64;
        let variance = sorted.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (count.max(2) - 1) as f64;
        let deviation = variance.sqrt();
        let mut frequency: BTreeMap<i64, usize> = BTreeMap::new();
        for value in &sorted {
            *frequency.entry((value * 10.0).round() as i64).or_default() += 1;
        }
        let top = frequency.values().copied().max().unwrap_or(0);
        let modes = frequency.iter().filter(|(_, n)| **n == top && top > 1).map(|(k, _)| *k as f64 / 10.0).take(3).collect();
        let skewness = if deviation > 0.0 { sorted.iter().map(|v| ((v - mean) / deviation).powi(3)).sum::<f64>() / count as f64 } else { 0.0 };
        Some(Summary {
            count,
            mean,
            median: Self::percentile(&sorted, 50.0),
            modes,
            variance,
            deviation,
            minimum: sorted[0],
            maximum: sorted[count - 1],
            quartiles: (Self::percentile(&sorted, 25.0), Self::percentile(&sorted, 50.0), Self::percentile(&sorted, 75.0)),
            skewness,
        })
    }
    fn histogram(&self, bins: usize) -> String {
        let Some(summary) = self.summary() else { return "no data".to_string() };
        let width = ((summary.maximum - summary.minimum) / bins as f64).max(f64::EPSILON);
        let mut counts = vec![0usize; bins];
        for value in &self.values {
            counts[(((value - summary.minimum) / width) as usize).min(bins - 1)] += 1;
        }
        let tallest = counts.iter().copied().max().unwrap_or(1).max(1);
        let mut out = String::new();
        for (i, count) in counts.iter().enumerate() {
            let from = summary.minimum + width * i as f64;
            let bar = "█".repeat(count * 40 / tallest);
            let _ = writeln!(out, "{from:>8.2} – {:>8.2} │{bar:<40}│ {count:>4} {:>5.1}%", from + width, *count as f64 * 100.0 / self.values.len() as f64);
        }
        out
    }
    fn regression(&self) -> (f64, f64, f64) {
        let n = self.values.len() as f64;
        let mean_x = (n - 1.0) / 2.0;
        let mean_y = self.values.iter().sum::<f64>() / n;
        let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
        for (i, y) in self.values.iter().enumerate() {
            let dx = i as f64 - mean_x;
            sxy += dx * (y - mean_y);
            sxx += dx * dx;
            syy += (y - mean_y).powi(2);
        }
        let slope = sxy / sxx;
        (slope, mean_y - slope * mean_x, sxy / (sxx * syy).sqrt())
    }
    fn moving_average(&self, window: usize) -> Vec<f64> {
        self.values.windows(window).map(|w| w.iter().sum::<f64>() / window as f64).collect()
    }
    fn z_scores(&self) -> Vec<f64> {
        match self.summary() {
            Some(s) if s.deviation > 0.0 => self.values.iter().map(|v| (v - s.mean) / s.deviation).collect(),
            _ => vec![0.0; self.values.len()],
        }
    }
}

pub fn run(x: i32) -> String {
    let kind = x.rem_euclid(5) as u32;
    let count = [0, 1, 2, 5, 50, 500, 2000][(x / 5).rem_euclid(7) as usize];
    let series = Series::generate(x as u32, count, kind);
    let mut out = String::new();
    let _ = writeln!(out, "kind {kind}, {count} values");
    match series.summary() {
        None => out.push_str("no summary\n"),
        Some(s) => {
            let _ = writeln!(out, "mean {:.4} median {:.4} modes {:?} variance {:.6} deviation {:.6}", s.mean, s.median, s.modes, s.variance, s.deviation);
            let _ = writeln!(out, "min {} max {} quartiles {:.3?} skewness {:+.5e}", s.minimum, s.maximum, s.quartiles, s.skewness);
            let _ = writeln!(out, "exact: {:?}", s);
        }
    }
    if count > 2 {
        out.push_str(&series.histogram(8));
        let (slope, intercept, r) = series.regression();
        let _ = writeln!(out, "y = {slope:.6}·x {intercept:+.6}, r = {r:.6}, r² = {:.4}%", r * r * 100.0);
        let smooth = series.moving_average(3.min(count));
        let _ = writeln!(out, "moving average: {} values, first {:.3?}, last {:.3?}", smooth.len(), smooth.first(), smooth.last());
        let scores = series.z_scores();
        let outliers: Vec<String> = scores.iter().enumerate().filter(|(_, z)| z.abs() > 2.5).take(8).map(|(i, z)| format!("#{i}: {z:+.2}")).collect();
        let _ = writeln!(out, "outliers: {outliers:?}");
        let sorted = series.sorted();
        let percentiles: Vec<String> = [1.0, 5.0, 10.0, 90.0, 95.0, 99.0, 99.9].iter().map(|p| format!("p{p}={:.2}", Series::percentile(&sorted, *p))).collect();
        let _ = writeln!(out, "{}", percentiles.join(" "));
        let geometric = (sorted.iter().filter(|v| **v > 0.0).map(|v| v.ln()).sum::<f64>() / sorted.iter().filter(|v| **v > 0.0).count().max(1) as f64).exp();
        let harmonic = sorted.iter().filter(|v| **v > 0.0).count() as f64 / sorted.iter().filter(|v| **v > 0.0).map(|v| 1.0 / v).sum::<f64>();
        let _ = writeln!(out, "geometric {geometric:.5} harmonic {harmonic:.5} range {:.3} sum {:e} product-sign {}", sorted[count - 1] - sorted[0], sorted.iter().sum::<f64>(), sorted.iter().map(|v| v.signum()).product::<f64>());
    }
    out
}
