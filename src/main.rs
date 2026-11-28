#![feature(rustc_private)]

extern crate rustc_driver;
extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_span;

use std::collections::HashMap;
use std::fmt::{self, Write as _};
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitCode, Stdio};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use rustc_driver::{Callbacks, Compilation};
use rustc_errors::AutoStream;
use rustc_errors::annotate_snippet_emitter_writer::AnnotateSnippetEmitter;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, DefId, LocalDefId};
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::mir;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::source_map::FileLoader;
use rustc_span::{ExpnKind, Span, Spanned};

#[derive(Default)]
struct Packet(Vec<u8>);

impl Packet {
    const LIMIT: usize = 1 << 30;

    fn of(content: &impl Wire) -> Packet {
        let mut packet = Packet::default();
        content.put(&mut packet);
        packet
    }

    fn send(&self, mut out: impl Write) -> io::Result<()> {
        out.write_all(&(self.0.len() as u64).to_le_bytes())?;
        out.write_all(&self.0)?;
        out.flush()
    }

    fn receive<T: Wire>(mut input: impl Read) -> io::Result<T> {
        let mut size = [0u8; 8];
        input.read_exact(&mut size)?;
        let size = usize::try_from(u64::from_le_bytes(size))
            .ok()
            .filter(|size| *size <= Self::LIMIT)
            .ok_or_else(|| io::Error::other("a message of impossible size"))?;
        let mut bytes = vec![0; size];
        input.read_exact(&mut bytes)?;
        T::take(&mut Reader(&bytes)).ok_or_else(|| io::Error::other("a malformed message"))
    }
}

struct Reader<'a>(&'a [u8]);

trait Wire: Sized {
    fn put(&self, packet: &mut Packet);
    fn take(reader: &mut Reader<'_>) -> Option<Self>;
}

impl Wire for u64 {
    fn put(&self, packet: &mut Packet) {
        packet.0.extend_from_slice(&self.to_le_bytes());
    }

    fn take(reader: &mut Reader<'_>) -> Option<u64> {
        let (number, rest) = reader.0.split_first_chunk::<8>()?;
        reader.0 = rest;
        Some(u64::from_le_bytes(*number))
    }
}

impl Wire for usize {
    fn put(&self, packet: &mut Packet) {
        (*self as u64).put(packet);
    }

    fn take(reader: &mut Reader<'_>) -> Option<usize> {
        usize::try_from(u64::take(reader)?).ok()
    }
}

impl Wire for u32 {
    fn put(&self, packet: &mut Packet) {
        u64::from(*self).put(packet);
    }

    fn take(reader: &mut Reader<'_>) -> Option<u32> {
        u32::try_from(u64::take(reader)?).ok()
    }
}

impl Wire for i32 {
    fn put(&self, packet: &mut Packet) {
        (*self as u32).put(packet);
    }

    fn take(reader: &mut Reader<'_>) -> Option<i32> {
        u32::take(reader).map(|number| number as i32)
    }
}

impl Wire for u8 {
    fn put(&self, packet: &mut Packet) {
        packet.0.push(*self);
    }

    fn take(reader: &mut Reader<'_>) -> Option<u8> {
        let (byte, rest) = reader.0.split_first()?;
        reader.0 = rest;
        Some(*byte)
    }
}

impl Wire for bool {
    fn put(&self, packet: &mut Packet) {
        u8::from(*self).put(packet);
    }

    fn take(reader: &mut Reader<'_>) -> Option<bool> {
        match u8::take(reader)? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
}

impl Wire for String {
    fn put(&self, packet: &mut Packet) {
        self.len().put(packet);
        packet.0.extend_from_slice(self.as_bytes());
    }

    fn take(reader: &mut Reader<'_>) -> Option<String> {
        let length = usize::take(reader)?;
        let (text, rest) = reader.0.split_at_checked(length)?;
        reader.0 = rest;
        String::from_utf8(text.to_vec()).ok()
    }
}

impl<T: Wire> Wire for Vec<T> {
    fn put(&self, packet: &mut Packet) {
        self.len().put(packet);
        for item in self {
            item.put(packet);
        }
    }

    fn take(reader: &mut Reader<'_>) -> Option<Vec<T>> {
        let length = usize::take(reader)?;
        (0..length).map(|_| T::take(reader)).collect()
    }
}

impl<A: Wire, B: Wire> Wire for (A, B) {
    fn put(&self, packet: &mut Packet) {
        self.0.put(packet);
        self.1.put(packet);
    }

    fn take(reader: &mut Reader<'_>) -> Option<(A, B)> {
        Some((A::take(reader)?, B::take(reader)?))
    }
}

macro_rules! wire {
    (struct $name:ident { $($field:ident),* $(,)? }) => {
        impl Wire for $name {
            fn put(&self, packet: &mut Packet) {
                $(self.$field.put(packet);)*
            }

            fn take(reader: &mut Reader<'_>) -> Option<$name> {
                Some($name { $($field: Wire::take(reader)?),* })
            }
        }
    };
    (enum $name:ident { $($tag:literal => $variant:ident $(($($part:ident),*))? $({$($field:ident),*})?),* $(,)? }) => {
        impl Wire for $name {
            fn put(&self, packet: &mut Packet) {
                match self {
                    $($name::$variant $(($($part),*))? $({$($field),*})? => {
                        ($tag as u8).put(packet);
                        $($($part.put(packet);)*)?
                        $($($field.put(packet);)*)?
                    })*
                }
            }

            fn take(reader: &mut Reader<'_>) -> Option<$name> {
                Some(match u8::take(reader)? {
                    $($tag => $name::$variant
                        $(($({
                            let $part = Wire::take(reader)?;
                            $part
                        }),*))?
                        $({$($field: Wire::take(reader)?),*})?,)*
                    _ => return None,
                })
            }
        }
    };
}

enum Piece {
    Text(String),
    Next,
    At(usize),
}

wire!(enum Piece { 0 => Text(text), 1 => Next, 2 => At(index) });

impl Piece {
    fn decode(bytes: &[u8]) -> Result<Vec<Piece>, &'static str> {
        let mut pieces = Vec::new();
        let mut rest = bytes;
        loop {
            let (&head, tail) = rest
                .split_first()
                .ok_or("an unterminated format template")?;
            rest = tail;
            let length = match head {
                0 => return Ok(pieces),
                1..0x80 => usize::from(head),
                0x80 => {
                    let (size, tail) = rest
                        .split_first_chunk::<2>()
                        .ok_or("a truncated format template")?;
                    rest = tail;
                    usize::from(u16::from_le_bytes(*size))
                }
                0xC0 => {
                    pieces.push(Piece::Next);
                    continue;
                }
                0xC8 => {
                    let (index, tail) = rest
                        .split_first_chunk::<2>()
                        .ok_or("a truncated format template")?;
                    rest = tail;
                    pieces.push(Piece::At(usize::from(u16::from_le_bytes(*index))));
                    continue;
                }
                _ => return Err("format options such as width, precision, alignment or `+`"),
            };
            if rest.len() < length {
                return Err("a truncated format template");
            }
            let (text, tail) = rest.split_at(length);
            rest = tail;
            let text =
                std::str::from_utf8(text).map_err(|_| "a format template that is not UTF-8")?;
            pieces.push(Piece::Text(String::from(text)));
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Value {
    Uninit,
    Unit,
    I32(i32),
    Bool(bool),
    Pair(i32, bool),
    Literal(u32),
    Text(u32),
    Template(u32),
    Group(u32),
    Ref(u32),
}

wire!(enum Value {
    0 => Uninit,
    1 => Unit,
    2 => I32(number),
    3 => Bool(flag),
    4 => Pair(number, flag),
    5 => Literal(index),
    6 => Text(index),
    7 => Template(index),
    8 => Group(index),
    9 => Ref(slot),
});

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Field(usize),
    Deref,
}

wire!(enum Step { 0 => Field(field), 1 => Deref });

#[derive(Clone, Copy)]
enum Operand {
    Local(usize),
    Number(usize),
    Flag(usize),
    Place(u32, u32),
    Const(Value),
}

wire!(enum Operand {
    0 => Local(local),
    1 => Number(local),
    2 => Flag(local),
    3 => Place(local, path),
    4 => Const(value),
});

#[derive(Clone, Copy)]
enum Arithmetic {
    Add,
    Sub,
    Mul,
}

wire!(enum Arithmetic { 0 => Add, 1 => Sub, 2 => Mul });

impl Arithmetic {
    fn apply(self, left: i32, right: i32) -> (i32, bool) {
        match self {
            Arithmetic::Add => left.overflowing_add(right),
            Arithmetic::Sub => left.overflowing_sub(right),
            Arithmetic::Mul => left.overflowing_mul(right),
        }
    }

    fn symbol(self) -> &'static str {
        match self {
            Arithmetic::Add => "+",
            Arithmetic::Sub => "-",
            Arithmetic::Mul => "*",
        }
    }
}

#[derive(Clone, Copy)]
enum Comparison {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

wire!(enum Comparison { 0 => Eq, 1 => Ne, 2 => Lt, 3 => Le, 4 => Gt, 5 => Ge });

impl Comparison {
    fn holds<T: PartialOrd>(self, left: T, right: T) -> bool {
        match self {
            Comparison::Eq => left == right,
            Comparison::Ne => left != right,
            Comparison::Lt => left < right,
            Comparison::Le => left <= right,
            Comparison::Gt => left > right,
            Comparison::Ge => left >= right,
        }
    }
}

enum Rvalue {
    Use(Operand),
    Checked(Arithmetic, Operand, Operand),
    Compare(Comparison, Operand, Operand),
    Pair(Operand, Operand),
    Group(Vec<Operand>),
    Borrow(usize),
}

wire!(enum Rvalue {
    0 => Use(operand),
    1 => Checked(operation, left, right),
    2 => Compare(comparison, left, right),
    3 => Pair(number, flag),
    4 => Group(operands),
    5 => Borrow(local),
});

struct Assign {
    target: usize,
    rvalue: Rvalue,
}

wire!(struct Assign { target, rvalue });

#[derive(Clone, Copy)]
enum Builtin {
    Empty,
    Display,
    View,
    Append,
    Concat,
    Render,
    Same,
    Equal(bool),
}

wire!(enum Builtin {
    0 => Empty,
    1 => Display,
    2 => View,
    3 => Append,
    4 => Concat,
    5 => Render,
    6 => Same,
    7 => Equal(expected),
});

#[derive(Clone, Copy)]
enum Callee {
    Function(usize),
    Builtin(Builtin),
}

wire!(enum Callee { 0 => Function(function), 1 => Builtin(builtin) });

enum Terminator {
    Goto(usize),
    Switch {
        value: Operand,
        cases: Vec<(Value, usize)>,
        otherwise: usize,
    },
    Call {
        callee: Callee,
        arguments: Vec<Operand>,
        target: usize,
        next: usize,
    },
    Assert {
        condition: Operand,
        expected: bool,
        operation: Arithmetic,
        left: Operand,
        right: Operand,
        next: usize,
    },
    Return,
    Unreachable,
}

wire!(enum Terminator {
    0 => Goto(next),
    1 => Switch { value, cases, otherwise },
    2 => Call { callee, arguments, target, next },
    3 => Assert { condition, expected, operation, left, right, next },
    4 => Return,
    5 => Unreachable,
});

struct Block {
    assigns: Vec<Assign>,
    terminator: Terminator,
}

wire!(struct Block { assigns, terminator });

struct Function {
    name: String,
    locals: usize,
    blocks: Vec<Block>,
}

wire!(struct Function { name, locals, blocks });

#[derive(Default)]
struct Tables {
    texts: Vec<String>,
    templates: Vec<Vec<Piece>>,
    paths: Vec<Vec<Step>>,
}

wire!(struct Tables { texts, templates, paths });

impl Tables {
    fn text(&mut self, text: &str) -> Value {
        let index = self
            .texts
            .iter()
            .position(|known| known == text)
            .unwrap_or_else(|| {
                self.texts.push(String::from(text));
                self.texts.len() - 1
            });
        Value::Literal(index as u32)
    }

