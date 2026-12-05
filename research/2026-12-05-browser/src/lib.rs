#![deny(unsafe_code)]
#![allow(dead_code)]

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt;
use std::hash::{BuildHasher, Hash, Hasher, RandomState};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
#[cfg(not(target_family = "wasm"))]
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

include!(concat!(env!("OUT_DIR"), "/engine.rs"));

thread_local! {
    static WALL: Cell<u64> = const { Cell::new(0) };
    static RUNNING: Cell<u64> = const { Cell::new(0) };
    static LOST: Cell<u64> = const { Cell::new(0) };
    static PROCESS: Cell<u32> = const { Cell::new(1) };
    static DOOR: RefCell<Door> = RefCell::new(Door::default());
}

const UNIX_EPOCH: SystemTime = SystemTime(0);

#[derive(Clone, Copy)]
struct Instant(u64);

impl Instant {
    fn now() -> Instant {
        Instant(RUNNING.get())
    }

    fn elapsed(&self) -> Duration {
        Duration::from_micros(RUNNING.get().saturating_sub(self.0))
    }
}

#[derive(Clone, Copy)]
struct SystemTime(i128);

impl SystemTime {
    const SECOND: u128 = 1_000_000_000;

    fn now() -> SystemTime {
        SystemTime(i128::from(WALL.get()) * 1000)
    }

    fn checked_add(&self, more: Duration) -> Option<SystemTime> {
        let more = i128::try_from(more.as_nanos()).ok()?;
        self.0.checked_add(more).map(SystemTime)
    }

    fn checked_sub(&self, less: Duration) -> Option<SystemTime> {
        let less = i128::try_from(less.as_nanos()).ok()?;
        self.0.checked_sub(less).map(SystemTime)
    }

    fn duration_since(&self, earlier: SystemTime) -> Result<Duration, ()> {
        let nanos = u128::try_from(self.0 - earlier.0).map_err(|_| ())?;
        let seconds = u64::try_from(nanos / Self::SECOND).map_err(|_| ())?;
        Ok(Duration::new(seconds, (nanos % Self::SECOND) as u32))
    }
}

enum Absent {}

struct Files {
    platform: Platform,
    guarded: Option<Removal>,
}

impl Files {
    fn absent(target: &str) -> Files {
        Files {
            platform: Platform::of(target),
            guarded: None,
        }
    }

    fn outside<T>(path: &[u8]) -> Result<T, Mishap> {
        Err(Mishap::Outside(String::from_utf8_lossy(path).into_owned()))
    }

    fn closed<T>() -> Result<T, Mishap> {
        Err(Mishap::Code(Self::BAD))
    }

    fn shown(&self, place: &Path) -> String {
        place.display().to_string()
    }

    fn open(&mut self, path: &[u8], _: i32, _: u32) -> Result<u64, Mishap> {
        Self::outside(path)
    }

    fn close(&mut self, _: i32) -> Result<u64, Mishap> {
        Self::closed()
    }

    fn read(&self, _: i32, _: &mut [u8]) -> Result<u64, Mishap> {
        Self::closed()
    }

    fn write(&self, _: i32, _: &[u8]) -> Result<u64, Mishap> {
        Self::closed()
    }

    fn sync(&self, _: i32) -> Result<u64, Mishap> {
        Self::closed()
    }

    fn lock(&mut self, _: i32, _: i32) -> Result<u64, Mishap> {
        Self::closed()
    }

    fn seek(&self, _: i32, _: i64, _: i32) -> Result<u64, Mishap> {
        Self::closed()
    }

    fn truncate(&self, _: i32, _: i64) -> Result<u64, Mishap> {
        Self::closed()
    }

    fn status(&self, _: i32, path: &[u8], _: i32) -> Result<Absent, Mishap> {
        Self::outside(path)
    }

    fn inspect(&self, _: i32, path: &[u8], _: bool) -> Result<Absent, Mishap> {
        Self::outside(path)
    }

    fn inspect_open(&self, _: i32) -> Result<Absent, Mishap> {
        Self::closed()
    }

    fn list(&mut self, path: &[u8], _: u64) -> Result<u64, Mishap> {
        Self::outside(path)
    }

    fn entry(&mut self, _: u64) -> Result<Option<Listed>, Mishap> {
        Self::closed()
    }

    fn unlist(&mut self, _: u64) -> Result<u64, Mishap> {
        Self::closed()
    }

