use std::fmt::{self, Write};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Colour {
    r: u8,
    g: u8,
    b: u8,
    alpha: f32,
}
#[derive(Debug, PartialEq)]
enum ColourError {
    Length(usize),
    Digit(char),
    Unknown(String),
    Component(String),
}
impl FromStr for Colour {
    type Err = ColourError;
    fn from_str(text: &str) -> Result<Colour, ColourError> {
        let text = text.trim().to_ascii_lowercase();
        if let Some(hex) = text.strip_prefix('#') {
            let digits: Vec<u8> = hex.chars().map(|c| c.to_digit(16).map(|d| d as u8).ok_or(ColourError::Digit(c))).collect::<Result<_, _>>()?;
            return match digits.as_slice() {
                [r, g, b] => Ok(Colour { r: r * 17, g: g * 17, b: b * 17, alpha: 1.0 }),
                [r, g, b, a] => Ok(Colour { r: r * 17, g: g * 17, b: b * 17, alpha: (*a * 17) as f32 / 255.0 }),
                [r1, r2, g1, g2, b1, b2] => Ok(Colour { r: r1 * 16 + r2, g: g1 * 16 + g2, b: b1 * 16 + b2, alpha: 1.0 }),
                [r1, r2, g1, g2, b1, b2, a1, a2] => Ok(Colour { r: r1 * 16 + r2, g: g1 * 16 + g2, b: b1 * 16 + b2, alpha: (a1 * 16 + a2) as f32 / 255.0 }),
                other => Err(ColourError::Length(other.len())),
            };
        }
        if let Some(inner) = text.strip_prefix("rgb(").or_else(|| text.strip_prefix("rgba(")).and_then(|t| t.strip_suffix(')')) {
            let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
            let component = |part: &str| -> Result<u8, ColourError> {
                match part.strip_suffix('%') {
                    Some(percent) => percent.parse::<f32>().map(|p| (p.clamp(0.0, 100.0) * 2.55).round() as u8),
                    None => part.parse::<f32>().map(|v| v.clamp(0.0, 255.0).round() as u8),
                }
                .map_err(|_| ColourError::Component(part.to_string()))
            };
            return match parts.as_slice() {
                [r, g, b] => Ok(Colour { r: component(r)?, g: component(g)?, b: component(b)?, alpha: 1.0 }),
                [r, g, b, a] => Ok(Colour { r: component(r)?, g: component(g)?, b: component(b)?, alpha: a.parse::<f32>().map_err(|_| ColourError::Component(a.to_string()))?.clamp(0.0, 1.0) }),
                other => Err(ColourError::Length(other.len())),
            };
        }
        match text.as_str() {
            "black" => Ok(Colour::rgb(0, 0, 0)),
            "white" => Ok(Colour::rgb(255, 255, 255)),
            "red" => Ok(Colour::rgb(255, 0, 0)),
            "rebeccapurple" => Ok(Colour::rgb(102, 51, 153)),
            "transparent" => Ok(Colour { r: 0, g: 0, b: 0, alpha: 0.0 }),
            other => Err(ColourError::Unknown(other.to_string())),
        }
    }
}
impl fmt::Display for Colour {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.alpha >= 1.0 { write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b) } else { write!(f, "rgba({}, {}, {}, {:.2})", self.r, self.g, self.b, self.alpha) }
    }
}
impl Colour {
    fn rgb(r: u8, g: u8, b: u8) -> Colour {
        Colour { r, g, b, alpha: 1.0 }
    }
    fn hsl(self) -> (f32, f32, f32) {
        let [r, g, b] = [self.r, self.g, self.b].map(|c| c as f32 / 255.0);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let lightness = (max + min) / 2.0;
        if max == min {
            return (0.0, 0.0, lightness);
        }
        let delta = max - min;
        let saturation = if lightness > 0.5 { delta / (2.0 - max - min) } else { delta / (max + min) };
        let hue = if max == r { (g - b) / delta + if g < b { 6.0 } else { 0.0 } } else if max == g { (b - r) / delta + 2.0 } else { (r - g) / delta + 4.0 };
        (hue * 60.0, saturation, lightness)
    }
    fn from_hsl(hue: f32, saturation: f32, lightness: f32) -> Colour {
        let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
        let sector = hue.rem_euclid(360.0) / 60.0;
        let x = chroma * (1.0 - (sector % 2.0 - 1.0).abs());
        let (r, g, b) = match sector as u32 {
            0 => (chroma, x, 0.0),
            1 => (x, chroma, 0.0),
            2 => (0.0, chroma, x),
            3 => (0.0, x, chroma),
            4 => (x, 0.0, chroma),
            _ => (chroma, 0.0, x),
        };
        let m = lightness - chroma / 2.0;
        Colour::rgb(((r + m) * 255.0).round() as u8, ((g + m) * 255.0).round() as u8, ((b + m) * 255.0).round() as u8)
    }
    fn luminance(self) -> f64 {
        let linear = |c: u8| {
            let v = c as f64 / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * linear(self.r) + 0.7152 * linear(self.g) + 0.0722 * linear(self.b)
    }
    fn contrast(self, other: Colour) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    fn mix(self, other: Colour, t: f32) -> Colour {
        let blend = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        Colour { r: blend(self.r, other.r), g: blend(self.g, other.g), b: blend(self.b, other.b), alpha: self.alpha + (other.alpha - self.alpha) * t }
    }
}
struct Chart {
    title: String,
    series: Vec<(String, f64)>,
    width: f64,
    height: f64,
}
impl Chart {
    fn nice_step(range: f64) -> f64 {
        let rough = range / 5.0;
        let magnitude = 10f64.powf(rough.log10().floor());
        let fraction = rough / magnitude;
        magnitude * if fraction < 1.5 { 1.0 } else if fraction < 3.0 { 2.0 } else if fraction < 7.0 { 5.0 } else { 10.0 }
    }
    fn bars(&self) -> String {
        let (left, bottom, top) = (60.0, self.height - 40.0, 30.0);
        let maximum = self.series.iter().map(|(_, v)| *v).fold(0.0, f64::max).max(f64::MIN_POSITIVE);
        let step = Self::nice_step(maximum);
        let ceiling = (maximum / step).ceil() * step;
        let slot = (self.width - left - 20.0) / self.series.len().max(1) as f64;
        let mut svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\">\n<title>{}</title>\n", self.width, self.height, self.title.replace('&', "&amp;").replace('<', "&lt;"));
        let mut tick = 0.0;
        while tick <= ceiling + step / 2.0 {
            let y = bottom - (bottom - top) * tick / ceiling;
            let _ = writeln!(svg, "<line x1=\"{left}\" y1=\"{y:.1}\" x2=\"{}\" y2=\"{y:.1}\" stroke=\"#ddd\"/><text x=\"{:.0}\" y=\"{:.1}\" text-anchor=\"end\">{tick}</text>", self.width - 20.0, left - 6.0, y + 4.0);
            tick += step;
        }
        for (i, (label, value)) in self.series.iter().enumerate() {
            let bar_height = (bottom - top) * value / ceiling;
            let colour = Colour::from_hsl(i as f32 * 360.0 / self.series.len() as f32, 0.65, 0.5);
            let x = left + slot * i as f64 + slot * 0.15;
            let _ = writeln!(svg, "<rect x=\"{x:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{bar_height:.2}\" fill=\"{colour}\"><title>{label}: {value}</title></rect>", bottom - bar_height, slot * 0.7);
            let _ = writeln!(svg, "<text x=\"{:.2}\" y=\"{:.0}\" text-anchor=\"middle\">{}</text>", x + slot * 0.35, bottom + 16.0, label.chars().take(8).collect::<String>());
        }
        svg + "</svg>"
    }
    fn line(&self) -> String {
        let (minimum, maximum) = self.series.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), (_, v)| (lo.min(*v), hi.max(*v)));
        let span = (maximum - minimum).max(1e-9);
        let points: Vec<String> = self.series.iter().enumerate().map(|(i, (_, v))| format!("{:.1},{:.1}", 10.0 + (self.width - 20.0) * i as f64 / (self.series.len().max(2) - 1) as f64, self.height - 10.0 - (self.height - 20.0) * (v - minimum) / span)).collect();
        format!("<polyline fill=\"none\" stroke=\"{}\" points=\"{}\"/><!-- {minimum:e} … {maximum:e} -->", Colour::rgb(30, 100, 200).mix(Colour::rgb(200, 30, 30), 0.25), points.join(" "))
    }
}

