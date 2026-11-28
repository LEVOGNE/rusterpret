use std::hint::black_box;
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
enum Op {
    LessImm { dst: u32, a: u32, imm: i32 },
    JumpIfFalse { cond: u32, target: u32 },
    Jump { target: u32 },
    Move { dst: u32, src: u32 },
    Set { dst: u32, imm: i32 },
    SubImm { dst: u32, a: u32, imm: i32 },
    AddImm { dst: u32, a: u32, imm: i32 },
    Add { dst: u32, a: u32, b: u32 },
    Less { dst: u32, a: u32, b: u32 },
    Call { function: u32, argument: u32, dst: u32 },
    Return,
    JumpUnlessLessImm { a: u32, imm: i32, target: u32 },
    JumpUnlessLess { a: u32, b: u32, target: u32 },
}

struct Function {
    slots: u32,
    code: Vec<Op>,
}

#[derive(Debug)]
enum Fault {
    Overflow,
    Steps,
    Depth,
}

struct Frame {
    function: u32,
    pc: u32,
    base: u32,
    dst: u32,
}

struct Programs;

impl Programs {
    fn fib() -> Vec<Function> {
        vec![Function {
            slots: 7,
            code: vec![
                Op::LessImm { dst: 2, a: 1, imm: 2 },
                Op::JumpIfFalse { cond: 2, target: 4 },
                Op::Move { dst: 0, src: 1 },
                Op::Return,
                Op::SubImm { dst: 4, a: 1, imm: 1 },
                Op::Call { function: 0, argument: 4, dst: 3 },
                Op::SubImm { dst: 6, a: 1, imm: 2 },
                Op::Call { function: 0, argument: 6, dst: 5 },
                Op::Add { dst: 0, a: 3, b: 5 },
                Op::Return,
            ],
        }]
    }

    fn sum() -> Vec<Function> {
        vec![Function {
            slots: 5,
            code: vec![
                Op::Set { dst: 2, imm: 0 },
                Op::Set { dst: 3, imm: 0 },
                Op::Less { dst: 4, a: 2, b: 1 },
                Op::JumpIfFalse { cond: 4, target: 7 },
                Op::AddImm { dst: 3, a: 3, imm: 3 },
                Op::AddImm { dst: 2, a: 2, imm: 1 },
                Op::Jump { target: 2 },
                Op::Move { dst: 0, src: 3 },
                Op::Return,
            ],
        }]
    }
}

struct Words<'p> {
    functions: &'p [Function],
    slots: Vec<i32>,
    frames: Vec<Frame>,
    steps: u64,
}

impl<'p> Words<'p> {
    const STEPS: u64 = 100_000_000;
    const DEPTH: usize = 1_000;

    fn run(functions: &'p [Function], argument: i32) -> Result<i32, Fault> {
        let mut machine = Words {
            functions,
            slots: vec![0; functions[0].slots as usize],
            frames: vec![Frame { function: 0, pc: 0, base: 0, dst: 0 }],
            steps: 0,
        };
        machine.slots[1] = argument;
        machine.execute()
    }