    fn stream(&self, _: u64) -> Result<u64, Mishap> {
        Self::closed()
    }

    fn real(&self, path: &[u8]) -> Result<Vec<u8>, Mishap> {
        Self::outside(path)
    }

    fn working(&self) -> Vec<u8> {
        vec![b'/']
    }

    fn permit(&self, path: &[u8], _: u32) -> Result<u64, Mishap> {
        Self::outside(path)
    }

    fn permit_open(&self, _: i32, _: u32) -> Result<u64, Mishap> {
        Self::closed()
    }

    fn read_link(&self, path: &[u8]) -> Result<Vec<u8>, Mishap> {
        Self::outside(path)
    }

    fn make_link(&self, _: &[u8], path: &[u8]) -> Result<u64, Mishap> {
        Self::outside(path)
    }

    fn hard_link(&self, _: (i32, &[u8]), to: (i32, &[u8]), _: i32) -> Result<u64, Mishap> {
        Self::outside(to.1)
    }

    fn copy_range(&self, _: i32, _: i32, _: u64) -> Result<u64, Mishap> {
        Self::closed()
    }

    fn send(&self, _: i32, _: i32, _: u64) -> Result<u64, Mishap> {
        Self::closed()
    }

    fn clone_file(&self, _: i32, _: i32, path: &[u8]) -> Result<u64, Mishap> {
        Self::outside(path)
    }

    fn copy_file(&self, _: i32, _: i32, _: u32) -> Result<u64, Mishap> {
        Self::closed()
    }

    fn stamp(
        &self,
        _: i32,
        _: Option<SystemTime>,
        _: Option<SystemTime>,
        _: Option<SystemTime>,
    ) -> Result<u64, Mishap> {
        Self::closed()
    }

    fn change_folder(&mut self, path: &[u8]) -> Result<u64, Mishap> {
        Self::outside(path)
    }

    fn make_folder(&self, path: &[u8], _: u32) -> Result<u64, Mishap> {
        Self::outside(path)
    }

    fn remove_folder(&self, path: &[u8]) -> Result<u64, Mishap> {
        Self::outside(path)
    }

    fn remove_file(&self, path: &[u8]) -> Result<u64, Mishap> {
        Self::outside(path)
    }

    fn rename(&self, _: &[u8], to: &[u8]) -> Result<u64, Mishap> {
        Self::outside(to)
    }

    fn control(&mut self, _: i32, _: i32, _: i32) -> Option<Result<u64, Mishap>> {
        Some(Self::closed())
    }
}

impl<'p> Machine<'p> {
    fn described(&mut self, _: usize, data: &Absent) -> Result<(), Fault> {
        match *data {}
    }

    fn described_apple(&mut self, _: usize, data: &Absent) -> Result<(), Fault> {
        match *data {}
    }
}

trait Fit {
    fn fit(self) -> usize;
}

impl Fit for u64 {
    #[inline(always)]
    fn fit(self) -> usize {
        usize::try_from(self).unwrap_or(usize::MAX)
    }
}

struct Guest;

impl Guest {
    fn process() -> u32 {
        PROCESS.get()
    }

    #[inline(always)]
    fn place(address: u64) -> usize {
        match usize::try_from(address.wrapping_sub(Machine::BASE)) {
            Ok(place) => place,
            Err(_) => {
                LOST.set(address);
                usize::MAX
            }
        }
    }

    fn address(index: usize) -> u64 {
        match index == usize::MAX && usize::BITS < u64::BITS {
            true => LOST.get(),
            false => (index as u64).wrapping_add(Machine::BASE),
        }
    }

    fn product(count: u64, size: u64) -> Option<usize> {
        count.checked_mul(size).map(Fit::fit)
    }

    fn error_text(code: i32) -> Result<String, Fault> {
        Err(Fault::Unsupported(format!(
            "the text of the system error {code}, which the interpreter has from the system of the server and a browser does not carry"
        )))
    }
}

enum Argument {
    Number(u64),
    Text(String),
}

#[derive(Default)]
struct Reply {
    class: u8,
    status: u16,
    text: String,
    trouble: &'static str,
    steps: u64,
    printed: Vec<u8>,
}