    fn template(&mut self, pieces: Vec<Piece>) -> Value {
        self.templates.push(pieces);
        Value::Template(self.templates.len() as u32 - 1)
    }

    fn path(&mut self, steps: Vec<Step>) -> u32 {
        self.paths
            .iter()
            .position(|known| *known == steps)
            .unwrap_or_else(|| {
                self.paths.push(steps);
                self.paths.len() - 1
            }) as u32
    }
}

struct Program {
    functions: Vec<Function>,
    entry: usize,
    parameters: usize,
    tables: Tables,
}

wire!(struct Program { functions, entry, parameters, tables });

#[derive(Clone, Copy)]
struct Limits {
    steps: u64,
    depth: usize,
    memory: usize,
}

impl Limits {
    const DEFAULT: Limits = Limits {
        steps: 10_000_000,
        depth: 1_000,
        memory: 64 * 1024 * 1024,
    };
}

enum Fault {
    Overflow {
        operation: Arithmetic,
        left: i32,
        right: i32,
    },
    Steps(u64),
    Depth(usize),
    Memory(usize),
    Unreachable,
    Internal(&'static str),
}

impl fmt::Display for Fault {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fault::Overflow {
                operation,
                left,
                right,
            } => {
                write!(
                    out,
                    "i32 overflow: {left} {} {right} does not fit in i32",
                    operation.symbol()
                )
            }
            Fault::Steps(limit) => write!(out, "step limit of {limit} exceeded"),
            Fault::Depth(limit) => write!(out, "call depth limit of {limit} exceeded"),
            Fault::Memory(limit) => write!(
                out,
                "memory limit of {} MiB for text and tuples exceeded",
                limit / (1024 * 1024)
            ),
            Fault::Unreachable => write!(out, "unreachable code was reached"),
            Fault::Internal(reason) => write!(out, "internal interpreter error: {reason}"),
        }
    }
}

struct Failure {
    function: String,
    fault: Fault,
}

impl fmt::Display for Failure {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "rusterpret: runtime error in `{}`: {}",
            self.function, self.fault
        )
    }
}

enum Answer {
    Number(i32),
    Text(String),
}

struct Run {
    answer: Answer,
    steps: u64,
}

struct Frame {
    function: usize,
    block: usize,
    base: usize,
    target: usize,
    next: usize,
}

struct Machine<'p> {
    program: &'p Program,
    limits: Limits,
    locals: Vec<Value>,
    frames: Vec<Frame>,
    steps: u64,
    texts: Vec<String>,
    groups: Vec<Vec<Value>>,
    memory: usize,
}

impl<'p> Machine<'p> {
    const ENTRY_COST: usize = 32;

    fn run(program: &'p Program, limits: Limits, arguments: &[i32]) -> Result<Run, Failure> {
        let mut machine = Machine {
            program,
            limits,
            locals: Vec::new(),
            frames: Vec::new(),
            steps: 0,
            texts: Vec::new(),
            groups: Vec::new(),
            memory: 0,
        };
        let arguments: Vec<Operand> = arguments
            .iter()
            .map(|argument| Operand::Const(Value::I32(*argument)))
            .collect();
        let outcome = machine
            .enter(program.entry, &arguments, 0, 0, 0)
            .and_then(|()| machine.execute())
            .and_then(|value| machine.answer(value));
        match outcome {
            Ok(answer) => Ok(Run {
                answer,
                steps: machine.steps,
            }),
            Err(fault) => {
                let function = machine
                    .frames
                    .last()
                    .map_or(program.entry, |frame| frame.function);
                Err(Failure {
                    function: program.functions[function].name.clone(),
                    fault,
                })
            }
        }
    }

    fn answer(&mut self, value: Value) -> Result<Answer, Fault> {
        match value {
            Value::I32(number) => Ok(Answer::Number(number)),
            Value::Literal(index) => Ok(Answer::Text(
                self.program.tables.texts[index as usize].clone(),
            )),
            Value::Text(index) => Ok(Answer::Text(std::mem::take(
                &mut self.texts[index as usize],
            ))),
            _ => Err(Fault::Internal(
                "the entry point returned neither i32 nor text",
            )),
        }
    }

    fn enter(
        &mut self,
        function: usize,
        arguments: &[Operand],
        caller: usize,
        target: usize,
        next: usize,
    ) -> Result<(), Fault> {
        if self.frames.len() >= self.limits.depth {
            return Err(Fault::Depth(self.limits.depth));
        }
        let base = self.locals.len();
        self.locals.resize(
            base + self.program.functions[function].locals,
            Value::Uninit,
        );
        for (index, argument) in arguments.iter().enumerate() {
            self.locals[base + 1 + index] = self.read(caller, *argument)?;
        }
        self.frames.push(Frame {
            function,
            block: 0,
            base,
            target,
            next,
        });
        Ok(())
    }

    #[inline(always)]
    fn slot(&self, slot: usize) -> Result<Value, Fault> {
        match self.locals[slot] {
            Value::Uninit => Err(Fault::Internal("read of an unassigned local")),
            value => Ok(value),
        }
    }

    #[inline(always)]
    fn read(&self, base: usize, operand: Operand) -> Result<Value, Fault> {
        match operand {
            Operand::Const(value) => Ok(value),
            Operand::Local(local) => self.slot(base + local),
            Operand::Number(local) => match self.locals[base + local] {
                Value::Pair(number, _) => Ok(Value::I32(number)),
                _ => Err(Fault::Internal("number read from a local without a pair")),
            },
            Operand::Flag(local) => match self.locals[base + local] {
                Value::Pair(_, flag) => Ok(Value::Bool(flag)),
                _ => Err(Fault::Internal("flag read from a local without a pair")),
            },
            Operand::Place(local, path) => self.walk(base + local as usize, path),
        }
    }

    #[inline(never)]
    fn walk(&self, slot: usize, path: u32) -> Result<Value, Fault> {
        self.program.tables.paths[path as usize]
            .iter()
            .try_fold(self.slot(slot)?, |value, step| self.step(value, *step))
    }

    fn step(&self, value: Value, step: Step) -> Result<Value, Fault> {
        match (step, value) {
            (Step::Field(0), Value::Pair(number, _)) => Ok(Value::I32(number)),
            (Step::Field(1), Value::Pair(_, flag)) => Ok(Value::Bool(flag)),
            (Step::Field(field), Value::Group(group)) => self.groups[group as usize]
                .get(field)
                .copied()
                .ok_or(Fault::Internal("field outside of a tuple")),
            (Step::Deref, Value::Ref(slot)) => self.slot(slot as usize),
            (Step::Deref, text @ (Value::Literal(_) | Value::Text(_))) => Ok(text),
            _ => Err(Fault::Internal("projection of an unexpected value")),
        }
    }

    #[inline(always)]
    fn number(&self, base: usize, operand: Operand) -> Result<i32, Fault> {
        match self.read(base, operand)? {
            Value::I32(number) => Ok(number),
            _ => Err(Fault::Internal("expected an i32 value")),
        }
    }

    #[inline(always)]
    fn flag(&self, base: usize, operand: Operand) -> Result<bool, Fault> {
        match self.read(base, operand)? {
            Value::Bool(flag) => Ok(flag),
            _ => Err(Fault::Internal("expected a bool value")),
        }
    }

    fn charge(&mut self, bytes: usize) -> Result<(), Fault> {
        self.memory = self
            .memory
            .saturating_add(bytes)
            .saturating_add(Self::ENTRY_COST);
        if self.memory > self.limits.memory {
            return Err(Fault::Memory(self.limits.memory));
        }
        Ok(())
    }

    fn evaluate(&self, base: usize, rvalue: &Rvalue) -> Result<Value, Fault> {
        match rvalue {
            Rvalue::Use(operand) => self.read(base, *operand),
            Rvalue::Checked(operation, left, right) => {
                let (result, overflow) =
                    operation.apply(self.number(base, *left)?, self.number(base, *right)?);
                Ok(Value::Pair(result, overflow))
            }
            Rvalue::Pair(number, flag) => Ok(Value::Pair(
                self.number(base, *number)?,
                self.flag(base, *flag)?,
            )),
            Rvalue::Compare(comparison, left, right) => {
                match (self.read(base, *left)?, self.read(base, *right)?) {
                    (Value::I32(left), Value::I32(right)) => {
                        Ok(Value::Bool(comparison.holds(left, right)))
                    }
                    (Value::Bool(left), Value::Bool(right)) => {
                        Ok(Value::Bool(comparison.holds(left, right)))
                    }
                    _ => Err(Fault::Internal("comparison of mismatched values")),
                }
            }
            Rvalue::Borrow(local) => Ok(Value::Ref((base + local) as u32)),
            Rvalue::Group(_) => Err(Fault::Internal("tuple built outside of an assignment")),
        }
    }

    #[inline(never)]
    fn group(&mut self, base: usize, operands: &[Operand]) -> Result<Value, Fault> {
        let items = operands
            .iter()
            .map(|operand| self.read(base, *operand))
            .collect::<Result<Vec<Value>, Fault>>()?;
        self.charge(items.len() * std::mem::size_of::<Value>())?;
        self.groups.push(items);
        Ok(Value::Group(self.groups.len() as u32 - 1))
    }

    fn follow(&self, mut value: Value) -> Result<Value, Fault> {
        while let Value::Ref(slot) = value {
            value = self.slot(slot as usize)?;
        }
        Ok(value)
    }

    fn write(&self, value: Value, out: &mut String) -> Result<(), Fault> {
        match self.follow(value)? {
            Value::I32(number) => {
                let _ = write!(out, "{number}");
            }
            Value::Bool(flag) => {
                let _ = write!(out, "{flag}");
            }
            Value::Literal(index) => out.push_str(&self.program.tables.texts[index as usize]),
            Value::Text(index) => out.push_str(&self.texts[index as usize]),
            _ => return Err(Fault::Internal("display of a value without text form")),
        }
        Ok(())
    }