    fn execute(&mut self) -> Result<i32, Fault> {
        let (mut function, mut pc, mut base) = (0usize, 0usize, 0usize);
        loop {
            let op = self.functions[function].code[pc];
            pc += 1;
            match op {
                Op::LessImm { dst, a, imm } => {
                    self.slots[base + dst as usize] = i32::from(self.slots[base + a as usize] < imm);
                }
                Op::Less { dst, a, b } => {
                    self.slots[base + dst as usize] =
                        i32::from(self.slots[base + a as usize] < self.slots[base + b as usize]);
                }
                Op::JumpIfFalse { cond, target } => {
                    if self.slots[base + cond as usize] == 0 {
                        pc = target as usize;
                    }
                }
                Op::Jump { target } => {
                    self.steps += 1;
                    if self.steps > Self::STEPS {
                        return Err(Fault::Steps);
                    }
                    pc = target as usize;
                }
                Op::Move { dst, src } => self.slots[base + dst as usize] = self.slots[base + src as usize],
                Op::Set { dst, imm } => self.slots[base + dst as usize] = imm,
                Op::SubImm { dst, a, imm } => {
                    self.slots[base + dst as usize] =
                        self.slots[base + a as usize].checked_sub(imm).ok_or(Fault::Overflow)?;
                }
                Op::AddImm { dst, a, imm } => {
                    self.slots[base + dst as usize] =
                        self.slots[base + a as usize].checked_add(imm).ok_or(Fault::Overflow)?;
                }
                Op::Add { dst, a, b } => {
                    self.slots[base + dst as usize] = self.slots[base + a as usize]
                        .checked_add(self.slots[base + b as usize])
                        .ok_or(Fault::Overflow)?;
                }
                Op::Call { function: callee, argument, dst } => {
                    self.steps += 1;
                    if self.steps > Self::STEPS {
                        return Err(Fault::Steps);
                    }
                    if self.frames.len() >= Self::DEPTH {
                        return Err(Fault::Depth);
                    }
                    let value = self.slots[base + argument as usize];
                    self.frames.last_mut().expect("frame").pc = pc as u32;
                    let next = self.slots.len();
                    self.slots.resize(next + self.functions[callee as usize].slots as usize, 0);
                    self.slots[next + 1] = value;
                    self.frames.push(Frame { function: callee, pc: 0, base: next as u32, dst });
                    function = callee as usize;
                    pc = 0;
                    base = next;
                }
                Op::JumpUnlessLessImm { .. } | Op::JumpUnlessLess { .. } => unreachable!(),
                Op::Return => {
                    let value = self.slots[base];
                    let finished = self.frames.pop().expect("frame");
                    self.slots.truncate(base);
                    let Some(caller) = self.frames.last() else {
                        return Ok(value);
                    };
                    function = caller.function as usize;
                    pc = caller.pc as usize;
                    base = caller.base as usize;
                    self.slots[base + finished.dst as usize] = value;
                }
            }
        }
    }
}

struct Bytes<'p> {
    functions: &'p [Function],
    memory: Vec<u8>,
    frames: Vec<Frame>,
    steps: u64,
}

impl<'p> Bytes<'p> {
    fn run(functions: &'p [Function], argument: i32) -> Result<i32, Fault> {
        let mut machine = Bytes {
            functions,
            memory: vec![0; functions[0].slots as usize * 4],
            frames: vec![Frame { function: 0, pc: 0, base: 0, dst: 0 }],
            steps: 0,
        };
        machine.store(4, argument);
        machine.execute()
    }

    #[inline(always)]
    fn load(&self, offset: usize) -> i32 {
        i32::from_le_bytes(self.memory[offset..offset + 4].try_into().expect("four bytes"))
    }