impl Reply {
    const NUMBER: u8 = 0;
    const TEXT: u8 = 1;
    const PAGE: u8 = 2;
    const FAILED: u8 = 3;
    const REFUSED: u8 = 4;
    const STOPPED: u8 = 5;
    const TROUBLES: [&'static str; 5] = ["", "runtime", "unsupported", "input", "stopped"];

    fn answered(run: Run) -> Reply {
        let (class, status, text) = match run.answer {
            Answer::Number(number) => (Self::NUMBER, 200, number),
            Answer::Text(text) => (Self::TEXT, 200, text),
            Answer::Page { status, body, .. } => (Self::PAGE, status, body),
        };
        Reply {
            class,
            status,
            text,
            trouble: "",
            steps: run.steps,
            printed: run.printed,
        }
    }

    fn failed(failure: Failure, steps: u64) -> Reply {
        let trouble = failure.trouble();
        Reply {
            class: Self::FAILED,
            status: match trouble {
                Trouble::Unsupported => 501,
                _ => 500,
            },
            text: failure.to_string(),
            trouble: trouble.name(),
            steps,
            printed: failure.printed,
        }
    }

    fn refused(text: String) -> Reply {
        Reply {
            class: Self::REFUSED,
            status: 400,
            text,
            trouble: Self::TROUBLES[3],
            ..Reply::default()
        }
    }

    fn stopped(text: &str) -> Reply {
        Reply {
            class: Self::STOPPED,
            status: 500,
            text: format!(
                "rusterpret: the page stopped at an earlier error and keeps no state that can be trusted. Load it again. The error was: {text}"
            ),
            trouble: Self::TROUBLES[4],
            ..Reply::default()
        }
    }

    fn number(&self) -> u64 {
        match self.class {
            Self::NUMBER => self.text.parse::<i128>().map_or(0, |number| number as u64),
            _ => 0,
        }
    }

    fn trouble(&self) -> u32 {
        let found = Self::TROUBLES.iter().position(|name| *name == self.trouble);
        found.unwrap_or(0) as u32
    }
}

struct Session {
    program: &'static Program,
    machine: Machine<'static>,
    stopped: Option<String>,
}

impl Session {
    const TARGETS: [&'static str; 3] = [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "aarch64-apple-darwin",
    ];

    fn program(bytes: &[u8]) -> Result<&'static Program, String> {
        let program: Program = Packet(bytes.to_vec()).open().map_err(|_| {
            String::from("rusterpret: these bytes are no program of this interpreter")
        })?;
        let count = program.count() as u32;
        let known = |index: &u32| *index < count;
        let whole = program.around.len() == Program::AROUND
            && program.around.iter().all(known)
            && known(&program.viewer)
            && known(&program.run.function);
        match whole {
            true => Ok(Box::leak(Box::new(program))),
            false => Err(String::from(
                "rusterpret: the program names functions it does not bring",
            )),
        }
    }

    fn describe(program: &Program) -> String {
        let instructions: usize = program
            .functions
            .iter()
            .map(|function| function.code.len())
            .sum();
        let parameters: Vec<String> = program
            .run
            .parameters
            .iter()
            .map(|parameter| format!("{}: {}", parameter.name, parameter.shown))
            .collect();
        format!(
            "{} functions with {} instructions, an image of {} bytes, run({})",
            program.functions.len(),
            instructions,
            program.image.len(),
            parameters.join(", ")
        )
    }

    #[cfg(not(target_family = "wasm"))]
    fn weighed(program: &Program) -> String {
        let local = program.functions.iter().filter(|function| function.local);
        let own: usize = local
            .clone()
            .map(|function| Packet::of(function).0.len())
            .sum();
        let names: usize = program
            .functions
            .iter()
            .map(|function| function.name.len())
            .sum();
        format!(
            "{}, {} functions of the page itself in {} bytes, {} bytes of names",
            Self::describe(program),
            local.count(),
            own,
            names
        )
    }

    fn inputs(entry: &Entry, arguments: &[Argument]) -> Result<Vec<Input>, String> {
        let mut inputs = Vec::new();
        let mut given = arguments.iter();
        for parameter in &entry.parameters {
            let (name, shown) = (&parameter.name, &parameter.shown);
            let wrong = || format!("Parameter {name} {}.", parameter.shape.expectation(shown));
            let input = match (given.next(), parameter.shape) {
                (None, shape) => shape.missing().ok_or_else(|| {
                    format!(
                        "Parameter {name} is missing: `{}` takes `{name}: {shown}`.",
                        entry.name
                    )
                })?,
                (Some(Argument::Text(text)), shape) => shape.parse(text).ok_or_else(wrong)?,
                (Some(Argument::Number(bits)), Shape::Integer { size, signed }) => {
                    let number = match signed {
                        true => i128::from(*bits as i64),
                        false => i128::from(*bits),
                    };
                    let (low, high) = Shape::bounds(size.min(8), signed);
                    if size <= 8 && !(low..=high).contains(&number) {
                        return Err(wrong());
                    }
                    Input::Bytes(number.to_le_bytes()[..usize::from(size)].to_vec())
                }
                (Some(Argument::Number(bits)), Shape::Flag) if *bits <= 1 => {
                    Input::Bytes(vec![*bits as u8])
                }
                (Some(Argument::Number(_)), _) => return Err(wrong()),
            };
            inputs.push(input);
        }
        Ok(inputs)
    }