    fn display(&self, value: Value) -> Result<String, Fault> {
        let mut text = String::new();
        self.write(value, &mut text)?;
        Ok(text)
    }

    fn extend(&mut self, owner: Value, addition: Value) -> Result<Value, Fault> {
        let addition = self.display(addition)?;
        match owner {
            Value::Text(index) => {
                self.memory = self.memory.saturating_add(addition.len());
                if self.memory > self.limits.memory {
                    return Err(Fault::Memory(self.limits.memory));
                }
                self.texts[index as usize].push_str(&addition);
                Ok(owner)
            }
            other => {
                let mut text = self.display(other)?;
                text.push_str(&addition);
                self.text(text)
            }
        }
    }

    fn text(&mut self, text: String) -> Result<Value, Fault> {
        self.charge(text.len())?;
        self.texts.push(text);
        Ok(Value::Text(self.texts.len() as u32 - 1))
    }

    fn render(&mut self, template: Value, arguments: Value) -> Result<Value, Fault> {
        let (Value::Template(template), Value::Group(group)) =
            (self.follow(template)?, self.follow(arguments)?)
        else {
            return Err(Fault::Internal("format without template or arguments"));
        };
        let arguments = &self.groups[group as usize];
        let mut text = String::new();
        let mut next = 0;
        for piece in &self.program.tables.templates[template as usize] {
            let index = match piece {
                Piece::Text(literal) => {
                    text.push_str(literal);
                    continue;
                }
                Piece::Next => next,
                Piece::At(index) => *index,
            };
            let argument = *arguments
                .get(index)
                .ok_or(Fault::Internal("format argument outside of the arguments"))?;
            self.write(argument, &mut text)?;
            next = index + 1;
        }
        self.text(text)
    }

    #[inline(never)]
    fn library(
        &mut self,
        base: usize,
        builtin: Builtin,
        arguments: &[Operand],
    ) -> Result<Value, Fault> {
        let values = arguments
            .iter()
            .map(|argument| self.read(base, *argument))
            .collect::<Result<Vec<Value>, Fault>>()?;
        self.builtin(builtin, &values)
    }

    fn builtin(&mut self, builtin: Builtin, values: &[Value]) -> Result<Value, Fault> {
        let argument = |index: usize| {
            values
                .get(index)
                .copied()
                .ok_or(Fault::Internal("missing argument of a library function"))
        };
        match builtin {
            Builtin::Empty => self.text(String::new()),
            Builtin::Same => argument(0),
            Builtin::Display => {
                let text = self.display(argument(0)?)?;
                self.text(text)
            }
            Builtin::View => self.follow(argument(0)?),
            Builtin::Concat => self.extend(argument(0)?, argument(1)?),
            Builtin::Append => {
                let Value::Ref(slot) = argument(0)? else {
                    return Err(Fault::Internal("push_str without a mutable reference"));
                };
                let extended = self.extend(self.slot(slot as usize)?, argument(1)?)?;
                self.locals[slot as usize] = extended;
                Ok(Value::Unit)
            }
            Builtin::Render => self.render(argument(0)?, argument(1)?),
            Builtin::Equal(expected) => {
                let same = self.display(argument(0)?)? == self.display(argument(1)?)?;
                Ok(Value::Bool(same == expected))
            }
        }
    }

