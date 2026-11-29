#![feature(rustc_private)]

extern crate rustc_abi;
extern crate rustc_attr_ir;
extern crate rustc_driver;
extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_span;

use std::collections::{HashMap, VecDeque};
use std::fmt::{self, Write as _};
use std::fs;
use std::hash::{BuildHasher, DefaultHasher, Hash, Hasher, RandomState};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitCode, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rustc_abi::{ExternAbi, Primitive, TagEncoding, VariantIdx, Variants};
use rustc_attr_ir::lang_items::LangItem;
use rustc_driver::{Callbacks, Compilation};
use rustc_errors::AutoStream;
use rustc_errors::annotate_snippet_emitter_writer::AnnotateSnippetEmitter;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, DefId, LocalDefId};
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::mir;
use rustc_middle::mir::interpret::{AllocId, Allocation, GlobalAlloc, Scalar};
use rustc_middle::ty::layout::{LayoutCx, TyAndLayout};
use rustc_middle::ty::{self, Instance, Ty, TyCtxt};
use rustc_span::source_map::FileLoader;
use rustc_span::{DUMMY_SP, Span, Spanned, Symbol};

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

    fn read(mut input: impl Read) -> io::Result<Packet> {
        let mut size = [0u8; 8];
        input.read_exact(&mut size)?;
        let size = usize::try_from(u64::from_le_bytes(size))
            .ok()
            .filter(|size| *size <= Self::LIMIT)
            .ok_or_else(|| io::Error::other("a message of impossible size"))?;
        let mut bytes = vec![0; size];
        input.read_exact(&mut bytes)?;
        Ok(Packet(bytes))
    }

    fn open<T: Wire>(&self) -> io::Result<T> {
        T::take(&mut Reader(&self.0)).ok_or_else(|| io::Error::other("a malformed message"))
    }

    fn receive<T: Wire>(input: impl Read) -> io::Result<T> {
        Self::read(input)?.open()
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
        packet.0.extend_from_slice(&self.to_le_bytes());
    }

    fn take(reader: &mut Reader<'_>) -> Option<u32> {
        let (number, rest) = reader.0.split_first_chunk::<4>()?;
        reader.0 = rest;
        Some(u32::from_le_bytes(*number))
    }
}

impl Wire for u128 {
    fn put(&self, packet: &mut Packet) {
        packet.0.extend_from_slice(&self.to_le_bytes());
    }

