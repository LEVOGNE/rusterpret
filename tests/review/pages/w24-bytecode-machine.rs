use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Number(i64),
    Text(String),
    List(Vec<Value>),
    Nothing,
}
#[derive(Debug, Clone, PartialEq)]
enum Op {
    Push(Value),
    Load(String),
    Store(String),
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Less,
    Equal,
    Not,
    Jump(usize),
    JumpIfFalse(usize),
    Call(String, usize),
    Return,
    Print,
    MakeList(usize),
    Index,
    Length,
    Halt,
}
#[derive(Debug, PartialEq)]
enum Fault {
    StackEmpty(usize),
    Type { at: usize, op: &'static str, found: String },
    Unknown(String),
    DivisionByZero(usize),
    OutOfRange { index: i64, length: usize },
    TooManySteps,
    BadLine(usize, String),
    BadLabel(String),
}
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Number(n) => write!(f, "{n}"),
            Value::Text(t) => f.write_str(t),
            Value::List(items) => write!(f, "[{}]", items.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")),
            Value::Nothing => f.write_str("nothing"),
        }
    }
}
struct Assembler;
impl Assembler {
    fn assemble(source: &str) -> Result<(Vec<Op>, HashMap<String, usize>), Fault> {
        let mut labels = HashMap::new();
        let mut lines = Vec::new();
        for (number, raw) in source.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if let Some(label) = line.strip_suffix(':') {
                labels.insert(label.to_string(), lines.len());
            } else if !line.is_empty() {
                lines.push((number + 1, line));
            }
        }
        let target = |name: &str| labels.get(name).copied().ok_or_else(|| Fault::BadLabel(name.to_string()));
        let mut program = Vec::new();
        for (number, line) in lines {
            let (word, argument) = line.split_once(' ').map_or((line, ""), |(w, a)| (w, a.trim()));
            program.push(match (word, argument) {
                ("push", text) if text.starts_with('"') && text.ends_with('"') && text.len() >= 2 => Op::Push(Value::Text(text[1..text.len() - 1].replace("\\n", "\n"))),
                ("push", "nothing") => Op::Push(Value::Nothing),
                ("push", number_text) => Op::Push(Value::Number(number_text.parse().map_err(|_| Fault::BadLine(number, line.to_string()))?)),
                ("load", name) if !name.is_empty() => Op::Load(name.to_string()),
                ("store", name) if !name.is_empty() => Op::Store(name.to_string()),
                ("add", "") => Op::Add,
                ("sub", "") => Op::Subtract,
                ("mul", "") => Op::Multiply,
                ("div", "") => Op::Divide,
                ("mod", "") => Op::Modulo,
                ("lt", "") => Op::Less,
                ("eq", "") => Op::Equal,
                ("not", "") => Op::Not,
                ("jump", label) => Op::Jump(target(label)?),
                ("jumpf", label) => Op::JumpIfFalse(target(label)?),
                ("call", rest) => {
                    let (name, count) = rest.split_once(' ').unwrap_or((rest, "0"));
                    Op::Call(name.to_string(), count.parse().map_err(|_| Fault::BadLine(number, line.to_string()))?)
                }
                ("ret", "") => Op::Return,
                ("print", "") => Op::Print,
                ("list", count) => Op::MakeList(count.parse().map_err(|_| Fault::BadLine(number, line.to_string()))?),
                ("index", "") => Op::Index,
                ("len", "") => Op::Length,
                ("halt", "") => Op::Halt,
                _ => return Err(Fault::BadLine(number, line.to_string())),
            });
        }
        Ok((program, labels))
    }
}
struct Machine {
    stack: Vec<Value>,
    frames: Vec<(usize, HashMap<String, Value>)>,
    output: Vec<String>,
    steps: usize,
}
impl Machine {
    fn pop(&mut self, at: usize) -> Result<Value, Fault> {
        self.stack.pop().ok_or(Fault::StackEmpty(at))
    }
    fn number(&mut self, at: usize, op: &'static str) -> Result<i64, Fault> {
        match self.pop(at)? {
            Value::Number(n) => Ok(n),
            other => Err(Fault::Type { at, op, found: other.to_string() }),
        }
    }
    fn truthy(value: &Value) -> bool {
        !matches!(value, Value::Number(0) | Value::Nothing) && *value != Value::Text(String::new())
    }
    fn run(&mut self, program: &[Op], labels: &HashMap<String, usize>) -> Result<Option<Value>, Fault> {
        let mut at = 0;
        while let Some(op) = program.get(at) {
            self.steps += 1;
            if self.steps > 200_000 {
                return Err(Fault::TooManySteps);
            }
            at += 1;
            match op {
                Op::Push(value) => self.stack.push(value.clone()),
                Op::Load(name) => {
                    let value = self.frames.last().and_then(|(_, locals)| locals.get(name)).cloned().ok_or_else(|| Fault::Unknown(name.clone()))?;
                    self.stack.push(value);
                }
                Op::Store(name) => {
                    let value = self.pop(at)?;
                    if let Some((_, locals)) = self.frames.last_mut() {
                        locals.insert(name.clone(), value);
                    }
                }
                Op::Add => {
                    let (b, a) = (self.pop(at)?, self.pop(at)?);
                    self.stack.push(match (a, b) {
                        (Value::Number(a), Value::Number(b)) => Value::Number(a.wrapping_add(b)),
                        (Value::List(mut a), Value::List(b)) => {
                            a.extend(b);
                            Value::List(a)
                        }
                        (Value::List(mut a), b) => {
                            a.push(b);
                            Value::List(a)
                        }
                        (a, b) => Value::Text(format!("{a}{b}")),
                    });
                }
                Op::Subtract | Op::Multiply | Op::Divide | Op::Modulo | Op::Less => {
                    let name = match op { Op::Subtract => "sub", Op::Multiply => "mul", Op::Divide => "div", Op::Modulo => "mod", _ => "lt" };
                    let (b, a) = (self.number(at, name)?, self.number(at, name)?);
                    self.stack.push(Value::Number(match op {
                        Op::Subtract => a.wrapping_sub(b),
                        Op::Multiply => a.wrapping_mul(b),
                        Op::Divide | Op::Modulo if b == 0 => return Err(Fault::DivisionByZero(at)),
                        Op::Divide => a.wrapping_div(b),
                        Op::Modulo => a.rem_euclid(b),
                        _ => (a < b) as i64,
                    }));
                }
                Op::Equal => {
                    let (b, a) = (self.pop(at)?, self.pop(at)?);
                    self.stack.push(Value::Number((a == b) as i64));
                }
                Op::Not => {
                    let value = self.pop(at)?;
                    self.stack.push(Value::Number(!Self::truthy(&value) as i64));
                }
                Op::Jump(target) => at = *target,
                Op::JumpIfFalse(target) => {
                    if !Self::truthy(&self.pop(at)?) {
                        at = *target;
                    }
                }
                Op::Call(name, count) => {
                    let target = *labels.get(name).ok_or_else(|| Fault::Unknown(name.clone()))?;
                    if self.stack.len() < *count {
                        return Err(Fault::StackEmpty(at));
                    }
                    let arguments = self.stack.split_off(self.stack.len() - count);
                    self.frames.push((at, arguments.into_iter().enumerate().map(|(i, v)| (format!("arg{i}"), v)).collect()));
                    at = target;
                }
                Op::Return => match self.frames.pop() {
                    Some((back, _)) if !self.frames.is_empty() => at = back,
                    _ => return Ok(self.stack.pop()),
                },
                Op::Print => {
                    let value = self.pop(at)?;
                    self.output.push(value.to_string());
                }
                Op::MakeList(count) => {
                    if self.stack.len() < *count {
                        return Err(Fault::StackEmpty(at));
                    }
                    let items = self.stack.split_off(self.stack.len() - count);
                    self.stack.push(Value::List(items));
                }
                Op::Index => {
                    let index = self.number(at, "index")?;
                    match self.pop(at)? {
                        Value::List(items) => self.stack.push(usize::try_from(index).ok().and_then(|i| items.get(i).cloned()).ok_or(Fault::OutOfRange { index, length: items.len() })?),
                        Value::Text(text) => self.stack.push(usize::try_from(index).ok().and_then(|i| text.chars().nth(i)).map(|c| Value::Text(c.to_string())).ok_or(Fault::OutOfRange { index, length: text.chars().count() })?),
                        other => return Err(Fault::Type { at, op: "index", found: other.to_string() }),
                    }
                }
                Op::Length => {
                    let length = match self.pop(at)? {
                        Value::List(items) => items.len(),
                        Value::Text(text) => text.chars().count(),
                        other => return Err(Fault::Type { at, op: "len", found: other.to_string() }),
                    };
                    self.stack.push(Value::Number(length as i64));
                }
                Op::Halt => break,
            }
        }
        Ok(self.stack.pop())
    }
}