    fn execute(&mut self) -> Result<Value, Fault> {
        let program = self.program;
        loop {
            let current = self.frames.len() - 1;
            let frame = &self.frames[current];
            let base = frame.base;
            let block = &program.functions[frame.function].blocks[frame.block];
            self.steps += block.assigns.len() as u64 + 1;
            if self.steps > self.limits.steps {
                return Err(Fault::Steps(self.limits.steps));
            }
            for assign in &block.assigns {
                let value = match &assign.rvalue {
                    Rvalue::Group(operands) => self.group(base, operands)?,
                    rvalue => self.evaluate(base, rvalue)?,
                };
                self.locals[base + assign.target] = value;
            }
            match &block.terminator {
                Terminator::Goto(next) => self.frames[current].block = *next,
                Terminator::Switch {
                    value,
                    cases,
                    otherwise,
                } => {
                    let value = self.read(base, *value)?;
                    let next = cases
                        .iter()
                        .find(|(case, _)| *case == value)
                        .map_or(*otherwise, |(_, next)| *next);
                    self.frames[current].block = next;
                }
                Terminator::Call {
                    callee: Callee::Function(function),
                    arguments,
                    target,
                    next,
                } => {
                    self.enter(*function, arguments, base, *target, *next)?;
                }
                Terminator::Call {
                    callee: Callee::Builtin(builtin),
                    arguments,
                    target,
                    next,
                } => {
                    self.locals[base + target] = self.library(base, *builtin, arguments)?;
                    self.frames[current].block = *next;
                }
                Terminator::Assert {
                    condition,
                    expected,
                    operation,
                    left,
                    right,
                    next,
                } => {
                    if self.flag(base, *condition)? != *expected {
                        return Err(Fault::Overflow {
                            operation: *operation,
                            left: self.number(base, *left)?,
                            right: self.number(base, *right)?,
                        });
                    }
                    self.frames[current].block = *next;
                }
                Terminator::Return => {
                    let value = self.locals[base];
                    let (target, next) = (self.frames[current].target, self.frames[current].next);
                    self.frames.pop();
                    self.locals.truncate(base);
                    match self.frames.last_mut() {
                        Some(caller) => {
                            self.locals[caller.base + target] = value;
                            caller.block = next;
                        }
                        None => return Ok(value),
                    }
                }
                Terminator::Unreachable => return Err(Fault::Unreachable),
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    I32,
    Bool,
    Unit,
    Never,
    Pair,
    Text,
    Other,
}

impl Kind {
    const TEXT: &'static str = "std::string::String";
    const FORMATTING: [&'static str; 2] = ["core::fmt::rt::Argument", "std::fmt::Arguments"];

    fn of<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<Kind> {
        match ty.kind() {
            ty::Int(ty::IntTy::I32) => Some(Kind::I32),
            ty::Bool => Some(Kind::Bool),
            ty::Never => Some(Kind::Never),
            ty::Str => Some(Kind::Text),
            ty::Tuple(parts) => match parts.as_slice() {
                [] => Some(Kind::Unit),
                [number, flag]
                    if Kind::of(tcx, *number) == Some(Kind::I32)
                        && Kind::of(tcx, *flag) == Some(Kind::Bool) =>
                {
                    Some(Kind::Pair)
                }
                parts => parts
                    .iter()
                    .all(|part| Kind::of(tcx, *part).is_some())
                    .then_some(Kind::Other),
            },
            ty::Ref(_, inner, _) => match inner.kind() {
                ty::Str => Some(Kind::Text),
                ty::Array(element, _) if matches!(element.kind(), ty::Uint(ty::UintTy::U8)) => {
                    Some(Kind::Other)
                }
                _ => Kind::of(tcx, *inner).map(|_| Kind::Other),
            },
            ty::Array(element, _) => Kind::of(tcx, *element).map(|_| Kind::Other),
            ty::Adt(definition, _) => {
                let path = tcx.def_path_str(definition.did());
                if path == Self::TEXT {
                    Some(Kind::Text)
                } else {
                    Self::FORMATTING
                        .contains(&path.as_str())
                        .then_some(Kind::Other)
                }
            }
            _ => None,
        }
    }
}

#[derive(PartialEq)]
struct Finding {
    position: Option<(usize, usize)>,
    weight: u8,
    text: String,
}

impl Finding {
    const PLAIN: u8 = 0;
    const COMPOUND: u8 = 1;
    const EXPANSION: u8 = 2;
    const SPECIFIC: u8 = 3;
}

impl fmt::Display for Finding {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.position {
            Some((line, column)) => write!(out, "line {line}, column {column}: {}", self.text),
            None => write!(out, "{}", self.text),
        }
    }
}

struct Lowering<'tcx> {
    tcx: TyCtxt<'tcx>,
    indices: HashMap<DefId, usize>,
    findings: Vec<Finding>,
    tables: Tables,
}

impl<'tcx> Lowering<'tcx> {
    const ENTRY: &'static str =
        "`pub fn run()` or `pub fn run(x: i32)` returning `i32`, `String` or `&'static str`";

    fn program(tcx: TyCtxt<'tcx>) -> Result<Program, Vec<Finding>> {
        let owners: Vec<LocalDefId> = tcx.hir_body_owners().collect();
        let functions: Vec<LocalDefId> = owners
            .iter()
            .copied()
            .filter(|owner| tcx.def_kind(*owner) == DefKind::Fn)
            .collect();
        let indices = functions
            .iter()
            .enumerate()
            .map(|(index, owner)| (owner.to_def_id(), index))
            .collect();
        let mut lowering = Lowering {
            tcx,
            indices,
            findings: Vec::new(),
            tables: Tables::default(),
        };
        let items = tcx.hir_free_items().map(|item| item.owner_id.def_id);
        for definition in items.chain(owners.iter().copied()) {
            lowering.definition(definition);
        }
        let lowered: Vec<Function> = functions
            .iter()
            .map(|owner| lowering.function(*owner))
            .collect();
        match lowering.entry(&functions) {
            Some((entry, parameters)) if lowering.findings.is_empty() => Ok(Program {
                functions: lowered,
                entry,
                parameters,
                tables: lowering.tables,
            }),
            _ => Err(lowering.verdict()),
        }
    }

    fn verdict(self) -> Vec<Finding> {
        let heaviest: Vec<u8> = self
            .findings
            .iter()
            .map(|finding| {
                let rivals = self
                    .findings
                    .iter()
                    .filter(|other| other.position == finding.position);
                rivals
                    .map(|other| other.weight)
                    .max()
                    .unwrap_or(finding.weight)
            })
            .collect();
        let mut kept: Vec<Finding> = self
            .findings
            .into_iter()
            .zip(heaviest)
            .filter(|(finding, heaviest)| finding.weight == *heaviest)
            .map(|(finding, _)| finding)
            .collect();
        kept.sort_by_key(|finding| finding.position);
        kept
    }

    fn report(&mut self, span: Span, weight: u8, text: String) {
        let (weight, text) = match span
            .macro_backtrace()
            .last()
            .map(|expansion| expansion.kind)
        {
            Some(ExpnKind::Desugaring(kind)) => (Finding::EXPANSION, String::from(kind.descr())),
            Some(kind) => (Finding::EXPANSION, format!("macro `{}`", kind.descr())),
            None => (weight, text),
        };
        let position = self
            .tcx
            .sess
            .source_map()
            .lookup_char_pos(span.source_callsite().lo());
        let finding = Finding {
            position: Some((position.line, position.col.0 + 1)),
            weight,
            text,
        };
        if !self.findings.contains(&finding) {
            self.findings.push(finding);
        }
    }

    fn explain(&mut self, span: Span, text: String) {
        let position = self
            .tcx
            .sess
            .source_map()
            .lookup_char_pos(span.source_callsite().lo());
        let finding = Finding {
            position: Some((position.line, position.col.0 + 1)),
            weight: Finding::SPECIFIC,
            text,
        };
        if !self.findings.contains(&finding) {
            self.findings.push(finding);
        }
    }

    fn definition(&mut self, definition: LocalDefId) {
        let supported = matches!(
            self.tcx.def_kind(definition),
            DefKind::Fn | DefKind::Const | DefKind::Use | DefKind::ExternCrate | DefKind::AnonConst
        );
        if !supported {
            let id = definition.to_def_id();
            let text = format!(
                "{} {}",
                self.tcx.def_descr_article(id),
                self.tcx.def_descr(id)
            );
            self.report(self.tcx.def_span(definition), Finding::PLAIN, text);
        }
    }

    fn entry(&mut self, functions: &[LocalDefId]) -> Option<(usize, usize)> {
        let tcx = self.tcx;
        let found = functions.iter().position(|owner| {
            tcx.item_name(owner.to_def_id()).as_str() == "run"
                && tcx.local_parent(*owner) == CRATE_DEF_ID
        });
        let Some(index) = found else {
            self.findings.push(Finding {
                position: None,
                weight: Finding::PLAIN,
                text: format!("the entry point {} is missing", Self::ENTRY),
            });
            return None;
        };
        let owner = functions[index];
        let body = tcx.optimized_mir(owner.to_def_id());
        let arguments: Vec<Option<Kind>> = body
            .args_iter()
            .map(|local| Kind::of(tcx, body.local_decls[local].ty))
            .collect();
        let fits = tcx.visibility(owner).is_public()
            && (arguments.is_empty() || arguments == [Some(Kind::I32)])
            && matches!(
                Kind::of(tcx, body.return_ty()),
                Some(Kind::I32 | Kind::Text)
            );
        if !fits {
            let text = format!("the entry point must be {}", Self::ENTRY);
            self.report(tcx.def_span(owner), Finding::PLAIN, text);
            return None;
        }
        Some((index, arguments.len()))
    }

    fn function(&mut self, owner: LocalDefId) -> Function {
        let body = self.tcx.optimized_mir(owner.to_def_id());
        for declaration in body.local_decls.iter() {
            if Kind::of(self.tcx, declaration.ty).is_none() {
                self.report(
                    declaration.source_info.span,
                    Finding::PLAIN,
                    format!("type `{}`", declaration.ty),
                );
            }
        }
        let blocks = body
            .basic_blocks
            .iter()
            .map(|data| {
                if data.is_cleanup {
                    Block {
                        assigns: Vec::new(),
                        terminator: Terminator::Unreachable,
                    }
                } else {
                    self.block(body, data)
                }
            })
            .collect();
        Function {
            name: self.tcx.item_name(owner.to_def_id()).to_string(),
            locals: body.local_decls.len(),
            blocks,
        }
    }

    fn block(&mut self, body: &mir::Body<'tcx>, data: &mir::BasicBlockData<'tcx>) -> Block {
        let mut assigns = Vec::new();
        for statement in &data.statements {
            let span = statement.source_info.span;
            match &statement.kind {
                mir::StatementKind::Assign(assign) => {
                    let (place, rvalue) = &**assign;
                    let target = self.target(*place, span);
                    let rvalue = self.rvalue(body, rvalue, span);
                    if let (Some(target), Some(rvalue)) = (target, rvalue) {
                        assigns.push(Assign { target, rvalue });
                    }
                }
                mir::StatementKind::StorageLive(_)
                | mir::StatementKind::StorageDead(_)
                | mir::StatementKind::Nop
                | mir::StatementKind::FakeRead(_)
                | mir::StatementKind::PlaceMention(_)
                | mir::StatementKind::AscribeUserType(..)
                | mir::StatementKind::Coverage(_)
                | mir::StatementKind::ConstEvalCounter
                | mir::StatementKind::BackwardIncompatibleDropHint { .. } => {}
                other => self.report(span, Finding::PLAIN, format!("MIR statement `{other:?}`")),
            }
        }
        Block {
            assigns,
            terminator: self.terminator(body, data.terminator()),
        }
    }

    fn target(&mut self, place: mir::Place<'tcx>, span: Span) -> Option<usize> {
        if place.projection.is_empty() {
            return Some(place.local.as_usize());
        }
        self.report(
            span,
            Finding::PLAIN,
            String::from("assignment through a field, index or reference"),
        );
        None
    }

    fn operand(
        &mut self,
        body: &mir::Body<'tcx>,
        operand: &mir::Operand<'tcx>,
        span: Span,
    ) -> Option<Operand> {
        match operand {
            mir::Operand::Copy(place) | mir::Operand::Move(place) => self.place(body, *place, span),
            mir::Operand::Constant(constant) => self.constant(constant, span).map(Operand::Const),
            other => {
                self.report(span, Finding::PLAIN, format!("MIR operand `{other:?}`"));
                None
            }
        }
    }

    fn place(
        &mut self,
        body: &mir::Body<'tcx>,
        place: mir::Place<'tcx>,
        span: Span,
    ) -> Option<Operand> {
        self.path(body, place.local, place.projection.as_slice(), span)
    }

    fn path(
        &mut self,
        body: &mir::Body<'tcx>,
        local: mir::Local,
        projection: &[mir::PlaceElem<'tcx>],
        span: Span,
    ) -> Option<Operand> {
        let pair = Kind::of(self.tcx, body.local_decls[local].ty) == Some(Kind::Pair);
        let local = local.as_usize();
        match projection {
            [] => Some(Operand::Local(local)),
            [mir::ProjectionElem::Field(field, _)] if pair => Some(if field.as_usize() == 0 {
                Operand::Number(local)
            } else {
                Operand::Flag(local)
            }),
            projection => {
                let steps: Option<Vec<Step>> = projection
                    .iter()
                    .map(|element| match element {
                        mir::ProjectionElem::Field(field, _) => Some(Step::Field(field.as_usize())),
                        mir::ProjectionElem::Deref => Some(Step::Deref),
                        _ => None,
                    })
                    .collect();
                if steps.is_none() {
                    self.report(
                        span,
                        Finding::COMPOUND,
                        String::from("indexing, slicing or access to enum variants"),
                    );
                }
                Some(Operand::Place(local as u32, self.tables.path(steps?)))
            }
        }
    }

    fn constant(&mut self, constant: &mir::ConstOperand<'tcx>, span: Span) -> Option<Value> {
        let ty = constant.const_.ty();
        let evaluated = constant
            .const_
            .eval(
                self.tcx,
                ty::TypingEnv::fully_monomorphized(),
                constant.span,
            )
            .ok();
        let value = match Kind::of(self.tcx, ty) {
            Some(Kind::Text) if matches!(ty.kind(), ty::Ref(_, inner, _) if inner.is_str()) => {
                evaluated
                    .and_then(|value| value.try_get_slice_bytes_for_diagnostics(self.tcx))
                    .and_then(|bytes| std::str::from_utf8(bytes).ok())
                    .map(|text| self.tables.text(text))
            }
            Some(Kind::Other) if Self::nested_text(ty) => match evaluated {
                Some(mir::ConstValue::Scalar(mir::interpret::Scalar::Ptr(pointer, _))) => {
                    let (provenance, offset) = pointer.prov_and_relative_offset();
                    mir::ConstValue::Indirect {
                        alloc_id: provenance.alloc_id(),
                        offset,
                    }
                    .try_get_slice_bytes_for_diagnostics(self.tcx)
                    .and_then(|bytes| std::str::from_utf8(bytes).ok())
                    .map(|text| self.tables.text(text))
                }
                _ => None,
            },
            Some(Kind::Other) if matches!(ty.kind(), ty::Ref(_, inner, _) if matches!(inner.kind(), ty::Array(..))) =>
            {
                return self.template(evaluated, span);
            }
            Some(Kind::Unit) => Some(Value::Unit),
            Some(Kind::I32) => evaluated
                .and_then(|value| value.try_to_scalar_int())
                .map(|number| Value::I32(number.to_i32())),
            Some(Kind::Bool) => evaluated
                .and_then(|value| value.try_to_bool())
                .map(Value::Bool),
            _ => None,
        };
        if value.is_none() {
            self.report(span, Finding::PLAIN, format!("constant of type `{ty}`"));
        }
        value
    }

    fn nested_text(ty: Ty<'tcx>) -> bool {
        matches!(ty.kind(), ty::Ref(_, inner, _) if matches!(inner.kind(), ty::Ref(_, text, _) if text.is_str()))
    }

    fn template(&mut self, value: Option<mir::ConstValue>, span: Span) -> Option<Value> {
        let bytes = match value {
            Some(mir::ConstValue::Scalar(mir::interpret::Scalar::Ptr(pointer, _))) => {
                let (provenance, offset) = pointer.prov_and_relative_offset();
                let memory = self.tcx.global_alloc(provenance.alloc_id()).unwrap_memory();
                let inner = memory.inner();
                let start = usize::try_from(offset.bytes()).ok()?;
                let end = usize::try_from(inner.size().bytes()).ok()?;
                inner.inspect_with_uninit_and_ptr_outside_interpreter(start..end)
            }
            _ => {
                self.explain(span, String::from("a byte string constant"));
                return None;
            }
        };
        match Piece::decode(bytes) {
            Ok(pieces) => Some(self.tables.template(pieces)),
            Err(reason) => {
                self.explain(span, format!("`format!` with {reason}"));
                None
            }
        }
    }

    fn checked(operator: mir::BinOp) -> Option<Arithmetic> {
        match operator {
            mir::BinOp::AddWithOverflow => Some(Arithmetic::Add),
            mir::BinOp::SubWithOverflow => Some(Arithmetic::Sub),
            mir::BinOp::MulWithOverflow => Some(Arithmetic::Mul),
            _ => None,
        }
    }

    fn guarded(operator: mir::BinOp) -> Option<Arithmetic> {
        match operator {
            mir::BinOp::Add => Some(Arithmetic::Add),
            mir::BinOp::Sub => Some(Arithmetic::Sub),
            mir::BinOp::Mul => Some(Arithmetic::Mul),
            _ => None,
        }
    }

    fn comparison(operator: mir::BinOp) -> Option<Comparison> {
        match operator {
            mir::BinOp::Eq => Some(Comparison::Eq),
            mir::BinOp::Ne => Some(Comparison::Ne),
            mir::BinOp::Lt => Some(Comparison::Lt),
            mir::BinOp::Le => Some(Comparison::Le),
            mir::BinOp::Gt => Some(Comparison::Gt),
            mir::BinOp::Ge => Some(Comparison::Ge),
            _ => None,
        }
    }

    fn operator(operator: mir::BinOp) -> (u8, String) {
        match operator {
            mir::BinOp::Div => (Finding::COMPOUND, String::from("division (`/`)")),
            mir::BinOp::Rem => (Finding::COMPOUND, String::from("remainder (`%`)")),
            mir::BinOp::Shl
            | mir::BinOp::ShlUnchecked
            | mir::BinOp::Shr
            | mir::BinOp::ShrUnchecked => (
                Finding::COMPOUND,
                String::from("shift operators (`<<`, `>>`)"),
            ),
            mir::BinOp::BitAnd | mir::BinOp::BitOr | mir::BinOp::BitXor => {
                (Finding::PLAIN, String::from("operators `&`, `|` and `^`"))
            }
            other => (Finding::PLAIN, format!("MIR operator `{other:?}`")),
        }
    }

    fn rvalue(
        &mut self,
        body: &mir::Body<'tcx>,
        rvalue: &mir::Rvalue<'tcx>,
        span: Span,
    ) -> Option<Rvalue> {
        let (weight, text) = match rvalue {
            mir::Rvalue::Use(operand, _) => {
                return self.operand(body, operand, span).map(Rvalue::Use);
            }
            mir::Rvalue::BinaryOp(operator, operands) => {
                let left = self.operand(body, &operands.0, span);
                let right = self.operand(body, &operands.1, span);
                if let Some(operation) = Self::checked(*operator) {
                    return Some(Rvalue::Checked(operation, left?, right?));
                }
                if let Some(comparison) = Self::comparison(*operator) {
                    return Some(Rvalue::Compare(comparison, left?, right?));
                }
                Self::operator(*operator)
            }
            mir::Rvalue::UnaryOp(mir::UnOp::Not, _) => {
                (Finding::PLAIN, String::from("operator `!`"))
            }
            mir::Rvalue::UnaryOp(mir::UnOp::Neg, _) => {
                (Finding::COMPOUND, String::from("negation (`-x`)"))
            }
            mir::Rvalue::Cast(..) => (Finding::PLAIN, String::from("casts and coercions (`as`)")),
            mir::Rvalue::Ref(_, _, place) => match place.projection.as_slice() {
                [] => return Some(Rvalue::Borrow(place.local.as_usize())),
                [rest @ .., mir::ProjectionElem::Deref] => {
                    return self.path(body, place.local, rest, span).map(Rvalue::Use);
                }
                _ => (
                    Finding::COMPOUND,
                    String::from("references to a part of a value"),
                ),
            },
            mir::Rvalue::RawPtr(..) | mir::Rvalue::Reborrow(..) => (
                Finding::PLAIN,
                String::from("raw pointers and reborrowed types"),
            ),
            mir::Rvalue::Aggregate(kind, operands)
                if matches!(
                    **kind,
                    mir::AggregateKind::Tuple | mir::AggregateKind::Array(_)
                ) =>
            {
                let kinds: Vec<Option<Kind>> = operands
                    .iter()
                    .map(|operand| Kind::of(self.tcx, operand.ty(body, self.tcx)))
                    .collect();
                let pair = matches!(**kind, mir::AggregateKind::Tuple)
                    && kinds == [Some(Kind::I32), Some(Kind::Bool)];
                let operands: Vec<Option<Operand>> = operands
                    .iter()
                    .map(|operand| self.operand(body, operand, span))
                    .collect();
                let operands = operands.into_iter().collect::<Option<Vec<Operand>>>()?;
                return Some(match operands.as_slice() {
                    [number, flag] if pair => Rvalue::Pair(*number, *flag),
                    _ => Rvalue::Group(operands),
                });
            }
            mir::Rvalue::Aggregate(..) | mir::Rvalue::Repeat(..) => (
                Finding::PLAIN,
                String::from("structs, enums, closures and repeated arrays"),
            ),
            other => (Finding::PLAIN, format!("MIR value `{other:?}`")),
        };
        self.report(span, weight, text);
        None
    }

    fn terminator(
        &mut self,
        body: &mir::Body<'tcx>,
        terminator: &mir::Terminator<'tcx>,
    ) -> Terminator {
        let span = terminator.source_info.span;
        let lowered = match &terminator.kind {
            mir::TerminatorKind::Goto { target, .. } => Some(Terminator::Goto(target.as_usize())),
            mir::TerminatorKind::Return => Some(Terminator::Return),
            mir::TerminatorKind::Unreachable => Some(Terminator::Unreachable),
            mir::TerminatorKind::SwitchInt { discr, targets } => {
                self.switch(body, discr, targets, span)
            }
            mir::TerminatorKind::Call {
                func,
                args,
                destination,
                target,
                ..
            } => self.call(body, func, args, *destination, *target, span),
            mir::TerminatorKind::Assert {
                cond,
                expected,
                msg,
                target,
                ..
            } => self.assert(body, cond, *expected, msg, target.as_usize(), span),
            mir::TerminatorKind::Drop { target, .. } => Some(Terminator::Goto(target.as_usize())),
            other => {
                self.report(span, Finding::PLAIN, format!("MIR terminator `{other:?}`"));
                None
            }
        };
        lowered.unwrap_or(Terminator::Unreachable)
    }

    fn switch(
        &mut self,
        body: &mir::Body<'tcx>,
        value: &mir::Operand<'tcx>,
        targets: &mir::SwitchTargets,
        span: Span,
    ) -> Option<Terminator> {
        let ty = value.ty(body, self.tcx);
        let cases: Option<Vec<(Value, usize)>> = targets
            .iter()
            .map(|(bits, target)| match Kind::of(self.tcx, ty) {
                Some(Kind::Bool) => Some((Value::Bool(bits != 0), target.as_usize())),
                Some(Kind::I32) => Some((Value::I32(bits as u32 as i32), target.as_usize())),
                _ => None,
            })
            .collect();
        if cases.is_none() {
            self.report(
                span,
                Finding::PLAIN,
                format!("branch on a value of type `{ty}`"),
            );
        }
        let value = self.operand(body, value, span);
        Some(Terminator::Switch {
            value: value?,
            cases: cases?,
            otherwise: targets.otherwise().as_usize(),
        })
    }

    fn call(
        &mut self,
        body: &mir::Body<'tcx>,
        function: &mir::Operand<'tcx>,
        arguments: &[Spanned<mir::Operand<'tcx>>],
        destination: mir::Place<'tcx>,
        next: Option<mir::BasicBlock>,
        span: Span,
    ) -> Option<Terminator> {
        let target = self.target(destination, span);
        let arguments: Vec<Option<Operand>> = arguments
            .iter()
            .map(|argument| self.operand(body, &argument.node, span))
            .collect();
        let callee = match function.const_fn_def() {
            Some((callee, generics)) => {
                let index = self
                    .indices
                    .get(&callee)
                    .copied()
                    .filter(|_| generics.is_empty());
                let found = index
                    .map(Callee::Function)
                    .or_else(|| self.library(callee, generics, span).map(Callee::Builtin));
                if found.is_none() {
                    let path = self.tcx.def_path_str_with_args(callee, generics);
                    self.report(span, Finding::PLAIN, format!("call to `{path}`"));
                }
                found
            }
            None => {
                self.report(span, Finding::PLAIN, String::from("indirect call"));
                None
            }
        };
        if next.is_none() {
            self.report(
                span,
                Finding::PLAIN,
                String::from("call that never returns"),
            );
        }
        Some(Terminator::Call {
            callee: callee?,
            arguments: arguments.into_iter().collect::<Option<Vec<Operand>>>()?,
            target: target?,
            next: next?.as_usize(),
        })
    }

    fn library(
        &mut self,
        callee: DefId,
        generics: ty::GenericArgs<'tcx>,
        span: Span,
    ) -> Option<Builtin> {
        let path = self
            .tcx
            .def_path_str(callee)
            .replace("::<'_>", "")
            .replace("::<'a>", "");
        let types: Vec<String> = generics.types().map(|ty| ty.to_string()).collect();
        let types: Vec<&str> = types.iter().map(String::as_str).collect();
        let shown = |name: &str| matches!(name, "i32" | "bool" | "str" | "&str" | Kind::TEXT);
        let text = |name: &str| matches!(name, "str" | "&str" | Kind::TEXT);
        let builtin = match (path.as_str(), types.as_slice()) {
            ("std::string::String::new", []) => Builtin::Empty,
            ("std::string::String::push_str", []) => Builtin::Append,
            ("std::string::String::as_str", []) => Builtin::View,
            ("std::convert::From::from", [Kind::TEXT, "&str"]) => Builtin::Display,
            ("std::ops::Add::add", [Kind::TEXT, "&str"]) => Builtin::Concat,
            ("std::ops::Deref::deref", [Kind::TEXT]) => Builtin::View,
            ("std::borrow::ToOwned::to_owned", ["str"]) => Builtin::Display,
            ("std::clone::Clone::clone", [Kind::TEXT]) => Builtin::Display,
            ("std::string::ToString::to_string", [name]) if shown(name) => Builtin::Display,
            ("core::fmt::rt::Argument::new_display", [name]) if shown(name) => Builtin::View,
            ("std::cmp::PartialEq::eq", [left, right]) if text(left) && text(right) => {
                Builtin::Equal(true)
            }
            ("std::cmp::PartialEq::ne", [left, right]) if text(left) && text(right) => {
                Builtin::Equal(false)
            }
            ("std::fmt::Arguments::new", _) => Builtin::Render,
            ("std::fmt::Arguments::from_str" | "std::fmt::Arguments::from_str_nonconst", []) => {
                Builtin::Same
            }
            ("std::fmt::format", []) => Builtin::Same,
            (path, [_]) if path.ends_with("::must_use") => Builtin::Same,
            (path, _) if path.starts_with("core::fmt::rt::Argument::new_") => {
                self.explain(
                    span,
                    String::from(
                        "formatting other than `{}` with `i32`, `bool` or text (for example `{:?}` or `{:x}`)",
                    ),
                );
                return None;
            }
            _ => return None,
        };
        Some(builtin)
    }

    fn assert(
        &mut self,
        body: &mir::Body<'tcx>,
        condition: &mir::Operand<'tcx>,
        expected: bool,
        message: &mir::AssertMessage<'tcx>,
        next: usize,
        span: Span,
    ) -> Option<Terminator> {
        let condition = self.operand(body, condition, span);
        let (weight, text) = match message {
            mir::AssertKind::Overflow(operator, left, right) => match Self::guarded(*operator) {
                Some(operation) => {
                    let left = self.operand(body, left, span);
                    let right = self.operand(body, right, span);
                    return Some(Terminator::Assert {
                        condition: condition?,
                        expected,
                        operation,
                        left: left?,
                        right: right?,
                        next,
                    });
                }
                None => Self::operator(*operator),
            },
            mir::AssertKind::OverflowNeg(_) => (Finding::COMPOUND, String::from("negation (`-x`)")),
            mir::AssertKind::DivisionByZero(_) => Self::operator(mir::BinOp::Div),
            mir::AssertKind::RemainderByZero(_) => Self::operator(mir::BinOp::Rem),
            mir::AssertKind::BoundsCheck { .. } => (Finding::COMPOUND, String::from("indexing")),
            other => (Finding::PLAIN, format!("runtime check `{other:?}`")),
        };
        self.report(span, weight, text);
        None
    }
}

#[derive(Clone, Default)]
struct Diagnostics(Arc<Mutex<Vec<u8>>>);

impl Diagnostics {
    fn take(&self) -> String {
        let mut bytes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&std::mem::take(&mut *bytes)).into_owned()
    }
}

impl Write for Diagnostics {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct Snapshot {
    path: PathBuf,
    source: String,
}

impl Snapshot {
    fn refuse() -> io::Error {
        io::Error::other(concat!(
            "rusterpret ",
            env!("CARGO_PKG_VERSION"),
            " reads exactly one source file"
        ))
    }
}

impl FileLoader for Snapshot {
    fn file_exists(&self, path: &Path) -> bool {
        path == self.path || path.exists()
    }

    fn read_file(&self, path: &Path) -> io::Result<String> {
        if path == self.path {
            Ok(self.source.clone())
        } else {
            Err(Self::refuse())
        }
    }

    fn read_binary_file(&self, _path: &Path) -> io::Result<Arc<[u8]>> {
        Err(Self::refuse())
    }

    fn current_directory(&self) -> io::Result<PathBuf> {
        std::env::current_dir()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Trouble {
    Diagnostic,
    Unsupported,
    Runtime,
    Compiler,
}

wire!(enum Trouble { 0 => Diagnostic, 1 => Unsupported, 2 => Runtime, 3 => Compiler });

impl Trouble {
    const HEADER: &'static str = "X-Rusterpret-Error";

    fn status(self) -> Status {
        match self {
            Trouble::Diagnostic | Trouble::Runtime => Status::InternalServerError,
            Trouble::Unsupported => Status::NotImplemented,
            Trouble::Compiler => Status::ServiceUnavailable,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Trouble::Diagnostic => "diagnostic",
            Trouble::Unsupported => "unsupported",
            Trouble::Runtime => "runtime",
            Trouble::Compiler => "compiler",
        }
    }

    fn response(self, report: impl Into<String>) -> Response {
        Response::text(self.status(), report).header(Self::HEADER, self.name())
    }
}

enum Outcome {
    Ready(Program),
    Rejected(Trouble, String),
}

wire!(enum Outcome { 0 => Ready(program), 1 => Rejected(trouble, report) });

struct Job {
    path: String,
    source: String,
}

wire!(struct Job { path, source });

struct Verdict {
    outcome: Outcome,
    retire: bool,
}

wire!(struct Verdict { outcome, retire });

struct Gate;

impl Gate {
    const SETTING: &'static str = "RUSTERPRET_GATE";

    fn pass(path: &str) {
        let Ok(address) = std::env::var(Self::SETTING) else {
            return;
        };
        let Ok(mut stream) = TcpStream::connect(address) else {
            return;
        };
        if writeln!(stream, "analysis {path}").is_err() {
            return;
        }
        let mut answer = String::new();
        let _ = BufReader::new(stream).read_line(&mut answer);
        match answer.trim() {
            "abort" => std::process::abort(),
            "panic" => panic!("the gate asked the analysis of {path} to panic"),
            _ => {}
        }
    }
}

struct Frontend {
    path: String,
    source: String,
    diagnostics: Diagnostics,
    lowered: Option<Result<Program, Vec<Finding>>>,
}

impl Frontend {
    const SCOPE: &'static str = concat!(
        "Version ",
        env!("CARGO_PKG_VERSION"),
        " interprets one source file per page with functions, i32, bool, \
        text (`&str` and `String`), tuples, references to local variables, constants, local variables, \
        `+`, `-`, `*`, comparisons, if/else, loops, direct calls, return values and `format!` with `{}`. \
        A page returns `i32` (sent as plain text) or text (sent as HTML)."
    );

    fn work() -> ExitCode {
        loop {
            let Ok(job) = Packet::receive::<Job>(io::stdin().lock()) else {
                return ExitCode::SUCCESS;
            };
            let verdict = Self::prepare(&job.path, &job.source);
            if Packet::of(&verdict).send(io::stdout().lock()).is_err() || verdict.retire {
                return ExitCode::SUCCESS;
            }
        }
    }

    fn prepare(path: &str, source: &str) -> Verdict {
        let mut frontend = Frontend {
            path: path.to_owned(),
            source: source.to_owned(),
            diagnostics: Diagnostics::default(),
            lowered: None,
        };
        let arguments = [
            "rusterpret",
            "--crate-name=rusterpret_source",
            "--crate-type=lib",
            "--edition=2024",
            "-Coverflow-checks=on",
            "-Zmir-opt-level=0",
            "--",
            path,
        ]
        .map(String::from);
        let compiled = panic::catch_unwind(AssertUnwindSafe(|| {
            rustc_driver::catch_fatal_errors(|| {
                rustc_driver::compiler_entrypoint(&arguments, &mut frontend)
            })
        }));
        let report = frontend.diagnostics.take();
        let retire = compiled.is_err();
        let outcome = match (compiled, frontend.lowered) {
            (Ok(Ok(())), Some(Ok(program))) => {
                if !report.is_empty() {
                    eprint!("{report}");
                }
                Outcome::Ready(program)
            }
            (Ok(Ok(())), Some(Err(findings))) => {
                Outcome::Rejected(Trouble::Unsupported, Self::unsupported(path, &findings))
            }
            (Ok(Ok(())), None) => Outcome::Rejected(
                Trouble::Compiler,
                format!("rusterpret: the compiler stopped before analysing {path}.\n\n{report}"),
            ),
            (Ok(Err(_)), _) => Outcome::Rejected(
                Trouble::Diagnostic,
                format!("rusterpret: {path} does not compile.\n\n{report}"),
            ),
            (Err(_), _) => Outcome::Rejected(
                Trouble::Compiler,
                format!(
                    "rusterpret: the Rust compiler crashed while analysing {path}. A new analysis process serves the next request.\n\n{report}"
                ),
            ),
        };
        Verdict { outcome, retire }
    }

    fn unsupported(path: &str, findings: &[Finding]) -> String {
        let mut text = format!(
            "rusterpret: {path} is valid Rust, but it goes beyond what this version can run.\n\nNot supported yet:\n"
        );
        for finding in findings {
            let _ = writeln!(text, "  {finding}");
        }
        let _ = writeln!(text, "\n{}", Self::SCOPE);
        text
    }
}

impl Callbacks for Frontend {
    fn config(&mut self, config: &mut Config) {
        config.file_loader = Some(Box::new(Snapshot {
            path: PathBuf::from(&self.path),
            source: self.source.clone(),
        }));
        let sink = self.diagnostics.clone();
        config.psess_created = Some(Box::new(move |session| {
            let destination = AutoStream::never(Box::new(sink) as Box<dyn Write + Send>);
            let emitter =
                AnnotateSnippetEmitter::new(destination).sm(Some(session.clone_source_map()));
            session.dcx().set_emitter(Box::new(emitter));
        }));
    }

    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        Gate::pass(&self.path);
        self.lowered = Some(Lowering::program(tcx));
        Compilation::Stop
    }
}

struct Worker {
    child: Child,
    input: ChildStdin,
    output: ChildStdout,
}

impl Worker {
    const FLAG: &'static str = "--worker";

    fn start() -> io::Result<Worker> {
        let mut child = Command::new(std::env::current_exe()?)
            .arg(Self::FLAG)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        match (child.stdin.take(), child.stdout.take()) {
            (Some(input), Some(output)) => Ok(Worker {
                child,
                input,
                output,
            }),
            _ => Err(io::Error::other("the analysis process has no pipes")),
        }
    }

    fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    fn analyse(&mut self, job: &Job) -> io::Result<Verdict> {
        Packet::of(job).send(&mut self.input)?;
        Packet::receive(&mut self.output)
    }

    fn end(mut self) -> String {
        let _ = self.child.kill();
        match self.child.wait() {
            Ok(status) => status.to_string(),
            Err(error) => error.to_string(),
        }
    }
}

#[derive(Default)]
struct Pool {
    idle: Vec<Worker>,
    alive: usize,
}

#[derive(Default)]
struct Workers {
    pool: Mutex<Pool>,
    freed: Condvar,
}

impl Workers {
    const LIMIT: usize = 4;

    fn warm(&self) {
        if let Ok(worker) = self.take() {
            self.give(worker);
        }
    }

    fn take(&self) -> io::Result<Worker> {
        let mut pool = self.pool.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            while let Some(mut worker) = pool.idle.pop() {
                if worker.alive() {
                    return Ok(worker);
                }
                worker.end();
                pool.alive -= 1;
            }
            if pool.alive < Self::LIMIT {
                pool.alive += 1;
                drop(pool);
                return Worker::start().inspect_err(|_| self.lose());
            }
            pool = self
                .freed
                .wait(pool)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    fn give(&self, worker: Worker) {
        let mut pool = self.pool.lock().unwrap_or_else(PoisonError::into_inner);
        pool.idle.push(worker);
        self.freed.notify_one();
    }

    fn lose(&self) {
        let mut pool = self.pool.lock().unwrap_or_else(PoisonError::into_inner);
        pool.alive -= 1;
        self.freed.notify_one();
    }

    fn analyse(&self, job: &Job) -> Outcome {
        let mut worker = match self.take() {
            Ok(worker) => worker,
            Err(error) => {
                return Outcome::Rejected(
                    Trouble::Compiler,
                    format!("rusterpret: the analysis process cannot be started: {error}"),
                );
            }
        };
        match worker.analyse(job) {
            Ok(verdict) if verdict.retire => {
                worker.end();
                self.lose();
                verdict.outcome
            }
            Ok(verdict) => {
                self.give(worker);
                verdict.outcome
            }
            Err(_) => {
                let end = worker.end();
                self.lose();
                Outcome::Rejected(
                    Trouble::Compiler,
                    format!(
                        "rusterpret: the analysis process ended while analysing {} ({end}). A new analysis process serves the next request.",
                        job.path
                    ),
                )
            }
        }
    }
}

struct Prepared {
    version: u64,
    source: String,
    outcome: Outcome,
}

impl Prepared {
    fn lasting(&self) -> bool {
        !matches!(self.outcome, Outcome::Rejected(Trouble::Compiler, _))
    }
}

struct Pending {
    version: u64,
    source: String,
    result: Mutex<Option<Arc<Prepared>>>,
    done: Condvar,
}

impl Pending {
    fn wait(&self) -> Arc<Prepared> {
        let mut result = self.result.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            if let Some(prepared) = result.as_ref() {
                return Arc::clone(prepared);
            }
            result = self
                .done
                .wait(result)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    fn settled(&self) -> bool {
        self.result
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some()
    }

    fn complete(&self, prepared: Arc<Prepared>) {
        *self.result.lock().unwrap_or_else(PoisonError::into_inner) = Some(prepared);
        self.done.notify_all();
    }
}

#[derive(Default)]
struct Slot {
    issued: u64,
    current: Option<Arc<Prepared>>,
    pending: Option<Arc<Pending>>,
}

struct Claim<'a> {
    slot: &'a Mutex<Slot>,
    pending: &'a Arc<Pending>,
}

impl Claim<'_> {
    fn settle(&self, outcome: Outcome) -> Arc<Prepared> {
        let prepared = Arc::new(Prepared {
            version: self.pending.version,
            source: self.pending.source.clone(),
            outcome,
        });
        let mut slot = self.slot.lock().unwrap_or_else(PoisonError::into_inner);
        let newest = slot
            .current
            .as_ref()
            .is_none_or(|current| current.version < prepared.version);
        if newest && prepared.lasting() {
            slot.current = Some(Arc::clone(&prepared));
        }
        if slot
            .pending
            .as_ref()
            .is_some_and(|pending| Arc::ptr_eq(pending, self.pending))
        {
            slot.pending = None;
        }
        drop(slot);
        self.pending.complete(Arc::clone(&prepared));
        prepared
    }
}

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        if !self.pending.settled() {
            self.settle(Outcome::Rejected(
                Trouble::Compiler,
                String::from("rusterpret: the preparation was interrupted."),
            ));
        }
    }
}

#[derive(Clone, Copy)]
enum Share {
    Fresh,
    Shared,
    Reused,
}

impl Share {
    fn name(self) -> &'static str {
        match self {
            Share::Fresh => "fresh",
            Share::Shared => "shared",
            Share::Reused => "reused",
        }
    }
}

#[derive(Default)]
struct Workshop {
    shelf: Mutex<HashMap<PathBuf, Arc<Mutex<Slot>>>>,
    workers: Workers,
}

impl Workshop {
    fn prepared(&self, page: &Script) -> io::Result<(Arc<Prepared>, Share)> {
        let slot = Arc::clone(
            self.shelf
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .entry(page.file.clone())
                .or_default(),
        );
        let (pending, fresh) = {
            let mut slot = slot.lock().unwrap_or_else(PoisonError::into_inner);
            let source = fs::read_to_string(&page.file)?;
            if let Some(current) = slot
                .current
                .as_ref()
                .filter(|current| current.source == source)
            {
                return Ok((Arc::clone(current), Share::Reused));
            }
            match slot
                .pending
                .as_ref()
                .filter(|pending| pending.source == source)
            {
                Some(pending) => (Arc::clone(pending), false),
                None => {
                    slot.issued += 1;
                    let pending = Arc::new(Pending {
                        version: slot.issued,
                        source,
                        result: Mutex::new(None),
                        done: Condvar::new(),
                    });
                    slot.pending = Some(Arc::clone(&pending));
                    (pending, true)
                }
            }
        };
        if !fresh {
            println!(
                "{} waits for the preparation of version {}",
                page.name, pending.version
            );
            return Ok((pending.wait(), Share::Shared));
        }
        let claim = Claim {
            slot: &slot,
            pending: &pending,
        };
        let started = Instant::now();
        let outcome = self.workers.analyse(&Job {
            path: page.name.clone(),
            source: pending.source.clone(),
        });
        let state = match &outcome {
            Outcome::Ready(_) => "ready",
            Outcome::Rejected(trouble, _) => trouble.name(),
        };
        println!(
            "prepared {} version {} in {} ms ({state})",
            page.name,
            pending.version,
            started.elapsed().as_millis()
        );
        if let Some(hidden) = &page.hidden {
            println!("note: {} takes precedence over {hidden}", page.name);
        }
        Ok((claim.settle(outcome), Share::Fresh))
    }
}

struct Script {
    file: PathBuf,
    name: String,
    hidden: Option<String>,
}

enum Page {
    Script(Script),
    File(PathBuf),
    Moved(String),
    Missing(String),
}

struct Site {
    root: PathBuf,
    single: Option<String>,
}

impl Site {
    fn open(target: &str) -> Option<Site> {
        let path = Path::new(target);
        let root = fs::canonicalize(path).ok()?;
        if root.is_dir() {
            return Some(Site { root, single: None });
        }
        (root.is_file() && path.extension().is_some_and(|extension| extension == "rs")).then(|| {
            Site {
                root,
                single: Some(target.to_owned()),
            }
        })
    }

