use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
struct Product {
    sku: &'static str,
    name: &'static str,
    cents: i64,
    category: Category,
    weight_grams: u32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Category {
    Book,
    Stationery,
    Food,
    Digital,
}
#[derive(Debug, Clone)]
struct Line {
    product: Rc<Product>,
    quantity: u32,
}
#[derive(Debug, Clone, PartialEq)]
struct Discount {
    label: String,
    cents: i64,
}
trait Rule {
    fn name(&self) -> String;
    fn apply(&self, cart: &Cart) -> Option<Discount>;
    fn priority(&self) -> u8 {
        10
    }
}
struct Percentage {
    category: Category,
    percent: i64,
}
struct BuyNGetOne {
    sku: &'static str,
    n: u32,
}
struct Threshold {
    over_cents: i64,
    off_cents: i64,
}
struct Coupon {
    code: &'static str,
    used: Rc<RefCell<Vec<String>>>,
}
impl Rule for Percentage {
    fn name(&self) -> String {
        format!("{}% off {:?}", self.percent, self.category)
    }
    fn apply(&self, cart: &Cart) -> Option<Discount> {
        let base: i64 = cart.lines.iter().filter(|l| l.product.category == self.category).map(Line::total).sum();
        (base > 0).then(|| Discount { label: self.name(), cents: (base * self.percent + 50) / 100 })
    }
}
impl Rule for BuyNGetOne {
    fn name(&self) -> String {
        format!("buy {} {} get one free", self.n, self.sku)
    }
    fn apply(&self, cart: &Cart) -> Option<Discount> {
        let line = cart.lines.iter().find(|l| l.product.sku == self.sku)?;
        let free = line.quantity / (self.n + 1);
        (free > 0).then(|| Discount { label: self.name(), cents: free as i64 * line.product.cents })
    }
    fn priority(&self) -> u8 {
        5
    }
}
impl Rule for Threshold {
    fn name(&self) -> String {
        format!("{} off over {}", Money(self.off_cents), Money(self.over_cents))
    }
    fn apply(&self, cart: &Cart) -> Option<Discount> {
        (cart.subtotal() >= self.over_cents).then(|| Discount { label: self.name(), cents: self.off_cents })
    }
    fn priority(&self) -> u8 {
        20
    }
}
impl Rule for Coupon {
    fn name(&self) -> String {
        format!("coupon {}", self.code)
    }
    fn apply(&self, cart: &Cart) -> Option<Discount> {
        if self.used.borrow().iter().any(|c| c == self.code) {
            return None;
        }
        self.used.borrow_mut().push(self.code.to_string());
        Some(Discount { label: self.name(), cents: cart.subtotal().min(500) })
    }
    fn priority(&self) -> u8 {
        1
    }
}
struct Money(i64);
impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&format!("{}{},{:02} €", if self.0 < 0 { "-" } else { "" }, self.0.abs() / 100, self.0.abs() % 100))
    }
}
impl Line {
    fn total(&self) -> i64 {
        self.product.cents * self.quantity as i64
    }
}
#[derive(Default)]
struct Cart {
    lines: Vec<Line>,
    rules: Vec<Box<dyn Rule>>,
    log: Rc<RefCell<Vec<String>>>,
}
#[derive(Debug, PartialEq)]
enum CartError {
    UnknownSku(String),
    TooMany { sku: &'static str, wanted: u32, limit: u32 },
    NotInCart(&'static str),
}
impl Cart {
    fn add(&mut self, catalog: &BTreeMap<&str, Rc<Product>>, sku: &str, quantity: u32) -> Result<u32, CartError> {
        let product = catalog.get(sku).ok_or_else(|| CartError::UnknownSku(sku.to_string()))?;
        let existing = self.lines.iter_mut().find(|l| l.product.sku == product.sku);
        let wanted = existing.as_ref().map_or(0, |l| l.quantity) + quantity;
        let limit = if product.category == Category::Digital { 1 } else { 20 };
        if wanted > limit {
            return Err(CartError::TooMany { sku: product.sku, wanted, limit });
        }
        match existing {
            Some(line) => line.quantity = wanted,
            None => self.lines.push(Line { product: Rc::clone(product), quantity }),
        }
        self.log.borrow_mut().push(format!("added {quantity} × {sku}"));
        Ok(wanted)
    }
    fn remove(&mut self, sku: &'static str) -> Result<Line, CartError> {
        let at = self.lines.iter().position(|l| l.product.sku == sku).ok_or(CartError::NotInCart(sku))?;
        self.log.borrow_mut().push(format!("removed {sku}"));
        Ok(self.lines.remove(at))
    }
    fn subtotal(&self) -> i64 {
        self.lines.iter().map(Line::total).sum()
    }
    fn shipping(&self) -> i64 {
        let grams: u32 = self.lines.iter().map(|l| l.product.weight_grams * l.quantity).sum();
        match grams {
            0 => 0,
            1..=500 => 195,
            501..=2000 => 495,
            2001..=10_000 => 695,
            _ => 695 + (grams as i64 - 10_000).div_euclid(5000) * 300,
        }
    }
    fn discounts(&self) -> Vec<Discount> {
        let mut rules: Vec<&Box<dyn Rule>> = self.rules.iter().collect();
        rules.sort_by_key(|r| r.priority());
        let mut left = self.subtotal();
        rules
            .into_iter()
            .filter_map(|rule| rule.apply(self))
            .map(|mut discount| {
                discount.cents = discount.cents.min(left);
                left -= discount.cents;
                discount
            })
            .filter(|d| d.cents > 0)
            .collect()
    }
    fn receipt(&self) -> String {
        let mut out = String::new();
        let mut by_category: BTreeMap<Category, Vec<&Line>> = BTreeMap::new();
        for line in &self.lines {
            by_category.entry(line.product.category).or_default().push(line);
        }
        for (category, lines) in &by_category {
            out.push_str(&format!("── {category:?} ──\n"));
            for line in lines {
                out.push_str(&format!("{:>3} × {:<32.32}{:>12}{:>12}\n", line.quantity, line.product.name, Money(line.product.cents), Money(line.total())));
            }
        }
        let discounts = self.discounts();
        let off: i64 = discounts.iter().map(|d| d.cents).sum();
        out.push_str(&format!("{:<50}{:>12}\n", "Zwischensumme", Money(self.subtotal())));
        for discount in &discounts {
            out.push_str(&format!("{:<50}{:>12}\n", discount.label, Money(-discount.cents)));
        }
        out.push_str(&format!("{:<50}{:>12}\n{:<50}{:>12}\n", "Versand", Money(self.shipping()), "Summe", Money(self.subtotal() - off + self.shipping())));
        out.push_str(&format!("references to the first product: {}\n", self.lines.first().map_or(0, |l| Rc::strong_count(&l.product))));
        out
    }
}

pub fn run(x: i32) -> String {
    let catalog: BTreeMap<&str, Rc<Product>> = [
        Product { sku: "B-001", name: "Die Kunst des Programmierens in Rust — Band 1", cents: 4990, category: Category::Book, weight_grams: 1200 },
        Product { sku: "B-002", name: "Taschenbuch", cents: 1295, category: Category::Book, weight_grams: 300 },
        Product { sku: "S-010", name: "Füllfederhalter", cents: 2450, category: Category::Stationery, weight_grams: 45 },
        Product { sku: "S-011", name: "Tintenpatronen (6er)", cents: 349, category: Category::Stationery, weight_grams: 20 },
        Product { sku: "F-100", name: "Espresso 1 kg", cents: 1899, category: Category::Food, weight_grams: 1000 },
        Product { sku: "D-777", name: "E-Book-Lizenz", cents: 999, category: Category::Digital, weight_grams: 0 },
    ]
    .into_iter()
    .map(|p| (p.sku, Rc::new(p)))
    .collect();
    let used = Rc::new(RefCell::new(Vec::new()));
    let mut cart = Cart::default();
    cart.rules.push(Box::new(Threshold { over_cents: 10_000, off_cents: 1000 }));
    cart.rules.push(Box::new(Percentage { category: Category::Book, percent: 10 + x.rem_euclid(3) as i64 * 5 }));
    cart.rules.push(Box::new(BuyNGetOne { sku: "S-011", n: 3 }));
    cart.rules.push(Box::new(Coupon { code: "WELCOME5", used: Rc::clone(&used) }));
    let steps: Vec<(&str, u32)> = match x.rem_euclid(5) {
        0 => vec![("B-001", 1), ("S-011", 8), ("F-100", 2), ("D-777", 1)],
        1 => vec![("S-011", 4), ("S-011", 4), ("X-999", 1), ("D-777", 2), ("B-002", 21)],
        2 => vec![("B-001", 3), ("B-002", 5), ("F-100", 12), ("S-010", 1)],
        3 => vec![("D-777", 1)],
        _ => vec![],
    };
    let mut out = String::new();
    for (sku, quantity) in steps {
        out.push_str(&format!("{sku} × {quantity}: {:?}\n", cart.add(&catalog, sku, quantity)));
    }
    out.push_str(&cart.receipt());
    out.push_str(&format!("second receipt (coupon used: {:?}):\n{}", used.borrow(), cart.receipt()));
    out.push_str(&format!("{:?} {:?}\n", cart.remove("S-011").map(|l| l.quantity), cart.remove("S-011").map(|l| l.quantity)));
    out.push_str(&format!("{}log: {:?}", cart.receipt(), cart.log.borrow()));
    out
}
