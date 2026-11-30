use std::f64::consts::PI;
use std::fmt;
use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Point {
    x: f64,
    y: f64,
}
impl Add for Point {
    type Output = Point;
    fn add(self, o: Point) -> Point {
        Point { x: self.x + o.x, y: self.y + o.y }
    }
}
impl Sub for Point {
    type Output = Point;
    fn sub(self, o: Point) -> Point {
        Point { x: self.x - o.x, y: self.y - o.y }
    }
}
impl Mul<f64> for Point {
    type Output = Point;
    fn mul(self, k: f64) -> Point {
        Point { x: self.x * k, y: self.y * k }
    }
}
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let precision = f.precision().unwrap_or(2);
        write!(f, "({:.*}, {:.*})", precision, self.x, precision, self.y)
    }
}
impl Point {
    fn cross(self, o: Point) -> f64 {
        self.x * o.y - self.y * o.x
    }
    fn dot(self, o: Point) -> f64 {
        self.x * o.x + self.y * o.y
    }
    fn length(self) -> f64 {
        self.x.hypot(self.y)
    }
    fn rotate(self, degrees: f64) -> Point {
        let (sin, cos) = degrees.to_radians().sin_cos();
        Point { x: self.x * cos - self.y * sin, y: self.x * sin + self.y * cos }
    }
}
trait Shape {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
    fn bounds(&self) -> (Point, Point);
    fn contains(&self, p: Point) -> bool;
    fn name(&self) -> String;
}
struct Circle {
    centre: Point,
    radius: f64,
}
struct Polygon {
    points: Vec<Point>,
}
impl Shape for Circle {
    fn area(&self) -> f64 {
        PI * self.radius.powi(2)
    }
    fn perimeter(&self) -> f64 {
        2.0 * PI * self.radius
    }
    fn bounds(&self) -> (Point, Point) {
        let r = Point { x: self.radius, y: self.radius };
        (self.centre - r, self.centre + r)
    }
    fn contains(&self, p: Point) -> bool {
        (p - self.centre).length() <= self.radius
    }
    fn name(&self) -> String {
        format!("circle r={}", self.radius)
    }
}
impl Polygon {
    fn edges(&self) -> impl Iterator<Item = (Point, Point)> + '_ {
        self.points.iter().copied().zip(self.points.iter().copied().cycle().skip(1))
    }
    fn centroid(&self) -> Point {
        let area = self.signed_area();
        let sum = self.edges().fold(Point { x: 0.0, y: 0.0 }, |acc, (a, b)| acc + (a + b) * a.cross(b));
        sum * (1.0 / (6.0 * area))
    }
    fn signed_area(&self) -> f64 {
        self.edges().map(|(a, b)| a.cross(b)).sum::<f64>() / 2.0
    }
    fn hull(mut points: Vec<Point>) -> Polygon {
        points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
        points.dedup();
        let mut hull: Vec<Point> = Vec::new();
        for pass in 0..2 {
            let start = hull.len();
            let ordered: Box<dyn Iterator<Item = &Point>> = if pass == 0 { Box::new(points.iter()) } else { Box::new(points.iter().rev()) };
            for p in ordered {
                while hull.len() >= start + 2 && (hull[hull.len() - 1] - hull[hull.len() - 2]).cross(*p - hull[hull.len() - 1]) <= 0.0 {
                    hull.pop();
                }
                hull.push(*p);
            }
            hull.pop();
        }
        Polygon { points: hull }
    }
    fn is_convex(&self) -> bool {
        let n = self.points.len();
        let signs: Vec<f64> = (0..n).map(|i| (self.points[(i + 1) % n] - self.points[i]).cross(self.points[(i + 2) % n] - self.points[(i + 1) % n])).filter(|c| c.abs() > 1e-12).map(f64::signum).collect();
        signs.windows(2).all(|w| w[0] == w[1])
    }
}
impl Shape for Polygon {
    fn area(&self) -> f64 {
        self.signed_area().abs()
    }
    fn perimeter(&self) -> f64 {
        self.edges().map(|(a, b)| (b - a).length()).sum()
    }
    fn bounds(&self) -> (Point, Point) {
        self.points.iter().fold((Point { x: f64::INFINITY, y: f64::INFINITY }, Point { x: f64::NEG_INFINITY, y: f64::NEG_INFINITY }), |(low, high), p| (Point { x: low.x.min(p.x), y: low.y.min(p.y) }, Point { x: high.x.max(p.x), y: high.y.max(p.y) }))
    }
    fn contains(&self, p: Point) -> bool {
        self.edges().filter(|(a, b)| (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x).count() % 2 == 1
    }
    fn name(&self) -> String {
        format!("{}-gon", self.points.len())
    }
}
fn segment_distance(p: Point, a: Point, b: Point) -> f64 {
    let ab = b - a;
    let t = if ab.dot(ab) == 0.0 { 0.0 } else { ((p - a).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0) };
    (p - (a + ab * t)).length()
}
fn intersection(a: (Point, Point), b: (Point, Point)) -> Option<Point> {
    let (r, s) = (a.1 - a.0, b.1 - b.0);
    let denominator = r.cross(s);
    if denominator.abs() < 1e-12 {
        return None;
    }
    let t = (b.0 - a.0).cross(s) / denominator;
    let u = (b.0 - a.0).cross(r) / denominator;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)).then(|| a.0 + r * t)
}