pub fn run(x: i32) -> String {
    match x.rem_euclid(4) {
        0 => ["#fff", "#000000", "#1e90ff", "#1E90FF80", "#abcd", "rgb(255, 99, 71)", "rgba(10,20,30,0.5)", "rgb(100%, 50%, 0%)", "RebeccaPurple", " white ", "transparent", "#12", "#ggg", "rgb(1,2)", "rgb(a,b,c)", "blue-ish", "", "rgba(300, -5, 12.6, 7)"]
            .iter()
            .map(|text| match text.parse::<Colour>() {
                Ok(colour) => {
                    let (h, s, l) = colour.hsl();
                    let back = Colour::from_hsl(h, s, l);
                    format!("{text:?} = {colour} hsl({h:.1}, {:.1}%, {:.1}%) back {back} luminance {:.4} contrast on white {:.2}", s * 100.0, l * 100.0, colour.luminance(), colour.contrast(Colour::rgb(255, 255, 255)))
                }
                Err(error) => format!("{text:?} ! {error:?}"),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        1 => {
            let months = ["Jan", "Feb", "März", "Apr", "Mai", "Juni", "Juli", "Aug", "Sept", "Okt", "Nov", "Dezember & <Rest>"];
            let series = months.iter().enumerate().map(|(i, m)| (m.to_string(), ((i as f64 * 1.3 + x as f64).sin() + 1.2) * 1234.5)).collect();
            Chart { title: "Umsatz <2024> & Prognose".into(), series, width: 640.0, height: 320.0 }.bars()
        }
        2 => {
            let series = (0..80).map(|i| (i.to_string(), ((i + x) as f64 * 0.21).cos() * 50.0 + i as f64 * 0.75)).collect();
            Chart { title: String::new(), series, width: 400.0, height: 120.0 }.line()
        }
        _ => {
            let mut out = String::new();
            for step in 0..=24 {
                let hue = step as f32 * 15.0 + x as f32;
                let colour = Colour::from_hsl(hue, 0.8, 0.45);
                let text_colour = if colour.contrast(Colour::rgb(255, 255, 255)) >= 4.5 { "white" } else { "black" };
                let _ = writeln!(out, "<span style=\"background:{colour};color:{text_colour}\">{hue:>6.1}° {:>5.2}</span> {}", colour.contrast(Colour::rgb(0, 0, 0)), colour.mix(Colour::rgb(255, 255, 255), step as f32 / 24.0));
            }
            let _ = writeln!(out, "{:?}", [0.5, 5.0, 12.0, 99.0, 100.0, 1234.0, 0.012].map(Chart::nice_step));
            out
        }
    }
}
