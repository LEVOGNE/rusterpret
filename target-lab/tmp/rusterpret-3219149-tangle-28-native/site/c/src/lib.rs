pub struct Point {
    x: i32,
    y: i64,
    z: [u8; 3],
}

impl Point {
    pub fn new(x: i32) -> Point {
        Point { x, y: 1000, z: [1, 2, 3] }
    }
}

pub fn sum(point: &Point) -> i64 {
    i64::from(point.x) + point.y + i64::from(point.z[2])
}