    #[inline(always)]
    fn store(&mut self, offset: usize, value: i32) {
        self.memory[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    fn execute(&mut self) -> Result<i32, Fault> {
        let (mut function, mut pc, mut base) = (0usize, 0usize, 0usize);
        loop {
            let op = self.functions[function].code[pc];
            pc += 1;
            match op {
                Op::LessImm { dst, a, imm } => {
                    let value = i32::from(self.load(base + a as usize * 4) < imm);
                    self.store(base + dst as usize * 4, value);
                }
                Op::Less { dst, a, b } => {
                    let value = i32::from(self.load(base + a as usize * 4) < self.load(base + b as usize * 4));
                    self.store(base + dst as usize * 4, value);
                }
                Op::JumpIfFalse { cond, target } => {
                    if self.load(base + cond as usize * 4) == 0 {
                        pc = target as usize;
                    }
                }
                Op::Jump { target } => {
                    self.steps += 1;
                    if self.steps > Words::STEPS {
                        return Err(Fault::Steps);
                    }
                    pc = target as usize;
                }
                Op::Move { dst, src } => {
                    let value = self.load(base + src as usize * 4);
                    self.store(base + dst as usize * 4, value);
                }
                Op::Set { dst, imm } => self.store(base + dst as usize * 4, imm),
                Op::SubImm { dst, a, imm } => {
                    let value = self.load(base + a as usize * 4).checked_sub(imm).ok_or(Fault::Overflow)?;
                    self.store(base + dst as usize * 4, value);
                }
                Op::AddImm { dst, a, imm } => {
                    let value = self.load(base + a as usize * 4).checked_add(imm).ok_or(Fault::Overflow)?;
                    self.store(base + dst as usize * 4, value);
                }
                Op::Add { dst, a, b } => {
                    let value = self
                        .load(base + a as usize * 4)
                        .checked_add(self.load(base + b as usize * 4))
                        .ok_or(Fault::Overflow)?;
                    self.store(base + dst as usize * 4, value);
                }
                Op::Call { function: callee, argument, dst } => {
                    self.steps += 1;
                    if self.steps > Words::STEPS {
                        return Err(Fault::Steps);
                    }
                    if self.frames.len() >= Words::DEPTH {
                        return Err(Fault::Depth);
                    }
                    let value = self.load(base + argument as usize * 4);
                    self.frames.last_mut().expect("frame").pc = pc as u32;
                    let next = self.memory.len();
                    self.memory.resize(next + self.functions[callee as usize].slots as usize * 4, 0);
                    self.store(next + 4, value);
                    self.frames.push(Frame { function: callee, pc: 0, base: next as u32, dst });
                    function = callee as usize;
                    pc = 0;
                    base = next;
                }
                Op::JumpUnlessLessImm { .. } | Op::JumpUnlessLess { .. } => unreachable!(),
                Op::Return => {
                    let value = self.load(base);
                    let finished = self.frames.pop().expect("frame");
                    self.memory.truncate(base);
                    let Some(caller) = self.frames.last() else {
                        return Ok(value);
                    };
                    function = caller.function as usize;
                    pc = caller.pc as usize;
                    base = caller.base as usize;
                    self.store(base + finished.dst as usize * 4, value);
                }
            }
        }
    }
}

struct Fused;

impl Fused {
    fn program(functions: &[Function]) -> Vec<Function> {
        functions
            .iter()
            .map(|function| {
                let code = &function.code;
                let mut fused = Vec::new();
                let mut map = vec![0u32; code.len() + 1];
                let mut index = 0;
                while index < code.len() {
                    map[index] = fused.len() as u32;
                    match (code[index], code.get(index + 1)) {
                        (Op::LessImm { dst, a, imm }, Some(Op::JumpIfFalse { cond, target })) if *cond == dst => {
                            fused.push(Op::JumpUnlessLessImm { a, imm, target: *target });
                            map[index + 1] = fused.len() as u32 - 1;
                            index += 2;
                        }
                        (Op::Less { dst, a, b }, Some(Op::JumpIfFalse { cond, target })) if *cond == dst => {
                            fused.push(Op::JumpUnlessLess { a, b, target: *target });
                            map[index + 1] = fused.len() as u32 - 1;
                            index += 2;
                        }
                        (op, _) => {
                            fused.push(op);
                            index += 1;
                        }
                    }
                }
                map[code.len()] = fused.len() as u32;
                for op in &mut fused {
                    match op {
                        Op::JumpIfFalse { target, .. }
                        | Op::Jump { target }
                        | Op::JumpUnlessLessImm { target, .. }
                        | Op::JumpUnlessLess { target, .. } => *target = map[*target as usize],
                        _ => {}
                    }
                }
                Function { slots: function.slots, code: fused }
            })
            .collect()
    }
}

struct Fast<'p> {
    functions: &'p [Function],
    slots: Vec<i32>,
    frames: Vec<Frame>,
    steps: u64,
}

impl<'p> Fast<'p> {
    fn run(functions: &'p [Function], argument: i32) -> Result<i32, Fault> {
        let mut machine = Fast {
            functions,
            slots: Vec::with_capacity(64 * 1024),
            frames: Vec::with_capacity(Words::DEPTH),
            steps: 0,
        };
        machine.slots.resize(functions[0].slots as usize, 0);
        machine.frames.push(Frame { function: 0, pc: 0, base: 0, dst: 0 });
        machine.slots[1] = argument;
        machine.execute()
    }

    #[inline(always)]
    fn get(&self, base: usize, slot: u32) -> i32 {
        unsafe { *self.slots.get_unchecked(base + slot as usize) }
    }

    #[inline(always)]
    fn set(&mut self, base: usize, slot: u32, value: i32) {
        unsafe { *self.slots.get_unchecked_mut(base + slot as usize) = value }
    }