    fn once(
        program: &'static Program,
        target: &str,
        steps: u64,
        arenas: &Arenas,
        arguments: &[Argument],
    ) -> Reply {
        let inputs = match Self::inputs(&program.run, arguments) {
            Ok(inputs) => inputs,
            Err(text) => return Reply::refused(text),
        };
        let limits = Limits {
            steps,
            ..Limits::DEFAULT
        };
        let files = Files::absent(target);
        match Machine::run(program, &program.run, limits, &inputs, arenas, files) {
            Ok(run) => Reply::answered(run),
            Err(failure) => Reply::failed(failure, 0),
        }
    }

    fn start(program: &'static Program, target: &str, steps: u64) -> Result<Session, Reply> {
        let limits = Limits {
            steps,
            ..Limits::DEFAULT
        };
        let stack = (program.image.len() + 15) & !15;
        let start = stack + limits.stack;
        let mut memory = vec![limits.fill; start];
        memory[..program.image.len()].copy_from_slice(&program.image);
        let mut machine = Machine {
            program,
            entry: &program.run,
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
            deferred: Vec::new(),
            keys: Vec::new(),
            locks: Vec::new(),
            clock: Instant::now(),
            errno: 0,
            files: Files::absent(target),
        };
        match machine.open() {
            Ok(()) => Ok(Session {
                program,
                machine,
                stopped: None,
            }),
            Err(fault) => {
                let failure = Failure {
                    function: machine.culprit(),
                    fault,
                    printed: std::mem::take(&mut machine.printed),
                };
                Err(Reply::failed(failure, machine.steps))
            }
        }
    }

    fn budget(&mut self, steps: u64) {
        self.machine.limits.steps = steps;
    }

    fn memory(&self) -> usize {
        self.machine.memory.len()
    }

    fn call(&mut self, arguments: &[Argument]) -> Reply {
        if let Some(text) = &self.stopped {
            return Reply::stopped(text);
        }
        let inputs = match Self::inputs(&self.program.run, arguments) {
            Ok(inputs) => inputs,
            Err(text) => return Reply::refused(text),
        };
        let machine = &mut self.machine;
        machine.steps = 0;
        let outcome = machine.answer(&inputs);
        let blamed = machine.panic.take().map(|(function, _)| function);
        let printed = std::mem::take(&mut machine.printed);
        let fault = match outcome {
            Ok(answer) => {
                return Reply::answered(Run {
                    answer,
                    steps: machine.steps,
                    printed,
                });
            }
            Err(fault) => fault,
        };
        let function = match &fault {
            Fault::Panic(_) | Fault::Abort => blamed.unwrap_or_else(|| machine.culprit()),
            _ => machine.culprit(),
        };
        let caught = matches!(fault, Fault::Panic(_)) && machine.released().is_ok();
        let failure = Failure {
            function,
            fault,
            printed,
        };
        if !caught {
            self.stopped = Some(failure.to_string());
        }
        Reply::failed(failure, self.machine.steps)
    }
}

#[derive(Default)]
pub struct Door {
    incoming: Vec<u8>,
    announced: usize,
    program: Option<&'static Program>,
    target: &'static str,
    budget: u64,
    session: Option<Session>,
    arenas: Arenas,
    arguments: Vec<Argument>,
    reply: Reply,
}