    fn take(reader: &mut Reader<'_>) -> Option<u128> {
        let (number, rest) = reader.0.split_first_chunk::<16>()?;
        reader.0 = rest;
        Some(u128::from_le_bytes(*number))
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

impl<K: Wire + Eq + Hash, V: Wire> Wire for HashMap<K, V> {
    fn put(&self, packet: &mut Packet) {
        self.len().put(packet);
        for (key, value) in self {
            key.put(packet);
            value.put(packet);
        }
    }

    fn take(reader: &mut Reader<'_>) -> Option<HashMap<K, V>> {
        let length = usize::take(reader)?;
        (0..length)
            .map(|_| Some((K::take(reader)?, V::take(reader)?)))
            .collect()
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

macro_rules! real {
    ($value:expr, $other:expr, $third:expr, $code:expr) => {
        match $code {
            0 => $value.sqrt(),
            1 => $value.floor(),
            2 => $value.ceil(),
            3 => $value.trunc(),
            4 => $value.round(),
            5 => $value.abs(),
            6 => $value.exp(),
            7 => $value.exp2(),
            8 => $value.ln(),
            9 => $value.log10(),
            10 => $value.log2(),
            11 => $value.sin(),
            12 => $value.cos(),
            13 => $value.tan(),
            14 => $value.asin(),
            15 => $value.acos(),
            16 => $value.atan(),
            17 => $value.sinh(),
            18 => $value.cosh(),
            19 => $value.tanh(),
            20 => $value.cbrt(),
            21 => $value.round_ties_even(),
            22 => $value.exp_m1(),
            23 => $value.ln_1p(),
            24 => $value.acosh(),
            25 => $value.asinh(),
            100 => $value.powf($other),
            101 => $value.atan2($other),
            102 => $value.hypot($other),
            104 if $value <= $other => 0.0,
            104 => $value - $other,
            200 => $value.mul_add($other, $third),
            _ => $value % $other,
        }
    };
}

#[derive(Clone, Copy, PartialEq)]
enum Binary {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    And,
    Or,
    Xor,
    Shl,
    Shr,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Cmp,
}

wire!(enum Binary {
    0 => Add,
    1 => Sub,
    2 => Mul,
    3 => Div,
    4 => Rem,
    5 => And,
    6 => Or,
    7 => Xor,
    8 => Shl,
    9 => Shr,
    10 => Eq,
    11 => Ne,
    12 => Lt,
    13 => Le,
    14 => Gt,
    15 => Ge,
    16 => Cmp,
});

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Unsigned,
    Signed,
    Float,
}

wire!(enum Kind { 0 => Unsigned, 1 => Signed, 2 => Float });

#[derive(Clone, Copy, PartialEq)]
enum Host {
    Nothing,
    Allocate,
    AllocateZeroed,
    Release,
    Resize,
    Panic,
    Abort,
    Fill,
    Move,
    Compare,
    CountOnes,
    LeadingZeros,
    TrailingZeros,
    SwapBytes,
    ReverseBits,
    RotateLeft,
    RotateRight,
    Math(u8),
    Random,
    Write,
    Clock,
    Unwind,
    Resume,
    Caught,
    Variable,
    Kernel,
}

impl Host {
    const UNARY: [&'static str; 26] = [
        "sqrt",
        "floor",
        "ceil",
        "trunc",
        "round",
        "fabs",
        "exp",
        "exp2",
        "log",
        "log10",
        "log2",
        "sin",
        "cos",
        "tan",
        "asin",
        "acos",
        "atan",
        "sinh",
        "cosh",
        "tanh",
        "cbrt",
        "roundeven",
        "expm1",
        "log1p",
        "acosh",
        "asinh",
    ];
    const BINARY: [&'static str; 5] = ["pow", "atan2", "hypot", "fmod", "fdim"];
    const TERNARY: [&'static str; 1] = ["fma"];
    const POWERS: [(&'static str, u32); 2] = [("__powidf2", 8), ("__powisf2", 4)];
    const PAIRS: u8 = 100;
    const TRIPLES: u8 = 200;
    const POWER: u8 = 250;
    const THREAD: u64 = if cfg!(target_arch = "aarch64") {
        178
    } else {
        186
    };
    const SYSTEM: [(&'static str, &'static [u32], u32, Host); 15] = [
        ("__rust_alloc", &[8, 8], 8, Host::Allocate),
        ("__rust_alloc_zeroed", &[8, 8], 8, Host::AllocateZeroed),
        ("__rust_dealloc", &[8, 8, 8], 0, Host::Release),
        ("__rust_realloc", &[8, 8, 8, 8], 8, Host::Resize),
        ("getrandom", &[8, 8, 4], 8, Host::Random),
        ("write", &[4, 8, 8], 8, Host::Write),
        ("clock_gettime", &[4, 8], 4, Host::Clock),
        ("abort", &[], 0, Host::Abort),
        ("miri_start_unwind", &[8], 0, Host::Unwind),
        ("_Unwind_RaiseException", &[8], 4, Host::Unwind),
        ("getenv", &[8], 8, Host::Variable),
        ("syscall", &[8], 8, Host::Kernel),
        ("miri_backtrace_size", &[8], 8, Host::Nothing),
        ("miri_get_backtrace", &[8, 8], 0, Host::Nothing),
        ("__cxa_thread_atexit_impl", &[8, 8, 8], 4, Host::Nothing),
    ];

    fn system(name: &str) -> Option<(&'static [u32], u32, Host)> {
        Self::SYSTEM
            .iter()
            .find(|(known, ..)| *known == name)
            .map(|(_, parameters, result, host)| (*parameters, *result, *host))
    }

    fn math(name: &str) -> Option<(Host, u32)> {
        if let Some((_, size)) = Self::POWERS.iter().find(|(known, _)| *known == name) {
            return Some((Host::Math(Self::POWER), *size));
        }
        let known = |stem: &str| {
            let found = |names: &[&str], from: u8| {
                let index = names.iter().position(|known| *known == stem)?;
                Some(from + index as u8)
            };
            found(&Self::UNARY, 0)
                .or_else(|| found(&Self::BINARY, Self::PAIRS))
                .or_else(|| found(&Self::TERNARY, Self::TRIPLES))
        };
        let sized = [("f64", 8), ("f32", 4), ("f", 4), ("", 8)];
        sized.iter().find_map(|(suffix, size)| {
            let code = known(name.strip_suffix(suffix)?)?;
            Some((Host::Math(code), *size))
        })
    }
}

wire!(enum Host {
    0 => Nothing,
    1 => Allocate,
    2 => AllocateZeroed,
    3 => Release,
    4 => Resize,
    5 => Panic,
    6 => Abort,
    7 => Fill,
    8 => Move,
    9 => Compare,
    10 => CountOnes,
    11 => LeadingZeros,
    12 => TrailingZeros,
    13 => SwapBytes,
    14 => ReverseBits,
    15 => RotateLeft,
    16 => RotateRight,
    17 => Math(code),
    18 => Random,
    19 => Write,
    20 => Clock,
    21 => Unwind,
    22 => Resume,
    23 => Caught,
    24 => Variable,
    25 => Kernel,
});

#[derive(Clone, Copy)]
enum Op {
    Copy {
        dst: u32,
        src: u32,
        size: u32,
    },
    Copy4 {
        dst: u32,
        src: u32,
    },
    Copy8 {
        dst: u32,
        src: u32,
    },
    Load {
        dst: u32,
        pointer: u32,
        offset: i32,
        size: u32,
    },
    Store {
        pointer: u32,
        offset: i32,
        src: u32,
        size: u32,
    },
    Address {
        dst: u32,
        of: u32,
    },
    Offset {
        dst: u32,
        pointer: u32,
        index: u32,
        stride: u32,
    },
    Fill {
        dst: u32,
        src: u32,
        size: u32,
        count: u32,
    },
    Int {
        op: Binary,
        size: u8,
        signed: bool,
        dst: u32,
        left: u32,
        right: u32,
    },
    Wide {
        op: Binary,
        signed: bool,
        dst: u32,
        left: u32,
        right: u32,
    },
    Float {
        op: Binary,
        size: u8,
        dst: u32,
        left: u32,
        right: u32,
    },
    Checked {
        op: Binary,
        size: u8,
        signed: bool,
        dst: u32,
        flag: u32,
        left: u32,
        right: u32,
    },
    Saturate {
        op: Binary,
        size: u8,
        signed: bool,
        dst: u32,
        left: u32,
        right: u32,
    },
    Not {
        size: u8,
        dst: u32,
        src: u32,
    },
    Neg {
        size: u8,
        float: bool,
        dst: u32,
        src: u32,
    },
    Cast {
        dst: u32,
        src: u32,
        from: u8,
        source: Kind,
        to: u8,
        target: Kind,
    },
    Niche {
        dst: u32,
        size: u8,
        tag: u32,
        width: u8,
        start: u64,
        last: u32,
        first: u32,
        untagged: u32,
    },
    Jump {
        target: u32,
    },
    Branch {
        src: u32,
        size: u8,
        value: u64,
        then: u32,
        otherwise: u32,
    },
    Switch {
        src: u32,
        size: u8,
        table: u32,
    },
    Call {
        function: u32,
        arguments: u32,
        dst: u32,
        next: u32,
    },
    CallPointer {
        pointer: u32,
        arguments: u32,
        dst: u32,
        next: u32,
    },
    Return,
    Host {
        function: Host,
        size: u32,
        arguments: u32,
        dst: u32,
    },
    Trap {
        reason: u32,
    },
}

wire!(enum Op {
    0 => Copy { dst, src, size },
    1 => Copy4 { dst, src },
    2 => Copy8 { dst, src },
    3 => Load { dst, pointer, offset, size },
    4 => Store { pointer, offset, src, size },
    5 => Address { dst, of },
    6 => Offset { dst, pointer, index, stride },
    7 => Fill { dst, src, size, count },
    8 => Int { op, size, signed, dst, left, right },
    9 => Wide { op, signed, dst, left, right },
    10 => Float { op, size, dst, left, right },
    11 => Checked { op, size, signed, dst, flag, left, right },
    12 => Not { size, dst, src },
    13 => Neg { size, float, dst, src },
    14 => Cast { dst, src, from, source, to, target },
    15 => Niche { dst, size, tag, width, start, last, first, untagged },
    16 => Jump { target },
    17 => Branch { src, size, value, then, otherwise },
    18 => Switch { src, size, table },
    19 => Call { function, arguments, dst, next },
    20 => CallPointer { pointer, arguments, dst, next },
    21 => Return,
    22 => Host { function, size, arguments, dst },
    23 => Trap { reason },
    24 => Saturate { op, size, signed, dst, left, right },
});

#[derive(Clone)]
struct Table {
    cases: Vec<(u128, u32)>,
    otherwise: u32,
}

wire!(struct Table { cases, otherwise });

#[derive(Clone)]
struct Function {
    name: String,
    local: bool,
    frame: u32,
    parameters: Vec<(u32, u32)>,
    result: (u32, u32),
    code: Vec<Op>,
    lists: Vec<Vec<u32>>,
    tables: Vec<Table>,
    landings: Vec<(u32, u32)>,
}

wire!(struct Function { name, local, frame, parameters, result, code, lists, tables, landings });

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Integer { size: u8, signed: bool },
    Flag,
    Text,
}

wire!(enum Shape { 0 => Integer { size, signed }, 1 => Flag, 2 => Text });

impl Shape {
    fn bounds(size: u8, signed: bool) -> (i128, i128) {
        let bits = 8 * u32::from(size);
        if signed {
            (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1)
        } else {
            (0, (1i128 << bits) - 1)
        }
    }

    fn parse(self, text: &str) -> Option<Input> {
        match self {
            Shape::Integer { size, signed } => {
                let number = text.parse::<i128>().ok()?;
                let (low, high) = Self::bounds(size, signed);
                (low..=high)
                    .contains(&number)
                    .then(|| Input::Bytes(number.to_le_bytes()[..usize::from(size)].to_vec()))
            }
            Shape::Flag => match text {
                "true" => Some(Input::Bytes(vec![1])),
                "false" => Some(Input::Bytes(vec![0])),
                _ => None,
            },
            Shape::Text => Some(Input::Text(text.to_owned())),
        }
    }

    fn expectation(self, shown: &str) -> String {
        match self {
            Shape::Integer { size, signed } => {
                let (low, high) = Self::bounds(size, signed);
                format!("must be an integer in the {shown} range ({low} to {high})")
            }
            Shape::Flag => String::from("must be `true` or `false`"),
            Shape::Text => String::from("must be text"),
        }
    }

    fn example(self) -> &'static str {
        match self {
            Shape::Integer { .. } => "7",
            Shape::Flag => "true",
            Shape::Text => "text",
        }
    }
}

struct Parameter {
    name: String,
    shown: String,
    shape: Shape,
}

wire!(struct Parameter { name, shown, shape });

#[derive(Clone, Copy)]
enum Output {
    Integer { size: u8, signed: bool },
    Text { owned: bool },
}

wire!(enum Output { 0 => Integer { size, signed }, 1 => Text { owned } });

struct Program {
    functions: Vec<Function>,
    entry: u32,
    viewer: u32,
    parameters: Vec<Parameter>,
    output: Output,
    image: Vec<u8>,
    reasons: Vec<String>,
    kept: u32,
    added: u32,
}

wire!(struct Program { functions, entry, viewer, parameters, output, image, reasons, kept, added });

#[derive(Clone, Copy)]
struct Limits {
    steps: u64,
    depth: usize,
    memory: usize,
    stack: usize,
}

impl Limits {
    const DEFAULT: Limits = Limits {
        steps: 100_000_000,
        depth: 1_000,
        memory: 64 * 1024 * 1024,
        stack: 4 * 1024 * 1024,
    };
}

enum Fault {
    Steps(u64),
    Depth(usize),
    Memory(usize),
    Stack(usize),
    Access(u64),
    Division,
    Panic(String),
    Abort,
    Unsupported(String),
    Internal(&'static str),
    Unwind,
}

impl fmt::Display for Fault {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fault::Steps(limit) => write!(out, "step limit of {limit} exceeded"),
            Fault::Depth(limit) => write!(out, "call depth limit of {limit} exceeded"),
            Fault::Memory(limit) => write!(
                out,
                "memory limit of {} MiB exceeded",
                limit / (1024 * 1024)
            ),
            Fault::Stack(limit) => {
                write!(out, "stack limit of {} MiB exceeded", limit / (1024 * 1024))
            }
            Fault::Access(address) => {
                write!(out, "invalid memory access at address {address:#x}")
            }
            Fault::Division => write!(out, "division by zero"),
            Fault::Panic(text) => write!(out, "{text}"),
            Fault::Abort => write!(out, "the program aborted"),
            Fault::Unsupported(reason) => {
                write!(
                    out,
                    "the program reached {reason}, which is not supported yet"
                )
            }
            Fault::Internal(reason) => write!(out, "internal interpreter error: {reason}"),
            Fault::Unwind => write!(out, "internal interpreter error: an unwinding left alone"),
        }
    }
}

struct Failure {
    function: String,
    fault: Fault,
    printed: Vec<u8>,
}

impl Failure {
    fn trouble(&self) -> Trouble {
        match self.fault {
            Fault::Unsupported(_) => Trouble::Unsupported,
            _ => Trouble::Runtime,
        }
    }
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

enum Input {
    Bytes(Vec<u8>),
    Text(String),
}

enum Answer {
    Number(String),
    Text(String),
}

struct Run {
    answer: Answer,
    steps: u64,
    printed: Vec<u8>,
}

#[derive(Clone, Copy)]
struct Frame {
    function: u32,
    pc: u32,
    base: usize,
    dst: u32,
}

struct Heap {
    start: usize,
    top: usize,
    free: Vec<Vec<usize>>,
}

impl Heap {
    const QUANTUM: usize = 16;
    const CLASSES: usize = 40;

    fn class(size: usize) -> usize {
        size.max(Self::QUANTUM).next_power_of_two().trailing_zeros() as usize
    }
}

struct Machine<'p> {
    program: &'p Program,
    limits: Limits,
    memory: Vec<u8>,
    frames: Vec<Frame>,
    steps: u64,
    heap: Heap,
    deepest: usize,
    printed: Vec<u8>,
    payload: u64,
    flights: Vec<u64>,
    panic: Option<(String, String)>,
}

#[derive(Default)]
struct Arenas(Mutex<Vec<(Vec<u8>, usize)>>);

impl Arenas {
    const KEPT: usize = 16;
    const SLACK: usize = 1024 * 1024;

    fn take(&self, size: usize) -> Vec<u8> {
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner).pop();
        match kept {
            Some((mut memory, dirty)) => {
                let dirty = dirty.min(memory.len());
                memory[..dirty].fill(0);
                memory.resize(size, 0);
                memory
            }
            None => {
                let mut memory = vec![0u8; size + Self::SLACK];
                memory.truncate(size);
                memory
            }
        }
    }

    fn give(&self, mut memory: Vec<u8>, dirty: usize, size: usize) {
        memory.truncate(size);
        memory.shrink_to(size + Self::SLACK);
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if kept.len() < Self::KEPT {
            kept.push((memory, dirty));
        }
    }
}

impl<'p> Machine<'p> {
    const ABSOLUTE: u32 = 1 << 31;
    const BASE: u64 = 4096;
    const FUNCTIONS: u64 = 1 << 48;
    const GROWTH: usize = 64 * 1024;
    const BULK: u32 = 6;

    fn run(
        program: &'p Program,
        limits: Limits,
        inputs: &[Input],
        arenas: &Arenas,
    ) -> Result<Run, Failure> {
        let stack = (program.image.len() + 15) & !15;
        let start = stack + limits.stack;
        let mut memory = arenas.take(start);
        memory[..program.image.len()].copy_from_slice(&program.image);
        let mut machine = Machine {
            program,
            limits,
            memory,
            frames: Vec::new(),
            steps: 0,
            heap: Heap {
                start,
                top: start,
                free: (0..Heap::CLASSES).map(|_| Vec::new()).collect(),
            },
            deepest: stack,
            printed: Vec::new(),
            payload: 0,
            flights: Vec::new(),
            panic: None,
        };
        let outcome = machine.answer(inputs);
        let blamed = machine.panic.take().map(|(function, _)| function);
        let culprit = match &outcome {
            Ok(_) => None,
            Err(Fault::Panic(_) | Fault::Abort) => {
                Some(blamed.unwrap_or_else(|| machine.culprit()))
            }
            Err(_) => Some(machine.culprit()),
        };
        arenas.give(std::mem::take(&mut machine.memory), machine.deepest, start);
        match (outcome, culprit) {
            (Ok(answer), _) => Ok(Run {
                answer,
                steps: machine.steps,
                printed: machine.printed,
            }),
            (Err(fault), culprit) => Err(Failure {
                function: culprit.unwrap_or_default(),
                fault,
                printed: machine.printed,
            }),
        }
    }

    fn culprit(&self) -> String {
        let functions = &self.program.functions;
        let named = |frame: &Frame| &functions[frame.function as usize];
        self.frames
            .iter()
            .rev()
            .map(named)
            .find(|function| function.local)
            .or_else(|| self.frames.last().map(named))
            .unwrap_or(&functions[self.program.entry as usize])
            .name
            .clone()
    }

    fn answer(&mut self, inputs: &[Input]) -> Result<Answer, Fault> {
        let mut arguments = Vec::new();
        for input in inputs {
            arguments.push(match input {
                Input::Bytes(bytes) => bytes.clone(),
                Input::Text(text) => {
                    let address = self.allocate(text.len(), 1)?;
                    self.bytes_mut(Self::place(address), text.len())?
                        .copy_from_slice(text.as_bytes());
                    [address.to_le_bytes(), (text.len() as u64).to_le_bytes()].concat()
                }
            });
        }
        let result = self.call(self.program.entry, &arguments)?;
        match self.program.output {
            Output::Integer { size, signed } => {
                let mut raw = [0u8; 16];
                raw[..result.len()].copy_from_slice(&result);
                let value = u128::from_le_bytes(raw);
                let shift = 128 - 8 * u32::from(size);
                Ok(Answer::Number(if signed {
                    (((value << shift) as i128) >> shift).to_string()
                } else {
                    value.to_string()
                }))
            }
            Output::Text { owned } => {
                let view = if owned {
                    let address = self.allocate(result.len(), 16)?;
                    self.bytes_mut(Self::place(address), result.len())?
                        .copy_from_slice(&result);
                    self.call(self.program.viewer, &[address.to_le_bytes().to_vec()])?
                } else {
                    result
                };
                let (pointer, length) = view
                    .split_first_chunk::<8>()
                    .and_then(|(pointer, rest)| Some((pointer, rest.first_chunk::<8>()?)))
                    .ok_or(Fault::Internal("the entry point returned no text"))?;
                self.text(u64::from_le_bytes(*pointer), u64::from_le_bytes(*length))
                    .map(Answer::Text)
            }
        }
    }

    fn call(&mut self, function: u32, arguments: &[Vec<u8>]) -> Result<Vec<u8>, Fault> {
        let top = (self.program.image.len() + 15) & !15;
        let target = &self.program.functions[function as usize];
        self.frames.clear();
        self.enter(function, top, 0)?;
        if arguments.len() != target.parameters.len() {
            return Err(Fault::Internal("a wrong number of arguments"));
        }
        for (bytes, (offset, size)) in arguments.iter().zip(&target.parameters) {
            if bytes.len() != *size as usize {
                return Err(Fault::Internal("an argument of the wrong size"));
            }
            self.bytes_mut(top + *offset as usize, bytes.len())?
                .copy_from_slice(bytes);
        }
        self.drive()?;
        let (offset, size) = target.result;
        Ok(self.bytes(top + offset as usize, size as usize)?.to_vec())
    }

    fn drive(&mut self) -> Result<(), Fault> {
        loop {
            match self.execute() {
                Err(Fault::Unwind) => self.unwind()?,
                done => return done,
            }
        }
    }

    fn unwind(&mut self) -> Result<(), Fault> {
        loop {
            self.frames.pop();
            let Some(frame) = self.frames.last_mut() else {
                let text = self.panic.as_ref().map(|(_, text)| text.clone());
                return Err(Fault::Panic(text.unwrap_or_else(|| {
                    String::from("a panic without a message left the page")
                })));
            };
            let landings = &self.program.functions[frame.function as usize].landings;
            if let Ok(found) = landings.binary_search_by_key(&frame.pc, |(back, _)| *back) {
                frame.pc = landings[found].1;
                self.flights.push(self.payload);
                return Ok(());
            }
        }
    }

    #[inline(always)]
    fn index(base: usize, slot: u32) -> usize {
        if slot & Self::ABSOLUTE != 0 {
            (slot ^ Self::ABSOLUTE) as usize
        } else {
            base + slot as usize
        }
    }

    #[inline(always)]
    fn place(address: u64) -> usize {
        address.wrapping_sub(Self::BASE) as usize
    }

    #[inline(always)]
    fn bytes(&self, index: usize, size: usize) -> Result<&[u8], Fault> {
        self.memory
            .get(index..index.wrapping_add(size))
            .ok_or(Fault::Access((index as u64).wrapping_add(Self::BASE)))
    }

    #[inline(always)]
    fn bytes_mut(&mut self, index: usize, size: usize) -> Result<&mut [u8], Fault> {
        self.memory
            .get_mut(index..index.wrapping_add(size))
            .ok_or(Fault::Access((index as u64).wrapping_add(Self::BASE)))
    }

    #[inline(always)]
    fn word(&self, index: usize) -> Result<u64, Fault> {
        let bytes = self.bytes(index, 8)?;
        Ok(u64::from_le_bytes(bytes.try_into().unwrap_or([0; 8])))
    }

    #[inline(always)]
    fn read(&self, index: usize, size: u8, signed: bool) -> Result<u64, Fault> {
        match size {
            4 => {
                let bytes: [u8; 4] = self.bytes(index, 4)?.try_into().unwrap_or([0; 4]);
                let value = u32::from_le_bytes(bytes);
                Ok(if signed {
                    value as i32 as u64
                } else {
                    u64::from(value)
                })
            }
            8 => self.word(index),
            1 => {
                let value = self.bytes(index, 1)?[0];
                Ok(if signed {
                    value as i8 as u64
                } else {
                    u64::from(value)
                })
            }
            2 => {
                let bytes: [u8; 2] = self.bytes(index, 2)?.try_into().unwrap_or([0; 2]);
                let value = u16::from_le_bytes(bytes);
                Ok(if signed {
                    value as i16 as u64
                } else {
                    u64::from(value)
                })
            }
            _ => Err(Fault::Internal("a scalar of an unusual size")),
        }
    }

    #[inline(always)]
    fn write(&mut self, index: usize, size: u8, value: u64) -> Result<(), Fault> {
        match size {
            4 => self
                .bytes_mut(index, 4)?
                .copy_from_slice(&(value as u32).to_le_bytes()),
            8 => self
                .bytes_mut(index, 8)?
                .copy_from_slice(&value.to_le_bytes()),
            1 => self.bytes_mut(index, 1)?[0] = value as u8,
            2 => self
                .bytes_mut(index, 2)?
                .copy_from_slice(&(value as u16).to_le_bytes()),
            _ => return Err(Fault::Internal("a scalar of an unusual size")),
        }
        Ok(())
    }

    fn wide(&self, index: usize, size: u8, signed: bool) -> Result<u128, Fault> {
        let size = usize::from(size).min(16);
        let bytes = self.bytes(index, size)?;
        let mut raw = [0u8; 16];
        raw[..size].copy_from_slice(bytes);
        let value = u128::from_le_bytes(raw);
        if signed && size < 16 && size > 0 {
            let shift = 128 - 8 * size as u32;
            Ok((((value << shift) as i128) >> shift) as u128)
        } else {
            Ok(value)
        }
    }

    fn widen(&mut self, index: usize, size: u8, value: u128) -> Result<(), Fault> {
        let size = usize::from(size).min(16);
        self.bytes_mut(index, size)?
            .copy_from_slice(&value.to_le_bytes()[..size]);
        Ok(())
    }

    #[inline(always)]
    fn shift(&mut self, from: usize, to: usize, size: usize) -> Result<(), Fault> {
        if size == 0 {
            return Ok(());
        }
        self.steps += size as u64 >> Self::BULK;
        self.bytes(from, size)?;
        self.bytes(to, size)?;
        self.memory.copy_within(from..from + size, to);
        Ok(())
    }

    fn text(&self, address: u64, size: u64) -> Result<String, Fault> {
        if size == 0 {
            return Ok(String::new());
        }
        let bytes = self.bytes(Self::place(address), size as usize)?;
        Ok(String::from_utf8_lossy(bytes).into_owned())
    }

    fn allocate(&mut self, size: usize, align: usize) -> Result<u64, Fault> {
        if size > self.limits.memory || align > self.limits.memory {
            return Err(Fault::Memory(self.limits.memory));
        }
        let class = Heap::class(size);
        if align <= Heap::QUANTUM
            && let Some(index) = self.heap.free[class].pop()
        {
            return Ok(index as u64 + Self::BASE);
        }
        let align = align.max(Heap::QUANTUM).next_power_of_two();
        let start = (self.heap.top + align - 1) & !(align - 1);
        let end = start + (1usize << class);
        if end - self.heap.start > self.limits.memory {
            return Err(Fault::Memory(self.limits.memory));
        }
        if end > self.memory.len() {
            let grown = (end + Self::GROWTH - 1) & !(Self::GROWTH - 1);
            self.memory.resize(grown, 0);
        }
        self.heap.top = end;
        Ok(start as u64 + Self::BASE)
    }

    fn release(&mut self, address: u64, size: usize, align: usize) {
        let class = Heap::class(size.min(self.limits.memory));
        if align <= Heap::QUANTUM {
            self.heap.free[class].push(Self::place(address));
        }
    }

    fn resize(&mut self, address: u64, old: usize, align: usize, new: usize) -> Result<u64, Fault> {
        if new <= self.limits.memory && Heap::class(old.min(self.limits.memory)) == Heap::class(new)
        {
            return Ok(address);
        }
        let fresh = self.allocate(new, align)?;
        self.shift(Self::place(address), Self::place(fresh), old.min(new))?;
        self.release(address, old, align);
        Ok(fresh)
    }

    fn enter(&mut self, function: u32, top: usize, dst: u32) -> Result<(), Fault> {
        if self.frames.len() >= self.limits.depth {
            return Err(Fault::Depth(self.limits.depth));
        }
        let frame = self.program.functions[function as usize].frame as usize;
        if top + frame > self.heap.start {
            return Err(Fault::Stack(self.limits.stack));
        }
        self.deepest = self.deepest.max(top + frame);
        self.frames.push(Frame {
            function,
            pc: 0,
            base: top,
            dst,
        });
        Ok(())
    }

    fn arithmetic(op: Binary, size: u8, signed: bool, a: u64, b: u64) -> Result<(u64, u8), Fault> {
        let bits = 8 * u32::from(size);
        let flag = |holds: bool| Ok((u64::from(holds), 1));
        match op {
            Binary::Add => Ok((a.wrapping_add(b), size)),
            Binary::Sub => Ok((a.wrapping_sub(b), size)),
            Binary::Mul => Ok((a.wrapping_mul(b), size)),
            Binary::Div | Binary::Rem if b == 0 => Err(Fault::Division),
            Binary::Div if signed => Ok(((a as i64).wrapping_div(b as i64) as u64, size)),
            Binary::Div => Ok((a / b, size)),
            Binary::Rem if signed => Ok(((a as i64).wrapping_rem(b as i64) as u64, size)),
            Binary::Rem => Ok((a % b, size)),
            Binary::And => Ok((a & b, size)),
            Binary::Or => Ok((a | b, size)),
            Binary::Xor => Ok((a ^ b, size)),
            Binary::Shl => Ok((a.wrapping_shl(b as u32 & (bits - 1)), size)),
            Binary::Shr if signed => {
                Ok(((a as i64).wrapping_shr(b as u32 & (bits - 1)) as u64, size))
            }
            Binary::Shr => Ok((a.wrapping_shr(b as u32 & (bits - 1)), size)),
            Binary::Eq => flag(a == b),
            Binary::Ne => flag(a != b),
            Binary::Lt if signed => flag((a as i64) < (b as i64)),
            Binary::Lt => flag(a < b),
            Binary::Le if signed => flag((a as i64) <= (b as i64)),
            Binary::Le => flag(a <= b),
            Binary::Gt if signed => flag((a as i64) > (b as i64)),
            Binary::Gt => flag(a > b),
            Binary::Ge if signed => flag((a as i64) >= (b as i64)),
            Binary::Ge => flag(a >= b),
            Binary::Cmp if signed => Ok(((a as i64).cmp(&(b as i64)) as i8 as u8 as u64, 1)),
            Binary::Cmp => Ok((a.cmp(&b) as i8 as u8 as u64, 1)),
        }
    }

    fn wide_arithmetic(op: Binary, signed: bool, a: u128, b: u128) -> Result<(u128, u8), Fault> {
        let flag = |holds: bool| Ok((u128::from(holds), 1));
        let (x, y) = (a as i128, b as i128);
        match op {
            Binary::Add => Ok((a.wrapping_add(b), 16)),
            Binary::Sub => Ok((a.wrapping_sub(b), 16)),
            Binary::Mul => Ok((a.wrapping_mul(b), 16)),
            Binary::Div | Binary::Rem if b == 0 => Err(Fault::Division),
            Binary::Div if signed => Ok((x.wrapping_div(y) as u128, 16)),
            Binary::Div => Ok((a / b, 16)),
            Binary::Rem if signed => Ok((x.wrapping_rem(y) as u128, 16)),
            Binary::Rem => Ok((a % b, 16)),
            Binary::And => Ok((a & b, 16)),
            Binary::Or => Ok((a | b, 16)),
            Binary::Xor => Ok((a ^ b, 16)),
            Binary::Shl => Ok((a.wrapping_shl(b as u32 & 127), 16)),
            Binary::Shr if signed => Ok((x.wrapping_shr(b as u32 & 127) as u128, 16)),
            Binary::Shr => Ok((a.wrapping_shr(b as u32 & 127), 16)),
            Binary::Eq => flag(a == b),
            Binary::Ne => flag(a != b),
            Binary::Lt if signed => flag(x < y),
            Binary::Lt => flag(a < b),
            Binary::Le if signed => flag(x <= y),
            Binary::Le => flag(a <= b),
            Binary::Gt if signed => flag(x > y),
            Binary::Gt => flag(a > b),
            Binary::Ge if signed => flag(x >= y),
            Binary::Ge => flag(a >= b),
            Binary::Cmp if signed => Ok((x.cmp(&y) as i8 as u8 as u128, 1)),
            Binary::Cmp => Ok((a.cmp(&b) as i8 as u8 as u128, 1)),
        }
    }

    fn real<T>(op: Binary, a: T, b: T) -> Result<Result<T, bool>, Fault>
    where
        T: PartialOrd
            + std::ops::Add<Output = T>
            + std::ops::Sub<Output = T>
            + std::ops::Mul<Output = T>
            + std::ops::Div<Output = T>
            + std::ops::Rem<Output = T>,
    {
        match op {
            Binary::Add => Ok(Ok(a + b)),
            Binary::Sub => Ok(Ok(a - b)),
            Binary::Mul => Ok(Ok(a * b)),
            Binary::Div => Ok(Ok(a / b)),
            Binary::Rem => Ok(Ok(a % b)),
            Binary::Eq => Ok(Err(a == b)),
            Binary::Ne => Ok(Err(a != b)),
            Binary::Lt => Ok(Err(a < b)),
            Binary::Le => Ok(Err(a <= b)),
            Binary::Gt => Ok(Err(a > b)),
            Binary::Ge => Ok(Err(a >= b)),
            _ => Err(Fault::Internal("an operator that floats do not have")),
        }
    }

    fn checked(op: Binary, size: u8, signed: bool, a: u128, b: u128) -> (u128, bool) {
        let bits = 8 * u32::from(size);
        if signed {
            let (x, y) = (a as i128, b as i128);
            let (wide, lost) = match op {
                Binary::Add => x.overflowing_add(y),
                Binary::Sub => x.overflowing_sub(y),
                _ => x.overflowing_mul(y),
            };
            let fits =
                bits == 128 || (wide >= -(1i128 << (bits - 1)) && wide < (1i128 << (bits - 1)));
            (wide as u128, lost || !fits)
        } else {
            let (wide, lost) = match op {
                Binary::Add => a.overflowing_add(b),
                Binary::Sub => a.overflowing_sub(b),
                _ => a.overflowing_mul(b),
            };
            let fits = bits == 128 || wide >> bits == 0;
            (wide, lost || !fits)
        }
    }

    #[inline(never)]
    fn cast(
        &mut self,
        from_index: usize,
        to_index: usize,
        from: u8,
        source: Kind,
        to: u8,
        target: Kind,
    ) -> Result<(), Fault> {
        let real = |machine: &Machine<'p>| -> Result<f64, Fault> {
            let raw = machine.read(from_index, from, false)?;
            Ok(if from == 4 {
                f64::from(f32::from_bits(raw as u32))
            } else {
                f64::from_bits(raw)
            })
        };
        match (source, target) {
            (Kind::Float, Kind::Float) => {
                let value = real(self)?;
                let bits = if to == 4 {
                    u64::from((value as f32).to_bits())
                } else {
                    value.to_bits()
                };
                self.write(to_index, to, bits)
            }
            (Kind::Float, integer) => {
                let value = real(self)?;
                let bits = 8 * u32::from(to);
                let converted = if integer == Kind::Signed {
                    let (low, high) = if bits == 128 {
                        (i128::MIN, i128::MAX)
                    } else {
                        (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1)
                    };
                    (value as i128).clamp(low, high) as u128
                } else if bits == 128 {
                    value as u128
                } else {
                    (value as u128).min((1u128 << bits) - 1)
                };
                self.widen(to_index, to, converted)
            }
            (integer, Kind::Float) => {
                let value = self.wide(from_index, from, integer == Kind::Signed)?;
                let bits = match (integer == Kind::Signed, to) {
                    (true, 4) => u64::from((value as i128 as f32).to_bits()),
                    (true, _) => (value as i128 as f64).to_bits(),
                    (false, 4) => u64::from((value as f32).to_bits()),
                    (false, _) => (value as f64).to_bits(),
                };
                self.write(to_index, to, bits)
            }
            (integer, _) => {
                let value = self.wide(from_index, from, integer == Kind::Signed)?;
                self.widen(to_index, to, value)
            }
        }
    }

    #[inline(never)]
    fn host(
        &mut self,
        base: usize,
        function: Host,
        size: u32,
        list: &[u32],
        dst: u32,
    ) -> Result<(), Fault> {
        let word = |machine: &Machine<'p>, at: usize| -> Result<u64, Fault> {
            let slot = list
                .get(at)
                .ok_or(Fault::Internal("a missing argument of a host function"))?;
            machine.word(Self::index(base, *slot))
        };
        let width = size.min(16) as u8;
        let value = |machine: &Machine<'p>, at: usize| -> Result<u128, Fault> {
            let slot = list
                .get(at)
                .ok_or(Fault::Internal("a missing argument of a host function"))?;
            machine.wide(Self::index(base, *slot), width, false)
        };
        let target = Self::index(base, dst);
        let bits = 8 * u32::from(width);
        match function {
            Host::Nothing => {
                self.bytes_mut(target, size as usize)?.fill(0);
                Ok(())
            }
            Host::Random => {
                let (address, length) = (word(self, 0)?, word(self, 1)? as usize);
                if length > self.limits.memory {
                    return Err(Fault::Memory(self.limits.memory));
                }
                let noise: Vec<u8> = (0..length.div_ceil(8))
                    .flat_map(|_| RandomState::new().build_hasher().finish().to_le_bytes())
                    .take(length)
                    .collect();
                if length > 0 {
                    self.bytes_mut(Self::place(address), length)?
                        .copy_from_slice(&noise);
                }
                self.write(target, 8, length as u64)
            }
            Host::Write => {
                let (stream, address) = (word(self, 0)? as u32, word(self, 1)?);
                let length = word(self, 2)? as usize;
                if !matches!(stream, 1 | 2) {
                    return self.write(target, 8, u64::MAX);
                }
                if length > 0 {
                    let bytes = self.bytes(Self::place(address), length)?.to_vec();
                    self.printed.extend_from_slice(&bytes);
                }
                if self.printed.len() > self.limits.memory {
                    return Err(Fault::Memory(self.limits.memory));
                }
                self.write(target, 8, length as u64)
            }
            Host::Clock => {
                let address = word(self, 1)?;
                let passed = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default();
                let at = Self::place(address);
                self.write(at, 8, passed.as_secs())?;
                self.write(at + 8, 8, u64::from(passed.subsec_nanos()))?;
                self.write(target, 4, 0)
            }
            Host::Allocate => {
                let address = self.allocate(word(self, 0)? as usize, word(self, 1)? as usize)?;
                self.write(target, 8, address)
            }
            Host::AllocateZeroed => {
                let length = word(self, 0)? as usize;
                let address = self.allocate(length, word(self, 1)? as usize)?;
                self.bytes_mut(Self::place(address), length)?.fill(0);
                self.write(target, 8, address)
            }
            Host::Release => {
                let (address, length, align) = (word(self, 0)?, word(self, 1)?, word(self, 2)?);
                self.release(address, length as usize, align as usize);
                Ok(())
            }
            Host::Resize => {
                let address = self.resize(
                    word(self, 0)?,
                    word(self, 1)? as usize,
                    word(self, 2)? as usize,
                    word(self, 3)? as usize,
                )?;
                self.write(target, 8, address)
            }
            Host::Panic => {
                let text = self.text(word(self, 0)?, word(self, 1)?)?;
                self.panic = Some((self.culprit(), text));
                Ok(())
            }
            Host::Unwind => {
                self.payload = word(self, 0)?;
                Err(Fault::Unwind)
            }
            Host::Resume => {
                self.payload = self
                    .flights
                    .pop()
                    .ok_or(Fault::Internal("a cleanup without a panic"))?;
                Err(Fault::Unwind)
            }
            Host::Caught => {
                let payload = self
                    .flights
                    .pop()
                    .ok_or(Fault::Internal("a catch without a panic"))?;
                self.write(target, 8, payload)
            }
            Host::Kernel => match word(self, 0)? {
                Host::THREAD => self.write(target, 8, u64::from(std::process::id())),
                number => Err(Fault::Unsupported(format!("the system call {number}"))),
            },
            Host::Variable => {
                let start = Self::place(word(self, 0)?);
                let wanted = b"RUST_BACKTRACE\0";
                if self.bytes(start, wanted.len())? == wanted {
                    self.write(target, 8, 0)
                } else {
                    Err(Fault::Unsupported(String::from(
                        "a call to the foreign function `getenv` for another variable than `RUST_BACKTRACE`",
                    )))
                }
            }
            Host::Abort => Err(Fault::Abort),
            Host::Fill => {
                let (address, byte, count) = (word(self, 0)?, word(self, 1)? as u8, word(self, 2)?);
                let length = (count as usize).saturating_mul(size as usize);
                self.steps += length as u64 >> Self::BULK;
                if length > 0 {
                    self.bytes_mut(Self::place(address), length)?.fill(byte);
                }
                Ok(())
            }
            Host::Move => {
                let (from, to, count) = (word(self, 0)?, word(self, 1)?, word(self, 2)?);
                let length = (count as usize).saturating_mul(size as usize);
                self.shift(Self::place(from), Self::place(to), length)
            }
            Host::Compare => {
                let (left, right) = (word(self, 0)?, word(self, 1)?);
                let length = word(self, 2)? as usize;
                self.steps += length as u64 >> Self::BULK;
                let order = if length == 0 {
                    std::cmp::Ordering::Equal
                } else {
                    self.bytes(Self::place(left), length)?
                        .cmp(self.bytes(Self::place(right), length)?)
                };
                self.write(target, 4, order as i32 as u32 as u64)
            }
            Host::CountOnes => {
                let count = value(self, 0)?.count_ones();
                self.write(target, 4, u64::from(count))
            }
            Host::LeadingZeros => {
                let count = value(self, 0)?.leading_zeros() - (128 - bits);
                self.write(target, 4, u64::from(count))
            }
            Host::TrailingZeros => {
                let count = value(self, 0)?.trailing_zeros().min(bits);
                self.write(target, 4, u64::from(count))
            }
            Host::SwapBytes => {
                let swapped = value(self, 0)?.swap_bytes() >> (128 - bits);
                self.widen(target, width, swapped)
            }
            Host::ReverseBits => {
                let reversed = value(self, 0)?.reverse_bits() >> (128 - bits);
                self.widen(target, width, reversed)
            }
            Host::RotateLeft | Host::RotateRight => {
                let number = value(self, 0)?;
                let amount = word(self, 1)? as u32 % bits;
                let left = if function == Host::RotateLeft {
                    amount
                } else {
                    (bits - amount) % bits
                };
                let mask = if bits == 128 {
                    u128::MAX
                } else {
                    (1u128 << bits) - 1
                };
                let rotated = if left == 0 {
                    number
                } else {
                    ((number << left) | (number >> (bits - left))) & mask
                };
                self.widen(target, width, rotated)
            }
            Host::Math(code) => {
                let (first, second) = (word(self, 0)?, word(self, 1).unwrap_or(0));
                let third = word(self, 2).unwrap_or(0);
                let bits = match (size, code) {
                    (4, Host::POWER) => {
                        u64::from(f32::from_bits(first as u32).powi(second as i32).to_bits())
                    }
                    (_, Host::POWER) => f64::from_bits(first).powi(second as i32).to_bits(),
                    (4, _) => {
                        let value = f32::from_bits(first as u32);
                        let (other, third) =
                            (f32::from_bits(second as u32), f32::from_bits(third as u32));
                        u64::from(real!(value, other, third, code).to_bits())
                    }
                    _ => {
                        let value = f64::from_bits(first);
                        let (other, third) = (f64::from_bits(second), f64::from_bits(third));
                        real!(value, other, third, code).to_bits()
                    }
                };
                self.write(target, size.min(8) as u8, bits)
            }
        }
    }