pub fn run(x: i32) -> String {
    let seed = x as f64;
    let cloud: Vec<Point> = (0..60).map(|i| { let a = i as f64 * 2.399963 + seed; Point { x: (a.cos() * (i as f64).sqrt() * 3.0 * 1e6).round() / 1e6, y: (a.sin() * (i as f64).sqrt() * 2.0 * 1e6).round() / 1e6 } }).collect();
    let hull = Polygon::hull(cloud.clone());
    let star = Polygon { points: (0..10).map(|i| Point { x: 0.0, y: if i % 2 == 0 { 5.0 } else { 2.0 } }.rotate(i as f64 * 36.0 + seed)).collect() };
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { centre: Point { x: 1.0, y: -1.0 }, radius: 2.5 + seed.abs() % 3.0 }),
        Box::new(Polygon { points: vec![Point { x: 0.0, y: 0.0 }, Point { x: 4.0, y: 0.0 }, Point { x: 4.0, y: 3.0 }] }),
        Box::new(Polygon { points: (0..6).map(|i| Point { x: 3.0, y: 0.0 }.rotate(i as f64 * 60.0 + seed)).collect() }),
        Box::new(Polygon { points: star.points.clone() }),
        Box::new(Polygon { points: hull.points.clone() }),
    ];
    let probes = [Point { x: 0.0, y: 0.0 }, Point { x: 1.0, y: 1.0 }, Point { x: 3.9, y: 2.9 }, Point { x: -6.0, y: 0.5 }, Point { x: 0.0, y: 4.9 }];
    let mut out = Vec::new();
    for shape in &shapes {
        let (low, high) = shape.bounds();
        out.push(format!("{:<14} area {:>10.4} perimeter {:>9.4} bounds {low:.3}–{high:.3} contains {:?}", shape.name(), shape.area(), shape.perimeter(), probes.iter().map(|p| shape.contains(*p) as u8).collect::<Vec<_>>()));
    }
    let mut by_area: Vec<&Box<dyn Shape>> = shapes.iter().collect();
    by_area.sort_by(|a, b| b.area().total_cmp(&a.area()));
    out.push(format!("largest first: {:?}", by_area.iter().map(|s| s.name()).collect::<Vec<_>>()));
    out.push(format!("hull of {} points has {} corners, centroid {:.4}, convex {}, star convex {}, star centroid {:.6}", cloud.len(), hull.points.len(), hull.centroid(), hull.is_convex(), star.is_convex(), star.centroid()));
    out.push(format!("inside hull: {} of {}; farthest {:.3}", cloud.iter().filter(|p| hull.contains(**p)).count(), cloud.len(), cloud.iter().map(|p| p.length()).fold(0.0, f64::max)));
    let a = (Point { x: 0.0, y: 0.0 }, Point { x: 4.0, y: 4.0 + seed % 2.0 });
    let b = (Point { x: 0.0, y: 4.0 }, Point { x: 4.0, y: 0.0 });
    out.push(format!("intersection {:?} parallel {:?} apart {:?}", intersection(a, b).map(|p| format!("{p:.5}")), intersection(a, (a.0 + Point { x: 1.0, y: 0.0 }, a.1 + Point { x: 1.0, y: 0.0 })), intersection(a, (Point { x: 9.0, y: 0.0 }, Point { x: 9.0, y: 1.0 }))));
    out.push(format!("distances {:?}", probes.iter().map(|p| format!("{:.5}", segment_distance(*p, b.0, b.1))).collect::<Vec<_>>()));
    let angles: Vec<String> = [0.0, 30.0, 45.0, 90.0, 180.0, 270.0, 360.0, -45.0, 1e6].iter().map(|d| format!("{}", Point { x: 1.0, y: 0.0 }.rotate(*d + seed))).collect();
    out.push(angles.join(" "));
    let closest = cloud.iter().enumerate().flat_map(|(i, a)| cloud[i + 1..].iter().map(move |b| ((*a - *b).length(), *a, *b))).min_by(|l, r| l.0.total_cmp(&r.0));
    out.push(format!("closest pair {:?}", closest.map(|(d, a, b)| format!("{d:.6} {a:.3} {b:.3}"))));
    out.join("\n")
}
