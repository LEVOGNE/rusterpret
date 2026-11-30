use std::collections::{BTreeMap, VecDeque};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum OrderState {
    Cart,
    Placed,
    Paid,
    Packed,
    Shipped,
    Delivered,
    Cancelled,
    Refunded,
}
#[derive(Debug, Clone, PartialEq)]
enum Event {
    AddItem { name: &'static str, cents: i64 },
    RemoveItem(&'static str),
    Place,
    Pay(i64),
    Pack,
    Ship { tracking: String },
    Deliver,
    Cancel(&'static str),
    Refund,
}
#[derive(Debug, PartialEq)]
enum Rejection {
    NotAllowed { state: OrderState, event: &'static str },
    EmptyCart,
    WrongAmount { expected: i64, given: i64 },
    UnknownItem(&'static str),
}
impl fmt::Display for Rejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Rejection::NotAllowed { state, event } => write!(f, "{event} is not possible while the order is {state:?}"),
            Rejection::EmptyCart => write!(f, "an empty cart cannot be ordered"),
            Rejection::WrongAmount { expected, given } => write!(f, "expected {}.{:02}, got {}.{:02}", expected / 100, expected % 100, given / 100, given % 100),
            Rejection::UnknownItem(name) => write!(f, "there is no {name} in the cart"),
        }
    }
}
#[derive(Debug)]
struct Order {
    state: OrderState,
    items: Vec<(&'static str, i64)>,
    paid: i64,
    tracking: Option<String>,
    history: Vec<(OrderState, OrderState, &'static str)>,
}
impl Event {
    fn name(&self) -> &'static str {
        match self {
            Event::AddItem { .. } => "adding an item",
            Event::RemoveItem(_) => "removing an item",
            Event::Place => "placing",
            Event::Pay(_) => "paying",
            Event::Pack => "packing",
            Event::Ship { .. } => "shipping",
            Event::Deliver => "delivering",
            Event::Cancel(_) => "cancelling",
            Event::Refund => "refunding",
        }
    }
}
impl Order {
    fn total(&self) -> i64 {
        self.items.iter().map(|(_, cents)| cents).sum()
    }
    fn apply(&mut self, event: Event) -> Result<OrderState, Rejection> {
        use OrderState::*;
        let name = event.name();
        let next = match (self.state, event) {
            (Cart, Event::AddItem { name, cents }) => {
                self.items.push((name, cents));
                Cart
            }
            (Cart, Event::RemoveItem(name)) => {
                let at = self.items.iter().position(|(n, _)| *n == name).ok_or(Rejection::UnknownItem(name))?;
                self.items.remove(at);
                Cart
            }
            (Cart, Event::Place) if self.items.is_empty() => return Err(Rejection::EmptyCart),
            (Cart, Event::Place) => Placed,
            (Placed, Event::Pay(given)) if given != self.total() => return Err(Rejection::WrongAmount { expected: self.total(), given }),
            (Placed, Event::Pay(given)) => {
                self.paid = given;
                Paid
            }
            (Paid, Event::Pack) => Packed,
            (Packed, Event::Ship { tracking }) => {
                self.tracking = Some(tracking);
                Shipped
            }
            (Shipped, Event::Deliver) => Delivered,
            (Cart | Placed, Event::Cancel(_)) => Cancelled,
            (Paid | Packed, Event::Cancel(_)) | (Delivered, Event::Refund) => {
                self.paid = 0;
                Refunded
            }
            (state, _) => return Err(Rejection::NotAllowed { state, event: name }),
        };
        if next != self.state {
            self.history.push((self.state, next, name));
            self.state = next;
        }
        Ok(next)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Lex {
    Start,
    Integer,
    Fraction,
    Exponent,
    ExponentDigits,
    Word,
    Text,
    Escape,
    Done,
    Error,
}
struct Scanner;
impl Scanner {
    fn step(state: Lex, c: char) -> Lex {
        use Lex::*;
        match (state, c) {
            (Start, '0'..='9') | (Integer, '0'..='9') => Integer,
            (Start, '-') => Integer,
            (Integer, '.') => Fraction,
            (Fraction, '0'..='9') => Fraction,
            (Integer | Fraction, 'e' | 'E') => Exponent,
            (Exponent, '+' | '-' | '0'..='9') | (ExponentDigits, '0'..='9') => ExponentDigits,
            (Start | Word, c) if c.is_alphabetic() || c == '_' => Word,
            (Word, '0'..='9') => Word,
            (Start, '"') => Text,
            (Text, '\\') => Escape,
            (Escape, _) => Text,
            (Text, '"') => Done,
            (Text, _) => Text,
            _ => Error,
        }
    }
    fn classify(token: &str) -> (Lex, Vec<Lex>) {
        let mut trace = vec![Lex::Start];
        let mut state = Lex::Start;
        for c in token.chars() {
            state = Self::step(state, c);
            if trace.last() != Some(&state) {
                trace.push(state);
            }
            if state == Lex::Error {
                break;
            }
        }
        (state, trace)
    }
}
trait Light: fmt::Debug {
    fn next(self: Box<Self>, waiting: usize) -> Box<dyn Light>;
    fn seconds(&self) -> u32;
    fn colour(&self) -> &'static str;
}
#[derive(Debug)]
struct Red(u32);
#[derive(Debug)]
struct RedAmber;
#[derive(Debug)]
struct Green {
    extended: bool,
}
#[derive(Debug)]
struct Amber;
impl Light for Red {
    fn next(self: Box<Self>, waiting: usize) -> Box<dyn Light> {
        if waiting == 0 && self.0 < 2 { Box::new(Red(self.0 + 1)) } else { Box::new(RedAmber) }
    }
    fn seconds(&self) -> u32 {
        30 - self.0 * 10
    }
    fn colour(&self) -> &'static str {
        "red"
    }
}
impl Light for RedAmber {
    fn next(self: Box<Self>, _: usize) -> Box<dyn Light> {
        Box::new(Green { extended: false })
    }
    fn seconds(&self) -> u32 {
        2
    }
    fn colour(&self) -> &'static str {
        "red+amber"
    }
}
impl Light for Green {
    fn next(self: Box<Self>, waiting: usize) -> Box<dyn Light> {
        if waiting > 5 && !self.extended { Box::new(Green { extended: true }) } else { Box::new(Amber) }
    }
    fn seconds(&self) -> u32 {
        if self.extended { 15 } else { 25 }
    }
    fn colour(&self) -> &'static str {
        "green"
    }
}
impl Light for Amber {
    fn next(self: Box<Self>, _: usize) -> Box<dyn Light> {
        Box::new(Red(0))
    }
    fn seconds(&self) -> u32 {
        3
    }
    fn colour(&self) -> &'static str {
        "amber"
    }
}

pub fn run(x: i32) -> String {
    let scripts: [Vec<Event>; 6] = [
        vec![Event::AddItem { name: "pen", cents: 1299 }, Event::AddItem { name: "ink", cents: 349 }, Event::Place, Event::Pay(1648), Event::Pack, Event::Ship { tracking: format!("DE{:09}", x) }, Event::Deliver, Event::Refund],
        vec![Event::Place, Event::AddItem { name: "book", cents: 4490 }, Event::RemoveItem("pen"), Event::Place, Event::Pay(4000), Event::Pay(4490), Event::Cancel("changed my mind"), Event::Deliver],
        vec![Event::AddItem { name: "a", cents: 1 }, Event::RemoveItem("a"), Event::Place, Event::Cancel("empty"), Event::AddItem { name: "b", cents: 2 }],
        vec![Event::AddItem { name: "x", cents: 99_999 }, Event::Place, Event::Pack, Event::Ship { tracking: "none".into() }, Event::Pay(99_999), Event::Ship { tracking: "early".into() }, Event::Pack, Event::Pack],
        vec![Event::Refund, Event::Deliver, Event::Pay(0), Event::Cancel("nothing"), Event::Cancel("again")],
        vec![Event::AddItem { name: "gift", cents: 0 }, Event::Place, Event::Pay(0), Event::Cancel("free"), Event::Refund],
    ];
    match x.rem_euclid(3) {
        0 => {
            let mut order = Order { state: OrderState::Cart, items: Vec::new(), paid: 0, tracking: None, history: Vec::new() };
            let mut lines = Vec::new();
            for event in scripts[(x / 3).rem_euclid(6) as usize].clone() {
                let text = format!("{event:?}");
                lines.push(match order.apply(event) {
                    Ok(state) => format!("{text} -> {state:?}"),
                    Err(rejection) => format!("{text} -> rejected: {rejection}"),
                });
            }
            let mut visits: BTreeMap<OrderState, usize> = BTreeMap::new();
            for (from, to, _) in &order.history {
                *visits.entry(*from).or_default() += 1;
                *visits.entry(*to).or_default() += 1;
            }
            format!("{}\n{order:?}\n{visits:?}", lines.join("\n"))
        }
        1 => ["42", "-7", "3.14", "6.02e23", "1e-9", "2E+5", "1.", "1e", ".5", "--1", "name", "snake_case2", "2fast", "\"text\"", "\"with \\\" escape\"", "\"open", "", "größe", "1.2.3", "9e9e9", "a-b", "\"\"x"]
            .iter()
            .map(|token| {
                let (state, trace) = Scanner::classify(token);
                let kind = match state {
                    Lex::Integer if *token != "-" => "integer",
                    Lex::Fraction if !token.ends_with('.') => "decimal",
                    Lex::ExponentDigits if token.ends_with(|c: char| c.is_ascii_digit()) => "scientific",
                    Lex::Word => "word",
                    Lex::Done => "text",
                    Lex::Start => "empty",
                    _ => "invalid",
                };
                format!("{token:<18} {kind:<10} {trace:?}")
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => {
            let mut light: Box<dyn Light> = Box::new(Red(0));
            let mut queue: VecDeque<usize> = (0..40).map(|i| ((i * 7 + x as usize) % 11).saturating_sub(3)).collect();
            let mut clock = 0;
            let mut log = Vec::new();
            while let Some(waiting) = queue.pop_front() {
                log.push(format!("{clock:>4}s {:<9} for {:>2}s, {waiting} waiting ({light:?})", light.colour(), light.seconds()));
                clock += light.seconds();
                light = light.next(waiting);
            }
            log.join("\n")
        }
    }
}