    fn execute(&mut self) -> Result<(), Fault> {
        let program = self.program;
        let mut frame = self.frames[self.frames.len() - 1];
        let mut function = &program.functions[frame.function as usize];
        let mut base = frame.base;
        let mut pc = frame.pc as usize;
        loop {
            self.steps += 1;
            if self.steps > self.limits.steps {
                return Err(Fault::Steps(self.limits.steps));
            }
            match function.code[pc] {
                Op::Copy { dst, src, size } => {
                    self.shift(
                        Self::index(base, src),
                        Self::index(base, dst),
                        size as usize,
                    )?;
                    pc += 1;
                }
                Op::Copy4 { dst, src } => {
                    let value: [u8; 4] = self
                        .bytes(Self::index(base, src), 4)?
                        .try_into()
                        .unwrap_or([0; 4]);
                    self.bytes_mut(Self::index(base, dst), 4)?
                        .copy_from_slice(&value);
                    pc += 1;
                }
                Op::Copy8 { dst, src } => {
                    let value: [u8; 8] = self
                        .bytes(Self::index(base, src), 8)?
                        .try_into()
                        .unwrap_or([0; 8]);
                    self.bytes_mut(Self::index(base, dst), 8)?
                        .copy_from_slice(&value);
                    pc += 1;
                }
                Op::Load {
                    dst,
                    pointer,
                    offset,
                    size,
                } => {
                    let address = self.word(Self::index(base, pointer))?;
                    let from = Self::place(address.wrapping_add(offset as i64 as u64));
                    self.shift(from, Self::index(base, dst), size as usize)?;
                    pc += 1;
                }
                Op::Store {
                    pointer,
                    offset,
                    src,
                    size,
                } => {
                    let address = self.word(Self::index(base, pointer))?;
                    let to = Self::place(address.wrapping_add(offset as i64 as u64));
                    self.shift(Self::index(base, src), to, size as usize)?;
                    pc += 1;
                }
                Op::Address { dst, of } => {
                    let address = Self::index(base, of) as u64 + Self::BASE;
                    self.write(Self::index(base, dst), 8, address)?;
                    pc += 1;
                }
                Op::Offset {
                    dst,
                    pointer,
                    index,
                    stride,
                } => {
                    let address = self.word(Self::index(base, pointer))?;
                    let count = self.word(Self::index(base, index))?;
                    let moved = address.wrapping_add(count.wrapping_mul(u64::from(stride)));
                    self.write(Self::index(base, dst), 8, moved)?;
                    pc += 1;
                }
                Op::Fill {
                    dst,
                    src,
                    size,
                    count,
                } => {
                    let (from, to, size) = (
                        Self::index(base, src),
                        Self::index(base, dst),
                        size as usize,
                    );
                    for item in 0..count as usize {
                        self.shift(from, to + item * size, size)?;
                    }
                    pc += 1;
                }
                Op::Int {
                    op,
                    size,
                    signed,
                    dst,
                    left,
                    right,
                } => {
                    let a = self.read(Self::index(base, left), size, signed)?;
                    let b = self.read(Self::index(base, right), size, signed)?;
                    let (value, width) = Self::arithmetic(op, size, signed, a, b)?;
                    self.write(Self::index(base, dst), width, value)?;
                    pc += 1;
                }
                Op::Wide {
                    op,
                    signed,
                    dst,
                    left,
                    right,
                } => {
                    let a = self.wide(Self::index(base, left), 16, signed)?;
                    let b = self.wide(Self::index(base, right), 16, signed)?;
                    let (value, width) = Self::wide_arithmetic(op, signed, a, b)?;
                    self.widen(Self::index(base, dst), width, value)?;
                    pc += 1;
                }
                Op::Float {
                    op,
                    size,
                    dst,
                    left,
                    right,
                } => {
                    let a = self.read(Self::index(base, left), size, false)?;
                    let b = self.read(Self::index(base, right), size, false)?;
                    let target = Self::index(base, dst);
                    if size == 4 {
                        match Self::real(op, f32::from_bits(a as u32), f32::from_bits(b as u32))? {
                            Ok(value) => self.write(target, 4, u64::from(value.to_bits()))?,
                            Err(flag) => self.write(target, 1, u64::from(flag))?,
                        }
                    } else {
                        match Self::real(op, f64::from_bits(a), f64::from_bits(b))? {
                            Ok(value) => self.write(target, 8, value.to_bits())?,
                            Err(flag) => self.write(target, 1, u64::from(flag))?,
                        }
                    }
                    pc += 1;
                }
                Op::Checked {
                    op,
                    size,
                    signed,
                    dst,
                    flag,
                    left,
                    right,
                } => {
                    let (target, mark) = (Self::index(base, dst), Self::index(base, flag));
                    if size <= 8 {
                        let a = self.read(Self::index(base, left), size, signed)?;
                        let b = self.read(Self::index(base, right), size, signed)?;
                        let bits = 8 * u32::from(size);
                        let (value, overflow) = if signed {
                            let (a, b) = (i128::from(a as i64), i128::from(b as i64));
                            let wide = match op {
                                Binary::Add => a + b,
                                Binary::Sub => a - b,
                                _ => a * b,
                            };
                            let half = 1i128 << (bits - 1);
                            (wide as u64, wide < -half || wide >= half)
                        } else {
                            let (a, b) = (u128::from(a), u128::from(b));
                            let (wide, borrow) = match op {
                                Binary::Add => (a + b, false),
                                Binary::Sub => (a.wrapping_sub(b), a < b),
                                _ => (a * b, false),
                            };
                            (wide as u64, borrow || wide >> bits != 0)
                        };
                        self.write(target, size, value)?;
                        self.write(mark, 1, u64::from(overflow))?;
                    } else {
                        let a = self.wide(Self::index(base, left), size, signed)?;
                        let b = self.wide(Self::index(base, right), size, signed)?;
                        let (value, overflow) = Self::checked(op, size, signed, a, b);
                        self.widen(target, size, value)?;
                        self.write(mark, 1, u64::from(overflow))?;
                    }
                    pc += 1;
                }
                Op::Saturate {
                    op,
                    size,
                    signed,
                    dst,
                    left,
                    right,
                } => {
                    let a = self.wide(Self::index(base, left), size, signed)?;
                    let b = self.wide(Self::index(base, right), size, signed)?;
                    let bits = 8 * u32::from(size);
                    let value = if signed {
                        let (low, high) = if bits == 128 {
                            (i128::MIN, i128::MAX)
                        } else {
                            (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1)
                        };
                        let wide = match op {
                            Binary::Add => (a as i128).saturating_add(b as i128),
                            _ => (a as i128).saturating_sub(b as i128),
                        };
                        wide.clamp(low, high) as u128
                    } else {
                        let most = if bits == 128 {
                            u128::MAX
                        } else {
                            (1u128 << bits) - 1
                        };
                        match op {
                            Binary::Add => a.saturating_add(b).min(most),
                            _ => a.saturating_sub(b),
                        }
                    };
                    self.widen(Self::index(base, dst), size, value)?;
                    pc += 1;
                }
                Op::Not { size, dst, src } => {
                    let value = self.wide(Self::index(base, src), size, false)?;
                    self.widen(Self::index(base, dst), size, !value)?;
                    pc += 1;
                }
                Op::Neg {
                    size,
                    float,
                    dst,
                    src,
                } => {
                    let from = Self::index(base, src);
                    let target = Self::index(base, dst);
                    if float && size == 4 {
                        let value = f32::from_bits(self.read(from, 4, false)? as u32);
                        self.write(target, 4, u64::from((-value).to_bits()))?;
                    } else if float {
                        let value = f64::from_bits(self.read(from, 8, false)?);
                        self.write(target, 8, (-value).to_bits())?;
                    } else {
                        let value = self.wide(from, size, true)?;
                        self.widen(target, size, (value as i128).wrapping_neg() as u128)?;
                    }
                    pc += 1;
                }
                Op::Cast {
                    dst,
                    src,
                    from,
                    source,
                    to,
                    target,
                } => {
                    self.cast(
                        Self::index(base, src),
                        Self::index(base, dst),
                        from,
                        source,
                        to,
                        target,
                    )?;
                    pc += 1;
                }
                Op::Niche {
                    dst,
                    size,
                    tag,
                    width,
                    start,
                    last,
                    first,
                    untagged,
                } => {
                    let found = self.read(Self::index(base, tag), width, false)?;
                    let mask = if width == 8 {
                        u64::MAX
                    } else {
                        (1u64 << (8 * u32::from(width))) - 1
                    };
                    let relative = found.wrapping_sub(start) & mask;
                    let variant = if relative <= u64::from(last) {
                        u64::from(first) + relative
                    } else {
                        u64::from(untagged)
                    };
                    self.widen(Self::index(base, dst), size, u128::from(variant))?;
                    pc += 1;
                }
                Op::Jump { target } => pc = target as usize,
                Op::Branch {
                    src,
                    size,
                    value,
                    then,
                    otherwise,
                } => {
                    let found = self.read(Self::index(base, src), size, false)?;
                    pc = if found == value { then } else { otherwise } as usize;
                }
                Op::Switch { src, size, table } => {
                    let found = self.wide(Self::index(base, src), size, false)?;
                    let table = &function.tables[table as usize];
                    pc = table
                        .cases
                        .iter()
                        .find(|(case, _)| *case == found)
                        .map_or(table.otherwise, |(_, target)| *target)
                        as usize;
                }
                Op::Call {
                    function: callee,
                    arguments,
                    dst,
                    next,
                } => {
                    let top = (base + function.frame as usize + 15) & !15;
                    let current = self.frames.len() - 1;
                    self.frames[current].pc = next;
                    self.enter(callee, top, dst)?;
                    let target = &program.functions[callee as usize];
                    for (source, (offset, size)) in function.lists[arguments as usize]
                        .iter()
                        .zip(&target.parameters)
                    {
                        self.shift(
                            Self::index(base, *source),
                            top + *offset as usize,
                            *size as usize,
                        )?;
                    }
                    function = target;
                    base = top;
                    pc = 0;
                }
                Op::CallPointer {
                    pointer,
                    arguments,
                    dst,
                    next,
                } => {
                    let address = self.word(Self::index(base, pointer))?;
                    let callee = address.wrapping_sub(Self::FUNCTIONS) / 16;
                    if address < Self::FUNCTIONS
                        || address % 16 != 0
                        || callee >= program.functions.len() as u64
                    {
                        return Err(Fault::Access(address));
                    }
                    let callee = callee as u32;
                    let top = (base + function.frame as usize + 15) & !15;
                    let current = self.frames.len() - 1;
                    self.frames[current].pc = next;
                    self.enter(callee, top, dst)?;
                    let target = &program.functions[callee as usize];
                    for (source, (offset, size)) in function.lists[arguments as usize]
                        .iter()
                        .zip(&target.parameters)
                    {
                        self.shift(
                            Self::index(base, *source),
                            top + *offset as usize,
                            *size as usize,
                        )?;
                    }
                    function = target;
                    base = top;
                    pc = 0;
                }
                Op::Return => {
                    let (offset, size) = function.result;
                    let from = base + offset as usize;
                    if self.frames.len() == 1 {
                        return Ok(());
                    }
                    let finished = self
                        .frames
                        .pop()
                        .ok_or(Fault::Internal("no frame to leave"))?;
                    frame = self.frames[self.frames.len() - 1];
                    self.shift(from, Self::index(frame.base, finished.dst), size as usize)?;
                    function = &program.functions[frame.function as usize];
                    base = frame.base;
                    pc = frame.pc as usize;
                }
                Op::Host {
                    function: host,
                    size,
                    arguments,
                    dst,
                } => {
                    self.host(base, host, size, &function.lists[arguments as usize], dst)?;
                    pc += 1;
                }
                Op::Trap { reason } => {
                    return Err(Fault::Unsupported(program.reasons[reason as usize].clone()));
                }
            }
        }
    }
}

#[derive(PartialEq)]
struct Finding {
    position: Option<(usize, usize)>,
    text: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.position {
            Some((line, column)) => write!(out, "line {line}, column {column}: {}", self.text),
            None => write!(out, "{}", self.text),
        }
    }
}

#[derive(Clone, Copy)]
enum Spot {
    Slot(u32),
    Behind {
        pointer: u32,
        offset: i64,
        meta: Option<u32>,
    },
}

impl Spot {
    fn shift(self, by: u64) -> Spot {
        match self {
            Spot::Slot(slot) => Spot::Slot(slot + by as u32),
            Spot::Behind {
                pointer,
                offset,
                meta,
            } => Spot::Behind {
                pointer,
                offset: offset + by as i64,
                meta,
            },
        }
    }
}

enum Handled {
    Inline,
    Called,
    Missing,
}

struct Outgoing<'tcx> {
    values: Vec<(u32, TyAndLayout<'tcx>)>,
    untupled: bool,
    dst: u32,
    layout: TyAndLayout<'tcx>,
    next: u32,
    info: mir::SourceInfo,
}

#[derive(Clone, Default)]
struct Stock {
    functions: Vec<Function>,
    indices: HashMap<String, u32>,
    image: Vec<u8>,
    pool: HashMap<Vec<u8>, u32>,
    statics: HashMap<String, u64>,
    reasons: Vec<String>,
    closed: bool,
}

wire!(struct Stock { functions, indices, image, pool, statics, reasons, closed });

impl Stock {
    const LIMIT: usize = 1024 * 1024;
    const PAGES: usize = 16;
    const SEED: &'static str = "pub fn run(x: i32) -> i32 {\n    x + 1\n}\n";
    const NAME: &'static str = "seed.rs";
    const PREFIX: &'static str = "seed-";
    const KEPT: usize = 3;

    fn seeded(library: &str) -> Stock {
        let file = Self::file(library);
        if let Some(stock) = file.as_deref().and_then(Self::load) {
            return stock;
        }
        let mut seed = Stock::default();
        let verdict = Frontend::prepare(
            &Job {
                path: String::from(Self::NAME),
                source: String::from(Self::SEED),
                root: String::new(),
            },
            library,
            &mut seed,
        );
        if let (Some(file), Outcome::Ready(_)) = (&file, &verdict.outcome) {
            seed.store(file);
        }
        seed
    }

    fn file(library: &str) -> Option<PathBuf> {
        let program = fs::read(std::env::current_exe().ok()?).ok()?;
        let folder = Path::new(library).parent()?;
        Some(folder.join(format!("{}{:016x}", Self::PREFIX, Sources::mark(&program))))
    }

    fn load(file: &Path) -> Option<Stock> {
        let bytes = fs::read(file).ok()?;
        let (content, mark) = bytes.split_last_chunk::<8>()?;
        if Sources::mark(content) != u64::from_le_bytes(*mark) {
            return None;
        }
        Packet(content.to_vec()).open().ok()
    }

    fn store(&self, file: &Path) {
        let Some(folder) = file.parent() else {
            return;
        };
        let draft = file.with_extension(std::process::id().to_string());
        let mut bytes = Packet::of(self).0;
        let mark = Sources::mark(&bytes);
        bytes.extend_from_slice(&mark.to_le_bytes());
        let written = fs::write(&draft, &bytes).and_then(|()| fs::rename(&draft, file));
        if written.is_err() {
            let _ = fs::remove_file(&draft);
            return;
        }
        let mut seeds: Vec<(SystemTime, PathBuf)> = fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(Self::PREFIX)
            })
            .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())))
            .collect();
        seeds.sort();
        let surplus = seeds.len().saturating_sub(Self::KEPT);
        for (_, path) in seeds.into_iter().take(surplus) {
            let _ = fs::remove_file(path);
        }
    }

    fn mark(&self) -> (usize, usize, usize) {
        (self.functions.len(), self.image.len(), self.reasons.len())
    }

    fn rewind(&mut self, (functions, image, reasons): (usize, usize, usize)) {
        self.functions.truncate(functions);
        self.image.truncate(image);
        self.reasons.truncate(reasons);
        self.indices
            .retain(|_, index| (*index as usize) < functions);
        self.pool
            .retain(|_, slot| ((*slot ^ Machine::ABSOLUTE) as usize) < image);
        self.statics
            .retain(|_, address| ((*address - Machine::BASE) as usize) < image);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Strict,
    Fill,
    Loose,
}

struct Lowering<'tcx> {
    tcx: TyCtxt<'tcx>,
    env: ty::TypingEnv<'tcx>,
    findings: Vec<Finding>,
    stock: Stock,
    mode: Mode,
    missed: bool,
    tainted: bool,
    stocking: bool,
    base: u32,
    start: usize,
    ground: u32,
    functions: Vec<Option<Function>>,
    indices: HashMap<Instance<'tcx>, u32>,
    queue: VecDeque<(Instance<'tcx>, u32)>,
    image: Vec<u8>,
    pool: HashMap<Vec<u8>, u32>,
    allocations: HashMap<AllocId, u64>,
    stocked: HashMap<AllocId, u64>,
    statics: HashMap<DefId, u64>,
    reasons: Vec<String>,
}