    fn label(&self) -> String {
        self.single
            .clone()
            .unwrap_or_else(|| self.root.display().to_string())
    }

    fn page(&self, path: &str, query: &str) -> Page {
        if let Some(name) = &self.single {
            return if matches!(path, "/" | "/run") {
                Page::Script(Script {
                    file: self.root.clone(),
                    name: name.clone(),
                    hidden: None,
                })
            } else {
                Page::Missing(String::from("Not found. Try /"))
            };
        }
        let missing = || Page::Missing(format!("Not found: {path}"));
        let Some(decoded) = Request::decode(path, false) else {
            return missing();
        };
        let segments: Vec<&str> = decoded.split('/').filter(|part| !part.is_empty()).collect();
        if segments
            .iter()
            .any(|part| part.starts_with('.') || part.contains(['\\', '\0']))
        {
            return missing();
        }
        let relative: PathBuf = segments.iter().collect();
        let Some(last) = segments.last() else {
            return self.entry(Path::new("index"), "/");
        };
        if decoded.ends_with('/') {
            return self.entry(&relative.join("index"), path);
        }
        if Self::source(Path::new(last)) {
            return Page::Missing(format!(
                "Not found: {path}. Rust sources are never delivered. Pages are addressed without .rs, for example {}",
                &decoded[..decoded.len() - 3]
            ));
        }
        if let Some(file) = self.inside(&relative) {
            return Self::file(file, path);
        }
        match self.entry(&relative, path) {
            Page::Missing(message) => match self.root.join(&relative).is_dir() {
                true if query.is_empty() => Page::Moved(format!("{path}/")),
                true => Page::Moved(format!("{path}/?{query}")),
                false if last.contains('.') => missing(),
                false => Page::Missing(message),
            },
            found => found,
        }
    }