const PROGRAMS: [&str; 8] = [
    "push 10\nstore n\npush 1\nstore result\nloop:\nload n\npush 1\nlt\nnot\njumpf done\nload result\nload n\nmul\nstore result\nload n\npush 1\nsub\nstore n\njump loop\ndone:\nload result\nprint\nload result\nhalt",
    "push 20\ncall fib 1\nprint\npush \"done\"\nhalt\nfib:\nload arg0\npush 2\nlt\njumpf recurse\nload arg0\nret\nrecurse:\nload arg0\npush 1\nsub\ncall fib 1\nload arg0\npush 2\nsub\ncall fib 1\nadd\nret",
    "push \"Größe\"\npush \" & \"\nadd\npush \"Maß\"\nadd\nstore text\nload text\nprint\nload text\nlen\nprint\nload text\npush 2\nindex\nprint\npush 1\npush 2\npush 3\nlist 3\npush 4\nadd\nstore items\nload items\nprint\nload items\nlen\nload items\npush 3\nindex\nadd",
    "push 0\nstore i\npush 0\nlist 0\nstore primes\nouter:\nload i\npush 60\nlt\njumpf end\nload i\npush 1\nadd\nstore i\nload i\ncall isprime 1\njumpf outer\nload primes\nload i\nadd\nstore primes\njump outer\nend:\nload primes\nhalt\nisprime:\nload arg0\npush 2\nlt\njumpf check\npush 0\nret\ncheck:\npush 2\nstore d\ntest:\nload d\nload d\nmul\nload arg0\npush 1\nadd\nlt\njumpf yes\nload arg0\nload d\nmod\njumpf no\nload d\npush 1\nadd\nstore d\njump test\nyes:\npush 1\nret\nno:\npush 0\nret",
    "push 1\npush 0\ndiv",
    "push \"text\"\npush 2\nmul",
    "loop:\njump loop",
    "push 1\nfrobnicate\n",
];

pub fn run(x: i32) -> String {
    let source = PROGRAMS[x.rem_euclid(PROGRAMS.len() as i32) as usize];
    let (program, labels) = match Assembler::assemble(source) {
        Ok(assembled) => assembled,
        Err(fault) => return format!("assembly failed: {fault:?}"),
    };
    let mut machine = Machine { stack: Vec::new(), frames: vec![(0, HashMap::from([("seed".to_string(), Value::Number(x as i64))]))], output: Vec::new(), steps: 0 };
    let result = machine.run(&program, &labels);
    let mut names: Vec<(&String, &usize)> = labels.iter().collect();
    names.sort();
    format!("{} instructions, labels {names:?}\nresult: {}\noutput: {:?}\nsteps: {}, stack left: {}, frames left: {}", program.len(), match &result { Ok(Some(value)) => value.to_string(), Ok(None) => "(empty)".to_string(), Err(fault) => format!("fault {fault:?}") }, machine.output, machine.steps, machine.stack.len(), machine.frames.len())
}