impl Door {
    pub const BEGIN: u32 = 0;
    pub const FEED: u32 = 1;
    pub const LOAD: u32 = 2;
    pub const START: u32 = 3;
    pub const NUMBER: u32 = 4;
    pub const TEXT: u32 = 5;
    pub const CALL: u32 = 6;
    pub const ONCE: u32 = 7;
    pub const LOW: u32 = 8;
    pub const HIGH: u32 = 9;
    pub const STEPS: u32 = 10;
    pub const STATUS: u32 = 11;
    pub const TROUBLE: u32 = 12;
    pub const TEXT_AT: u32 = 13;
    pub const TEXT_LENGTH: u32 = 14;
    pub const PRINTED_AT: u32 = 15;
    pub const PRINTED_LENGTH: u32 = 16;
    pub const CLOCK: u32 = 17;
    pub const BUDGET: u32 = 18;
    pub const MEMORY: u32 = 19;
    pub const PROCESS: u32 = 20;
    const UNKNOWN: f64 = -1.0;
    const LARGEST: usize = 1 << 28;

    #[allow(unsafe_code)]
    #[unsafe(no_mangle)]
    pub extern "C" fn rusterpret(operation: u32, first: f64, second: f64) -> f64 {
        Self::pass(operation, first, second)
    }

    pub fn pass(operation: u32, first: f64, second: f64) -> f64 {
        DOOR.with_borrow_mut(|door| door.handle(operation, first, second))
    }

    pub fn text() -> String {
        DOOR.with_borrow(|door| door.reply.text.clone())
    }

    pub fn printed() -> Vec<u8> {
        DOOR.with_borrow(|door| door.reply.printed.clone())
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn weighed() -> String {
        DOOR.with_borrow(|door| door.program.map(Session::weighed).unwrap_or_default())
    }

    fn word(low: f64, high: f64) -> u64 {
        u64::from(low as u32) | u64::from(high as u32) << 32
    }

    fn steps(&self) -> u64 {
        match self.budget {
            0 => Limits::DEFAULT.steps,
            budget => budget,
        }
    }

    fn taken(&mut self) -> Vec<u8> {
        let mut bytes = std::mem::take(&mut self.incoming);
        bytes.truncate(self.announced);
        bytes
    }

    fn handle(&mut self, operation: u32, first: f64, second: f64) -> f64 {
        match operation {
            Self::BEGIN => {
                self.announced = (first as usize).min(Self::LARGEST);
                self.incoming = Vec::with_capacity(self.announced + 8);
                0.0
            }
            Self::FEED => {
                if self.incoming.len() < self.announced {
                    let word = Self::word(first, second);
                    self.incoming.extend_from_slice(&word.to_le_bytes());
                }
                self.incoming.len() as f64
            }
            Self::LOAD => {
                self.session = None;
                self.program = None;
                self.target = Session::TARGETS
                    .get(first as usize)
                    .copied()
                    .unwrap_or(Session::TARGETS[0]);
                let bytes = self.taken();
                match Session::program(&bytes) {
                    Ok(program) => {
                        self.program = Some(program);
                        self.reply = Reply {
                            text: Session::describe(program),
                            ..Reply::default()
                        };
                        0.0
                    }
                    Err(text) => {
                        self.reply = Reply::refused(text);
                        1.0
                    }
                }
            }
            Self::START => {
                let Some(program) = self.program else {
                    self.reply = Reply::refused(String::from("rusterpret: no program is loaded"));
                    return 1.0;
                };
                match Session::start(program, self.target, self.steps()) {
                    Ok(session) => {
                        self.session = Some(session);
                        0.0
                    }
                    Err(reply) => {
                        self.session = None;
                        self.reply = reply;
                        1.0
                    }
                }
            }
            Self::NUMBER => {
                self.arguments
                    .push(Argument::Number(Self::word(first, second)));
                self.arguments.len() as f64
            }
            Self::TEXT => {
                let text = String::from_utf8_lossy(&self.taken()).into_owned();
                self.arguments.push(Argument::Text(text));
                self.arguments.len() as f64
            }
            Self::CALL => {
                let arguments = std::mem::take(&mut self.arguments);
                self.reply = match self.session.as_mut() {
                    Some(session) => session.call(&arguments),
                    None => Reply::refused(String::from("rusterpret: no page is started")),
                };
                f64::from(self.reply.class)
            }
            Self::ONCE => {
                let arguments = std::mem::take(&mut self.arguments);
                self.reply = match self.program {
                    Some(program) => {
                        Session::once(program, self.target, self.steps(), &self.arenas, &arguments)
                    }
                    None => Reply::refused(String::from("rusterpret: no program is loaded")),
                };
                f64::from(self.reply.class)
            }
            Self::LOW => f64::from(self.reply.number() as u32),
            Self::HIGH => f64::from((self.reply.number() >> 32) as u32),
            Self::STEPS => self.reply.steps as f64,
            Self::STATUS => f64::from(self.reply.status),
            Self::TROUBLE => f64::from(self.reply.trouble()),
            Self::TEXT_AT => self.reply.text.as_ptr() as usize as f64,
            Self::TEXT_LENGTH => self.reply.text.len() as f64,
            Self::PRINTED_AT => self.reply.printed.as_ptr() as usize as f64,
            Self::PRINTED_LENGTH => self.reply.printed.len() as f64,
            Self::CLOCK => {
                WALL.set((first * 1000.0) as u64);
                RUNNING.set((second * 1000.0) as u64);
                0.0
            }
            Self::BUDGET => {
                self.budget = first as u64;
                let steps = self.steps();
                if let Some(session) = self.session.as_mut() {
                    session.budget(steps);
                }
                steps as f64
            }
            Self::MEMORY => self.session.as_ref().map_or(0, Session::memory) as f64,
            Self::PROCESS => {
                PROCESS.set(first as u32);
                0.0
            }
            _ => Self::UNKNOWN,
        }
    }
}

#[cfg(not(target_family = "wasm"))]
pub enum Delivery {
    Ready(Vec<u8>),
    Rejected(&'static str, String),
}

#[cfg(not(target_family = "wasm"))]
pub struct Analysis {
    command: PathBuf,
    library: PathBuf,
    worker: Option<(Child, ChildStdin, ChildStdout)>,
    seen: Vec<Seen>,
}

#[cfg(not(target_family = "wasm"))]
impl Analysis {
    const FLAG: &'static str = "--worker";