    fn entry(&self, base: &Path, path: &str) -> Page {
        let named = |extension: &str| {
            let mut name = base.as_os_str().to_owned();
            name.push(extension);
            PathBuf::from(name)
        };
        let (program, page) = (named(".rs"), named(".html"));
        match (self.inside(&program), self.inside(&page)) {
            (Some(file), html) => Page::Script(Script {
                file,
                name: program.display().to_string(),
                hidden: html.map(|_| page.display().to_string()),
            }),
            (None, Some(file)) => Self::file(file, path),
            (None, None) => Page::Missing(format!(
                "Not found: {path}. Rusterpret looks for {} and {}.",
                program.display(),
                page.display()
            )),
        }
    }

    fn source(file: &Path) -> bool {
        file.extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("rs"))
    }

    fn file(file: PathBuf, path: &str) -> Page {
        if Self::source(&file) {
            Page::Missing(format!("Not found: {path}"))
        } else {
            Page::File(file)
        }
    }

    fn inside(&self, relative: &Path) -> Option<PathBuf> {
        let file = fs::canonicalize(self.root.join(relative)).ok()?;
        let visible = file.strip_prefix(&self.root).ok()?.components().all(
            |component| matches!(component, std::path::Component::Normal(part) if !part.to_string_lossy().starts_with('.')),
        );
        (visible && file.is_file()).then_some(file)
    }
}