impl<'tcx> Lowering<'tcx> {
    const ENTRY: &'static str = "`pub fn run` with parameters of integer types, `bool` or `&str`, returning an integer, `String` or `&'static str`";

    fn program(tcx: TyCtxt<'tcx>, stock: &mut Stock) -> Result<Program, Vec<Finding>> {
        if stock.image.len() > Stock::LIMIT {
            *stock = Stock::default();
        }
        let plan = if stock.closed {
            [Mode::Loose; 4]
        } else {
            [Mode::Strict, Mode::Fill, Mode::Strict, Mode::Loose]
        };
        let kept = stock.functions.len() as u32;
        let mut outcome = Err(Vec::new());
        for mode in plan {
            let mark = stock.mark();
            let mut lowering = Lowering::open(tcx, std::mem::take(stock), mode);
            outcome = lowering.pass();
            let (missed, tainted) = (lowering.missed, lowering.tainted);
            *stock = lowering.stock;
            if mode == Mode::Fill {
                if tainted {
                    stock.rewind(mark);
                    stock.closed = true;
                    eprintln!(
                        "rusterpret: a library function referred to the page, translated library functions are no longer added"
                    );
                }
                continue;
            }
            if !missed {
                break;
            }
        }
        let added = stock.functions.len() as u32 - kept.min(stock.functions.len() as u32);
        outcome.map(|program| Program {
            kept,
            added,
            ..program
        })
    }

    fn open(tcx: TyCtxt<'tcx>, mut stock: Stock, mode: Mode) -> Lowering<'tcx> {
        if stock.image.is_empty() {
            stock.image = vec![0; 16];
        }
        let filling = mode == Mode::Fill;
        Lowering {
            tcx,
            env: ty::TypingEnv::fully_monomorphized(),
            findings: Vec::new(),
            mode,
            missed: false,
            tainted: false,
            stocking: false,
            base: if filling {
                1 << 30
            } else {
                stock.functions.len() as u32
            },
            start: if filling {
                1 << 28
            } else {
                (stock.image.len() + 15) & !15
            },
            ground: if filling {
                1 << 24
            } else {
                stock.reasons.len() as u32
            },
            stock,
            functions: Vec::new(),
            indices: HashMap::new(),
            queue: VecDeque::new(),
            image: Vec::new(),
            pool: HashMap::new(),
            allocations: HashMap::new(),
            stocked: HashMap::new(),
            statics: HashMap::new(),
            reasons: Vec::new(),
        }
    }

    fn pass(&mut self) -> Result<Program, Vec<Finding>> {
        let tcx = self.tcx;
        let entry = self.entry();
        let viewer = self.viewer();
        let (Some((owner, parameters, output)), Some(viewer)) = (entry, viewer) else {
            return Err(std::mem::take(&mut self.findings));
        };
        let entry = self.function(Instance::mono(tcx, owner.to_def_id()));
        let viewer = self.function(viewer);
        while let Some((instance, index)) = self.queue.pop_front() {
            if self.missed {
                break;
            }
            self.stocking = index < self.base;
            let function = self.build(instance);
            if self.stocking {
                self.stock.functions[index as usize] = function;
            } else {
                self.functions[(index - self.base) as usize] = Some(function);
            }
            self.stocking = false;
        }
        if self.missed || self.mode == Mode::Fill {
            return Err(std::mem::take(&mut self.findings));
        }
        if !self.findings.is_empty() {
            self.findings.sort_by_key(|finding| finding.position);
            return Err(std::mem::take(&mut self.findings));
        }
        let mut functions = self.stock.functions.clone();
        functions.extend(std::mem::take(&mut self.functions).into_iter().flatten());
        let mut image = self.stock.image.clone();
        image.resize(self.start, 0);
        image.extend(std::mem::take(&mut self.image));
        image.resize(image.len() + 16, 0);
        let mut reasons = self.stock.reasons.clone();
        reasons.extend(std::mem::take(&mut self.reasons));
        Ok(Program {
            functions,
            entry,
            viewer,
            parameters,
            output,
            image,
            reasons,
            kept: 0,
            added: 0,
        })
    }

    fn pure(&self, instance: Instance<'tcx>) -> bool {
        let clean = |ty: Ty<'tcx>| {
            ty.walk().all(|part| match part.kind() {
                ty::GenericArgKind::Lifetime(_) => true,
                ty::GenericArgKind::Const(constant) => {
                    matches!(constant.kind(), ty::ConstKind::Value(_))
                }
                ty::GenericArgKind::Type(ty) => match ty.kind() {
                    ty::Bool
                    | ty::Char
                    | ty::Int(_)
                    | ty::Uint(_)
                    | ty::Float(_)
                    | ty::Str
                    | ty::Never
                    | ty::Tuple(_)
                    | ty::Array(..)
                    | ty::Slice(_)
                    | ty::RawPtr(..)
                    | ty::Ref(..)
                    | ty::FnPtr(..) => true,
                    ty::Adt(definition, _) => !definition.did().is_local(),
                    ty::Foreign(definition)
                    | ty::FnDef(definition, _)
                    | ty::Closure(definition, _)
                    | ty::Coroutine(definition, _)
                    | ty::CoroutineClosure(definition, _) => !definition.is_local(),
                    ty::Dynamic(predicates, _) => {
                        predicates
                            .principal_def_id()
                            .is_none_or(|definition| !definition.is_local())
                            && predicates
                                .auto_traits()
                                .all(|definition| !definition.is_local())
                    }
                    _ => false,
                },
            })
        };
        let shape = match instance.def {
            ty::InstanceKind::Item(_)
            | ty::InstanceKind::Intrinsic(_)
            | ty::InstanceKind::Virtual(..) => true,
            ty::InstanceKind::Shim(ty::ShimKind::DropGlue(_, subject)) => subject.is_none_or(clean),
            ty::InstanceKind::Shim(ty::ShimKind::FnPtr(_, subject))
            | ty::InstanceKind::Shim(ty::ShimKind::Clone(_, subject)) => clean(subject),
            ty::InstanceKind::Shim(ty::ShimKind::ClosureOnce { closure, .. }) => {
                !closure.is_local()
            }
            ty::InstanceKind::Shim(ty::ShimKind::VTable(_))
            | ty::InstanceKind::Shim(ty::ShimKind::Reify(..)) => true,
            _ => false,
        };
        shape
            && !instance.def_id().is_local()
            && instance.args.types().all(clean)
            && instance
                .args
                .consts()
                .all(|constant| matches!(constant.kind(), ty::ConstKind::Value(_)))
    }

    fn kept(&mut self, instance: Instance<'tcx>) -> Option<u32> {
        if !self.pure(instance) {
            return None;
        }
        let declared = if self.tcx.is_foreign_item(instance.def_id()) {
            " declared"
        } else {
            ""
        };
        let key = format!("{}{declared}", self.tcx.symbol_name(instance).name);
        if let Some(index) = self.stock.indices.get(&key) {
            return Some(*index);
        }
        match self.mode {
            Mode::Fill => {
                let index = self.stock.functions.len() as u32;
                self.stock.functions.push(Function {
                    name: String::new(),
                    local: false,
                    frame: 16,
                    parameters: Vec::new(),
                    result: (0, 0),
                    code: Vec::new(),
                    lists: Vec::new(),
                    tables: Vec::new(),
                    landings: Vec::new(),
                });
                self.stock.indices.insert(key, index);
                self.queue.push_back((instance, index));
                Some(index)
            }
            Mode::Strict => {
                self.missed = true;
                None
            }
            Mode::Loose => None,
        }
    }

    fn shelve(&mut self, function: Function) -> u32 {
        if self.stocking {
            self.stock.functions.push(function);
            self.stock.functions.len() as u32 - 1
        } else {
            self.functions.push(Some(function));
            self.base + self.functions.len() as u32 - 1
        }
    }

    fn span(&mut self, at: usize, length: usize) -> &mut [u8] {
        if at < self.start {
            &mut self.stock.image[at..at + length]
        } else {
            let at = at - self.start;
            &mut self.image[at..at + length]
        }
    }

    fn report(&mut self, span: Span, text: String) {
        let position = self
            .tcx
            .sess
            .source_map()
            .lookup_char_pos(span.source_callsite().lo());
        let finding = Finding {
            position: Some((position.line, position.col.0 + 1)),
            text,
        };
        if !self.findings.contains(&finding) {
            self.findings.push(finding);
        }
    }

    fn reason(&mut self, text: String) -> u32 {
        if let Some(index) = self.stock.reasons.iter().position(|known| *known == text) {
            return index as u32;
        }
        if self.stocking {
            self.stock.reasons.push(text);
            return self.stock.reasons.len() as u32 - 1;
        }
        let index = self
            .reasons
            .iter()
            .position(|known| *known == text)
            .unwrap_or_else(|| {
                self.reasons.push(text);
                self.reasons.len() - 1
            });
        self.ground + index as u32
    }

    fn entry(&mut self) -> Option<(LocalDefId, Vec<Parameter>, Output)> {
        let tcx = self.tcx;
        let found = tcx.hir_body_owners().find(|owner| {
            tcx.def_kind(*owner) == DefKind::Fn
                && tcx.item_name(owner.to_def_id()).as_str() == "run"
                && tcx.local_parent(*owner) == CRATE_DEF_ID
        });
        let Some(owner) = found else {
            self.findings.push(Finding {
                position: None,
                text: format!("the entry point {} is missing", Self::ENTRY),
            });
            return None;
        };
        let body = tcx.optimized_mir(owner.to_def_id());
        let names = tcx.fn_arg_idents(owner.to_def_id());
        let parameters: Option<Vec<Parameter>> = body
            .args_iter()
            .zip(names)
            .map(|(local, name)| {
                let ty = body.local_decls[local].ty;
                Some(Parameter {
                    name: name.as_ref()?.name.to_string(),
                    shown: ty.to_string(),
                    shape: self.shape(ty)?,
                })
            })
            .collect();
        let output = self.output(body.return_ty());
        let plain = !tcx.generics_of(owner).requires_monomorphization(tcx);
        match (parameters, output) {
            (Some(parameters), Some(output))
                if tcx.visibility(owner).is_public() && plain && names.len() == body.arg_count =>
            {
                Some((owner, parameters, output))
            }
            _ => {
                let text = format!("the entry point must be {}", Self::ENTRY);
                self.report(tcx.def_span(owner), text);
                None
            }
        }
    }

    fn size(&self, ty: Ty<'tcx>) -> u64 {
        self.tcx
            .layout_of(self.env.as_query_input(ty))
            .map_or(0, |layout| layout.size.bytes())
    }

    fn shape(&self, ty: Ty<'tcx>) -> Option<Shape> {
        match ty.kind() {
            ty::Int(_) | ty::Uint(_) if self.size(ty) <= 8 => Some(Shape::Integer {
                size: self.size(ty) as u8,
                signed: ty.is_signed(),
            }),
            ty::Bool => Some(Shape::Flag),
            ty::Ref(_, inner, _) if inner.is_str() => Some(Shape::Text),
            _ => None,
        }
    }

    fn output(&self, ty: Ty<'tcx>) -> Option<Output> {
        let text = self.tcx.lang_items().string();
        match ty.kind() {
            ty::Int(_) | ty::Uint(_) => Some(Output::Integer {
                size: self.size(ty) as u8,
                signed: ty.is_signed(),
            }),
            ty::Ref(_, inner, _) if inner.is_str() => Some(Output::Text { owned: false }),
            ty::Adt(definition, _) if Some(definition.did()) == text => {
                Some(Output::Text { owned: true })
            }
            _ => None,
        }
    }

    fn viewer(&mut self) -> Option<Instance<'tcx>> {
        let tcx = self.tcx;
        let found = tcx.get_diagnostic_item(Symbol::intern("string_as_str"));
        if found.is_none() {
            self.findings.push(Finding {
                position: None,
                text: String::from("the standard library has no `String::as_str`"),
            });
        }
        found.map(|definition| Instance::mono(tcx, definition))
    }

    fn linked(&self, instance: Instance<'tcx>) -> Option<Instance<'tcx>> {
        let tcx = self.tcx;
        let definition = instance.def_id();
        let name = tcx
            .is_foreign_item(definition)
            .then(|| tcx.item_name(definition))?;
        if !name.as_str().starts_with("__rust_") || Host::system(name.as_str()).is_some() {
            return None;
        }
        tcx.crates(())
            .iter()
            .flat_map(|krate| tcx.module_children(krate.as_def_id()))
            .find_map(|child| match child.res {
                rustc_hir::def::Res::Def(DefKind::Fn, found)
                    if child.ident.name == name && !tcx.is_foreign_item(found) =>
                {
                    Some(Instance::mono(tcx, found))
                }
                _ => None,
            })
    }

    fn function(&mut self, instance: Instance<'tcx>) -> u32 {
        if let Some(index) = self.indices.get(&instance) {
            return *index;
        }
        if let Some(defined) = self.linked(instance) {
            let index = self.function(defined);
            self.indices.insert(instance, index);
            return index;
        }
        let index = match self.kept(instance) {
            Some(index) => index,
            None => {
                self.tainted |= self.stocking;
                let index = self.base + self.functions.len() as u32;
                self.functions.push(None);
                self.queue.push_back((instance, index));
                index
            }
        };
        self.indices.insert(instance, index);
        index
    }

    fn reserve(&mut self, size: usize, align: usize) -> usize {
        let length = ((size + 7) & !7).max(8);
        if self.stocking {
            let start = (self.stock.image.len() + align - 1) & !(align - 1);
            self.stock.image.resize(start + length, 0);
            start
        } else {
            let start = (self.start + self.image.len() + align - 1) & !(align - 1);
            self.image.resize(start - self.start + length, 0);
            start
        }
    }

    fn scalar(&mut self, bytes: &[u8]) -> u32 {
        if bytes.is_empty() {
            return Machine::ABSOLUTE;
        }
        if let Some(slot) = self.stock.pool.get(bytes) {
            return *slot;
        }
        if !self.stocking
            && let Some(slot) = self.pool.get(bytes)
        {
            return *slot;
        }
        let start = self.reserve(bytes.len(), if bytes.len() > 8 { 16 } else { 8 });
        self.span(start, bytes.len()).copy_from_slice(bytes);
        let slot = Machine::ABSOLUTE | start as u32;
        if self.stocking {
            self.stock.pool.insert(bytes.to_vec(), slot);
        } else {
            self.pool.insert(bytes.to_vec(), slot);
        }
        slot
    }

    fn note(&mut self, id: AllocId, address: u64) {
        if self.stocking {
            self.stocked.insert(id, address);
        } else {
            self.allocations.insert(id, address);
        }
    }

    fn allocation(&mut self, id: AllocId) -> u64 {
        let known = self.stocked.get(&id).or(if self.stocking {
            None
        } else {
            self.allocations.get(&id)
        });
        if let Some(address) = known {
            return *address;
        }
        let tcx = self.tcx;
        let address = match tcx.global_alloc(id) {
            GlobalAlloc::Memory(memory) => return self.memory(Ok(id), memory.inner()),
            GlobalAlloc::Static(definition) => self.fixed(definition),
            GlobalAlloc::Function { instance } => {
                Machine::FUNCTIONS + 16 * u64::from(self.function(instance))
            }
            GlobalAlloc::VTable(ty, predicates) => {
                let principal = predicates
                    .principal()
                    .map(|principal| tcx.instantiate_bound_regions_with_erased(principal));
                let table = tcx.vtable_allocation((ty, principal));
                self.allocation(table)
            }
            GlobalAlloc::TypeId { .. } => 0,
        };
        self.note(id, address);
        address
    }

    fn fixed(&mut self, definition: DefId) -> u64 {
        if let Some(address) = self.statics.get(&definition) {
            return *address;
        }
        let key =
            (!definition.is_local()).then(|| format!("{:?}", self.tcx.def_path_hash(definition)));
        if let Some(address) = key.as_ref().and_then(|key| self.stock.statics.get(key)) {
            let address = *address;
            self.statics.insert(definition, address);
            return address;
        }
        let keeping = key.is_some() && self.mode == Mode::Fill;
        self.missed |= key.is_some() && self.mode == Mode::Strict;
        self.tainted |= self.stocking && !keeping;
        let before = std::mem::replace(&mut self.stocking, keeping);
        let address = self.place(definition);
        self.stocking = before;
        if let Some(key) = key.filter(|_| keeping) {
            self.stock.statics.insert(key, address);
        }
        address
    }

    fn place(&mut self, definition: DefId) -> u64 {
        if self.tcx.is_foreign_item(definition) {
            let name = self.tcx.item_name(definition).to_string();
            let value = match Host::system(&name) {
                Some((parameters, result, host)) => {
                    let function = self.symbol(name, parameters, result, host, result);
                    Machine::FUNCTIONS + 16 * u64::from(self.shelve(function))
                }
                None => 0,
            };
            let start = self.reserve(8, 8);
            self.span(start, 8).copy_from_slice(&value.to_le_bytes());
            let address = Machine::BASE + start as u64;
            self.statics.insert(definition, address);
            return address;
        }
        match self.tcx.eval_static_initializer(definition) {
            Ok(allocation) => self.memory(Err(definition), allocation.inner()),
            Err(_) => 0,
        }
    }

    fn symbol(
        &mut self,
        name: String,
        sizes: &[u32],
        result: u32,
        function: Host,
        size: u32,
    ) -> Function {
        let mut top = (result + 15) & !15;
        let mut parameters = Vec::new();
        for size in sizes {
            parameters.push((top, *size));
            top += (*size + 15) & !15;
        }
        let slots = parameters.iter().map(|(offset, _)| *offset).collect();
        Function {
            name,
            local: false,
            frame: top + 16,
            parameters,
            result: (0, result),
            code: vec![
                Op::Host {
                    function,
                    size,
                    arguments: 0,
                    dst: 0,
                },
                Op::Return,
            ],
            lists: vec![slots],
            tables: Vec::new(),
            landings: Vec::new(),
        }
    }

    fn memory(&mut self, key: Result<AllocId, DefId>, allocation: &Allocation) -> u64 {
        let length = allocation.len();
        let align = (allocation.align.bytes() as usize).max(8);
        let start = self.reserve(length, align);
        let bytes = allocation.inspect_with_uninit_and_ptr_outside_interpreter(0..length);
        self.span(start, length).copy_from_slice(bytes);
        let address = Machine::BASE + start as u64;
        match key {
            Ok(id) => self.note(id, address),
            Err(definition) => {
                self.statics.insert(definition, address);
            }
        };
        let pointers: Vec<(usize, AllocId)> = allocation
            .provenance()
            .ptrs()
            .iter()
            .map(|(offset, provenance)| (offset.bytes() as usize, provenance.alloc_id()))
            .collect();
        for (offset, target) in pointers {
            let at = start + offset;
            let addend = u64::from_le_bytes((&*self.span(at, 8)).try_into().unwrap_or([0; 8]));
            let base = self.allocation(target);
            self.span(at, 8)
                .copy_from_slice(&base.wrapping_add(addend).to_le_bytes());
        }
        address
    }

    fn build(&mut self, instance: Instance<'tcx>) -> Function {
        let tcx = self.tcx;
        let definition = instance.def_id();
        let name = tcx.def_path_str(definition);
        match instance.def {
            ty::InstanceKind::Item(_) if tcx.is_foreign_item(definition) => {
                self.foreign(instance, name)
            }
            ty::InstanceKind::Intrinsic(_)
            | ty::InstanceKind::LlvmIntrinsic(_)
            | ty::InstanceKind::Virtual(..) => {
                let reason = format!("an indirect use of `{name}`");
                self.stub(name, reason)
            }
            ty::InstanceKind::Item(_) if !tcx.is_mir_available(definition) => {
                let reason = format!("`{name}`, for which the compiler has no MIR");
                self.stub(name, reason)
            }
            _ => Scope::lower(self, instance, name),
        }
    }

    fn stub(&mut self, name: String, reason: String) -> Function {
        let reason = self.reason(reason);
        Function {
            name,
            local: false,
            frame: 16,
            parameters: Vec::new(),
            result: (0, 0),
            code: vec![Op::Trap { reason }],
            lists: Vec::new(),
            tables: Vec::new(),
            landings: Vec::new(),
        }
    }

    fn foreign(&mut self, instance: Instance<'tcx>, name: String) -> Function {
        let tcx = self.tcx;
        let signature = tcx
            .normalize_erasing_late_bound_regions(self.env, instance.ty(tcx, self.env).fn_sig(tcx));
        let result = self.size(signature.output()) as u32;
        let mut top = (result + 15) & !15;
        let mut parameters = Vec::new();
        for input in signature.inputs() {
            let size = self.size(*input) as u32;
            parameters.push((top, size));
            top += (size + 15) & !15;
        }
        let slots: Vec<u32> = parameters.iter().map(|(offset, _)| *offset).collect();
        let item = tcx.item_name(instance.def_id());
        let sizes: Vec<u32> = parameters.iter().map(|(_, size)| *size).collect();
        if let Some((_, _, host)) = Host::system(item.as_str()) {
            return self.symbol(name, &sizes, result, host, result);
        }
        if let Some((host, size)) = Host::math(item.as_str()) {
            return self.symbol(name, &sizes, result, host, size);
        }
        if matches!(
            item.as_str(),
            "__rust_no_alloc_shim_is_unstable_v2" | "miri_promise_symbolic_alignment"
        ) {
            return self.symbol(name, &sizes, result, Host::Nothing, 0);
        }
        let alarm = match (item.as_str(), signature.inputs().first(), slots.first()) {
            ("panic_impl", Some(information), Some(slot)) => self.alarm(*information, *slot, top),
            _ => None,
        };
        let (code, lists, frame) = match alarm {
            Some(alarm) => alarm,
            None => {
                let reason = self.reason(format!("a call to the foreign function `{name}`"));
                (vec![Op::Trap { reason }], Vec::new(), top + 16)
            }
        };
        Function {
            name,
            local: false,
            frame,
            parameters,
            result: (0, result),
            code,
            lists,
            tables: Vec::new(),
            landings: Vec::new(),
        }
    }

    fn alarm(
        &mut self,
        information: Ty<'tcx>,
        slot: u32,
        top: u32,
    ) -> Option<(Vec<Op>, Vec<Vec<u32>>, u32)> {
        let tcx = self.tcx;
        let subject = information.builtin_deref(true)?;
        let method = tcx
            .get_diagnostic_item(Symbol::intern("ToString"))
            .and_then(|shown| {
                tcx.associated_items(shown)
                    .filter_by_name_unhygienic(Symbol::intern("to_string"))
                    .next()
                    .map(|item| item.def_id)
            })?;
        let describe = Instance::expect_resolve(
            tcx,
            self.env,
            method,
            tcx.mk_args(&[subject.into()]),
            DUMMY_SP,
        );
        let view = self.viewer()?;
        let handler = tcx
            .lang_items()
            .panic_impl()
            .filter(|handler| !tcx.is_foreign_item(*handler))?;
        let handler = self.function(Instance::mono(tcx, handler));
        let (describe, view) = (self.function(describe), self.function(view));
        let (text, reference, shown) = (top, top + 32, top + 48);
        let code = vec![
            Op::Call {
                function: describe,
                arguments: 0,
                dst: text,
                next: 1,
            },
            Op::Address {
                dst: reference,
                of: text,
            },
            Op::Call {
                function: view,
                arguments: 1,
                dst: shown,
                next: 3,
            },
            Op::Host {
                function: Host::Panic,
                size: 0,
                arguments: 2,
                dst: 0,
            },
            Op::Call {
                function: handler,
                arguments: 0,
                dst: 0,
                next: 5,
            },
            Op::Return,
        ];
        let lists = vec![vec![slot], vec![reference], vec![shown, shown + 8]];
        Some((code, lists, top + 80))
    }
}

struct Scope<'a, 'tcx> {
    owner: &'a mut Lowering<'tcx>,
    instance: Instance<'tcx>,
    body: &'tcx mir::Body<'tcx>,
    local: bool,
    locals: Vec<u32>,
    location: Option<u32>,
    floor: u32,
    top: u32,
    high: u32,
    code: Vec<Op>,
    labels: Vec<u32>,
    lists: Vec<Vec<u32>>,
    tables: Vec<Table>,
    landing: Option<u32>,
    landings: Vec<(u32, u32)>,
    fatal: Option<u32>,
}

impl<'a, 'tcx> Scope<'a, 'tcx> {
    const UNBOUND: u32 = u32::MAX;

    fn lower(owner: &'a mut Lowering<'tcx>, instance: Instance<'tcx>, name: String) -> Function {
        let tcx = owner.tcx;
        let body = tcx.instance_mir(instance.def);
        let mut scope = Scope {
            owner,
            instance,
            body,
            local: instance.def_id().is_local(),
            locals: Vec::new(),
            location: None,
            floor: 0,
            top: 0,
            high: 0,
            code: Vec::new(),
            labels: vec![Self::UNBOUND; body.basic_blocks.len()],
            lists: Vec::new(),
            tables: Vec::new(),
            landing: None,
            landings: Vec::new(),
            fatal: None,
        };
        let mut sizes = Vec::new();
        for declaration in body.local_decls.iter() {
            let ty = scope.mono(declaration.ty);
            let (size, align) = scope
                .layout(ty, declaration.source_info.span)
                .map_or((0, 1), |layout| (layout.size.bytes(), layout.align.bytes()));
            let offset = scope.temp(size, align);
            scope.locals.push(offset);
            sizes.push(size as u32);
        }
        scope.code.clear();
        if instance.def.requires_caller_location(tcx) {
            scope.location = Some(scope.temp(8, 8));
        }
        scope.floor = scope.top;
        for (block, data) in body.basic_blocks.iter_enumerated() {
            scope.bind(block.as_u32());
            for statement in &data.statements {
                scope.top = scope.floor;
                scope.statement(statement);
            }
            scope.top = scope.floor;
            scope.terminator(data.terminator());
        }
        let mut parameters = Vec::new();
        for local in body.args_iter() {
            let (offset, size) = (scope.locals[local.as_usize()], sizes[local.as_usize()]);
            let spread = (body.spread_arg == Some(local))
                .then(|| scope.mono(body.local_decls[local].ty))
                .and_then(|ty| scope.layout(ty, body.span));
            match spread {
                Some(tuple) => {
                    for field in 0..tuple.fields.count() {
                        parameters.push((
                            offset + tuple.fields.offset(field).bytes() as u32,
                            tuple.field(&scope.cx(), field).size.bytes() as u32,
                        ));
                    }
                }
                None => parameters.push((offset, size)),
            }
        }
        if let Some(location) = scope.location {
            parameters.push((location, 8));
        }
        let result = (scope.locals[0], sizes[0]);
        scope.finish(name, parameters, result)
    }

    fn finish(mut self, name: String, parameters: Vec<(u32, u32)>, result: (u32, u32)) -> Function {
        let reason = self
            .owner
            .reason(String::from("the return of a call that never returns"));
        let end = self.code.len() as u32;
        self.code.push(Op::Trap { reason });
        if let Some(fatal) = self.fatal {
            self.bind(fatal);
            self.signal(Host::Abort);
        }
        let labels = &self.labels;
        let at = |label: u32| match labels.get(label as usize) {
            Some(pc) if *pc != Self::UNBOUND => *pc,
            _ => end,
        };
        for op in &mut self.code {
            match op {
                Op::Jump { target } => *target = at(*target),
                Op::Branch {
                    then, otherwise, ..
                } => {
                    *then = at(*then);
                    *otherwise = at(*otherwise);
                }
                Op::Call { next, .. } | Op::CallPointer { next, .. } => *next = at(*next),
                _ => {}
            }
        }
        for table in &mut self.tables {
            for (_, target) in &mut table.cases {
                *target = at(*target);
            }
            table.otherwise = at(table.otherwise);
        }
        let mut landings: Vec<(u32, u32)> = self
            .landings
            .iter()
            .map(|(back, cleanup)| (at(*back), at(*cleanup)))
            .collect();
        landings.sort();
        Function {
            name,
            local: self.local,
            frame: (self.high + 15) & !15,
            parameters,
            result,
            code: self.code,
            lists: self.lists,
            tables: self.tables,
            landings,
        }
    }

    fn mono<T: ty::TypeFoldable<TyCtxt<'tcx>>>(&self, value: T) -> T {
        let tcx = self.owner.tcx;
        self.instance.instantiate_mir_and_normalize_erasing_regions(
            tcx,
            self.owner.env,
            ty::EarlyBinder::bind(tcx, value),
        )
    }

    fn cx(&self) -> LayoutCx<'tcx> {
        LayoutCx::new(self.owner.tcx, self.owner.env)
    }

    fn layout(&mut self, ty: Ty<'tcx>, span: Span) -> Option<TyAndLayout<'tcx>> {
        let found = self.owner.tcx.layout_of(self.owner.env.as_query_input(ty));
        match found {
            Ok(layout) => Some(layout),
            Err(_) => self.unsupported(span, format!("the type `{ty}`, whose layout is not known")),
        }
    }

    fn unsupported<T>(&mut self, span: Span, text: String) -> Option<T> {
        if self.local {
            self.owner.report(span, text.clone());
        }
        self.trap(text);
        None
    }

    fn trap(&mut self, text: String) {
        let reason = self.owner.reason(text);
        self.emit(Op::Trap { reason });
    }

    fn emit(&mut self, op: Op) {
        let (op, target) = match (op, self.landing) {
            (
                Op::Call {
                    function,
                    arguments,
                    dst,
                    next,
                },
                Some(_),
            ) => {
                let back = self.label();
                let call = Op::Call {
                    function,
                    arguments,
                    dst,
                    next: back,
                };
                (call, Some((back, next)))
            }
            (
                Op::CallPointer {
                    pointer,
                    arguments,
                    dst,
                    next,
                },
                Some(_),
            ) => {
                let back = self.label();
                let call = Op::CallPointer {
                    pointer,
                    arguments,
                    dst,
                    next: back,
                };
                (call, Some((back, next)))
            }
            (op, _) => (op, None),
        };
        self.code.push(op);
        if let (Some((back, next)), Some(cleanup)) = (target, self.landing) {
            self.bind(back);
            self.landings.push((back, cleanup));
            self.code.push(Op::Jump { target: next });
        }
    }

    fn signal(&mut self, function: Host) {
        let arguments = self.list(Vec::new());
        self.code.push(Op::Host {
            function,
            size: 0,
            arguments,
            dst: 0,
        });
    }

    fn label(&mut self) -> u32 {
        self.labels.push(Self::UNBOUND);
        self.labels.len() as u32 - 1
    }

    fn bind(&mut self, label: u32) {
        self.labels[label as usize] = self.code.len() as u32;
    }

    fn list(&mut self, slots: Vec<u32>) -> u32 {
        self.lists.push(slots);
        self.lists.len() as u32 - 1
    }

    fn temp(&mut self, size: u64, align: u64) -> u32 {
        let align = align.clamp(1, 16) as u32;
        let offset = (self.top + align - 1) & !(align - 1);
        self.top = offset + size as u32;
        self.high = self.high.max(self.top + 8);
        offset
    }

    fn copy(&mut self, dst: u32, src: u32, size: u64) {
        if dst == src {
            return;
        }
        match size {
            0 => {}
            4 => self.emit(Op::Copy4 { dst, src }),
            8 => self.emit(Op::Copy8 { dst, src }),
            _ => self.emit(Op::Copy {
                dst,
                src,
                size: size as u32,
            }),
        }
    }

    fn load(&mut self, dst: u32, spot: Spot, size: u64) {
        match spot {
            Spot::Slot(src) => self.copy(dst, src, size),
            Spot::Behind {
                pointer, offset, ..
            } if size > 0 => self.emit(Op::Load {
                dst,
                pointer,
                offset: offset as i32,
                size: size as u32,
            }),
            Spot::Behind { .. } => {}
        }
    }

    fn slot(&mut self, spot: Spot, size: u64) -> u32 {
        match spot {
            Spot::Slot(slot) => slot,
            Spot::Behind { .. } => {
                let dst = self.temp(size, 16);
                self.load(dst, spot, size);
                dst
            }
        }
    }

    fn address(&mut self, spot: Spot) -> u32 {
        match spot {
            Spot::Slot(of) => {
                let dst = self.temp(8, 8);
                self.emit(Op::Address { dst, of });
                dst
            }
            Spot::Behind {
                pointer, offset: 0, ..
            } => pointer,
            Spot::Behind {
                pointer, offset, ..
            } => {
                let dst = self.temp(8, 8);
                let by = self.owner.scalar(&offset.to_le_bytes());
                self.emit(Op::Int {
                    op: Binary::Add,
                    size: 8,
                    signed: false,
                    dst,
                    left: pointer,
                    right: by,
                });
                dst
            }
        }
    }

    fn refer(&mut self, dst: u32, spot: Spot, wide: bool, span: Span) -> Option<()> {
        let meta = match spot {
            Spot::Behind { meta, .. } => meta,
            Spot::Slot(_) => None,
        };
        let kept = match (wide, meta) {
            (true, Some(meta)) if meta == dst => {
                let kept = self.temp(8, 8);
                self.copy(kept, meta, 8);
                Some(kept)
            }
            (true, Some(meta)) => Some(meta),
            (true, None) => {
                return self.unsupported(
                    span,
                    String::from("a reference to an unsized place without its length"),
                );
            }
            (false, _) => None,
        };
        match spot {
            Spot::Slot(of) => self.emit(Op::Address { dst, of }),
            Spot::Behind { .. } => {
                let pointer = self.address(spot);
                self.copy(dst, pointer, 8);
            }
        }
        if let Some(meta) = kept {
            self.copy(dst + 8, meta, 8);
        }
        Some(())
    }

    fn place(&mut self, place: mir::Place<'tcx>, span: Span) -> Option<(Spot, TyAndLayout<'tcx>)> {
        let tcx = self.owner.tcx;
        let mut spot = Spot::Slot(self.locals[place.local.as_usize()]);
        let mut current = mir::PlaceTy::from_ty(self.mono(self.body.local_decls[place.local].ty));
        let mut layout = self.layout(current.ty, span)?;
        for element in place.projection.iter() {
            let before = layout;
            current = current.projection_ty(tcx, element);
            current.ty = self.mono(current.ty);
            let whole = self.layout(current.ty, span)?;
            layout = match current.variant_index {
                Some(variant) => whole.for_variant(&self.cx(), variant),
                None => whole,
            };
            spot = match element {
                mir::ProjectionElem::Deref => {
                    let wide = before.size.bytes() == 16;
                    let pointer = self.slot(spot, before.size.bytes());
                    Spot::Behind {
                        pointer,
                        offset: 0,
                        meta: wide.then_some(pointer + 8),
                    }
                }
                mir::ProjectionElem::Field(field, _) => {
                    spot.shift(before.fields.offset(field.as_usize()).bytes())
                }
                mir::ProjectionElem::Downcast(..)
                | mir::ProjectionElem::OpaqueCast(_)
                | mir::ProjectionElem::UnwrapUnsafeBinder(_) => spot,
                mir::ProjectionElem::Index(local) => {
                    let pointer = self.address(spot);
                    let dst = self.temp(8, 8);
                    self.emit(Op::Offset {
                        dst,
                        pointer,
                        index: self.locals[local.as_usize()],
                        stride: layout.size.bytes() as u32,
                    });
                    Spot::Behind {
                        pointer: dst,
                        offset: 0,
                        meta: None,
                    }
                }
                mir::ProjectionElem::ConstantIndex {
                    offset,
                    from_end: false,
                    ..
                } => spot.shift(offset * layout.size.bytes()),
                mir::ProjectionElem::ConstantIndex {
                    offset,
                    from_end: true,
                    ..
                } => match (before.ty.kind(), spot) {
                    (ty::Array(..), _) => {
                        spot.shift((before.fields.count() as u64 - offset) * layout.size.bytes())
                    }
                    (
                        _,
                        Spot::Behind {
                            meta: Some(length), ..
                        },
                    ) => {
                        let index = self.temp(8, 8);
                        let back = self.owner.scalar(&offset.to_le_bytes());
                        self.emit(Op::Int {
                            op: Binary::Sub,
                            size: 8,
                            signed: false,
                            dst: index,
                            left: length,
                            right: back,
                        });
                        let pointer = self.address(spot);
                        let dst = self.temp(8, 8);
                        self.emit(Op::Offset {
                            dst,
                            pointer,
                            index,
                            stride: layout.size.bytes() as u32,
                        });
                        Spot::Behind {
                            pointer: dst,
                            offset: 0,
                            meta: None,
                        }
                    }
                    _ => {
                        return self.unsupported(
                            span,
                            String::from("an index from the end of a place without a length"),
                        );
                    }
                },
                mir::ProjectionElem::Subslice { from, to, from_end } => {
                    let stride = before.field(&self.cx(), 0).size.bytes();
                    match (spot.shift(from * stride), from_end) {
                        (
                            Spot::Behind {
                                pointer,
                                offset,
                                meta: Some(length),
                            },
                            true,
                        ) if !matches!(before.ty.kind(), ty::Array(..)) => {
                            let rest = self.temp(8, 8);
                            let cut = self.owner.scalar(&(from + to).to_le_bytes());
                            self.emit(Op::Int {
                                op: Binary::Sub,
                                size: 8,
                                signed: false,
                                dst: rest,
                                left: length,
                                right: cut,
                            });
                            Spot::Behind {
                                pointer,
                                offset,
                                meta: Some(rest),
                            }
                        }
                        (moved, _) => moved,
                    }
                }
                _ => {
                    return self.unsupported(span, format!("the place projection `{element:?}`"));
                }
            };
        }
        Some((spot, layout))
    }

    fn constant(
        &mut self,
        constant: &mir::ConstOperand<'tcx>,
        span: Span,
    ) -> Option<(Spot, TyAndLayout<'tcx>)> {
        let tcx = self.owner.tcx;
        let value = self.mono(constant.const_);
        let layout = self.layout(value.ty(), span)?;
        let size = layout.size.bytes() as usize;
        let Ok(evaluated) = value.eval(tcx, self.owner.env, constant.span) else {
            return self.unsupported(span, String::from("a constant that cannot be evaluated"));
        };
        let slot = match evaluated {
            mir::ConstValue::ZeroSized => Machine::ABSOLUTE,
            mir::ConstValue::Scalar(Scalar::Int(number)) => self
                .owner
                .scalar(&number.to_bits_unchecked().to_le_bytes()[..size.min(16)]),
            mir::ConstValue::Scalar(Scalar::Ptr(pointer, _)) => {
                let (provenance, offset) = pointer.prov_and_relative_offset();
                let base = self.owner.allocation(provenance.alloc_id());
                self.owner
                    .scalar(&base.wrapping_add(offset.bytes()).to_le_bytes())
            }
            mir::ConstValue::Slice { alloc_id, meta } => {
                let base = self.owner.allocation(alloc_id);
                self.owner
                    .scalar(&[base.to_le_bytes(), meta.to_le_bytes()].concat())
            }
            mir::ConstValue::Indirect { alloc_id, offset } => {
                let base = self.owner.allocation(alloc_id);
                Machine::ABSOLUTE | (base + offset.bytes() - Machine::BASE) as u32
            }
        };
        Some((Spot::Slot(slot), layout))
    }

    fn operand(
        &mut self,
        operand: &mir::Operand<'tcx>,
        span: Span,
    ) -> Option<(Spot, TyAndLayout<'tcx>)> {
        match operand {
            mir::Operand::Copy(place) | mir::Operand::Move(place) => self.place(*place, span),
            mir::Operand::Constant(constant) => self.constant(constant, span),
            mir::Operand::RuntimeChecks(check) => {
                let on = matches!(check, mir::RuntimeChecks::OverflowChecks);
                let slot = self.owner.scalar(&[u8::from(on)]);
                let layout = self.layout(self.owner.tcx.types.bool, span)?;
                Some((Spot::Slot(slot), layout))
            }
        }
    }

    fn value(
        &mut self,
        operand: &mir::Operand<'tcx>,
        span: Span,
    ) -> Option<(u32, TyAndLayout<'tcx>)> {
        let (spot, layout) = self.operand(operand, span)?;
        Some((self.slot(spot, layout.size.bytes()), layout))
    }

    fn put(&mut self, dst: u32, operand: &mir::Operand<'tcx>, span: Span) -> Option<()> {
        let (spot, layout) = self.operand(operand, span)?;
        self.load(dst, spot, layout.size.bytes());
        Some(())
    }

    fn statement(&mut self, statement: &mir::Statement<'tcx>) -> Option<()> {
        let span = statement.source_info.span;
        match &statement.kind {
            mir::StatementKind::Assign(assign) => {
                let (place, rvalue) = &**assign;
                let (spot, layout) = self.place(*place, span)?;
                let size = layout.size.bytes();
                match spot {
                    Spot::Slot(dst) => self.rvalue(dst, layout, rvalue, statement.source_info),
                    Spot::Behind {
                        pointer, offset, ..
                    } => {
                        let dst = self.temp(size, 16);
                        self.rvalue(dst, layout, rvalue, statement.source_info)?;
                        if size > 0 {
                            self.emit(Op::Store {
                                pointer,
                                offset: offset as i32,
                                src: dst,
                                size: size as u32,
                            });
                        }
                        Some(())
                    }
                }
            }
            mir::StatementKind::Intrinsic(intrinsic) => match &**intrinsic {
                mir::NonDivergingIntrinsic::Assume(_) => Some(()),
                mir::NonDivergingIntrinsic::CopyNonOverlapping(copy) => {
                    let (source, pointer) = self.value(&copy.src, span)?;
                    let (target, _) = self.value(&copy.dst, span)?;
                    let (count, _) = self.value(&copy.count, span)?;
                    let element = self.pointee(pointer.ty, span)?;
                    let arguments = self.list(vec![source, target, count]);
                    self.emit(Op::Host {
                        function: Host::Move,
                        size: element.size.bytes() as u32,
                        arguments,
                        dst: 0,
                    });
                    Some(())
                }
            },
            mir::StatementKind::SetDiscriminant {
                place,
                variant_index,
            } => {
                let (spot, layout) = self.place(**place, span)?;
                if let Some((offset, slot, width)) = self.stamp(layout, *variant_index) {
                    match spot.shift(offset) {
                        Spot::Slot(dst) => self.copy(dst, slot, width),
                        Spot::Behind {
                            pointer, offset, ..
                        } => self.emit(Op::Store {
                            pointer,
                            offset: offset as i32,
                            src: slot,
                            size: width as u32,
                        }),
                    }
                }
                Some(())
            }
            mir::StatementKind::StorageLive(_)
            | mir::StatementKind::StorageDead(_)
            | mir::StatementKind::Nop
            | mir::StatementKind::FakeRead(_)
            | mir::StatementKind::PlaceMention(_)
            | mir::StatementKind::AscribeUserType(..)
            | mir::StatementKind::Coverage(_)
            | mir::StatementKind::ConstEvalCounter
            | mir::StatementKind::BackwardIncompatibleDropHint { .. } => Some(()),
        }
    }

    fn pointee(&mut self, pointer: Ty<'tcx>, span: Span) -> Option<TyAndLayout<'tcx>> {
        match pointer.builtin_deref(true) {
            Some(inner) => self.layout(inner, span),
            None => self.unsupported(span, format!("a pointer operation on `{pointer}`")),
        }
    }

    fn kind(ty: Ty<'tcx>) -> Kind {
        match ty.kind() {
            ty::Int(_) => Kind::Signed,
            ty::Float(_) => Kind::Float,
            _ => Kind::Unsigned,
        }
    }

    fn binary(operator: mir::BinOp) -> Binary {
        match operator {
            mir::BinOp::Add | mir::BinOp::AddUnchecked | mir::BinOp::AddWithOverflow => Binary::Add,
            mir::BinOp::Sub | mir::BinOp::SubUnchecked | mir::BinOp::SubWithOverflow => Binary::Sub,
            mir::BinOp::Mul | mir::BinOp::MulUnchecked | mir::BinOp::MulWithOverflow => Binary::Mul,
            mir::BinOp::Div => Binary::Div,
            mir::BinOp::Rem => Binary::Rem,
            mir::BinOp::BitXor => Binary::Xor,
            mir::BinOp::BitAnd => Binary::And,
            mir::BinOp::BitOr => Binary::Or,
            mir::BinOp::Shl | mir::BinOp::ShlUnchecked => Binary::Shl,
            mir::BinOp::Shr | mir::BinOp::ShrUnchecked => Binary::Shr,
            mir::BinOp::Eq => Binary::Eq,
            mir::BinOp::Lt => Binary::Lt,
            mir::BinOp::Le => Binary::Le,
            mir::BinOp::Ne => Binary::Ne,
            mir::BinOp::Ge => Binary::Ge,
            mir::BinOp::Gt => Binary::Gt,
            mir::BinOp::Cmp => Binary::Cmp,
            mir::BinOp::Offset => Binary::Add,
        }
    }

    fn arithmetic(&mut self, op: Binary, kind: Kind, size: u64, dst: u32, left: u32, right: u32) {
        match (kind, size) {
            (Kind::Float, 2 | 16) => self.trap(String::from("arithmetic on `f16` or `f128`")),
            (Kind::Float, _) => self.emit(Op::Float {
                op,
                size: size as u8,
                dst,
                left,
                right,
            }),
            (_, 16) => self.emit(Op::Wide {
                op,
                signed: kind == Kind::Signed,
                dst,
                left,
                right,
            }),
            _ => self.emit(Op::Int {
                op,
                size: size as u8,
                signed: kind == Kind::Signed,
                dst,
                left,
                right,
            }),
        }
    }

    fn exotic(layout: TyAndLayout<'tcx>) -> bool {
        Self::kind(layout.ty) == Kind::Float && matches!(layout.size.bytes(), 2 | 16)
    }

    fn convert(&mut self, dst: u32, src: u32, from: TyAndLayout<'tcx>, to: TyAndLayout<'tcx>) {
        let (source, target) = (Self::kind(from.ty), Self::kind(to.ty));
        let plain = source != Kind::Float && target != Kind::Float;
        if Self::exotic(from) || Self::exotic(to) {
            self.trap(String::from("a conversion of `f16` or `f128`"));
        } else if plain && from.size.bytes() >= to.size.bytes() {
            self.copy(dst, src, to.size.bytes());
        } else {
            self.emit(Op::Cast {
                dst,
                src,
                from: from.size.bytes() as u8,
                source,
                to: to.size.bytes() as u8,
                target,
            });
        }
    }

    fn rvalue(
        &mut self,
        dst: u32,
        layout: TyAndLayout<'tcx>,
        rvalue: &mir::Rvalue<'tcx>,
        info: mir::SourceInfo,
    ) -> Option<()> {
        let span = info.span;
        let tcx = self.owner.tcx;
        let size = layout.size.bytes();
        match rvalue {
            mir::Rvalue::Use(operand, _) | mir::Rvalue::WrapUnsafeBinder(operand, _) => {
                self.put(dst, operand, span)
            }
            mir::Rvalue::CopyForDeref(place) => {
                let (spot, _) = self.place(*place, span)?;
                self.load(dst, spot, size);
                Some(())
            }
            mir::Rvalue::Ref(_, _, place) | mir::Rvalue::RawPtr(_, place) => {
                let (spot, _) = self.place(*place, span)?;
                self.refer(dst, spot, size == 16, span)
            }
            mir::Rvalue::ThreadLocalRef(definition) => {
                let address = self.owner.fixed(*definition);
                let slot = self.owner.scalar(&address.to_le_bytes());
                self.copy(dst, slot, 8);
                Some(())
            }
            mir::Rvalue::Repeat(operand, count) => {
                let count = self.mono(*count).try_to_target_usize(tcx);
                let Some(count) = count else {
                    return self.unsupported(span, String::from("an array of unknown length"));
                };
                let (src, element) = self.value(operand, span)?;
                if count > 0 && element.size.bytes() > 0 {
                    self.emit(Op::Fill {
                        dst,
                        src,
                        size: element.size.bytes() as u32,
                        count: count as u32,
                    });
                }
                Some(())
            }
            mir::Rvalue::BinaryOp(operator, operands) => {
                let (left, lhs) = self.value(&operands.0, span)?;
                let (right, rhs) = self.value(&operands.1, span)?;
                let (op, kind) = (Self::binary(*operator), Self::kind(lhs.ty));
                let width = lhs.size.bytes();
                match operator {
                    mir::BinOp::AddWithOverflow
                    | mir::BinOp::SubWithOverflow
                    | mir::BinOp::MulWithOverflow => self.emit(Op::Checked {
                        op,
                        size: width as u8,
                        signed: kind == Kind::Signed,
                        dst: dst + layout.fields.offset(0).bytes() as u32,
                        flag: dst + layout.fields.offset(1).bytes() as u32,
                        left,
                        right,
                    }),
                    mir::BinOp::Offset => {
                        let element = self.pointee(lhs.ty, span)?;
                        self.emit(Op::Offset {
                            dst,
                            pointer: left,
                            index: right,
                            stride: element.size.bytes() as u32,
                        });
                    }
                    mir::BinOp::Shl
                    | mir::BinOp::ShlUnchecked
                    | mir::BinOp::Shr
                    | mir::BinOp::ShrUnchecked
                        if rhs.size != lhs.size =>
                    {
                        let amount = self.temp(16, 16);
                        self.emit(Op::Cast {
                            dst: amount,
                            src: right,
                            from: rhs.size.bytes() as u8,
                            source: Kind::Unsigned,
                            to: width as u8,
                            target: Kind::Unsigned,
                        });
                        self.arithmetic(op, kind, width, dst, left, amount);
                    }
                    _ => self.arithmetic(op, kind, width, dst, left, right),
                }
                Some(())
            }
            mir::Rvalue::UnaryOp(operator, operand) => {
                let (src, from) = self.value(operand, span)?;
                let width = from.size.bytes();
                match operator {
                    mir::UnOp::Not if from.ty.is_bool() => {
                        let one = self.owner.scalar(&[1]);
                        self.arithmetic(Binary::Xor, Kind::Unsigned, 1, dst, src, one);
                    }
                    mir::UnOp::Not => self.emit(Op::Not {
                        size: width as u8,
                        dst,
                        src,
                    }),
                    mir::UnOp::Neg if Self::exotic(from) => {
                        self.trap(String::from("arithmetic on `f16` or `f128`"));
                    }
                    mir::UnOp::Neg => self.emit(Op::Neg {
                        size: width as u8,
                        float: Self::kind(from.ty) == Kind::Float,
                        dst,
                        src,
                    }),
                    mir::UnOp::PtrMetadata if width == 16 => self.copy(dst, src + 8, 8),
                    mir::UnOp::PtrMetadata => {}
                }
                Some(())
            }
            mir::Rvalue::Cast(kind, operand, _) => {
                let (src, from) = self.value(operand, span)?;
                match kind {
                    mir::CastKind::IntToInt
                    | mir::CastKind::FloatToInt
                    | mir::CastKind::FloatToFloat
                    | mir::CastKind::IntToFloat => self.convert(dst, src, from, layout),
                    mir::CastKind::PointerCoercion(coercion, _) => match coercion {
                        ty::adjustment::PointerCoercion::ReifyFnPointer(_) => {
                            let ty::FnDef(definition, arguments) = *from.ty.kind() else {
                                return self.unsupported(
                                    span,
                                    String::from("a function value of an unknown kind"),
                                );
                            };
                            let found = arguments.no_bound_vars().and_then(|arguments| {
                                Instance::resolve_for_fn_ptr(
                                    tcx,
                                    self.owner.env,
                                    definition,
                                    arguments,
                                )
                            });
                            let Some(instance) = found else {
                                return self.unsupported(
                                    span,
                                    String::from("a function that cannot be resolved"),
                                );
                            };
                            self.entrance(dst, instance);
                        }
                        ty::adjustment::PointerCoercion::ClosureFnPointer(_) => {
                            let ty::Closure(definition, arguments) = *from.ty.kind() else {
                                return self.unsupported(
                                    span,
                                    String::from("a closure of an unknown kind"),
                                );
                            };
                            let instance = Instance::resolve_closure(
                                tcx,
                                definition,
                                arguments,
                                ty::ClosureKind::FnOnce,
                            );
                            self.entrance(dst, instance);
                        }
                        ty::adjustment::PointerCoercion::Unsize => {
                            self.unsize(dst, src, from.ty, layout.ty, span)?;
                        }
                        _ => self.copy(dst, src, size.min(from.size.bytes())),
                    },
                    _ => self.copy(dst, src, size.min(from.size.bytes())),
                }
                Some(())
            }
            mir::Rvalue::Discriminant(place) => self.discriminant(dst, layout, *place, span),
            mir::Rvalue::Aggregate(kind, operands) => {
                let fields: Vec<&mir::Operand<'tcx>> = operands.iter().collect();
                match **kind {
                    mir::AggregateKind::Array(_) => {
                        let stride = if fields.is_empty() {
                            0
                        } else {
                            layout.field(&self.cx(), 0).size.bytes()
                        };
                        for (index, field) in fields.iter().enumerate() {
                            self.put(dst + (index as u64 * stride) as u32, field, span)?;
                        }
                    }
                    mir::AggregateKind::Tuple | mir::AggregateKind::Closure(..) => {
                        for (index, field) in fields.iter().enumerate() {
                            self.put(
                                dst + layout.fields.offset(index).bytes() as u32,
                                field,
                                span,
                            )?;
                        }
                    }
                    mir::AggregateKind::Coroutine(..) => {
                        for (index, field) in fields.iter().enumerate() {
                            self.put(
                                dst + layout.fields.offset(index).bytes() as u32,
                                field,
                                span,
                            )?;
                        }
                        self.tag(dst, layout, VariantIdx::ZERO);
                    }
                    mir::AggregateKind::Adt(definition, variant, _, _, active) => {
                        let shape = tcx.adt_def(definition);
                        let inner = if shape.is_enum() {
                            layout.for_variant(&self.cx(), variant)
                        } else {
                            layout
                        };
                        for (index, field) in fields.iter().enumerate() {
                            let position = active.map_or(index, |active| active.as_usize());
                            self.put(
                                dst + inner.fields.offset(position).bytes() as u32,
                                field,
                                span,
                            )?;
                        }
                        self.tag(dst, layout, variant);
                    }
                    mir::AggregateKind::RawPtr(..) => {
                        for (index, field) in fields.iter().enumerate() {
                            self.put(dst + 8 * index as u32, field, span)?;
                        }
                    }
                    _ => {
                        return self.unsupported(span, String::from("an `async` closure"));
                    }
                }
                Some(())
            }
            mir::Rvalue::Reborrow(..) => {
                self.unsupported(span, String::from("a reborrow of a generic reference type"))
            }
        }
    }

    fn round(&mut self, dst: u32, prefix: u64, align: u64) {
        if prefix > 0 || align > 1 {
            let more = self.owner.scalar(&(prefix + align - 1).to_le_bytes());
            let mask = self.owner.scalar(&(!(align - 1)).to_le_bytes());
            self.arithmetic(Binary::Add, Kind::Unsigned, 8, dst, dst, more);
            self.arithmetic(Binary::And, Kind::Unsigned, 8, dst, dst, mask);
        }
    }

    fn entrance(&mut self, dst: u32, instance: Instance<'tcx>) {
        let address = Machine::FUNCTIONS + 16 * u64::from(self.owner.function(instance));
        let slot = self.owner.scalar(&address.to_le_bytes());
        self.copy(dst, slot, 8);
    }

    fn tag(&mut self, dst: u32, layout: TyAndLayout<'tcx>, variant: VariantIdx) {
        if let Some((offset, slot, width)) = self.stamp(layout, variant) {
            self.copy(dst + offset as u32, slot, width);
        }
    }

    fn stamp(&mut self, layout: TyAndLayout<'tcx>, variant: VariantIdx) -> Option<(u64, u32, u64)> {
        let tcx = self.owner.tcx;
        let Variants::Multiple {
            tag,
            tag_encoding,
            tag_field,
            ..
        } = &layout.variants
        else {
            return None;
        };
        let offset = layout.fields.offset(tag_field.as_usize()).bytes();
        let width = tag.size(&tcx).bytes() as usize;
        let bits = match tag_encoding {
            TagEncoding::Direct => layout
                .ty
                .discriminant_for_variant(tcx, variant)
                .map(|discriminant| discriminant.val),
            TagEncoding::Niche {
                untagged_variant,
                niche_variants,
                niche_start,
            } => (variant != *untagged_variant).then(|| {
                niche_start
                    .wrapping_add(u128::from(variant.as_u32() - niche_variants.start.as_u32()))
            }),
        };
        let slot = self.owner.scalar(&bits?.to_le_bytes()[..width.min(16)]);
        Some((offset, slot, width as u64))
    }

    fn discriminant(
        &mut self,
        dst: u32,
        target: TyAndLayout<'tcx>,
        place: mir::Place<'tcx>,
        span: Span,
    ) -> Option<()> {
        let tcx = self.owner.tcx;
        let (spot, layout) = self.place(place, span)?;
        let size = target.size.bytes();
        match &layout.variants {
            Variants::Empty => {
                return self.unsupported(span, String::from("a value of a type without values"));
            }
            Variants::Single { index } => {
                let value = layout
                    .ty
                    .discriminant_for_variant(tcx, *index)
                    .map_or(u128::from(index.as_u32()), |discriminant| discriminant.val);
                let slot = self.owner.scalar(&value.to_le_bytes()[..size as usize]);
                self.copy(dst, slot, size);
            }
            Variants::Multiple {
                tag,
                tag_encoding,
                tag_field,
                ..
            } => {
                let offset = layout.fields.offset(tag_field.as_usize()).bytes();
                let width = tag.size(&tcx).bytes();
                let found = self.slot(spot.shift(offset), width);
                match tag_encoding {
                    TagEncoding::Direct => {
                        let signed = matches!(tag.primitive(), Primitive::Int(_, true));
                        if width >= size {
                            self.copy(dst, found, size);
                        } else {
                            let kind = if signed { Kind::Signed } else { Kind::Unsigned };
                            self.emit(Op::Cast {
                                dst,
                                src: found,
                                from: width as u8,
                                source: kind,
                                to: size as u8,
                                target: kind,
                            });
                        }
                    }
                    TagEncoding::Niche {
                        untagged_variant,
                        niche_variants,
                        niche_start,
                    } => {
                        let last = niche_variants.last.as_u32() - niche_variants.start.as_u32();
                        let first = niche_variants.start.as_u32();
                        let untagged = untagged_variant.as_u32();
                        if width > 8 {
                            self.wide_niche(
                                dst,
                                size,
                                found,
                                *niche_start,
                                (first, last),
                                untagged,
                            );
                        } else {
                            self.emit(Op::Niche {
                                dst,
                                size: size as u8,
                                tag: found,
                                width: width as u8,
                                start: *niche_start as u64,
                                last,
                                first,
                                untagged,
                            });
                        }
                    }
                }
            }
        }
        Some(())
    }

    fn wide_niche(
        &mut self,
        dst: u32,
        size: u64,
        tag: u32,
        start: u128,
        (first, last): (u32, u32),
        untagged: u32,
    ) {
        let constant = |scope: &mut Self, value: u128| scope.owner.scalar(&value.to_le_bytes());
        let (start, limit) = (constant(self, start), constant(self, u128::from(last)));
        let (relative, inside) = (self.temp(16, 16), self.temp(1, 1));
        self.arithmetic(Binary::Sub, Kind::Unsigned, 16, relative, tag, start);
        self.arithmetic(Binary::Le, Kind::Unsigned, 16, inside, relative, limit);
        let (tagged, plain, done) = (self.label(), self.label(), self.label());
        self.emit(Op::Branch {
            src: inside,
            size: 1,
            value: 0,
            then: plain,
            otherwise: tagged,
        });
        self.bind(tagged);
        let first = constant(self, u128::from(first));
        self.arithmetic(Binary::Add, Kind::Unsigned, 16, relative, relative, first);
        self.copy(dst, relative, size);
        self.emit(Op::Jump { target: done });
        self.bind(plain);
        let untagged = constant(self, u128::from(untagged));
        self.copy(dst, untagged, size);
        self.bind(done);
    }

    fn unsize(
        &mut self,
        dst: u32,
        src: u32,
        source: Ty<'tcx>,
        target: Ty<'tcx>,
        span: Span,
    ) -> Option<()> {
        let tcx = self.owner.tcx;
        match (source.builtin_deref(true), target.builtin_deref(true)) {
            (Some(from), Some(to)) if !source.is_adt() || source.is_box() => {
                let (from, to) = tcx.struct_lockstep_tails_for_codegen(from, to, self.owner.env);
                self.copy(dst, src, 8);
                match (from.kind(), to.kind()) {
                    (ty::Array(_, length), ty::Slice(_)) => {
                        let Some(length) = length.try_to_target_usize(tcx) else {
                            return self
                                .unsupported(span, String::from("an array of unknown length"));
                        };
                        let slot = self.owner.scalar(&length.to_le_bytes());
                        self.copy(dst + 8, slot, 8);
                    }
                    (ty::Dynamic(..), ty::Dynamic(..)) => self.copy(dst + 8, src + 8, 8),
                    (_, ty::Dynamic(predicates, _)) => {
                        let principal = predicates.principal().map(|principal| {
                            tcx.normalize_erasing_late_bound_regions(self.owner.env, principal)
                        });
                        let table = tcx.vtable_allocation((from, principal));
                        let address = self.owner.allocation(table);
                        let slot = self.owner.scalar(&address.to_le_bytes());
                        self.copy(dst + 8, slot, 8);
                    }
                    _ => {
                        return self.unsupported(
                            span,
                            format!("the conversion from `{source}` to `{target}`"),
                        );
                    }
                }
                Some(())
            }
            _ => {
                let (from, to) = (self.layout(source, span)?, self.layout(target, span)?);
                if !source.is_adt() || from.fields.count() != to.fields.count() {
                    return self.unsupported(
                        span,
                        format!("the conversion from `{source}` to `{target}`"),
                    );
                }
                for field in 0..from.fields.count() {
                    let (inner, outer) =
                        (from.field(&self.cx(), field), to.field(&self.cx(), field));
                    let (read, write) = (
                        src + from.fields.offset(field).bytes() as u32,
                        dst + to.fields.offset(field).bytes() as u32,
                    );
                    if inner.ty == outer.ty {
                        self.copy(write, read, inner.size.bytes());
                    } else {
                        self.unsize(write, read, inner.ty, outer.ty, span)?;
                    }
                }
                Some(())
            }
        }
    }

    fn caller(&mut self, info: mir::SourceInfo) -> u32 {
        let tcx = self.owner.tcx;
        let mut info = info;
        loop {
            let scope = &self.body.source_scopes[info.scope];
            if let Some((callee, site)) = scope.inlined {
                if !callee.def.requires_caller_location(tcx) {
                    return self.position(info.span);
                }
                info.span = site;
            }
            match scope.inlined_parent_scope {
                Some(parent) => info.scope = parent,
                None => break,
            }
        }
        match self.location {
            Some(slot) => slot,
            None => self.position(info.span),
        }
    }

    fn position(&mut self, span: Span) -> u32 {
        match self.owner.tcx.span_as_caller_location(span) {
            mir::ConstValue::Scalar(Scalar::Ptr(pointer, _)) => {
                let (provenance, offset) = pointer.prov_and_relative_offset();
                let base = self.owner.allocation(provenance.alloc_id());
                self.owner
                    .scalar(&base.wrapping_add(offset.bytes()).to_le_bytes())
            }
            _ => self.owner.scalar(&0u64.to_le_bytes()),
        }
    }

    fn terminator(&mut self, terminator: &mir::Terminator<'tcx>) -> Option<()> {
        self.landing = match terminator.unwind() {
            Some(mir::UnwindAction::Cleanup(block)) => Some(block.as_u32()),
            Some(mir::UnwindAction::Terminate(_)) => {
                let fatal = self.fatal.unwrap_or_else(|| self.label());
                self.fatal = Some(fatal);
                Some(fatal)
            }
            _ => None,
        };
        let done = self.ending(terminator);
        self.landing = None;
        done
    }

    fn ending(&mut self, terminator: &mir::Terminator<'tcx>) -> Option<()> {
        let info = terminator.source_info;
        let span = info.span;
        let tcx = self.owner.tcx;
        match &terminator.kind {
            mir::TerminatorKind::UnwindResume => self.signal(Host::Resume),
            mir::TerminatorKind::UnwindTerminate(_) => self.signal(Host::Abort),
            mir::TerminatorKind::Goto { target, .. } => self.emit(Op::Jump {
                target: target.as_u32(),
            }),
            mir::TerminatorKind::Return => self.emit(Op::Return),
            mir::TerminatorKind::Unreachable => {
                self.trap(String::from("code that the compiler proved unreachable"));
            }
            mir::TerminatorKind::SwitchInt { discr, targets } => {
                let (src, layout) = self.value(discr, span)?;
                let size = layout.size.bytes() as u8;
                let cases: Vec<(u128, u32)> = targets
                    .iter()
                    .map(|(value, block)| (value, block.as_u32()))
                    .collect();
                let otherwise = targets.otherwise().as_u32();
                match cases.as_slice() {
                    [(value, then)] if size <= 8 => self.emit(Op::Branch {
                        src,
                        size,
                        value: *value as u64,
                        then: *then,
                        otherwise,
                    }),
                    _ => {
                        self.tables.push(Table { cases, otherwise });
                        self.emit(Op::Switch {
                            src,
                            size,
                            table: self.tables.len() as u32 - 1,
                        });
                    }
                }
            }
            mir::TerminatorKind::Drop { place, target, .. } => {
                let ty = self.mono(place.ty(self.body, tcx).ty);
                let glue = Instance::resolve_drop_glue(tcx, ty);
                let target = target.as_u32();
                if matches!(
                    glue.def,
                    ty::InstanceKind::Shim(ty::ShimKind::DropGlue(_, None))
                ) {
                    self.emit(Op::Jump { target });
                    return Some(());
                }
                let (spot, layout) = self.place(*place, span)?;
                let reference = self.temp(16, 8);
                self.refer(reference, spot, layout.is_unsized(), span)?;
                let arguments = self.list(vec![reference]);
                let scratch = self.temp(0, 1);
                if matches!(ty.kind(), ty::Dynamic(..)) {
                    let pointer = self.temp(8, 8);
                    self.emit(Op::Load {
                        dst: pointer,
                        pointer: reference + 8,
                        offset: 0,
                        size: 8,
                    });
                    let call = self.label();
                    self.emit(Op::Branch {
                        src: pointer,
                        size: 8,
                        value: 0,
                        then: target,
                        otherwise: call,
                    });
                    self.bind(call);
                    self.emit(Op::CallPointer {
                        pointer,
                        arguments,
                        dst: scratch,
                        next: target,
                    });
                } else {
                    let function = self.owner.function(glue);
                    self.emit(Op::Call {
                        function,
                        arguments,
                        dst: scratch,
                        next: target,
                    });
                }
            }
            mir::TerminatorKind::Call {
                func,
                args,
                destination,
                target,
                ..
            } => return self.call(func, args, *destination, *target, info),
            mir::TerminatorKind::Assert {
                cond,
                expected,
                msg,
                target,
                ..
            } => {
                let (condition, _) = self.value(cond, span)?;
                let failed = self.label();
                self.emit(Op::Branch {
                    src: condition,
                    size: 1,
                    value: u64::from(*expected),
                    then: target.as_u32(),
                    otherwise: failed,
                });
                self.bind(failed);
                let (item, operands) = match &**msg {
                    mir::AssertKind::BoundsCheck { len, index } => {
                        (LangItem::PanicBoundsCheck, vec![index, len])
                    }
                    mir::AssertKind::MisalignedPointerDereference { required, found } => (
                        LangItem::PanicMisalignedPointerDereference,
                        vec![required, found],
                    ),
                    mir::AssertKind::InvalidEnumConstruction(source) => {
                        (LangItem::PanicInvalidEnumConstruction, vec![source])
                    }
                    other => (other.panic_function(), Vec::new()),
                };
                let handler = Instance::mono(tcx, tcx.require_lang_item(item, span));
                let mut values = Vec::new();
                for operand in operands {
                    values.push(self.value(operand, span)?);
                }
                let (scratch, never) = (self.temp(0, 1), self.label());
                self.direct(handler, values, false, scratch, never, info);
            }
            mir::TerminatorKind::InlineAsm { .. } => {
                return self.unsupported(span, String::from("inline assembly"));
            }
            mir::TerminatorKind::TailCall { .. } => {
                return self.unsupported(span, String::from("an explicit tail call"));
            }
            _ => {
                return self.unsupported(span, String::from("a coroutine that was not lowered"));
            }
        }
        Some(())
    }

    fn call(
        &mut self,
        function: &mir::Operand<'tcx>,
        arguments: &[Spanned<mir::Operand<'tcx>>],
        destination: mir::Place<'tcx>,
        target: Option<mir::BasicBlock>,
        info: mir::SourceInfo,
    ) -> Option<()> {
        let span = info.span;
        let tcx = self.owner.tcx;
        let callee = self.mono(function.ty(self.body, tcx));
        let (spot, layout) = self.place(destination, span)?;
        let size = layout.size.bytes();
        let after = match target {
            Some(block) => block.as_u32(),
            None => self.label(),
        };
        let (dst, next) = match spot {
            Spot::Slot(slot) => (slot, after),
            Spot::Behind { .. } => (self.temp(size, 16), self.label()),
        };
        let mut values = Vec::new();
        for argument in arguments {
            values.push(self.value(&argument.node, span)?);
        }
        match *callee.kind() {
            ty::FnDef(definition, generics) => {
                let Some(generics) = generics.no_bound_vars() else {
                    return self
                        .unsupported(span, String::from("a call with unresolved lifetimes"));
                };
                let instance =
                    Instance::expect_resolve(tcx, self.owner.env, definition, generics, span);
                let untupled = callee.fn_sig(tcx).abi() == ExternAbi::RustCall;
                self.invoke(
                    instance,
                    Outgoing {
                        values,
                        untupled,
                        dst,
                        layout,
                        next,
                        info,
                    },
                )?;
            }
            ty::FnPtr(..) => {
                let (pointer, _) = self.value(function, span)?;
                let slots = values.iter().map(|(slot, _)| *slot).collect();
                let arguments = self.list(slots);
                self.emit(Op::CallPointer {
                    pointer,
                    arguments,
                    dst,
                    next,
                });
            }
            _ => {
                return self.unsupported(span, format!("a call of a value of type `{callee}`"));
            }
        }
        if let Spot::Behind {
            pointer, offset, ..
        } = spot
        {
            self.bind(next);
            if size > 0 {
                self.emit(Op::Store {
                    pointer,
                    offset: offset as i32,
                    src: dst,
                    size: size as u32,
                });
            }
            self.emit(Op::Jump { target: after });
        }
        Some(())
    }

    fn flatten(values: &[(u32, TyAndLayout<'tcx>)], untupled: bool) -> Vec<u32> {
        let mut slots: Vec<u32> = values.iter().map(|(slot, _)| *slot).collect();
        if let (true, Some((tuple, layout))) = (untupled, values.last()) {
            slots.pop();
            for field in 0..layout.fields.count() {
                slots.push(tuple + layout.fields.offset(field).bytes() as u32);
            }
        }
        slots
    }

    fn direct(
        &mut self,
        instance: Instance<'tcx>,
        values: Vec<(u32, TyAndLayout<'tcx>)>,
        untupled: bool,
        dst: u32,
        next: u32,
        info: mir::SourceInfo,
    ) {
        let mut slots = Self::flatten(&values, untupled);
        if instance.def.requires_caller_location(self.owner.tcx) {
            slots.push(self.caller(info));
        }
        let function = self.owner.function(instance);
        let arguments = self.list(slots);
        self.emit(Op::Call {
            function,
            arguments,
            dst,
            next,
        });
    }

    fn invoke(&mut self, instance: Instance<'tcx>, call: Outgoing<'tcx>) -> Option<()> {
        let tcx = self.owner.tcx;
        match instance.def {
            ty::InstanceKind::Intrinsic(definition) => {
                let name = tcx.item_name(definition);
                let handled = self.intrinsic(name.as_str(), instance, &call)?;
                let Outgoing {
                    values,
                    untupled,
                    dst,
                    next,
                    info,
                    ..
                } = call;
                match handled {
                    Handled::Inline => self.emit(Op::Jump { target: next }),
                    Handled::Called => {}
                    Handled::Missing => {
                        let fallback = tcx
                            .intrinsic(definition)
                            .is_some_and(|intrinsic| !intrinsic.must_be_overridden);
                        if !fallback {
                            return self.unsupported(info.span, format!("the intrinsic `{name}`"));
                        }
                        let body = Instance::new_raw(definition, instance.args);
                        self.direct(body, values, untupled, dst, next, info);
                    }
                }
            }
            ty::InstanceKind::Virtual(_, index) => {
                let Outgoing {
                    values,
                    untupled,
                    dst,
                    next,
                    info,
                    ..
                } = call;
                let Some((receiver, _)) = values.first().copied() else {
                    return self
                        .unsupported(info.span, String::from("a method call without a receiver"));
                };
                let pointer = self.temp(8, 8);
                self.emit(Op::Load {
                    dst: pointer,
                    pointer: receiver + 8,
                    offset: 8 * index as i32,
                    size: 8,
                });
                let arguments = self.list(Self::flatten(&values, untupled));
                self.emit(Op::CallPointer {
                    pointer,
                    arguments,
                    dst,
                    next,
                });
            }
            _ => self.direct(
                instance,
                call.values,
                call.untupled,
                call.dst,
                call.next,
                call.info,
            ),
        }
        Some(())
    }

    fn intrinsic(
        &mut self,
        name: &str,
        instance: Instance<'tcx>,
        call: &Outgoing<'tcx>,
    ) -> Option<Handled> {
        let (values, dst, layout, next, info) =
            (&call.values, call.dst, call.layout, call.next, call.info);
        let span = info.span;
        let tcx = self.owner.tcx;
        let size = layout.size.bytes();
        let slot = |index: usize| {
            values
                .get(index)
                .map_or(Machine::ABSOLUTE, |(slot, _)| *slot)
        };
        let width = |index: usize| {
            values
                .get(index)
                .map_or(0, |(_, layout)| layout.size.bytes())
        };
        let kind = values
            .first()
            .map_or(Kind::Unsigned, |(_, layout)| Self::kind(layout.ty));
        let subject = match instance.args.types().next() {
            Some(ty) => self.layout(ty, span).map(|layout| layout.size.bytes()),
            None => Some(0),
        };
        let host = |scope: &mut Self, function: Host, size: u64, slots: Vec<u32>| {
            let arguments = scope.list(slots);
            scope.emit(Op::Host {
                function,
                size: size as u32,
                arguments,
                dst,
            });
        };
        if let Some((function, size)) = Host::math(name) {
            let size = match width(0) {
                0 => u64::from(size),
                given => given,
            };
            if matches!(size, 4 | 8) {
                host(self, function, size, vec![slot(0), slot(1), slot(2)]);
                return Some(Handled::Inline);
            }
        }
        match name {
            "caller_location" => {
                let location = self.caller(info);
                self.copy(dst, location, 8);
            }
            "assume"
            | "cold_path"
            | "forget"
            | "assert_inhabited"
            | "assert_zero_valid"
            | "assert_mem_uninitialized_valid"
            | "atomic_fence"
            | "atomic_singlethreadfence"
            | "breakpoint" => {}
            "likely" | "unlikely" | "black_box" | "transmute" | "transmute_unchecked" => {
                self.copy(dst, slot(0), size);
            }
            "abort" => host(self, Host::Abort, 0, Vec::new()),
            "unreachable" => self.trap(String::from("code marked as unreachable")),
            "size_of" | "align_of" | "min_align_of" | "needs_drop" => {
                let ty = instance.args.type_at(0);
                let subject = self.layout(ty, span)?;
                let value = match name {
                    "size_of" => subject.size.bytes(),
                    "needs_drop" => u64::from(ty.needs_drop(tcx, self.owner.env)),
                    _ => subject.align.bytes(),
                };
                let constant = self.owner.scalar(&value.to_le_bytes()[..size as usize]);
                self.copy(dst, constant, size);
            }
            "size_of_val" | "align_of_val" | "min_align_of_val" => {
                let ty = instance.args.type_at(0);
                let whole = self.layout(ty, span)?;
                let (prefix, align) = (whole.size.bytes(), whole.align.bytes());
                let tail = tcx.struct_tail_for_codegen(ty, self.owner.env);
                let fixed = |scope: &mut Self, value: u64| {
                    let constant = scope.owner.scalar(&value.to_le_bytes());
                    scope.copy(dst, constant, 8);
                };
                let stride = match *tail.kind() {
                    ty::Slice(element) => Some(self.layout(element, span)?.size.bytes()),
                    ty::Str => Some(1),
                    _ => None,
                };
                match (name, stride, tail.kind()) {
                    ("size_of_val", _, _) if whole.is_sized() => fixed(self, prefix),
                    ("size_of_val", Some(stride), _) => {
                        let by = self.owner.scalar(&stride.to_le_bytes());
                        self.arithmetic(Binary::Mul, Kind::Unsigned, 8, dst, slot(0) + 8, by);
                        self.round(dst, prefix, align);
                    }
                    ("size_of_val", None, ty::Dynamic(..)) => {
                        self.emit(Op::Load {
                            dst,
                            pointer: slot(0) + 8,
                            offset: 8,
                            size: 8,
                        });
                        self.round(dst, prefix, align);
                    }
                    (_, None, ty::Dynamic(..)) if align <= 1 => self.emit(Op::Load {
                        dst,
                        pointer: slot(0) + 8,
                        offset: 16,
                        size: 8,
                    }),
                    ("size_of_val", _, _) => {
                        return self.unsupported(span, format!("the size of a value of `{ty}`"));
                    }
                    _ => fixed(self, align),
                }
            }
            "arith_offset" | "offset" => self.emit(Op::Offset {
                dst,
                pointer: slot(0),
                index: slot(1),
                stride: subject? as u32,
            }),
            "ptr_offset_from" | "ptr_offset_from_unsigned" => {
                let stride = subject?.max(1);
                self.arithmetic(Binary::Sub, Kind::Unsigned, 8, dst, slot(0), slot(1));
                let by = self.owner.scalar(&stride.to_le_bytes());
                self.arithmetic(Binary::Div, Kind::Signed, 8, dst, dst, by);
            }
            "write_bytes" | "volatile_set_memory" => {
                host(self, Host::Fill, subject?, vec![slot(0), slot(1), slot(2)]);
            }
            "copy" | "copy_nonoverlapping" | "volatile_copy_memory" => {
                host(self, Host::Move, subject?, vec![slot(0), slot(1), slot(2)]);
            }
            "compare_bytes" => host(self, Host::Compare, 0, vec![slot(0), slot(1), slot(2)]),
            "raw_eq" => {
                let length = self.owner.scalar(&subject?.to_le_bytes());
                let order = self.temp(8, 8);
                let arguments = self.list(vec![slot(0), slot(1), length]);
                self.emit(Op::Host {
                    function: Host::Compare,
                    size: 0,
                    arguments,
                    dst: order,
                });
                let zero = self.owner.scalar(&0u32.to_le_bytes());
                self.arithmetic(Binary::Eq, Kind::Unsigned, 4, dst, order, zero);
            }
            "volatile_load" | "unaligned_volatile_load" | "read_via_copy" | "atomic_load" => {
                if size > 0 {
                    self.emit(Op::Load {
                        dst,
                        pointer: slot(0),
                        offset: 0,
                        size: size as u32,
                    });
                }
            }
            "volatile_store" | "unaligned_volatile_store" | "write_via_move" | "atomic_store" => {
                if width(1) > 0 {
                    self.emit(Op::Store {
                        pointer: slot(0),
                        offset: 0,
                        src: slot(1),
                        size: width(1) as u32,
                    });
                }
            }
            "atomic_xchg" => {
                let old = self.temp(size, 16);
                self.emit(Op::Load {
                    dst: old,
                    pointer: slot(0),
                    offset: 0,
                    size: size as u32,
                });
                self.emit(Op::Store {
                    pointer: slot(0),
                    offset: 0,
                    src: slot(1),
                    size: size as u32,
                });
                self.copy(dst, old, size);
            }
            "atomic_cxchg" | "atomic_cxchgweak" => {
                let length = width(1);
                let old = self.temp(length, 16);
                self.emit(Op::Load {
                    dst: old,
                    pointer: slot(0),
                    offset: 0,
                    size: length as u32,
                });
                let flag = dst + layout.fields.offset(1).bytes() as u32;
                self.arithmetic(Binary::Eq, Kind::Unsigned, length, flag, old, slot(1));
                let (store, done) = (self.label(), self.label());
                self.emit(Op::Branch {
                    src: flag,
                    size: 1,
                    value: 0,
                    then: done,
                    otherwise: store,
                });
                self.bind(store);
                self.emit(Op::Store {
                    pointer: slot(0),
                    offset: 0,
                    src: slot(2),
                    size: length as u32,
                });
                self.emit(Op::Jump { target: done });
                self.bind(done);
                self.copy(dst + layout.fields.offset(0).bytes() as u32, old, length);
            }
            "atomic_xadd" | "atomic_xsub" | "atomic_and" | "atomic_or" | "atomic_xor" => {
                let op = match name {
                    "atomic_xadd" => Binary::Add,
                    "atomic_xsub" => Binary::Sub,
                    "atomic_and" => Binary::And,
                    "atomic_or" => Binary::Or,
                    _ => Binary::Xor,
                };
                let (old, new) = (self.temp(size, 16), self.temp(size, 16));
                self.emit(Op::Load {
                    dst: old,
                    pointer: slot(0),
                    offset: 0,
                    size: size as u32,
                });
                self.arithmetic(op, Kind::Unsigned, size, new, old, slot(1));
                self.emit(Op::Store {
                    pointer: slot(0),
                    offset: 0,
                    src: new,
                    size: size as u32,
                });
                self.copy(dst, old, size);
            }
            "ctpop" => host(self, Host::CountOnes, width(0), vec![slot(0)]),
            "ctlz" | "ctlz_nonzero" => host(self, Host::LeadingZeros, width(0), vec![slot(0)]),
            "cttz" | "cttz_nonzero" => host(self, Host::TrailingZeros, width(0), vec![slot(0)]),
            "bswap" => host(self, Host::SwapBytes, width(0), vec![slot(0)]),
            "bitreverse" => host(self, Host::ReverseBits, width(0), vec![slot(0)]),
            "rotate_left" => host(self, Host::RotateLeft, width(0), vec![slot(0), slot(1)]),
            "rotate_right" => host(self, Host::RotateRight, width(0), vec![slot(0), slot(1)]),
            "exact_div" | "unchecked_div" => {
                self.arithmetic(Binary::Div, kind, width(0), dst, slot(0), slot(1));
            }
            "unchecked_rem" => self.arithmetic(Binary::Rem, kind, width(0), dst, slot(0), slot(1)),
            "wrapping_add" | "unchecked_add" => {
                self.arithmetic(Binary::Add, kind, width(0), dst, slot(0), slot(1));
            }
            "wrapping_sub" | "unchecked_sub" => {
                self.arithmetic(Binary::Sub, kind, width(0), dst, slot(0), slot(1));
            }
            "wrapping_mul" | "unchecked_mul" => {
                self.arithmetic(Binary::Mul, kind, width(0), dst, slot(0), slot(1));
            }
            "saturating_add" | "saturating_sub" => self.emit(Op::Saturate {
                op: if name == "saturating_add" {
                    Binary::Add
                } else {
                    Binary::Sub
                },
                size: width(0) as u8,
                signed: kind == Kind::Signed,
                dst,
                left: slot(0),
                right: slot(1),
            }),
            "disjoint_bitor" => self.arithmetic(Binary::Or, kind, width(0), dst, slot(0), slot(1)),
            "unchecked_shl" | "unchecked_shr" => {
                let amount = self.temp(16, 16);
                self.emit(Op::Cast {
                    dst: amount,
                    src: slot(1),
                    from: width(1) as u8,
                    source: Kind::Unsigned,
                    to: width(0) as u8,
                    target: Kind::Unsigned,
                });
                let op = if name == "unchecked_shl" {
                    Binary::Shl
                } else {
                    Binary::Shr
                };
                self.arithmetic(op, kind, width(0), dst, slot(0), amount);
            }
            "float_to_int_unchecked" => {
                if let Some((src, from)) = values.first().copied() {
                    self.convert(dst, src, from, layout);
                }
            }
            "vtable_size" | "vtable_align" => self.emit(Op::Load {
                dst,
                pointer: slot(0),
                offset: if name == "vtable_size" { 8 } else { 16 },
                size: 8,
            }),
            "ptr_mask" => self.arithmetic(Binary::And, Kind::Unsigned, 8, dst, slot(0), slot(1)),
            "type_id_eq" => self.arithmetic(Binary::Eq, Kind::Unsigned, 16, dst, slot(0), slot(1)),
            "catch_unwind" => {
                let arguments = self.list(vec![slot(1)]);
                let (scratch, payload) = (self.temp(0, 1), self.temp(8, 8));
                let (landed, caught, handled, done) =
                    (self.label(), self.label(), self.label(), self.label());
                let outer = self.landing.replace(caught);
                self.emit(Op::CallPointer {
                    pointer: slot(0),
                    arguments,
                    dst: scratch,
                    next: landed,
                });
                self.landing = outer;
                self.bind(landed);
                let zero = self.owner.scalar(&0u32.to_le_bytes());
                self.copy(dst, zero, 4);
                self.code.push(Op::Jump { target: done });
                self.bind(caught);
                let nothing = self.list(Vec::new());
                self.code.push(Op::Host {
                    function: Host::Caught,
                    size: 8,
                    arguments: nothing,
                    dst: payload,
                });
                let arguments = self.list(vec![slot(1), payload]);
                self.emit(Op::CallPointer {
                    pointer: slot(2),
                    arguments,
                    dst: scratch,
                    next: handled,
                });
                self.bind(handled);
                let one = self.owner.scalar(&1u32.to_le_bytes());
                self.copy(dst, one, 4);
                self.bind(done);
            }
            "const_eval_select" => {
                let chosen = instance.args.types().nth(2);
                let found = chosen.and_then(|chosen| match *chosen.kind() {
                    ty::FnDef(definition, generics) => generics.no_bound_vars().map(|generics| {
                        Instance::expect_resolve(tcx, self.owner.env, definition, generics, span)
                    }),
                    _ => None,
                });
                let (Some(runtime), Some(tuple)) = (found, values.first().copied()) else {
                    return self.unsupported(
                        span,
                        String::from("`const_eval_select` with a function value"),
                    );
                };
                self.invoke(
                    runtime,
                    Outgoing {
                        values: vec![tuple],
                        untupled: true,
                        dst,
                        layout,
                        next,
                        info,
                    },
                )?;
                return Some(Handled::Called);
            }
            _ => return Some(Handled::Missing),
        }
        Some(Handled::Inline)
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

#[derive(PartialEq)]
struct Seen {
    path: String,
    mark: Option<u64>,
}

wire!(struct Seen { path, mark });

#[derive(Clone, Default)]
struct Sources(Arc<Mutex<Vec<Seen>>>);

impl Sources {
    fn mark(bytes: &[u8]) -> u64 {
        let mut hasher = DefaultHasher::new();
        hasher.write(bytes);
        hasher.finish()
    }

    fn note(&self, path: &Path, content: Option<&[u8]>) {
        let entry = Seen {
            path: path.display().to_string(),
            mark: content.map(Self::mark),
        };
        let mut seen = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if !seen.contains(&entry) {
            seen.push(entry);
        }
    }

    fn take(&self) -> Vec<Seen> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn unchanged(seen: &[Seen]) -> bool {
        seen.iter().all(|entry| {
            let found = fs::read(&entry.path).ok();
            found.as_deref().map(Self::mark) == entry.mark
        })
    }
}

struct Snapshot {
    path: PathBuf,
    source: String,
    root: PathBuf,
    sources: Sources,
}

impl Snapshot {
    fn real(&self, path: &Path) -> PathBuf {
        self.root.join(path)
    }
}

impl FileLoader for Snapshot {
    fn file_exists(&self, path: &Path) -> bool {
        if path == self.path {
            return true;
        }
        let real = self.real(path);
        let exists = real.is_file();
        if !exists {
            self.sources.note(&real, None);
        }
        exists
    }

    fn read_file(&self, path: &Path) -> io::Result<String> {
        if path == self.path {
            return Ok(self.source.clone());
        }
        let real = self.real(path);
        let found = fs::read(&real);
        self.sources.note(&real, found.as_deref().ok());
        String::from_utf8(found?).map_err(io::Error::other)
    }

    fn read_binary_file(&self, path: &Path) -> io::Result<Arc<[u8]>> {
        let real = self.real(path);
        let found = fs::read(&real);
        self.sources.note(&real, found.as_deref().ok());
        Ok(Arc::from(found?))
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
    root: String,
}

wire!(struct Job { path, source, root });

struct Verdict {
    outcome: Outcome,
    retire: bool,
    sources: Vec<Seen>,
}

wire!(struct Verdict { outcome, retire, sources });

impl<T: Wire> Wire for Option<T> {
    fn put(&self, packet: &mut Packet) {
        self.is_some().put(packet);
        if let Some(value) = self {
            value.put(packet);
        }
    }

    fn take(reader: &mut Reader<'_>) -> Option<Option<T>> {
        if bool::take(reader)? {
            T::take(reader).map(Some)
        } else {
            Some(None)
        }
    }
}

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
    root: String,
    sources: Sources,
    diagnostics: Diagnostics,
    lowered: Option<Result<Program, Vec<Finding>>>,
    stock: Stock,
}

impl Frontend {
    const SCOPE: &'static str = concat!(
        "Version ",
        env!("CARGO_PKG_VERSION"),
        " interprets one source file per page. The entry point is `pub fn run`, whose parameters \
        (integers, `bool`, `&str`) are taken from the address by name. A page returns an integer \
        (sent as plain text) or text (sent as HTML)."
    );

    fn work(library: &str) -> ExitCode {
        let mut shelf: HashMap<String, (u64, Stock)> = HashMap::new();
        let mut turn = 0u64;
        let seed = Stock::seeded(library);
        loop {
            let Ok(job) = Packet::receive::<Job>(io::stdin().lock()) else {
                return ExitCode::SUCCESS;
            };
            turn += 1;
            let mut stock = match shelf.remove(&job.path) {
                Some((_, stock)) => stock,
                None => seed.clone(),
            };
            let verdict = Self::prepare(&job, library, &mut stock);
            shelf.insert(job.path.clone(), (turn, stock));
            let oldest = shelf
                .iter()
                .min_by_key(|(_, (used, _))| *used)
                .map(|(path, _)| path.clone());
            if let Some(path) = oldest.filter(|_| shelf.len() > Stock::PAGES) {
                shelf.remove(&path);
            }
            if Packet::of(&verdict).send(io::stdout().lock()).is_err() || verdict.retire {
                return ExitCode::SUCCESS;
            }
        }
    }

    fn prepare(job: &Job, library: &str, stock: &mut Stock) -> Verdict {
        let path = job.path.as_str();
        let mut frontend = Frontend {
            path: job.path.clone(),
            source: job.source.clone(),
            root: job.root.clone(),
            sources: Sources::default(),
            diagnostics: Diagnostics::default(),
            lowered: None,
            stock: std::mem::take(stock),
        };
        let arguments = [
            "rusterpret",
            "--crate-name=rusterpret_source",
            "--crate-type=lib",
            "--edition=2024",
            "-Coverflow-checks=on",
            "-Cdebug-assertions=on",
            "-Zmir-opt-level=1",
            "-Zinline-mir=no",
            "--sysroot",
            library,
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
        *stock = std::mem::take(&mut frontend.stock);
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
        Verdict {
            outcome,
            retire,
            sources: frontend.sources.take(),
        }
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
            root: PathBuf::from(&self.root),
            sources: self.sources.clone(),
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
        if self.path != Stock::NAME || !self.root.is_empty() {
            Gate::pass(&self.path);
        }
        self.lowered = Some(Lowering::program(tcx, &mut self.stock));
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

    fn start(library: &Path) -> io::Result<Worker> {
        let mut child = Command::new(std::env::current_exe()?)
            .arg(Self::FLAG)
            .arg(library)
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

    fn analyse(&mut self, job: &Job, patience: Duration) -> io::Result<Verdict> {
        let (child, input, output) = (&mut self.child, &mut self.input, &mut self.output);
        thread::scope(|scope| {
            let (done, finished) = mpsc::channel();
            let exchange = thread::Builder::new().spawn_scoped(scope, move || {
                let answer = Packet::of(job)
                    .send(input)
                    .and_then(|()| Packet::read(output));
                let _ = done.send(());
                answer
            })?;
            let late = matches!(
                finished.recv_timeout(patience),
                Err(RecvTimeoutError::Timeout)
            );
            if late {
                let _ = child.kill();
            }
            let answer = exchange.join().unwrap_or_else(|_| {
                Err(io::Error::other(
                    "the exchange with the analysis process failed",
                ))
            });
            if late {
                Err(io::Error::from(io::ErrorKind::TimedOut))
            } else {
                answer
            }
        })?
        .open()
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

struct Workers {
    library: PathBuf,
    patience: Duration,
    pool: Mutex<Pool>,
    freed: Condvar,
}

impl Workers {
    const LIMIT: usize = 4;
    const PATIENCE: u64 = 30;
    const LONGEST: u64 = 3600;
    const SETTING: &'static str = "--analysis-limit";

    fn warm(&self) {
        if let Ok(Some(worker)) = self.take(Instant::now() + self.patience) {
            self.give(worker);
        }
    }

    fn take(&self, deadline: Instant) -> io::Result<Option<Worker>> {
        let mut pool = self.pool.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            while let Some(mut worker) = pool.idle.pop() {
                if worker.alive() {
                    return Ok(Some(worker));
                }
                worker.end();
                pool.alive -= 1;
            }
            if pool.alive < Self::LIMIT {
                pool.alive += 1;
                drop(pool);
                return Worker::start(&self.library)
                    .map(Some)
                    .inspect_err(|_| self.lose());
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(None);
            }
            pool = self
                .freed
                .wait_timeout(pool, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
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

    fn analyse(&self, job: &Job) -> (Outcome, Vec<Seen>) {
        let failed = |report: String| (Outcome::Rejected(Trouble::Compiler, report), Vec::new());
        let deadline = Instant::now() + self.patience;
        let mut worker = match self.take(deadline) {
            Ok(Some(worker)) => worker,
            Ok(None) => {
                return failed(format!(
                    "rusterpret: no analysis process became free within the limit of {} s, so {} was not analysed. The limit is set with {} <seconds>.",
                    self.patience.as_secs(),
                    job.path,
                    Self::SETTING
                ));
            }
            Err(error) => {
                return failed(format!(
                    "rusterpret: the analysis process cannot be started: {error}"
                ));
            }
        };
        match worker.analyse(job, deadline.saturating_duration_since(Instant::now())) {
            Ok(verdict) if verdict.retire => {
                worker.end();
                self.lose();
                (verdict.outcome, verdict.sources)
            }
            Ok(verdict) => {
                self.give(worker);
                (verdict.outcome, verdict.sources)
            }
            Err(error) => {
                let end = worker.end();
                self.lose();
                failed(if error.kind() == io::ErrorKind::TimedOut {
                    format!(
                        "rusterpret: the analysis of {} took longer than the limit of {} s and was stopped. A new analysis process serves the next request. The limit is set with {} <seconds>.",
                        job.path,
                        self.patience.as_secs(),
                        Self::SETTING
                    )
                } else {
                    format!(
                        "rusterpret: the analysis process ended while analysing {} ({end}). A new analysis process serves the next request.",
                        job.path
                    )
                })
            }
        }
    }
}

struct Prepared {
    version: u64,
    source: String,
    sources: Vec<Seen>,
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
    fn settle(&self, outcome: Outcome, sources: Vec<Seen>) -> Arc<Prepared> {
        let prepared = Arc::new(Prepared {
            version: self.pending.version,
            source: self.pending.source.clone(),
            sources,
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
            self.settle(
                Outcome::Rejected(
                    Trouble::Compiler,
                    String::from("rusterpret: the preparation was interrupted."),
                ),
                Vec::new(),
            );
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
        let (pending, fresh) =
            {
                let mut slot = slot.lock().unwrap_or_else(PoisonError::into_inner);
                let source = fs::read_to_string(&page.file)?;
                if let Some(current) = slot.current.as_ref().filter(|current| {
                    current.source == source && Sources::unchanged(&current.sources)
                }) {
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
        let (outcome, sources) = self.workers.analyse(&Job {
            path: page.name.clone(),
            source: pending.source.clone(),
            root: page.root.display().to_string(),
        });
        let state = match &outcome {
            Outcome::Ready(program) => format!(
                "ready, {} library functions kept, {} translated",
                program.kept, program.added
            ),
            Outcome::Rejected(trouble, _) => String::from(trouble.name()),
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
        Ok((claim.settle(outcome, sources), Share::Fresh))
    }
}

struct Script {
    file: PathBuf,
    name: String,
    root: PathBuf,
    hidden: Option<String>,
}

enum Page {
    Script(Script),
    File(PathBuf),
    Moved(String),
    Missing(String),
}

impl Page {
    fn answer(self, path: &str) -> Result<Response, Script> {
        match self {
            Page::Script(script) => Err(script),
            Page::File(file) => Ok(
                match fs::File::open(&file)
                    .and_then(|opened| opened.metadata().map(|data| (opened, data.len())))
                {
                    Ok((opened, length)) => Response::open(MediaType::of(&file), opened, length),
                    Err(_) => Response::text(Status::NotFound, format!("Not found: {path}")),
                },
            ),
            Page::Moved(location) => Ok(Response::text(
                Status::MovedPermanently,
                format!("Moved to {location}"),
            )
            .header("Location", location)),
            Page::Missing(message) => Ok(Response::text(Status::NotFound, message)),
        }
    }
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
                    root: PathBuf::new(),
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
        let folder = format!("/{}/", path.trim_start_matches('/'));
        match self.entry(&relative, path) {
            Page::Missing(message) => match self.root.join(&relative).is_dir() {
                true if query.is_empty() => Page::Moved(folder),
                true => Page::Moved(format!("{folder}?{query}")),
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
                root: self.root.clone(),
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
        let value: String = value.into();
        let plain = value
            .chars()
            .filter(|character| !character.is_control())
            .collect();
        self.headers.push((name, plain));
        self
    }

    fn summary(&self) -> String {
        let mut summary = String::from(self.status.line());
        for (name, value) in &self.headers {
            let _ = write!(summary, " {name}={value}");
        }
        summary
    }

    fn head(&self) -> String {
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
        head
    }

    fn send(&self, stream: &mut TcpStream) -> io::Result<()> {
        let mut message = self.head().into_bytes();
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
        let sound = parts.next().is_none()
            && matches!(version, "HTTP/1.0" | "HTTP/1.1")
            && target.starts_with('/')
            && !method.is_empty()
            && !line.chars().any(char::is_control);
        sound.then(|| Request {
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

    fn value(&self, name: &str) -> Result<Option<String>, String> {
        let mut values = self.route().1.split('&').filter_map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            (Self::decode(key, true).as_deref() == Some(name)).then(|| Self::decode(value, true))
        });
        match (values.next(), values.next()) {
            (None, _) => Ok(None),
            (Some(_), Some(_)) => Err(format!("Parameter {name} was given more than once.")),
            (Some(value), None) => value
                .map(Some)
                .ok_or_else(|| format!("Parameter {name} is not valid percent-encoded UTF-8.")),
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

#[cfg(fuzzing)]
pub struct Fuzz;

#[cfg(fuzzing)]
impl Fuzz {
    const FILES: [(&'static str, &'static str); 12] = [
        ("site/index.rs", "pub fn run() -> i32 {\n    1\n}\n"),
        ("site/about.html", "<p>about</p>\n"),
        ("site/note.txt", "note\n"),
        ("site/sub/index.html", "<p>sub</p>\n"),
        ("site/sub/page.rs", "pub fn run() -> i32 {\n    2\n}\n"),
        ("site/sub/page.html", "<p>reached by its own name</p>\n"),
        ("site/assets/app.js", "export const answer = 42;\n"),
        ("site/.env", "KEY=1\n"),
        ("site/.hidden/secret.txt", "hidden\n"),
        ("site/sub/.git/config", "[core]\n"),
        ("outside.txt", "outside\n"),
        ("beside/secret.rs", "pub fn run() -> i32 {\n    3\n}\n"),
    ];
    const DELIVERED: [&'static str; 5] = [
        "about.html",
        "note.txt",
        "sub/index.html",
        "sub/page.html",
        "assets/app.js",
    ];
    const PROGRAMS: [&'static str; 2] = ["index.rs", "sub/page.rs"];

    fn site() -> &'static Site {
        static SITE: std::sync::OnceLock<Site> = std::sync::OnceLock::new();
        SITE.get_or_init(|| {
            let base = std::env::temp_dir().join(format!("rusterpret-fuzz-{}", std::process::id()));
            for (name, content) in Self::FILES {
                let file = base.join(name);
                fs::create_dir_all(file.parent().expect("parent")).expect("fuzz folder");
                fs::write(file, content).expect("fuzz file");
            }
            #[cfg(unix)]
            for (target, link) in [("outside.txt", "site/link.txt"), ("beside", "site/beside")] {
                let _ = std::os::unix::fs::symlink(base.join(target), base.join(link));
            }
            let root = base.join("site");
            Site::open(&root.display().to_string()).expect("fuzz site")
        })
    }

    fn listed(site: &Site, file: &Path, allowed: &[&str]) -> bool {
        allowed.iter().any(|name| site.root.join(name) == file)
    }

    pub fn request(data: &[u8]) {
        let Some(request) = Request::parse(data) else {
            return;
        };
        let summary = request.summary();
        assert!(
            !summary.chars().any(char::is_control),
            "the log line of {data:?} holds a control character"
        );
        let _ = request.value("x");
        let (path, query) = request.route();
        let site = Self::site();
        let page = site.page(path, query);
        match &page {
            Page::File(file) => assert!(
                Self::listed(site, file, &Self::DELIVERED),
                "{path:?} delivers {}",
                file.display()
            ),
            Page::Script(script) => assert!(
                Self::listed(site, &script.file, &Self::PROGRAMS),
                "{path:?} runs {}",
                script.file.display()
            ),
            Page::Moved(location) => assert!(
                location.starts_with('/') && !location.starts_with("//"),
                "{path:?} moves to {location:?}"
            ),
            Page::Missing(_) => {}
        }
        if let Ok(response) = page.answer(path) {
            let head = response.head();
            let lines = head.strip_suffix("\r\n\r\n").expect("end of the head");
            assert!(
                lines
                    .split("\r\n")
                    .all(|line| !line.chars().any(char::is_control)),
                "{path:?} is answered with the head {head:?}"
            );
        }
    }
}

struct Tether;

impl Tether {
    const SETTING: &'static str = "RUSTERPRET_TETHER";

    fn hold() {
        if std::env::var_os(Self::SETTING).is_none() {
            return;
        }
        let watch = || {
            let _ = io::copy(&mut io::stdin().lock(), &mut io::sink());
            std::process::exit(0);
        };
        if let Err(error) = thread::Builder::new().spawn(watch) {
            eprintln!("rusterpret: the standard input cannot be watched: {error}");
        }
    }
}

struct Server {
    site: Site,
    workshop: Workshop,
    limits: Limits,
    arenas: Arenas,
}

impl Server {
    const PORT: u16 = 8787;
    const PATIENCE: Duration = Duration::from_secs(5);
    const LINGER: Duration = Duration::from_millis(200);

    fn bind(port: u16) -> io::Result<TcpListener> {
        TcpListener::bind((Ipv4Addr::LOCALHOST, port))
    }

    fn serve(self, listener: TcpListener) -> io::Result<()> {
        println!(
            "rusterpret {} serving {}",
            env!("CARGO_PKG_VERSION"),
            self.site.label()
        );
        println!("http://{}/", listener.local_addr()?);
        Tether::hold();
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
        match self.site.page(path, query).answer(path) {
            Ok(response) => response,
            Err(script) => self.script(request, &script),
        }
    }

    fn script(&self, request: &Request, script: &Script) -> Response {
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
            Outcome::Ready(program) => self.execute(program, request),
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

    fn execute(&self, program: &Program, request: &Request) -> Response {
        let mut inputs = Vec::new();
        for parameter in &program.parameters {
            let name = &parameter.name;
            let given = match request.value(name) {
                Ok(given) => given,
                Err(message) => return Response::text(Status::BadRequest, message),
            };
            let Some(text) = given else {
                return Response::text(
                    Status::BadRequest,
                    format!(
                        "Parameter {name} is missing: `run` takes `{name}: {}`. Example: {}?{name}={}",
                        parameter.shown,
                        request.route().0,
                        parameter.shape.example()
                    ),
                );
            };
            match parameter.shape.parse(&text) {
                Some(input) => inputs.push(input),
                None => {
                    return Response::text(
                        Status::BadRequest,
                        format!(
                            "Parameter {name} {}.",
                            parameter.shape.expectation(&parameter.shown)
                        ),
                    );
                }
            }
        }
        match Machine::run(program, self.limits, &inputs, &self.arenas) {
            Ok(run) => {
                Self::forward(&run.printed);
                let response = match run.answer {
                    Answer::Text(text) => Response::file(MediaType::HTML, text.into_bytes()),
                    Answer::Number(number) => Response::text(Status::Ok, number),
                };
                response.header("X-Rusterpret-Steps", run.steps.to_string())
            }
            Err(failure) => {
                Self::forward(&failure.printed);
                failure.trouble().response(failure.to_string())
            }
        }
    }

    const NOTES: [&'static [u8]; 2] = [
        b"note: run with `RUST_BACKTRACE=1` environment variable",
        b"note: in Miri, you may have to set",
    ];

    fn forward(printed: &[u8]) {
        let printed = printed
            .split_inclusive(|byte| *byte == b'\n')
            .filter(|line| !Self::NOTES.iter().any(|note| line.starts_with(note)))
            .collect::<Vec<_>>()
            .concat();
        if !printed.is_empty() {
            let mut out = io::stdout().lock();
            let _ = out.write_all(&printed);
            if !printed.ends_with(b"\n") {
                let _ = out.write_all(b"\n");
            }
        }
    }
}

struct Library;

impl Library {
    const TOOLCHAIN: &'static str = env!("RUSTERPRET_TOOLCHAIN");
    const HOST: &'static str = env!("RUSTERPRET_HOST");
    const RECIPE: &'static str = "2";
    const FLAGS: &'static str = "-Zalways-encode-mir --cfg miri";
    const MANIFEST: &'static str = "[package]\nname = \"rusterpret_probe\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\npath = \"src/lib.rs\"\n";

    fn home() -> Option<PathBuf> {
        let named = |name: &str| {
            std::env::var_os(name)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        };
        let below = if cfg!(target_os = "macos") {
            "Library/Caches/rusterpret"
        } else {
            ".cache/rusterpret"
        };
        named("RUSTERPRET_CACHE")
            .or_else(|| named("XDG_CACHE_HOME").map(|cache| cache.join("rusterpret")))
            .or_else(|| named("HOME").map(|home| home.join(below)))
    }

    fn prepare() -> Result<PathBuf, String> {
        let toolchain = Path::new(Self::TOOLCHAIN);
        let name = toolchain
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let home = Self::home().ok_or("no cache folder: set HOME or RUSTERPRET_CACHE")?;
        let folder = home.join(format!(
            "{}-{}-{name}",
            env!("CARGO_PKG_VERSION"),
            Self::RECIPE
        ));
        let (library, ready) = (folder.join("library"), folder.join("ready"));
        if ready.is_file() {
            return Ok(library);
        }
        Self::build(toolchain, &name, &folder, &library, &ready)
            .map_err(|error| format!("cannot prepare the standard library: {error}"))?;
        Ok(library)
    }

    fn build(
        toolchain: &Path,
        name: &str,
        folder: &Path,
        library: &Path,
        ready: &Path,
    ) -> io::Result<()> {
        fs::create_dir_all(folder)?;
        let lock = fs::File::create(folder.join("lock"))?;
        lock.lock()?;
        if ready.is_file() {
            return Ok(());
        }
        let sources = toolchain.join("lib/rustlib/src/rust/library");
        if !sources.join("Cargo.toml").is_file() {
            return Err(io::Error::other(format!(
                "the sources of the standard library are missing. Install them with: rustup component add rust-src --toolchain {name}"
            )));
        }
        println!(
            "rusterpret: preparing the standard library for interpretation (once, about 15 seconds) ..."
        );
        let (project, target) = (folder.join("project"), folder.join("target"));
        fs::create_dir_all(project.join("src"))?;
        fs::write(project.join("Cargo.toml"), Self::MANIFEST)?;
        fs::write(project.join("src/lib.rs"), "")?;
        let output = Command::new(toolchain.join("bin/cargo"))
            .current_dir(&project)
            .args([
                "check",
                "--release",
                "--offline",
                "-Zbuild-std=std,panic_unwind,test",
            ])
            .args(["--target", Self::HOST, "--target-dir"])
            .arg(&target)
            .args([
                "--config",
                "source.crates-io.replace-with=\"vendored\"",
                "--config",
            ])
            .arg(format!(
                "source.vendored.directory={:?}",
                sources.join("vendor").display().to_string()
            ))
            .env("RUSTC", toolchain.join("bin/rustc"))
            .env("RUSTFLAGS", Self::FLAGS)
            .env("CARGO_HOME", folder.join("cargo"))
            .env_remove("CARGO_ENCODED_RUSTFLAGS")
            .env_remove("RUSTC_WRAPPER")
            .env_remove("RUSTC_WORKSPACE_WRAPPER")
            .env_remove("CARGO_BUILD_TARGET")
            .env_remove("CARGO_TARGET_DIR")
            .output()?;
        if !output.status.success() {
            return Err(io::Error::other(format!(
                "cargo ended with {}\n{}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            )));
        }
        let files = library.join("lib/rustlib").join(Self::HOST).join("lib");
        fs::create_dir_all(&files)?;
        Self::collect(&target, &files)?;
        fs::write(ready, Self::FLAGS)?;
        let _ = fs::remove_dir_all(&target);
        Ok(())
    }

    fn collect(from: &Path, to: &Path) -> io::Result<()> {
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                Self::collect(&path, to)?;
                continue;
            }
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let wanted = name.starts_with("lib")
                && !name.starts_with("librusterpret_probe")
                && (name.ends_with(".rmeta") || name.ends_with(".rlib"));
            if wanted {
                fs::copy(&path, to.join(&*name))?;
            }
        }
        Ok(())
    }
}

struct Cli;

impl Cli {
    const USAGE: &'static str = "usage: rusterpret [serve] [<folder> | <file.rs>] [--port <port>] [--analysis-limit <seconds>]";

    fn options(rest: &[&str]) -> Option<(u16, Duration)> {
        let (mut port, mut patience) = (Server::PORT, Workers::PATIENCE);
        let (pairs, single) = rest.as_chunks::<2>();
        if !single.is_empty() {
            return None;
        }
        for [name, value] in pairs {
            if *name == "--port" {
                port = value.parse().ok()?;
            } else if *name == Workers::SETTING {
                patience = value
                    .parse()
                    .ok()
                    .filter(|seconds| (1..=Workers::LONGEST).contains(seconds))?;
            } else {
                return None;
            }
        }
        Some((port, Duration::from_secs(patience)))
    }

    fn run() -> ExitCode {
        let arguments: Vec<String> = std::env::args_os()
            .skip(1)
            .filter_map(|argument| argument.into_string().ok())
            .collect();
        let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
        if let [flag, library] = arguments.as_slice()
            && *flag == Worker::FLAG
        {
            return Frontend::work(library);
        }
        let rest = match arguments.as_slice() {
            ["serve", rest @ ..] => rest,
            rest => rest,
        };
        let (target, rest) = match rest {
            [first, rest @ ..] if !first.starts_with("--") => (*first, rest),
            rest => (".", rest),
        };
        let Some((port, patience)) = Self::options(rest) else {
            eprintln!("{}", Self::USAGE);
            return ExitCode::from(2);
        };
        let Some(site) = Site::open(target) else {
            eprintln!("rusterpret: {target} is neither a folder nor a readable .rs file");
            return ExitCode::from(2);
        };
        let refused = |error: io::Error| {
            eprintln!("rusterpret: cannot serve on 127.0.0.1:{port}: {error}");
            ExitCode::FAILURE
        };
        let listener = match Server::bind(port) {
            Ok(listener) => listener,
            Err(error) => return refused(error),
        };
        let library = match Library::prepare() {
            Ok(library) => library,
            Err(message) => {
                eprintln!("rusterpret: {message}");
                return ExitCode::FAILURE;
            }
        };
        let server = Server {
            site,
            workshop: Workshop {
                shelf: Mutex::default(),
                workers: Workers {
                    library,
                    patience,
                    pool: Mutex::default(),
                    freed: Condvar::new(),
                },
            },
            limits: Limits::DEFAULT,
            arenas: Arenas::default(),
        };
        match server.serve(listener) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => refused(error),
        }
    }
}

fn main() -> ExitCode {
    Cli::run()
}
