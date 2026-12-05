pub struct Scroll {
    pub position: f64,
    pub velocity: f64,
    pub target: f64,
    pub extent: f64,
    section: f64,
    last: f64,
    touched: f64,
}

impl Scroll {
    const STIFFNESS: f64 = 120.0;
    const DAMPING: f64 = 22.0;
    const STEP: f64 = 0.001;
    const LONGEST: f64 = 0.064;
    const PAUSE: f64 = 0.14;
    const REST: f64 = 0.02;
    pub const UNIT: f64 = 1000.0;
    pub const SECOND: f64 = 1_000_000.0;

    pub const fn new() -> Scroll {
        Scroll {
            position: 0.0,
            velocity: 0.0,
            target: 0.0,
            extent: 0.0,
            section: 0.0,
            last: 0.0,
            touched: 0.0,
        }
    }

    pub fn size(&mut self, section: f64, count: f64) {
        let place = if self.section > 0.0 {
            self.target / self.section
        } else {
            0.0
        };
        self.section = section;
        self.extent = section * (count - 1.0).max(0.0);
        self.target = (place * section).clamp(0.0, self.extent);
        self.position = self.target;
        self.velocity = 0.0;
    }

    pub fn wheel(&mut self, delta: f64, now: f64) {
        self.target = (self.target + delta).clamp(0.0, self.extent);
        self.touched = now;
    }

    pub fn jump(&mut self, index: f64) {
        self.target = (index * self.section).clamp(0.0, self.extent);
        self.touched = 0.0;
    }

    fn snapped(&self) -> f64 {
        if self.section > 0.0 {
            (self.target / self.section + 0.5).floor() * self.section
        } else {
            self.target
        }
    }

    pub fn frame(&mut self, now: f64) -> f64 {
        let mut left = (now - self.last).clamp(0.0, Self::LONGEST);
        self.last = now;
        if now - self.touched > Self::PAUSE {
            self.target = self.snapped();
        }
        while left > 0.0 {
            let step = left.min(Self::STEP);
            let pull = Self::STIFFNESS * (self.target - self.position) - Self::DAMPING * self.velocity;
            self.velocity += pull * step;
            self.position += self.velocity * step;
            left -= step;
        }
        if self.resting() {
            self.position = self.target;
            self.velocity = 0.0;
        }
        self.position
    }

    pub fn resting(&self) -> bool {
        (self.target - self.position).abs() < Self::REST
            && self.velocity.abs() < Self::REST
            && self.target == self.snapped()
    }
}