    fn execute(&mut self) -> Result<i32, Fault> {
        let (mut function, mut pc, mut base) = (0usize, 0usize, 0usize);
        let mut code: &[Op] = &self.functions[0].code;
        loop {
            let op = unsafe { *code.get_unchecked(pc) };
            pc += 1;
            match op {
                Op::JumpUnlessLessImm { a, imm, target } => {
                    if self.get(base, a) >= imm {
                        pc = target as usize;
                    }
                }
                Op::JumpUnlessLess { a, b, target } => {
                    if self.get(base, a) >= self.get(base, b) {
                        pc = target as usize;
                    }
                }
                Op::LessImm { dst, a, imm } => self.set(base, dst, i32::from(self.get(base, a) < imm)),
                Op::Less { dst, a, b } => self.set(base, dst, i32::from(self.get(base, a) < self.get(base, b))),
                Op::JumpIfFalse { cond, target } => {
                    if self.get(base, cond) == 0 {
                        pc = target as usize;
                    }
                }
                Op::Jump { target } => {
                    self.steps += 1;
                    if self.steps > Words::STEPS {
                        return Err(Fault::Steps);
                    }
                    pc = target as usize;
                }
                Op::Move { dst, src } => self.set(base, dst, self.get(base, src)),
                Op::Set { dst, imm } => self.set(base, dst, imm),
                Op::SubImm { dst, a, imm } => {
                    let value = self.get(base, a).checked_sub(imm).ok_or(Fault::Overflow)?;
                    self.set(base, dst, value);
                }
                Op::AddImm { dst, a, imm } => {
                    let value = self.get(base, a).checked_add(imm).ok_or(Fault::Overflow)?;
                    self.set(base, dst, value);
                }
                Op::Add { dst, a, b } => {
                    let value = self.get(base, a).checked_add(self.get(base, b)).ok_or(Fault::Overflow)?;
                    self.set(base, dst, value);
                }
                Op::Call { function: callee, argument, dst } => {
                    self.steps += 1;
                    if self.steps > Words::STEPS {
                        return Err(Fault::Steps);
                    }
                    if self.frames.len() >= Words::DEPTH {
                        return Err(Fault::Depth);
                    }
                    let value = self.get(base, argument);
                    if let Some(frame) = self.frames.last_mut() {
                        frame.pc = pc as u32;
                    }
                    let next = self.slots.len();
                    self.slots.resize(next + self.functions[callee as usize].slots as usize, 0);
                    self.set(next, 1, value);
                    self.frames.push(Frame { function: callee, pc: 0, base: next as u32, dst });
                    function = callee as usize;
                    code = &self.functions[function].code;
                    pc = 0;
                    base = next;
                }
                Op::Return => {
                    let value = self.get(base, 0);
                    let finished = self.frames.pop().expect("frame");
                    self.slots.truncate(base);
                    let Some(caller) = self.frames.last() else {
                        return Ok(value);
                    };
                    function = caller.function as usize;
                    code = &self.functions[function].code;
                    pc = caller.pc as usize;
                    base = caller.base as usize;
                    self.set(base, finished.dst, value);
                }
            }
        }
    }
}

struct Native;

impl Native {
    fn fib(n: i32) -> i32 {
        if n < 2 { n } else { Native::fib(n - 1) + Native::fib(n - 2) }
    }

    fn sum(n: i32) -> i32 {
        let mut index = 0;
        let mut total = 0;
        while index < black_box(n) {
            total += 3;
            index += 1;
        }
        total
    }
}

struct Bench;

impl Bench {
    fn median(mut action: impl FnMut() -> i32, expected: i32) -> Duration {
        let mut samples: Vec<Duration> = (0..15)
            .map(|_| {
                let started = Instant::now();
                assert_eq!(black_box(action()), expected);
                started.elapsed()
            })
            .collect();
        samples.sort();
        samples[samples.len() / 2]
    }

    fn row(label: &str, duration: Duration) {
        println!("{label:<48} {:>9.3} ms", duration.as_secs_f64() * 1000.0);
    }
}

fn main() {
    let fib = Programs::fib();
    let sum = Programs::sum();
    let n = 1_000_000;
    Bench::row("fib(27) native", Bench::median(|| Native::fib(black_box(27)), 196_418));
    Bench::row("fib(27) B typed words", Bench::median(|| Words::run(&fib, 27).expect("fib"), 196_418));
    Bench::row("fib(27) D byte memory", Bench::median(|| Bytes::run(&fib, 27).expect("fib"), 196_418));
    let fused_fib = Fused::program(&fib);
    let fused_sum = Fused::program(&sum);
    Bench::row("fib(27) E fused, unchecked slots", Bench::median(|| Fast::run(&fused_fib, 27).expect("fib"), 196_418));
    Bench::row("sum loop 1,000,000 native", Bench::median(|| Native::sum(n), 3 * n));
    Bench::row("sum loop 1,000,000 B typed words", Bench::median(|| Words::run(&sum, n).expect("sum"), 3 * n));
    Bench::row("sum loop 1,000,000 D byte memory", Bench::median(|| Bytes::run(&sum, n).expect("sum"), 3 * n));
    Bench::row("sum loop 1,000,000 E fused, unchecked slots", Bench::median(|| Fast::run(&fused_sum, n).expect("sum"), 3 * n));
}