struct MediaType;

impl MediaType {
    const TEXT: &'static str = "text/plain; charset=utf-8";
    const HTML: &'static str = "text/html; charset=utf-8";

    fn of(file: &Path) -> &'static str {
        let extension = file
            .extension()
            .map(|extension| extension.to_string_lossy().to_ascii_lowercase());
        match extension.as_deref() {
            Some("html" | "htm") => Self::HTML,
            Some("css") => "text/css; charset=utf-8",
            Some("js" | "mjs") => "text/javascript; charset=utf-8",
            Some("json" | "map") => "application/json",
            Some("webmanifest") => "application/manifest+json",
            Some("txt" | "md") => Self::TEXT,
            Some("xml") => "application/xml",
            Some("svg") => "image/svg+xml",
            Some("png") => "image/png",
            Some("jpg" | "jpeg") => "image/jpeg",
            Some("gif") => "image/gif",
            Some("webp") => "image/webp",
            Some("avif") => "image/avif",
            Some("ico") => "image/x-icon",
            Some("wasm") => "application/wasm",
            Some("woff") => "font/woff",
            Some("woff2") => "font/woff2",
            Some("pdf") => "application/pdf",
            Some("mp4") => "video/mp4",
            Some("webm") => "video/webm",
            Some("mp3") => "audio/mpeg",
            _ => "application/octet-stream",
        }
    }
}

#[derive(Clone, Copy)]
enum Status {
    Ok,
    MovedPermanently,
    BadRequest,
    NotFound,
    MethodNotAllowed,
    RequestTimeout,
    HeaderTooLarge,
    InternalServerError,
    NotImplemented,
    ServiceUnavailable,
}

impl Status {
    fn line(self) -> &'static str {
        match self {
            Status::Ok => "200 OK",
            Status::MovedPermanently => "301 Moved Permanently",
            Status::BadRequest => "400 Bad Request",
            Status::NotFound => "404 Not Found",
            Status::MethodNotAllowed => "405 Method Not Allowed",
            Status::RequestTimeout => "408 Request Timeout",
            Status::HeaderTooLarge => "431 Request Header Fields Too Large",
            Status::InternalServerError => "500 Internal Server Error",
            Status::NotImplemented => "501 Not Implemented",
            Status::ServiceUnavailable => "503 Service Unavailable",
        }
    }
}

struct Response {
    status: Status,
    media: &'static str,
    body: Vec<u8>,
    stream: Option<(fs::File, u64)>,
    headers: Vec<(&'static str, String)>,
}

impl Response {
    const FIXED_HEADERS: &'static str = "Cache-Control: no-store\r\n\
        X-Content-Type-Options: nosniff\r\n\
        Referrer-Policy: no-referrer\r\n\
        Connection: close\r\n";
    const PAGE_POLICY: &'static str = "default-src 'self'; frame-ancestors 'none'";
    const STRICT_POLICY: &'static str = "default-src 'none'; frame-ancestors 'none'";

    fn text(status: Status, body: impl Into<String>) -> Response {
        Response {
            status,
            media: MediaType::TEXT,
            body: body.into().into_bytes(),
            stream: None,
            headers: Vec::new(),
        }
    }

    fn file(media: &'static str, body: Vec<u8>) -> Response {
        Response {
            status: Status::Ok,
            media,
            body,
            stream: None,
            headers: Vec::new(),
        }
    }

    fn open(media: &'static str, file: fs::File, length: u64) -> Response {
        Response {
            status: Status::Ok,
            media,
            body: Vec::new(),
            stream: Some((file, length)),
            headers: Vec::new(),
        }
    }