    pub fn new(command: &Path, library: &Path) -> Analysis {
        Analysis {
            command: command.to_path_buf(),
            library: library.to_path_buf(),
            worker: None,
            seen: Vec::new(),
        }
    }

    fn mark(bytes: &[u8]) -> u64 {
        let mut hasher = std::hash::DefaultHasher::new();
        hasher.write(bytes);
        hasher.finish()
    }

    pub fn changed(&self) -> Vec<String> {
        let changed = |entry: &&Seen| {
            let found = std::fs::read(&entry.path).ok();
            entry.refused || found.as_deref().map(Self::mark) != entry.mark
        };
        self.seen
            .iter()
            .filter(changed)
            .map(|entry| entry.path.clone())
            .collect()
    }

    pub fn read(&self) -> Vec<String> {
        let read = self.seen.iter().filter(|entry| entry.mark.is_some());
        read.map(|entry| entry.path.clone()).collect()
    }

    fn started(&mut self) -> io::Result<&mut (Child, ChildStdin, ChildStdout)> {
        if self.worker.is_none() {
            let mut child = Command::new(&self.command)
                .arg(Self::FLAG)
                .arg(&self.library)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()?;
            let pipes = child.stdin.take().zip(child.stdout.take());
            let (input, output) =
                pipes.ok_or_else(|| io::Error::other("the analysis process has no pipes"))?;
            self.worker = Some((child, input, output));
        }
        self.worker
            .as_mut()
            .ok_or_else(|| io::Error::other("no analysis process"))
    }

    pub fn warm(&mut self) -> io::Result<u32> {
        self.started().map(|(child, ..)| child.id())
    }

    pub fn prepare(&mut self, name: &str, source: &str, root: &Path) -> io::Result<Delivery> {
        let job = Job {
            path: name.to_owned(),
            source: source.to_owned(),
            root: root.display().to_string(),
            within: String::new(),
            held: 0,
            edition: String::from(Job::EDITION),
            options: Vec::new(),
            shipped: Vec::new(),
        };
        let (_, input, output) = self.started()?;
        let exchanged = Packet::of(&job)
            .send(input)
            .and_then(|()| Packet::receive::<Verdict>(output));
        let verdict = match exchanged {
            Ok(verdict) => verdict,
            Err(error) => {
                self.end();
                return Err(error);
            }
        };
        if verdict.retire {
            self.end();
        }
        self.seen = verdict.sources;
        Ok(match verdict.outcome {
            Outcome::Ready(program) => Delivery::Ready(Packet::of(&program).0),
            Outcome::Rejected(trouble, report) => Delivery::Rejected(trouble.name(), report),
        })
    }

    fn end(&mut self) {
        if let Some((mut child, input, output)) = self.worker.take() {
            drop((input, output));
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(not(target_family = "wasm"))]
impl Drop for Analysis {
    fn drop(&mut self) {
        self.end();
    }
}