    fn policy(&self) -> &'static str {
        if self.media == MediaType::HTML {
            Self::PAGE_POLICY
        } else {
            Self::STRICT_POLICY
        }
    }

    fn header(mut self, name: &'static str, value: impl Into<String>) -> Response {
        self.headers.push((name, value.into()));
        self
    }

    fn summary(&self) -> String {
        let mut summary = String::from(self.status.line());
        for (name, value) in &self.headers {
            let _ = write!(summary, " {name}={value}");
        }
        summary
    }

    fn send(&self, stream: &mut TcpStream) -> io::Result<()> {
        let mut head = format!(
            "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Security-Policy: {}\r\n{}Content-Length: {}\r\n",
            self.status.line(),
            self.media,
            self.policy(),
            Self::FIXED_HEADERS,
            self.stream
                .as_ref()
                .map_or(self.body.len() as u64, |(_, length)| *length)
        );
        for (name, value) in &self.headers {
            let _ = write!(head, "{name}: {value}\r\n");
        }
        head.push_str("\r\n");
        let mut message = head.into_bytes();
        message.extend_from_slice(&self.body);
        stream.write_all(&message)?;
        if let Some((file, length)) = &self.stream {
            let copied = io::copy(&mut file.take(*length), stream)?;
            if copied != *length {
                return Err(io::Error::other("the file shrank while it was sent"));
            }
        }
        Ok(())
    }
}

struct Request {
    method: String,
    target: String,
}

impl Request {
    const HEAD_LIMIT: usize = 8 * 1024;

    fn read(stream: &mut TcpStream) -> Result<Request, Option<Response>> {
        let mut head = Vec::new();
        let mut chunk = [0u8; 1024];
        loop {
            let count = match stream.read(&mut chunk) {
                Ok(count) if count > 0 => count,
                _ if head.is_empty() => return Err(None),
                Ok(_) => {
                    return Err(Some(Response::text(
                        Status::BadRequest,
                        "Incomplete HTTP request.",
                    )));
                }
                Err(_) => {
                    return Err(Some(Response::text(
                        Status::RequestTimeout,
                        "The request did not arrive in time.",
                    )));
                }
            };
            let scanned = head.len().saturating_sub(3);
            head.extend_from_slice(&chunk[..count]);
            if head[scanned..]
                .windows(4)
                .any(|window| window == b"\r\n\r\n")
            {
                break;
            }
            if head.len() > Self::HEAD_LIMIT {
                return Err(Some(Response::text(
                    Status::HeaderTooLarge,
                    "The request header is too large.",
                )));
            }
        }
        Self::parse(&head).ok_or_else(|| {
            Some(Response::text(
                Status::BadRequest,
                "Malformed HTTP request.",
            ))
        })
    }

    fn parse(head: &[u8]) -> Option<Request> {
        let line = std::str::from_utf8(head).ok()?.split("\r\n").next()?;
        let mut parts = line.split(' ');
        let (method, target, version) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() || !version.starts_with("HTTP/1.") || !target.starts_with('/') {
            return None;
        }
        Some(Request {
            method: method.to_owned(),
            target: target.to_owned(),
        })
    }

    fn route(&self) -> (&str, &str) {
        self.target.split_once('?').unwrap_or((&self.target, ""))
    }

    fn summary(&self) -> String {
        let text = format!("{} {}", self.method, self.target);
        text.chars()
            .map(|character| {
                if character.is_control() {
                    '?'
                } else {
                    character
                }
            })
            .collect()
    }

    fn integer(&self, name: &str) -> Result<Option<i32>, String> {
        let mut values = self.route().1.split('&').filter_map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            (Self::decode(key, true).as_deref() == Some(name)).then(|| Self::decode(value, true))
        });
        match (values.next(), values.next()) {
            (None, _) => Ok(None),
            (Some(_), Some(_)) => Err(format!("Parameter {name} was given more than once.")),
            (Some(value), None) => value
                .and_then(|text| text.parse::<i32>().ok())
                .map(Some)
                .ok_or_else(|| {
                    format!(
                        "Parameter {name} must be an integer in the i32 range ({} to {}).",
                        i32::MIN,
                        i32::MAX
                    )
                }),
        }
    }

    fn decode(text: &str, query: bool) -> Option<String> {
        let mut bytes = Vec::with_capacity(text.len());
        let mut rest = text.bytes();
        while let Some(byte) = rest.next() {
            match byte {
                b'+' if query => bytes.push(b' '),
                b'%' => {
                    let high = char::from(rest.next()?).to_digit(16)?;
                    let low = char::from(rest.next()?).to_digit(16)?;
                    bytes.push((high * 16 + low) as u8);
                }
                other => bytes.push(other),
            }
        }
        String::from_utf8(bytes).ok()
    }
}

struct Server {
    site: Site,
    workshop: Workshop,
    limits: Limits,
}

impl Server {
    const PORT: u16 = 8787;
    const PATIENCE: Duration = Duration::from_secs(5);
    const LINGER: Duration = Duration::from_millis(200);

    fn serve(self, port: u16) -> io::Result<()> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
        println!(
            "rusterpret {} serving {}",
            env!("CARGO_PKG_VERSION"),
            self.site.label()
        );
        println!("http://{}/", listener.local_addr()?);
        self.workshop.workers.warm();
        let server = Arc::new(self);
        for connection in listener.incoming() {
            let stream = match connection {
                Ok(stream) => stream,
                Err(error) => {
                    eprintln!("connection not accepted: {error}");
                    continue;
                }
            };
            let server = Arc::clone(&server);
            if let Err(error) = thread::Builder::new().spawn(move || server.handle(stream)) {
                eprintln!("connection not handled: {error}");
            }
        }
        Ok(())
    }

    fn handle(&self, mut stream: TcpStream) {
        let timeouts = stream
            .set_read_timeout(Some(Self::PATIENCE))
            .and_then(|()| stream.set_write_timeout(Some(Self::PATIENCE)));
        if let Err(error) = timeouts {
            eprintln!("connection dropped: {error}");
            return;
        }
        let (summary, response) = match Request::read(&mut stream) {
            Ok(request) => (request.summary(), self.respond(&request)),
            Err(Some(response)) => (String::from("unreadable request"), response),
            Err(None) => return,
        };
        println!("{summary} -> {}", response.summary());
        match response.send(&mut stream) {
            Ok(()) => Self::close(&mut stream),
            Err(error) => eprintln!("response not delivered: {error}"),
        }
    }

    fn close(stream: &mut TcpStream) {
        if stream.shutdown(Shutdown::Write).is_err()
            || stream.set_read_timeout(Some(Self::LINGER)).is_err()
        {
            return;
        }
        let mut rest = [0u8; 1024];
        let mut budget = 64;
        while budget > 0 && matches!(stream.read(&mut rest), Ok(count) if count > 0) {
            budget -= 1;
        }
    }

    fn respond(&self, request: &Request) -> Response {
        if request.method != "GET" {
            return Response::text(Status::MethodNotAllowed, "Only GET is supported.")
                .header("Allow", "GET");
        }
        let (path, query) = request.route();
        match self.site.page(path, query) {
            Page::Script(script) => self.script(request, &script),
            Page::File(file) => match fs::File::open(&file)
                .and_then(|opened| opened.metadata().map(|data| (opened, data.len())))
            {
                Ok((opened, length)) => Response::open(MediaType::of(&file), opened, length),
                Err(_) => Response::text(Status::NotFound, format!("Not found: {path}")),
            },
            Page::Moved(location) => {
                Response::text(Status::MovedPermanently, format!("Moved to {location}"))
                    .header("Location", location)
            }
            Page::Missing(message) => Response::text(Status::NotFound, message),
        }
    }

    fn script(&self, request: &Request, script: &Script) -> Response {
        let x = match request.integer("x") {
            Ok(x) => x,
            Err(message) => return Response::text(Status::BadRequest, message),
        };
        let (prepared, share) = match self.workshop.prepared(script) {
            Ok(prepared) => prepared,
            Err(error) => {
                return Response::text(
                    Status::InternalServerError,
                    format!("rusterpret: cannot read {}: {error}", script.name),
                );
            }
        };
        let response = match &prepared.outcome {
            Outcome::Ready(program) => self.execute(program, x),
            Outcome::Rejected(trouble, report) => trouble.response(report.clone()),
        };
        let response = response
            .header("X-Rusterpret-Version", prepared.version.to_string())
            .header("X-Rusterpret-Prepared", share.name());
        match &script.hidden {
            Some(hidden) => response.header("X-Rusterpret-Hidden", hidden.clone()),
            None => response,
        }
    }

    fn execute(&self, program: &Program, x: Option<i32>) -> Response {
        let arguments = match (program.parameters, x) {
            (0, _) => Vec::new(),
            (_, Some(x)) => vec![x],
            (_, None) => {
                return Response::text(
                    Status::BadRequest,
                    "Parameter x is missing: `run` takes `x: i32`. Example: /?x=7",
                );
            }
        };
        match Machine::run(program, self.limits, &arguments) {
            Ok(run) => {
                let response = match run.answer {
                    Answer::Text(text) => Response::file(MediaType::HTML, text.into_bytes()),
                    Answer::Number(number) => Response::text(Status::Ok, number.to_string()),
                };
                response.header("X-Rusterpret-Steps", run.steps.to_string())
            }
            Err(failure) => Trouble::Runtime.response(failure.to_string()),
        }
    }
}

struct Cli;

impl Cli {
    const USAGE: &'static str = "usage: rusterpret [serve] [<folder> | <file.rs>] [--port <port>]";

    fn run() -> ExitCode {
        let arguments: Vec<String> = std::env::args_os()
            .skip(1)
            .filter_map(|argument| argument.into_string().ok())
            .collect();
        let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
        if arguments == [Worker::FLAG] {
            return Frontend::work();
        }
        let rest = match arguments.as_slice() {
            ["serve", rest @ ..] => rest,
            rest => rest,
        };
        let (target, rest) = match rest {
            [first, rest @ ..] if !first.starts_with("--") => (*first, rest),
            rest => (".", rest),
        };
        let port = match rest {
            [] => Some(Server::PORT),
            ["--port", port] => port.parse::<u16>().ok(),
            _ => None,
        };
        let Some(port) = port else {
            eprintln!("{}", Self::USAGE);
            return ExitCode::from(2);
        };
        let Some(site) = Site::open(target) else {
            eprintln!("rusterpret: {target} is neither a folder nor a readable .rs file");
            return ExitCode::from(2);
        };
        let server = Server {
            site,
            workshop: Workshop::default(),
            limits: Limits::DEFAULT,
        };
        match server.serve(port) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("rusterpret: cannot serve on 127.0.0.1:{port}: {error}");
                ExitCode::FAILURE
            }
        }
    }
}

fn main() -> ExitCode {
    Cli::run()
}
