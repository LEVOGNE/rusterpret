#![feature(rustc_private)]
#![feature(dirfd)]
#![feature(set_permissions_nofollow)]
#![feature(offset_of_enum)]

extern crate rustc_abi;
extern crate rustc_ast;
extern crate rustc_attr_ir;
extern crate rustc_driver;
extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_lint_defs;
extern crate rustc_metadata;
extern crate rustc_middle;
extern crate rustc_span;
extern crate rustc_structures;

use std::collections::{HashMap, VecDeque};
use std::ffi::OsString;
use std::fmt::{self, Write as _};
use std::fs;
use std::hash::{BuildHasher, DefaultHasher, Hash, Hasher, RandomState};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitCode, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Condvar, Mutex, PoisonError, TryLockError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rustc_abi::{ExternAbi, Primitive, TagEncoding, VariantIdx, Variants};
use rustc_attr_ir::lang_items::LangItem;
use rustc_driver::{Callbacks, Compilation};
use rustc_errors::annotate_snippet_emitter_writer::AnnotateSnippetEmitter;
use rustc_errors::emitter::{Emitter, HumanReadableErrorType};
use rustc_errors::formatting::{format_diag_message, format_diag_messages};
use rustc_errors::json::JsonEmitter;
use rustc_errors::{AutoStream, CodeSuggestion, ColorConfig, DiagInner, Level, Suggestions};
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, CrateNum, DefId, DefIndex, LOCAL_CRATE, LocalDefId};
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags;
use rustc_middle::mir;
use rustc_middle::mir::interpret::{AllocId, Allocation, GlobalAlloc, Scalar};
use rustc_middle::ty::layout::{LayoutCx, TyAndLayout};
use rustc_middle::ty::{self, Instance, Ty, TyCtxt};
use rustc_span::source_map::{FileLoader, SourceMap};
use rustc_span::{DUMMY_SP, FileName, RemapPathScopeComponents, Span, Spanned, Symbol};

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

impl<T: Wire> Wire for Box<T> {
    fn put(&self, packet: &mut Packet) {
        self.as_ref().put(packet);
    }

    fn take(reader: &mut Reader<'_>) -> Option<Box<T>> {
        T::take(reader).map(Box::new)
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

macro_rules! entry_rule {
    () => {
        "with parameters of integer types up to 128 bits, `bool`, `&str` or `Option<&str>`, returning an integer, `String`, `&'static str` or a struct with the fields `status: u16`, `location: Option<String>` and `body: String`"
    };
}

macro_rules! diagnostics_schema {
    () => {
        r#""diagnostics":{"type":"object","description":"What the Rust compiler reported about the page, in its order: the warnings of a page it accepted, the errors and warnings of one it did not. They come from the prepared state this answer comes from.","properties":{"version":{"type":"integer","description":"The prepared state of the page they belong to, the counter `X-Rusterpret-Version` and the `version` of `describe` name. A diagnostic of another version is about source that was replaced. Missing for `evaluate`, whose source is its argument."},"items":{"type":"array","items":{"type":"object","properties":{"level":{"type":"string","enum":["error","warning"]},"code":{"type":["string","null"],"description":"The name of the lint, such as unused_variables, or the code of the error, such as E0308."},"message":{"type":"string"},"file":{"type":"string","description":"The file of the place, relative to the served folder. A file outside it is named with a placeholder: <toolchain> for the standard library, <cargo-home> for a dependency, <outside> for any other."},"line":{"type":"integer","description":"The first line of the place, from 1."},"column":{"type":"integer","description":"The first character of the place in its line, from 1."},"end_line":{"type":"integer"},"end_column":{"type":"integer","description":"The character after the place in its last line, from 1."},"notes":{"type":"array","description":"The notes and the help of the compiler, as text without lines of source.","items":{"type":"object","properties":{"level":{"type":"string"},"message":{"type":"string"}},"required":["level","message"],"additionalProperties":false}}},"required":["level","code","message","notes"],"additionalProperties":false}},"truncated":{"type":"boolean","description":"True when entries were left out: after the first 1000, or once the entries of the page and its local libraries together hold 128 KiB as JSON counts it. A message or a note longer than 4096 bytes of JSON is cut and ends with the number of bytes left out."},"omitted":{"type":"integer","description":"How many entries were left out."}},"required":["items","truncated","omitted"],"additionalProperties":false}"#
    };
}

macro_rules! error_schema {
    () => {
        r#""error":{"type":"object","description":"Why the page gave no answer of its own, as data: an error while it ran, an operation that is not supported yet, the diagnostic of the compiler, or a failure of the analysis. Missing when the page answered, and for an error of the interpreter itself, which only the body names. The body and the header X-Rusterpret-Error say the same as text.","properties":{"version":{"type":"integer","description":"The prepared state of the page the error belongs to, as in `diagnostics`. Missing for `evaluate`."},"class":{"type":"string","enum":["diagnostic","unsupported","runtime","compiler"],"description":"The value of the header X-Rusterpret-Error: diagnostic (the page does not compile, status 500), unsupported (valid Rust outside the supported part, 501), runtime (the page failed while it ran, 500), compiler (the analysis failed or reached its limit, 503)."},"kind":{"type":"string","enum":["panic","overflow","division","index","unwrap_none","expect_none","unwrap_err","stack","steps","memory","lock","abort","exit","access","unsupported","outside","hidden","response","diagnostic","compiler"],"description":"What happened, also in the header X-Rusterpret-Error-Kind. A later version may name more kinds; a client that meets one it does not know may treat it as panic. The kind follows the way the standard library took, not the intent in the source: map[key] for a missing key of a HashMap, an index into a VecDeque and a capacity that overflows are expect_none, because the library calls expect there. For a panic the kind names the function of the standard library that raised it, not the text of the message: panic (panic!, assert!, unreachable! and every other way), overflow (arithmetic with overflow checks, pow and the strict_ methods), division (division or remainder by zero), index (an index or a range outside a slice or a str), unwrap_none (Option::unwrap on None), expect_none (Option::expect on None), unwrap_err (unwrap or expect on a Result of the other variant). Limits of a request: stack (the limit of nested calls or of the stack), steps, memory, lock (a wait for a file lock that reached its limit). Ends: abort (the program aborted, among them a panic while another one unwinds), exit (the page called std::process::exit), access (a read or write outside the memory of the request). Borders: unsupported, outside (a file outside the served folder), hidden (a file the interface may not read). response (the page returned a status or a location a response cannot carry), and for a page that was not run: diagnostic, unsupported, compiler."},"status":{"type":"integer","description":"The HTTP status of the answer."},"message":{"type":"string","description":"The message without its place: for a panic the text native Rust prints after the line `panicked at`. For a diagnostic the message of the first error; all of them are in `diagnostics`. At most 4096 bytes of JSON, then cut, ending with the number of bytes left out."},"function":{"type":"string","description":"The function the error is blamed on, as the body names it: the innermost function of the page in the chain of calls."},"location":{"type":"object","description":"The place of the error: for a panic the place native Rust names, otherwise where the innermost function of the page or of a local library stood. Missing when the place is not known for sure: for a panic that is passed on with resume_unwind, and where the machine stopped inside a function without a call. `file` is relative to the served folder; a file outside it is named with a placeholder as in `diagnostics`.","properties":{"file":{"type":"string"},"line":{"type":"integer","description":"From 1."},"column":{"type":"integer","description":"From 1."}},"required":["file","line","column"],"additionalProperties":false},"trace":{"type":"array","description":"The chain of calls when the error happened, the innermost first, without the functions of the standard library that raise a panic. A function of the page or of a local library comes with the place where it stood: the call it was in. A function of the standard library or of a dependency comes with its name only. At most 32 entries, a name of at most 256 bytes: of a longer chain the innermost 24 and the outermost 8, which end with the entry point.","items":{"type":"object","properties":{"function":{"type":"string"},"file":{"type":"string"},"line":{"type":"integer"},"column":{"type":"integer"}},"required":["function"],"additionalProperties":false}},"truncated":{"type":"boolean","description":"True when `trace` leaves out calls: those between its 24th and its 25th entry."},"omitted":{"type":"integer","description":"How many calls `trace` leaves out there."},"findings":{"type":"array","description":"Since 0.1.35, for the class unsupported when the analysis found what this version cannot run: each thing the body lists under `Not supported yet`, in its order. `line` and `column` are the place the body names with it, in the page or in a file it takes in; the body does not name the file either. Missing for every other error and for a refusal that comes without such a list.","items":{"type":"object","properties":{"message":{"type":"string"},"line":{"type":"integer","description":"From 1."},"column":{"type":"integer","description":"From 1."}},"required":["message"],"additionalProperties":false}}},"required":["class","kind","status","message","trace","truncated","omitted"],"additionalProperties":false}"#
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
    Deferred,
    Obtain,
    ObtainZeroed,
    ObtainAligned,
    Regrow,
    Dismiss,
    KeyCreate,
    KeySet,
    KeyGet,
    Process,
    Terminal,
    Exit,
    ErrorPlace,
    ErrorText,
    Length,
    Open,
    Close,
    Read,
    Sync,
    Lock,
    Seek,
    Truncate,
    Status,
    MakeFolder,
    RemoveFolder,
    RemoveFile,
    Rename,
    Control,
    Entropy,
    MutexLock,
    MutexTry,
    MutexUnlock,
    Thread,
    Semaphore,
    Wait,
    Signal,
    Moment,
    StatPath,
    StatLink,
    StatFile,
    OpenFolder,
    ReadFolder,
    CloseFolder,
    FolderStream,
    RealPath,
    WorkingFolder,
    Permit,
    PermitOpen,
    ReadLink,
    MakeLink,
    HardLink,
    CopyRange,
    SendFile,
    StatAt,
    CloneFile,
    CopyFile,
    CopyState,
    CopyStateFree,
    CopyStateGet,
    Times,
    Attributes,
    ChangeFolder,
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
    const SYSTEM: [(&'static str, &'static [u32], u32, Host); 98] = [
        ("__rust_alloc", &[8, 8], 8, Host::Allocate),
        ("__rust_alloc_zeroed", &[8, 8], 8, Host::AllocateZeroed),
        ("__rust_dealloc", &[8, 8, 8], 0, Host::Release),
        ("__rust_realloc", &[8, 8, 8, 8], 8, Host::Resize),
        ("getrandom", &[8, 8, 4], 8, Host::Random),
        ("CCRandomGenerateBytes", &[8, 8], 4, Host::Entropy),
        ("getentropy", &[8, 8], 4, Host::Entropy),
        ("pthread_mutexattr_init", &[8], 4, Host::Nothing),
        ("pthread_mutexattr_settype", &[8, 4], 4, Host::Nothing),
        ("pthread_mutexattr_destroy", &[8], 4, Host::Nothing),
        ("pthread_mutex_init", &[8, 8], 4, Host::Nothing),
        ("pthread_mutex_lock", &[8], 4, Host::MutexLock),
        ("pthread_mutex_trylock", &[8], 4, Host::MutexTry),
        ("pthread_mutex_unlock", &[8], 4, Host::MutexUnlock),
        ("pthread_mutex_destroy", &[8], 4, Host::Nothing),
        ("__error", &[], 8, Host::ErrorPlace),
        ("strerror_r", &[4, 8, 8], 4, Host::ErrorText),
        ("_tlv_atexit", &[8, 8], 0, Host::Deferred),
        ("pthread_threadid_np", &[8, 8], 4, Host::Thread),
        ("dispatch_semaphore_create", &[8], 8, Host::Semaphore),
        ("dispatch_semaphore_wait", &[8, 8], 8, Host::Wait),
        ("dispatch_semaphore_signal", &[8], 8, Host::Signal),
        ("dispatch_time", &[8, 8], 8, Host::Moment),
        ("dispatch_release", &[8], 0, Host::Nothing),
        ("write", &[4, 8, 8], 8, Host::Write),
        ("clock_gettime", &[4, 8], 4, Host::Clock),
        ("abort", &[], 0, Host::Abort),
        ("_Unwind_RaiseException", &[8], 4, Host::Unwind),
        ("getenv", &[8], 8, Host::Variable),
        ("syscall", &[8], 8, Host::Kernel),
        ("miri_backtrace_size", &[8], 8, Host::Nothing),
        ("miri_get_backtrace", &[8, 8], 0, Host::Nothing),
        ("__cxa_thread_atexit_impl", &[8, 8, 8], 4, Host::Deferred),
        ("malloc", &[8], 8, Host::Obtain),
        ("calloc", &[8, 8], 8, Host::ObtainZeroed),
        ("posix_memalign", &[8, 8, 8], 4, Host::ObtainAligned),
        ("realloc", &[8, 8], 8, Host::Regrow),
        ("free", &[8], 0, Host::Dismiss),
        ("pthread_key_create", &[8, 8], 4, Host::KeyCreate),
        ("pthread_setspecific", &[4, 8], 4, Host::KeySet),
        ("pthread_getspecific", &[4], 8, Host::KeyGet),
        ("sched_yield", &[], 4, Host::Nothing),
        ("getpid", &[], 4, Host::Process),
        ("isatty", &[4], 4, Host::Terminal),
        ("exit", &[4], 0, Host::Exit),
        ("__errno_location", &[], 8, Host::ErrorPlace),
        ("__xpg_strerror_r", &[4, 8, 8], 4, Host::ErrorText),
        ("strlen", &[8], 8, Host::Length),
        ("open64", &[8, 4, 4], 4, Host::Open),
        ("close", &[4], 4, Host::Close),
        ("read", &[4, 8, 8], 8, Host::Read),
        ("fsync", &[4], 4, Host::Sync),
        ("fdatasync", &[4], 4, Host::Sync),
        ("flock", &[4, 4], 4, Host::Lock),
        ("lseek64", &[4, 8, 4], 8, Host::Seek),
        ("ftruncate64", &[4, 8], 4, Host::Truncate),
        ("statx", &[4, 8, 4, 4, 8], 4, Host::Status),
        ("mkdir", &[8, 4], 4, Host::MakeFolder),
        ("rmdir", &[8], 4, Host::RemoveFolder),
        ("unlink", &[8], 4, Host::RemoveFile),
        ("rename", &[8, 8], 4, Host::Rename),
        ("fcntl", &[4, 4, 4], 4, Host::Control),
        ("open", &[8, 4, 4], 4, Host::Open),
        ("lseek", &[4, 8, 4], 8, Host::Seek),
        ("ftruncate", &[4, 8], 4, Host::Truncate),
        ("stat", &[8, 8], 4, Host::StatPath),
        ("lstat", &[8, 8], 4, Host::StatLink),
        ("fstat", &[4, 8], 4, Host::StatFile),
        ("stat$INODE64", &[8, 8], 4, Host::StatPath),
        ("lstat$INODE64", &[8, 8], 4, Host::StatLink),
        ("fstat$INODE64", &[4, 8], 4, Host::StatFile),
        ("opendir", &[8], 8, Host::OpenFolder),
        ("opendir$INODE64", &[8], 8, Host::OpenFolder),
        ("readdir64", &[8], 8, Host::ReadFolder),
        ("readdir", &[8], 8, Host::ReadFolder),
        ("readdir$INODE64", &[8], 8, Host::ReadFolder),
        ("closedir", &[8], 4, Host::CloseFolder),
        ("dirfd", &[8], 4, Host::FolderStream),
        ("realpath", &[8, 8], 8, Host::RealPath),
        ("realpath$DARWIN_EXTSN", &[8, 8], 8, Host::RealPath),
        ("getcwd", &[8, 8], 8, Host::WorkingFolder),
        ("chmod", &[8, 4], 4, Host::Permit),
        ("fchmod", &[4, 4], 4, Host::PermitOpen),
        ("readlink", &[8, 8, 8], 8, Host::ReadLink),
        ("symlink", &[8, 8], 4, Host::MakeLink),
        ("linkat", &[4, 8, 4, 8, 4], 4, Host::HardLink),
        ("copy_file_range", &[4, 8, 4, 8, 8, 4], 8, Host::CopyRange),
        ("sendfile64", &[4, 4, 8, 8], 8, Host::SendFile),
        ("fstatat", &[4, 8, 8, 4], 4, Host::StatAt),
        ("fstatat$INODE64", &[4, 8, 8, 4], 4, Host::StatAt),
        ("fclonefileat", &[4, 4, 8, 4], 4, Host::CloneFile),
        ("fcopyfile", &[4, 4, 8, 4], 4, Host::CopyFile),
        ("copyfile_state_alloc", &[], 8, Host::CopyState),
        ("copyfile_state_free", &[8], 4, Host::CopyStateFree),
        ("copyfile_state_get", &[8, 4, 8], 4, Host::CopyStateGet),
        ("futimens", &[4, 8], 4, Host::Times),
        ("fsetattrlist", &[4, 8, 8, 8, 8], 4, Host::Attributes),
        ("chdir", &[8], 4, Host::ChangeFolder),
    ];
    const UNSET: [&'static [u8]; 2] = [b"RUST_BACKTRACE\0", b"RUST_LIB_BACKTRACE\0"];
    const INVALID: u64 = 22;
    const AGAIN: u64 = 11;
    const BUSY: u64 = 16;
    const FOREVER: u64 = u64::MAX;
    const REALTIME: u64 = 0;
    const UPTIME: Duration = Duration::from_secs(86_400);
    const RANGE: u64 = 34;
    const KEYS: usize = 1024;
    const COPIED: u32 = 8;
    const CREATED: u32 = 0x200;
    const MODIFIED: u32 = 0x400;
    const ACCESSED: u32 = 0x1000;
    const MODULE: &'static str = "__dso_handle";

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
    26 => Deferred,
    27 => Obtain,
    28 => ObtainZeroed,
    29 => ObtainAligned,
    30 => Regrow,
    31 => Dismiss,
    32 => KeyCreate,
    33 => KeySet,
    34 => KeyGet,
    35 => Process,
    36 => Terminal,
    37 => Exit,
    38 => ErrorPlace,
    39 => ErrorText,
    40 => Length,
    41 => Open,
    42 => Close,
    43 => Read,
    44 => Sync,
    45 => Lock,
    46 => Seek,
    47 => Truncate,
    48 => Status,
    49 => MakeFolder,
    50 => RemoveFolder,
    51 => RemoveFile,
    52 => Rename,
    53 => Control,
    54 => Entropy,
    55 => MutexLock,
    56 => MutexTry,
    57 => MutexUnlock,
    58 => Thread,
    59 => Semaphore,
    60 => Wait,
    61 => Signal,
    62 => Moment,
    63 => StatPath,
    64 => StatLink,
    65 => StatFile,
    66 => OpenFolder,
    67 => ReadFolder,
    68 => CloseFolder,
    69 => FolderStream,
    70 => RealPath,
    71 => WorkingFolder,
    72 => Permit,
    73 => PermitOpen,
    74 => ReadLink,
    75 => MakeLink,
    76 => HardLink,
    77 => CopyRange,
    78 => SendFile,
    79 => StatAt,
    80 => CloneFile,
    81 => CopyFile,
    82 => CopyState,
    83 => CopyStateFree,
    84 => CopyStateGet,
    85 => Times,
    86 => Attributes,
    87 => ChangeFolder,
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

#[derive(Clone, Copy, PartialEq)]
struct Marker {
    pc: u32,
    line: u32,
    column: u32,
}

wire!(struct Marker { pc, line, column });

#[derive(Clone)]
struct Origin {
    file: String,
    sites: Vec<Marker>,
}

wire!(struct Origin { file, sites });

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
    variadic: bool,
    align: u32,
    origin: Option<Box<Origin>>,
}

wire!(struct Function { name, local, frame, parameters, result, code, lists, tables, landings, variadic, align, origin });

impl Function {
    const ALIGN: u32 = 16;
    const WIDEST: u32 = 4096;

    #[inline(always)]
    fn above(&self, end: usize) -> usize {
        let align = self.align as usize;
        (end + align - 1) & !(align - 1)
    }

    fn file(&self) -> &str {
        self.origin.as_deref().map_or("", |origin| &origin.file)
    }

    fn site(&self, pc: u32) -> Option<(u32, u32)> {
        let sites = &self.origin.as_deref()?.sites;
        let before = sites.partition_point(|marker| marker.pc <= pc);
        let marker = sites.get(before.checked_sub(1)?)?;
        (marker.line > 0).then_some((marker.line, marker.column))
    }

    fn takes(&self, passed: usize) -> bool {
        let taken = self.parameters.len();
        passed == taken
            || (self.variadic && passed > taken)
            || (self.variadic && matches!(self.code.first(), Some(Op::Host { .. })))
            || matches!(self.code.first(), Some(Op::Trap { .. }))
    }

    fn mismatched<'f>(
        &'f self,
        find: impl Fn(u32) -> Option<&'f Function> + 'f,
    ) -> impl Iterator<Item = String> + 'f {
        self.code.iter().filter_map(move |op| match op {
            Op::Call {
                function,
                arguments,
                ..
            } => {
                let target = find(*function)?;
                let passed = self.lists.get(*arguments as usize)?.len();
                let taken = target.parameters.len();
                (!target.takes(passed)).then(|| {
                    format!(
                        "internal interpreter error: `{}` calls `{}` with {passed} arguments, and it takes {taken}",
                        self.name, target.name
                    )
                })
            }
            _ => None,
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Integer { size: u8, signed: bool },
    Flag,
    Text,
    MaybeText { at: u8, width: u8, none: u64 },
}

wire!(enum Shape { 0 => Integer { size, signed }, 1 => Flag, 2 => Text, 3 => MaybeText { at, width, none } });

impl Shape {
    const WIDE: u8 = 16;

    fn bounds(size: u8, signed: bool) -> (i128, i128) {
        let bits = 8 * u32::from(size);
        if signed {
            (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1)
        } else {
            (0, (1i128 << bits) - 1)
        }
    }

    fn range(size: u8, signed: bool) -> (String, String) {
        match (size == Self::WIDE, signed) {
            (true, true) => (i128::MIN.to_string(), i128::MAX.to_string()),
            (true, false) => (u128::MIN.to_string(), u128::MAX.to_string()),
            (false, _) => {
                let (low, high) = Self::bounds(size, signed);
                (low.to_string(), high.to_string())
            }
        }
    }

    fn parse(self, text: &str) -> Option<Input> {
        match self {
            Shape::Integer { size, signed } => {
                if !signed && text.starts_with('-') {
                    return None;
                }
                if size == Self::WIDE {
                    let bytes = match signed {
                        true => text.parse::<i128>().ok()?.to_le_bytes(),
                        false => text.parse::<u128>().ok()?.to_le_bytes(),
                    };
                    return Some(Input::Bytes(bytes.to_vec()));
                }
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
            Shape::Text | Shape::MaybeText { .. } => Some(Input::Text(text.to_owned())),
        }
    }

    fn missing(self) -> Option<Input> {
        match self {
            Shape::MaybeText { at, width, none } => {
                let mut bytes = vec![0u8; 16];
                let at = usize::from(at);
                let width = usize::from(width).min(8);
                bytes[at..at + width].copy_from_slice(&none.to_le_bytes()[..width]);
                Some(Input::Bytes(bytes))
            }
            _ => None,
        }
    }

    fn expectation(self, shown: &str) -> String {
        match self {
            Shape::Integer { size, signed } => {
                let (low, high) = Self::range(size, signed);
                format!("must be an integer in the {shown} range ({low} to {high})")
            }
            Shape::Flag => String::from("must be `true` or `false`"),
            Shape::Text | Shape::MaybeText { .. } => String::from("must be text"),
        }
    }

    fn example(self) -> &'static str {
        match self {
            Shape::Integer { .. } => "7",
            Shape::Flag => "true",
            Shape::Text | Shape::MaybeText { .. } => "text",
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
    Integer {
        size: u8,
        signed: bool,
    },
    Text {
        owned: bool,
    },
    Page {
        status: u32,
        location: u32,
        at: u8,
        width: u8,
        none: u64,
        body: u32,
    },
}

wire!(enum Output { 0 => Integer { size, signed }, 1 => Text { owned }, 2 => Page { status, location, at, width, none, body } });

struct Entry {
    name: String,
    function: u32,
    location: u64,
    parameters: Vec<Parameter>,
    output: Output,
}

wire!(struct Entry { name, function, location, parameters, output });

struct Found {
    name: &'static str,
    owner: LocalDefId,
    parameters: Vec<Parameter>,
    output: Output,
}

#[derive(Default)]
struct Shared(Arc<[Function]>);

#[derive(Clone, Copy, Default, PartialEq)]
struct Seal {
    length: u32,
    mark: u64,
}

wire!(struct Seal { length, mark });

impl Seal {
    fn of(functions: &[Function]) -> Seal {
        let mut hasher = DefaultHasher::new();
        for function in functions {
            hasher.write(function.name.as_bytes());
            hasher.write_u8(0xff);
            hasher.write_u32(function.frame);
            for (offset, size) in function.parameters.iter().chain([&function.result]) {
                hasher.write_u32(*offset);
                hasher.write_u32(*size);
            }
            hasher.write_u8(u8::from(function.variadic));
            hasher.write_u32(function.align);
            hasher.write_usize(function.code.len());
        }
        Seal {
            length: functions.len() as u32,
            mark: hasher.finish(),
        }
    }
}

impl Wire for Shared {
    fn put(&self, _: &mut Packet) {}

    fn take(_: &mut Reader<'_>) -> Option<Shared> {
        Some(Shared::default())
    }
}

struct Program {
    shared: Shared,
    functions: Vec<Function>,
    from: u32,
    stocked: u32,
    run: Entry,
    post: Option<Entry>,
    viewer: u32,
    around: Vec<u32>,
    image: Vec<u8>,
    reasons: Vec<String>,
    kept: u32,
    added: u32,
    seal: Seal,
}

wire!(struct Program { shared, functions, from, stocked, run, post, viewer, around, image, reasons, kept, added, seal });

impl Program {
    const IDENTITY: usize = 0;
    const MAIN: usize = 1;
    const CLOSER: usize = 2;
    const CALMED: usize = 3;
    const CAUGHT: usize = 4;
    const DROPPED: usize = 5;
    const SAID: usize = 6;
    const PLACED: usize = 7;
    const UNPLACED: usize = 8;
    const AROUND: usize = 9;

    #[inline(always)]
    fn function(&self, index: u32) -> &Function {
        Self::pick(&self.shared.0, &self.functions, index)
    }

    #[inline(always)]
    fn pick<'f>(shared: &'f [Function], own: &'f [Function], index: u32) -> &'f Function {
        let index = index as usize;
        match shared.get(index) {
            Some(function) => function,
            None => &own[index - shared.len()],
        }
    }

    fn count(&self) -> usize {
        self.shared.0.len() + self.functions.len()
    }

    fn sent(&self) -> u32 {
        match self.stocked {
            0 => self.added,
            stocked => stocked.saturating_sub(self.from),
        }
    }
}

#[derive(Clone, Copy)]
struct Limits {
    steps: u64,
    depth: usize,
    memory: usize,
    stack: usize,
    fill: u8,
    lock: Duration,
}

impl Limits {
    const DEFAULT: Limits = Limits {
        steps: 100_000_000,
        depth: 1_000,
        memory: 64 * 1024 * 1024,
        stack: 4 * 1024 * 1024,
        fill: 0,
        lock: Duration::from_secs(30),
    };
    const LOCK: &'static str = "--lock-limit";
    const SETTING: &'static str = "RUSTERPRET_MARK";
    const MARK: u8 = 0xA5;

    fn seconds(count: u64) -> String {
        match count {
            1 => String::from("1 second"),
            count => format!("{count} seconds"),
        }
    }

    fn chosen(lock: Duration) -> Limits {
        let fill = match std::env::var_os(Self::SETTING) {
            Some(_) => Self::MARK,
            None => Self::DEFAULT.fill,
        };
        Limits {
            fill,
            lock,
            ..Self::DEFAULT
        }
    }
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
    Exit(i32),
    Outside(String),
    Hidden(String),
    Waited(String),
}

impl Fault {
    const LAID_OUT: () = assert!(
        std::mem::size_of::<Fault>() == 32 && std::mem::offset_of!(Fault, Exit.0) == 4,
        "Fault keeps the kind of an error in a tag of its own: every instruction checks it"
    );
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
            Fault::Exit(code) => write!(out, "the program ended the process with exit code {code}"),
            Fault::Outside(path) => write!(
                out,
                "the program reached the file {path:?}, which lies outside the served folder: a page reaches only files below its folder"
            ),
            Fault::Hidden(path) => write!(
                out,
                "the program reached the file {path:?}, which the interface for programs may not read: while that interface is on, a page reaches only the files the interface reaches, the served file alone or the files below the served folder whose names and folders do not start with a dot"
            ),
            Fault::Waited(text) => write!(out, "{text}"),
        }
    }
}

struct Step {
    function: String,
    file: String,
    line: u32,
    column: u32,
}

#[derive(Default)]
struct Trace {
    steps: Vec<Step>,
    omitted: usize,
}

struct Stood {
    kind: &'static str,
    trace: Trace,
    located: bool,
    said: Option<String>,
}

impl Trace {
    const INNER: usize = 24;
    const OUTER: usize = 8;
    const NAME: usize = 256;
    const PANIC: &'static str = "panic";
    const CRATES: [&'static str; 2] = ["core::", "std::"];
    const PASSED: [&'static str; 5] = [
        "panicking::",
        "rt::panic_",
        "rt::begin_panic",
        "panic::panic_any",
        "panic::resume_unwind",
    ];
    const RESUMED: &'static str = "resume_unwind";
    const UNWINDING: [&'static str; 3] = [
        "unwind::",
        "panic_unwind::",
        "std::sys::backtrace::__rust_end_short_backtrace",
    ];
    const WAYS: [(&'static str, &'static str); 27] = [
        ("num::imp::overflow_panic::add", "overflow"),
        ("num::imp::overflow_panic::sub", "overflow"),
        ("num::imp::overflow_panic::mul", "overflow"),
        ("num::imp::overflow_panic::rem", "overflow"),
        ("num::imp::overflow_panic::neg", "overflow"),
        ("num::imp::overflow_panic::shr", "overflow"),
        ("num::imp::overflow_panic::shl", "overflow"),
        ("num::imp::overflow_panic::pow", "overflow"),
        ("num::imp::overflow_panic::cast_integer", "overflow"),
        (
            "panicking::panic_const::panic_const_add_overflow",
            "overflow",
        ),
        (
            "panicking::panic_const::panic_const_sub_overflow",
            "overflow",
        ),
        (
            "panicking::panic_const::panic_const_mul_overflow",
            "overflow",
        ),
        (
            "panicking::panic_const::panic_const_div_overflow",
            "overflow",
        ),
        (
            "panicking::panic_const::panic_const_rem_overflow",
            "overflow",
        ),
        (
            "panicking::panic_const::panic_const_neg_overflow",
            "overflow",
        ),
        (
            "panicking::panic_const::panic_const_shr_overflow",
            "overflow",
        ),
        (
            "panicking::panic_const::panic_const_shl_overflow",
            "overflow",
        ),
        (
            "panicking::panic_const::panic_const_div_by_zero",
            "division",
        ),
        (
            "panicking::panic_const::panic_const_rem_by_zero",
            "division",
        ),
        ("panicking::panic_bounds_check", "index"),
        ("slice::index::slice_index_fail", "index"),
        ("str::slice_error_fail", "index"),
        ("str::slice_error_fail_rt", "index"),
        ("option::unwrap_failed", "unwrap_none"),
        ("option::expect_failed", "expect_none"),
        ("result::unwrap_failed", "unwrap_err"),
        ("result::unwrap_failed::unwrap_failed_inner", "unwrap_err"),
    ];

    fn named(name: &str) -> String {
        match name.len() > Self::NAME {
            true => format!("{} ...", &name[..name.floor_char_boundary(Self::NAME)]),
            false => name.to_owned(),
        }
    }

    fn inner(function: &Function) -> Option<&str> {
        let library = !function.local && function.origin.is_none();
        let name = function.name.as_str();
        let stripped = Self::CRATES
            .iter()
            .find_map(|prefix| name.strip_prefix(prefix));
        stripped.filter(|_| library)
    }

    fn passed(function: &Function) -> bool {
        let raising = |name: &str| Self::PASSED.iter().any(|module| name.starts_with(module));
        Self::inner(function).is_some_and(raising)
    }

    fn thrown(function: &Function) -> bool {
        let library = !function.local && function.origin.is_none();
        let unwinding = Self::UNWINDING
            .iter()
            .any(|module| function.name.starts_with(module));
        Self::passed(function) || (library && unwinding)
    }

    fn known(function: &Function) -> Option<&'static str> {
        let name = Self::inner(function)?;
        let found = Self::WAYS.iter().find(|(way, _)| *way == name);
        found.map(|(_, kind)| *kind)
    }

    fn way<'f>(mut functions: impl Iterator<Item = &'f Function>) -> &'static str {
        functions
            .find_map(|function| match Self::known(function) {
                Some(kind) => Some(Some(kind)),
                None if Self::passed(function) => None,
                None => Some(None),
            })
            .flatten()
            .unwrap_or(Self::PANIC)
    }
}

struct Alarm {
    function: String,
    text: Option<String>,
    kind: &'static str,
    trace: Trace,
    located: bool,
    voiced: bool,
    place: u64,
}

struct Failure {
    function: String,
    fault: Fault,
    printed: Vec<u8>,
    stood: Box<Stood>,
}

impl Failure {
    const OPENING: &'static str = "panicked at ";

    fn kind(fault: &Fault) -> &'static str {
        match fault {
            Fault::Steps(_) => "steps",
            Fault::Depth(_) | Fault::Stack(_) => "stack",
            Fault::Memory(_) => "memory",
            Fault::Access(_) => "access",
            Fault::Division => "division",
            Fault::Panic(_) => Trace::PANIC,
            Fault::Abort => "abort",
            Fault::Unsupported(_) => "unsupported",
            Fault::Internal(_) | Fault::Unwind => "",
            Fault::Exit(_) => "exit",
            Fault::Outside(_) => "outside",
            Fault::Hidden(_) => "hidden",
            Fault::Waited(_) => "lock",
        }
    }

    fn parted(&self) -> Option<((&str, u32, u32), &str)> {
        let Fault::Panic(text) = &self.fault else {
            return None;
        };
        let (head, message) = text.strip_prefix(Self::OPENING)?.split_once(":\n")?;
        let (rest, column) = head.rsplit_once(':')?;
        let (file, line) = rest.rsplit_once(':')?;
        Some(((file, line.parse().ok()?, column.parse().ok()?), message))
    }

    fn message(&self) -> String {
        match (self.parted(), &self.stood.said) {
            (Some((_, message)), _) => message.to_owned(),
            (None, Some(said)) => said.clone(),
            (None, None) => self.fault.to_string(),
        }
    }

    fn place(&self) -> Option<(&str, u32, u32)> {
        let stood = || {
            let step = self.stood.trace.steps.iter().find(|step| step.line > 0)?;
            Some((step.file.as_str(), step.line, step.column))
        };
        let placed = self.parted().map(|(place, _)| place).or_else(stood);
        placed.filter(|_| self.stood.located)
    }

    fn trouble(&self) -> Trouble {
        match self.fault {
            Fault::Unsupported(_) | Fault::Outside(_) | Fault::Hidden(_) => Trouble::Unsupported,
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

struct Mistake {
    trouble: Trouble,
    kind: &'static str,
    message: String,
    function: String,
    place: Option<(String, u32, u32)>,
    trace: Trace,
    findings: Vec<Finding>,
}

impl Mistake {
    const HEADER: &'static str = "X-Rusterpret-Error-Kind";
    const RESPONSE: &'static str = "response";

    fn failed(failure: Failure) -> Option<Mistake> {
        if matches!(failure.fault, Fault::Internal(_) | Fault::Unwind) {
            return None;
        }
        Some(Mistake {
            trouble: failure.trouble(),
            kind: failure.stood.kind,
            message: failure.message(),
            place: failure
                .place()
                .map(|(file, line, column)| (file.to_owned(), line, column)),
            function: failure.function,
            trace: failure.stood.trace,
            findings: Vec::new(),
        })
    }

    fn answered(entry: &Entry, report: &str) -> Mistake {
        Mistake {
            trouble: Trouble::Runtime,
            kind: Self::RESPONSE,
            message: report.to_owned(),
            function: entry.name.clone(),
            place: None,
            trace: Trace::default(),
            findings: Vec::new(),
        }
    }

    fn rejected(trouble: Trouble, report: &str, notices: &Notices) -> Mistake {
        let first = notices
            .items
            .iter()
            .find(|notice| notice.level == "error")
            .filter(|_| trouble == Trouble::Diagnostic);
        Mistake {
            trouble,
            kind: trouble.name(),
            message: first.map_or_else(|| report.to_owned(), |notice| notice.message.clone()),
            function: String::new(),
            place: first
                .filter(|notice| !notice.file.is_empty())
                .map(|notice| {
                    (
                        notice.file.clone(),
                        notice.line as u32,
                        notice.column as u32,
                    )
                }),
            trace: Trace::default(),
            findings: match trouble {
                Trouble::Unsupported => notices.beyond.clone(),
                _ => Vec::new(),
            },
        }
    }

    fn json(
        &self,
        status: u16,
        version: Option<u64>,
        shown: &dyn Fn(&str) -> String,
        placed: &dyn Fn(&str) -> String,
    ) -> Json {
        let spot = |file: &str, line: u32, column: u32| {
            [
                (String::from("file"), Json::text(placed(file))),
                (String::from("line"), Json::whole(line)),
                (String::from("column"), Json::whole(column)),
            ]
        };
        let mut members = Vec::new();
        if let Some(version) = version {
            members.push((String::from("version"), Json::whole(version)));
        }
        members.extend([
            (String::from("class"), Json::text(self.trouble.name())),
            (String::from("kind"), Json::text(self.kind)),
            (String::from("status"), Json::whole(status)),
            (
                String::from("message"),
                Json::text(Notices::cut(shown(&self.message))),
            ),
        ]);
        if !self.function.is_empty() {
            members.push((
                String::from("function"),
                Json::text(Trace::named(&self.function)),
            ));
        }
        if let Some((file, line, column)) = &self.place {
            members.push((
                String::from("location"),
                Json::Object(spot(file, *line, *column).into()),
            ));
        }
        let steps = self.trace.steps.iter().map(|step| {
            let mut members = vec![(String::from("function"), Json::text(step.function.clone()))];
            if step.line > 0 {
                members.extend(spot(&step.file, step.line, step.column));
            }
            Json::Object(members)
        });
        members.extend([
            (String::from("trace"), Json::List(steps.collect())),
            (
                String::from("truncated"),
                Json::Flag(self.trace.omitted > 0),
            ),
            (String::from("omitted"), Json::whole(self.trace.omitted)),
        ]);
        if !self.findings.is_empty() {
            let found = self.findings.iter().map(|finding| {
                let mut members = vec![(
                    String::from("message"),
                    Json::text(Notices::cut(shown(&finding.text))),
                )];
                if let Some((line, column)) = finding.position {
                    members.extend([
                        (String::from("line"), Json::whole(line)),
                        (String::from("column"), Json::whole(column)),
                    ]);
                }
                Json::Object(members)
            });
            members.push((String::from("findings"), Json::List(found.collect())));
        }
        Json::Object(members)
    }
}

enum Input {
    Bytes(Vec<u8>),
    Text(String),
}

enum Answer {
    Number(String),
    Text(String),
    Page {
        status: u16,
        location: Option<String>,
        body: String,
    },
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
    at: u32,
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

enum Mishap {
    Code(i32),
    Outside(String),
    Hidden(String),
    Special(String),
    Flags(i32),
    Forever(String),
    Stalled(String, u64),
    Replaced(String),
    Unbound(PathBuf),
    Climbing(String),
}

impl From<i32> for Mishap {
    fn from(code: i32) -> Mishap {
        Mishap::Code(code)
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Platform {
    apple: bool,
    create: i32,
    exclusive: i32,
    truncate: i32,
    append: i32,
    nonblock: i32,
    directory: i32,
    nofollow: i32,
    noctty: i32,
    cloexec: i32,
    sync: i32,
    dsync: i32,
    temporary: i32,
    duplicate: i32,
    full_sync: i32,
    here: i32,
    unfollowed: i32,
    followed: i32,
    entry: (usize, usize, usize, usize),
    unsupported: i32,
    instants: (i64, i64),
}

impl Platform {
    const LINUX: Platform = Platform {
        apple: false,
        create: 0o100,
        exclusive: 0o200,
        truncate: 0o1000,
        append: 0o2000,
        nonblock: 0o4000,
        directory: 0o200000,
        nofollow: 0o400000,
        noctty: 0o400,
        cloexec: 0o2000000,
        sync: 0o4010000,
        dsync: 0o10000,
        temporary: 0o20000000,
        duplicate: 1030,
        full_sync: 0,
        here: -100,
        unfollowed: 0x100,
        followed: 0x400,
        entry: (280, 18, 19, 256),
        unsupported: 95,
        instants: ((1 << 30) - 1, (1 << 30) - 2),
    };
    const LINUX_ARM: Platform = Platform {
        directory: 0o40000,
        nofollow: 0o100000,
        ..Self::LINUX
    };
    const APPLE: Platform = Platform {
        apple: true,
        create: 0x200,
        exclusive: 0x800,
        truncate: 0x400,
        append: 0x8,
        nonblock: 0x4,
        directory: 0x100000,
        nofollow: 0x100,
        noctty: 0x20000,
        cloexec: 0x1000000,
        sync: 0x80,
        dsync: 0x400000,
        temporary: 0,
        duplicate: 67,
        full_sync: 51,
        here: -2,
        unfollowed: 0x20,
        followed: 0x40,
        entry: (1048, 20, 21, 1024),
        unsupported: 45,
        instants: (-1, -2),
    };
    const HOST: Platform = if cfg!(target_vendor = "apple") {
        Self::APPLE
    } else if cfg!(target_arch = "aarch64") {
        Self::LINUX_ARM
    } else {
        Self::LINUX
    };
    const ERRORS: [(i32, i32); 13] = [
        (11, 35),
        (35, 11),
        (36, 63),
        (37, 77),
        (38, 78),
        (39, 66),
        (40, 62),
        (75, 84),
        (84, 92),
        (95, 45),
        (110, 60),
        (116, 70),
        (122, 69),
    ];

    #[cfg(target_vendor = "apple")]
    fn created(times: fs::FileTimes, time: SystemTime) -> Result<fs::FileTimes, Mishap> {
        use std::os::darwin::fs::FileTimesExt;
        Ok(times.set_created(time))
    }

    #[cfg(not(target_vendor = "apple"))]
    fn created(_: fs::FileTimes, _: SystemTime) -> Result<fs::FileTimes, Mishap> {
        Err(Mishap::Code(Self::HOST.unsupported))
    }

    fn current() -> Platform {
        static CURRENT: std::sync::OnceLock<Platform> = std::sync::OnceLock::new();
        *CURRENT.get_or_init(|| Self::of(&Library::target()))
    }

    fn of(target: &str) -> Platform {
        if target.contains("-apple-") {
            Self::APPLE
        } else if target.starts_with("aarch64") {
            Self::LINUX_ARM
        } else {
            Self::LINUX
        }
    }

    fn bits(&self) -> [i32; 11] {
        [
            self.create,
            self.exclusive,
            self.truncate,
            self.append,
            self.nonblock,
            self.directory,
            self.nofollow,
            self.noctty,
            self.cloexec,
            self.sync,
            self.dsync,
        ]
    }

    fn opened(&self, flags: i32) -> Option<i32> {
        let host = Self::HOST;
        if *self == host {
            return Some(flags);
        }
        let mut pairs: Vec<(i32, i32)> = self.bits().into_iter().zip(host.bits()).collect();
        pairs.push((self.temporary, host.temporary));
        let mut left = flags;
        let mut found = 0;
        for (own, other) in pairs.into_iter().filter(|(own, _)| *own != 0) {
            if flags & own == own {
                if other == 0 {
                    return None;
                }
                left &= !own;
                found |= other;
            }
        }
        (left == 0).then_some(found)
    }

    fn errno(&self, code: i32) -> i32 {
        self.translated(code, self.apple)
    }

    fn key_width(&self) -> u8 {
        match self.apple {
            true => 8,
            false => 4,
        }
    }

    fn host_errno(&self, code: i32) -> i32 {
        self.translated(code, Self::HOST.apple)
    }

    fn translated(&self, code: i32, to_apple: bool) -> i32 {
        if self.apple == Self::HOST.apple {
            return code;
        }
        let pair = |(linux, apple): &(i32, i32)| match to_apple {
            true => (*linux == code).then_some(*apple),
            false => (*apple == code).then_some(*linux),
        };
        Self::ERRORS.iter().find_map(pair).unwrap_or(code)
    }
}

struct Opened {
    file: fs::File,
    place: PathBuf,
    reads: bool,
    writes: bool,
    appends: bool,
    description: u64,
}

struct Listed {
    name: Vec<u8>,
    inode: u64,
    kind: u8,
    number: u64,
}

#[derive(Clone, Copy, PartialEq)]
struct Removal {
    call: (usize, usize),
    depth: usize,
}

impl Removal {
    fn above(self) -> Removal {
        Removal {
            depth: self.depth - 1,
            ..self
        }
    }
}

struct Listing {
    handle: u64,
    stream: i32,
    removal: Option<Removal>,
    folder: Option<fs::Dir>,
    place: PathBuf,
    shown: PathBuf,
    dots: Vec<(&'static [u8], u64)>,
    rest: Option<fs::ReadDir>,
    count: u64,
}

struct Reach {
    folder: fs::Dir,
    within: PathBuf,
    name: std::ffi::OsString,
    slash: bool,
    place: PathBuf,
}

impl Reach {
    fn at(folder: fs::Dir, within: PathBuf, name: std::ffi::OsString) -> Reach {
        let place = match name.as_encoded_bytes() {
            b"." => within.clone(),
            b".." => within.parent().unwrap_or(&within).to_path_buf(),
            _ => within.join(&name),
        };
        Reach {
            folder,
            within,
            name,
            slash: false,
            place,
        }
    }

    fn slashed_folder(&self) -> Result<(), Mishap> {
        let found = self.folder.symlink_metadata(&self.name);
        match self.slash && found.is_ok_and(|data| !data.is_dir()) {
            true => Err(Mishap::Code(Files::NO_FOLDER)),
            false => Ok(()),
        }
    }

    fn slashed_new(&self) -> Result<(), Mishap> {
        match self.slash && Files::missing(self) {
            true => Err(Mishap::Code(Files::MISSING)),
            false => Ok(()),
        }
    }

    fn linked(&self) -> bool {
        self.folder
            .symlink_metadata(&self.name)
            .is_ok_and(|data| data.is_symlink())
    }

    fn beside(&self, name: &std::ffi::OsStr) -> Result<PathBuf, Mishap> {
        let unbound = || Mishap::Unbound(self.within.join(name));
        Files::beside(&self.folder, name).ok_or_else(unbound)
    }
}

enum Way {
    Outside(PathBuf),
    Inside(fs::Dir, PathBuf),
    Reached(Reach),
}

struct Walk<'f> {
    files: &'f Files,
    parts: Vec<std::ffi::OsString>,
    absolute: bool,
    climbed: bool,
    slash: bool,
    links: u32,
    follow: bool,
    loose: bool,
    shown: String,
}

impl<'f> Walk<'f> {
    const LOOSE: bool = cfg!(target_vendor = "apple");

    fn new(files: &'f Files, path: &[u8], follow: bool, shown: String) -> Walk<'f> {
        Walk {
            files,
            parts: Self::parts(path),
            absolute: path.first() == Some(&b'/'),
            climbed: false,
            slash: path.ends_with(b"/"),
            links: 0,
            follow,
            loose: false,
            shown,
        }
    }

    fn loosened(mut self, loose: bool) -> Walk<'f> {
        self.loose = loose;
        self
    }

    fn parts(path: &[u8]) -> Vec<std::ffi::OsString> {
        path.split(|byte| *byte == b'/')
            .filter(|part| !part.is_empty())
            .rev()
            .map(|part| Files::bytes(part).as_os_str().to_owned())
            .collect()
    }

    fn run(mut self, start: Way) -> Result<Reach, Mishap> {
        let mut way = match self.absolute {
            true => Way::Outside(PathBuf::from("/")),
            false => start,
        };
        loop {
            way = match way {
                Way::Outside(place) if place == self.files.folder => {
                    Way::Inside(self.files.root()?, place)
                }
                Way::Outside(place) => match self.parts.pop() {
                    Some(part) => Way::Outside(self.beyond(place, part)?),
                    None => return Err(Mishap::Outside(self.shown)),
                },
                Way::Inside(folder, within) => match self.parts.pop() {
                    Some(part) => self.step(folder, within, part)?,
                    None => Way::Reached(Reach::at(folder, within, ".".into())),
                },
                Way::Reached(reach) => return self.settled(reach),
            };
        }
    }

    fn beyond(&mut self, mut place: PathBuf, part: std::ffi::OsString) -> Result<PathBuf, Mishap> {
        match part.as_encoded_bytes() {
            b"." => {}
            b".." => {
                place = fs::canonicalize(&place).map_err(Files::failed)?;
                if !place.is_dir() {
                    return Err(Mishap::Code(Files::NO_FOLDER));
                }
                place.pop();
            }
            _ => place.push(part),
        }
        let folder = &self.files.folder;
        if let Ok(inner) = place.strip_prefix(folder)
            && !inner.as_os_str().is_empty()
        {
            let inner: Vec<std::ffi::OsString> = inner.iter().map(|part| part.to_owned()).collect();
            self.parts.extend(inner.into_iter().rev());
            place = folder.clone();
        }
        Ok(place)
    }

    fn step(
        &mut self,
        folder: fs::Dir,
        mut within: PathBuf,
        part: std::ffi::OsString,
    ) -> Result<Way, Mishap> {
        let last = self.parts.is_empty();
        match part.as_encoded_bytes() {
            b"." if last => Ok(Way::Reached(Reach::at(folder, within, part))),
            b"." => Ok(Way::Inside(folder, within)),
            b".." => {
                let own = folder.self_metadata().map_err(Files::failed)?;
                if Files::identity(&own) == self.files.root_identity()? {
                    let above = self.files.folder.parent().unwrap_or(Path::new("/"));
                    return Ok(Way::Outside(above.to_path_buf()));
                }
                self.climbed = true;
                if last {
                    return Ok(Way::Reached(Reach::at(folder, within, part)));
                }
                let above = folder
                    .open_dir_with("..", &Files::searched())
                    .map_err(Files::failed)?;
                within.pop();
                Ok(Way::Inside(above, within))
            }
            _ if last && !self.follow => Ok(Way::Reached(Reach::at(folder, within, part))),
            _ => self.entered(folder, within, part, last),
        }
    }

    fn entered(
        &mut self,
        folder: fs::Dir,
        mut within: PathBuf,
        part: std::ffi::OsString,
        last: bool,
    ) -> Result<Way, Mishap> {
        if !last {
            match folder.open_dir_with(&part, &Files::searched()) {
                Ok(next) => {
                    within.push(&part);
                    return Ok(Way::Inside(next, within));
                }
                Err(error)
                    if !matches!(error.raw_os_error(), Some(Files::LOOP | Files::NO_FOLDER)) =>
                {
                    return Err(Files::failed(error));
                }
                Err(_) => {}
            }
        }
        match folder.symlink_metadata(&part) {
            Ok(data) if data.is_symlink() => {
                self.links += 1;
                if self.links > Files::LINKS {
                    return Err(Mishap::Code(Files::LOOP));
                }
                let body = match Files::beside(&folder, &part) {
                    Some(bound) => fs::read_link(bound).map_err(Files::failed)?,
                    None => return Err(Mishap::Unbound(within.join(&part))),
                };
                let body = body.as_os_str().as_encoded_bytes();
                if body.is_empty() {
                    return Err(Mishap::Code(Files::MISSING));
                }
                self.slash |= last && body.ends_with(b"/");
                self.parts.extend(Self::parts(body));
                match body.first() == Some(&b'/') {
                    true => Ok(Way::Outside(PathBuf::from("/"))),
                    false => Ok(Way::Inside(folder, within)),
                }
            }
            Ok(_) if !last && self.loose => self.passed(folder, within, part),
            Ok(_) if !last => Err(Mishap::Code(Files::NO_FOLDER)),
            Err(error) if !last => Err(Files::failed(error)),
            _ => Ok(Way::Reached(Reach::at(folder, within, part))),
        }
    }

    fn passed(
        &mut self,
        folder: fs::Dir,
        within: PathBuf,
        part: std::ffi::OsString,
    ) -> Result<Way, Mishap> {
        while self.parts.last().is_some_and(|next| next == ".") {
            self.parts.pop();
        }
        match self.parts.last().map(|next| next.as_encoded_bytes()) {
            None => Ok(Way::Reached(Reach::at(folder, within, part))),
            Some(b"..") => {
                self.parts.pop();
                Ok(Way::Inside(folder, within))
            }
            Some(_) => Err(Mishap::Code(Files::NO_FOLDER)),
        }
    }

    fn settled(self, mut reach: Reach) -> Result<Reach, Mishap> {
        reach.slash = self.slash;
        if self.climbed && !self.files.beneath(&reach.folder)? {
            return Err(Mishap::Outside(self.shown));
        }
        let found = reach.folder.symlink_metadata(&reach.name);
        if self.follow
            && self.slash
            && !self.loose
            && found.as_ref().is_ok_and(|data| !data.is_dir())
        {
            return Err(Mishap::Code(Files::NO_FOLDER));
        }
        if !self.follow && found.is_ok_and(|data| data.is_symlink()) {
            let mut check = Walk::new(
                self.files,
                reach.name.as_encoded_bytes(),
                true,
                self.shown.clone(),
            );
            check.links = self.links;
            let folder = reach.folder.try_clone().map_err(Files::failed)?;
            match check.run(Way::Inside(folder, reach.within.clone())) {
                Ok(_) => return Ok(reach),
                Err(Mishap::Code(_)) => {}
                Err(refused) => return Err(refused),
            }
        }
        match self.files.admitted(&reach) {
            true => Ok(reach),
            false => Err(Mishap::Hidden(self.shown)),
        }
    }
}

struct Files {
    platform: Platform,
    folder: PathBuf,
    root: std::cell::OnceCell<(fs::Dir, (u64, u64))>,
    working: Option<(fs::Dir, PathBuf)>,
    walled: Option<Option<PathBuf>>,
    open: Vec<Option<Opened>>,
    listings: Vec<Listing>,
    held: Vec<(u64, bool)>,
    described: u64,
    patience: Duration,
    guarded: Option<Removal>,
    journal: Arc<Journal>,
    address: String,
}

impl Files {
    const BY_DESCRIPTOR: &'static str = "/proc/self/fd/";
    const BY_IDENTITY: &'static str = "/.vol/";
    const FIRST: i32 = 3;
    const MOST: usize = 1021;
    const MISSING: i32 = 2;
    const BAD: i32 = 9;
    const EXISTS: i32 = 17;
    const STAGED: &'static str = ".rusterpret-link-";
    const NO_FOLDER: i32 = 20;
    const IS_FOLDER: i32 = 21;
    const LOOP: i32 = if cfg!(target_vendor = "apple") {
        62
    } else {
        40
    };
    const LINKS: u32 = 40;
    const BLOCKED: i32 = if cfg!(target_vendor = "apple") {
        35
    } else {
        11
    };
    const FAULT: i32 = 14;
    const INVALID: i32 = 22;
    const MANY: i32 = 24;
    const RANGE: i32 = 34;
    const LONG: i32 = if cfg!(target_vendor = "apple") {
        63
    } else {
        36
    };
    const LONGEST: usize = 4096;
    const EMPTY: i32 = 0x1000;
    const LINK: i32 = 0x100;
    const ACCESS: i32 = 3;
    const MODE: u32 = 0o666;
    const PERMISSIONS: u32 = 0o7777;
    const CLONED: u32 = 0o1777;
    const SHARED: i32 = 1;
    const EXCLUSIVE: i32 = 2;
    const NOW: i32 = 4;
    const UNLOCK: i32 = 8;
    const FLAGS: i32 = 1;
    const SET_FLAGS: i32 = 2;
    const CLOSE_ON_EXEC: u64 = 1;
    const CHUNK: u64 = 1 << 20;
    const PAUSE: Duration = Duration::from_millis(1);
    const LONGEST_PAUSE: Duration = Duration::from_millis(16);
    const COPY_STAT: u32 = 1 << 1;
    const COPY_DATA: u32 = 1 << 3;
    const COPY_KNOWN: u32 = 0xf;
    const FOLDER_MODE: u32 = 0o777;
    const SLASH_FOLLOWS: bool = cfg!(target_vendor = "apple");
    const SEARCH: i32 = if cfg!(target_vendor = "apple") {
        0x4000_0000
    } else {
        0o1000_0000
    };

    fn new(
        folder: &Path,
        walled: Option<Option<PathBuf>>,
        journal: Arc<Journal>,
        address: &str,
        patience: Duration,
    ) -> Files {
        Files {
            platform: Platform::current(),
            folder: folder.to_path_buf(),
            root: std::cell::OnceCell::new(),
            working: None,
            walled,
            open: Vec::new(),
            listings: Vec::new(),
            held: Vec::new(),
            described: 0,
            patience,
            guarded: None,
            journal,
            address: address.to_owned(),
        }
    }

    fn code(error: &io::Error) -> i32 {
        error.raw_os_error().unwrap_or(Self::INVALID)
    }

    fn done(result: io::Result<()>) -> Result<u64, Mishap> {
        result
            .map(|()| 0)
            .map_err(|error| Mishap::Code(Self::code(&error)))
    }

    fn failed(error: io::Error) -> Mishap {
        Mishap::Code(Self::code(&error))
    }

    fn bytes(path: &[u8]) -> &Path {
        use std::os::unix::ffi::OsStrExt;
        Path::new(std::ffi::OsStr::from_bytes(path))
    }

    fn searched() -> fs::OpenOptions {
        use std::os::unix::fs::OpenOptionsExt;
        let mut options = fs::OpenOptions::new();
        options
            .read(true)
            .custom_flags(Self::SEARCH | Platform::HOST.nofollow);
        options
    }

    fn opened_root(&self) -> Result<&(fs::Dir, (u64, u64)), Mishap> {
        if let Some(root) = self.root.get() {
            return Ok(root);
        }
        let folder = fs::Dir::open_with(&self.folder, &Self::searched()).map_err(Self::failed)?;
        let own = Self::identity(&folder.self_metadata().map_err(Self::failed)?);
        Ok(self.root.get_or_init(|| (folder, own)))
    }

    fn root(&self) -> Result<fs::Dir, Mishap> {
        self.opened_root()?.0.try_clone().map_err(Self::failed)
    }

    fn root_identity(&self) -> Result<(u64, u64), Mishap> {
        Ok(self.opened_root()?.1)
    }

    fn identity(data: &fs::Metadata) -> (u64, u64) {
        use std::os::unix::fs::MetadataExt;
        (data.dev(), data.ino())
    }

    fn beside(folder: &fs::Dir, name: &std::ffi::OsStr) -> Option<PathBuf> {
        use std::os::fd::AsRawFd;
        let own = folder
            .self_metadata()
            .ok()
            .map(|data| Self::identity(&data));
        let ways = own.map(|(device, inode)| {
            [
                format!("{}{}", Self::BY_DESCRIPTOR, folder.as_raw_fd()),
                format!("{}{device}/{inode}", Self::BY_IDENTITY),
            ]
        });
        let bound = ways
            .into_iter()
            .flatten()
            .find(|way| fs::metadata(way).is_ok_and(|data| Some(Self::identity(&data)) == own));
        bound.map(|way| Path::new(&way).join(name))
    }

    fn reach(&self, at: i32, path: &[u8], follow: bool) -> Result<Reach, Mishap> {
        self.walked(at, path, follow, false)
    }

    fn walked(&self, at: i32, path: &[u8], follow: bool, loose: bool) -> Result<Reach, Mishap> {
        use std::os::fd::OwnedFd;
        if path.is_empty() {
            return Err(Mishap::Code(Self::MISSING));
        }
        if path.len() >= Self::LONGEST {
            return Err(Mishap::Code(Self::LONG));
        }
        let here = at == self.platform.here;
        let start = match (path.first() == Some(&b'/'), here, &self.working) {
            (true, ..) | (false, true, None) => Way::Outside(self.folder.clone()),
            (false, true, Some((folder, place))) => {
                let copy = folder.try_clone().map_err(Self::failed)?;
                Way::Inside(copy, place.clone())
            }
            (false, false, _) => {
                let opened = self.opened(at)?;
                let copy = opened.file.try_clone().map_err(Self::failed)?;
                Way::Inside(fs::Dir::from(OwnedFd::from(copy)), opened.place.clone())
            }
        };
        let shown = match &start {
            Way::Inside(_, place) => self.shown(&place.join(Self::bytes(path))),
            _ => String::from_utf8_lossy(path).into_owned(),
        };
        let reach = Walk::new(self, path, follow, shown.clone())
            .loosened(loose)
            .run(start)?;
        Gate::pass("checked", &shown);
        Ok(reach)
    }

    fn named(&self, at: i32, path: &[u8]) -> Result<Reach, Mishap> {
        self.reach(at, path, Self::SLASH_FOLLOWS && path.ends_with(b"/"))
    }

    fn parent(&self, path: &[u8]) -> Result<Reach, Mishap> {
        let shown = String::from_utf8_lossy(path).into_owned();
        let (folder, within, name) = match path.iter().rposition(|byte| *byte == b'/') {
            None => (self.root()?, self.folder.clone(), path),
            Some(at) => {
                let inner = [&path[..at], b"/."].concat();
                let reached = Walk::new(self, &inner, true, shown.clone())
                    .run(Way::Outside(self.folder.clone()))?;
                (reached.folder, reached.within, &path[at + 1..])
            }
        };
        let reach = Reach::at(folder, within, Self::bytes(name).as_os_str().to_owned());
        if !self.admitted(&reach) {
            return Err(Mishap::Hidden(shown));
        }
        Gate::pass("checked", &shown);
        Ok(reach)
    }

    fn dangles(&self, path: &[u8]) -> bool {
        let here = self.platform.here;
        let ends = path.iter().enumerate().filter(|(_, byte)| **byte == b'/');
        let mut ends = ends.map(|(end, _)| end).chain([path.len()]);
        ends.any(|end| {
            let Ok(reach) = self.reach(here, &path[..end], false) else {
                return false;
            };
            reach.linked()
                && match self.reach(here, &path[..end], true) {
                    Ok(followed) => Self::missing(&followed),
                    Err(Mishap::Code(_)) => true,
                    Err(_) => false,
                }
        })
    }

    fn barred(&self, path: &[u8]) -> bool {
        let reached = self.reach(self.platform.here, path, false);
        matches!(reached, Err(Mishap::Outside(_) | Mishap::Hidden(_))) || self.dangles(path)
    }

    fn made(&self, path: &[u8]) -> Result<(), Mishap> {
        let here = self.platform.here;
        let ends: Vec<usize> = path
            .iter()
            .enumerate()
            .filter(|(_, byte)| **byte == b'/')
            .map(|(end, _)| end)
            .collect();
        for (index, &end) in ends.iter().enumerate() {
            let blocked = match index + 1 == ends.len() {
                true => Mishap::Code(Self::EXISTS),
                false => Mishap::Code(Self::NO_FOLDER),
            };
            let reach = self.reach(here, &path[..end], false)?;
            match reach.folder.symlink_metadata(&reach.name) {
                Ok(data) if data.is_dir() => {}
                Ok(data) if data.is_symlink() => {
                    let followed = self.reach(here, &path[..end], true)?;
                    let found = followed.folder.symlink_metadata(&followed.name);
                    if !found.is_ok_and(|data| data.is_dir()) {
                        return Err(blocked);
                    }
                }
                Ok(_) => return Err(blocked),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    match reach.folder.create_dir(&reach.name) {
                        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => {
                            return Err(Self::failed(error));
                        }
                        _ => {}
                    }
                }
                Err(error) => return Err(Self::failed(error)),
            }
        }
        Ok(())
    }

    fn holder(folder: &Path, file: &Path) -> io::Result<(fs::Dir, std::ffi::OsString)> {
        let unknown = || io::Error::from(io::ErrorKind::NotFound);
        let inner = file.strip_prefix(folder).map_err(|_| unknown())?;
        Gate::read(inner);
        let mut parts: Vec<&std::ffi::OsStr> = inner.iter().collect();
        let name = parts.pop().ok_or_else(unknown)?.to_owned();
        let mut at = fs::Dir::open_with(folder, &Self::searched())?;
        for part in parts {
            at = at.open_dir_with(part, &Self::searched())?;
        }
        Ok((at, name))
    }

    fn bound(folder: &Path, file: &Path) -> io::Result<fs::File> {
        let (at, name) = Self::holder(folder, file)?;
        at.open_file_with(&name, &Self::unfollowed(false))
    }

    fn stat(folder: &Path, file: &Path) -> io::Result<fs::Metadata> {
        let (at, name) = Self::holder(folder, file)?;
        at.symlink_metadata(&name)
    }

    fn text(folder: &Path, file: &Path) -> io::Result<String> {
        let mut text = String::new();
        Self::bound(folder, file)?.read_to_string(&mut text)?;
        Ok(text)
    }

    fn unfollowed(write: bool) -> fs::OpenOptions {
        use std::os::unix::fs::OpenOptionsExt;
        let mut options = fs::OpenOptions::new();
        options
            .read(!write)
            .write(write)
            .create(write)
            .truncate(write)
            .custom_flags(Platform::HOST.nofollow | Platform::HOST.nonblock);
        options
    }

    fn missing(reach: &Reach) -> bool {
        let found = reach.folder.symlink_metadata(&reach.name);
        found.is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
    }

    fn followed<T>(
        &self,
        at: i32,
        path: &[u8],
        follow: bool,
        act: impl Fn(&Reach) -> Result<T, Mishap>,
    ) -> Result<T, Mishap> {
        self.retried(at, path, follow, false, act)
    }

    fn retried<T>(
        &self,
        at: i32,
        path: &[u8],
        follow: bool,
        loose: bool,
        act: impl Fn(&Reach) -> Result<T, Mishap>,
    ) -> Result<T, Mishap> {
        let mut tries = 0;
        loop {
            let reach = self.walked(at, path, follow, loose)?;
            let result = act(&reach);
            tries += 1;
            if result.is_ok() || !follow || tries > Self::LINKS || !reach.linked() {
                return result;
            }
        }
    }

    fn beneath(&self, folder: &fs::Dir) -> Result<bool, Mishap> {
        let root = self.root_identity()?;
        let mut current = folder.try_clone().map_err(Self::failed)?;
        let mut own = Self::identity(&current.self_metadata().map_err(Self::failed)?);
        for _ in 0..Self::LONGEST {
            if own == root {
                return Ok(true);
            }
            let above = current
                .open_dir_with("..", &Self::searched())
                .map_err(Self::failed)?;
            let next = Self::identity(&above.self_metadata().map_err(Self::failed)?);
            if next == own {
                return Ok(false);
            }
            (current, own) = (above, next);
        }
        Ok(false)
    }

    fn admitted(&self, reach: &Reach) -> bool {
        match &self.walled {
            None => true,
            Some(None) => reach.place.strip_prefix(&self.folder).is_ok_and(|inner| {
                inner
                    .iter()
                    .all(|part| !Dot::leads(part.as_encoded_bytes()))
            }),
            Some(Some(only)) => {
                let own = reach.folder.symlink_metadata(&reach.name);
                let served = fs::metadata(only);
                matches!((own, served), (Ok(own), Ok(served)) if Self::identity(&own) == Self::identity(&served))
            }
        }
    }

    fn described_at(&self, at: i32, path: &[u8], follow: bool) -> Result<fs::Metadata, Mishap> {
        let follow = follow || path.ends_with(b"/");
        self.followed(at, path, follow, |reach| {
            match reach.folder.symlink_metadata(&reach.name) {
                Ok(data) if follow && data.is_symlink() => Err(Mishap::Code(Self::LOOP)),
                found => found.map_err(Self::failed),
            }
        })
    }

    fn walk(start: &Path) -> Result<PathBuf, Mishap> {
        let mut reached = PathBuf::new();
        for part in start.components() {
            match part {
                std::path::Component::ParentDir => {
                    reached = fs::canonicalize(&reached).map_err(Self::failed)?;
                    if !reached.is_dir() {
                        return Err(Mishap::Code(Self::NO_FOLDER));
                    }
                    reached.pop();
                }
                std::path::Component::CurDir => {}
                other => reached.push(other),
            }
        }
        Ok(reached)
    }

    fn described(&mut self) -> u64 {
        self.described += 1;
        self.described
    }

    fn keep(&mut self, opened: Opened, from: usize) -> Result<u64, Mishap> {
        let free = (from..Self::MOST)
            .find(|index| self.open.get(*index).is_none_or(Option::is_none))
            .ok_or(Self::MANY)?;
        if free >= self.open.len() {
            self.open.resize_with(free + 1, || None);
        }
        self.open[free] = Some(opened);
        Ok(free as u64 + Self::FIRST as u64)
    }

    fn slot(stream: i32) -> Result<usize, i32> {
        let index = stream.checked_sub(Self::FIRST).ok_or(Self::BAD)?;
        usize::try_from(index).map_err(|_| Self::BAD)
    }

    fn opened(&self, stream: i32) -> Result<&Opened, i32> {
        self.open
            .get(Self::slot(stream)?)
            .and_then(Option::as_ref)
            .ok_or(Self::BAD)
    }

    fn file(&self, stream: i32) -> Result<&fs::File, i32> {
        self.opened(stream).map(|opened| &opened.file)
    }

    fn open(&mut self, path: &[u8], flags: i32, mode: u32) -> Result<u64, Mishap> {
        use std::os::unix::fs::OpenOptionsExt;
        let shown = String::from_utf8_lossy(path).into_owned();
        let access = flags & Self::ACCESS;
        let host = self
            .platform
            .opened(flags & !Self::ACCESS)
            .ok_or(Mishap::Flags(flags))?;
        let mode = match flags & (self.platform.create | self.platform.temporary) {
            0 => Self::MODE,
            _ => mode & Self::PERMISSIONS,
        };
        let slash = path.ends_with(b"/");
        let created = slash && flags & self.platform.create != 0;
        if created && !Self::SLASH_FOLLOWS {
            return Err(Mishap::Code(Self::IS_FOLDER));
        }
        let fresh = self.platform.create | self.platform.exclusive;
        let follow = flags & self.platform.nofollow == 0 && flags & fresh != fresh;
        let folder = match slash {
            true => Platform::HOST.directory,
            false => 0,
        };
        let mut options = fs::OpenOptions::new();
        options
            .read(access != 1)
            .write(access != 0)
            .custom_flags(host | folder | Platform::HOST.nofollow)
            .mode(mode);
        let (file, place) = self.followed(self.platform.here, path, follow, |reach| {
            if let Ok(data) = reach.folder.symlink_metadata(&reach.name)
                && !data.is_file()
                && !data.is_dir()
                && !data.is_symlink()
            {
                return Err(Mishap::Special(shown.clone()));
            }
            if created && Self::missing(reach) {
                return Err(Mishap::Code(Self::MISSING));
            }
            let file = reach
                .folder
                .open_file_with(&reach.name, &options)
                .map_err(Self::failed)?;
            Ok((file, reach.place.clone()))
        })?;
        let opened = Opened {
            file,
            place,
            reads: access != 1,
            writes: access != 0,
            appends: flags & self.platform.append != 0,
            description: self.described(),
        };
        self.keep(opened, 0)
    }

    fn close(&mut self, stream: i32) -> Result<u64, Mishap> {
        let description = self.opened(stream)?.description;
        self.open[Self::slot(stream)?] = None;
        let shared = self.open.iter().flatten();
        if !shared
            .into_iter()
            .any(|other| other.description == description)
        {
            self.held.retain(|(holder, _)| *holder != description);
        }
        Ok(0)
    }

    fn read(&self, stream: i32, into: &mut [u8]) -> Result<u64, Mishap> {
        let mut file = self.file(stream)?;
        file.read(into)
            .map(|count| count as u64)
            .map_err(Self::failed)
    }

    fn write(&self, stream: i32, from: &[u8]) -> Result<u64, Mishap> {
        let mut file = self.file(stream)?;
        file.write(from)
            .map(|count| count as u64)
            .map_err(Self::failed)
    }

    fn sync(&self, stream: i32) -> Result<u64, Mishap> {
        Self::done(self.file(stream)?.sync_all())
    }

    fn tried(file: &fs::File, exclusive: bool) -> Result<bool, Mishap> {
        let result = match exclusive {
            true => file.try_lock(),
            false => file.try_lock_shared(),
        };
        match result {
            Ok(()) => Ok(true),
            Err(fs::TryLockError::WouldBlock) => Ok(false),
            Err(fs::TryLockError::Error(error)) => Err(Self::failed(error)),
        }
    }

    fn shown(&self, place: &Path) -> String {
        place
            .strip_prefix(&self.folder)
            .unwrap_or(place)
            .display()
            .to_string()
    }

    fn deadlocked(&self, opened: &Opened, exclusive: bool) -> bool {
        use std::os::unix::fs::MetadataExt;
        let Ok(own) = opened.file.metadata() else {
            return false;
        };
        self.held.iter().any(|(holder, held)| {
            *holder != opened.description
                && (exclusive || *held)
                && self.open.iter().flatten().any(|other| {
                    other.description == *holder
                        && other
                            .file
                            .metadata()
                            .is_ok_and(|data| data.dev() == own.dev() && data.ino() == own.ino())
                })
        })
    }

    fn waited(&self, opened: &Opened, exclusive: bool) -> Result<(), Mishap> {
        if Self::tried(&opened.file, exclusive)? {
            return Ok(());
        }
        if self.deadlocked(opened, exclusive) {
            return Err(Mishap::Forever(self.shown(&opened.place)));
        }
        self.journal
            .note(format!("{} waits for a file lock", self.address));
        let deadline = Instant::now() + self.patience;
        let mut pause = Self::PAUSE;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                self.journal.note(format!(
                    "{} gave up waiting for a file lock after {}",
                    self.address,
                    Limits::seconds(self.patience.as_secs())
                ));
                let shown = self.shown(&opened.place);
                return Err(Mishap::Stalled(shown, self.patience.as_secs()));
            }
            thread::sleep(pause.min(left));
            pause = (pause * 2).min(Self::LONGEST_PAUSE);
            if Self::tried(&opened.file, exclusive)? {
                return Ok(());
            }
        }
    }

    fn lock(&mut self, stream: i32, operation: i32) -> Result<u64, Mishap> {
        let opened = self.opened(stream)?;
        let description = opened.description;
        let exclusive = match operation & !Self::NOW {
            Self::SHARED => false,
            Self::EXCLUSIVE => true,
            Self::UNLOCK => {
                opened.file.unlock().map_err(Self::failed)?;
                self.held.retain(|(holder, _)| *holder != description);
                return Ok(0);
            }
            _ => return Err(Mishap::Code(Self::INVALID)),
        };
        match operation & Self::NOW != 0 {
            true if !Self::tried(&opened.file, exclusive)? => {
                return Err(Mishap::Code(Self::BLOCKED));
            }
            true => {}
            false => self.waited(opened, exclusive)?,
        }
        self.held.retain(|(holder, _)| *holder != description);
        self.held.push((description, exclusive));
        Ok(0)
    }

    fn seek(&self, stream: i32, offset: i64, whence: i32) -> Result<u64, Mishap> {
        let to = match whence {
            0 => SeekFrom::Start(u64::try_from(offset).map_err(|_| Self::INVALID)?),
            1 => SeekFrom::Current(offset),
            2 => SeekFrom::End(offset),
            _ => return Err(Mishap::Code(Self::INVALID)),
        };
        let mut file = self.file(stream)?;
        file.seek(to).map_err(Self::failed)
    }

    fn truncate(&self, stream: i32, length: i64) -> Result<u64, Mishap> {
        let length = u64::try_from(length).map_err(|_| Self::INVALID)?;
        Self::done(self.file(stream)?.set_len(length))
    }

    fn status(&self, at: i32, path: &[u8], flags: i32) -> Result<fs::Metadata, Mishap> {
        if path.is_empty() && flags & Self::EMPTY != 0 {
            return self.file(at)?.metadata().map_err(Self::failed);
        }
        self.described_at(at, path, flags & Self::LINK == 0)
    }

    fn make_folder(&self, path: &[u8], mode: u32) -> Result<u64, Mishap> {
        use std::os::unix::fs::DirBuilderExt;
        let mode = mode & Self::PERMISSIONS;
        let reach = self.named(self.platform.here, path)?;
        Self::done(match mode == Self::FOLDER_MODE {
            true => reach.folder.create_dir(&reach.name),
            false => fs::DirBuilder::new()
                .mode(mode)
                .create(reach.beside(&reach.name)?),
        })
    }

    fn inspect(&self, at: i32, path: &[u8], follow: bool) -> Result<fs::Metadata, Mishap> {
        self.described_at(at, path, follow)
    }

    fn inspect_open(&self, stream: i32) -> Result<fs::Metadata, Mishap> {
        self.file(stream)?.metadata().map_err(Self::failed)
    }

    fn announced(&self, kind: &str, path: &[u8]) {
        if self.guarded.is_some() {
            Gate::pass(kind, &String::from_utf8_lossy(path));
        }
    }

    fn bound_folder(
        &self,
        path: &[u8],
        removal: Removal,
    ) -> Result<(&fs::Dir, std::ffi::OsString), Mishap> {
        let shown = || Mishap::Replaced(String::from_utf8_lossy(path).into_owned());
        let (index, name, _) = self.parented(path, removal).ok_or_else(shown)?;
        let folder = self.listings[index].folder.as_ref().ok_or_else(shown)?;
        Ok((folder, name))
    }

    fn remove_folder(&self, path: &[u8]) -> Result<u64, Mishap> {
        self.announced("rmdir", path);
        match self.guarded {
            Some(removal) if removal.depth > 1 => {
                let (folder, name) = self.bound_folder(path, removal.above())?;
                Self::done(folder.remove_dir(name))
            }
            _ => {
                let reach = self.named(self.platform.here, path)?;
                reach.slashed_folder()?;
                Self::done(reach.folder.remove_dir(&reach.name))
            }
        }
    }

    fn remove_file(&self, path: &[u8]) -> Result<u64, Mishap> {
        self.announced("unlink", path);
        match self.guarded {
            Some(removal) => {
                let (folder, name) = self.bound_folder(path, removal)?;
                Self::done(folder.remove_file(name))
            }
            None => {
                let reach = self.named(self.platform.here, path)?;
                reach.slashed_folder()?;
                Self::done(reach.folder.remove_file(&reach.name))
            }
        }
    }

    fn rename(&self, from: &[u8], to: &[u8]) -> Result<u64, Mishap> {
        let mut source = self.named(self.platform.here, from)?;
        let target = self.named(self.platform.here, to)?;
        let plain = source
            .folder
            .symlink_metadata(&source.name)
            .is_ok_and(|data| !data.is_dir());
        match Self::SLASH_FOLLOWS {
            true if target.slash && plain && Self::missing(&target) => {
                return Err(Mishap::Code(Self::MISSING));
            }
            true => {}
            false => {
                source.slash |= target.slash;
                source.slashed_folder()?;
            }
        }
        Self::done(
            source
                .folder
                .rename(&source.name, &target.folder, &target.name),
        )
    }

    fn control(&mut self, stream: i32, command: i32, argument: i32) -> Option<Result<u64, Mishap>> {
        let standard = (0..Self::FIRST).contains(&stream);
        let (duplicate, full_sync) = (self.platform.duplicate, self.platform.full_sync);
        match command {
            Self::FLAGS if standard => Some(Ok(0)),
            Self::SET_FLAGS if standard => Some(Ok(0)),
            Self::FLAGS => Some(
                self.file(stream)
                    .map(|_| Self::CLOSE_ON_EXEC)
                    .map_err(Mishap::Code),
            ),
            Self::SET_FLAGS => Some(self.file(stream).map(|_| 0).map_err(Mishap::Code)),
            _ if command == duplicate => Some(self.duplicate(stream, argument)),
            _ if command == full_sync && full_sync != 0 => Some(self.sync(stream)),
            _ => None,
        }
    }

    fn duplicate(&mut self, stream: i32, lowest: i32) -> Result<u64, Mishap> {
        let original = self.opened(stream)?;
        let copy = Opened {
            file: original.file.try_clone().map_err(Self::failed)?,
            place: original.place.clone(),
            reads: original.reads,
            writes: original.writes,
            appends: original.appends,
            description: original.description,
        };
        let from = Self::slot(lowest.max(Self::FIRST))?;
        self.keep(copy, from)
    }

    fn parented(
        &self,
        path: &[u8],
        removal: Removal,
    ) -> Option<(usize, std::ffi::OsString, PathBuf)> {
        let joined = Self::walk(&self.here().join(Self::bytes(path))).ok()?;
        let name = joined.file_name()?.to_owned();
        let parent = joined.parent()?;
        let index = self.listings.iter().rposition(|listing| {
            listing.removal == Some(removal) && listing.folder.is_some() && listing.place == parent
        })?;
        Some((index, name, joined))
    }

    fn descended(&self, index: usize, name: &std::ffi::OsStr) -> Result<Option<fs::Dir>, Mishap> {
        use std::os::unix::fs::OpenOptionsExt;
        let Some(parent) = &self.listings[index].folder else {
            return Err(Mishap::Code(Self::BAD));
        };
        let mut options = fs::OpenOptions::new();
        options.read(true).custom_flags(Platform::HOST.nofollow);
        match parent.open_dir_with(name, &options) {
            Ok(folder) => Ok(Some(folder)),
            Err(error) if matches!(error.raw_os_error(), Some(Self::LOOP | Self::NO_FOLDER)) => {
                parent.remove_file(name).map_err(Self::failed)?;
                Ok(None)
            }
            Err(error) => Err(Self::failed(error)),
        }
    }

    fn opened_folder(&self, path: &[u8]) -> Result<(fs::Dir, PathBuf), Mishap> {
        use std::os::unix::fs::OpenOptionsExt;
        let mut options = fs::OpenOptions::new();
        options.read(true).custom_flags(Platform::HOST.nofollow);
        let here = self.platform.here;
        let (folder, place) = self.followed(here, path, self.guarded.is_none(), |reach| {
            let folder = reach
                .folder
                .open_dir_with(&reach.name, &options)
                .map_err(Self::failed)?;
            Ok((folder, reach.place.clone()))
        })?;
        match self.guarded {
            Some(_) => Ok((folder, Self::walk(&self.here().join(Self::bytes(path)))?)),
            None => Ok((folder, place)),
        }
    }

    fn entries(&self, folder: &fs::Dir, place: &Path) -> Result<fs::ReadDir, Mishap> {
        use std::os::fd::AsRawFd;
        let own = folder.self_metadata().map_err(Self::failed)?;
        let (device, inode) = Self::identity(&own);
        let through = [
            format!("{}{}", Self::BY_DESCRIPTOR, folder.as_raw_fd()),
            format!("{}{device}/{inode}", Self::BY_IDENTITY),
        ];
        let rest = match through.iter().find_map(|path| fs::read_dir(path).ok()) {
            Some(rest) => rest,
            None => fs::read_dir(place).map_err(Self::failed)?,
        };
        let listed = rest.dir().and_then(|listed| listed.self_metadata());
        match listed.is_ok_and(|listed| Self::identity(&listed) == Self::identity(&own)) {
            true => Ok(rest),
            false => Err(Mishap::Replaced(self.shown(place))),
        }
    }

    fn list(&mut self, path: &[u8], handle: u64) -> Result<u64, Mishap> {
        use std::os::fd::OwnedFd;
        use std::os::unix::fs::MetadataExt;
        let shown = Self::bytes(path).to_path_buf();
        Gate::pass("folder", &shown.display().to_string());
        let (folder, place, parent) = match self.guarded {
            Some(removal) if removal.depth > 1 => {
                let (index, name, place) = self
                    .parented(path, removal.above())
                    .ok_or_else(|| Mishap::Replaced(shown.display().to_string()))?;
                (self.descended(index, &name)?, place, index)
            }
            _ => {
                if let Some(removal) = self.guarded {
                    let stale = self.listings.iter_mut().filter(|listing| {
                        listing
                            .removal
                            .is_some_and(|other| other.call == removal.call)
                    });
                    stale.for_each(|listing| listing.removal = None);
                }
                let (folder, place) = self.opened_folder(path)?;
                (Some(folder), place, 0)
            }
        };
        let (rest, dots, file) = match &folder {
            Some(folder) => {
                let rest = self.entries(folder, &place)?;
                let copy = folder.try_clone().map_err(Self::failed)?;
                let own = folder.self_metadata().map_err(Self::failed)?.ino();
                let above = folder.symlink_metadata("..").map_or(own, |data| data.ino());
                let dots = vec![(&b".."[..], above), (&b"."[..], own)];
                (Some(rest), dots, fs::File::from(OwnedFd::from(copy)))
            }
            None => {
                let stream = self.listings[parent].stream;
                let copy = self.file(stream)?.try_clone().map_err(Self::failed)?;
                (None, Vec::new(), copy)
            }
        };
        let opened = Opened {
            file,
            place: place.clone(),
            reads: true,
            writes: false,
            appends: false,
            description: self.described(),
        };
        let stream = self.keep(opened, 0)?;
        self.listings.push(Listing {
            handle,
            stream: stream as i32,
            removal: self.guarded,
            folder,
            place,
            shown,
            dots,
            rest,
            count: 0,
        });
        Ok(handle)
    }

    fn kind(kind: fs::FileType) -> u8 {
        use std::os::unix::fs::FileTypeExt;
        let kinds = [
            (kind.is_fifo(), 1),
            (kind.is_char_device(), 2),
            (kind.is_dir(), 4),
            (kind.is_block_device(), 6),
            (kind.is_file(), 8),
            (kind.is_symlink(), 10),
            (kind.is_socket(), 12),
        ];
        kinds
            .iter()
            .find(|(found, _)| *found)
            .map_or(0, |(_, code)| *code)
    }

    fn visible(&self, listing: &Listing, name: &std::ffi::OsStr) -> Result<(), Mishap> {
        let shown = listing.shown.join(name);
        let shown = shown.strip_prefix(".").unwrap_or(&shown);
        let shown = shown.display().to_string();
        let Some(folder) = &listing.folder else {
            return Err(Mishap::Hidden(shown));
        };
        let folder = folder.try_clone().map_err(Self::failed)?;
        let start = Way::Inside(folder, listing.place.clone());
        match Walk::new(self, name.as_encoded_bytes(), true, shown.clone()).run(start) {
            Ok(_) => Ok(()),
            Err(_) => Err(Mishap::Hidden(shown)),
        }
    }

    fn entry(&mut self, handle: u64) -> Result<Option<Listed>, Mishap> {
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::DirEntryExt;
        let index = self
            .listings
            .iter()
            .position(|listing| listing.handle == handle)
            .ok_or(Mishap::Code(Self::BAD))?;
        let listing = &mut self.listings[index];
        listing.count += 1;
        if let Some((name, inode)) = listing.dots.pop() {
            return Ok(Some(Listed {
                name: name.to_vec(),
                inode,
                kind: 4,
                number: listing.count,
            }));
        }
        let Some(found) = listing.rest.as_mut().and_then(Iterator::next) else {
            return Ok(None);
        };
        let found = found.map_err(Self::failed)?;
        let (name, number) = (found.file_name(), listing.count);
        if matches!(self.walled, Some(None)) {
            self.visible(&self.listings[index], &name)?;
        }
        let kind = found.file_type().map_or(0, Self::kind);
        Ok(Some(Listed {
            name: name.as_bytes().to_vec(),
            inode: found.ino(),
            kind,
            number,
        }))
    }

    fn unlist(&mut self, handle: u64) -> Result<u64, Mishap> {
        let index = self
            .listings
            .iter()
            .position(|listing| listing.handle == handle)
            .ok_or(Mishap::Code(Self::BAD))?;
        let listing = self.listings.remove(index);
        self.close(listing.stream)
    }

    fn stream(&self, handle: u64) -> Result<u64, Mishap> {
        self.listings
            .iter()
            .find(|listing| listing.handle == handle)
            .map(|listing| listing.stream as u64)
            .ok_or(Mishap::Code(Self::BAD))
    }

    fn real(&self, path: &[u8]) -> Result<Vec<u8>, Mishap> {
        use std::os::unix::ffi::OsStringExt;
        let here = self.platform.here;
        let (place, own) = self.retried(here, path, true, Walk::LOOSE, |reach| {
            match reach.folder.symlink_metadata(&reach.name) {
                Ok(data) if data.is_symlink() => Err(Mishap::Code(Self::LOOP)),
                Ok(data) => Ok((reach.place.clone(), Self::identity(&data))),
                Err(error) => Err(Self::failed(error)),
            }
        })?;
        let real = fs::canonicalize(&place).ok().filter(|real| {
            real.starts_with(&self.folder)
                && fs::symlink_metadata(real).is_ok_and(|data| Self::identity(&data) == own)
        });
        Ok(real.unwrap_or(place).into_os_string().into_vec())
    }

    fn here(&self) -> &Path {
        self.working
            .as_ref()
            .map_or(&self.folder, |(_, place)| place)
    }

    fn working(&self) -> Vec<u8> {
        use std::os::unix::ffi::OsStrExt;
        self.here().as_os_str().as_bytes().to_vec()
    }

    fn change_folder(&mut self, path: &[u8]) -> Result<u64, Mishap> {
        let here = self.platform.here;
        let found = self.followed(here, path, true, |reach| {
            let folder = reach
                .folder
                .open_dir_with(&reach.name, &Self::searched())
                .map_err(Self::failed)?;
            folder.symlink_metadata(".").map_err(Self::failed)?;
            Ok((folder, reach.place.clone()))
        })?;
        self.working = Some(found);
        Ok(0)
    }

    fn stamp(
        &self,
        stream: i32,
        accessed: Option<SystemTime>,
        modified: Option<SystemTime>,
        created: Option<SystemTime>,
    ) -> Result<u64, Mishap> {
        let file = self.file(stream)?;
        let mut times = fs::FileTimes::new();
        if let Some(time) = accessed {
            times = times.set_accessed(time);
        }
        if let Some(time) = modified {
            times = times.set_modified(time);
        }
        if let Some(time) = created {
            times = Platform::created(times, time)?;
        }
        Self::done(file.set_times(times))
    }

    fn permit(&self, path: &[u8], mode: u32) -> Result<u64, Mishap> {
        use std::os::unix::fs::PermissionsExt;
        let permissions = fs::Permissions::from_mode(mode & Self::PERMISSIONS);
        self.followed(self.platform.here, path, true, |reach| {
            let place = reach.beside(&reach.name)?;
            Self::done(fs::set_permissions_nofollow(place, permissions.clone()))
        })
    }

    fn permit_open(&self, stream: i32, mode: u32) -> Result<u64, Mishap> {
        use std::os::unix::fs::PermissionsExt;
        let permissions = fs::Permissions::from_mode(mode & Self::PERMISSIONS);
        Self::done(self.file(stream)?.set_permissions(permissions))
    }

    fn read_link(&self, path: &[u8]) -> Result<Vec<u8>, Mishap> {
        use std::os::unix::ffi::OsStringExt;
        let reach = self.reach(self.platform.here, path, path.ends_with(b"/"))?;
        let target = fs::read_link(reach.beside(&reach.name)?).map_err(Self::failed)?;
        Ok(target.into_os_string().into_vec())
    }

    fn make_link(&self, target: &[u8], path: &[u8]) -> Result<u64, Mishap> {
        let reach = self.named(self.platform.here, path)?;
        self.aimed(target, &reach)?;
        reach.slashed_new()?;
        let place = reach.beside(&reach.name)?;
        Self::done(std::os::unix::fs::symlink(Self::bytes(target), place))
    }

    fn aimed(&self, target: &[u8], reach: &Reach) -> Result<(), Mishap> {
        if target.is_empty() {
            return Ok(());
        }
        let shown = self.shown(&reach.within.join(Self::bytes(target)));
        let folder = reach.folder.try_clone().map_err(Self::failed)?;
        let start = Way::Inside(folder, reach.within.clone());
        match Walk::new(self, target, true, shown).run(start) {
            Ok(_) | Err(Mishap::Code(_)) => {}
            Err(refused) => return Err(refused),
        }
        match target.split(|byte| *byte == b'/').any(|part| part == b"..") {
            true => Err(Mishap::Climbing(
                String::from_utf8_lossy(target).into_owned(),
            )),
            false => Ok(()),
        }
    }

    fn unclimbed(&self, place: &Path, reach: &Reach) -> Result<(), Mishap> {
        use std::os::unix::ffi::OsStrExt;
        if !fs::symlink_metadata(place).is_ok_and(|data| data.is_symlink()) {
            return Ok(());
        }
        let target = fs::read_link(place).map_err(Self::failed)?;
        self.aimed(target.as_os_str().as_bytes(), reach)
    }

    fn hard_link(&self, from: (i32, &[u8]), to: (i32, &[u8]), flags: i32) -> Result<u64, Mishap> {
        if flags & !self.platform.followed != 0 {
            return Err(Mishap::Code(Self::INVALID));
        }
        let follow = flags != 0 || (Self::SLASH_FOLLOWS && from.1.ends_with(b"/"));
        let source = self.reach(from.0, from.1, follow)?;
        let target = self.named(to.0, to.1)?;
        if !follow {
            source.slashed_folder()?;
        }
        target.slashed_new()?;
        let original = source.beside(&source.name)?;
        let made = target.beside(&target.name)?;
        let found = match follow {
            true => fs::metadata(&original),
            false => fs::symlink_metadata(&original),
        }
        .map_err(Self::failed)?;
        if fs::symlink_metadata(&made).is_ok() {
            return Err(Mishap::Code(Self::EXISTS));
        }
        if found.is_symlink() {
            self.unclimbed(&original, &target)?;
        }
        let name = format!(
            "{}{:016x}",
            Self::STAGED,
            RandomState::new().hash_one(std::process::id())
        );
        let staged = target.beside(std::ffi::OsStr::new(&name))?;
        Self::done(fs::hard_link(original, &staged))?;
        let linked = self
            .unclimbed(&staged, &target)
            .and_then(|()| Self::done(fs::hard_link(&staged, &made)));
        if let Err(error) = fs::remove_file(&staged) {
            self.journal.note(format!(
                "rusterpret: {} was left behind by a hard link of {} and could not be removed: {error}",
                self.shown(&target.within.join(&name)),
                self.address
            ));
        }
        linked
    }

    fn pair(&self, from: i32, to: i32) -> Result<(&Opened, &Opened), Mishap> {
        let (source, sink) = (self.opened(from)?, self.opened(to)?);
        match source.reads && sink.writes && !sink.appends {
            true => Ok((source, sink)),
            false => Err(Mishap::Code(Self::BAD)),
        }
    }

    fn pumped(source: &fs::File, sink: &fs::File, count: u64) -> Result<u64, Mishap> {
        io::copy(&mut source.take(count), &mut &*sink).map_err(Self::failed)
    }

    fn copy_range(&self, from: i32, to: i32, length: u64) -> Result<u64, Mishap> {
        use std::os::unix::fs::MetadataExt;
        let (source, sink) = self.pair(from, to)?;
        let (data, other) = (
            source.file.metadata().map_err(Self::failed)?,
            sink.file.metadata().map_err(Self::failed)?,
        );
        if data.is_dir() || other.is_dir() {
            return Err(Mishap::Code(Self::IS_FOLDER));
        }
        if !data.is_file() || !other.is_file() {
            return Err(Mishap::Code(Self::INVALID));
        }
        let start = (&source.file).stream_position().map_err(Self::failed)?;
        let into = (&sink.file).stream_position().map_err(Self::failed)?;
        let count = length.min(data.size().saturating_sub(start));
        let same = data.dev() == other.dev() && data.ino() == other.ino();
        if same && into + count > start && into < start + count {
            return Err(Mishap::Code(Self::INVALID));
        }
        Self::pumped(&source.file, &sink.file, count.min(Self::CHUNK))
    }

    fn send(&self, to: i32, from: i32, length: u64) -> Result<u64, Mishap> {
        let (source, sink) = self.pair(from, to)?;
        if !source.file.metadata().map_err(Self::failed)?.is_file() {
            return Err(Mishap::Code(Self::INVALID));
        }
        Self::pumped(&source.file, &sink.file, length.min(Self::CHUNK))
    }

    fn times(data: &fs::Metadata) -> io::Result<fs::FileTimes> {
        Ok(fs::FileTimes::new()
            .set_accessed(data.accessed()?)
            .set_modified(data.modified()?))
    }

    fn clone_file(&self, from: i32, at: i32, path: &[u8]) -> Result<u64, Mishap> {
        use std::os::unix::fs::{FileExt, OpenOptionsExt, PermissionsExt};
        let source = self.opened(from)?;
        let data = source.file.metadata().map_err(Self::failed)?;
        if !data.is_file() {
            return Err(Mishap::Code(Platform::HOST.unsupported));
        }
        let reach = self.named(at, path)?;
        let mode = data.permissions().mode() & Self::CLONED;
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true).mode(mode);
        reach.slashed_new()?;
        let copy = reach
            .folder
            .open_file_with(&reach.name, &options)
            .map_err(Self::failed)?;
        let mut buffer = vec![0; 64 * 1024];
        let mut offset = 0;
        loop {
            let count = source
                .file
                .read_at(&mut buffer, offset)
                .map_err(Self::failed)?;
            if count == 0 {
                break;
            }
            (&copy).write_all(&buffer[..count]).map_err(Self::failed)?;
            offset += count as u64;
        }
        copy.set_permissions(fs::Permissions::from_mode(mode))
            .map_err(Self::failed)?;
        copy.set_times(Self::times(&data).map_err(Self::failed)?)
            .map_err(Self::failed)?;
        Ok(offset)
    }

    fn copy_file(&self, from: i32, to: i32, flags: u32) -> Result<u64, Mishap> {
        use std::os::unix::fs::PermissionsExt;
        let (source, sink) = (self.opened(from)?, self.opened(to)?);
        let data = source.file.metadata().map_err(Self::failed)?;
        let mut copied = 0;
        if flags & Self::COPY_DATA != 0 && data.is_file() {
            copied = Self::pumped(&source.file, &sink.file, u64::MAX)?;
            sink.file.set_len(copied).map_err(Self::failed)?;
        }
        if flags & Self::COPY_STAT != 0 {
            let mode = data.permissions().mode() & Self::PERMISSIONS;
            let _ = Self::times(&data).and_then(|times| sink.file.set_times(times));
            let _ = sink.file.set_permissions(fs::Permissions::from_mode(mode));
        }
        Ok(copied)
    }
}

struct Machine<'p> {
    program: &'p Program,
    entry: &'p Entry,
    limits: Limits,
    memory: Vec<u8>,
    frames: Vec<Frame>,
    steps: u64,
    heap: Heap,
    deepest: usize,
    printed: Vec<u8>,
    payload: u64,
    flights: Vec<u64>,
    panics: Vec<Alarm>,
    raised: bool,
    stopped: Option<u32>,
    deferred: Vec<(u64, u64)>,
    keys: Vec<u64>,
    locks: Vec<u64>,
    clock: Instant,
    errno: u64,
    files: Files,
}

#[derive(Default)]
struct Arenas(Mutex<Vec<(Vec<u8>, usize)>>);

impl Arenas {
    const KEPT: usize = 16;
    const SLACK: usize = 1024 * 1024;

    fn take(&self, size: usize, fill: u8) -> Vec<u8> {
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner).pop();
        match kept {
            Some((mut memory, dirty)) => {
                let dirty = dirty.min(memory.len());
                memory[..dirty].fill(fill);
                memory.resize(size, fill);
                memory
            }
            None => {
                let mut memory = vec![fill; size + Self::SLACK];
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
    const HEADER: usize = 16;
    const BULK: u32 = 6;
    const REMOVING: &'static str = "std::sys::fs::common::remove_dir_all_recursive";
    const HOOK: &'static str = "std::panicking::default_hook";
    const THROWER: &'static str = "std::panicking::panic_with_hook";
    const NOTES: [&'static [u8]; 2] = [
        b"note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n",
        b"note: in Miri, you may have to set `MIRIFLAGS=-Zmiri-env-forward=RUST_BACKTRACE` for the environment variable to have an effect\n",
    ];

    fn run(
        program: &'p Program,
        entry: &'p Entry,
        limits: Limits,
        inputs: &[Input],
        arenas: &Arenas,
        files: Files,
    ) -> Result<Run, Failure> {
        let () = Fault::LAID_OUT;
        let stack = (program.image.len() + 15) & !15;
        let start = stack + limits.stack;
        let mut memory = arenas.take(start, limits.fill);
        memory[..program.image.len()].copy_from_slice(&program.image);
        let mut machine = Machine {
            program,
            entry,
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
            panics: Vec::new(),
            raised: false,
            stopped: None,
            deferred: Vec::new(),
            keys: Vec::new(),
            locks: Vec::new(),
            clock: Instant::now(),
            errno: 0,
            files,
        };
        let mut outcome = machine.open().and_then(|()| machine.answer(inputs));
        let alarm = machine.panics.pop();
        let mut place = 0;
        let stood = match (&outcome, alarm) {
            (Ok(_), _) => None,
            (Err(Fault::Panic(_)), Some(alarm)) => {
                place = alarm.place;
                Some((
                    alarm.function,
                    alarm.kind,
                    alarm.trace,
                    alarm.located,
                    alarm.text.is_none() && alarm.voiced,
                ))
            }
            (Err(Fault::Abort), Some(alarm)) => Some((
                alarm.function,
                Failure::kind(&Fault::Abort),
                alarm.trace,
                true,
                false,
            )),
            (Err(fault), _) => Some((
                machine.culprit(),
                Failure::kind(fault),
                machine.trace(0),
                true,
                false,
            )),
        };
        let (mut culprit, mut kind, mut trace, mut located, silent) = match stood {
            Some((culprit, kind, trace, located, silent)) => {
                (Some(culprit), kind, trace, located, silent)
            }
            None => (None, Trace::PANIC, Trace::default(), true, false),
        };
        let mut said = None;
        if matches!(outcome, Err(Fault::Panic(_))) {
            said = machine.released().ok().flatten().filter(|_| silent);
            let placed = match (&said, place) {
                (Some(_), 1..) => machine.placed(place).ok(),
                _ => None,
            };
            if let (Some(told), Some(placed)) = (&said, &placed) {
                outcome = Err(Fault::Panic(format!(
                    "{}{placed}:\n{told}",
                    Failure::OPENING
                )));
                located = true;
            } else if let (Some(told), Some(step), true) = (&said, trace.steps.first(), located) {
                outcome = Err(Fault::Panic(format!(
                    "{}{}:{}:{}:\n{told}",
                    Failure::OPENING,
                    step.file,
                    step.line,
                    step.column
                )));
            }
        }
        if matches!(outcome, Ok(_) | Err(Fault::Panic(_) | Fault::Exit(_)))
            && let (Err(fault), true) = (machine.part(), outcome.is_ok())
        {
            culprit = Some(machine.culprit());
            kind = Failure::kind(&fault);
            trace = machine.trace(0);
            outcome = Err(fault);
        }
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
                stood: Box::new(Stood {
                    kind,
                    trace,
                    located,
                    said,
                }),
            }),
        }
    }

    fn open(&mut self) -> Result<(), Fault> {
        let around = &self.program.around;
        let identity = self.call(around[Program::IDENTITY], &[])?;
        self.call(around[Program::MAIN], &[identity]).map(|_| ())
    }

    fn released(&mut self) -> Result<Option<String>, Fault> {
        let around = &self.program.around;
        let payload = self.payload.to_le_bytes().to_vec();
        let boxed = self.call(around[Program::CAUGHT], &[payload])?;
        let said = match around.get(Program::SAID) {
            Some(said) => {
                let view = self.call(*said, std::slice::from_ref(&boxed))?;
                Some(self.viewed(&view)?)
            }
            None => None,
        };
        self.call(around[Program::CALMED], &[])?;
        let kept = self.allocate(boxed.len(), Heap::QUANTUM)?;
        self.bytes_mut(Self::place(kept), boxed.len())?
            .copy_from_slice(&boxed);
        self.call(around[Program::DROPPED], &[kept.to_le_bytes().to_vec()])
            .map(|_| said)
    }

    fn thrown(&self) -> Option<u64> {
        let frame = self.frames.iter().rev().find(|frame| {
            self.program
                .function(frame.function)
                .name
                .starts_with(Self::THROWER)
        })?;
        let (offset, size) = *self.program.function(frame.function).parameters.get(1)?;
        let bytes = self
            .bytes(frame.base + offset as usize, size as usize)
            .ok()?;
        Some(u64::from_le_bytes(*bytes.first_chunk::<8>()?))
    }

    fn placed(&mut self, place: u64) -> Result<String, Fault> {
        let around = &self.program.around;
        let (Some(placed), Some(unplaced)) = (
            around.get(Program::PLACED).copied(),
            around.get(Program::UNPLACED).copied(),
        ) else {
            return Err(Fault::Internal("no function for the place of a panic"));
        };
        let text = self.call(placed, &[place.to_le_bytes().to_vec()])?;
        let kept = self.allocate(text.len(), Heap::QUANTUM)?;
        self.bytes_mut(Self::place(kept), text.len())?
            .copy_from_slice(&text);
        let view = self.call(self.program.viewer, &[kept.to_le_bytes().to_vec()])?;
        let shown = self.viewed(&view)?;
        self.call(unplaced, &[kept.to_le_bytes().to_vec()])?;
        Ok(shown)
    }

    fn part(&mut self) -> Result<(), Fault> {
        self.call(self.program.around[Program::CLOSER], &[])?;
        while let Some((destructor, subject)) = self.deferred.pop() {
            let function = Self::callee(self.program, destructor)?;
            self.call(function, &[subject.to_le_bytes().to_vec()])?;
        }
        Ok(())
    }

    #[inline(always)]
    fn callee(program: &Program, address: u64) -> Result<u32, Fault> {
        let callee = address.wrapping_sub(Self::FUNCTIONS) / 16;
        if address < Self::FUNCTIONS || address % 16 != 0 || callee >= program.count() as u64 {
            return Err(Fault::Access(address));
        }
        Ok(callee as u32)
    }

    fn removing(&self) -> Option<Removal> {
        let program = self.program;
        let mut found = self
            .frames
            .iter()
            .enumerate()
            .filter(|(_, frame)| program.function(frame.function).name == Self::REMOVING);
        let (index, outermost) = found.next()?;
        Some(Removal {
            call: (index, outermost.base),
            depth: 1 + found.count(),
        })
    }

    fn hushed(&self, stream: u32, bytes: &[u8]) -> bool {
        let program = self.program;
        stream == 2
            && Self::NOTES.contains(&bytes)
            && self.frames.iter().any(|frame| {
                program
                    .function(frame.function)
                    .name
                    .starts_with(Self::HOOK)
            })
    }

    fn trace(&self, skipped: usize) -> Trace {
        let program = self.program;
        let innermost = self.frames.len().saturating_sub(1);
        let step = |(index, frame): (usize, &Frame)| {
            let function = program.function(frame.function);
            let pc = match index == innermost {
                true => self.stopped,
                false => Some(frame.at),
            };
            let (line, column) = pc.and_then(|pc| function.site(pc)).unwrap_or((0, 0));
            Step {
                function: Trace::named(&function.name),
                file: function.file().to_owned(),
                line,
                column,
            }
        };
        let frames = self.frames.iter().enumerate().rev().skip(skipped);
        let count = self.frames.len().saturating_sub(skipped);
        let omitted = count.saturating_sub(Trace::INNER + Trace::OUTER);
        let kept = |(place, _): &(usize, (usize, &Frame))| {
            *place < Trace::INNER || *place >= Trace::INNER + omitted
        };
        Trace {
            steps: frames
                .enumerate()
                .filter(kept)
                .map(|(_, frame)| step(frame))
                .collect(),
            omitted,
        }
    }

    fn culprit(&self) -> String {
        let program = self.program;
        let named = |frame: &Frame| program.function(frame.function);
        self.frames
            .iter()
            .rev()
            .map(named)
            .find(|function| function.local)
            .or_else(|| self.frames.last().map(named))
            .unwrap_or_else(|| program.function(self.entry.function))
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
        let entry = self.entry;
        if entry.location != 0 {
            arguments.push(entry.location.to_le_bytes().to_vec());
        }
        let result = self.call(entry.function, &arguments)?;
        match entry.output {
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
            Output::Text { owned: true } => {
                let address = self.kept(&result)?;
                self.shown(address).map(Answer::Text)
            }
            Output::Text { owned: false } => self.viewed(&result).map(Answer::Text),
            Output::Page {
                status,
                location,
                at,
                width,
                none,
                body,
            } => {
                let address = self.kept(&result)?;
                let code = self.read(Self::place(address) + status as usize, 2, false)? as u16;
                let tag = Self::place(address) + location as usize + usize::from(at);
                let absent = self.read(tag, width, false)? == none;
                let location = match absent {
                    true => None,
                    false => Some(self.shown(address + u64::from(location))?),
                };
                let body = self.shown(address + u64::from(body))?;
                Ok(Answer::Page {
                    status: code,
                    location,
                    body,
                })
            }
        }
    }

    fn kept(&mut self, result: &[u8]) -> Result<u64, Fault> {
        let address = self.allocate(result.len().max(1), 16)?;
        self.bytes_mut(Self::place(address), result.len())?
            .copy_from_slice(result);
        Ok(address)
    }

    fn shown(&mut self, string: u64) -> Result<String, Fault> {
        let view = self.call(self.program.viewer, &[string.to_le_bytes().to_vec()])?;
        self.viewed(&view)
    }

    fn viewed(&self, view: &[u8]) -> Result<String, Fault> {
        let (pointer, length) = view
            .split_first_chunk::<8>()
            .and_then(|(pointer, rest)| Some((pointer, rest.first_chunk::<8>()?)))
            .ok_or(Fault::Internal("the entry point returned no text"))?;
        self.text(u64::from_le_bytes(*pointer), u64::from_le_bytes(*length))
    }

    fn call(&mut self, function: u32, arguments: &[Vec<u8>]) -> Result<Vec<u8>, Fault> {
        let target = self.program.function(function);
        let top = target.above(self.program.image.len());
        self.frames.clear();
        self.enter(function, target.frame, top, 0)?;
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
                let text = self.panics.last().and_then(|alarm| alarm.text.clone());
                return Err(Fault::Panic(text.unwrap_or_else(|| {
                    String::from("a panic without a message left the page")
                })));
            };
            let landings = &self.program.function(frame.function).landings;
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
            self.memory.resize(grown, self.limits.fill);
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

    fn obtain(&mut self, size: usize, align: usize) -> Result<u64, Fault> {
        let pad = align.max(Self::HEADER);
        let whole = size
            .checked_add(pad)
            .ok_or(Fault::Memory(self.limits.memory))?;
        let block = self.allocate(whole, pad)? + pad as u64;
        let header = Self::place(block) - Self::HEADER;
        self.write(header, 8, size as u64)?;
        self.write(header + 8, 8, pad as u64)?;
        Ok(block)
    }

    fn obtained(&self, block: u64) -> Result<(usize, usize), Fault> {
        let header = Self::place(block).wrapping_sub(Self::HEADER);
        Ok((
            self.word(header)? as usize,
            self.word(header.wrapping_add(8))? as usize,
        ))
    }

    fn dismiss(&mut self, block: u64) -> Result<(), Fault> {
        if block == 0 {
            return Ok(());
        }
        let (size, pad) = self.obtained(block)?;
        self.release(
            block.wrapping_sub(pad as u64),
            size.saturating_add(pad),
            pad,
        );
        Ok(())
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

    #[inline(always)]
    fn enter(&mut self, function: u32, frame: u32, top: usize, dst: u32) -> Result<(), Fault> {
        if self.frames.len() >= self.limits.depth {
            self.stopped = self.frames.last().map(|caller| caller.at);
            return Err(Fault::Depth(self.limits.depth));
        }
        let frame = frame as usize;
        if top + frame > self.heap.start {
            self.stopped = self.frames.last().map(|caller| caller.at);
            return Err(Fault::Stack(self.limits.stack));
        }
        self.deepest = self.deepest.max(top + frame);
        self.frames.push(Frame {
            function,
            pc: 0,
            base: top,
            dst,
            at: 0,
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

    fn noise(&mut self, address: u64, length: usize) -> Result<(), Fault> {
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
        Ok(())
    }

    #[inline(never)]
    fn error_place(&mut self) -> Result<u64, Fault> {
        if self.errno == 0 {
            self.errno = self.allocate(4, 4)?;
            self.write(Self::place(self.errno), 4, 0)?;
        }
        Ok(self.errno)
    }

    fn told(&mut self, target: usize, size: u8, answer: Result<u64, Mishap>) -> Result<(), Fault> {
        self.answered(target, size, answer, u64::MAX)
    }

    fn pointed(&mut self, target: usize, answer: Result<u64, Mishap>) -> Result<(), Fault> {
        self.answered(target, 8, answer, 0)
    }

    fn answered(
        &mut self,
        target: usize,
        size: u8,
        answer: Result<u64, Mishap>,
        failure: u64,
    ) -> Result<(), Fault> {
        match answer {
            Ok(value) => self.write(target, size, value),
            Err(Mishap::Outside(path)) => Err(Fault::Outside(path)),
            Err(Mishap::Hidden(path)) => Err(Fault::Hidden(path)),
            Err(Mishap::Special(path)) => Err(Fault::Unsupported(format!(
                "the file {path:?}, which is neither a regular file nor a folder"
            ))),
            Err(Mishap::Flags(flags)) => Err(Fault::Unsupported(format!(
                "`open` with the flags {flags:#x}"
            ))),
            Err(Mishap::Forever(path)) => Err(Fault::Unsupported(format!(
                "a lock of the file {path:?}, which the program holds through another descriptor, so that it waits forever in a single thread"
            ))),
            Err(Mishap::Stalled(path, seconds)) => Err(Fault::Waited(format!(
                "the program waited {} for a lock of the file {path:?}, the longest a request waits for one (`{}`)",
                Limits::seconds(seconds),
                Limits::LOCK
            ))),
            Err(Mishap::Unbound(place)) => Err(Fault::Unsupported(format!(
                "a call on the file {:?} on a file system that names no file relative to an open folder (through `/proc/self/fd` or `/.vol`), where the call could leave the served folder between the check of its path and its use",
                self.files.shown(&place)
            ))),
            Err(Mishap::Replaced(path)) => Err(Fault::Unsupported(format!(
                "the folder {path:?} after it was moved or replaced while the program held it open, where native Rust keeps working in the folder it opened"
            ))),
            Err(Mishap::Climbing(target)) => Err(Fault::Unsupported(format!(
                "a link to {target:?} with `..` in its target (a link a page makes leads down from its folder or names a place from the root, so that no move of the link or of a folder above it turns it out of the served folder)"
            ))),
            Err(Mishap::Code(code)) => {
                let place = self.error_place()?;
                let code = self.files.platform.errno(code);
                self.write(Self::place(place), 4, u64::from(code as u32))?;
                self.write(target, size, failure)
            }
        }
    }

    fn handed(
        &mut self,
        into: u64,
        text: &[u8],
        room: usize,
    ) -> Result<Result<u64, Mishap>, Fault> {
        let whole = text.len() + 1;
        if room > 0 && room < whole {
            return Ok(Err(Mishap::Code(Files::RANGE)));
        }
        let into = match into {
            0 => self.obtain(whole.max(room), Self::HEADER)?,
            given => given,
        };
        let place = self.bytes_mut(Self::place(into), whole)?;
        place[..text.len()].copy_from_slice(text);
        place[text.len()] = 0;
        self.steps += text.len() as u64 >> Self::BULK;
        Ok(Ok(into))
    }

    fn listed(&mut self, at: u64, entry: Listed) -> Result<(), Fault> {
        let Listed {
            name,
            inode,
            kind,
            number,
        } = entry;
        let (_, kind_at, name_at, room) = self.files.platform.entry;
        if name.len() >= room {
            return Err(Fault::Unsupported(format!(
                "a name of {} bytes in a folder, longer than `struct dirent` holds",
                name.len()
            )));
        }
        let place = Self::place(at);
        let record = (name_at + name.len() + 8) & !7;
        self.write(place, 8, inode)?;
        self.write(place + 8, 8, number)?;
        self.write(place + 16, 2, record as u64)?;
        if self.files.platform.apple {
            self.write(place + 18, 2, name.len() as u64)?;
        }
        self.write(place + kind_at, 1, u64::from(kind))?;
        let into = self.bytes_mut(place + name_at, name.len() + 1)?;
        into[..name.len()].copy_from_slice(&name);
        into[name.len()] = 0;
        self.steps += name.len() as u64 >> Self::BULK;
        Ok(())
    }

    fn counted(&mut self, target: usize, answer: Result<u64, Mishap>) -> Result<(), Fault> {
        if let Ok(count) = answer {
            self.steps += count >> Self::BULK;
        }
        self.told(target, 8, answer)
    }

    fn moment(
        &self,
        address: u64,
        offset: usize,
        special: bool,
    ) -> Result<Result<Option<SystemTime>, ()>, Fault> {
        let place = Self::place(address).wrapping_add(offset);
        let (seconds, nanos) = (self.word(place)? as i64, self.word(place + 8)? as i64);
        let (now, omit) = self.files.platform.instants;
        Ok(match nanos {
            _ if special && nanos == omit => Ok(None),
            _ if special && nanos == now => Ok(Some(SystemTime::now())),
            0..=999_999_999 => {
                let whole = Duration::from_secs(seconds.unsigned_abs());
                let time = match seconds >= 0 {
                    true => UNIX_EPOCH.checked_add(whole),
                    false => UNIX_EPOCH.checked_sub(whole),
                };
                let part = Duration::from_nanos(nanos as u64);
                time.and_then(|time| time.checked_add(part))
                    .map(Some)
                    .ok_or(())
            }
            _ => Err(()),
        })
    }

    fn path(&mut self, address: u64) -> Result<Vec<u8>, Fault> {
        let tail = self
            .memory
            .get(Self::place(address)..)
            .ok_or(Fault::Access(address))?;
        let length = tail
            .iter()
            .position(|byte| *byte == 0)
            .ok_or(Fault::Access(address))?;
        self.steps += length as u64 >> Self::BULK;
        Ok(tail[..length].to_vec())
    }

    fn born(data: &fs::Metadata) -> Option<(i64, u32)> {
        data.created()
            .ok()
            .map(|time| match time.duration_since(UNIX_EPOCH) {
                Ok(after) => (after.as_secs() as i64, after.subsec_nanos()),
                Err(before) => {
                    let before = before.duration();
                    match before.subsec_nanos() {
                        0 => (-(before.as_secs() as i64), 0),
                        nanos => (-(before.as_secs() as i64) - 1, 1_000_000_000 - nanos),
                    }
                }
            })
    }

    fn described_apple(&mut self, at: usize, data: &fs::Metadata) -> Result<(), Fault> {
        use std::os::unix::fs::MetadataExt;
        let (born, born_nanos) = Self::born(data).unwrap_or((0, 0));
        let fields = [
            (0, 4, data.dev()),
            (4, 2, u64::from(data.mode())),
            (6, 2, data.nlink()),
            (8, 8, data.ino()),
            (16, 4, u64::from(data.uid())),
            (20, 4, u64::from(data.gid())),
            (24, 4, data.rdev()),
            (28, 4, 0),
            (32, 8, data.atime() as u64),
            (40, 8, data.atime_nsec() as u64),
            (48, 8, data.mtime() as u64),
            (56, 8, data.mtime_nsec() as u64),
            (64, 8, data.ctime() as u64),
            (72, 8, data.ctime_nsec() as u64),
            (80, 8, born as u64),
            (88, 8, u64::from(born_nanos)),
            (96, 8, data.size()),
            (104, 8, data.blocks()),
            (112, 4, data.blksize()),
            (116, 4, 0),
            (120, 4, 0),
            (124, 4, 0),
            (128, 8, 0),
            (136, 8, 0),
        ];
        for (offset, size, value) in fields {
            self.write(at + offset, size, value)?;
        }
        Ok(())
    }

    fn described(&mut self, at: usize, data: &fs::Metadata) -> Result<(), Fault> {
        use std::os::unix::fs::MetadataExt;
        let major = |device: u64| ((device >> 32) & 0xffff_f000) | ((device >> 8) & 0xfff);
        let minor = |device: u64| ((device >> 12) & 0xffff_ff00) | (device & 0xff);
        let born = Self::born(data);
        let mask = 0x7ff | if born.is_some() { 0x800 } else { 0 };
        let mut fields = vec![
            (0, 4, mask),
            (4, 4, data.blksize()),
            (16, 4, data.nlink()),
            (20, 4, u64::from(data.uid())),
            (24, 4, u64::from(data.gid())),
            (28, 2, u64::from(data.mode())),
            (32, 8, data.ino()),
            (40, 8, data.size()),
            (48, 8, data.blocks()),
            (64, 8, data.atime() as u64),
            (72, 4, data.atime_nsec() as u64),
            (96, 8, data.ctime() as u64),
            (104, 4, data.ctime_nsec() as u64),
            (112, 8, data.mtime() as u64),
            (120, 4, data.mtime_nsec() as u64),
            (128, 4, major(data.rdev())),
            (132, 4, minor(data.rdev())),
            (136, 4, major(data.dev())),
            (140, 4, minor(data.dev())),
        ];
        if let Some((seconds, nanos)) = born {
            fields.push((80, 8, seconds as u64));
            fields.push((88, 4, u64::from(nanos)));
        }
        for (offset, size, value) in fields {
            self.write(at + offset, size, value)?;
        }
        Ok(())
    }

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
        if matches!(
            function,
            Host::OpenFolder
                | Host::RemoveFile
                | Host::RemoveFolder
                | Host::Status
                | Host::StatPath
                | Host::StatLink
                | Host::StatAt
        ) {
            self.files.guarded = self.removing();
        }
        match function {
            Host::Nothing => {
                self.bytes_mut(target, size as usize)?.fill(0);
                Ok(())
            }
            Host::Random => {
                let length = word(self, 1)? as usize;
                self.noise(word(self, 0)?, length)?;
                self.write(target, 8, length as u64)
            }
            Host::MutexLock => match self.locks.contains(&word(self, 0)?) {
                true => Err(Fault::Unsupported(String::from(
                    "a second lock of a mutex the program holds, which waits forever in a single thread",
                ))),
                false => {
                    self.locks.push(word(self, 0)?);
                    self.write(target, 4, 0)
                }
            },
            Host::MutexTry => match self.locks.contains(&word(self, 0)?) {
                true => self.write(target, 4, Host::BUSY),
                false => {
                    self.locks.push(word(self, 0)?);
                    self.write(target, 4, 0)
                }
            },
            Host::MutexUnlock => {
                let mutex = word(self, 0)?;
                self.locks.retain(|held| *held != mutex);
                self.write(target, 4, 0)
            }
            Host::Entropy => {
                self.noise(word(self, 0)?, word(self, 1)? as usize)?;
                self.write(target, 4, 0)
            }
            Host::Write => {
                let (stream, address) = (word(self, 0)? as u32, word(self, 1)?);
                let length = word(self, 2)? as usize;
                if !matches!(stream, 1 | 2) {
                    let at = Self::place(address);
                    self.bytes(at, length)?;
                    let answer = self
                        .files
                        .write(stream as i32, &self.memory[at..at + length]);
                    return self.counted(target, answer);
                }
                if length > 0 {
                    let bytes = self.bytes(Self::place(address), length)?.to_vec();
                    if !self.hushed(stream, &bytes) {
                        self.printed.extend_from_slice(&bytes);
                    }
                }
                if self.printed.len() > self.limits.memory {
                    return Err(Fault::Memory(self.limits.memory));
                }
                self.write(target, 8, length as u64)
            }
            Host::Deferred => {
                if 16 * self.deferred.len() >= self.limits.memory {
                    return Err(Fault::Memory(self.limits.memory));
                }
                self.deferred.push((word(self, 0)?, word(self, 1)?));
                match size {
                    0 => Ok(()),
                    _ => self.write(target, 4, 0),
                }
            }
            Host::Obtain => {
                let block = self.obtain(word(self, 0)? as usize, Self::HEADER)?;
                self.write(target, 8, block)
            }
            Host::ObtainZeroed => {
                let whole = (word(self, 0)? as usize).checked_mul(word(self, 1)? as usize);
                let block = match whole {
                    Some(whole) => {
                        let block = self.obtain(whole, Self::HEADER)?;
                        self.bytes_mut(Self::place(block), whole)?.fill(0);
                        block
                    }
                    None => 0,
                };
                self.write(target, 8, block)
            }
            Host::ObtainAligned => {
                let (out, align) = (word(self, 0)?, word(self, 1)? as usize);
                if !align.is_power_of_two() || align % 8 != 0 {
                    return self.write(target, 4, Host::INVALID);
                }
                let block = self.obtain(word(self, 2)? as usize, align)?;
                self.write(Self::place(out), 8, block)?;
                self.write(target, 4, 0)
            }
            Host::Regrow => {
                let (old, size) = (word(self, 0)?, word(self, 1)? as usize);
                let block = self.obtain(size, Self::HEADER)?;
                if old != 0 {
                    let (kept, _) = self.obtained(old)?;
                    self.shift(Self::place(old), Self::place(block), kept.min(size))?;
                    self.dismiss(old)?;
                }
                self.write(target, 8, block)
            }
            Host::Dismiss => self.dismiss(word(self, 0)?),
            Host::KeyCreate => {
                if self.keys.len() >= Host::KEYS {
                    let again = self.files.platform.errno(Host::AGAIN as i32);
                    return self.write(target, 4, again as u64);
                }
                self.keys.push(0);
                let key = self.keys.len() as u64;
                let width = self.files.platform.key_width();
                self.write(Self::place(word(self, 0)?), width, key)?;
                self.write(target, 4, 0)
            }
            Host::KeySet => {
                let (key, value) = (word(self, 0)? as u32 as usize, word(self, 1)?);
                let found = key
                    .checked_sub(1)
                    .and_then(|index| self.keys.get_mut(index));
                let answer = match found {
                    Some(kept) => {
                        *kept = value;
                        0
                    }
                    None => Host::INVALID,
                };
                self.write(target, 4, answer)
            }
            Host::KeyGet => {
                let key = word(self, 0)? as u32 as usize;
                let found = key.checked_sub(1).and_then(|index| self.keys.get(index));
                let value = found.copied().unwrap_or(0);
                self.write(target, 8, value)
            }
            Host::Process => self.write(target, 4, u64::from(std::process::id())),
            Host::Semaphore => {
                let semaphore = self.allocate(8, 8)?;
                self.write(Self::place(semaphore), 8, word(self, 0)?)?;
                self.write(target, 8, semaphore)
            }
            Host::Wait => {
                let (semaphore, timeout) = (word(self, 0)?, word(self, 1)?);
                let count = self.word(Self::place(semaphore))?;
                match (count, timeout) {
                    (0, Host::FOREVER) => Err(Fault::Unsupported(String::from(
                        "a wait until the thread is unparked, which never comes in a single thread",
                    ))),
                    (0, _) => self.write(target, 8, 1),
                    _ => {
                        self.write(Self::place(semaphore), 8, count - 1)?;
                        self.write(target, 8, 0)
                    }
                }
            }
            Host::Signal => {
                let semaphore = word(self, 0)?;
                let count = self.word(Self::place(semaphore))?;
                self.write(Self::place(semaphore), 8, count.saturating_add(1))?;
                self.write(target, 8, 0)
            }
            Host::Moment => {
                let delta = word(self, 1)? as i64;
                self.write(target, 8, delta.max(1) as u64)
            }
            Host::Thread => {
                self.write(
                    Self::place(word(self, 1)?),
                    8,
                    u64::from(std::process::id()),
                )?;
                self.write(target, 4, 0)
            }
            Host::Terminal => self.write(target, 4, 0),
            Host::Exit => Err(Fault::Exit(word(self, 0)? as u32 as i32)),
            Host::ErrorPlace => {
                let place = self.error_place()?;
                self.write(target, 8, place)
            }
            Host::Open => {
                let path = self.path(word(self, 0)?)?;
                let flags = word(self, 1)? as u32 as i32;
                let answer = self.files.open(&path, flags, word(self, 2)? as u32);
                self.told(target, 4, answer)
            }
            Host::Close => {
                let answer = self.files.close(word(self, 0)? as u32 as i32);
                self.told(target, 4, answer)
            }
            Host::Read => {
                let (stream, address) = (word(self, 0)? as u32 as i32, word(self, 1)?);
                let length = word(self, 2)? as usize;
                if stream == 0 {
                    return Err(Fault::Unsupported(String::from(
                        "reading the standard input",
                    )));
                }
                let at = Self::place(address);
                self.bytes(at, length)?;
                let answer = self.files.read(stream, &mut self.memory[at..at + length]);
                self.counted(target, answer)
            }
            Host::Sync => {
                let answer = self.files.sync(word(self, 0)? as u32 as i32);
                self.told(target, 4, answer)
            }
            Host::Lock => {
                let stream = word(self, 0)? as u32 as i32;
                let answer = self.files.lock(stream, word(self, 1)? as u32 as i32);
                self.told(target, 4, answer)
            }
            Host::Seek => {
                let (stream, offset) = (word(self, 0)? as u32 as i32, word(self, 1)? as i64);
                let answer = self
                    .files
                    .seek(stream, offset, word(self, 2)? as u32 as i32);
                self.told(target, 8, answer)
            }
            Host::Truncate => {
                let stream = word(self, 0)? as u32 as i32;
                let answer = self.files.truncate(stream, word(self, 1)? as i64);
                self.told(target, 4, answer)
            }
            Host::Status => {
                let (at, address) = (word(self, 0)? as u32 as i32, word(self, 1)?);
                let (flags, buffer) = (word(self, 2)? as u32 as i32, word(self, 4)?);
                if address == 0 || buffer == 0 {
                    return self.told(target, 4, Err(Mishap::Code(Files::FAULT)));
                }
                let path = self.path(address)?;
                match self.files.status(at, &path, flags) {
                    Ok(data) => {
                        self.described(Self::place(buffer), &data)?;
                        self.write(target, 4, 0)
                    }
                    Err(mishap) => self.told(target, 4, Err(mishap)),
                }
            }
            Host::StatPath | Host::StatLink | Host::StatFile => {
                let buffer = word(self, 1)?;
                let data = match function {
                    Host::StatFile => self.files.inspect_open(word(self, 0)? as u32 as i32),
                    _ => {
                        let address = word(self, 0)?;
                        if address == 0 || buffer == 0 {
                            return self.told(target, 4, Err(Mishap::Code(Files::FAULT)));
                        }
                        let path = self.path(address)?;
                        let here = self.files.platform.here;
                        self.files.inspect(here, &path, function == Host::StatPath)
                    }
                };
                match (data, buffer) {
                    (Ok(_), 0) => self.told(target, 4, Err(Mishap::Code(Files::FAULT))),
                    (Ok(data), _) => {
                        self.described_apple(Self::place(buffer), &data)?;
                        self.write(target, 4, 0)
                    }
                    (Err(mishap), _) => self.told(target, 4, Err(mishap)),
                }
            }
            Host::StatAt => {
                let (at, address) = (word(self, 0)? as u32 as i32, word(self, 1)?);
                let (buffer, flags) = (word(self, 2)?, word(self, 3)? as u32 as i32);
                if address == 0 || buffer == 0 {
                    return self.told(target, 4, Err(Mishap::Code(Files::FAULT)));
                }
                let path = self.path(address)?;
                let follow = flags & self.files.platform.unfollowed == 0;
                match self.files.inspect(at, &path, follow) {
                    Ok(data) => {
                        self.described_apple(Self::place(buffer), &data)?;
                        self.write(target, 4, 0)
                    }
                    Err(mishap) => self.told(target, 4, Err(mishap)),
                }
            }
            Host::OpenFolder => {
                let path = self.path(word(self, 0)?)?;
                let size = self.files.platform.entry.0;
                let handle = self.allocate(size, 8)?;
                let answer = self.files.list(&path, handle);
                if answer.is_err() {
                    self.release(handle, size, 8);
                }
                self.pointed(target, answer)
            }
            Host::ReadFolder => {
                let handle = word(self, 0)?;
                match self.files.entry(handle) {
                    Ok(Some(entry)) => {
                        self.listed(handle, entry)?;
                        self.write(target, 8, handle)
                    }
                    Ok(None) => self.write(target, 8, 0),
                    Err(mishap) => self.pointed(target, Err(mishap)),
                }
            }
            Host::CloseFolder => {
                let handle = word(self, 0)?;
                let answer = self.files.unlist(handle);
                if answer.is_ok() {
                    self.release(handle, self.files.platform.entry.0, 8);
                }
                self.told(target, 4, answer)
            }
            Host::FolderStream => {
                let answer = self.files.stream(word(self, 0)?);
                self.told(target, 4, answer)
            }
            Host::RealPath => {
                let (address, into) = (word(self, 0)?, word(self, 1)?);
                if address == 0 {
                    return self.pointed(target, Err(Mishap::Code(Files::INVALID)));
                }
                let path = self.path(address)?;
                let answer = match self.files.real(&path) {
                    Ok(real) if real.len() >= Files::LONGEST => Err(Mishap::Code(Files::LONG)),
                    Ok(real) => self.handed(into, &real, Files::LONGEST)?,
                    Err(mishap) => Err(mishap),
                };
                self.pointed(target, answer)
            }
            Host::WorkingFolder => {
                let (into, room) = (word(self, 0)?, word(self, 1)? as usize);
                let answer = match (into, room) {
                    (0, _) | (_, 1..) => {
                        let folder = self.files.working();
                        self.handed(into, &folder, room)?
                    }
                    _ => Err(Mishap::Code(Files::INVALID)),
                };
                self.pointed(target, answer)
            }
            Host::Permit => {
                let path = self.path(word(self, 0)?)?;
                let answer = self.files.permit(&path, word(self, 1)? as u32);
                self.told(target, 4, answer)
            }
            Host::PermitOpen => {
                let stream = word(self, 0)? as u32 as i32;
                let answer = self.files.permit_open(stream, word(self, 1)? as u32);
                self.told(target, 4, answer)
            }
            Host::ReadLink => {
                let path = self.path(word(self, 0)?)?;
                let (into, room) = (word(self, 1)?, word(self, 2)? as usize);
                let answer = match (room, self.files.read_link(&path)) {
                    (0, _) => Err(Mishap::Code(Files::INVALID)),
                    (_, Ok(target)) => {
                        let count = target.len().min(room);
                        self.bytes_mut(Self::place(into), count)?
                            .copy_from_slice(&target[..count]);
                        Ok(count as u64)
                    }
                    (_, Err(mishap)) => Err(mishap),
                };
                self.told(target, 8, answer)
            }
            Host::MakeLink => {
                let (original, path) = (self.path(word(self, 0)?)?, self.path(word(self, 1)?)?);
                let answer = self.files.make_link(&original, &path);
                self.told(target, 4, answer)
            }
            Host::HardLink => {
                let from = (word(self, 0)? as u32 as i32, self.path(word(self, 1)?)?);
                let to = (word(self, 2)? as u32 as i32, self.path(word(self, 3)?)?);
                let flags = word(self, 4)? as u32 as i32;
                let answer = self
                    .files
                    .hard_link((from.0, &from.1), (to.0, &to.1), flags);
                self.told(target, 4, answer)
            }
            Host::CopyRange => {
                let (from, to) = (word(self, 0)? as u32 as i32, word(self, 2)? as u32 as i32);
                if word(self, 1)? != 0 || word(self, 3)? != 0 {
                    return Err(Fault::Unsupported(String::from(
                        "`copy_file_range` with offsets of its own",
                    )));
                }
                let answer = match word(self, 5)? as u32 {
                    0 => self.files.copy_range(from, to, word(self, 4)?),
                    _ => Err(Mishap::Code(Files::INVALID)),
                };
                self.counted(target, answer)
            }
            Host::SendFile => {
                let (to, from) = (word(self, 0)? as u32 as i32, word(self, 1)? as u32 as i32);
                if word(self, 2)? != 0 {
                    return Err(Fault::Unsupported(String::from(
                        "`sendfile` with an offset of its own",
                    )));
                }
                let answer = self.files.send(to, from, word(self, 3)?);
                self.counted(target, answer)
            }
            Host::CloneFile => {
                let (from, at) = (word(self, 0)? as u32 as i32, word(self, 1)? as u32 as i32);
                let path = self.path(word(self, 2)?)?;
                if word(self, 3)? as u32 != 0 {
                    return Err(Fault::Unsupported(String::from(
                        "`fclonefileat` with flags",
                    )));
                }
                let answer = self.files.clone_file(from, at, &path);
                if let Ok(copied) = answer {
                    self.steps += copied >> Self::BULK;
                }
                self.told(target, 4, answer.map(|_| 0))
            }
            Host::CopyFile => {
                let (from, to) = (word(self, 0)? as u32 as i32, word(self, 1)? as u32 as i32);
                let (state, flags) = (word(self, 2)?, word(self, 3)? as u32);
                if flags & !Files::COPY_KNOWN != 0 {
                    return Err(Fault::Unsupported(format!(
                        "`fcopyfile` with the flags {flags:#x}"
                    )));
                }
                let answer = self.files.copy_file(from, to, flags);
                if let Ok(copied) = answer {
                    self.steps += copied >> Self::BULK;
                    if state != 0 {
                        self.write(Self::place(state), 8, copied)?;
                    }
                }
                self.told(target, 4, answer.map(|_| 0))
            }
            Host::CopyState => {
                let state = self.obtain(16, Self::HEADER)?;
                self.bytes_mut(Self::place(state), 16)?.fill(0);
                self.write(target, 8, state)
            }
            Host::CopyStateFree => {
                self.dismiss(word(self, 0)?)?;
                self.write(target, 4, 0)
            }
            Host::CopyStateGet => {
                let (state, flag, into) = (word(self, 0)?, word(self, 1)? as u32, word(self, 2)?);
                if flag != Host::COPIED {
                    return Err(Fault::Unsupported(format!(
                        "`copyfile_state_get` for the field {flag}"
                    )));
                }
                let copied = self.word(Self::place(state))?;
                self.write(Self::place(into), 8, copied)?;
                self.write(target, 4, 0)
            }
            Host::Times => {
                let (stream, at) = (word(self, 0)? as u32 as i32, word(self, 1)?);
                let now = Some(SystemTime::now());
                let (accessed, modified) = match at {
                    0 => (Ok(now), Ok(now)),
                    _ => (self.moment(at, 0, true)?, self.moment(at, 16, true)?),
                };
                let answer = match (accessed, modified) {
                    (Ok(accessed), Ok(modified)) => {
                        self.files.stamp(stream, accessed, modified, None)
                    }
                    _ => Err(Mishap::Code(Files::INVALID)),
                };
                self.told(target, 4, answer)
            }
            Host::Attributes => {
                let (stream, list) = (word(self, 0)? as u32 as i32, word(self, 1)?);
                let (buffer, size, options) = (word(self, 2)?, word(self, 3)?, word(self, 4)?);
                let head = self.bytes(Self::place(list), 24)?;
                let group = |index: usize| {
                    let bytes = head[4 * index..4 * index + 4].try_into().unwrap_or([0; 4]);
                    u32::from_le_bytes(bytes)
                };
                let (count, common) = (u16::from_le_bytes([head[0], head[1]]), group(1));
                let known = Host::CREATED | Host::MODIFIED | Host::ACCESSED;
                let others = (2..6).any(|index| group(index) != 0);
                if count != 5 || options != 0 || others || common & !known != 0 {
                    return Err(Fault::Unsupported(format!(
                        "`fsetattrlist` with the attributes {common:#x}"
                    )));
                }
                let mut times = [Ok(None); 3];
                let mut offset = 0;
                for (index, bit) in [Host::CREATED, Host::MODIFIED, Host::ACCESSED]
                    .into_iter()
                    .enumerate()
                {
                    if common & bit != 0 {
                        times[index] = match offset + 16 <= size as usize {
                            true => self.moment(buffer, offset, false)?,
                            false => Err(()),
                        };
                        offset += 16;
                    }
                }
                let answer = match times {
                    [Ok(created), Ok(modified), Ok(accessed)] => {
                        self.files.stamp(stream, accessed, modified, created)
                    }
                    _ => Err(Mishap::Code(Files::INVALID)),
                };
                self.told(target, 4, answer)
            }
            Host::ChangeFolder => {
                let path = self.path(word(self, 0)?)?;
                let answer = self.files.change_folder(&path);
                self.told(target, 4, answer)
            }
            Host::MakeFolder => {
                let path = self.path(word(self, 0)?)?;
                let answer = self.files.make_folder(&path, word(self, 1)? as u32);
                self.told(target, 4, answer)
            }
            Host::RemoveFolder => {
                let path = self.path(word(self, 0)?)?;
                let answer = self.files.remove_folder(&path);
                self.told(target, 4, answer)
            }
            Host::RemoveFile => {
                let path = self.path(word(self, 0)?)?;
                let answer = self.files.remove_file(&path);
                self.told(target, 4, answer)
            }
            Host::Rename => {
                let from = self.path(word(self, 0)?)?;
                let to = self.path(word(self, 1)?)?;
                let answer = self.files.rename(&from, &to);
                self.told(target, 4, answer)
            }
            Host::Control => {
                let (stream, command) =
                    (word(self, 0)? as u32 as i32, word(self, 1)? as u32 as i32);
                let argument = word(self, 2)? as u32 as i32;
                match self.files.control(stream, command, argument) {
                    Some(answer) => self.told(target, 4, answer),
                    None => Err(Fault::Unsupported(format!(
                        "the command {command} of the foreign function `fcntl`"
                    ))),
                }
            }
            Host::Length => {
                let address = word(self, 0)?;
                let tail = self.memory.get(Self::place(address)..);
                let length = tail
                    .and_then(|tail| tail.iter().position(|byte| *byte == 0))
                    .ok_or(Fault::Access(address))?;
                self.steps += length as u64 >> Self::BULK;
                self.write(target, 8, length as u64)
            }
            Host::ErrorText => {
                let code = self.files.platform.host_errno(word(self, 0)? as u32 as i32);
                let (buffer, length) = (word(self, 1)?, word(self, 2)? as usize);
                let full = io::Error::from_raw_os_error(code).to_string();
                let suffix = format!(" (os error {code})");
                let text = full
                    .strip_suffix(suffix.as_str())
                    .unwrap_or(&full)
                    .as_bytes();
                let Some(room) = length.checked_sub(1) else {
                    return self.write(target, 4, Host::RANGE);
                };
                let kept = text.len().min(room);
                let place = self.bytes_mut(Self::place(buffer), kept + 1)?;
                place[..kept].copy_from_slice(&text[..kept]);
                place[kept] = 0;
                let answer = if kept < text.len() { Host::RANGE } else { 0 };
                self.write(target, 4, answer)
            }
            Host::Clock => {
                let address = word(self, 1)?;
                let passed = match word(self, 0)? as u32 as u64 {
                    Host::REALTIME => SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default(),
                    _ => Host::UPTIME + self.clock.elapsed(),
                };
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
                let functions = self.frames.iter().rev();
                let kind = Trace::way(functions.map(|frame| self.program.function(frame.function)));
                let raising = |frame: &&Frame| {
                    let function = self.program.function(frame.function);
                    Trace::passed(function) || Trace::known(function).is_some()
                };
                let machinery = self.frames.iter().rev().take_while(raising).count();
                self.panics.push(Alarm {
                    function: self.culprit(),
                    text: Some(text),
                    kind,
                    trace: self.trace(machinery),
                    located: true,
                    voiced: true,
                    place: 0,
                });
                self.raised = true;
                Ok(())
            }
            Host::Unwind => {
                self.payload = word(self, 0)?;
                if !std::mem::take(&mut self.raised) {
                    let named = |frame: &Frame| self.program.function(frame.function);
                    let machinery = self
                        .frames
                        .iter()
                        .rev()
                        .take_while(|frame| Trace::thrown(named(frame)))
                        .count();
                    let resumed = self
                        .frames
                        .iter()
                        .rev()
                        .take(machinery)
                        .any(|frame| named(frame).name.contains(Trace::RESUMED));
                    let trace = self.trace(machinery);
                    let own = trace.steps.first().is_some_and(|step| step.line > 0);
                    let place = match resumed {
                        true => 0,
                        false => self.thrown().unwrap_or(0),
                    };
                    self.panics.push(Alarm {
                        function: self.culprit(),
                        text: None,
                        kind: Trace::PANIC,
                        trace,
                        located: !resumed && own,
                        voiced: !resumed,
                        place,
                    });
                }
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
                self.panics.pop();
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
                let asked = |wanted: &[u8]| {
                    self.bytes(start, wanted.len())
                        .is_ok_and(|found| found == wanted)
                };
                if Host::UNSET.iter().any(|wanted| asked(wanted)) {
                    self.write(target, 8, 0)
                } else {
                    Err(Fault::Unsupported(String::from(
                        "a call to the foreign function `getenv` for another variable than `RUST_BACKTRACE` and `RUST_LIB_BACKTRACE`",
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
        let (shared, own) = (&program.shared.0[..], &program.functions[..]);
        let mut frame = self.frames[self.frames.len() - 1];
        let mut function = Program::pick(shared, own, frame.function);
        let mut base = frame.base;
        let mut pc = frame.pc as usize;
        loop {
            self.steps += 1;
            if self.steps > self.limits.steps {
                self.stopped = Some(pc as u32);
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
                    let target = Program::pick(shared, own, callee);
                    let top = target.above(base + function.frame as usize);
                    let current = self.frames.len() - 1;
                    self.frames[current].pc = next;
                    self.frames[current].at = pc as u32;
                    self.enter(callee, target.frame, top, dst)?;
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
                    let callee = Self::callee(program, address)?;
                    let target = Program::pick(shared, own, callee);
                    let top = target.above(base + function.frame as usize);
                    let current = self.frames.len() - 1;
                    self.frames[current].pc = next;
                    self.frames[current].at = pc as u32;
                    self.enter(callee, target.frame, top, dst)?;
                    let passed = &function.lists[arguments as usize];
                    if !target.takes(passed.len()) {
                        return Err(Fault::Internal(
                            "a call through a pointer with the wrong number of arguments",
                        ));
                    }
                    for (source, (offset, size)) in passed.iter().zip(&target.parameters) {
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
                    function = Program::pick(shared, own, frame.function);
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
                    self.stopped = Some(pc as u32);
                    return Err(Fault::Unsupported(program.reasons[reason as usize].clone()));
                }
            }
        }
    }
}

#[derive(Clone, PartialEq)]
struct Finding {
    position: Option<(usize, usize)>,
    text: String,
}

wire!(struct Finding { position, text });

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
    runtime: Vec<u32>,
    checked: u32,
    sent: u32,
    tracked: HashMap<String, bool>,
    veil: Vec<(String, String)>,
    seal: Seal,
    crates: HashMap<u64, u128>,
}

wire!(struct Stock { functions, indices, image, pool, statics, reasons, closed, runtime, checked, sent, tracked, veil, seal, crates });

impl Stock {
    const LIMIT: usize = 1024 * 1024;
    const PAGES: usize = 16;
    const SEED: &'static str = "pub fn run(x: i32) -> i32 {\n    x + 1\n}\n";
    const OTHER: &'static str = "pub fn run(x: i32) -> String {\n    let mut kept = vec![x];\n    kept.push(x + 1);\n    format!(\"{kept:?}\")\n}\n";
    const NAME: &'static str = "seed.rs";
    const PREFIX: &'static str = "seed-";
    const KEPT: usize = 3;
    const TOOLCHAIN: &'static str = "<toolchain>/";
    const HOME: &'static str = "<cargo-home>/";
    const OUTSIDE: &'static str = "<outside>";

    fn veil(within: &str, home: &str) -> Vec<(String, String)> {
        let spelled = |path: &str, name: &str| {
            Crates::spelled(Path::new(path))
                .into_iter()
                .map(|spelling| {
                    let mut prefix = String::from_utf8_lossy(&spelling).into_owned();
                    prefix.push('/');
                    (prefix, String::from(name))
                })
                .collect::<Vec<(String, String)>>()
        };
        let mut veil = spelled(home, Self::HOME);
        veil.extend(spelled(within, ""));
        veil.sort_by_key(|(prefix, _)| std::cmp::Reverse(prefix.len()));
        veil
    }

    fn shown(homes: &[String], placed: &Path) -> Option<String> {
        let mut homes: Vec<&String> = homes.iter().collect();
        homes.sort_by_key(|home| std::cmp::Reverse(home.len()));
        let inner = homes
            .iter()
            .find_map(|home| placed.strip_prefix(home.as_str()).ok());
        match inner {
            Some(inner) => Some(format!("{}{}", Self::HOME, inner.to_str()?)),
            None => Some(format!(
                "{}/{}",
                Self::OUTSIDE,
                placed.file_name()?.to_str()?
            )),
        }
    }

    fn veiled(&self, file: &str) -> Option<String> {
        if self.veil.is_empty() || !file.starts_with('/') {
            return None;
        }
        let known = self.veil.iter().find_map(|(prefix, name)| {
            Some(format!("{name}{}", file.strip_prefix(prefix.as_str())?))
        });
        Some(known.unwrap_or_else(|| String::from(Self::OUTSIDE)))
    }

    fn seeded(library: &str, veil: Vec<(String, String)>, other: bool) -> Stock {
        let file = Self::file(library, &veil).filter(|_| !other);
        if let Some(stock) = file.as_deref().and_then(Self::load) {
            return stock;
        }
        let mut seed = Stock {
            veil,
            ..Stock::default()
        };
        let verdict = Frontend::prepare(
            &Job {
                name: String::new(),
                path: String::from(Self::NAME),
                source: String::from(match other {
                    true => Self::OTHER,
                    false => Self::SEED,
                }),
                root: String::new(),
                within: String::new(),
                held: 0,
                edition: String::from(Job::EDITION),
                options: Vec::new(),
                shipped: Vec::new(),
                homes: Vec::new(),
                locals: Vec::new(),
                environment: Vec::new(),
                base: Seal::default(),
                told: false,
                profiles: Vec::new(),
            },
            library,
            &mut seed,
            &mut Workbench::default(),
            &mut Checked::default(),
            false,
        );
        let veil = std::mem::take(&mut seed.veil);
        seed.seal = Seal::of(&seed.functions);
        if let (Some(file), Outcome::Ready(_)) = (&file, &verdict.outcome) {
            seed.store(file);
        }
        Stock { veil, ..seed }
    }

    fn file(library: &str, veil: &[(String, String)]) -> Option<PathBuf> {
        let program = fs::read(std::env::current_exe().ok()?).ok()?;
        let folder = Path::new(library).parent()?;
        let name = format!("{}{:016x}", Self::PREFIX, Sources::mark(&program));
        Some(folder.join(match veil.is_empty() {
            true => name,
            false => format!(
                "{name}-{:016x}",
                Sources::mark(&Packet::of(&veil.to_vec()).0)
            ),
        }))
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
        if self.seal.length as usize > functions {
            self.seal = Seal::default();
        }
        self.functions.truncate(functions);
        self.image.truncate(image);
        self.reasons.truncate(reasons);
        self.indices
            .retain(|_, index| (*index as usize) < functions);
        self.pool
            .retain(|_, slot| ((*slot ^ Machine::ABSOLUTE) as usize) < image);
        self.statics
            .retain(|_, address| ((*address - Machine::BASE) as usize) < image);
        if self
            .runtime
            .iter()
            .any(|index| *index as usize >= functions)
        {
            self.runtime.clear();
        }
        self.checked = self.checked.min(functions as u32);
        if self.sent as usize > functions {
            self.sent = 0;
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Strict,
    Fill,
    Loose,
}

struct Makers<'tcx> {
    uniform: bool,
    settings: HashMap<CrateNum, (bool, bool, Vec<CrateNum>)>,
    split: bool,
    exported: Option<HashMap<(DefId, ty::GenericArgs<'tcx>), Vec<CrateNum>>>,
}

impl<'tcx> Makers<'tcx> {
    fn of(tcx: TyCtxt<'tcx>, profiles: &[String]) -> Makers<'tcx> {
        let named: HashMap<String, CrateNum> = tcx
            .crates(())
            .iter()
            .map(|krate| (tcx.crate_name(*krate).to_string(), *krate))
            .collect();
        let mut settings = HashMap::new();
        for profile in profiles {
            let parts: Vec<&str> = profile.split(Crates::PROFILED).collect();
            let [name, checks, shares, below] = parts[..] else {
                continue;
            };
            let Some(krate) = named.get(name) else {
                continue;
            };
            let below = below
                .split(',')
                .filter_map(|name| named.get(name).copied())
                .collect();
            settings.insert(*krate, (checks == "true", shares == "true", below));
        }
        let own = tcx.sess.overflow_checks();
        let uniform = settings.values().all(|(checks, _, _)| *checks == own);
        Makers {
            uniform,
            settings,
            split: false,
            exported: None,
        }
    }

    fn checks(&self, tcx: TyCtxt<'tcx>, maker: CrateNum) -> bool {
        if self.uniform || maker == LOCAL_CRATE {
            return tcx.sess.overflow_checks();
        }
        self.settings
            .get(&maker)
            .is_some_and(|(checks, _, _)| *checks)
    }

    fn shares(&self, tcx: TyCtxt<'tcx>, maker: CrateNum) -> bool {
        match maker == LOCAL_CRATE {
            true => tcx.sess.opts.share_generics(),
            false => self
                .settings
                .get(&maker)
                .is_some_and(|(_, shares, _)| *shares),
        }
    }

    fn reaches(&self, maker: CrateNum, other: CrateNum) -> bool {
        match (maker == LOCAL_CRATE, self.settings.get(&maker)) {
            (true, _) => true,
            (false, Some((_, _, below))) => {
                below.contains(&other) || !self.settings.contains_key(&other)
            }
            (false, None) => !self.settings.contains_key(&other),
        }
    }

    fn exporters(
        &mut self,
        tcx: TyCtxt<'tcx>,
        key: (DefId, ty::GenericArgs<'tcx>),
    ) -> Vec<CrateNum> {
        let exported = self.exported.get_or_insert_with(|| {
            let mut exported: HashMap<(DefId, ty::GenericArgs<'tcx>), Vec<CrateNum>> =
                HashMap::new();
            let glue = tcx.lang_items().drop_glue_fn();
            for krate in tcx.crates(()) {
                for (symbol, _) in tcx.exported_generic_symbols(*krate) {
                    let key = match *symbol {
                        rustc_middle::middle::exported_symbols::ExportedSymbol::Generic(
                            definition,
                            arguments,
                        ) => (definition, arguments),
                        rustc_middle::middle::exported_symbols::ExportedSymbol::DropGlue(ty) => {
                            match glue {
                                Some(glue) => (glue, tcx.mk_args(&[ty.into()])),
                                None => continue,
                            }
                        }
                        _ => continue,
                    };
                    exported.entry(key).or_default().push(*krate);
                }
            }
            exported
        });
        exported.get(&key).cloned().unwrap_or_default()
    }

    fn maker(&mut self, tcx: TyCtxt<'tcx>, caller: CrateNum, instance: Instance<'tcx>) -> CrateNum {
        if self.uniform {
            return LOCAL_CRATE;
        }
        let Some(definition) = instance.def.def_id_if_not_guaranteed_local_codegen() else {
            return caller;
        };
        if tcx.is_foreign_item(definition) {
            return definition.krate;
        }
        if definition.krate == caller {
            return caller;
        }
        let generic = instance.args.non_erasable_generics().next().is_some();
        let linked = match self.settings.contains_key(&definition.krate) {
            true => tcx.is_reachable_non_generic(definition),
            false => {
                !generic
                    && !instance.def.requires_inline(tcx)
                    && !tcx.cross_crate_inlinable(definition)
            }
        };
        if !generic && linked {
            return definition.krate;
        }
        let never = tcx.def_kind(definition).has_codegen_attrs()
            && tcx.codegen_fn_attrs(definition).inline == rustc_attr_ir::InlineAttr::Never;
        if !self.shares(tcx, caller) && !never {
            return caller;
        }
        if !generic {
            return caller;
        }
        let key = match instance.def {
            ty::InstanceKind::Item(item) => (item, instance.args),
            ty::InstanceKind::Shim(ty::ShimKind::DropGlue(_, Some(_))) => {
                match tcx.lang_items().drop_glue_fn() {
                    Some(glue) => (glue, instance.args),
                    None => return caller,
                }
            }
            _ => return caller,
        };
        let exporters = self.exporters(tcx, key);
        if exporters.contains(&caller) {
            return caller;
        }
        let reached: Vec<CrateNum> = exporters
            .into_iter()
            .filter(|exporter| self.reaches(caller, *exporter))
            .collect();
        let settings: Vec<bool> = reached
            .iter()
            .map(|exporter| self.checks(tcx, *exporter))
            .collect();
        if settings.windows(2).any(|pair| pair[0] != pair[1]) {
            self.split = true;
        }
        reached
            .into_iter()
            .min_by_key(|exporter| tcx.stable_crate_id(*exporter))
            .unwrap_or(caller)
    }
}

struct Lowering<'tcx> {
    tcx: TyCtxt<'tcx>,
    makers: Makers<'tcx>,
    making: CrateNum,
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
    indices: HashMap<(Instance<'tcx>, CrateNum), u32>,
    queue: VecDeque<(Instance<'tcx>, CrateNum, u32)>,
    image: Vec<u8>,
    pool: HashMap<Vec<u8>, u32>,
    allocations: HashMap<AllocId, u64>,
    stocked: HashMap<AllocId, u64>,
    statics: HashMap<DefId, u64>,
    reasons: Vec<String>,
    tracked: HashMap<DefId, bool>,
    marked: HashMap<PathBuf, Vec<usize>>,
    crafted: Vec<CrateNum>,
}

impl<'tcx> Lowering<'tcx> {
    const ENTRY: &'static str = entry_rule!();
    const WIDEST: u64 = 16;
    const RUN: &'static str = "run";
    const POST: &'static str = "post";
    const IDENTITY: &'static [&'static str] = &["thread", "current", "current_id"];
    const MAIN: &'static [&'static str] = &["thread", "main_thread", "set"];
    const CLOSER: &'static [&'static str] = &["rt", "cleanup"];
    const CALMED: &'static [&'static str] = &["panicking", "panic_count", "decrease"];
    const CAUGHT: &'static str = "__rust_panic_cleanup";
    const SAID: &'static [&'static str] = &["panicking", "payload_as_str"];
    const MIRI_TRACKED: &'static str = "cfg_attr(miri, track_caller)";
    const REFUSED: [(&'static str, &'static str); 3] = [
        ("std::env::args_os", "the arguments of the process"),
        ("std::env::vars_os", "the environment of the process"),
        (
            "std::thread::lifecycle::spawn_unchecked",
            "the start of a thread",
        ),
    ];

    fn program(
        tcx: TyCtxt<'tcx>,
        stock: &mut Stock,
        checked: &mut Checked,
        profiles: &[String],
    ) -> Result<Program, Vec<Finding>> {
        let loaded = Self::loaded(tcx, checked);
        if !loaded.is_empty() {
            return Err(loaded);
        }
        let allocating = Self::holders(tcx, |krate| tcx.has_global_allocator(krate));
        let Some(&holder) = allocating.first() else {
            return Self::passes(tcx, stock, profiles);
        };
        let ready = rustc_ast::expand::allocator::ALLOCATOR_METHODS
            .iter()
            .all(|method| {
                let name = rustc_ast::expand::allocator::global_fn_name(method.name);
                Self::allocator(tcx, Symbol::intern(&name))
                    .is_some_and(|found| tcx.is_mir_available(found.def_id()))
            });
        if !ready {
            let place = match holder == LOCAL_CRATE {
                true => String::from("the page"),
                false => format!("the crate `{}`", tcx.crate_name(holder)),
            };
            let names: Vec<String> = rustc_ast::expand::allocator::ALLOCATOR_METHODS
                .iter()
                .map(|method| {
                    format!(
                        "`{}`",
                        rustc_ast::expand::allocator::global_fn_name(method.name)
                    )
                })
                .collect();
            return Err(vec![Finding {
                position: None,
                text: format!(
                    "a global allocator in {place} of which the analysis does not find every function with MIR ({})",
                    names.join(", ")
                ),
            }]);
        }
        let mut own = Stock {
            closed: true,
            veil: stock.veil.clone(),
            ..Stock::default()
        };
        Self::passes(tcx, &mut own, profiles).map(|program| Program {
            stocked: 0,
            ..program
        })
    }

    fn allocator(tcx: TyCtxt<'tcx>, name: Symbol) -> Option<Instance<'tcx>> {
        let internal = CodegenFnAttrFlags::RUSTC_STD_INTERNAL_SYMBOL;
        let defines = |definition: DefId| {
            tcx.def_kind(definition) == DefKind::Fn
                && tcx.opt_item_name(definition) == Some(name)
                && tcx.codegen_fn_attrs(definition).flags.contains(internal)
        };
        let own = tcx
            .hir_body_owners()
            .map(LocalDefId::to_def_id)
            .find(|definition| defines(*definition));
        own.or_else(|| {
            Self::holders(tcx, |krate| tcx.has_global_allocator(krate))
                .into_iter()
                .filter(|krate| *krate != LOCAL_CRATE)
                .find_map(|krate| {
                    let count =
                        rustc_metadata::creader::CStore::from_tcx(tcx).num_def_ids_untracked(krate);
                    (0..count)
                        .map(|index| DefId {
                            krate,
                            index: DefIndex::from_usize(index),
                        })
                        .find(|definition| defines(*definition))
                })
        })
        .map(|definition| Instance::mono(tcx, definition))
    }

    fn loaded(tcx: TyCtxt<'tcx>, checked: &mut Checked) -> Vec<Finding> {
        let shipped = tcx.sess.target_tlib_path.dir.clone();
        let darwin = tcx.sess.target.is_like_darwin;
        let (toolchain, foreign): (Vec<CrateNum>, Vec<CrateNum>) =
            tcx.crates(()).iter().copied().partition(|krate| {
                tcx.crate_extern_paths(*krate)
                    .iter()
                    .any(|file| file.starts_with(&shipped))
            });
        let known: Vec<(Symbol, bool)> = toolchain
            .iter()
            .flat_map(|krate| {
                tcx.native_libraries(*krate).iter().map(|library| {
                    let framework = matches!(
                        library.kind,
                        rustc_structures::NativeLibKind::Framework { .. }
                    );
                    (library.name, framework)
                })
            })
            .collect();
        let mut findings: Vec<Finding> = tcx
            .hir_crate_items(())
            .definitions()
            .filter_map(|definition| Self::outside(tcx, darwin, definition.to_def_id()))
            .chain(Self::libraries(tcx, darwin, LOCAL_CRATE, &known))
            .collect();
        let mut current = Vec::new();
        for krate in foreign {
            let key = tcx.crate_hash(krate).as_u128();
            current.push(key);
            let found = checked.crates.entry(key).or_insert_with(|| {
                let count =
                    rustc_metadata::creader::CStore::from_tcx(tcx).num_def_ids_untracked(krate);
                (0..count)
                    .filter_map(|index| {
                        let definition = DefId {
                            krate,
                            index: DefIndex::from_usize(index),
                        };
                        Self::outside(tcx, darwin, definition)
                    })
                    .chain(Self::libraries(tcx, darwin, krate, &known))
                    .collect()
            });
            for finding in found.iter() {
                if !findings.contains(finding) {
                    findings.push(finding.clone());
                }
            }
        }
        checked.crates.retain(|key, _| current.contains(key));
        findings
    }

    fn libraries(
        tcx: TyCtxt<'tcx>,
        darwin: bool,
        krate: CrateNum,
        known: &[(Symbol, bool)],
    ) -> Vec<Finding> {
        let place = match krate == LOCAL_CRATE {
            true => String::from("the page"),
            false => format!("the crate `{}`", tcx.crate_name(krate)),
        };
        let mut findings: Vec<Finding> = Vec::new();
        for library in tcx.native_libraries(krate) {
            let named = known.iter().any(|(name, _)| *name == library.name)
                || (darwin && Loader::SYSTEM.contains(&library.name.as_str()));
            let allowed = !library.has_modifiers()
                && match library.kind {
                    rustc_structures::NativeLibKind::Unspecified
                    | rustc_structures::NativeLibKind::Dylib { .. } => named,
                    rustc_structures::NativeLibKind::Framework { .. } => {
                        darwin && known.contains(&(library.name, true))
                    }
                    _ => false,
                };
            let finding = Finding {
                position: None,
                text: format!(
                    "a native library the loader would load (`{}`{}), named by {place}",
                    library.name,
                    Loader::kind(library.kind, library.verbatim)
                ),
            };
            if !allowed && !findings.contains(&finding) {
                findings.push(finding);
            }
        }
        findings
    }

    fn outside(tcx: TyCtxt<'tcx>, darwin: bool, definition: DefId) -> Option<Finding> {
        let kind = tcx.def_kind(definition);
        let place = match definition.is_local() {
            true => String::from("the page"),
            false => format!("the crate `{}`", tcx.crate_name(definition.krate)),
        };
        let named = tcx.def_path_str(definition);
        let mut span = None;
        let text = match kind {
            DefKind::GlobalAsm => {
                format!("assembly at the level of the crate (`global_asm!`), `{named}` of {place}")
            }
            _ if !kind.has_codegen_attrs() => return None,
            _ => {
                let attributes = tcx.codegen_fn_attrs(definition);
                let what = match kind {
                    DefKind::Static { .. } => "the static",
                    _ => "the function",
                };
                let section = attributes
                    .link_section
                    .and_then(|section| Some((section, Loader::runs(darwin, section.as_str())?)));
                let excluded = CodegenFnAttrFlags::FOREIGN_ITEM
                    | CodegenFnAttrFlags::RUSTC_STD_INTERNAL_SYMBOL;
                let symbol = attributes
                    .symbol_name
                    .filter(|_| !attributes.flags.intersects(excluded));
                if let Some((section, when)) = section {
                    format!(
                        "a function the loader runs {when} (`{section}`), placed there by {what} `{named}` of {place}"
                    )
                } else if attributes.flags.contains(CodegenFnAttrFlags::NAKED) {
                    format!("a naked function, `{named}` of {place}")
                } else if attributes
                    .flags
                    .contains(CodegenFnAttrFlags::RUSTC_STD_INTERNAL_SYMBOL)
                    && !Self::allocating(tcx, definition)
                {
                    format!(
                        "an item marked as a symbol of the standard library (`#[rustc_std_internal_symbol]`), {what} `{named}` of {place}"
                    )
                } else if let Some(symbol) = symbol {
                    format!(
                        "an item exported under a fixed symbol name (`{symbol}`), {what} `{named}` of {place}"
                    )
                } else {
                    span = Some(Self::assembled(tcx, definition, kind)?);
                    format!(
                        "inline assembly (`asm!`) in `{named}` of {place}, which the compiler assembles also where it is never called"
                    )
                }
            }
        };
        let position = definition.is_local().then(|| {
            let span = span.unwrap_or_else(|| tcx.def_span(definition));
            let found = tcx
                .sess
                .source_map()
                .lookup_char_pos(span.source_callsite().lo());
            (found.line, found.col.0 + 1)
        });
        Some(Finding { position, text })
    }

    fn allocating(tcx: TyCtxt<'tcx>, definition: DefId) -> bool {
        let expansion = tcx.def_span(definition).ctxt().outer_expn_data();
        matches!(
            expansion.kind,
            rustc_span::hygiene::ExpnKind::Macro(rustc_span::hygiene::MacroKind::Attr, name)
                if name.as_str() == "global_allocator"
        )
    }

    fn assembled(tcx: TyCtxt<'tcx>, definition: DefId, kind: DefKind) -> Option<Span> {
        let bodied = matches!(
            kind,
            DefKind::Fn | DefKind::AssocFn | DefKind::Closure | DefKind::SyntheticCoroutineBody
        ) && tcx.is_mir_available(definition);
        if !bodied {
            return None;
        }
        tcx.optimized_mir(definition)
            .basic_blocks
            .iter()
            .map(|block| block.terminator())
            .find(|terminator| matches!(terminator.kind, mir::TerminatorKind::InlineAsm { .. }))
            .map(|terminator| terminator.source_info.span)
    }

    fn holders(tcx: TyCtxt<'tcx>, holds: impl Fn(CrateNum) -> bool) -> Vec<CrateNum> {
        std::iter::once(LOCAL_CRATE)
            .chain(tcx.crates(()).iter().copied())
            .filter(|krate| holds(*krate))
            .collect()
    }

    fn conflicts(tcx: TyCtxt<'tcx>) -> Vec<String> {
        let named = |krate: CrateNum| match krate == LOCAL_CRATE {
            true => String::from("this crate"),
            false => tcx.crate_name(krate).to_string(),
        };
        let mut found = Vec::new();
        let allocators = Self::holders(tcx, |krate| tcx.has_global_allocator(krate));
        if let [first, rest @ ..] = allocators.as_slice() {
            let place = match *first == LOCAL_CRATE {
                true => named(*first),
                false => format!("`{}`", named(*first)),
            };
            for other in rest {
                found.push(format!(
                    "the `#[global_allocator]` in {place} conflicts with global allocator in `{}`",
                    named(*other)
                ));
            }
        }
        let handlers = Self::holders(tcx, |krate| tcx.has_alloc_error_handler(krate));
        if let [first, rest @ ..] = handlers.as_slice() {
            for other in rest {
                found.push(format!(
                    "the `#[alloc_error_handler]` in `{}` conflicts with allocation error handler in `{}`",
                    named(*first),
                    named(*other)
                ));
            }
        }
        found
    }

    fn passes(
        tcx: TyCtxt<'tcx>,
        stock: &mut Stock,
        profiles: &[String],
    ) -> Result<Program, Vec<Finding>> {
        let crates: HashMap<u64, u128> = tcx
            .crates(())
            .iter()
            .map(|krate| {
                (
                    tcx.stable_crate_id(*krate).as_u64(),
                    tcx.crate_hash(*krate).as_u128(),
                )
            })
            .collect();
        let changed = stock
            .crates
            .iter()
            .any(|(krate, hash)| crates.get(krate).is_some_and(|now| now != hash));
        if changed || stock.image.len() > Gate::stock() {
            *stock = Stock {
                veil: std::mem::take(&mut stock.veil),
                ..Stock::default()
            };
        }
        stock.crates.extend(crates);
        let plan = if stock.closed {
            [Mode::Loose; 4]
        } else {
            [Mode::Strict, Mode::Fill, Mode::Strict, Mode::Loose]
        };
        let kept = stock.functions.len() as u32;
        let mut outcome = Err(Vec::new());
        for mode in plan {
            let mark = stock.mark();
            let mut lowering = Lowering::open(tcx, std::mem::take(stock), mode, profiles);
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

    fn open(
        tcx: TyCtxt<'tcx>,
        mut stock: Stock,
        mode: Mode,
        profiles: &[String],
    ) -> Lowering<'tcx> {
        if stock.image.is_empty() {
            stock.image = vec![0; 16];
        }
        let filling = mode == Mode::Fill;
        let crafted = tcx
            .crates(())
            .iter()
            .copied()
            .filter(|krate| {
                tcx.crate_extern_paths(*krate)
                    .iter()
                    .any(|file| Workbench::holds(file))
            })
            .collect();
        Lowering {
            tcx,
            makers: Makers::of(tcx, profiles),
            making: LOCAL_CRATE,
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
            tracked: HashMap::new(),
            marked: HashMap::new(),
            crafted,
        }
    }

    fn own(&self, definition: DefId) -> bool {
        definition.is_local() || self.crafted.contains(&definition.krate)
    }

    fn tracks(&mut self, def: ty::InstanceKind<'tcx>) -> bool {
        let tcx = self.tcx;
        if !def.requires_caller_location(tcx) {
            return false;
        }
        let definition = match def {
            ty::InstanceKind::Item(definition)
            | ty::InstanceKind::Virtual(definition, _)
            | ty::InstanceKind::Shim(ty::ShimKind::VTable(definition)) => definition,
            _ => return true,
        };
        if self.own(definition) {
            return true;
        }
        if let Some(known) = self.tracked.get(&definition) {
            return *known;
        }
        let key = format!("{:?}", tcx.def_path_hash(definition));
        let written = match self.stock.tracked.get(&key) {
            Some(known) => *known,
            None => {
                let written =
                    rustc_attr_ir::find_attr!(tcx, definition, TrackCaller(span) => *span)
                        .is_none_or(|span| !self.for_miri(span));
                self.stock.tracked.insert(key, written);
                written
            }
        };
        self.tracked.insert(definition, written);
        written
    }

    fn for_miri(&mut self, span: Span) -> bool {
        let place = self.tcx.sess.source_map().lookup_char_pos(span.lo());
        let FileName::Real(name) = &place.file.name else {
            return false;
        };
        let path = match name.local_path() {
            Some(local) => local.to_path_buf(),
            None => {
                let shown = name.path(RemapPathScopeComponents::DIAGNOSTICS);
                let Ok(rest) = shown.strip_prefix(Stock::TOOLCHAIN.trim_end_matches('/')) else {
                    return false;
                };
                let Ok(real) = fs::canonicalize(Library::TOOLCHAIN) else {
                    return false;
                };
                real.join(rest)
            }
        };
        let marked = self.marked.entry(path.clone()).or_insert_with(|| {
            let text = fs::read_to_string(&path).unwrap_or_default();
            let lines = text.lines().enumerate();
            lines
                .filter(|(_, line)| line.contains(Self::MIRI_TRACKED))
                .map(|(index, _)| index + 1)
                .collect()
        });
        marked.contains(&place.line)
    }

    fn pass(&mut self) -> Result<Program, Vec<Finding>> {
        let run = self.entry(Self::RUN, true);
        let post = self.entry(Self::POST, false);
        let viewer = self.viewer();
        let (Ok(Some(run)), Ok(post), Some(viewer)) = (run, post, viewer) else {
            return Err(std::mem::take(&mut self.findings));
        };
        let run = self.started(run);
        let post = post.map(|post| self.started(post));
        let viewer = self.function(viewer);
        let known =
            (self.stock.runtime.len() == Program::AROUND).then(|| self.stock.runtime.clone());
        let Some(around) = known.or_else(|| self.around()) else {
            return Err(std::mem::take(&mut self.findings));
        };
        while let Some((instance, maker, index)) = self.queue.pop_front() {
            if self.missed {
                break;
            }
            self.stocking = index < self.base;
            self.making = maker;
            let function = self.build(instance);
            self.making = LOCAL_CRATE;
            if self.stocking {
                self.stock.functions[index as usize] = function;
            } else {
                self.functions[(index - self.base) as usize] = Some(function);
            }
            self.stocking = false;
        }
        if self.makers.split {
            self.findings.push(Finding {
                position: None,
                text: String::from(
                    "two libraries share an instance of a generic function with other overflow checks, and which of them the page would take is not followed yet",
                ),
            });
        }
        if self.missed || self.mode == Mode::Fill {
            return Err(std::mem::take(&mut self.findings));
        }
        if !self.findings.is_empty() {
            self.findings.sort_by_key(|finding| finding.position);
            return Err(std::mem::take(&mut self.findings));
        }
        let stocked = self.stock.functions.len();
        let from = (self.stock.sent as usize).min(stocked);
        let mut functions = self.stock.functions[from..].to_vec();
        functions.extend(std::mem::take(&mut self.functions).into_iter().flatten());
        let kept = &self.stock.functions;
        let find = |index: u32| match (index as usize).checked_sub(from) {
            Some(own) => functions.get(own),
            None => kept.get(index as usize),
        };
        let unchecked = (self.stock.checked as usize).min(from + functions.len());
        let wrong: Vec<Finding> = (unchecked..from + functions.len())
            .filter_map(|index| find(index as u32))
            .flat_map(|function| function.mismatched(find))
            .map(|text| Finding {
                position: None,
                text,
            })
            .collect();
        if !wrong.is_empty() {
            return Err(wrong);
        }
        self.stock.checked = stocked as u32;
        self.stock.sent = stocked as u32;
        let mut image = self.stock.image.clone();
        image.resize(self.start, 0);
        image.extend(std::mem::take(&mut self.image));
        image.resize(image.len() + 16, 0);
        let mut reasons = self.stock.reasons.clone();
        reasons.extend(std::mem::take(&mut self.reasons));
        Ok(Program {
            shared: Shared::default(),
            functions,
            from: from as u32,
            stocked: stocked as u32,
            run,
            post,
            viewer,
            around,
            image,
            reasons,
            kept: 0,
            added: 0,
            seal: match self.stock.seal.length as usize <= stocked {
                true => self.stock.seal,
                false => Seal::default(),
            },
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
                    ty::Adt(definition, _) => !self.own(definition.did()),
                    ty::Foreign(definition)
                    | ty::FnDef(definition, _)
                    | ty::Closure(definition, _)
                    | ty::Coroutine(definition, _)
                    | ty::CoroutineClosure(definition, _) => !self.own(*definition),
                    ty::Dynamic(predicates, _) => {
                        predicates
                            .principal_def_id()
                            .is_none_or(|definition| !self.own(definition))
                            && predicates
                                .auto_traits()
                                .all(|definition| !self.own(definition))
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
            ty::InstanceKind::Shim(ty::ShimKind::ClosureOnce { closure, .. }) => !self.own(closure),
            ty::InstanceKind::Shim(ty::ShimKind::VTable(_))
            | ty::InstanceKind::Shim(ty::ShimKind::Reify(..)) => true,
            _ => false,
        };
        shape
            && !self.own(instance.def_id())
            && instance.args.types().all(clean)
            && instance
                .args
                .consts()
                .all(|constant| matches!(constant.kind(), ty::ConstKind::Value(_)))
    }

    fn kept(&mut self, instance: Instance<'tcx>, maker: CrateNum) -> Option<u32> {
        if !self.pure(instance) {
            return None;
        }
        let declared = if self.tcx.is_foreign_item(instance.def_id()) {
            " declared"
        } else {
            ""
        };
        let checks = match self.makers.checks(self.tcx, maker) {
            true => "",
            false => " unchecked",
        };
        let made = match self.makers.uniform {
            true => String::new(),
            false => format!(" made by {}", self.tcx.crate_name(maker)),
        };
        let key = format!(
            "{}{declared}{checks}{made}",
            self.tcx.symbol_name(instance).name
        );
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
                    variadic: false,
                    align: Function::ALIGN,
                    origin: None,
                });
                self.stock.indices.insert(key, index);
                self.queue.push_back((instance, maker, index));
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

    fn entry(&mut self, name: &'static str, required: bool) -> Result<Option<Found>, ()> {
        let tcx = self.tcx;
        let found = tcx.hir_body_owners().find(|owner| {
            tcx.def_kind(*owner) == DefKind::Fn
                && tcx.item_name(owner.to_def_id()).as_str() == name
                && tcx.local_parent(*owner) == CRATE_DEF_ID
                && (required || tcx.visibility(*owner).is_public())
        });
        let Some(owner) = found else {
            if !required {
                return Ok(None);
            }
            self.findings.push(Finding {
                position: None,
                text: format!("the entry point `pub fn {name}` {} is missing", Self::ENTRY),
            });
            return Err(());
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
                Ok(Some(Found {
                    name,
                    owner,
                    parameters,
                    output,
                }))
            }
            _ => {
                let text = format!("the entry point must be `pub fn {name}` {}", Self::ENTRY);
                self.report(tcx.def_span(owner), text);
                Err(())
            }
        }
    }

    fn started(
        &mut self,
        Found {
            name,
            owner,
            parameters,
            output,
        }: Found,
    ) -> Entry {
        let tcx = self.tcx;
        let instance = Instance::mono(tcx, owner.to_def_id());
        let location = match self.tracks(instance.def) {
            true => self.located(tcx.def_span(owner)),
            false => 0,
        };
        Entry {
            name: String::from(name),
            function: self.function(instance),
            location,
            parameters,
            output,
        }
    }

    fn absent(&self, ty: Ty<'tcx>) -> Option<(u8, u8, u64)> {
        let tcx = self.tcx;
        let cx = LayoutCx::new(tcx, self.env);
        let layout = tcx.layout_of(self.env.as_query_input(ty)).ok()?;
        let Variants::Multiple {
            tag,
            tag_encoding:
                TagEncoding::Niche {
                    untagged_variant,
                    niche_variants,
                    niche_start,
                },
            tag_field,
            ..
        } = &layout.variants
        else {
            return None;
        };
        let (none, some) = (VariantIdx::from_u32(0), VariantIdx::from_u32(1));
        let single = niche_variants.start == none && niche_variants.last == none;
        let payload = layout.for_variant(&cx, some).fields.offset(0).bytes();
        let at = layout.fields.offset(tag_field.as_usize()).bytes();
        let width = tag.size(&tcx).bytes();
        let fits = at + width <= layout.size.bytes() && width <= 8;
        (*untagged_variant == some && single && payload == 0 && fits).then_some((
            at as u8,
            width as u8,
            *niche_start as u64,
        ))
    }

    fn optional(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        match ty.kind() {
            ty::Adt(definition, arguments)
                if Some(definition.did()) == self.tcx.lang_items().option_type() =>
            {
                Some(arguments.type_at(0))
            }
            _ => None,
        }
    }

    fn owned(&self, ty: Ty<'tcx>) -> bool {
        matches!(ty.kind(), ty::Adt(definition, _) if Some(definition.did()) == self.tcx.lang_items().string())
    }

    fn response(&self, ty: Ty<'tcx>) -> Option<Output> {
        let tcx = self.tcx;
        let ty::Adt(definition, _) = ty.kind() else {
            return None;
        };
        let cx = LayoutCx::new(tcx, self.env);
        let layout = tcx.layout_of(self.env.as_query_input(ty)).ok()?;
        let fields = &definition.non_enum_variant().fields;
        if fields.len() != 3 {
            return None;
        }
        let (mut status, mut location, mut body) = (None, None, None);
        for (index, field) in fields.iter().enumerate() {
            let part = layout.field(&cx, index).ty;
            let offset = layout.fields.offset(index).bytes() as u32;
            match field.name.as_str() {
                "status" if part == tcx.types.u16 => status = Some(offset),
                "location" if self.optional(part).is_some_and(|inner| self.owned(inner)) => {
                    location = self.absent(part).map(|absent| (offset, absent));
                }
                "body" if self.owned(part) => body = Some(offset),
                _ => return None,
            }
        }
        let (status, (location, (at, width, none)), body) = (status?, location?, body?);
        Some(Output::Page {
            status,
            location,
            at,
            width,
            none,
            body,
        })
    }

    fn size(&self, ty: Ty<'tcx>) -> u64 {
        self.tcx
            .layout_of(self.env.as_query_input(ty))
            .map_or(0, |layout| layout.size.bytes())
    }

    fn shape(&self, ty: Ty<'tcx>) -> Option<Shape> {
        match ty.kind() {
            ty::Int(_) | ty::Uint(_) if self.size(ty) <= Self::WIDEST => Some(Shape::Integer {
                size: self.size(ty) as u8,
                signed: ty.is_signed(),
            }),
            ty::Bool => Some(Shape::Flag),
            ty::Ref(_, inner, ty::Mutability::Not) if inner.is_str() => Some(Shape::Text),
            ty::Adt(..)
                if self.optional(ty).is_some_and(|inner| {
                    matches!(inner.kind(), ty::Ref(_, text, ty::Mutability::Not) if text.is_str())
                }) =>
            {
                let (at, width, none) = self.absent(ty).filter(|_| self.size(ty) == 16)?;
                Some(Shape::MaybeText { at, width, none })
            }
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
            ty::Adt(definition, _) if definition.is_struct() => self.response(ty),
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

    fn spot(&self, span: Span) -> (String, u32, u32) {
        let topmost = span.ctxt().outer_expn().expansion_cause().unwrap_or(span);
        let caller = self.tcx.sess.source_map().lookup_char_pos(topmost.lo());
        (
            caller
                .file
                .name
                .display(RemapPathScopeComponents::MACRO)
                .to_string_lossy()
                .into_owned(),
            caller.line as u32,
            caller.col_display as u32 + 1,
        )
    }

    fn located(&mut self, span: Span) -> u64 {
        let (file, line, column) = self.spot(span);
        let location = match self.stock.veiled(&file) {
            Some(veiled) => self
                .tcx
                .const_caller_location(Symbol::intern(&veiled), line, column),
            None => self.tcx.span_as_caller_location(span),
        };
        match location {
            mir::ConstValue::Scalar(Scalar::Ptr(pointer, _)) => {
                let (provenance, offset) = pointer.prov_and_relative_offset();
                self.allocation(provenance.alloc_id())
                    .wrapping_add(offset.bytes())
            }
            _ => 0,
        }
    }

    fn around(&mut self) -> Option<Vec<u32>> {
        let tcx = self.tcx;
        let paths = [Self::IDENTITY, Self::MAIN, Self::CLOSER, Self::CALMED];
        let found = paths.map(|path| self.runtime(path));
        let said = self.runtime(Self::SAID);
        let caught = self.defined(Symbol::intern(Self::CAUGHT));
        if caught.is_none() {
            self.findings.push(Finding {
                position: None,
                text: format!("the standard library has no `{}`", Self::CAUGHT),
            });
        }
        let ([Some(identity), Some(main), Some(closer), Some(calmed)], Some(caught), Some(said)) =
            (found, caught, said)
        else {
            return None;
        };
        let signature = caught.ty(tcx, self.env).fn_sig(tcx);
        let payload = tcx
            .normalize_erasing_late_bound_regions(self.env, signature)
            .output();
        let dropped = Instance::resolve_drop_glue(tcx, payload);
        let place = tcx.caller_location_ty().builtin_deref(true)?;
        let method = tcx
            .get_diagnostic_item(Symbol::intern("ToString"))
            .and_then(|shown| {
                tcx.associated_items(shown)
                    .filter_by_name_unhygienic(Symbol::intern("to_string"))
                    .next()
                    .map(|item| item.def_id)
            })?;
        let placed = Instance::expect_resolve(
            tcx,
            self.env,
            method,
            tcx.mk_args(&[place.into()]),
            DUMMY_SP,
        );
        let text = tcx
            .normalize_erasing_late_bound_regions(self.env, placed.ty(tcx, self.env).fn_sig(tcx))
            .output();
        let unplaced = Instance::resolve_drop_glue(tcx, text);
        let listed: [Instance<'tcx>; Program::AROUND] = [
            identity, main, closer, calmed, caught, dropped, said, placed, unplaced,
        ];
        let indices: Vec<u32> = listed
            .into_iter()
            .map(|instance| self.function(instance))
            .collect();
        if self.mode == Mode::Fill && indices.iter().all(|index| *index < self.base) {
            self.stock.runtime = indices.clone();
        }
        Some(indices)
    }

    fn defined(&self, name: Symbol) -> Option<Instance<'tcx>> {
        let tcx = self.tcx;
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

    fn runtime(&mut self, path: &[&str]) -> Option<Instance<'tcx>> {
        let found = self.found(path);
        if found.is_none() {
            self.findings.push(Finding {
                position: None,
                text: format!("the standard library has no `{}`", path.join("::")),
            });
        }
        found
    }

    fn found(&self, path: &[&str]) -> Option<Instance<'tcx>> {
        let tcx = self.tcx;
        let library = tcx
            .crates(())
            .iter()
            .find(|krate| tcx.crate_name(**krate).as_str() == "std")
            .map(|krate| krate.as_def_id());
        let found = library.and_then(|library| {
            path.iter()
                .enumerate()
                .try_fold(library, |module, (depth, name)| {
                    let kind = if depth + 1 == path.len() {
                        DefKind::Fn
                    } else {
                        DefKind::Mod
                    };
                    tcx.module_children(module)
                        .iter()
                        .find_map(|child| match child.res {
                            rustc_hir::def::Res::Def(found, definition)
                                if found == kind && child.ident.name.as_str() == *name =>
                            {
                                Some(definition)
                            }
                            _ => None,
                        })
                })
        });
        found.map(|definition| Instance::mono(tcx, definition))
    }

    fn linked(&self, instance: Instance<'tcx>) -> Option<Instance<'tcx>> {
        let tcx = self.tcx;
        let definition = instance.def_id();
        let name = tcx
            .is_foreign_item(definition)
            .then(|| tcx.item_name(definition))?;
        if !name.as_str().starts_with("__rust_") {
            return None;
        }
        if let Some(own) = Self::allocator(tcx, name) {
            return Some(own);
        }
        if Host::system(name.as_str()).is_some() {
            return None;
        }
        self.defined(name)
    }

    fn function(&mut self, instance: Instance<'tcx>) -> u32 {
        let maker = self.makers.maker(self.tcx, self.making, instance);
        if let Some(index) = self.indices.get(&(instance, maker)) {
            return *index;
        }
        if let Some(defined) = self.linked(instance) {
            let index = self.function(defined);
            self.indices.insert((instance, maker), index);
            return index;
        }
        let index = match self.kept(instance, maker) {
            Some(index) => index,
            None => {
                self.tainted |= self.stocking;
                let index = self.base + self.functions.len() as u32;
                self.functions.push(None);
                self.queue.push_back((instance, maker, index));
                index
            }
        };
        self.indices.insert((instance, maker), index);
        index
    }

    fn checks(&self) -> bool {
        self.makers.checks(self.tcx, self.making)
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
            (!self.own(definition)).then(|| format!("{:?}", self.tcx.def_path_hash(definition)));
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
            let start = self.reserve(8, 8);
            let address = Machine::BASE + start as u64;
            let value = match Host::system(&name) {
                Some((parameters, result, host)) => {
                    let function = self.symbol(name, parameters, result, host, result);
                    Machine::FUNCTIONS + 16 * u64::from(self.shelve(function))
                }
                None if name == Host::MODULE => address,
                None => 0,
            };
            self.span(start, 8).copy_from_slice(&value.to_le_bytes());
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
            variadic: false,
            align: Function::ALIGN,
            origin: None,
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
        let refused = Self::REFUSED.iter().find(|(path, _)| *path == name);
        match instance.def {
            ty::InstanceKind::Item(_) if tcx.is_foreign_item(definition) => {
                self.foreign(instance, name)
            }
            ty::InstanceKind::Item(_) if refused.is_some() => {
                let reason = refused.map_or_else(String::new, |(_, reason)| String::from(*reason));
                self.stub(name, reason)
            }
            ty::InstanceKind::Intrinsic(_)
            | ty::InstanceKind::LlvmIntrinsic(_)
            | ty::InstanceKind::Virtual(..) => {
                let reason = format!("an indirect use of `{name}`");
                self.stub(name, reason)
            }
            ty::InstanceKind::Item(_)
                if !tcx.is_mir_available(definition)
                    && !matches!(tcx.def_kind(definition), DefKind::Ctor(..)) =>
            {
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
            variadic: false,
            align: Function::ALIGN,
            origin: None,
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
        parameters.retain(|(_, size)| *size > 0);
        let slots: Vec<u32> = parameters.iter().map(|(offset, _)| *offset).collect();
        let item = tcx.item_name(instance.def_id());
        let linked = tcx.codegen_fn_attrs(instance.def_id()).symbol_name;
        let sizes: Vec<u32> = parameters.iter().map(|(_, size)| *size).collect();
        let system = linked
            .and_then(|linked| Host::system(linked.as_str()))
            .or_else(|| Host::system(item.as_str()));
        if let Some((listed, _, host)) = system {
            let sizes = match signature.c_variadic() && listed.len() > sizes.len() {
                true => listed,
                false => sizes.as_slice(),
            };
            return Function {
                variadic: signature.c_variadic(),
                ..self.symbol(name, sizes, result, host, result)
            };
        }
        let math = linked
            .and_then(|linked| Host::math(linked.as_str()))
            .or_else(|| Host::math(item.as_str()));
        if let Some((host, size)) = math {
            return self.symbol(name, &sizes, result, host, size);
        }
        if matches!(
            item.as_str(),
            "__rust_no_alloc_shim_is_unstable_v2"
                | "miri_promise_symbolic_alignment"
                | "miri_spin_loop"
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
            variadic: false,
            align: Function::ALIGN,
            origin: None,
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
        let described = tcx
            .normalize_erasing_late_bound_regions(self.env, describe.ty(tcx, self.env).fn_sig(tcx))
            .output();
        let dropped = self.function(Instance::resolve_drop_glue(tcx, described));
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
                function: dropped,
                arguments: 1,
                dst: shown,
                next: 5,
            },
            Op::Call {
                function: handler,
                arguments: 0,
                dst: 0,
                next: 6,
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
    widest: u32,
    code: Vec<Op>,
    labels: Vec<u32>,
    lists: Vec<Vec<u32>>,
    tables: Vec<Table>,
    landing: Option<u32>,
    landings: Vec<(u32, u32)>,
    fatal: Option<u32>,
    traced: bool,
    file: Option<String>,
    sites: Vec<Marker>,
}

impl<'a, 'tcx> Scope<'a, 'tcx> {
    const UNBOUND: u32 = u32::MAX;

    fn lower(owner: &'a mut Lowering<'tcx>, instance: Instance<'tcx>, name: String) -> Function {
        let tcx = owner.tcx;
        let body = tcx.instance_mir(instance.def);
        let owner_traces = owner.own(instance.def_id());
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
            widest: 0,
            code: Vec::new(),
            labels: vec![Self::UNBOUND; body.basic_blocks.len()],
            lists: Vec::new(),
            tables: Vec::new(),
            landing: None,
            landings: Vec::new(),
            fatal: None,
            traced: owner_traces,
            file: None,
            sites: Vec::new(),
        };
        let mut sizes = Vec::new();
        let mut widest = None;
        for declaration in body.local_decls.iter() {
            let ty = scope.mono(declaration.ty);
            let (size, align) = scope
                .layout(ty, declaration.source_info.span)
                .map_or((0, 1), |layout| (layout.size.bytes(), layout.align.bytes()));
            if align > u64::from(Function::WIDEST) {
                widest = Some(declaration.source_info.span);
            }
            let offset = scope.temp(size, align);
            scope.locals.push(offset);
            sizes.push(size as u32);
        }
        scope.code.clear();
        if let Some(span) = widest {
            let reason = format!(
                "a value on the stack that is aligned to more than {} bytes",
                Function::WIDEST
            );
            let _: Option<()> = scope.unsupported(span, reason);
        }
        if scope.owner.tracks(instance.def) {
            scope.location = Some(scope.temp(8, 8));
        }
        scope.floor = scope.top;
        for (block, data) in body.basic_blocks.iter_enumerated() {
            scope.bind(block.as_u32());
            for statement in &data.statements {
                scope.top = scope.floor;
                scope.mark(statement.source_info);
                scope.statement(statement);
            }
            scope.top = scope.floor;
            scope.mark(data.terminator().source_info);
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
        parameters.retain(|(_, size)| *size > 0);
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
            variadic: false,
            align: self.widest.max(Function::ALIGN),
            origin: self.file.map(|file| {
                Box::new(Origin {
                    file,
                    sites: self.sites,
                })
            }),
        }
    }

    fn mark(&mut self, info: mir::SourceInfo) {
        if !self.traced {
            return;
        }
        let mut info = info;
        loop {
            let scope = &self.body.source_scopes[info.scope];
            if let Some((_, site)) = scope.inlined {
                info.span = site;
            }
            match scope.inlined_parent_scope {
                Some(parent) => info.scope = parent,
                None => break,
            }
        }
        let (file, line, column) = self.owner.spot(info.span);
        let home = self.file.get_or_insert_with(|| file.clone());
        let (line, column) = match *home == file {
            true => (line, column),
            false => (0, 0),
        };
        let pc = self.code.len() as u32;
        match self.sites.last_mut() {
            Some(last) if (last.line, last.column) == (line, column) => {}
            Some(last) if last.pc == pc => (last.line, last.column) = (line, column),
            _ => self.sites.push(Marker { pc, line, column }),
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
        let align = align.clamp(1, u64::from(Function::WIDEST)) as u32;
        self.widest = self.widest.max(align);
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
                let on = match check {
                    mir::RuntimeChecks::UbChecks => false,
                    mir::RuntimeChecks::OverflowChecks => self.owner.checks(),
                    other => other.value(self.owner.tcx.sess),
                };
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

    fn passed(
        &mut self,
        operand: &mir::Operand<'tcx>,
        span: Span,
    ) -> Option<(u32, TyAndLayout<'tcx>)> {
        let (spot, layout) = self.operand(operand, span)?;
        if layout.is_sized() {
            return Some((self.slot(spot, layout.size.bytes()), layout));
        }
        let pointer = self.layout(Ty::new_mut_ptr(self.owner.tcx, layout.ty), span)?;
        let dst = self.temp(pointer.size.bytes(), 8);
        self.refer(dst, spot, true, span)?;
        Some((dst, pointer))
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
        if let (ty::Pat(source, _), ty::Pat(target, _)) = (source.kind(), target.kind()) {
            return self.unsize(dst, src, *source, *target, span);
        }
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
                    (ty::Dynamic(before, _), ty::Dynamic(after, _)) => {
                        let (old, new) = (before.principal_def_id(), after.principal_def_id());
                        let slot = if old == new || new.is_none() {
                            None
                        } else {
                            tcx.supertrait_vtable_slot((from, to))
                        };
                        match slot {
                            Some(slot) => self.emit(Op::Load {
                                dst: dst + 8,
                                pointer: src + 8,
                                offset: 8 * slot as i32,
                                size: 8,
                            }),
                            None => self.copy(dst + 8, src + 8, 8),
                        }
                    }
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
        let mut info = info;
        loop {
            let scope = &self.body.source_scopes[info.scope];
            if let Some((callee, site)) = scope.inlined {
                if !self.owner.tracks(callee.def) {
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
        let address = self.owner.located(span);
        self.owner.scalar(&address.to_le_bytes())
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
                fn_span,
                ..
            } => {
                let info = mir::SourceInfo {
                    span: *fn_span,
                    ..info
                };
                return self.call(func, args, *destination, *target, info);
            }
            mir::TerminatorKind::Assert { msg, target, .. }
                if msg.is_optional_overflow_check() && !self.owner.checks() =>
            {
                self.emit(Op::Jump {
                    target: target.as_u32(),
                })
            }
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
            values.push(self.passed(&argument.node, span)?);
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
                let slots = self.flatten(&values, false);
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

    fn flatten(&self, values: &[(u32, TyAndLayout<'tcx>)], untupled: bool) -> Vec<u32> {
        let (whole, spread) = match values.split_last() {
            Some((last, rest)) if untupled => (rest, Some(last)),
            _ => (values, None),
        };
        let mut slots: Vec<u32> = whole
            .iter()
            .filter(|(_, layout)| layout.size.bytes() > 0)
            .map(|(slot, _)| *slot)
            .collect();
        if let Some((tuple, layout)) = spread {
            for field in 0..layout.fields.count() {
                if layout.field(&self.cx(), field).size.bytes() > 0 {
                    slots.push(tuple + layout.fields.offset(field).bytes() as u32);
                }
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
        let mut slots = self.flatten(&values, untupled);
        if self.owner.tracks(instance.def) {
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
                let mut slots = self.flatten(&values, untupled);
                if self.owner.tracks(instance.def) {
                    slots.push(self.caller(info));
                }
                let arguments = self.list(slots);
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

    fn lanes(&mut self, layout: TyAndLayout<'tcx>, span: Span) -> Option<(u32, TyAndLayout<'tcx>)> {
        if !layout.ty.is_simd() {
            return self.unsupported(span, format!("a vector operation on `{}`", layout.ty));
        }
        let (count, element) = layout.ty.simd_size_and_type(self.owner.tcx);
        let element = self.layout(element, span)?;
        if element.size.bytes() > 8 || count > 64 {
            return self.unsupported(span, format!("a vector of the type `{}`", layout.ty));
        }
        Some((count as u32, element))
    }

    fn widened(&mut self, dst: u32, src: u32, width: u64) {
        if width == 8 {
            self.copy(dst, src, 8);
        } else {
            self.emit(Op::Cast {
                dst,
                src,
                from: width as u8,
                source: Kind::Unsigned,
                to: 8,
                target: Kind::Unsigned,
            });
        }
    }

    fn vector(&mut self, name: &str, call: &Outgoing<'tcx>) -> Option<Handled> {
        let (values, dst, layout, span) = (&call.values, call.dst, call.layout, call.info.span);
        let slot = |index: usize| {
            values
                .get(index)
                .map_or(Machine::ABSOLUTE, |(slot, _)| *slot)
        };
        let given = values.first().map(|(_, layout)| *layout);
        let each = match name {
            "simd_add" => Some(Binary::Add),
            "simd_sub" => Some(Binary::Sub),
            "simd_mul" => Some(Binary::Mul),
            "simd_div" => Some(Binary::Div),
            "simd_rem" => Some(Binary::Rem),
            "simd_and" => Some(Binary::And),
            "simd_or" => Some(Binary::Or),
            "simd_xor" => Some(Binary::Xor),
            "simd_shl" => Some(Binary::Shl),
            "simd_shr" => Some(Binary::Shr),
            _ => None,
        };
        let order = match name {
            "simd_eq" => Some(Binary::Eq),
            "simd_ne" => Some(Binary::Ne),
            "simd_lt" => Some(Binary::Lt),
            "simd_le" => Some(Binary::Le),
            "simd_gt" => Some(Binary::Gt),
            "simd_ge" => Some(Binary::Ge),
            _ => None,
        };
        if let Some(op) = each {
            let (count, element) = self.lanes(layout, span)?;
            let (width, kind) = (element.size.bytes(), Self::kind(element.ty));
            for lane in 0..count {
                let at = lane * width as u32;
                self.arithmetic(op, kind, width, dst + at, slot(0) + at, slot(1) + at);
            }
            return Some(Handled::Inline);
        }
        if let Some(op) = order {
            let (count, element) = self.lanes(given?, span)?;
            let (_, mask) = self.lanes(layout, span)?;
            let (width, kind) = (element.size.bytes(), Self::kind(element.ty));
            let wide = mask.size.bytes();
            let (holds, zero) = (self.temp(8, 8), self.owner.scalar(&0u64.to_le_bytes()));
            let result = self.temp(u64::from(count) * wide, 16);
            for lane in 0..count {
                let at = lane * width as u32;
                self.copy(holds, zero, 8);
                self.arithmetic(op, kind, width, holds, slot(0) + at, slot(1) + at);
                self.arithmetic(Binary::Sub, Kind::Unsigned, 8, holds, zero, holds);
                self.copy(result + lane * wide as u32, holds, wide);
            }
            self.copy(dst, result, u64::from(count) * wide);
            return Some(Handled::Inline);
        }
        match name {
            "simd_splat" => {
                let (count, element) = self.lanes(layout, span)?;
                if element.size.bytes() > 0 {
                    self.emit(Op::Fill {
                        dst,
                        src: slot(0),
                        size: element.size.bytes() as u32,
                        count,
                    });
                }
            }
            "simd_bitmask" => {
                let (count, element) = self.lanes(given?, span)?;
                let width = element.size.bytes();
                if layout.size.bytes() > 8 {
                    return self
                        .unsupported(span, String::from("a bit mask of more than 64 lanes"));
                }
                let (total, bit) = (self.temp(8, 8), self.temp(8, 8));
                let zero = self.owner.scalar(&0u64.to_le_bytes());
                let top = self.owner.scalar(&(8 * width - 1).to_le_bytes());
                self.copy(total, zero, 8);
                for lane in 0..count {
                    self.widened(bit, slot(0) + lane * width as u32, width);
                    let by = self.owner.scalar(&u64::from(lane).to_le_bytes());
                    self.arithmetic(Binary::Shr, Kind::Unsigned, 8, bit, bit, top);
                    self.arithmetic(Binary::Shl, Kind::Unsigned, 8, bit, bit, by);
                    self.arithmetic(Binary::Or, Kind::Unsigned, 8, total, total, bit);
                }
                self.copy(dst, total, layout.size.bytes());
            }
            "simd_shuffle" => {
                let (count, element) = self.lanes(given?, span)?;
                let (picked, _) = self.lanes(layout, span)?;
                let width = element.size.bytes();
                let whole = u64::from(count) * width;
                let both = self.temp(2 * whole, 16);
                self.copy(both, slot(0), whole);
                self.copy(both + whole as u32, slot(1), whole);
                let base = self.address(Spot::Slot(both));
                let result = self.temp(u64::from(picked) * width, 16);
                let (index, place) = (self.temp(8, 8), self.temp(8, 8));
                for lane in 0..picked {
                    self.widened(index, slot(2) + 4 * lane, 4);
                    self.emit(Op::Offset {
                        dst: place,
                        pointer: base,
                        index,
                        stride: width as u32,
                    });
                    self.emit(Op::Load {
                        dst: result + lane * width as u32,
                        pointer: place,
                        offset: 0,
                        size: width as u32,
                    });
                }
                self.copy(dst, result, u64::from(picked) * width);
            }
            "simd_select" => {
                let (count, element) = self.lanes(layout, span)?;
                let width = element.size.bytes();
                let ones = self.owner.scalar(&u64::MAX.to_le_bytes()[..width as usize]);
                let (taken, other) = (self.temp(8, 8), self.temp(8, 8));
                for lane in 0..count {
                    let at = lane * width as u32;
                    let (mask, yes, no) = (slot(0) + at, slot(1) + at, slot(2) + at);
                    self.arithmetic(Binary::And, Kind::Unsigned, width, taken, yes, mask);
                    self.arithmetic(Binary::Xor, Kind::Unsigned, width, other, mask, ones);
                    self.arithmetic(Binary::And, Kind::Unsigned, width, other, other, no);
                    self.arithmetic(Binary::Or, Kind::Unsigned, width, dst + at, taken, other);
                }
            }
            "simd_reduce_any" | "simd_reduce_all" | "simd_reduce_or" | "simd_reduce_and"
            | "simd_reduce_xor" => {
                let (count, element) = self.lanes(given?, span)?;
                let width = element.size.bytes();
                let op = match name {
                    "simd_reduce_any" | "simd_reduce_or" => Binary::Or,
                    "simd_reduce_xor" => Binary::Xor,
                    _ => Binary::And,
                };
                let total = self.temp(8, 8);
                self.copy(total, slot(0), width);
                for lane in 1..count {
                    let at = slot(0) + lane * width as u32;
                    self.arithmetic(op, Kind::Unsigned, width, total, total, at);
                }
                if matches!(name, "simd_reduce_any" | "simd_reduce_all") {
                    let zero = self.owner.scalar(&0u64.to_le_bytes());
                    self.arithmetic(Binary::Ne, Kind::Unsigned, width, dst, total, zero);
                } else {
                    self.copy(dst, total, width);
                }
            }
            "simd_reduce_max" | "simd_reduce_min" => {
                let (count, element) = self.lanes(given?, span)?;
                let (width, kind) = (element.size.bytes(), Self::kind(element.ty));
                if kind == Kind::Float || width > 8 {
                    return None;
                }
                let op = match name {
                    "simd_reduce_max" => Binary::Gt,
                    _ => Binary::Lt,
                };
                let zero = self.owner.scalar(&0u64.to_le_bytes());
                let ones = self.owner.scalar(&u64::MAX.to_le_bytes()[..width as usize]);
                let (total, holds) = (self.temp(8, 8), self.temp(8, 8));
                let (taken, other) = (self.temp(8, 8), self.temp(8, 8));
                self.copy(total, slot(0), width);
                for lane in 1..count {
                    let at = slot(0) + lane * width as u32;
                    self.copy(holds, zero, 8);
                    self.arithmetic(op, kind, width, holds, at, total);
                    self.arithmetic(Binary::Sub, Kind::Unsigned, 8, holds, zero, holds);
                    self.arithmetic(Binary::And, Kind::Unsigned, width, taken, at, holds);
                    self.arithmetic(Binary::Xor, Kind::Unsigned, width, other, holds, ones);
                    self.arithmetic(Binary::And, Kind::Unsigned, width, other, other, total);
                    self.arithmetic(Binary::Or, Kind::Unsigned, width, total, taken, other);
                }
                self.copy(dst, total, width);
            }
            "simd_cast" | "simd_as" => {
                let (count, from) = self.lanes(given?, span)?;
                let (_, to) = self.lanes(layout, span)?;
                let result = self.temp(u64::from(count) * to.size.bytes(), 16);
                for lane in 0..count {
                    self.convert(
                        result + lane * to.size.bytes() as u32,
                        slot(0) + lane * from.size.bytes() as u32,
                        from,
                        to,
                    );
                }
                self.copy(dst, result, u64::from(count) * to.size.bytes());
            }
            "simd_extract" | "simd_extract_dyn" => {
                let base = self.address(Spot::Slot(slot(0)));
                let (index, place) = (self.temp(8, 8), self.temp(8, 8));
                self.widened(index, slot(1), 4);
                self.emit(Op::Offset {
                    dst: place,
                    pointer: base,
                    index,
                    stride: layout.size.bytes() as u32,
                });
                self.emit(Op::Load {
                    dst,
                    pointer: place,
                    offset: 0,
                    size: layout.size.bytes() as u32,
                });
            }
            "simd_insert" | "simd_insert_dyn" => {
                let (_, element) = self.lanes(layout, span)?;
                let whole = self.temp(layout.size.bytes(), 16);
                self.copy(whole, slot(0), layout.size.bytes());
                let base = self.address(Spot::Slot(whole));
                let (index, place) = (self.temp(8, 8), self.temp(8, 8));
                self.widened(index, slot(1), 4);
                self.emit(Op::Offset {
                    dst: place,
                    pointer: base,
                    index,
                    stride: element.size.bytes() as u32,
                });
                self.emit(Op::Store {
                    pointer: place,
                    offset: 0,
                    src: slot(2),
                    size: element.size.bytes() as u32,
                });
                self.copy(dst, whole, layout.size.bytes());
            }
            "simd_saturating_add" | "simd_saturating_sub" => {
                let (count, element) = self.lanes(layout, span)?;
                let width = element.size.bytes();
                for lane in 0..count {
                    let at = lane * width as u32;
                    self.emit(Op::Saturate {
                        op: if name == "simd_saturating_add" {
                            Binary::Add
                        } else {
                            Binary::Sub
                        },
                        size: width as u8,
                        signed: Self::kind(element.ty) == Kind::Signed,
                        dst: dst + at,
                        left: slot(0) + at,
                        right: slot(1) + at,
                    });
                }
            }
            _ => return Some(Handled::Missing),
        }
        Some(Handled::Inline)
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
        if name.starts_with("simd_") {
            return self.vector(name, call);
        }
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
            "atomic_nand" | "atomic_max" | "atomic_min" | "atomic_umax" | "atomic_umin" => {
                let (old, new) = (self.temp(size, 16), self.temp(size, 16));
                self.emit(Op::Load {
                    dst: old,
                    pointer: slot(0),
                    offset: 0,
                    size: size as u32,
                });
                let order = match name {
                    "atomic_max" => Some((Binary::Gt, Kind::Signed)),
                    "atomic_min" => Some((Binary::Lt, Kind::Signed)),
                    "atomic_umax" => Some((Binary::Gt, Kind::Unsigned)),
                    "atomic_umin" => Some((Binary::Lt, Kind::Unsigned)),
                    _ => None,
                };
                match order {
                    Some((order, kind)) => {
                        let stays = self.temp(1, 1);
                        self.arithmetic(order, kind, size, stays, old, slot(1));
                        let (kept, taken, done) = (self.label(), self.label(), self.label());
                        self.emit(Op::Branch {
                            src: stays,
                            size: 1,
                            value: 0,
                            then: taken,
                            otherwise: kept,
                        });
                        self.bind(kept);
                        self.copy(new, old, size);
                        self.emit(Op::Jump { target: done });
                        self.bind(taken);
                        self.copy(new, slot(1), size);
                        self.bind(done);
                    }
                    None => {
                        let ones = self.owner.scalar(&u128::MAX.to_le_bytes()[..size as usize]);
                        self.arithmetic(Binary::And, Kind::Unsigned, size, new, old, slot(1));
                        self.arithmetic(Binary::Xor, Kind::Unsigned, size, new, new, ones);
                    }
                }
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
struct Diagnostics(Arc<Mutex<(Vec<u8>, u64, usize)>>);

impl Diagnostics {
    const LIMIT: usize = 128 * 1024;

    fn cost(byte: u8) -> usize {
        match byte.is_ascii() {
            true => Json::spent(char::from(byte).encode_utf8(&mut [0; 4])),
            false => 1,
        }
    }

    fn take(&self) -> String {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let (bytes, dropped, _) = std::mem::take(&mut *kept);
        let mut text = String::from_utf8_lossy(&bytes).into_owned();
        if dropped > 0 {
            let _ = write!(
                text,
                "\nrusterpret: the compiler wrote {dropped} more bytes of diagnostics, which were left out.\n"
            );
        }
        text
    }
}

impl Write for Diagnostics {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let mut taken = 0;
        while kept.1 == 0 && taken < bytes.len() {
            let cost = Self::cost(bytes[taken]);
            if kept.2 + cost > Self::LIMIT {
                break;
            }
            kept.2 += cost;
            taken += 1;
        }
        while taken < bytes.len() && taken > 0 && bytes[taken] & 0xC0 == 0x80 {
            taken -= 1;
        }
        kept.0.extend_from_slice(&bytes[..taken]);
        kept.1 += (bytes.len() - taken) as u64;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[derive(Clone)]
struct Notice {
    level: String,
    code: String,
    message: String,
    file: String,
    line: usize,
    column: usize,
    end_line: usize,
    end_column: usize,
    notes: Vec<(String, String)>,
}

wire!(struct Notice { level, code, message, file, line, column, end_line, end_column, notes });

impl Notice {
    fn json(&self, shown: &dyn Fn(&str) -> String, placed: &dyn Fn(&str) -> String) -> Json {
        let mut members = vec![
            (String::from("level"), Json::text(self.level.clone())),
            (
                String::from("code"),
                match self.code.is_empty() {
                    true => Json::Null,
                    false => Json::text(self.code.clone()),
                },
            ),
            (String::from("message"), Json::text(shown(&self.message))),
        ];
        if !self.file.is_empty() {
            members.extend([
                (String::from("file"), Json::text(placed(&self.file))),
                (String::from("line"), Json::whole(self.line)),
                (String::from("column"), Json::whole(self.column)),
                (String::from("end_line"), Json::whole(self.end_line)),
                (String::from("end_column"), Json::whole(self.end_column)),
            ]);
        }
        let notes = self
            .notes
            .iter()
            .map(|(level, message)| {
                Json::object([
                    ("level", Json::text(level.clone())),
                    ("message", Json::text(shown(message))),
                ])
            })
            .collect();
        members.push((String::from("notes"), Json::List(notes)));
        Json::Object(members)
    }

    fn size(&self) -> usize {
        let same = |text: &str| text.to_owned();
        self.json(&same, &same).render().len() + 1
    }
}

#[derive(Clone, Default)]
struct Notices {
    items: Vec<Notice>,
    truncated: bool,
    omitted: usize,
    spent: usize,
    beyond: Vec<Finding>,
}

wire!(struct Notices { items, truncated, omitted, spent, beyond });

impl Notices {
    const LIMIT: usize = 1_000;
    const LONGEST: usize = 4096;
    const ROOM: usize = 128 * 1024;

    fn cut(text: String) -> String {
        let mut spent = 0;
        let at = text
            .char_indices()
            .find(|(_, character)| {
                spent += Json::spent(character.encode_utf8(&mut [0; 4]));
                spent > Self::LONGEST
            })
            .map(|(at, _)| at);
        match at {
            Some(at) => format!("{} [{} more bytes]", &text[..at], text.len() - at),
            None => text,
        }
    }

    fn full(&self) -> bool {
        self.items.len() >= Self::LIMIT
    }

    fn left_out(&mut self) {
        self.truncated = true;
        self.omitted += 1;
    }

    fn admit(&mut self, notice: Notice) {
        let size = notice.size();
        if self.full() || self.spent + size > Self::ROOM {
            self.left_out();
            return;
        }
        self.spent += size;
        self.items.push(notice);
    }

    fn absorb(&mut self, other: Notices) {
        for notice in other.items {
            self.admit(notice);
        }
        self.truncated |= other.truncated;
        self.omitted += other.omitted;
    }

    fn placed(&mut self, root: &str, bound: bool) {
        let mut known: HashMap<String, String> = HashMap::new();
        for notice in &mut self.items {
            if notice.file.is_empty() || notice.file.starts_with('<') {
                continue;
            }
            let file = known.entry(notice.file.clone()).or_insert_with(|| {
                let joined = Path::new(root).join(&notice.file);
                let real = match bound {
                    true => Err(io::Error::other("no place is asked of the file system")),
                    false => fs::canonicalize(&joined),
                };
                real.or_else(|_| Snapshot::plain(&joined))
                    .unwrap_or(joined)
                    .display()
                    .to_string()
            });
            notice.file.clone_from(file);
        }
    }
}

struct Notary {
    text: AnnotateSnippetEmitter,
    named: JsonEmitter,
    sink: Diagnostics,
    noted: Arc<Mutex<Notices>>,
}

impl Notary {
    fn new(text: AnnotateSnippetEmitter, noted: Arc<Mutex<Notices>>) -> Notary {
        let sink = Diagnostics::default();
        let shape = HumanReadableErrorType {
            no_graphics: true,
            short: true,
            unicode: false,
        };
        let named = JsonEmitter::new(
            Box::new(sink.clone()),
            None,
            false,
            shape,
            ColorConfig::Never,
        );
        Notary {
            text,
            named,
            sink,
            noted,
        }
    }

    fn left_out(&self) {
        self.noted
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .left_out();
    }

    fn note(&mut self, diagnostic: &DiagInner) {
        if !matches!(
            diagnostic.level(),
            Level::Error | Level::Fatal | Level::Warning(_)
        ) {
            return;
        }
        let primary = diagnostic
            .span
            .primary_span()
            .filter(|span| !span.is_dummy());
        if primary.is_none() && diagnostic.code.is_none() && diagnostic.is_lint.is_none() {
            return;
        }
        let full = self
            .noted
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .full();
        if full {
            self.left_out();
            return;
        }
        let args = &diagnostic.args;
        let (file, line, column, end_line, end_column) = match (primary, self.text.source_map()) {
            (Some(span), Some(map)) => {
                let (start, end) = (
                    map.lookup_char_pos(span.lo()),
                    map.lookup_char_pos(span.hi()),
                );
                (
                    map.filename_for_diagnostics(&start.file.name).to_string(),
                    start.line,
                    start.col.0 + 1,
                    end.line,
                    end.col.0 + 1,
                )
            }
            _ => (String::new(), 0, 0, 0, 0),
        };
        let suggested: &[CodeSuggestion] = match &diagnostic.suggestions {
            Suggestions::Enabled(suggestions) => suggestions,
            Suggestions::Sealed(suggestions) => suggestions,
            Suggestions::Disabled => &[],
        };
        let notes = diagnostic
            .children
            .iter()
            .map(|child| {
                (
                    child.level.to_str().to_owned(),
                    Notices::cut(format_diag_messages(&child.messages, args)),
                )
            })
            .chain(suggested.iter().map(|suggestion| {
                (
                    String::from("help"),
                    Notices::cut(format_diag_message(&suggestion.msg, args).into_owned()),
                )
            }))
            .collect();
        let notice = Notice {
            level: diagnostic.level().to_str().to_owned(),
            code: self.code(diagnostic),
            message: Notices::cut(format_diag_messages(&diagnostic.messages, args)),
            file,
            line,
            column,
            end_line,
            end_column,
            notes,
        };
        self.noted
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .admit(notice);
    }

    fn code(&mut self, diagnostic: &DiagInner) -> String {
        if let Some(code) = &diagnostic.code {
            return code.to_string();
        }
        let Some(lint) = &diagnostic.is_lint else {
            return String::new();
        };
        let mut bare = DiagInner::new(diagnostic.level(), "");
        bare.is_lint = Some(lint.clone());
        self.named.emit_diagnostic(bare);
        let written = self.sink.take();
        Json::parse(written.trim_end())
            .and_then(|json| Some(json.get("code")?.get("code")?.as_text()?.to_owned()))
            .unwrap_or_default()
    }
}

impl Emitter for Notary {
    fn emit_diagnostic(&mut self, diagnostic: DiagInner) {
        self.note(&diagnostic);
        self.text.emit_diagnostic(diagnostic);
    }

    fn source_map(&self) -> Option<&SourceMap> {
        self.text.source_map()
    }

    fn should_show_explain(&self) -> bool {
        self.text.should_show_explain()
    }

    fn supports_color(&self) -> bool {
        self.text.supports_color()
    }
}

#[derive(Clone, PartialEq)]
struct Seen {
    path: String,
    mark: Option<u64>,
    refused: bool,
    special: bool,
}

wire!(struct Seen { path, mark, refused, special });

#[derive(Clone, Default)]
struct Sources(Arc<Mutex<Vec<Seen>>>);

impl Sources {
    const PRESENT: u64 = u64::MAX;
    const SPECIAL: i32 = 29;

    fn regular(file: &fs::File) -> io::Result<()> {
        let kind = file.metadata()?.file_type();
        match kind.is_file() || kind.is_dir() {
            true => Ok(()),
            false => Err(io::Error::from_raw_os_error(Self::SPECIAL)),
        }
    }

    fn kind(found: &fs::Metadata) -> io::Result<()> {
        let kind = found.file_type();
        match kind.is_file() || kind.is_dir() || kind.is_symlink() {
            true => Ok(()),
            false => Err(io::Error::from_raw_os_error(Self::SPECIAL)),
        }
    }

    fn opened(path: &Path) -> io::Result<Vec<u8>> {
        use std::os::unix::fs::OpenOptionsExt;
        let mut file = match fs::OpenOptions::new()
            .read(true)
            .custom_flags(Platform::HOST.nonblock)
            .open(path)
        {
            Ok(file) => file,
            Err(error) => {
                fs::metadata(path).map_or(Ok(()), |found| Self::kind(&found))?;
                return Err(error);
            }
        };
        Self::regular(&file)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    fn special(error: &io::Error) -> bool {
        error.raw_os_error() == Some(Self::SPECIAL)
    }

    fn mark(bytes: &[u8]) -> u64 {
        let mut hasher = DefaultHasher::new();
        hasher.write(bytes);
        hasher.finish().min(Self::PRESENT - 1)
    }

    fn state(path: &Path) -> Option<u64> {
        match Self::opened(path) {
            Ok(bytes) => Some(Self::mark(&bytes)),
            Err(_) => path.exists().then_some(Self::PRESENT),
        }
    }

    fn note(&self, path: &Path, mark: Option<u64>) {
        self.keep(Seen {
            path: path.display().to_string(),
            mark,
            refused: false,
            special: false,
        });
    }

    fn specially(&self, path: &Path) {
        self.keep(Seen {
            path: path.display().to_string(),
            mark: Some(Self::PRESENT),
            refused: false,
            special: true,
        });
    }

    fn specials(&self) -> Vec<String> {
        let seen = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        seen.iter()
            .filter(|entry| entry.special)
            .map(|entry| entry.path.clone())
            .collect()
    }

    fn refuse(&self, path: &Path) {
        self.keep(Seen {
            path: path.display().to_string(),
            mark: None,
            refused: true,
            special: false,
        });
    }

    fn keep(&self, entry: Seen) {
        let mut seen = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if !seen.contains(&entry) {
            seen.push(entry);
        }
    }

    fn refused(&self) -> Vec<String> {
        let seen = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        seen.iter()
            .filter(|entry| entry.refused)
            .map(|entry| entry.path.clone())
            .collect()
    }

    fn take(&self) -> Vec<Seen> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn unchanged(seen: &[Seen], border: &Path) -> bool {
        if std::env::var_os(Gate::SETTING).is_some() {
            let outside = seen
                .iter()
                .filter(|entry| !Path::new(&entry.path).starts_with(border));
            outside.for_each(|entry| {
                Gate::pass("outside", &entry.path);
            });
        }
        seen.iter()
            .all(|entry| !entry.refused && Self::state(Path::new(&entry.path)) == entry.mark)
    }
}

struct Snapshot {
    path: PathBuf,
    source: String,
    root: PathBuf,
    within: Option<PathBuf>,
    shipped: Vec<PathBuf>,
    veiled: Vec<(String, PathBuf)>,
    sources: Sources,
    own: bool,
}

impl Snapshot {
    fn new(
        (path, source): (PathBuf, String),
        (root, within): (&str, &str),
        (shipped, homes): (&[String], &[String]),
        sources: Sources,
    ) -> Snapshot {
        let veiled = shipped
            .iter()
            .filter_map(|folder| Some((folder, fs::canonicalize(folder).ok()?)))
            .flat_map(|(folder, real)| {
                [Path::new(folder), real.as_path()]
                    .into_iter()
                    .filter_map(|spelling| Some((Stock::shown(homes, spelling)?, real.clone())))
                    .collect::<Vec<(String, PathBuf)>>()
            })
            .chain(
                fs::canonicalize(Library::TOOLCHAIN)
                    .ok()
                    .map(|real| (String::from(Stock::TOOLCHAIN.trim_end_matches('/')), real)),
            )
            .collect();
        Snapshot {
            path,
            source,
            root: PathBuf::from(root),
            within: (!within.is_empty()).then(|| PathBuf::from(within)),
            shipped: std::iter::once(Path::new(Library::TOOLCHAIN).join(Library::SOURCES))
                .chain(shipped.iter().map(PathBuf::from))
                .filter_map(|folder| fs::canonicalize(folder).ok())
                .collect(),
            veiled,
            sources,
            own: false,
        }
    }

    fn fixed(&self, path: &Path, plain: &Path, text: bool) -> bool {
        let inside = self.within.iter().any(|folder| plain.starts_with(folder));
        !self.own && path.is_absolute() && (text || !inside)
    }

    const UNREAD: &'static str = "the file cannot be read as source text";
    const SPECIAL: &'static str =
        "the file is a named pipe, a socket or a device and no file the compiler can read";
    const ABSOLUTE: &'static str = "the file is named by an absolute path, and while the interface for programs is on a page takes in a file of the served folder by a relative path and a file of a crate by its placeholder, such as <cargo-home>/…";
    const OUTSIDE: &'static str = "the file is not one the interface for programs can read, and while that interface is on a page is compiled from no other file";

    fn plain(path: &Path) -> io::Result<PathBuf> {
        let mut plain = PathBuf::new();
        for component in std::path::absolute(path)?.components() {
            match component {
                std::path::Component::ParentDir => {
                    plain.pop();
                }
                std::path::Component::CurDir => {}
                other => plain.push(other),
            }
        }
        Ok(plain)
    }

    fn reached<T>(
        &self,
        path: &Path,
        text: bool,
        bound: impl Fn(&Reach) -> Result<T, Mishap>,
        unbound: impl Fn(&Path) -> io::Result<T>,
    ) -> io::Result<(PathBuf, io::Result<T>)> {
        let Some(within) = &self.within else {
            let real = self.root.join(path);
            let found = unbound(&real);
            return Ok((real, found));
        };
        let named = self.unveiled(path);
        let written = named.is_none();
        let real = named.unwrap_or_else(|| self.root.join(path));
        let plain = Self::plain(&real)?;
        if written && self.fixed(path, &plain, text) {
            self.sources.refuse(path);
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                Self::ABSOLUTE,
            ));
        }
        if self.shipped(&plain) {
            let found = unbound(&plain);
            return Ok((plain, found));
        }
        let journal = Arc::new(Journal::new(false));
        let files = Files::new(within, Some(None), journal, "", Duration::ZERO);
        let walked = plain.as_os_str().as_encoded_bytes();
        match files.followed(files.platform.here, walked, true, bound) {
            Ok(found) => Ok((plain, Ok(found))),
            Err(Mishap::Code(code)) => Ok((plain, Err(io::Error::from_raw_os_error(code)))),
            Err(_) => {
                self.sources.refuse(path);
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    Self::OUTSIDE,
                ))
            }
        }
    }

    fn stated(error: &io::Error) -> String {
        let said = error
            .get_ref()
            .map(|inner| inner.to_string())
            .filter(|said| match said.as_str() {
                Self::SPECIAL => true,
                said => {
                    error.kind() == io::ErrorKind::PermissionDenied
                        && [Self::OUTSIDE, Self::ABSOLUTE].contains(&said)
                }
            });
        let reason = match said {
            Some(said) => said,
            None => format!("{}: {error}", Self::UNREAD),
        };
        format!(
            "compile_error! {{ {:?} }}\n",
            format!("rusterpret: {reason}")
        )
    }

    fn read(&self, path: &Path, text: bool) -> io::Result<Vec<u8>> {
        let options = Files::unfollowed(false);
        let opened = |reach: &Reach| {
            let mut opened = match reach.folder.open_file_with(&reach.name, &options) {
                Ok(opened) => opened,
                Err(error) => {
                    if let Ok(found) = reach.folder.symlink_metadata(&reach.name)
                        && Sources::kind(&found).is_err()
                    {
                        return Err(Mishap::Code(Sources::SPECIAL));
                    }
                    return Err(Files::failed(error));
                }
            };
            if Sources::regular(&opened).is_err() {
                return Err(Mishap::Code(Sources::SPECIAL));
            }
            let mut bytes = Vec::new();
            opened.read_to_end(&mut bytes).map_err(Files::failed)?;
            Ok(bytes)
        };
        let (real, found) = self.reached(path, text, opened, Sources::opened)?;
        if let Err(error) = &found
            && Sources::special(error)
        {
            self.sources.specially(&real);
            return Err(io::Error::other(Self::SPECIAL));
        }
        let mark = match &found {
            Ok(bytes) => Some(Sources::mark(bytes)),
            Err(_) => self
                .exists(path, text)
                .filter(|(_, exists)| *exists)
                .map(|_| Sources::PRESENT),
        };
        self.sources.note(&real, mark);
        found
    }

    fn exists(&self, path: &Path, text: bool) -> Option<(PathBuf, bool)> {
        let present = |reach: &Reach| Ok(reach.folder.symlink_metadata(&reach.name).is_ok());
        let (real, found) = self
            .reached(path, text, present, |real| Ok(real.exists()))
            .ok()?;
        Some((real, found.unwrap_or(false)))
    }

    fn shipped(&self, plain: &Path) -> bool {
        self.shipped.iter().any(|folder| Site::holds(folder, plain))
    }

    fn present(&self, path: &Path) -> bool {
        let Some(within) = &self.within else {
            return false;
        };
        let Ok(plain) = Self::plain(&self.root.join(path)) else {
            return false;
        };
        let journal = Arc::new(Journal::new(false));
        let files = Files::new(within, Some(None), journal, "", Duration::ZERO);
        let walked = plain.as_os_str().as_encoded_bytes();
        let present = |reach: &Reach| Ok(reach.folder.symlink_metadata(&reach.name).is_ok());
        matches!(
            files.followed(files.platform.here, walked, true, present),
            Ok(true)
        )
    }

    fn given(self, config: &mut Config) {
        if self.within.is_some() {
            let mut shown: Vec<&str> = self
                .veiled
                .iter()
                .map(|(shown, _)| shown.as_str())
                .collect();
            shown.sort_unstable();
            shown.dedup();
            config.opts.remap_path_prefix.extend(
                shown
                    .into_iter()
                    .map(|shown| (Path::new("/").join(shown), PathBuf::from(shown))),
            );
        }
        config.file_loader = Some(Box::new(self));
    }

    fn unveiled(&self, path: &Path) -> Option<PathBuf> {
        let parts: Vec<std::path::Component<'_>> = path.components().collect();
        let shown = Stock::TOOLCHAIN.trim_end_matches('/');
        let named = parts
            .iter()
            .any(|part| part.as_os_str() == std::ffi::OsStr::new(shown));
        let written = named && path.is_relative() && self.present(path);
        (0..parts.len()).find_map(|from| {
            let rest: PathBuf = parts[from..].iter().collect();
            self.veiled
                .iter()
                .filter(|(shown, _)| !written || shown != Stock::TOOLCHAIN.trim_end_matches('/'))
                .find_map(|(shown, folder)| Some(folder.join(rest.strip_prefix(shown).ok()?)))
        })
    }
}

impl FileLoader for Snapshot {
    fn file_exists(&self, path: &Path) -> bool {
        if path == self.path {
            return true;
        }
        let Some((real, exists)) = self.exists(path, true) else {
            return false;
        };
        match exists {
            true => {
                let _ = self.read(path, true);
            }
            false => self.sources.note(&real, None),
        }
        exists
    }

    fn read_file(&self, path: &Path) -> io::Result<String> {
        if path == self.path {
            return Ok(self.source.clone());
        }
        let read = self
            .read(path, true)
            .and_then(|bytes| String::from_utf8(bytes).map_err(io::Error::other));
        match (read, &self.within) {
            (Err(error), Some(_)) => Ok(Self::stated(&error)),
            (Err(error), None)
                if error
                    .get_ref()
                    .is_some_and(|inner| inner.to_string() == Self::SPECIAL) =>
            {
                Ok(Self::stated(&error))
            }
            (read, _) => read,
        }
    }

    fn read_binary_file(&self, path: &Path) -> io::Result<Arc<[u8]>> {
        Ok(Arc::from(self.read(path, false)?))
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
    Ready(Box<Program>),
    Rejected(Trouble, String),
}

wire!(enum Outcome { 0 => Ready(program), 1 => Rejected(trouble, report) });

#[derive(Clone)]
struct Use {
    name: String,
    source: String,
}

wire!(struct Use { name, source });

#[derive(Clone)]
struct Local {
    name: String,
    path: String,
    source: String,
    crate_name: String,
    arguments: Vec<String>,
    uses: Vec<Use>,
    environment: Vec<String>,
}

wire!(struct Local { name, path, source, crate_name, arguments, uses, environment });

#[derive(Clone)]
struct Job {
    path: String,
    source: String,
    root: String,
    within: String,
    held: u32,
    edition: String,
    options: Vec<String>,
    shipped: Vec<String>,
    homes: Vec<String>,
    locals: Vec<Local>,
    environment: Vec<String>,
    base: Seal,
    told: bool,
    name: String,
    profiles: Vec<String>,
}

wire!(struct Job { name, path, source, root, within, held, edition, options, shipped, homes, locals, environment, base, told, profiles });

impl Job {
    const EDITION: &'static str = "2024";
    const NAME: &'static str = "rusterpret_source";
}

struct Verdict {
    outcome: Outcome,
    retire: bool,
    sources: Vec<Seen>,
    notices: Notices,
    early: bool,
}

wire!(struct Verdict { outcome, retire, sources, notices, early });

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
    const READS: &'static str = "RUSTERPRET_GATE_READS";
    const STARTS: &'static str = "RUSTERPRET_GATE_STARTS";
    const SNAPSHOT: &'static str = "RUSTERPRET_GATE_SNAPSHOT";
    const ANSWERS: &'static str = "RUSTERPRET_GATE_ANSWERS";
    const SEEDS: &'static str = "RUSTERPRET_GATE_SEEDS";
    const STOCK: &'static str = "RUSTERPRET_GATE_STOCK";
    const TARGET: &'static str = "RUSTERPRET_TARGET";
    const LARDER: &'static str = "RUSTERPRET_GATE_LARDER";
    const HOOKS: [&'static str; 10] = [
        Self::SNAPSHOT,
        Self::LARDER,
        Self::TARGET,
        Self::SETTING,
        Self::READS,
        Self::STARTS,
        Self::FIXED,
        Self::ANSWERS,
        Self::SEEDS,
        Self::STOCK,
    ];
    const FIXED: &'static str = "RUSTERPRET_GATE_FIXED";
    const NAMED: &'static str = "fixed";

    fn on(name: &str) -> Option<OsString> {
        std::env::var_os(name).filter(|value| !value.is_empty())
    }

    fn fixed() -> bool {
        Self::on(Self::SETTING).is_some() && Self::on(Self::FIXED).is_some()
    }

    fn read(path: &Path) {
        if Self::on(Self::READS).is_some() {
            Self::pass("read", &path.display().to_string());
        }
    }

    fn stocking() {
        if Self::on(Self::LARDER).is_some() {
            Self::pass("stocking", "the standard library");
        }
    }

    fn start(path: &Path) {
        if Self::on(Self::STARTS).is_some() {
            Self::pass("start", &path.display().to_string());
        }
    }

    fn snapshot(path: &Path) {
        if Self::on(Self::SNAPSHOT).is_some() {
            Self::pass("snapshot", &path.display().to_string());
        }
    }

    fn unsnapshotted(path: &Path) {
        if Self::on(Self::SNAPSHOT).is_some() {
            Self::pass("after-snapshot", &path.display().to_string());
        }
    }

    fn answered(path: &str) {
        if Self::on(Self::ANSWERS).is_some() {
            Self::pass("answered", path);
        }
    }

    fn pass(kind: &str, path: &str) -> String {
        let Some(address) = Self::on(Self::SETTING).and_then(|address| address.into_string().ok())
        else {
            return String::new();
        };
        let Ok(mut stream) = TcpStream::connect(address) else {
            return String::new();
        };
        if writeln!(stream, "{kind} {path}").is_err() {
            return String::new();
        }
        let mut answer = String::new();
        let _ = BufReader::new(stream).read_line(&mut answer);
        match answer.trim() {
            "abort" => std::process::abort(),
            "panic" => panic!("the gate asked the analysis of {path} to panic"),
            told => told.to_owned(),
        }
    }

    fn seeding() -> String {
        match Self::on(Self::SEEDS) {
            Some(_) => Self::pass("seed", "worker"),
            None => String::new(),
        }
    }

    fn stock() -> usize {
        Self::on(Self::STOCK)
            .and_then(|limit| limit.into_string().ok()?.parse().ok())
            .unwrap_or(Stock::LIMIT)
    }
}

struct Frontend {
    path: String,
    given: String,
    source: String,
    root: String,
    within: String,
    shipped: Vec<String>,
    homes: Vec<String>,
    sources: Sources,
    diagnostics: Diagnostics,
    noted: Arc<Mutex<Notices>>,
    lowered: Option<Result<Program, Vec<Finding>>>,
    checked: Checked,
    stock: Stock,
    environment: Vec<String>,
    asked: Option<String>,
    early: Option<Vec<Seen>>,
    answered: bool,
    told: bool,
    profiles: Vec<String>,
}

impl Frontend {
    const SCOPE: &'static str = concat!(
        "Version ",
        env!("CARGO_PKG_VERSION"),
        " interprets one source file per page. The entry point is `pub fn run` ",
        entry_rule!(),
        ". Its parameters are taken from the address by name. An integer is sent as plain text, \
        text as HTML. `pub fn post` answers a form sent with POST."
    );

    const APART: &'static str = "apart";

    fn work(library: &str, veiled: Option<(&str, &str)>) -> ExitCode {
        let mut shelf: HashMap<String, (u64, Stock)> = HashMap::new();
        let mut turn = 0u64;
        let seeded = |other: bool| match veiled {
            Some((within, home)) => Stock {
                veil: Stock::veil(within, home),
                ..Stock::seeded(library, Stock::veil("", ""), other)
            },
            None => Stock::seeded(library, Vec::new(), other),
        };
        let told = Gate::seeding();
        let mut seed = seeded(told == "other");
        if told == "forge" {
            seed.seal.mark ^= 1;
        }
        let mut workbench = Workbench::new(library);
        let _tenancy = Path::new(library).parent().and_then(Tenancy::joined);
        let mut checked = Checked::default();
        loop {
            let Ok(job) = Packet::receive::<Job>(io::stdin().lock()) else {
                return ExitCode::SUCCESS;
            };
            turn += 1;
            let turned = told == "turn" && turn > 1;
            if (told == "turn" || told == "switch") && turn == 2 {
                seed = seeded(true);
            }
            let mut stock = match shelf.remove(&job.path) {
                Some((_, stock)) => stock,
                None => Stock {
                    sent: 0,
                    ..seed.clone()
                },
            };
            if stock.sent != job.held {
                stock.sent = 0;
            }
            if stock.sent == 0
                && job.base.length > 0
                && (turned || job.base == stock.seal)
                && job.base.length as usize <= stock.functions.len()
            {
                stock.sent = job.base.length;
            }
            let verdict = Self::prepare(
                &job,
                library,
                &mut stock,
                &mut workbench,
                &mut checked,
                true,
            );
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

    fn placed(library: &str) -> io::Result<()> {
        let library = Path::new(library);
        let apart = library.parent().unwrap_or(library).join(Self::APART);
        if !apart.is_absolute() {
            return Err(io::Error::other(
                "the cache folder is not named by an absolute path",
            ));
        }
        fs::create_dir_all(&apart)?;
        std::env::set_current_dir(&apart)?;
        match fs::read_dir(".")?.next() {
            None => Ok(()),
            Some(_) => Err(io::Error::other(
                "the folder `apart` of the cache holds something, and nothing belongs there",
            )),
        }
    }

    fn prepare(
        job: &Job,
        library: &str,
        stock: &mut Stock,
        workbench: &mut Workbench,
        checked: &mut Checked,
        early: bool,
    ) -> Verdict {
        let path = job.path.as_str();
        let noted: Arc<Mutex<Notices>> = Arc::default();
        let mut options = job.options.clone();
        let mut crafted = Vec::new();
        if !job.within.is_empty()
            && let Err(error) = Self::placed(library)
        {
            return Verdict {
                outcome: Outcome::Rejected(
                    Trouble::Compiler,
                    format!(
                        "rusterpret: while the interface for programs is on, the analysis works in an empty folder of the cache, so that the compiler finds no file by a relative path. That folder cannot be used: {error}\n"
                    ),
                ),
                retire: false,
                sources: Vec::new(),
                notices: Notices::default(),
                early: false,
            };
        }
        for local in &job.locals {
            match workbench.built(local, job, &noted) {
                Ok((file, seen)) => {
                    if !local.name.is_empty() {
                        options.extend([
                            String::from("--extern"),
                            format!("{}={}", local.name, file.display()),
                        ]);
                    }
                    crafted.extend(seen);
                }
                Err(unbuilt) => {
                    let mut notices =
                        std::mem::take(&mut *noted.lock().unwrap_or_else(PoisonError::into_inner));
                    notices.placed(&job.root, !job.within.is_empty());
                    crafted.extend(unbuilt.seen);
                    return Verdict {
                        outcome: Outcome::Rejected(unbuilt.trouble, unbuilt.report),
                        retire: unbuilt.retire,
                        sources: crafted,
                        notices,
                        early: false,
                    };
                }
            }
        }
        if !job.locals.is_empty() {
            options.extend([
                String::from("-L"),
                format!("dependency={}", workbench.folder.display()),
            ]);
        }
        let given = if path.starts_with('@') {
            format!("./{path}")
        } else {
            path.to_owned()
        };
        let mut frontend = Frontend {
            path: job.path.clone(),
            given: given.clone(),
            source: job.source.clone(),
            root: job.root.clone(),
            within: job.within.clone(),
            shipped: job.shipped.clone(),
            homes: job.homes.clone(),
            sources: Sources::default(),
            diagnostics: Diagnostics::default(),
            noted: Arc::clone(&noted),
            lowered: None,
            stock: std::mem::take(stock),
            checked: std::mem::take(checked),
            environment: job.environment.clone(),
            asked: None,
            early: early.then(|| crafted.clone()),
            answered: false,
            told: job.told,
            profiles: job.profiles.clone(),
        };
        let target = Library::target();
        let edition = format!("--edition={}", job.edition);
        let named = format!(
            "--crate-name={}",
            match job.name.is_empty() {
                true => Job::NAME,
                false => job.name.as_str(),
            }
        );
        let mut arguments: Vec<String> = [
            "rusterpret",
            &named,
            "--crate-type=lib",
            &edition,
            "-Coverflow-checks=on",
            "-Cdebug-assertions=on",
            "-Zmir-opt-level=1",
            "-Zinline-mir=no",
            "-Zwrite-long-types-to-disk=no",
            "--target",
            &target,
            "--sysroot",
            library,
        ]
        .map(String::from)
        .into();
        arguments.extend(options);
        arguments.extend([String::from("--"), given.clone()]);
        let compiled = panic::catch_unwind(AssertUnwindSafe(|| {
            rustc_driver::catch_fatal_errors(|| {
                rustc_driver::compiler_entrypoint(&arguments, &mut frontend)
            })
        }));
        let mut report = frontend.diagnostics.take();
        let mut notices = std::mem::take(
            &mut *frontend
                .noted
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        );
        notices.placed(&job.root, !job.within.is_empty());
        report.push_str(&Self::refusal(&frontend.sources));
        let retire = compiled.is_err();
        *stock = std::mem::take(&mut frontend.stock);
        *checked = std::mem::take(&mut frontend.checked);
        if frontend.answered {
            return Verdict {
                outcome: Outcome::Rejected(Trouble::Compiler, report),
                retire,
                sources: Vec::new(),
                notices: Notices::default(),
                early: false,
            };
        }
        if frontend.asked.is_some() {
            notices = Notices::default();
        }
        let special: Vec<String> = frontend
            .sources
            .specials()
            .into_iter()
            .chain(
                crafted
                    .iter()
                    .filter(|seen| seen.special)
                    .map(|seen| seen.path.clone()),
            )
            .map(|named| Self::shown(&job.root, &named))
            .fold(Vec::new(), |mut named, one| {
                if !named.contains(&one) {
                    named.push(one);
                }
                named
            });
        let outcome = match (compiled, frontend.lowered) {
            _ if !special.is_empty() => Outcome::Rejected(
                Trouble::Unsupported,
                format!(
                    "rusterpret: {path} takes in {}, which is a named pipe, a socket or a device and no file. The compiler would wait at it for as long as nothing is written to it, so the page is not prepared. Take in an ordinary file instead.\n",
                    special.join(", ")
                ),
            ),
            (Ok(_), _) if frontend.asked.is_some() => {
                let (trouble, report) =
                    Environment::outcome(path, frontend.asked.as_deref().unwrap_or_default());
                Outcome::Rejected(trouble, report)
            }
            (Ok(Ok(())), Some(Ok(program))) => {
                if !report.is_empty() && !job.told {
                    eprint!("{report}");
                }
                Outcome::Ready(Box::new(program))
            }
            (Ok(Ok(())), Some(Err(findings))) => {
                let report = Self::unsupported(path, &findings);
                notices.beyond = findings;
                Outcome::Rejected(Trouble::Unsupported, report)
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
        let mut sources = frontend.sources.take();
        sources.extend(crafted);
        Verdict {
            outcome,
            retire,
            sources,
            notices,
            early: false,
        }
    }

    fn shown(root: &str, named: &str) -> String {
        let named = Path::new(named);
        match named.strip_prefix(root) {
            Ok(inside) => {
                let mut plain = PathBuf::new();
                for part in inside.components() {
                    match part {
                        std::path::Component::ParentDir if plain.file_name().is_some() => {
                            plain.pop();
                        }
                        std::path::Component::CurDir => {}
                        other => plain.push(other),
                    }
                }
                plain.display().to_string()
            }
            Err(_) => named
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
        }
    }

    fn refusal(sources: &Sources) -> String {
        let refused = sources.refused();
        if refused.is_empty() {
            return String::new();
        }
        format!(
            "\nrusterpret: while the interface for programs is on, the compiler sees only files that interface can read. It was not shown: {}\n",
            refused.join(", ")
        )
    }

    fn answer(&mut self, tcx: TyCtxt<'_>) {
        if !matches!(self.lowered, Some(Ok(_))) {
            return;
        }
        let Some(crafted) = self.early.take() else {
            return;
        };
        let dcx = tcx.dcx();
        if dcx.emit_stashed_diagnostics().is_some() || dcx.has_errors_or_delayed_bugs().is_some() {
            return;
        }
        let Some(Ok(program)) = self.lowered.take() else {
            return;
        };
        dcx.print_error_count();
        let report = format!(
            "{}{}",
            self.diagnostics.take(),
            Self::refusal(&self.sources)
        );
        if !report.is_empty() && !self.told {
            eprint!("{report}");
        }
        let mut notices =
            std::mem::take(&mut *self.noted.lock().unwrap_or_else(PoisonError::into_inner));
        notices.placed(&self.root, !self.within.is_empty());
        let mut sources = self.sources.take();
        sources.extend(crafted);
        let verdict = Verdict {
            outcome: Outcome::Ready(Box::new(program)),
            retire: false,
            sources,
            notices,
            early: true,
        };
        let _ = Packet::of(&verdict).send(io::stdout().lock());
        self.answered = true;
        Gate::answered(&self.path);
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
        LintCap::cargo(config);
        Snapshot::new(
            (PathBuf::from(&self.given), self.source.clone()),
            (&self.root, &self.within),
            (&self.shipped, &self.homes),
            self.sources.clone(),
        )
        .given(config);
        let (sink, noted) = (self.diagnostics.clone(), Arc::clone(&self.noted));
        config.psess_created = Some(Box::new(move |session| {
            let destination = AutoStream::never(Box::new(sink) as Box<dyn Write + Send>);
            let text =
                AnnotateSnippetEmitter::new(destination).sm(Some(session.clone_source_map()));
            session
                .dcx()
                .set_emitter(Box::new(Notary::new(text, noted)));
        }));
    }

    fn after_expansion<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        self.asked = Environment::strayed(tcx, &self.environment, &[]);
        match self.asked {
            Some(_) => Compilation::Stop,
            None => Compilation::Continue,
        }
    }

    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        if self.path != Stock::NAME || !self.root.is_empty() {
            Gate::pass("analysis", &self.path);
        }
        let conflicts = Lowering::conflicts(tcx);
        if !conflicts.is_empty() {
            for conflict in conflicts {
                tcx.dcx().err(conflict);
            }
            return Compilation::Stop;
        }
        self.lowered = Some(Lowering::program(
            tcx,
            &mut self.stock,
            &mut self.checked,
            &self.profiles,
        ));
        self.answer(tcx);
        Compilation::Stop
    }
}

#[derive(Default)]
struct Checked {
    crates: HashMap<u128, Vec<Finding>>,
}

struct Loader;

impl Loader {
    const STARTS: &'static str = ".init_array";
    const ENDS: &'static str = ".fini_array";
    const FIRST: &'static str = ".preinit_array";
    const DARWIN_STARTS: &'static str = "__mod_init_func";
    const DARWIN_ENDS: &'static str = "__mod_term_func";
    const SYSTEM: [&'static str; 2] = ["pthread", "dl"];
    const BEFORE: &'static str = "before main";
    const AFTER: &'static str = "after main";
    const OLD_STARTS: &'static str = ".ctors";
    const OLD_ENDS: &'static str = ".dtors";
    const OLD_BEFORE: &'static str =
        "before main under linkers that take the old sections into the new ones, such as GNU ld";
    const OLD_AFTER: &'static str =
        "after main under linkers that take the old sections into the new ones, such as GNU ld";

    fn kind(kind: rustc_structures::NativeLibKind, verbatim: Option<bool>) -> String {
        use rustc_structures::NativeLibKind;
        let flag = |name: &str, value: Option<bool>| {
            value.map(|on| format!("{}{name}", if on { "+" } else { "-" }))
        };
        let (shown, modifiers) = match kind {
            NativeLibKind::Static {
                bundle,
                whole_archive,
                export_symbols,
            } => (
                "static",
                vec![
                    flag("bundle", bundle),
                    flag("whole-archive", whole_archive),
                    flag("export-symbols", export_symbols),
                ],
            ),
            NativeLibKind::Dylib { as_needed } => ("dylib", vec![flag("as-needed", as_needed)]),
            NativeLibKind::RawDylib { as_needed } => {
                ("raw-dylib", vec![flag("as-needed", as_needed)])
            }
            NativeLibKind::Framework { as_needed } => {
                ("framework", vec![flag("as-needed", as_needed)])
            }
            NativeLibKind::LinkArg => ("link-arg", Vec::new()),
            NativeLibKind::WasmImportModule => ("wasm-import-module", Vec::new()),
            NativeLibKind::Unspecified => ("", Vec::new()),
        };
        let modifiers: Vec<String> = std::iter::once(flag("verbatim", verbatim))
            .chain(modifiers)
            .flatten()
            .collect();
        let mut text = String::new();
        if !shown.is_empty() {
            text.push_str(&format!(", kind `{shown}`"));
        }
        if !modifiers.is_empty() {
            text.push_str(&format!(" with `{}`", modifiers.join(",")));
        }
        text
    }

    fn runs(darwin: bool, section: &str) -> Option<&'static str> {
        let named = |base: &str| {
            section == base
                || section
                    .strip_prefix(base)
                    .is_some_and(|rest| rest.starts_with('.'))
        };
        match darwin {
            true => match section.split(',').nth(1).map(str::trim) {
                Some(Self::DARWIN_STARTS) => Some(Self::BEFORE),
                Some(Self::DARWIN_ENDS) => Some(Self::AFTER),
                _ => None,
            },
            false if section == Self::FIRST || named(Self::STARTS) => Some(Self::BEFORE),
            false if named(Self::ENDS) => Some(Self::AFTER),
            false if named(Self::OLD_STARTS) => Some(Self::OLD_BEFORE),
            false if named(Self::OLD_ENDS) => Some(Self::OLD_AFTER),
            false => None,
        }
    }
}

struct Unbuilt {
    trouble: Trouble,
    report: String,
    seen: Vec<Seen>,
    retire: bool,
}

impl Unbuilt {
    fn new(trouble: Trouble, report: String, seen: Vec<Seen>, retire: bool) -> Unbuilt {
        Unbuilt {
            trouble,
            report,
            seen,
            retire,
        }
    }
}

struct Crafted {
    arguments: Vec<String>,
    environment: Vec<String>,
    other: Vec<String>,
    shipped: Vec<String>,
    apart: bool,
    used: Vec<u64>,
    number: u64,
    seen: Vec<Seen>,
    file: PathBuf,
    report: String,
    notices: Notices,
}

#[derive(Default)]
struct Workbench {
    folder: PathBuf,
    crafted: HashMap<String, Crafted>,
    seed: u64,
    turns: u64,
    held: Option<fs::File>,
}

impl Workbench {
    const FOLDER: &'static str = "locals";
    const KEPT: &'static str = "incremental";

    const HELD: &'static str = "lock";
    const PENDING: &'static str = "lock-pending";

    fn new(library: &str) -> Workbench {
        Workbench {
            folder: Self::of(Path::new(library), std::process::id()),
            crafted: HashMap::new(),
            seed: RandomState::new().hash_one((std::process::id(), SystemTime::now())),
            turns: 0,
            held: None,
        }
    }

    fn opened(&mut self) -> io::Result<()> {
        if self.held.is_some() {
            return Ok(());
        }
        let locals = self.folder.parent().unwrap_or(&self.folder);
        match fs::create_dir(locals) {
            Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
            _ => {}
        }
        Self::swept(locals);
        let pending = self.folder.with_extension(Self::PENDING);
        let file = fs::File::create(&pending)?;
        file.try_lock().map_err(io::Error::other)?;
        fs::rename(&pending, self.folder.with_extension(Self::HELD))?;
        self.held = Some(file);
        match fs::create_dir(&self.folder) {
            Err(error) if error.kind() != io::ErrorKind::AlreadyExists => Err(error),
            _ => Ok(()),
        }
    }

    fn swept(locals: &Path) {
        for entry in fs::read_dir(locals).into_iter().flatten().flatten() {
            let named = entry.file_name();
            let Some(number) = named.to_str() else {
                continue;
            };
            let (number, alone) = match number.strip_suffix(".lock") {
                Some(number) => (number, true),
                None => (number, false),
            };
            let numbered = !number.is_empty() && number.bytes().all(|digit| digit.is_ascii_digit());
            let folder = locals.join(number);
            let kind = fs::symlink_metadata(&folder);
            let fitting = match alone {
                true => kind.is_err(),
                false => kind.is_ok_and(|found| found.is_dir()),
            };
            if !numbered || !fitting {
                continue;
            }
            let lock = folder.with_extension(Self::HELD);
            let Ok(file) = ({
                use std::os::unix::fs::OpenOptionsExt;
                fs::OpenOptions::new()
                    .read(true)
                    .custom_flags(Platform::HOST.nofollow | Platform::HOST.nonblock)
                    .open(&lock)
            }) else {
                continue;
            };
            if file.metadata().is_ok_and(|found| found.is_file()) && file.try_lock().is_ok() {
                if !alone {
                    let _ = fs::remove_dir_all(&folder);
                }
                let _ = fs::remove_file(&lock);
            }
        }
    }

    fn holds(file: &Path) -> bool {
        file.parent().is_some_and(|folder| {
            folder.ends_with(Path::new(Self::FOLDER).join(std::process::id().to_string()))
        })
    }

    fn mark(&mut self) -> String {
        self.turns += 1;
        match Gate::fixed() {
            true => String::from(Gate::NAMED),
            false => format!("{:016x}{:x}", self.seed, self.turns),
        }
    }

    fn written(&self, crate_name: &str, mark: &str) -> [PathBuf; 2] {
        [
            self.folder.join(format!("lib{crate_name}-{mark}.rmeta")),
            self.folder.join(format!("{crate_name}-{mark}.d")),
        ]
    }

    fn of(library: &Path, process: u32) -> PathBuf {
        library
            .parent()
            .unwrap_or(library)
            .join(Self::FOLDER)
            .join(process.to_string())
    }

    fn built(
        &mut self,
        local: &Local,
        job: &Job,
        noted: &Arc<Mutex<Notices>>,
    ) -> Result<(PathBuf, Vec<Seen>), Unbuilt> {
        let mut given = local.arguments.clone();
        let mut numbers = Vec::new();
        for used in &local.uses {
            let Some(crafted) = self.crafted.get(&used.source) else {
                let report = format!(
                    "rusterpret: the local library {} uses {}, which was not compiled before it.",
                    local.path, used.name
                );
                return Err(Unbuilt::new(Trouble::Compiler, report, Vec::new(), false));
            };
            given.extend([
                String::from("--extern"),
                format!("{}={}", used.name, crafted.file.display()),
            ]);
            numbers.push(crafted.number);
        }
        if !local.uses.is_empty() {
            given.extend([
                String::from("-L"),
                format!("dependency={}", self.folder.display()),
            ]);
        }
        let earlier = self.crafted.get(&local.source);
        if let Some(earlier) = earlier.filter(|earlier| {
            earlier.arguments == given
                && earlier.environment == local.environment
                && earlier.other == job.environment
                && earlier.shipped == job.shipped
                && earlier.used == numbers
                && earlier.file.is_file()
                && Sources::unchanged(&earlier.seen, Path::new(&job.root))
        }) {
            if !earlier.report.is_empty() {
                eprint!("{}", earlier.report);
            }
            noted
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .absorb(earlier.notices.clone());
            return Ok((earlier.file.clone(), earlier.seen.clone()));
        }
        let apart = earlier.is_some_and(|earlier| earlier.apart);
        let mark = self.mark();
        if let Err(error) = self.opened() {
            let report = format!(
                "rusterpret: the folder for the local library {} cannot be made: {error}",
                local.path
            );
            return Err(Unbuilt::new(Trouble::Compiler, report, Vec::new(), false));
        }
        let mut arguments = vec![String::from("rusterpret")];
        let kept = self.folder.join(Self::KEPT);
        arguments.extend(
            given
                .iter()
                .map(|argument| match argument == Taken::INCREMENTAL {
                    true => format!("{}={}", Taken::INCREMENTAL, kept.display()),
                    false => argument.clone(),
                }),
        );
        arguments.extend([
            local.source.clone(),
            String::from("-C"),
            format!("metadata={mark}"),
            String::from("-C"),
            format!("extra-filename=-{mark}"),
            String::from("--out-dir"),
            self.folder.display().to_string(),
        ]);
        let craft = Craft {
            arguments,
            root: job.root.clone(),
            within: job.within.clone(),
            shipped: job.shipped.clone(),
            homes: job.homes.clone(),
            environment: local.environment.clone(),
            other: job.environment.clone(),
        };
        let written = self.written(&local.crate_name, &mark);
        let first = match apart {
            true => None,
            false => Some(craft.run()).filter(|attempt| {
                attempt.strayed.is_empty() || Environment::plumbing(&attempt.strayed)
            }),
        };
        let (attempt, apart) = match first {
            Some(attempt) => (attempt, false),
            None => {
                for file in &written {
                    let _ = fs::remove_file(file);
                }
                (craft.apart(), true)
            }
        };
        let seen = attempt.seen;
        let succeeded = attempt.state == Craft::COMPILED && attempt.strayed.is_empty();
        if !succeeded || !written[0].is_file() {
            for file in &written {
                let _ = fs::remove_file(file);
            }
        }
        if !attempt.strayed.is_empty() {
            let place = format!("the local library {}", local.path);
            let (trouble, report) = Environment::outcome(&place, &attempt.strayed);
            return Err(Unbuilt::new(trouble, report, seen, false));
        }
        let notices = attempt.notices;
        noted
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .absorb(notices.clone());
        let report = attempt.report;
        let [file, _] = written;
        match attempt.state {
            Craft::COMPILED if file.is_file() => {
                if !report.is_empty() {
                    eprint!("{report}");
                }
                let number = self.turns;
                let replaced = self.crafted.insert(
                    local.source.clone(),
                    Crafted {
                        arguments: given,
                        environment: local.environment.clone(),
                        other: job.environment.clone(),
                        shipped: job.shipped.clone(),
                        apart,
                        used: numbers,
                        number,
                        seen: seen.clone(),
                        file: file.clone(),
                        report,
                        notices,
                    },
                );
                if let Some(replaced) = replaced.filter(|replaced| replaced.file != file) {
                    let _ = fs::remove_file(&replaced.file);
                    let dependencies = replaced
                        .file
                        .file_name()
                        .and_then(|name| name.to_str())
                        .and_then(|name| name.strip_prefix("lib"))
                        .map(|name| replaced.file.with_file_name(name).with_extension("d"));
                    if let Some(dependencies) = dependencies {
                        let _ = fs::remove_file(dependencies);
                    }
                }
                Ok((file, seen))
            }
            Craft::COMPILED => Err(Unbuilt::new(
                Trouble::Compiler,
                format!(
                    "rusterpret: the compiler wrote no library for the local library {}.\n\n{report}",
                    local.path
                ),
                seen,
                false,
            )),
            Craft::DIAGNOSED if seen.iter().any(|seen| seen.special) => Err(Unbuilt::new(
                Trouble::Unsupported,
                format!(
                    "rusterpret: the local library {} takes in a file that is a named pipe, a socket or a device and no file. The compiler would wait at it for as long as nothing is written to it, so the page is not prepared. Take in an ordinary file instead.\n\n{report}",
                    local.path
                ),
                seen,
                false,
            )),
            Craft::DIAGNOSED => Err(Unbuilt::new(
                Trouble::Diagnostic,
                format!(
                    "rusterpret: the local library {} does not compile.\n\n{report}",
                    local.path
                ),
                seen,
                false,
            )),
            _ => Err(Unbuilt::new(
                Trouble::Compiler,
                format!(
                    "rusterpret: the Rust compiler crashed while compiling the local library {}. A new analysis process serves the next request.\n\n{report}",
                    local.path
                ),
                seen,
                !apart,
            )),
        }
    }
}

struct Attempt {
    state: u8,
    report: String,
    seen: Vec<Seen>,
    notices: Notices,
    strayed: String,
}

wire!(struct Attempt { state, report, seen, notices, strayed });

struct Craft {
    arguments: Vec<String>,
    root: String,
    within: String,
    shipped: Vec<String>,
    homes: Vec<String>,
    environment: Vec<String>,
    other: Vec<String>,
}

wire!(struct Craft { arguments, root, within, shipped, homes, environment, other });

impl Craft {
    const FLAG: &'static str = "--craft";
    const COMPILED: u8 = 0;
    const DIAGNOSED: u8 = 1;
    const CRASHED: u8 = 2;

    fn run(&self) -> Attempt {
        let noted: Arc<Mutex<Notices>> = Arc::default();
        let mut crafter = Crafter {
            root: self.root.clone(),
            within: self.within.clone(),
            shipped: self.shipped.clone(),
            homes: self.homes.clone(),
            sources: Sources::default(),
            diagnostics: Diagnostics::default(),
            noted: Arc::clone(&noted),
            environment: self.environment.clone(),
            other: self.other.clone(),
            asked: None,
        };
        let compiled = panic::catch_unwind(AssertUnwindSafe(|| {
            rustc_driver::catch_fatal_errors(|| {
                rustc_driver::compiler_entrypoint(&self.arguments, &mut crafter)
            })
        }));
        let mut report = crafter.diagnostics.take();
        let refused = crafter.sources.refused();
        if !refused.is_empty() {
            let _ = write!(
                report,
                "\nrusterpret: while the interface for programs is on, the compiler sees only files that interface can read. It was not shown: {}\n",
                refused.join(", ")
            );
        }
        let notices = std::mem::take(&mut *noted.lock().unwrap_or_else(PoisonError::into_inner));
        Attempt {
            state: match compiled {
                Ok(Ok(())) => Self::COMPILED,
                Ok(Err(_)) => Self::DIAGNOSED,
                Err(_) => Self::CRASHED,
            },
            report,
            seen: crafter.sources.take(),
            notices,
            strayed: crafter.asked.unwrap_or_default(),
        }
    }

    fn apart(&self) -> Attempt {
        let failed = |error: io::Error| Attempt {
            state: Self::CRASHED,
            report: format!(
                "rusterpret: a process of its own for the library could not be used: {error}\n"
            ),
            seen: Vec::new(),
            notices: Notices::default(),
            strayed: String::new(),
        };
        let exchanged = || -> io::Result<Attempt> {
            let mut command = Command::new(std::env::current_exe()?);
            for (name, _) in Environment::handed(&self.other) {
                command.env_remove(name);
            }
            let mut child = command
                .envs(Environment::handed(&self.environment))
                .arg(Self::FLAG)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()?;
            let alone = Craft {
                arguments: self.arguments.clone(),
                root: self.root.clone(),
                within: self.within.clone(),
                shipped: self.shipped.clone(),
                homes: self.homes.clone(),
                environment: self.environment.clone(),
                other: Vec::new(),
            };
            let sent = child
                .stdin
                .take()
                .ok_or_else(|| io::Error::other("no pipe to the process"))
                .and_then(|input| Packet::of(&alone).send(input));
            let answer = child
                .stdout
                .take()
                .ok_or_else(|| io::Error::other("no pipe from the process"))
                .and_then(Packet::receive::<Attempt>);
            let _ = child.wait();
            sent.and(answer)
        };
        exchanged().unwrap_or_else(failed)
    }

    fn work() -> ExitCode {
        let Ok(craft) = Packet::receive::<Craft>(io::stdin().lock()) else {
            return ExitCode::from(2);
        };
        match Packet::of(&craft.run()).send(io::stdout().lock()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::from(2),
        }
    }
}

impl Drop for Workbench {
    fn drop(&mut self) {
        if !self.folder.as_os_str().is_empty() {
            let _ = fs::remove_dir_all(&self.folder);
            if self.held.take().is_some() {
                let _ = fs::remove_file(self.folder.with_extension(Self::HELD));
            }
        }
    }
}

struct Crafter {
    root: String,
    within: String,
    shipped: Vec<String>,
    homes: Vec<String>,
    sources: Sources,
    diagnostics: Diagnostics,
    noted: Arc<Mutex<Notices>>,
    environment: Vec<String>,
    other: Vec<String>,
    asked: Option<String>,
}

struct Environment;

impl Environment {
    const WITHHELD: char = '\u{1f}';
    const PLUMBING: [&'static str; 8] = [
        "PATH",
        "LD_LIBRARY_PATH",
        "DYLD_LIBRARY_PATH",
        "DYLD_FALLBACK_LIBRARY_PATH",
        "CARGO_MAKEFLAGS",
        "MAKEFLAGS",
        "MFLAGS",
        "CARGO_TARGET_DIR",
    ];

    fn pairs(given: &[String]) -> impl Iterator<Item = (&str, &str)> {
        given.iter().filter_map(|entry| entry.split_once('='))
    }

    fn given<'a>(given: &'a [String], name: &str) -> Option<&'a str> {
        Self::pairs(given)
            .find(|(known, _)| *known == name)
            .map(|(_, value)| value)
    }

    fn handed(given: &[String]) -> impl Iterator<Item = (&str, &str)> {
        Self::pairs(given).filter(|(name, _)| !Self::PLUMBING.contains(name))
    }

    fn strayed(tcx: TyCtxt<'_>, own: &[String], other: &[String]) -> Option<String> {
        let looked = tcx.sess.env_depinfo.borrow();
        looked
            .iter()
            .find(|(name, seen)| {
                let seen = seen.as_ref().map(|seen| seen.as_str());
                match Self::given(own, name.as_str()) {
                    Some(given) => seen != Some(given),
                    None => {
                        Self::given(other, name.as_str()).is_some()
                            || Self::withheld(own, name.as_str())
                            || (seen.is_some() && Self::plumbing(name.as_str()))
                    }
                }
            })
            .map(|(name, _)| match Self::withheld(own, name.as_str()) {
                true => format!("{}{name}", Self::WITHHELD),
                false => name.to_string(),
            })
    }

    fn withheld(given: &[String], name: &str) -> bool {
        given.iter().any(|entry| entry == name)
    }

    fn plumbing(name: &str) -> bool {
        Self::PLUMBING.contains(&name) || name.starts_with(Self::WITHHELD)
    }

    fn outcome(place: &str, name: &str) -> (Trouble, String) {
        if let Some(name) = name.strip_prefix(Self::WITHHELD) {
            return (
                Trouble::Unsupported,
                Frontend::unsupported(
                    place,
                    &[Finding {
                        position: None,
                        text: format!(
                            "a question with `env!` or `option_env!` for {name}, which cargo sets for the compiler and a project behind the interface does not get"
                        ),
                    }],
                ),
            );
        }
        match Self::plumbing(name) {
            true => (
                Trouble::Unsupported,
                Frontend::unsupported(
                    place,
                    &[Finding {
                        position: None,
                        text: format!(
                            "a question with `env!` or `option_env!` for {name}, which cargo and the toolchain set for the build itself"
                        ),
                    }],
                ),
            ),
            false => (Trouble::Compiler, Self::report(place, name)),
        }
    }

    fn report(place: &str, name: &str) -> String {
        format!(
            "rusterpret: {place} asks with env! or option_env! for {name}, and the analysis did not run with the value cargo gives its package. This is an error of Rusterpret, not of the program.\n"
        )
    }
}

#[derive(Clone, Default)]
struct Record {
    crate_name: String,
    arguments: Vec<String>,
    environment: Vec<String>,
}

wire!(struct Record { crate_name, arguments, environment });

#[derive(Clone, Copy, PartialEq)]
enum Standing {
    Taken,
    Quiet,
    Refused,
}

struct Setting {
    name: String,
    value: Option<String>,
    words: Vec<String>,
}

impl Setting {
    const FLAGS: [&'static str; 8] = [
        "-h",
        "--help",
        "-g",
        "-O",
        "--test",
        "-V",
        "--version",
        "-v",
    ];
    const SHORT: [(&'static str, &'static str); 10] = [
        ("-L", "-L"),
        ("-l", "-l"),
        ("-o", "-o"),
        ("-A", "--allow"),
        ("-W", "--warn"),
        ("-D", "--deny"),
        ("-F", "--forbid"),
        ("-C", "--codegen"),
        ("-Z", "-Z"),
        ("-j", "--jobs"),
    ];
    const LONG: [&'static str; 28] = [
        "--cfg",
        "--check-cfg",
        "--crate-type",
        "--crate-name",
        "--edition",
        "--emit",
        "--print",
        "--out-dir",
        "--explain",
        "--target",
        "--allow",
        "--warn",
        "--force-warn",
        "--deny",
        "--forbid",
        "--cap-lints",
        "--codegen",
        "--extern",
        "--sysroot",
        "--error-format",
        "--json",
        "--color",
        "--diagnostic-width",
        "--remap-path-prefix",
        "--remap-path-scope",
        "--jobs",
        "--jobs-frontend",
        "--jobs-backend",
    ];
    const TAKEN: [&'static str; 13] = [
        "--edition",
        "--crate-name",
        "--crate-type",
        "--cfg",
        "--check-cfg",
        "--allow",
        "--warn",
        "--deny",
        "--forbid",
        "--force-warn",
        "--cap-lints",
        "--extern",
        "-L",
    ];
    const TAKEN_CODEGEN: [&'static str; 4] =
        ["overflow-checks", "debug-assertions", "panic", "opt-level"];
    const QUIET: [&'static str; 8] = [
        "--error-format",
        "--json",
        "--color",
        "--diagnostic-width",
        "--emit",
        "--out-dir",
        "-o",
        "--target",
    ];
    const QUIET_CODEGEN: [&'static str; 15] = [
        "embed-bitcode",
        "debuginfo",
        "metadata",
        "extra-filename",
        "incremental",
        "linker",
        "linker-flavor",
        "link-arg",
        "link-args",
        "strip",
        "split-debuginfo",
        "codegen-units",
        "rpath",
        "lto",
        "prefer-dynamic",
    ];
    const QUIET_UNSTABLE: [&'static str; 1] = ["allow-features="];
    const ASKING: &'static str = "unstable-options";

    fn read(arguments: &[String]) -> Result<(Vec<Setting>, Vec<usize>), String> {
        let (mut settings, mut inputs) = (Vec::new(), Vec::new());
        let mut index = 0;
        while index < arguments.len() {
            let argument = arguments[index].as_str();
            index += 1;
            if argument == "-" || !argument.starts_with('-') {
                inputs.push(index - 1);
                continue;
            }
            let first = index - 1;
            if Self::FLAGS.contains(&argument) {
                settings.push(Setting {
                    name: argument.to_owned(),
                    value: None,
                    words: arguments[first..index].to_vec(),
                });
                continue;
            }
            if let Some(rest) = argument.strip_prefix("--") {
                let (name, joined) = match rest.split_once('=') {
                    Some((name, value)) => (format!("--{name}"), Some(value.to_owned())),
                    None => (argument.to_owned(), None),
                };
                if !Self::LONG.contains(&name.as_str()) {
                    return Err(name);
                }
                let value = match joined {
                    Some(value) => value,
                    None => {
                        index += 1;
                        arguments.get(index - 1).cloned().ok_or(name.clone())?
                    }
                };
                settings.push(Setting {
                    name,
                    value: Some(value),
                    words: arguments[first..index].to_vec(),
                });
                continue;
            }
            let Some((short, name)) = Self::SHORT
                .iter()
                .find(|(short, _)| argument.starts_with(short))
            else {
                return Err(argument.to_owned());
            };
            let value = match &argument[short.len()..] {
                "" => {
                    index += 1;
                    arguments
                        .get(index - 1)
                        .cloned()
                        .ok_or((*short).to_owned())?
                }
                joined => joined.to_owned(),
            };
            settings.push(Setting {
                name: (*name).to_owned(),
                value: Some(value),
                words: arguments[first..index].to_vec(),
            });
        }
        Ok((settings, inputs))
    }

    fn key(&self) -> String {
        let value = self.value.as_deref().unwrap_or_default();
        let name = value.split('=').next().unwrap_or_default();
        match self.name == "--codegen" {
            true => name.replace('_', "-"),
            false => name.to_owned(),
        }
    }

    fn standing(&self, asking: bool) -> Standing {
        let name = self.name.as_str();
        let known = |list: &[&str], word: &str| list.contains(&word);
        match name {
            "-Z" if asking && self.value.as_deref() == Some(Self::ASKING) => Standing::Quiet,
            "--codegen" if known(&Self::TAKEN_CODEGEN, &self.key()) => Standing::Taken,
            "--codegen" if known(&Self::QUIET_CODEGEN, &self.key()) => Standing::Quiet,
            "-Z" if known(
                &Self::QUIET_UNSTABLE,
                self.value.as_deref().unwrap_or_default(),
            ) =>
            {
                Standing::Quiet
            }
            "-g" | "--print" => Standing::Quiet,
            "-O" => Standing::Taken,
            name if known(&Self::TAKEN, name) => Standing::Taken,
            name if known(&Self::QUIET, name) => Standing::Quiet,
            _ => Standing::Refused,
        }
    }

    fn shown(&self) -> String {
        match self.name.as_str() {
            "--codegen" => format!("-C {}", self.key()),
            "-Z" => format!("-Z {}", self.key()),
            name => name.to_owned(),
        }
    }
}

struct Shim {
    folder: PathBuf,
    copy: PathBuf,
    owned: Vec<PathBuf>,
    library: OsString,
    bare: bool,
    shared: bool,
}

impl Shim {
    const SETTING: &'static str = "RUSTERPRET_CALLS";
    const LIBRARY: &'static str = "RUSTERPRET_CALLS_LIBRARY";
    const BARE: &'static str = "RUSTERPRET_CALLS_BARE";
    const COPY: &'static str = "RUSTERPRET_CALLS_COPY";
    const OWNED: &'static str = "RUSTERPRET_CALLS_OWNED";
    const STOOD: &'static str = "RUSTERPRET_CALLS_STOOD";
    const SHARED: &'static str = "RUSTERPRET_CALLS_SHARED";
    const LISTED: &'static str = "--emit=mir=/dev/null";
    const STANDING: &'static str = "PWD";
    const OWN: &'static str = "RUSTERPRET_CALLS";
    const BASE: &'static str = "base";
    const RECORDS: &'static str = "records";
    const REFUSED: &'static str = "refused";
    const EMPTY: &'static str = "empty.rs";
    const VERSION: &'static str = "-vV";
    const OURS: [&'static str; 1] = ["-Zalways-encode-mir"];
    const EMITTED: [&'static str; 2] = ["dep-info", "metadata"];
    const REMAP: &'static str = "--remap-path-prefix";
    const HOMES: &'static str = "RUSTERPRET_CALLS_HOMES";
    const MANIFEST: &'static str = "CARGO_MANIFEST_PATH";
    const PLACES: [&'static str; 2] = ["CARGO_MANIFEST_DIR", "CARGO_MANIFEST_PATH"];
    const SPOKEN: [&'static str; 5] = [
        "CARGO_PKG_",
        "CARGO_CRATE_NAME",
        "CARGO_MANIFEST_DIR",
        "CARGO_MANIFEST_PATH",
        "CARGO_PRIMARY_PACKAGE",
    ];

    fn active() -> Option<Shim> {
        let folder = PathBuf::from(Gate::on(Self::SETTING)?);
        let library = Gate::on(Self::LIBRARY)?;
        Some(Shim {
            folder,
            copy: PathBuf::from(Gate::on(Self::COPY)?),
            owned: Gate::on(Self::OWNED)
                .map(|owned| std::env::split_paths(&owned).collect())
                .unwrap_or_default(),
            library,
            bare: Gate::on(Self::BARE).is_some(),
            shared: Gate::on(Self::SHARED).is_some(),
        })
    }

    fn refuse(&self, what: &str) -> ExitCode {
        let note = self.folder.join(Self::REFUSED);
        let _ = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(note)
            .and_then(|mut file| writeln!(file, "{what}"));
        eprintln!("rusterpret: the compiler was not started: {what}");
        ExitCode::from(1)
    }

    fn unfolded(words: Vec<String>) -> io::Result<Vec<String>> {
        let mut unfolded = Vec::new();
        for word in words {
            match word.strip_prefix('@') {
                Some(file) => unfolded.extend(fs::read_to_string(file)?.lines().map(str::to_owned)),
                None => unfolded.push(word),
            }
        }
        Ok(unfolded)
    }

    fn mark(value: &[u8]) -> u64 {
        let mut hasher = DefaultHasher::new();
        hasher.write(value);
        hasher.finish()
    }

    fn based(folder: &Path, command: &Command, cleared: bool) -> io::Result<()> {
        let mut base: HashMap<OsString, OsString> = match cleared {
            true => HashMap::new(),
            false => std::env::vars_os().collect(),
        };
        for (name, value) in command.get_envs() {
            match value {
                Some(value) => base.insert(name.to_owned(), value.to_owned()),
                None => base.remove(name),
            };
        }
        let mut lines = String::new();
        for (name, value) in base {
            let _ = writeln!(
                lines,
                "{:016x} {:016x}",
                Self::mark(name.as_encoded_bytes()),
                Self::mark(value.as_encoded_bytes())
            );
        }
        fs::write(folder.join(Self::BASE), lines)
    }

    fn base(&self) -> Vec<(u64, u64)> {
        fs::read_to_string(self.folder.join(Self::BASE))
            .unwrap_or_default()
            .lines()
            .filter_map(|line| {
                let (name, value) = line.split_once(' ')?;
                Some((
                    u64::from_str_radix(name, 16).ok()?,
                    u64::from_str_radix(value, 16).ok()?,
                ))
            })
            .collect()
    }

    fn spoken(name: &str) -> bool {
        Self::SPOKEN
            .iter()
            .any(|spoken| name == *spoken || (spoken.ends_with('_') && name.starts_with(spoken)))
    }

    fn record(&self, crate_name: &str, arguments: &[String]) -> io::Result<()> {
        let base = self.base();
        let mut environment = Vec::new();
        let stood = std::env::var_os(Self::STOOD).filter(|stood| !stood.is_empty());
        let apart = self.folder.join(Frozen::APART);
        let shelled = |value: &OsString| {
            let value = Path::new(value);
            value == apart
                || fs::canonicalize(value)
                    .is_ok_and(|real| fs::canonicalize(&apart).is_ok_and(|other| other == real))
        };
        for (name, value) in std::env::vars_os() {
            let value = match &stood {
                Some(stood) if name == Self::STANDING && shelled(&value) => stood.clone(),
                _ => value,
            };
            let marks = (
                Self::mark(name.as_encoded_bytes()),
                Self::mark(value.as_encoded_bytes()),
            );
            if base.contains(&marks) {
                continue;
            }
            let (Some(name), Some(text)) = (name.to_str(), value.to_str()) else {
                return Err(io::Error::other("a variable of cargo that is not UTF-8"));
            };
            if name.starts_with(Self::OWN) {
                continue;
            }
            match self.bare && !Self::spoken(name) {
                true => environment.push(name.to_owned()),
                false => environment.push(format!("{name}={text}")),
            }
        }
        environment.sort();
        let record = Record {
            crate_name: crate_name.to_owned(),
            arguments: arguments.to_vec(),
            environment,
        };
        let folder = self.folder.join(Self::RECORDS);
        fs::create_dir_all(&folder)?;
        let bytes = Packet::of(&record).0;
        let file = folder.join(format!("{crate_name}-{:016x}", Self::mark(&bytes)));
        fs::write(file, bytes)
    }

    fn veil(&self, command: &mut Command) -> Option<()> {
        let text = |path: &Path| path.to_str().map(str::to_owned);
        let mut homes = Vec::new();
        for home in std::env::split_paths(&std::env::var_os(Self::HOMES).unwrap_or_default()) {
            homes.push(text(&home)?);
        }
        homes.sort_by_key(String::len);
        homes.dedup();
        let placed = PathBuf::from(std::env::var_os(Taken::PLACED)?);
        let manifest = std::env::var_os(Self::MANIFEST).map(PathBuf::from);
        let shown = Stock::shown(&homes, &placed)?;
        if !shown.starts_with(Stock::HOME) {
            for spelling in Crates::spelled(&placed) {
                let spelling = String::from_utf8(spelling).ok()?;
                command.arg(format!("{}={spelling}={shown}", Self::REMAP));
            }
        }
        for spelling in &homes {
            let veiled = Stock::HOME.trim_end_matches('/');
            command.arg(format!("{}={spelling}={veiled}", Self::REMAP));
        }
        let kept: Vec<(OsString, OsString)> = std::env::vars_os()
            .filter(|(name, _)| {
                name.to_str()
                    .is_some_and(|name| Self::spoken(name) && !Self::PLACES.contains(&name))
            })
            .collect();
        command.env_clear().envs(kept).env(Taken::PLACED, &shown);
        if let Some(file) = manifest.as_deref().and_then(Path::file_name) {
            command.env(Self::MANIFEST, Path::new(&shown).join(file));
        }
        Some(())
    }

    fn run(self, given: Vec<OsString>) -> ExitCode {
        let mut words = Vec::new();
        for word in given {
            match word.into_string() {
                Ok(word) => words.push(word),
                Err(_) => return self.refuse("an argument of the compiler that is not UTF-8"),
            }
        }
        let member = std::env::var_os(Taken::PLACED).is_some_and(|placed| {
            let placed = Path::new(&placed);
            placed.starts_with(&self.copy) || self.owned.iter().any(|own| own == placed)
        });
        if words.is_empty() {
            return self.refuse("a call without a compiler");
        }
        let rustc = words.remove(0);
        let own = fs::canonicalize(Path::new(Library::TOOLCHAIN).join("bin/rustc"));
        let rustc = match (own, fs::canonicalize(&rustc)) {
            (Ok(own), Ok(named)) if own == named => own,
            _ => {
                return self.refuse("a compiler other than the one of the toolchain of Rusterpret");
            }
        };
        if words == [Self::VERSION] {
            let error = Command::new(&rustc).arg(Self::VERSION).exec();
            eprintln!("rusterpret: the compiler could not be started: {error}");
            return ExitCode::from(1);
        }
        let Ok(mut arguments) = Self::unfolded(words) else {
            return self.refuse("a file of arguments that cannot be read");
        };
        let (settings, inputs) = match Setting::read(&arguments) {
            Ok(read) => read,
            Err(name) => {
                return self.refuse(&format!(
                    "the setting {name} of the compiler, which this version does not know"
                ));
            }
        };
        let values = |wanted: &str| {
            settings
                .iter()
                .filter(|setting| setting.name == wanted)
                .filter_map(|setting| setting.value.clone())
                .collect::<Vec<String>>()
        };
        let asking = !values("--print").is_empty();
        if let Some(setting) = settings
            .iter()
            .find(|setting| setting.standing(asking) == Standing::Refused)
        {
            return self.refuse(&format!(
                "the setting {} of the compiler, which the analysis does not take over",
                setting.shown()
            ));
        }
        if !asking {
            let emitted: Vec<String> = values("--emit")
                .iter()
                .flat_map(|emit| emit.split(','))
                .map(|kind| kind.split('=').next().unwrap_or_default().to_owned())
                .collect();
            if values("--crate-type")
                .iter()
                .any(|kind| kind == "proc-macro")
            {
                return self.refuse("a procedural macro, which the compiler would run natively");
            }
            if emitted.is_empty()
                || emitted
                    .iter()
                    .any(|kind| !Self::EMITTED.contains(&kind.as_str()))
            {
                return self.refuse(
                    "a call that makes more than metadata: a program, a build script or anything that is linked",
                );
            }
            let [input] = inputs.as_slice() else {
                return self.refuse("a call of the compiler with other than one source file");
            };
            if member {
                let crate_name = values("--crate-name").pop().unwrap_or_default();
                if self.record(&crate_name, &arguments).is_err() {
                    return self.refuse("a record of the call that could not be written");
                }
                arguments[*input] = self.folder.join(Self::EMPTY).display().to_string();
                arguments.push(String::from("--cap-lints=allow"));
            }
        }
        let enclosed = self.bare && !member && !asking;
        let mut command = match (enclosed, std::env::current_exe()) {
            (false, _) => Command::new(&rustc),
            (true, Ok(own)) => {
                let mut command = Command::new(own);
                command
                    .arg(Enclosed::FLAG)
                    .arg(std::env::var_os(Taken::PLACED).unwrap_or_default())
                    .arg(std::env::var_os(Self::HOMES).unwrap_or_default())
                    .arg(&rustc);
                command
            }
            (true, Err(_)) => return self.refuse("a compiler of its own that cannot be found"),
        };
        command.args(&arguments);
        if !values("--target").is_empty() {
            command.args(Self::OURS).arg("--sysroot").arg(&self.library);
            if self.shared && !asking {
                command.arg(Self::LISTED);
            }
        }
        if enclosed && self.veil(&mut command).is_none() {
            return self.refuse("a folder of a package that is not UTF-8");
        }
        let error = command.exec();
        eprintln!("rusterpret: the compiler could not be started: {error}");
        ExitCode::from(1)
    }
}

struct Enclosed {
    folder: String,
    homes: Vec<String>,
    root: String,
}

impl Enclosed {
    const FLAG: &'static str = "--enclosed";

    fn work(given: &[String]) -> ExitCode {
        let [folder, homes, arguments @ ..] = given else {
            return ExitCode::from(2);
        };
        let mut homes: Vec<String> = std::env::split_paths(homes)
            .filter_map(|home| home.to_str().map(str::to_owned))
            .collect();
        homes.sort_by_key(String::len);
        homes.dedup();
        let Ok(root) = std::env::current_dir() else {
            return ExitCode::from(2);
        };
        let mut enclosed = Enclosed {
            folder: folder.clone(),
            homes,
            root: root.display().to_string(),
        };
        rustc_driver::catch_with_exit_code(|| {
            rustc_driver::compiler_entrypoint(arguments, &mut enclosed)
        })
    }
}

impl Callbacks for Enclosed {
    fn after_expansion<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        let _ = tcx.resolver_for_lowering();
        tcx.sess
            .env_depinfo
            .borrow_mut()
            .retain(|(name, value)| value.is_some() || Shim::spoken(name.as_str()));
        Compilation::Continue
    }

    fn config(&mut self, config: &mut Config) {
        config.file_loader = Some(Box::new(Snapshot {
            own: true,
            ..Snapshot::new(
                (PathBuf::new(), String::new()),
                (&self.root, &self.folder),
                (std::slice::from_ref(&self.folder), &self.homes),
                Sources::default(),
            )
        }));
    }
}

struct LintCap;

impl LintCap {
    fn cargo(config: &mut Config) {
        config.lint_caps.insert(
            rustc_lint_defs::LintId::of(rustc_lint_defs::builtin::UNUSED_CRATE_DEPENDENCIES),
            rustc_lint_defs::Level::Allow,
        );
    }
}

impl Callbacks for Crafter {
    fn after_expansion<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        self.asked = Environment::strayed(tcx, &self.environment, &self.other);
        match self.asked {
            Some(_) => Compilation::Stop,
            None => Compilation::Continue,
        }
    }

    fn config(&mut self, config: &mut Config) {
        LintCap::cargo(config);
        Snapshot::new(
            (PathBuf::new(), String::new()),
            (&self.root, &self.within),
            (&self.shipped, &self.homes),
            self.sources.clone(),
        )
        .given(config);
        let (sink, noted) = (self.diagnostics.clone(), Arc::clone(&self.noted));
        config.psess_created = Some(Box::new(move |session| {
            let destination = AutoStream::never(Box::new(sink) as Box<dyn Write + Send>);
            let text =
                AnnotateSnippetEmitter::new(destination).sm(Some(session.clone_source_map()));
            session
                .dcx()
                .set_emitter(Box::new(Notary::new(text, noted)));
        }));
    }
}

struct Worker {
    child: Child,
    input: ChildStdin,
    output: ChildStdout,
    serial: u64,
    bench: PathBuf,
    given: Vec<String>,
    closing: bool,
}

impl Worker {
    const FLAG: &'static str = "--worker";
    const TEARDOWN: Duration = Duration::from_secs(1);

    fn start(
        library: &Path,
        within: &Path,
        home: &Path,
        serial: u64,
        given: &[String],
    ) -> io::Result<Worker> {
        let bare = !within.as_os_str().is_empty();
        if cfg!(fuzzing) {
            return Err(io::Error::other("no analysis while fuzzing"));
        }
        let mut command = Command::new(std::env::current_exe()?);
        if bare {
            command.env_clear();
        }
        command.envs(Environment::handed(given));
        for hook in Gate::HOOKS {
            match std::env::var_os(hook) {
                Some(value) => command.env(hook, value),
                None => command.env_remove(hook),
            };
        }
        command.env("RUSTC_ICE", "0").arg(Self::FLAG).arg(library);
        if bare {
            command.arg(within).arg(home);
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let bench = Workbench::of(library, child.id());
        match (child.stdin.take(), child.stdout.take()) {
            (Some(input), Some(output)) => Ok(Worker {
                child,
                input,
                output,
                serial,
                bench,
                given: given.to_vec(),
                closing: false,
            }),
            _ => Err(io::Error::other("the analysis process has no pipes")),
        }
    }

    fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    fn analyse(&mut self, job: &Job, patience: Duration) -> io::Result<Verdict> {
        self.exchange(Some(job), patience)
    }

    fn settle(&mut self, patience: Duration) -> io::Result<Verdict> {
        self.closing = false;
        self.exchange(None, patience)
    }

    fn exchange(&mut self, job: Option<&Job>, patience: Duration) -> io::Result<Verdict> {
        let (child, input, output) = (&mut self.child, &mut self.input, &mut self.output);
        thread::scope(|scope| {
            let (done, finished) = mpsc::channel();
            let exchange = thread::Builder::new().spawn_scoped(scope, move || {
                let answer = job
                    .map_or(Ok(()), |job| Packet::of(job).send(input))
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
        let ended = match self.child.wait() {
            Ok(status) => status.to_string(),
            Err(error) => return error.to_string(),
        };
        let _ = fs::remove_dir_all(&self.bench);
        ended
    }
}

#[derive(Default)]
struct Pool {
    idle: Vec<Worker>,
    alive: usize,
    started: u64,
    stale: u64,
}

#[derive(Default)]
struct Holdings {
    turn: u64,
    pages: HashMap<String, Holding>,
    seeds: HashMap<u64, (Seal, Arc<[Function]>)>,
}

#[derive(Clone, Default)]
struct Holding {
    worker: u64,
    used: u64,
    base: Seal,
    functions: Arc<[Function]>,
}

struct Mixed;

impl Holdings {
    const MOST: usize = Stock::PAGES * Workers::LIMIT;

    fn keeper(&self, path: &str) -> Option<u64> {
        self.pages.get(path).map(|holding| holding.worker)
    }

    fn of(&mut self, path: &str, worker: u64) -> Holding {
        self.turn += 1;
        let turn = self.turn;
        match self
            .pages
            .get_mut(path)
            .filter(|holding| holding.worker == worker)
        {
            Some(holding) => {
                holding.used = turn;
                holding.clone()
            }
            None => Holding::default(),
        }
    }

    fn seed(&self, worker: u64) -> Option<(Seal, Arc<[Function]>)> {
        self.seeds.get(&worker).cloned()
    }

    fn forget(&mut self, worker: u64, path: &str) {
        self.seeds.remove(&worker);
        if self.keeper(path) == Some(worker) {
            self.pages.remove(path);
        }
    }

    fn keep(&mut self, path: &str, worker: u64, base: Seal, functions: Arc<[Function]>) {
        self.turn += 1;
        let holding = Holding {
            worker,
            used: self.turn,
            base,
            functions,
        };
        self.pages.insert(path.to_owned(), holding);
        if self.pages.len() > Self::MOST {
            let oldest = self
                .pages
                .iter()
                .min_by_key(|(_, holding)| holding.used)
                .map(|(path, _)| path.clone());
            if let Some(path) = oldest {
                self.pages.remove(&path);
            }
        }
    }
}

struct Workers {
    library: PathBuf,
    patience: Duration,
    within: String,
    pool: Mutex<Pool>,
    freed: Condvar,
    holdings: Mutex<Holdings>,
}

impl Workers {
    const LIMIT: usize = 4;
    const PATIENCE: u64 = 30;
    const LONGEST: u64 = 3600;
    const SETTING: &'static str = "--analysis-limit";

    fn warm(&self) {
        if let Ok(Some(worker)) = self.take(Instant::now() + self.patience, None, &[]) {
            self.give(worker);
        }
    }

    fn take(
        &self,
        deadline: Instant,
        keeper: Option<u64>,
        given: &[String],
    ) -> io::Result<Option<Worker>> {
        let mut pool = self.pool.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            let known = pool
                .idle
                .iter()
                .position(|worker| Some(worker.serial) == keeper);
            if let Some(position) = known {
                let last = pool.idle.len() - 1;
                pool.idle.swap(position, last);
            }
            while let Some(mut worker) = pool.idle.pop() {
                if (worker.closing || worker.alive())
                    && worker.given == given
                    && worker.serial > pool.stale
                {
                    return Ok(Some(worker));
                }
                self.holdings
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .seeds
                    .remove(&worker.serial);
                worker.end();
                pool.alive -= 1;
            }
            if pool.alive < Self::LIMIT {
                pool.alive += 1;
                pool.started += 1;
                let serial = pool.started;
                drop(pool);
                return Worker::start(
                    &self.library,
                    Path::new(&self.within),
                    &Crates::home(),
                    serial,
                    given,
                )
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

    fn renew(&self) {
        let mut pool = self.pool.lock().unwrap_or_else(PoisonError::into_inner);
        pool.stale = pool.started;
    }

    fn lose(&self) {
        let mut pool = self.pool.lock().unwrap_or_else(PoisonError::into_inner);
        pool.alive -= 1;
        self.freed.notify_one();
    }

    fn ready(
        &self,
        deadline: Instant,
        keeper: Option<u64>,
        given: &[String],
    ) -> Result<Worker, Option<io::Error>> {
        loop {
            let mut worker = match self.take(deadline, keeper, given) {
                Ok(Some(worker)) => worker,
                Ok(None) => return Err(None),
                Err(error) => return Err(Some(error)),
            };
            if !worker.closing {
                return Ok(worker);
            }
            let left = deadline.saturating_duration_since(Instant::now());
            let settled = worker.settle(left.min(Worker::TEARDOWN));
            if matches!(&settled, Ok(closing) if !closing.retire) {
                return Ok(worker);
            }
            self.holdings
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .seeds
                .remove(&worker.serial);
            let end = worker.end();
            self.lose();
            match settled {
                Err(error) if error.kind() == io::ErrorKind::TimedOut => eprintln!(
                    "rusterpret: the analysis process did not finish the teardown after its last answer within {} ms and was stopped ({end}). A new analysis process serves the next request.",
                    Worker::TEARDOWN.as_millis()
                ),
                _ => eprintln!(
                    "rusterpret: the analysis process ended after its last answer ({end}). A new analysis process serves the next request."
                ),
            }
        }
    }

    fn analyse(&self, job: Job) -> (Outcome, Vec<Seen>, Notices) {
        let failed = |report: String| {
            (
                Outcome::Rejected(Trouble::Compiler, report),
                Vec::new(),
                Notices::default(),
            )
        };
        let unserved = |path: &str| {
            failed(format!(
                "rusterpret: no analysis process became free within the limit of {} s, so {path} was not analysed. The limit is set with {} <seconds>.",
                self.patience.as_secs(),
                Self::SETTING
            ))
        };
        let arrived = Instant::now();
        let deadline = arrived + self.patience;
        let keeper = self
            .holdings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .keeper(&job.path);
        let unready = |error: Option<io::Error>| match error {
            None => unserved(&job.path),
            Some(error) => failed(format!(
                "rusterpret: the analysis process cannot be started: {error}"
            )),
        };
        let mut worker = match self.ready(deadline, keeper, &job.environment) {
            Ok(worker) => worker,
            Err(error) => return unready(error),
        };
        let mut serial = worker.serial;
        let begun = Instant::now();
        let mut whole = false;
        let answer = loop {
            let (held, seed) = {
                let mut holdings = self.holdings.lock().unwrap_or_else(PoisonError::into_inner);
                match whole {
                    true => (Holding::default(), None),
                    false => (holdings.of(&job.path, serial), holdings.seed(serial)),
                }
            };
            let job = Job {
                held: held.base.length + held.functions.len() as u32,
                base: seed.as_ref().map(|(seal, _)| *seal).unwrap_or_default(),
                told: whole,
                ..job.clone()
            };
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                self.give(worker);
                return unserved(&job.path);
            }
            let verdict = match worker.analyse(&job, left) {
                Ok(verdict) => verdict,
                Err(error) => break Err(error),
            };
            let outcome = match self.received(&job.path, serial, held, seed, verdict.outcome) {
                Err(Mixed) if !whole && !verdict.retire => {
                    self.holdings
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .forget(serial, &job.path);
                    eprintln!(
                        "rusterpret: the library functions the analysis process sent for {} did not fit those the server holds; it is asked once more for all of them.",
                        job.path
                    );
                    whole = true;
                    if verdict.early {
                        worker.closing = true;
                        self.give(worker);
                        worker = match self.ready(deadline, Some(serial), &job.environment) {
                            Ok(worker) => worker,
                            Err(error) => return unready(error),
                        };
                        serial = worker.serial;
                    }
                    continue;
                }
                Err(Mixed) => {
                    self.holdings
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .forget(serial, &job.path);
                    worker.end();
                    self.lose();
                    return failed(format!(
                        "rusterpret: internal interpreter error: the library functions the analysis process sent for {} did not fit those the server holds, also when it was asked for all of them. A new analysis process serves the next request.",
                        job.path
                    ));
                }
                Ok(outcome) => outcome,
            };
            break Ok((
                verdict.retire,
                verdict.early,
                outcome,
                verdict.sources,
                verdict.notices,
            ));
        };
        match answer {
            Ok((true, _, outcome, sources, notices)) => {
                self.holdings
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .seeds
                    .remove(&serial);
                worker.end();
                self.lose();
                (outcome, sources, notices)
            }
            Ok((false, early, outcome, sources, notices)) => {
                worker.closing = early;
                self.give(worker);
                (outcome, sources, notices)
            }
            Err(error) => {
                self.holdings
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .seeds
                    .remove(&serial);
                let end = worker.end();
                self.lose();
                failed(if error.kind() == io::ErrorKind::TimedOut {
                    format!(
                        "rusterpret: {} was not prepared within the limit of {} s: {} ms went to waiting for a free analysis process and {} ms to the analysis, which was stopped. A new analysis process serves the next request. The limit is set with {} <seconds>.",
                        job.path,
                        self.patience.as_secs(),
                        begun.duration_since(arrived).as_millis(),
                        begun.elapsed().as_millis(),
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
    fn received(
        &self,
        path: &str,
        worker: u64,
        held: Holding,
        seed: Option<(Seal, Arc<[Function]>)>,
        outcome: Outcome,
    ) -> Result<Outcome, Mixed> {
        let Outcome::Ready(mut program) = outcome else {
            return Ok(outcome);
        };
        let (from, stocked, claim) = (
            program.from as usize,
            program.stocked as usize,
            program.seal,
        );
        let reach = stocked.saturating_sub(from);
        if stocked < from || reach > program.functions.len() {
            return Err(Mixed);
        }
        let mut holdings = self.holdings.lock().unwrap_or_else(PoisonError::into_inner);
        let total = held.base.length as usize + held.functions.len();
        let (shared, base, more) = match from {
            0 if stocked == 0 => (Arc::default(), Seal::default(), Arc::default()),
            0 if claim.length == 0 => {
                let own = program.functions.split_off(stocked);
                let kept: Arc<[Function]> =
                    Arc::from(std::mem::replace(&mut program.functions, own));
                (Arc::clone(&kept), Seal::default(), kept)
            }
            0 => {
                let length = claim.length as usize;
                if length > stocked || Seal::of(&program.functions[..length]) != claim {
                    return Err(Mixed);
                }
                let own = program.functions.split_off(length);
                let sent = std::mem::replace(&mut program.functions, own);
                let shared = match holdings.seeds.get(&worker) {
                    Some((seal, functions)) if *seal == claim => Arc::clone(functions),
                    _ => {
                        let functions: Arc<[Function]> = Arc::from(sent);
                        holdings
                            .seeds
                            .insert(worker, (claim, Arc::clone(&functions)));
                        while holdings.seeds.len() > Workers::LIMIT {
                            let oldest = holdings
                                .seeds
                                .keys()
                                .copied()
                                .filter(|other| *other != worker)
                                .min();
                            match oldest {
                                Some(oldest) => holdings.seeds.remove(&oldest),
                                None => break,
                            };
                        }
                        functions
                    }
                };
                let more = Arc::from(&program.functions[..stocked - length]);
                (shared, claim, more)
            }
            _ if from == total && held.base == claim && held.base.length == 0 => {
                let added = &program.functions[..reach];
                let kept: Arc<[Function]> = held.functions.iter().chain(added).cloned().collect();
                holdings.keep(path, worker, Seal::default(), kept);
                drop(holdings);
                program.shared = Shared(held.functions);
                return Ok(Outcome::Ready(program));
            }
            _ => {
                let Some((seal, functions)) =
                    seed.filter(|(seal, _)| *seal == claim && claim.length > 0)
                else {
                    return Err(Mixed);
                };
                let prefix: &[Function] = match from == total && held.base == claim {
                    true => &held.functions,
                    false if from == seal.length as usize => &[],
                    false => return Err(Mixed),
                };
                let mut more = prefix.to_vec();
                more.extend_from_slice(&program.functions[..reach]);
                let mut whole = prefix.to_vec();
                whole.append(&mut program.functions);
                program.functions = whole;
                (functions, seal, Arc::from(more))
            }
        };
        if stocked > 0 {
            holdings.keep(path, worker, base, more);
        }
        drop(holdings);
        program.shared = Shared(shared);
        Ok(Outcome::Ready(program))
    }
}

struct Prepared {
    version: u64,
    source: String,
    sources: Vec<Seen>,
    outcome: Outcome,
    notices: Arc<Notices>,
    crates: u64,
}

impl Prepared {
    fn lasting(&self) -> bool {
        !matches!(self.outcome, Outcome::Rejected(Trouble::Compiler, _))
    }

    fn refused(trouble: Trouble, report: String) -> Arc<Prepared> {
        Arc::new(Prepared {
            version: 0,
            source: String::new(),
            sources: Vec::new(),
            outcome: Outcome::Rejected(trouble, report),
            notices: Arc::default(),
            crates: 0,
        })
    }
}

struct Pending {
    version: u64,
    source: String,
    crates: u64,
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
    fn settle(&self, outcome: Outcome, sources: Vec<Seen>, notices: Notices) -> Arc<Prepared> {
        let prepared = Arc::new(Prepared {
            version: self.pending.version,
            source: self.pending.source.clone(),
            sources,
            outcome,
            notices: Arc::new(notices),
            crates: self.pending.crates,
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
                Notices::default(),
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

enum Stocking {
    Idle,
    Running(u64),
    Ready,
}

struct Shelved {
    stocking: Stocking,
    failed: Option<(u64, Trouble, String)>,
}

struct Attempted {
    shelved: Arc<(Mutex<Shelved>, Condvar)>,
    attempt: u64,
    outcome: Option<Result<(), (Trouble, String)>>,
}

impl Drop for Attempted {
    fn drop(&mut self) {
        let (shelved, turned) = &*self.shelved;
        let mut held = shelved.lock().unwrap_or_else(PoisonError::into_inner);
        match self.outcome.take() {
            Some(Ok(())) => held.stocking = Stocking::Ready,
            Some(Err((trouble, report))) => {
                held.stocking = Stocking::Idle;
                held.failed = Some((self.attempt, trouble, report));
            }
            None => {
                held.stocking = Stocking::Idle;
                held.failed = Some((
                    self.attempt,
                    Trouble::Compiler,
                    String::from(
                        "rusterpret: cannot prepare the standard library: its preparation ended without a result, which is an error of Rusterpret. The next request prepares it again.\n",
                    ),
                ));
            }
        }
        turned.notify_all();
    }
}

struct Larder {
    cache: Option<PathBuf>,
    limit: Duration,
    patience: Duration,
    journal: Arc<Journal>,
    shelved: Arc<(Mutex<Shelved>, Condvar)>,
    placed: bool,
    tenancy: Mutex<Option<fs::File>>,
}

impl Larder {
    fn stocked(ready: bool) -> Arc<(Mutex<Shelved>, Condvar)> {
        let stocking = match ready {
            true => Stocking::Ready,
            false => Stocking::Idle,
        };
        Arc::new((
            Mutex::new(Shelved {
                stocking,
                failed: None,
            }),
            Condvar::new(),
        ))
    }

    fn occupy(&self) {
        let Some(cache) = &self.cache else {
            return;
        };
        let (folder, _, _) = Library::places(cache, self.placed);
        let mut held = self.tenancy.lock().unwrap_or_else(PoisonError::into_inner);
        if !held
            .as_ref()
            .is_some_and(|file| Tenancy::current(file, &folder))
        {
            *held = Tenancy::taken(&folder);
        }
    }

    fn vanished(&self, outcome: &Outcome) -> bool {
        let Some(cache) = &self.cache else {
            return false;
        };
        matches!(
            outcome,
            Outcome::Rejected(Trouble::Diagnostic | Trouble::Compiler, _)
        ) && !Library::places(cache, self.placed).2.is_file()
    }

    fn restock(&self) {
        let (shelved, _) = &*self.shelved;
        let mut held = shelved.lock().unwrap_or_else(PoisonError::into_inner);
        if matches!(held.stocking, Stocking::Ready) {
            held.stocking = Stocking::Idle;
        }
    }

    fn first(&self) -> Result<(), (Trouble, String)> {
        let Some(cache) = &self.cache else {
            return Ok(());
        };
        self.occupy();
        Library::prepare(cache, &self.journal, self.limit, self.placed).map_err(
            |(trouble, report)| (trouble, Self::told(self.placed, &self.journal, report)),
        )?;
        let (shelved, _) = &*self.shelved;
        shelved
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .stocking = Stocking::Ready;
        Ok(())
    }

    fn ready(&self) -> Result<(), (Trouble, String)> {
        let (shelved, turned) = &*self.shelved;
        let mut held = shelved.lock().unwrap_or_else(PoisonError::into_inner);
        let attempt = match (&held.stocking, &self.cache) {
            (Stocking::Ready, _) | (_, None) => return Ok(()),
            (Stocking::Running(attempt), _) => *attempt,
            (Stocking::Idle, Some(cache)) => {
                let attempt = held.failed.as_ref().map_or(1, |(last, _, _)| last + 1);
                held.stocking = Stocking::Running(attempt);
                let (cache, journal, shared) = (
                    cache.clone(),
                    Arc::clone(&self.journal),
                    Arc::clone(&self.shelved),
                );
                let (limit, placed) = (self.limit, self.placed);
                let started = thread::Builder::new().spawn(move || {
                    let mut attempted = Attempted {
                        shelved: shared,
                        attempt,
                        outcome: None,
                    };
                    Gate::stocking();
                    attempted.outcome = Some(
                        Library::prepare(&cache, &journal, limit, placed)
                            .map(|_| ())
                            .map_err(|(trouble, report)| {
                                (trouble, Self::told(placed, &journal, report))
                            }),
                    );
                });
                if started.is_err() {
                    held.stocking = Stocking::Idle;
                    return Err((
                        Trouble::Compiler,
                        String::from(
                            "rusterpret: cannot prepare the standard library: no thread could be started for it\n",
                        ),
                    ));
                }
                attempt
            }
        };
        let deadline = Instant::now() + self.patience;
        loop {
            match (&held.stocking, &held.failed) {
                (Stocking::Ready, _) => return Ok(()),
                (_, Some((last, trouble, report))) if *last >= attempt => {
                    return Err((*trouble, report.clone()));
                }
                _ => {}
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err((
                    Trouble::Compiler,
                    format!(
                        "rusterpret: the standard library is still being prepared, and this request waited for it for the limit of {} s. Its preparation goes on, ask again. The limit is set with {} <seconds>\n",
                        self.patience.as_secs(),
                        Workers::SETTING
                    ),
                ));
            }
            held = turned
                .wait_timeout(held, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    fn told(placed: bool, journal: &Journal, report: String) -> String {
        if !placed {
            return report;
        }
        let reason = report.strip_prefix("rusterpret: ").unwrap_or(&report);
        let reason = reason.split(':').next().unwrap_or(reason).trim_end();
        let hidden = format!(
            "rusterpret: {reason}. While the interface for programs is on, what stands in the way is named only in the output of the server, because it names files outside the served folder. The next request prepares the standard library again.\n"
        );
        journal.parted(report.trim_end(), hidden.trim_end());
        hidden
    }
}

struct Tenancy;

impl Tenancy {
    const FILE: &'static str = "in-use";
    const TRIES: usize = 8;

    fn same(file: &fs::File, path: &Path) -> bool {
        use std::os::unix::fs::MetadataExt;
        match (file.metadata(), fs::symlink_metadata(path)) {
            (Ok(held), Ok(named)) => held.ino() == named.ino() && held.dev() == named.dev(),
            _ => false,
        }
    }

    fn current(file: &fs::File, folder: &Path) -> bool {
        Self::same(file, &folder.join(Self::FILE))
    }

    fn joined(folder: &Path) -> Option<fs::File> {
        let path = folder.join(Self::FILE);
        let file = fs::File::open(&path).ok()?;
        file.lock_shared().ok()?;
        Self::same(&file, &path).then_some(file)
    }

    fn taken(folder: &Path) -> Option<fs::File> {
        fs::create_dir_all(folder).ok()?;
        let path = folder.join(Self::FILE);
        for _ in 0..Self::TRIES {
            let file = fs::OpenOptions::new()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(&path)
                .ok()?;
            file.lock_shared().ok()?;
            if Self::same(&file, &path) {
                return Some(file);
            }
        }
        None
    }
}

struct Shelf {
    name: String,
    folder: PathBuf,
    version: (u64, u64, u64),
    bytes: u64,
}

impl Shelf {
    fn read(entry: &fs::DirEntry, whole: bool) -> Option<Shelf> {
        let name = entry.file_name().into_string().ok()?;
        let mut parts = name.splitn(3, '-');
        let numbers: Vec<u64> = parts
            .next()?
            .split('.')
            .map(|part| {
                (!part.is_empty() && part.bytes().all(|digit| digit.is_ascii_digit()))
                    .then(|| part.parse().ok())
                    .flatten()
            })
            .collect::<Option<Vec<u64>>>()?;
        let recipe = parts.next()?;
        let rest = parts.next()?;
        if numbers.len() != 3
            || recipe.is_empty()
            || !recipe.bytes().all(|digit| digit.is_ascii_digit())
            || rest.is_empty()
        {
            return None;
        }
        let folder = entry.path();
        let kind = fs::symlink_metadata(&folder).ok()?;
        let marked = [Pantry::READY, Pantry::LOCK].iter().any(|marker| {
            fs::symlink_metadata(folder.join(marker)).is_ok_and(|found| found.is_file())
        });
        (kind.is_dir() && marked).then(|| Shelf {
            bytes: match whole {
                true => Self::weighed(&folder),
                false => Self::weighed(&folder.join(Pantry::LIBRARY)),
            },
            name,
            folder,
            version: (numbers[0], numbers[1], numbers[2]),
        })
    }

    fn weighed(folder: &Path) -> u64 {
        let mut bytes = 0;
        let mut ahead = vec![folder.to_path_buf()];
        while let Some(next) = ahead.pop() {
            for entry in fs::read_dir(&next).into_iter().flatten().flatten() {
                match entry.file_type() {
                    Ok(kind) if kind.is_dir() => ahead.push(entry.path()),
                    Ok(kind) if kind.is_file() => {
                        bytes += fs::symlink_metadata(entry.path()).map_or(0, |found| found.len());
                    }
                    _ => {}
                }
            }
        }
        bytes
    }

    fn shown(&self) -> String {
        format!("{} ({} MB)", self.name, self.bytes.div_ceil(1_000_000))
    }

    fn own(&self) -> bool {
        format!("{}.{}.{}", self.version.0, self.version.1, self.version.2)
            == env!("CARGO_PKG_VERSION")
    }

    fn early(&self) -> bool {
        self.version < Pantry::FIRST
    }

    fn held(&self, name: &str, made: bool) -> Result<Option<fs::File>, String> {
        use std::os::unix::fs::OpenOptionsExt;
        let mut options = fs::OpenOptions::new();
        options
            .read(true)
            .custom_flags(Platform::HOST.nofollow | Platform::HOST.nonblock);
        if made {
            options.write(true).create(true).truncate(false);
        }
        let file = match options.open(self.folder.join(name)) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound && !made => return Ok(None),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(String::from(Pantry::GONE));
            }
            Err(error) => return Err(format!("its file {name} cannot be opened: {error}")),
        };
        if !file.metadata().is_ok_and(|found| found.is_file()) {
            return Err(format!("its file {name} is no regular file"));
        }
        match file.try_lock() {
            Ok(()) => Ok(Some(file)),
            Err(fs::TryLockError::WouldBlock) => Err(String::from(match name {
                Pantry::LOCK => {
                    "another process holds its lock: a start of that version that prepares it, or another prune"
                }
                _ => {
                    "another process holds its file in-use: a server of that version, or another prune"
                }
            })),
            Err(fs::TryLockError::Error(error)) => Err(format!(
                "its file {name} cannot be locked here, so it is not known whether a server uses it: {error}"
            )),
        }
    }
}

struct Pantry {
    cache: PathBuf,
}

impl Pantry {
    const FIRST: (u64, u64, u64) = (0, 1, 35);
    const READY: &'static str = "ready";
    const LOCK: &'static str = "lock";
    const LIBRARY: &'static str = "library";
    const GONE: &'static str = "gone";
    const ASIDE: &'static str = "rusterpret-removing";
    const REMNANT: &'static str = "left by a prune that was interrupted";
    const WORKING: &'static str = "rusterpret-pruning";
    const EARLY: &'static str = "a server of a version before 0.1.35 does not show that it runs; `--all` removes it, and a server of that version that still runs takes no change of a page after it until it is restarted";
    const USAGE: &'static str = "usage: rusterpret cache\n       rusterpret cache prune [--all] [--dry-run]\n\n`cache` lists the prepared libraries in the cache folder. `cache prune` removes those of other versions that no server uses and no start prepares; the library of this version stays. A server of a version before 0.1.35 does not show that it runs, so its folder is removed only with `--all`, and such a server that still runs takes no change of a page after it until it is restarted. `--dry-run` shows what would be removed and removes nothing.";

    fn run(rest: &[&str]) -> ExitCode {
        let (prune, all, dry) = match rest {
            [] => (false, false, false),
            ["prune", flags @ ..] => {
                let known = flags
                    .iter()
                    .all(|flag| ["--all", "--dry-run"].contains(flag));
                if !known || flags.len() > 2 || (flags.len() == 2 && flags[0] == flags[1]) {
                    eprintln!("{}", Self::USAGE);
                    return ExitCode::from(2);
                }
                (true, flags.contains(&"--all"), flags.contains(&"--dry-run"))
            }
            _ => {
                eprintln!("{}", Self::USAGE);
                return ExitCode::from(2);
            }
        };
        let Some(cache) = Library::home() else {
            eprintln!("rusterpret: no cache folder: set HOME or RUSTERPRET_CACHE");
            return ExitCode::FAILURE;
        };
        let pantry = Pantry { cache };
        match prune {
            false => pantry.listed(),
            true => pantry.pruned(all, dry),
        }
    }

    fn shelves(&self, whole: bool) -> Vec<Shelf> {
        let mut shelves: Vec<Shelf> = fs::read_dir(&self.cache)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| Shelf::read(&entry, whole))
            .collect();
        shelves.sort_by(|one, other| one.name.cmp(&other.name));
        shelves
    }

    fn remnants(&self) -> Vec<Shelf> {
        let start = format!(".{}-", Self::ASIDE);
        let mut found: Vec<Shelf> = fs::read_dir(&self.cache)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                let (number, rest) = name.strip_prefix(&start)?.split_once('-')?;
                let numbered =
                    !number.is_empty() && number.bytes().all(|digit| digit.is_ascii_digit());
                let folder = entry.path();
                let real = fs::symlink_metadata(&folder).is_ok_and(|found| found.is_dir());
                (numbered && !rest.is_empty() && real).then(|| Shelf {
                    bytes: Shelf::weighed(&folder),
                    name,
                    folder,
                    version: (0, 0, 0),
                })
            })
            .collect();
        found.sort_by(|one, other| one.name.cmp(&other.name));
        found
    }

    fn state(shelf: &Shelf) -> String {
        if shelf.own() {
            return String::from("this version");
        }
        if shelf.early() {
            return String::from(Self::EARLY);
        }
        match (
            shelf.held(Self::LOCK, false),
            shelf.held(Tenancy::FILE, false),
        ) {
            (Ok(_), Ok(_)) => String::from("no server uses it"),
            (Err(reason), _) | (_, Err(reason)) => reason,
        }
    }

    fn listed(&self) -> ExitCode {
        println!("cache folder {}", self.cache.display());
        let shelves = self.shelves(true);
        if shelves.is_empty() {
            println!("no prepared library");
        }
        for shelf in &shelves {
            println!("{}: {}", shelf.shown(), Self::state(shelf));
        }
        for remnant in self.remnants() {
            println!("{}: {}", remnant.shown(), Self::REMNANT);
        }
        ExitCode::SUCCESS
    }

    fn working(&self, number: &str) -> PathBuf {
        self.cache.join(format!(".{}-{number}.lock", Self::WORKING))
    }

    fn busy(&self, number: &str) -> bool {
        use std::os::unix::fs::OpenOptionsExt;
        if number == std::process::id().to_string() {
            return false;
        }
        let opened = fs::OpenOptions::new()
            .read(true)
            .custom_flags(Platform::HOST.nofollow | Platform::HOST.nonblock)
            .open(self.working(number));
        match opened {
            Ok(file) => matches!(file.try_lock(), Err(fs::TryLockError::WouldBlock)),
            Err(_) => false,
        }
    }

    fn pruned(&self, all: bool, dry: bool) -> ExitCode {
        let mut failed = false;
        let mut freed = 0;
        let own = self.working(&std::process::id().to_string());
        let working = match dry {
            true => None,
            false => fs::File::create(&own)
                .ok()
                .filter(|file| file.try_lock().is_ok()),
        };
        for shelf in self.shelves(true) {
            if shelf.own() {
                println!("kept {}: this version", shelf.shown());
                continue;
            }
            if shelf.early() && !all {
                println!("kept {}: {}", shelf.shown(), Self::EARLY);
                continue;
            }
            let held = shelf
                .held(Self::LOCK, !dry)
                .and_then(|lock| Ok((lock, shelf.held(Tenancy::FILE, !dry)?)));
            let held = match held {
                Ok(held) => held,
                Err(reason) if reason == Self::GONE => {
                    println!("gone {}: another process removed it", shelf.name);
                    continue;
                }
                Err(reason) => {
                    println!("kept {}: {reason}", shelf.shown());
                    continue;
                }
            };
            let early = match shelf.early() {
                true => {
                    "; a server of that version that still runs takes no change of a page until it is restarted"
                }
                false => "",
            };
            if dry {
                println!("would remove {}{early}", shelf.shown());
                freed += shelf.bytes;
                continue;
            }
            let aside = self.cache.join(format!(
                ".{}-{}-{}",
                Self::ASIDE,
                std::process::id(),
                shelf.name
            ));
            let removed =
                fs::rename(&shelf.folder, &aside).and_then(|()| fs::remove_dir_all(&aside));
            match removed {
                Ok(()) => {
                    println!("removed {}{early}", shelf.shown());
                    freed += shelf.bytes;
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    println!("gone {}: another process removed it", shelf.name);
                }
                Err(error) => {
                    failed = true;
                    println!("not removed {}: {error}", shelf.shown());
                }
            }
            drop(held);
        }
        for remnant in self.remnants() {
            let start = format!(".{}-", Self::ASIDE);
            let number = remnant
                .name
                .strip_prefix(&start)
                .and_then(|named| named.split_once('-'))
                .map_or("", |(number, _)| number);
            if self.busy(number) {
                println!("left {}: another prune is removing it", remnant.shown());
                continue;
            }
            let held = remnant
                .held(Self::LOCK, false)
                .and_then(|lock| Ok((lock, remnant.held(Tenancy::FILE, false)?)));
            if let Err(reason) = held {
                println!("kept {}: {}; {reason}", remnant.shown(), Self::REMNANT);
                continue;
            }
            if dry {
                println!("would remove {}: {}", remnant.shown(), Self::REMNANT);
                freed += remnant.bytes;
                continue;
            }
            let start = format!(".{}-", Self::ASIDE);
            let rest = remnant
                .name
                .strip_prefix(&start)
                .and_then(|named| named.split_once('-'))
                .map_or("", |(_, rest)| rest);
            let aside = self
                .cache
                .join(format!("{start}{}-{rest}", std::process::id()));
            let removed =
                fs::rename(&remnant.folder, &aside).and_then(|()| fs::remove_dir_all(&aside));
            match removed {
                Ok(()) => {
                    println!("removed {}: {}", remnant.shown(), Self::REMNANT);
                    freed += remnant.bytes;
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    println!("gone {}: another process removed it", remnant.name);
                }
                Err(error) => {
                    failed = true;
                    println!("not removed {}: {error}", remnant.shown());
                }
            }
            drop(held);
        }
        if working.is_some() {
            let start = format!(".{}-", Self::WORKING);
            for entry in fs::read_dir(&self.cache).into_iter().flatten().flatten() {
                let name = entry.file_name();
                let number = name
                    .to_str()
                    .and_then(|name| name.strip_prefix(&start)?.strip_suffix(".lock"));
                if let Some(number) = number.filter(|number| !self.busy(number)) {
                    let _ = fs::remove_file(self.working(number));
                }
            }
        }
        drop(working);
        println!(
            "{} {} MB",
            match dry {
                true => "would free",
                false => "freed",
            },
            freed.div_ceil(1_000_000)
        );
        match failed {
            true => ExitCode::FAILURE,
            false => ExitCode::SUCCESS,
        }
    }

    fn told(cache: &Path) -> Option<String> {
        let pantry = Pantry {
            cache: cache.to_path_buf(),
        };
        let others: Vec<Shelf> = pantry
            .shelves(false)
            .into_iter()
            .filter(|shelf| !shelf.own())
            .collect();
        let bytes: u64 = others.iter().map(|shelf| shelf.bytes).sum();
        (!others.is_empty()).then(|| {
            format!(
                "rusterpret: the cache folder holds {} prepared {} of other versions, {} MB for the libraries alone; `rusterpret cache` lists them with what else they hold, and `rusterpret cache prune` removes those no server uses",
                others.len(),
                match others.len() {
                    1 => "library",
                    _ => "libraries",
                },
                bytes.div_ceil(1_000_000)
            )
        })
    }
}

struct Workshop {
    shelf: Mutex<HashMap<PathBuf, Arc<Mutex<Slot>>>>,
    workers: Workers,
    crates: Arc<Crates>,
    stock: Larder,
    journal: Arc<Journal>,
}

impl Workshop {
    fn analysed(&self, job: Job) -> (Outcome, Vec<Seen>, Notices) {
        self.workers.analyse(job)
    }

    fn examined(
        &self,
        path: &str,
        source: &str,
        root: &Path,
        built: Arc<Built>,
    ) -> ((Outcome, Vec<Seen>, Notices), Arc<Built>) {
        let found = self.analysed(self.job(path, source, root, &built));
        if !self.stock.vanished(&found.0) {
            return (found, built);
        }
        self.journal.note(
            "rusterpret: the prepared standard library is gone from the cache folder, so it is prepared again",
        );
        self.workers.renew();
        self.crates.forget();
        self.stock.restock();
        let built = match self.built() {
            Ok(built) => built,
            Err((trouble, report)) => {
                return (
                    (
                        Outcome::Rejected(trouble, report),
                        Vec::new(),
                        Notices::default(),
                    ),
                    built,
                );
            }
        };
        self.stock.occupy();
        (self.analysed(self.job(path, source, root, &built)), built)
    }

    fn built(&self) -> Result<Arc<Built>, (Trouble, String)> {
        self.stock.ready()?;
        let deadline = Instant::now() + self.workers.patience;
        let built = self.crates.current(deadline).map_err(|()| {
            let report = format!(
                "rusterpret: the dependencies of this project were not prepared within the limit of {} s. Their preparation goes on, and a later request uses it. The limit is set with {} <seconds>.",
                self.workers.patience.as_secs(),
                Workers::SETTING
            );
            (Trouble::Compiler, report)
        })?;
        match &built.trouble {
            Some((trouble, report)) => Err((*trouble, report.clone())),
            None => Ok(built),
        }
    }

    fn job(&self, path: &str, source: &str, root: &Path, built: &Built) -> Job {
        Job {
            path: path.to_owned(),
            source: source.to_owned(),
            root: root.display().to_string(),
            within: self.workers.within.clone(),
            held: 0,
            edition: built.edition.clone(),
            options: built.options.clone(),
            shipped: built.shipped.clone(),
            homes: match self.workers.within.is_empty() {
                true => Vec::new(),
                false => Crates::spelled(&self.crates.home)
                    .into_iter()
                    .filter_map(|spelling| String::from_utf8(spelling).ok())
                    .collect(),
            },
            locals: built.locals.clone(),
            environment: built.environment.clone(),
            base: Seal::default(),
            told: false,
            profiles: built.profiles.clone(),
            name: built
                .named
                .iter()
                .find(|(file, _)| file == path)
                .map(|(_, name)| name.clone())
                .or_else(|| Graph::discovered(path, &built.found))
                .unwrap_or_default(),
        }
    }

    fn tidy(&self) {
        let shelf = self.shelf.lock().unwrap_or_else(PoisonError::into_inner);
        for (file, slot) in shelf.iter() {
            if !file.is_file() {
                slot.lock().unwrap_or_else(PoisonError::into_inner).current = None;
            }
        }
    }

    fn held(&self) -> usize {
        let shelf = self.shelf.lock().unwrap_or_else(PoisonError::into_inner);
        shelf
            .values()
            .filter(|slot| {
                slot.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .current
                    .is_some()
            })
            .count()
    }

    fn prepared(&self, page: &Script) -> io::Result<(Arc<Prepared>, Share)> {
        let built = match self.built() {
            Ok(built) => built,
            Err((trouble, report)) => {
                return Ok((Prepared::refused(trouble, report), Share::Fresh));
            }
        };
        let (slot, known) = {
            let mut shelf = self.shelf.lock().unwrap_or_else(PoisonError::into_inner);
            let known = shelf.contains_key(&page.file);
            (
                Arc::clone(shelf.entry(page.file.clone()).or_default()),
                known,
            )
        };
        if !known {
            self.tidy();
        }
        let mut checked = false;
        let pending = loop {
            let (pending, fresh) = {
                let mut slot = slot.lock().unwrap_or_else(PoisonError::into_inner);
                let source = Files::text(page.border(), &page.file)?;
                if let Some(current) = slot.current.as_ref().filter(|current| {
                    current.source == source
                        && current.crates == built.mark
                        && Sources::unchanged(&current.sources, page.border())
                }) {
                    return Ok((Arc::clone(current), Share::Reused));
                }
                match slot
                    .pending
                    .as_ref()
                    .filter(|pending| pending.source == source && pending.crates == built.mark)
                {
                    Some(pending) => (Arc::clone(pending), false),
                    None => {
                        slot.issued += 1;
                        let pending = Arc::new(Pending {
                            version: slot.issued,
                            source,
                            crates: built.mark,
                            result: Mutex::new(None),
                            done: Condvar::new(),
                        });
                        slot.pending = Some(Arc::clone(&pending));
                        (pending, true)
                    }
                }
            };
            if fresh {
                break pending;
            }
            self.journal.note(format!(
                "{} waits for the preparation of version {}",
                page.name, pending.version
            ));
            let prepared = pending.wait();
            if checked || Sources::unchanged(&prepared.sources, page.border()) {
                return Ok((prepared, Share::Shared));
            }
            checked = true;
            self.journal.note(format!(
                "a source of {} changed while version {} was prepared, so it is prepared again",
                page.name, pending.version
            ));
        };
        let claim = Claim {
            slot: &slot,
            pending: &pending,
        };
        let started = Instant::now();
        let ((outcome, sources, notices), _) =
            self.examined(&page.name, &pending.source, &page.root, built);
        let state = match &outcome {
            Outcome::Ready(program) => format!(
                "ready, {} library functions kept, {} translated, {} sent",
                program.kept,
                program.added,
                program.sent()
            ),
            Outcome::Rejected(trouble, _) => String::from(trouble.name()),
        };
        self.journal.note(format!(
            "prepared {} version {} in {} ms ({state})",
            page.name,
            pending.version,
            started.elapsed().as_millis()
        ));
        if let Some(hidden) = &page.hidden {
            self.journal.note(format!(
                "note: {} takes precedence over {hidden}",
                page.name
            ));
        }
        Ok((claim.settle(outcome, sources, notices), Share::Fresh))
    }
}

struct Built {
    mark: u64,
    edition: String,
    options: Vec<String>,
    shipped: Vec<String>,
    packages: Vec<String>,
    locals: Vec<Local>,
    shown: Vec<Vec<String>>,
    page: Vec<String>,
    named: Vec<(String, String)>,
    found: String,
    environment: Vec<String>,
    written: Vec<String>,
    trouble: Option<(Trouble, String)>,
    profiles: Vec<String>,
}

impl Built {
    fn plain() -> Built {
        Built {
            mark: 0,
            edition: String::from(Job::EDITION),
            options: Vec::new(),
            shipped: Vec::new(),
            packages: Vec::new(),
            locals: Vec::new(),
            shown: Vec::new(),
            page: Vec::new(),
            named: Vec::new(),
            found: String::new(),
            environment: Vec::new(),
            written: Vec::new(),
            trouble: None,
            profiles: Vec::new(),
        }
    }

    fn failed(mark: u64, trouble: Trouble, report: String) -> Built {
        Built {
            mark,
            trouble: Some((trouble, report)),
            ..Built::plain()
        }
    }

    fn state(&self) -> &'static str {
        match &self.trouble {
            None => "ready",
            Some((trouble, _)) => trouble.name(),
        }
    }

    fn described(&self) -> Json {
        let packages = self.packages.iter().cloned().map(Json::Text).collect();
        let libraries = self
            .locals
            .iter()
            .zip(&self.shown)
            .map(|(local, shown)| {
                Json::object([
                    ("name", Json::text(local.crate_name.clone())),
                    ("path", Json::text(local.path.clone())),
                    (
                        "arguments",
                        Json::List(shown.iter().cloned().map(Json::Text).collect()),
                    ),
                    (
                        "uses",
                        Json::List(
                            local
                                .uses
                                .iter()
                                .map(|used| Json::text(used.name.clone()))
                                .collect(),
                        ),
                    ),
                ])
            })
            .collect();
        let mut members = vec![
            (String::from("state"), Json::text(self.state())),
            (String::from("packages"), Json::List(packages)),
            (String::from("libraries"), Json::List(libraries)),
            (
                String::from("page"),
                Json::List(self.page.iter().cloned().map(Json::Text).collect()),
            ),
        ];
        if !self.written.is_empty() {
            members.push((
                String::from("written"),
                Json::List(self.written.iter().cloned().map(Json::Text).collect()),
            ));
        }
        if let Some((_, report)) = &self.trouble {
            members.push((String::from("report"), Json::text(report.clone())));
        }
        Json::Object(members)
    }
}

#[derive(Default)]
struct Yard {
    built: Option<Arc<Built>>,
    running: Option<Running>,
    issued: u64,
    expired: u64,
    lapsed: bool,
}

struct Running {
    serial: u64,
    mark: u64,
    process: Option<ChildStdin>,
}

#[derive(Default)]
struct Included {
    files: Vec<PathBuf>,
    findings: Vec<String>,
    unread: Vec<String>,
    cycle: Vec<String>,
}

#[derive(Default, Clone)]
struct Noticed {
    held: Vec<PathBuf>,
    shunned: Vec<PathBuf>,
    listed: Vec<PathBuf>,
}

impl Noticed {
    fn none(&self) -> bool {
        self.held.is_empty() && self.shunned.is_empty() && self.listed.is_empty()
    }
}

struct Inputs {
    manifest: Vec<u8>,
    lock: Option<Vec<u8>>,
    sort: u8,
    mark: u64,
}

struct Manifest;

impl Manifest {
    const ESCAPED: [(u8, usize); 4] = [(b'u', 4), (b'U', 8), (b'x', 2), (b'e', 0)];
    const UNREAD: &'static str = "a form";
    const ITEM: &'static str = "[]";

    fn listed(bytes: &[u8], key: &[&str]) -> Vec<String> {
        Self::paths(bytes)
            .unwrap_or_default()
            .into_iter()
            .filter(|path| {
                path.len() == key.len() + 2
                    && path[key.len()] == Self::ITEM
                    && path.iter().zip(key).all(|(a, b)| a == b)
            })
            .filter_map(|mut path| path.pop())
            .collect()
    }

    fn escaped(bytes: &[u8], at: usize, name: &mut Vec<u8>) -> usize {
        let Some(sign) = bytes.get(at) else {
            return at;
        };
        let digits = Self::ESCAPED
            .iter()
            .find(|(letter, _)| letter == sign)
            .map(|(_, digits)| *digits);
        let Some(digits) = digits.filter(|digits| *digits > 0) else {
            name.push(*sign);
            return at + 1;
        };
        let end = (at + 1 + digits).min(bytes.len());
        let value = std::str::from_utf8(&bytes[at + 1..end])
            .ok()
            .and_then(|hex| u32::from_str_radix(hex, 16).ok())
            .and_then(char::from_u32);
        match value {
            Some(value) => name.extend(value.to_string().as_bytes()),
            None => name.push(*sign),
        }
        end
    }

    fn pieces(bytes: &[u8]) -> Vec<Piece> {
        let mut pieces: Vec<Piece> = Vec::new();
        let mut name: Vec<u8> = Vec::new();
        let keep = |name: &mut Vec<u8>, pieces: &mut Vec<Piece>, empty: bool| {
            if empty || !name.is_empty() {
                pieces.push(Piece::Name(String::from_utf8_lossy(name).into_owned()));
                name.clear();
            }
        };
        let mut at = 0;
        while let Some(sign) = bytes.get(at).copied() {
            match sign {
                b'#' => {
                    keep(&mut name, &mut pieces, false);
                    while bytes.get(at).is_some_and(|sign| *sign != b'\n') {
                        at += 1;
                    }
                }
                b'"' | b'\'' => {
                    keep(&mut name, &mut pieces, false);
                    let long = bytes[at..].starts_with(&[sign; 3]);
                    at += if long { 3 } else { 1 };
                    loop {
                        match bytes.get(at).copied() {
                            None => break,
                            Some(b'\\') if sign == b'"' => {
                                at = Self::escaped(bytes, at + 1, &mut name);
                            }
                            Some(found) if found == sign && !long => {
                                at += 1;
                                break;
                            }
                            Some(found) if found == sign && bytes[at..].starts_with(&[sign; 3]) => {
                                at += 3;
                                while bytes.get(at) == Some(&sign) {
                                    at += 1;
                                }
                                break;
                            }
                            Some(b'\n') if !long => break,
                            Some(found) => {
                                name.push(found);
                                at += 1;
                            }
                        }
                    }
                    keep(&mut name, &mut pieces, true);
                }
                sign if sign.is_ascii_alphanumeric() || b"_-+:".contains(&sign) => {
                    name.push(sign);
                    at += 1;
                }
                other => {
                    keep(&mut name, &mut pieces, false);
                    if b"[]{}=.,\n".contains(&other) {
                        pieces.push(Piece::Sign(other));
                    }
                    at += 1;
                }
            }
        }
        keep(&mut name, &mut pieces, false);
        pieces
    }

    fn key(pieces: &[Piece], at: &mut usize) -> Option<Vec<String>> {
        let mut key = Vec::new();
        loop {
            match pieces.get(*at) {
                Some(Piece::Name(name)) => key.push(name.clone()),
                _ => return None,
            }
            *at += 1;
            match pieces.get(*at) {
                Some(Piece::Sign(b'.')) => *at += 1,
                _ => return Some(key),
            }
        }
    }

    fn value(
        pieces: &[Piece],
        at: &mut usize,
        path: &[String],
        paths: &mut Vec<Vec<String>>,
        valued: bool,
    ) -> Option<()> {
        match pieces.get(*at) {
            Some(Piece::Sign(b'{')) => {
                *at += 1;
                loop {
                    while matches!(pieces.get(*at), Some(Piece::Sign(b'\n' | b','))) {
                        *at += 1;
                    }
                    if matches!(pieces.get(*at), Some(Piece::Sign(b'}'))) {
                        *at += 1;
                        return Some(());
                    }
                    let mut inner = path.to_vec();
                    inner.extend(Self::key(pieces, at)?);
                    if !matches!(pieces.get(*at), Some(Piece::Sign(b'='))) {
                        return None;
                    }
                    *at += 1;
                    paths.push(inner.clone());
                    Self::value(pieces, at, &inner, paths, valued)?;
                }
            }
            Some(Piece::Sign(b'[')) => {
                *at += 1;
                loop {
                    while matches!(pieces.get(*at), Some(Piece::Sign(b'\n' | b','))) {
                        *at += 1;
                    }
                    if matches!(pieces.get(*at), Some(Piece::Sign(b']'))) {
                        *at += 1;
                        return Some(());
                    }
                    if let Some(Piece::Name(name)) = pieces.get(*at) {
                        let mut item = path.to_vec();
                        item.extend([String::from(Self::ITEM), name.clone()]);
                        paths.push(item);
                    }
                    Self::value(pieces, at, path, paths, valued)?;
                }
            }
            Some(Piece::Name(name)) => {
                if valued {
                    let mut stated = path.to_vec();
                    stated.push(name.clone());
                    paths.push(stated);
                }
                while matches!(pieces.get(*at), Some(Piece::Name(_) | Piece::Sign(b'.'))) {
                    *at += 1;
                }
                Some(())
            }
            _ => None,
        }
    }

    fn paths(bytes: &[u8]) -> Option<Vec<Vec<String>>> {
        Self::read(bytes, false)
    }

    fn read(bytes: &[u8], valued: bool) -> Option<Vec<Vec<String>>> {
        let pieces = Self::pieces(bytes);
        let mut paths: Vec<Vec<String>> = Vec::new();
        let mut table: Vec<String> = Vec::new();
        let mut at = 0;
        while let Some(piece) = pieces.get(at) {
            match piece {
                Piece::Sign(b'\n') => at += 1,
                Piece::Sign(b'[') => {
                    at += 1;
                    let doubled = matches!(pieces.get(at), Some(Piece::Sign(b'[')));
                    at += usize::from(doubled);
                    table = Self::key(&pieces, &mut at)?;
                    for _ in 0..=usize::from(doubled) {
                        if !matches!(pieces.get(at), Some(Piece::Sign(b']'))) {
                            return None;
                        }
                        at += 1;
                    }
                    paths.push(table.clone());
                }
                Piece::Name(_) => {
                    let mut path = table.clone();
                    path.extend(Self::key(&pieces, &mut at)?);
                    if !matches!(pieces.get(at), Some(Piece::Sign(b'='))) {
                        return None;
                    }
                    at += 1;
                    paths.push(path.clone());
                    Self::value(&pieces, &mut at, &path, &mut paths, valued)?;
                    if !matches!(pieces.get(at), None | Some(Piece::Sign(b'\n'))) {
                        return None;
                    }
                }
                Piece::Sign(_) => return None,
            }
        }
        Some(paths)
    }

    fn names(bytes: &[u8], sought: &[&[&str]]) -> Vec<String> {
        let Some(paths) = Self::paths(bytes) else {
            return vec![String::from(Self::UNREAD)];
        };
        let mut found: Vec<String> = Vec::new();
        for start in sought {
            let named = paths.iter().any(|path| {
                path.len() >= start.len() && path.iter().zip(start.iter()).all(|(a, b)| a == b)
            });
            if named {
                found.push(start.join("."));
            }
        }
        found
    }
}

enum Piece {
    Name(String),
    Sign(u8),
}

struct Dot;

impl Dot {
    const DOTS: [char; 4] = ['.', '\u{2024}', '\u{fe52}', '\u{ff0e}'];
    const SKIPPED: [(u32, u32); 346] = [
        (0x00ad, 0x00ad),
        (0x0300, 0x036f),
        (0x0483, 0x0489),
        (0x0591, 0x05bd),
        (0x05bf, 0x05bf),
        (0x05c1, 0x05c2),
        (0x05c4, 0x05c5),
        (0x05c7, 0x05c9),
        (0x0600, 0x0605),
        (0x0610, 0x061a),
        (0x061c, 0x061c),
        (0x064b, 0x065f),
        (0x0670, 0x0670),
        (0x06d6, 0x06dd),
        (0x06df, 0x06e4),
        (0x06e7, 0x06e8),
        (0x06ea, 0x06ed),
        (0x070f, 0x070f),
        (0x0711, 0x0711),
        (0x0730, 0x074a),
        (0x07a6, 0x07b0),
        (0x07eb, 0x07f3),
        (0x07fd, 0x07fd),
        (0x0816, 0x0819),
        (0x081b, 0x0823),
        (0x0825, 0x0827),
        (0x0829, 0x082d),
        (0x0859, 0x085b),
        (0x0890, 0x0891),
        (0x0897, 0x089f),
        (0x08ca, 0x0903),
        (0x093a, 0x093c),
        (0x093e, 0x094f),
        (0x0951, 0x0957),
        (0x0962, 0x0963),
        (0x0981, 0x0983),
        (0x09bc, 0x09bc),
        (0x09be, 0x09c4),
        (0x09c7, 0x09c8),
        (0x09cb, 0x09cd),
        (0x09d7, 0x09d7),
        (0x09e2, 0x09e3),
        (0x09fe, 0x09fe),
        (0x0a01, 0x0a03),
        (0x0a3c, 0x0a3c),
        (0x0a3e, 0x0a42),
        (0x0a47, 0x0a48),
        (0x0a4b, 0x0a4d),
        (0x0a51, 0x0a51),
        (0x0a70, 0x0a71),
        (0x0a75, 0x0a75),
        (0x0a81, 0x0a83),
        (0x0abc, 0x0abc),
        (0x0abe, 0x0ac5),
        (0x0ac7, 0x0ac9),
        (0x0acb, 0x0acd),
        (0x0ae2, 0x0ae3),
        (0x0afa, 0x0aff),
        (0x0b01, 0x0b03),
        (0x0b3c, 0x0b3c),
        (0x0b3e, 0x0b44),
        (0x0b47, 0x0b48),
        (0x0b4b, 0x0b4d),
        (0x0b53, 0x0b57),
        (0x0b62, 0x0b63),
        (0x0b82, 0x0b82),
        (0x0bbe, 0x0bc2),
        (0x0bc6, 0x0bc8),
        (0x0bca, 0x0bcd),
        (0x0bd7, 0x0bd7),
        (0x0c00, 0x0c04),
        (0x0c3c, 0x0c3c),
        (0x0c3e, 0x0c44),
        (0x0c46, 0x0c48),
        (0x0c4a, 0x0c4d),
        (0x0c55, 0x0c56),
        (0x0c62, 0x0c63),
        (0x0c81, 0x0c83),
        (0x0cbc, 0x0cbc),
        (0x0cbe, 0x0cc4),
        (0x0cc6, 0x0cc8),
        (0x0cca, 0x0ccd),
        (0x0cd5, 0x0cd6),
        (0x0ce2, 0x0ce3),
        (0x0cf3, 0x0cf3),
        (0x0d00, 0x0d03),
        (0x0d3b, 0x0d3c),
        (0x0d3e, 0x0d44),
        (0x0d46, 0x0d48),
        (0x0d4a, 0x0d4d),
        (0x0d57, 0x0d57),
        (0x0d62, 0x0d63),
        (0x0d81, 0x0d83),
        (0x0dca, 0x0dca),
        (0x0dcf, 0x0dd4),
        (0x0dd6, 0x0dd6),
        (0x0dd8, 0x0ddf),
        (0x0df2, 0x0df3),
        (0x0e31, 0x0e31),
        (0x0e34, 0x0e3a),
        (0x0e47, 0x0e4e),
        (0x0eb1, 0x0eb1),
        (0x0eb4, 0x0ebc),
        (0x0ec8, 0x0ece),
        (0x0f18, 0x0f19),
        (0x0f35, 0x0f35),
        (0x0f37, 0x0f37),
        (0x0f39, 0x0f39),
        (0x0f3e, 0x0f3f),
        (0x0f71, 0x0f84),
        (0x0f86, 0x0f87),
        (0x0f8d, 0x0f97),
        (0x0f99, 0x0fbc),
        (0x0fc6, 0x0fc6),
        (0x102b, 0x103e),
        (0x1056, 0x1059),
        (0x105e, 0x1060),
        (0x1062, 0x1064),
        (0x1067, 0x106d),
        (0x1071, 0x1074),
        (0x1082, 0x108d),
        (0x108f, 0x108f),
        (0x109a, 0x109d),
        (0x115f, 0x1160),
        (0x135d, 0x135f),
        (0x1712, 0x1715),
        (0x1732, 0x1734),
        (0x1752, 0x1753),
        (0x1772, 0x1773),
        (0x17b4, 0x17d3),
        (0x17dd, 0x17dd),
        (0x180b, 0x180f),
        (0x1885, 0x1886),
        (0x18a9, 0x18a9),
        (0x1920, 0x192b),
        (0x1930, 0x193b),
        (0x1a17, 0x1a1b),
        (0x1a55, 0x1a5e),
        (0x1a60, 0x1a7c),
        (0x1a7f, 0x1a7f),
        (0x1ab0, 0x1af0),
        (0x1b00, 0x1b04),
        (0x1b34, 0x1b44),
        (0x1b6b, 0x1b73),
        (0x1b80, 0x1b82),
        (0x1ba1, 0x1bad),
        (0x1be6, 0x1bf3),
        (0x1c24, 0x1c37),
        (0x1cd0, 0x1cd2),
        (0x1cd4, 0x1ce8),
        (0x1ced, 0x1ced),
        (0x1cf4, 0x1cf4),
        (0x1cf7, 0x1cf9),
        (0x1dc0, 0x1dff),
        (0x200b, 0x200f),
        (0x202a, 0x202e),
        (0x2060, 0x206f),
        (0x20d0, 0x20f0),
        (0x2cef, 0x2cf1),
        (0x2d7f, 0x2d7f),
        (0x2de0, 0x2dff),
        (0x302a, 0x302f),
        (0x3099, 0x309a),
        (0x3164, 0x3164),
        (0xa66f, 0xa672),
        (0xa674, 0xa67d),
        (0xa69e, 0xa69f),
        (0xa6f0, 0xa6f1),
        (0xa802, 0xa802),
        (0xa806, 0xa806),
        (0xa80b, 0xa80b),
        (0xa823, 0xa827),
        (0xa82c, 0xa82c),
        (0xa880, 0xa881),
        (0xa8b4, 0xa8c5),
        (0xa8e0, 0xa8f1),
        (0xa8ff, 0xa8ff),
        (0xa926, 0xa92d),
        (0xa947, 0xa953),
        (0xa980, 0xa983),
        (0xa9b3, 0xa9c0),
        (0xa9e5, 0xa9e5),
        (0xaa29, 0xaa36),
        (0xaa43, 0xaa43),
        (0xaa4c, 0xaa4d),
        (0xaa7b, 0xaa7d),
        (0xaab0, 0xaab0),
        (0xaab2, 0xaab4),
        (0xaab7, 0xaab8),
        (0xaabe, 0xaabf),
        (0xaac1, 0xaac1),
        (0xaaeb, 0xaaef),
        (0xaaf5, 0xaaf6),
        (0xabe3, 0xabea),
        (0xabec, 0xabed),
        (0xfb1e, 0xfb1e),
        (0xfe00, 0xfe0f),
        (0xfe20, 0xfe2f),
        (0xfeff, 0xfeff),
        (0xffa0, 0xffa0),
        (0xfff0, 0xfffb),
        (0x101fd, 0x101fd),
        (0x102e0, 0x102e0),
        (0x10376, 0x1037a),
        (0x10a01, 0x10a03),
        (0x10a05, 0x10a06),
        (0x10a0c, 0x10a0f),
        (0x10a38, 0x10a3a),
        (0x10a3f, 0x10a3f),
        (0x10ae5, 0x10ae6),
        (0x10d24, 0x10d27),
        (0x10d69, 0x10d6d),
        (0x10eab, 0x10eac),
        (0x10ecb, 0x10ecf),
        (0x10ef0, 0x10eff),
        (0x10f46, 0x10f50),
        (0x10f82, 0x10f85),
        (0x11000, 0x11002),
        (0x11038, 0x11046),
        (0x11070, 0x11070),
        (0x11073, 0x11074),
        (0x1107f, 0x11082),
        (0x110b0, 0x110ba),
        (0x110bd, 0x110bd),
        (0x110c2, 0x110c2),
        (0x110cd, 0x110cd),
        (0x11100, 0x11102),
        (0x11127, 0x11134),
        (0x11145, 0x11146),
        (0x11173, 0x11173),
        (0x11180, 0x11182),
        (0x111b3, 0x111c0),
        (0x111c9, 0x111cc),
        (0x111ce, 0x111cf),
        (0x1122c, 0x11237),
        (0x1123e, 0x1123e),
        (0x11241, 0x11241),
        (0x112df, 0x112ea),
        (0x11300, 0x11303),
        (0x1133b, 0x1133c),
        (0x1133e, 0x11344),
        (0x11347, 0x11348),
        (0x1134b, 0x1134d),
        (0x11357, 0x11357),
        (0x11362, 0x11363),
        (0x11366, 0x1136c),
        (0x11370, 0x11374),
        (0x113b8, 0x113c0),
        (0x113c2, 0x113c2),
        (0x113c5, 0x113c5),
        (0x113c7, 0x113ca),
        (0x113cc, 0x113d0),
        (0x113d2, 0x113d2),
        (0x113e1, 0x113e2),
        (0x11435, 0x11446),
        (0x1145e, 0x1145e),
        (0x114b0, 0x114c3),
        (0x115af, 0x115b5),
        (0x115b8, 0x115c0),
        (0x115dc, 0x115dd),
        (0x11630, 0x11640),
        (0x116ab, 0x116b7),
        (0x1171d, 0x1172b),
        (0x1182c, 0x1183a),
        (0x11930, 0x11935),
        (0x11937, 0x11938),
        (0x1193b, 0x1193e),
        (0x11940, 0x11940),
        (0x11942, 0x11943),
        (0x119d1, 0x119d7),
        (0x119da, 0x119e0),
        (0x119e4, 0x119e4),
        (0x11a01, 0x11a0a),
        (0x11a33, 0x11a39),
        (0x11a3b, 0x11a3e),
        (0x11a47, 0x11a47),
        (0x11a51, 0x11a5b),
        (0x11a8a, 0x11a99),
        (0x11b60, 0x11b67),
        (0x11c2f, 0x11c36),
        (0x11c38, 0x11c3f),
        (0x11c92, 0x11ca7),
        (0x11ca9, 0x11cb6),
        (0x11d31, 0x11d36),
        (0x11d3a, 0x11d3a),
        (0x11d3c, 0x11d3d),
        (0x11d3f, 0x11d45),
        (0x11d47, 0x11d47),
        (0x11d8a, 0x11d8e),
        (0x11d90, 0x11d91),
        (0x11d93, 0x11d97),
        (0x11df0, 0x11df0),
        (0x11ef3, 0x11ef6),
        (0x11f00, 0x11f01),
        (0x11f03, 0x11f03),
        (0x11f34, 0x11f3a),
        (0x11f3e, 0x11f42),
        (0x11f5a, 0x11f5a),
        (0x13430, 0x13440),
        (0x13447, 0x13455),
        (0x1611e, 0x1612f),
        (0x16af0, 0x16af4),
        (0x16b30, 0x16b36),
        (0x16f4f, 0x16f4f),
        (0x16f51, 0x16f87),
        (0x16f8f, 0x16f92),
        (0x16fe4, 0x16fe4),
        (0x16ff0, 0x16ff1),
        (0x1bc9d, 0x1bc9e),
        (0x1bca0, 0x1bca3),
        (0x1cf00, 0x1cf2d),
        (0x1cf30, 0x1cf46),
        (0x1d127, 0x1d128),
        (0x1d165, 0x1d169),
        (0x1d16d, 0x1d182),
        (0x1d185, 0x1d18b),
        (0x1d1aa, 0x1d1ad),
        (0x1d242, 0x1d244),
        (0x1d250, 0x1d252),
        (0x1d25b, 0x1d25c),
        (0x1d25f, 0x1d25f),
        (0x1d280, 0x1d281),
        (0x1da00, 0x1da36),
        (0x1da3b, 0x1da6c),
        (0x1da75, 0x1da75),
        (0x1da84, 0x1da84),
        (0x1da9b, 0x1da9f),
        (0x1daa1, 0x1daaf),
        (0x1e000, 0x1e006),
        (0x1e008, 0x1e018),
        (0x1e01b, 0x1e021),
        (0x1e023, 0x1e024),
        (0x1e026, 0x1e02a),
        (0x1e08f, 0x1e08f),
        (0x1e130, 0x1e136),
        (0x1e2ae, 0x1e2ae),
        (0x1e2ec, 0x1e2ef),
        (0x1e4ec, 0x1e4ef),
        (0x1e5ee, 0x1e5ef),
        (0x1e6e3, 0x1e6e3),
        (0x1e6e6, 0x1e6e6),
        (0x1e6ee, 0x1e6ef),
        (0x1e6f5, 0x1e6f5),
        (0x1e8d0, 0x1e8d6),
        (0x1e944, 0x1e94a),
        (0xe0000, 0xe0fff),
    ];

    fn leads(name: &[u8]) -> bool {
        let () = Self::SORTED;
        if name.first() == Some(&b'.') {
            return true;
        }
        let text = String::from_utf8_lossy(name);
        let first = text.chars().find(|letter| {
            !letter.is_whitespace() && !letter.is_control() && !Self::skipped(*letter)
        });
        first.is_some_and(|letter| Self::DOTS.contains(&letter))
    }

    fn skipped(letter: char) -> bool {
        let code = letter as u32;
        Self::SKIPPED
            .binary_search_by(|(from, to)| match (code < *from, code > *to) {
                (true, _) => std::cmp::Ordering::Greater,
                (_, true) => std::cmp::Ordering::Less,
                _ => std::cmp::Ordering::Equal,
            })
            .is_ok()
    }

    const SORTED: () = {
        let mut at = 1;
        while at < Self::SKIPPED.len() {
            assert!(
                Self::SKIPPED[at - 1].1 < Self::SKIPPED[at].0
                    && Self::SKIPPED[at].0 <= Self::SKIPPED[at].1,
                "Dot::SKIPPED is searched in halves and must be sorted without overlap"
            );
            at += 1;
        }
    };
}

struct Frozen;

impl Frozen {
    const FILE: &'static str = "snapshot.toml";
    const APART: &'static str = "apart";
    const ORIGINS: &'static str = "--show-origin";
    const PLACED: [&'static str; 4] = [
        "build.dep-info-basedir",
        "build.target-dir",
        "http.cainfo",
        "install.root",
    ];
    const SOURCED: [&'static str; 2] = [".directory", ".local-registry"];

    fn key(line: &str) -> Option<(&str, &str)> {
        let (mut quote, mut escaped) = (None, false);
        for (at, letter) in line.char_indices() {
            match (quote, letter) {
                (Some('"'), _) if escaped => escaped = false,
                (Some('"'), '\\') => escaped = true,
                (Some(open), close) if open == close => quote = None,
                (Some(_), _) => {}
                (None, '"' | '\'') => quote = Some(letter),
                (None, ' ') if line[at..].starts_with(" = ") => {
                    return Some((&line[..at], &line[at + 3..]));
                }
                (None, _) => {}
            }
        }
        None
    }

    fn value(rest: &str) -> Option<(&str, &str)> {
        let end = match rest.chars().next()? {
            '"' => {
                let mut escaped = false;
                let mut end = None;
                for (at, letter) in rest.char_indices().skip(1) {
                    match letter {
                        _ if escaped => escaped = false,
                        '\\' => escaped = true,
                        '"' => {
                            end = Some(at + 1);
                            break;
                        }
                        _ => {}
                    }
                }
                end?
            }
            '\'' => rest[1..].find('\'')? + 2,
            _ => rest.find([' ', ',']).unwrap_or(rest.len()),
        };
        Some((&rest[..end], &rest[end..]))
    }

    fn origin(rest: &str) -> Option<Option<&str>> {
        match rest.trim_start_matches(',') {
            "" => Some(None),
            noted => noted.strip_prefix(" # ").map(Some),
        }
    }

    fn text(literal: &str) -> Option<String> {
        if let Some(inner) = literal
            .strip_prefix('\'')
            .and_then(|rest| rest.strip_suffix('\''))
        {
            return Some(inner.to_owned());
        }
        let inner = literal.strip_prefix('"')?.strip_suffix('"')?;
        let mut text = String::new();
        let mut letters = inner.chars();
        while let Some(letter) = letters.next() {
            if letter != '\\' {
                text.push(letter);
                continue;
            }
            match letters.next()? {
                'n' => text.push('\n'),
                't' => text.push('\t'),
                'r' => text.push('\r'),
                'b' => text.push('\u{8}'),
                'f' => text.push('\u{c}'),
                'e' => text.push('\u{1b}'),
                sign @ ('u' | 'U') => {
                    let digits = if sign == 'u' { 4 } else { 8 };
                    let hex: String = letters.by_ref().take(digits).collect();
                    text.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                }
                other => text.push(other),
            }
        }
        Some(text)
    }

    fn base(origin: Option<&str>) -> Option<PathBuf> {
        let file = Path::new(origin?);
        match file.is_absolute() {
            true => Some(file.parent()?.parent()?.to_path_buf()),
            false => None,
        }
    }

    fn placed(key: &str) -> bool {
        Self::PLACED.contains(&key)
            || (key.starts_with("source.") && Self::SOURCED.iter().any(|end| key.ends_with(end)))
    }

    fn named(key: &str) -> String {
        let plain: String = key
            .chars()
            .filter(|letter| !matches!(letter, '"' | '\''))
            .map(|letter| match letter {
                '.' | '-' => '_',
                other => other.to_ascii_uppercase(),
            })
            .collect();
        format!("CARGO_{plain}")
    }

    fn of(shown: &str, given: &dyn Fn(&str) -> bool) -> Result<(String, Vec<String>), String> {
        let unread = |line: &str| {
            format!(
                "the configuration of cargo holds a line this version cannot take into its snapshot: {line}"
            )
        };
        let mut entries: Vec<(String, Vec<String>, bool, Option<String>)> = Vec::new();
        let mut open = false;
        for line in shown.lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            if open {
                if line.trim() == "]" {
                    open = false;
                    continue;
                }
                let (item, rest) = Self::value(line.trim_start()).ok_or_else(|| unread(line))?;
                let origin = Self::origin(rest).ok_or_else(|| unread(line))?;
                let entry = entries.last_mut().ok_or_else(|| unread(line))?;
                entry.1.push(item.to_owned());
                if entry.3.is_none() {
                    entry.3 = origin.map(str::to_owned);
                }
                continue;
            }
            let (key, rest) = Self::key(line).ok_or_else(|| unread(line))?;
            if rest == "[" {
                open = true;
                entries.push((key.to_owned(), Vec::new(), true, None));
                continue;
            }
            if let Some(after) = rest.strip_prefix("[]") {
                let origin = Self::origin(after).ok_or_else(|| unread(line))?;
                entries.push((key.to_owned(), Vec::new(), true, origin.map(str::to_owned)));
                continue;
            }
            if rest.starts_with(['[', '{']) {
                return Err(unread(line));
            }
            let (value, rest) = Self::value(rest).ok_or_else(|| unread(line))?;
            let origin = Self::origin(rest).ok_or_else(|| unread(line))?;
            entries.push((
                key.to_owned(),
                vec![value.to_owned()],
                false,
                origin.map(str::to_owned),
            ));
        }
        if open {
            return Err(unread("a list that does not end"));
        }
        let relative: Vec<(String, Option<PathBuf>)> = entries
            .iter()
            .filter(|(key, values, _, _)| {
                key.starts_with("env.") && key.ends_with(".relative") && values == &["true"]
            })
            .map(|(key, _, _, _)| {
                let name = key.trim_end_matches(".relative").to_owned();
                let valued = format!("{name}.value");
                let origin = entries
                    .iter()
                    .find(|(other, _, _, _)| *other == valued)
                    .and_then(|(_, _, _, origin)| origin.as_deref());
                (name, Self::base(origin))
            })
            .collect();
        let mut text = String::new();
        for (key, values, listed, origin) in &entries {
            let set = given(&Self::named(key));
            if set && *listed {
                return Err(format!(
                    "the environment of the server and a configuration of cargo both set the list `{key}`, which cargo joins and this version does not yet"
                ));
            }
            if set {
                continue;
            }
            let moved = relative.iter().find(|(name, _)| {
                key.strip_prefix(name.as_str())
                    .is_some_and(|rest| rest == ".value" || rest == ".relative")
            });
            let base = match moved {
                Some((_, base)) => base.clone(),
                None => Self::base(origin.as_deref()).filter(|_| Self::placed(key)),
            };
            if *listed {
                let _ = writeln!(text, "{key} = [{}]", values.join(", "));
                continue;
            }
            let value = &values[0];
            let written = match (moved, base) {
                (Some(_), Some(_)) if key.ends_with(".relative") => String::from("false"),
                (_, Some(base)) => {
                    let path = Self::text(value).ok_or_else(|| unread(key))?;
                    Crates::quoted_text(&base.join(path).display().to_string())
                }
                _ => value.clone(),
            };
            let _ = writeln!(text, "{key} = {written}");
        }
        let mut origins: Vec<String> = entries
            .iter()
            .filter(|(key, _, _, _)| !given(&Self::named(key)))
            .filter_map(|(_, _, _, origin)| origin.clone())
            .collect();
        origins.sort();
        origins.dedup();
        Ok((text, origins))
    }
}

struct Predicate;

impl Predicate {
    fn told(flags: &[String]) -> Vec<(String, Option<String>)> {
        let output = Command::new(Path::new(Library::TOOLCHAIN).join("bin/rustc"))
            .args(["--print", "cfg", "--target", &Library::target()])
            .args(flags)
            .output();
        let text = output
            .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
            .unwrap_or_default();
        text.lines()
            .map(|line| match line.split_once('=') {
                Some((name, value)) => (name.to_owned(), Some(value.trim_matches('"').to_owned())),
                None => (line.to_owned(), None),
            })
            .collect()
    }

    fn holds(key: &str, known: &[(String, Option<String>)]) -> bool {
        let Some(inner) = key
            .strip_prefix("cfg(")
            .and_then(|rest| rest.strip_suffix(')'))
        else {
            return false;
        };
        let Some(tokens) = Self::tokens(inner) else {
            return false;
        };
        let mut at = 0;
        let held = Self::expression(&tokens, &mut at, known);
        held.filter(|_| at == tokens.len()).unwrap_or(false)
    }

    fn tokens(text: &str) -> Option<Vec<(bool, String)>> {
        let mut tokens = Vec::new();
        let mut letters = text.chars().peekable();
        while let Some(letter) = letters.next() {
            match letter {
                '(' | ')' | ',' | '=' => tokens.push((false, letter.to_string())),
                '"' => {
                    let mut quoted = String::from('"');
                    let mut closed = false;
                    for inner in letters.by_ref() {
                        if inner == '"' {
                            closed = true;
                            break;
                        }
                        quoted.push(inner);
                    }
                    if !closed {
                        return None;
                    }
                    tokens.push((false, quoted));
                }
                letter if letter.is_whitespace() => {}
                letter if letter.is_alphabetic() || letter == '_' => {
                    let mut name = String::from(letter);
                    let mut raw = false;
                    if letter == 'r' && letters.peek() == Some(&'#') {
                        letters.next();
                        raw = true;
                        name.clear();
                        match letters.next() {
                            Some(start) if start.is_alphabetic() || start == '_' => {
                                name.push(start)
                            }
                            _ => return None,
                        }
                    }
                    while let Some(next) = letters.peek() {
                        if next.is_alphanumeric() || *next == '_' {
                            name.push(*next);
                            letters.next();
                        } else {
                            break;
                        }
                    }
                    tokens.push((raw, name));
                }
                _ => return None,
            }
        }
        Some(tokens)
    }

    fn sign(tokens: &[(bool, String)], at: usize, sign: &str) -> bool {
        tokens
            .get(at)
            .is_some_and(|(raw, text)| !*raw && text == sign)
    }

    fn expression(
        tokens: &[(bool, String)],
        at: &mut usize,
        known: &[(String, Option<String>)],
    ) -> Option<bool> {
        let (raw, name) = tokens.get(*at)?.clone();
        if name.starts_with('"') || ["(", ")", ",", "="].contains(&name.as_str()) && !raw {
            return None;
        }
        *at += 1;
        let listed = !raw && (name == "all" || name == "any");
        if listed {
            if !Self::sign(tokens, *at, "(") {
                return None;
            }
            *at += 1;
            let mut held = Vec::new();
            while !Self::sign(tokens, *at, ")") {
                held.push(Self::expression(tokens, at, known)?);
                if Self::sign(tokens, *at, ",") {
                    *at += 1;
                } else if !Self::sign(tokens, *at, ")") {
                    return None;
                }
            }
            *at += 1;
            return Some(match name.as_str() {
                "all" => held.iter().all(|one| *one),
                _ => held.iter().any(|one| *one),
            });
        }
        if !raw && name == "not" {
            if !Self::sign(tokens, *at, "(") {
                return None;
            }
            *at += 1;
            let held = Self::expression(tokens, at, known)?;
            if !Self::sign(tokens, *at, ")") {
                return None;
            }
            *at += 1;
            return Some(!held);
        }
        if Self::sign(tokens, *at, "=") {
            let value = tokens.get(*at + 1)?.1.strip_prefix('"')?.to_owned();
            *at += 2;
            return Some(
                known
                    .iter()
                    .any(|(known, given)| *known == name && given.as_deref() == Some(&value)),
            );
        }
        Some(match name.as_str() {
            "true" => true,
            "false" => false,
            _ => known
                .iter()
                .any(|(known, given)| *known == name && given.is_none()),
        })
    }
}

type Trail = Result<(Scratch, Vec<PathBuf>, Vec<(PathBuf, bool)>), (Trouble, String)>;

struct Scratch(PathBuf);

impl Scratch {
    fn hollow(&self, inner: &Path) -> io::Result<()> {
        match Graph::plain(inner) {
            true => fs::create_dir_all(self.0.join(inner)),
            false => Err(io::Error::other(format!(
                "{} is not a plain path inside the copy",
                inner.display()
            ))),
        }
    }

    fn lay(&self, files: &[(&Path, &[u8])]) -> io::Result<()> {
        for (inner, bytes) in files {
            let plain = inner
                .components()
                .all(|part| matches!(part, std::path::Component::Normal(_)));
            if !plain || inner.as_os_str().is_empty() {
                return Err(io::Error::other(format!(
                    "{} is not a plain path inside the copy",
                    inner.display()
                )));
            }
            let path = self.0.join(inner);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, bytes)?;
        }
        Ok(())
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Own {
    id: String,
    name: String,
    relative: PathBuf,
    manifest: PathBuf,
    library: PathBuf,
    targets: Vec<PathBuf>,
}

struct Graph {
    direct: Vec<(String, String)>,
    beside: Vec<String>,
    shipped: Vec<String>,
    packages: Vec<String>,
    owned: Vec<Own>,
    spare: Vec<Own>,
}

impl Graph {
    const OUTSIDE: &'static str = "a path dependency leads outside the served folder";
    const DOTTED: &'static str = "a local library lies below a name that starts with a dot, which the interface for programs does not reach";
    const LINKED: &'static str = "a local library reached through a link is not supported yet";
    const RENAMED: &'static str = "a manifest names a local library by a name that is not the name its folder has in the file system, in upper and lower case or in the form of a letter, which is not supported yet. Write the name as the folder has it";
    const LIBRARIES: [&'static str; 5] = ["lib", "rlib", "dylib", "cdylib", "staticlib"];
    const UNPLACED: &'static str =
        "the library target of the page's package must lie inside its folder";
    const LIBRARYLESS: &'static str = "the page's package has no library target, from which this version takes the settings of the page";
    const ABSOLUTE: &'static str = "a local library is named by an absolute path, and while the interface for programs is on only local libraries named by a path relative to the manifest that names them are prepared";
    const TWOFOLD: &'static str = "a local library is named by an absolute path in one manifest and by a relative path in another, which is not supported yet: cargo would take the two for different packages in the copy of the project it works on. Name it by a relative path in both";
    const INDIRECT: &'static str = "a local library that neither the package of the page nor another local library uses as a normal dependency is not supported yet";
    const SPREAD: &'static str =
        "a target of a local library lies outside the folder of its package";
    const ANONYMOUS: &'static str = "a local library";
    const VIRTUAL: &'static str = "Cargo.toml has no [package], and a workspace without a package at its root is not supported yet";
    const ASIDE: &'static str = "Cargo.toml names default-members without the package at its root, so cargo run and cargo build in this folder do not take the page. Add \".\" to default-members, or leave default-members out; natively the page is reached with cargo run -p";
    const RIVAL: &'static str = "Cargo.toml names default-members beside the package at its root, and one of them has a binary, so cargo run in this folder cannot tell which binary to run. Leave that member out of default-members; natively the page alone is reached with cargo run -p";
    const DEEP: &'static str = "Cargo.toml names members of the workspace by a pattern with `**`, which is not supported yet. Name the folders by a pattern for one level, as in crates/*";
    const MANY: &'static str = "a pattern for the members of the workspace meets more than 256 folders, or folders with more than 4096 entries are read for it, which is more than this version takes";
    const OPEN: &'static str = "a pattern for the members of the workspace has a part that begins with `*`, `?` or a set that holds the dot, so it would meet names that start with a dot, which the interface for programs does not reach. While the interface is on, begin the part with a letter or with a set without the dot, as in crates/[a-z]*, or name the members one by one";
    const LONG: &'static str = "a pattern for the members of the workspace has a part of more than 255 characters or with more than 16 `*`, which is more than this version takes";
    const LONGEST: usize = 255;
    const STARS: usize = 16;
    const MOST: usize = 256;
    const READ: usize = 4096;
    const FIXED: &'static str = "Cargo.toml names a member of the workspace by an absolute path, which is not supported yet. Name it by a path relative to Cargo.toml";
    const BEYOND: &'static str =
        "a manifest names a workspace or a member outside the served folder";
    const PATCHED: &'static str =
        "a package that [patch] or [replace] takes from a folder is not supported yet";
    const CRATES_IO: [&'static str; 2] = [
        "registry+https://github.com/rust-lang/crates.io-index",
        "sparse+https://index.crates.io/",
    ];

    fn text(value: Option<&Json>) -> String {
        value.and_then(Json::as_text).unwrap_or_default().to_owned()
    }

    fn items<'a>(value: Option<&'a Json>, name: &str) -> &'a [Json] {
        value
            .and_then(|value| value.get(name))
            .map_or(&[], Json::items)
    }

    fn kinds(dependency: &Json) -> impl Iterator<Item = Option<&str>> {
        Self::items(Some(dependency), "dep_kinds")
            .iter()
            .map(|kind| kind.get("kind").and_then(Json::as_text))
    }

    fn dotted(place: &Path, grounds: &(PathBuf, PathBuf)) -> bool {
        let inner = place
            .strip_prefix(&grounds.0)
            .or_else(|_| place.strip_prefix(&grounds.1))
            .unwrap_or(place);
        inner.iter().any(|part| Dot::leads(part.as_encoded_bytes()))
    }

    fn tidy(named: &str) -> String {
        let mut parts: Vec<&str> = Vec::new();
        for part in named.split('/') {
            match part {
                "" | "." => {}
                ".." if parts.last().is_some_and(|last| *last != "..") => {
                    parts.pop();
                }
                part => parts.push(part),
            }
        }
        match named.starts_with('/') {
            true => format!("/{}", parts.join("/")),
            false => parts.join("/"),
        }
    }

    fn wild(pattern: &str) -> bool {
        pattern.contains(['*', '?', '['])
    }

    fn fits(pattern: &[char], name: &[char]) -> bool {
        let (mut at, mut on) = (0, 0);
        let mut star: Option<(usize, usize)> = None;
        loop {
            let step = match pattern.get(at) {
                Some('*') => {
                    star = Some((at + 1, on));
                    at += 1;
                    continue;
                }
                None if on == name.len() => return true,
                Some(_) if on < name.len() => Self::met(&pattern[at..], name[on]),
                _ => None,
            };
            match (step, star) {
                (Some(used), _) => {
                    at += used;
                    on += 1;
                }
                (None, Some((after, held))) if held < name.len() => {
                    star = Some((after, held + 1));
                    at = after;
                    on = held + 1;
                }
                _ => return false,
            }
        }
    }

    fn open(part: &[char]) -> bool {
        match part.first() {
            Some('*' | '?') => true,
            Some('[') => Self::met(part, '.').is_some() || !part[1..].contains(&']'),
            _ => false,
        }
    }

    fn met(pattern: &[char], sign: char) -> Option<usize> {
        match pattern.split_first()? {
            ('?', _) => Some(1),
            ('[', rest) => {
                let negated = rest.first() == Some(&'!');
                let set = &rest[usize::from(negated)..];
                let end = set.iter().skip(1).position(|found| *found == ']')?;
                let set = &set[..end + 1];
                let mut held = false;
                let mut at = 0;
                while at < set.len() {
                    if at + 2 < set.len() && set[at + 1] == '-' {
                        held |= (set[at]..=set[at + 2]).contains(&sign);
                        at += 3;
                    } else {
                        held |= set[at] == sign;
                        at += 1;
                    }
                }
                (held != negated).then_some(usize::from(negated) + end + 3)
            }
            (found, _) => (*found == sign).then_some(1),
        }
    }

    fn matched(
        ground: &Path,
        bare: bool,
        pattern: &str,
        listed: &mut Vec<PathBuf>,
    ) -> Result<Vec<PathBuf>, String> {
        let mut reached = vec![PathBuf::new()];
        let mut read = 0;
        for part in pattern.split('/').filter(|part| !part.is_empty()) {
            if part.contains("**") {
                return Err(String::from(Self::DEEP));
            }
            if bare && Dot::leads(part.as_bytes()) {
                return Err(String::from(Self::DOTTED));
            }
            if bare && Self::open(&part.chars().collect::<Vec<char>>()) {
                return Err(String::from(Self::OPEN));
            }
            let stars = part.chars().filter(|sign| *sign == '*').count();
            if part.chars().count() > Self::LONGEST || stars > Self::STARS {
                return Err(String::from(Self::LONG));
            }
            if !Self::wild(part) {
                reached.iter_mut().for_each(|folder| folder.push(part));
                reached.retain(|folder| fs::symlink_metadata(ground.join(folder)).is_ok());
                continue;
            }
            let shape: Vec<char> = part.chars().collect();
            let mut next = Vec::new();
            for folder in reached {
                if let Some(finding) = Crates::strayed(ground, &folder) {
                    return Err(finding);
                }
                let Ok(entries) = fs::read_dir(ground.join(&folder)) else {
                    continue;
                };
                listed.push(folder.clone());
                for entry in entries.flatten() {
                    read += 1;
                    if read > Self::READ {
                        return Err(String::from(Self::MANY));
                    }
                    let name = entry.file_name();
                    let fitting = name.to_str().is_some_and(|name| {
                        Self::fits(&shape, &name.chars().collect::<Vec<char>>())
                    });
                    if fitting {
                        next.push(folder.join(name));
                    }
                }
            }
            if next.len() > Self::MOST {
                return Err(String::from(Self::MANY));
            }
            reached = next;
        }
        reached.sort();
        Ok(reached)
    }

    fn hidden(real: &Path, grounds: &(PathBuf, PathBuf), bare: bool) -> bool {
        bare && Self::dotted(real, grounds)
    }

    fn linked(path: &Path, root: &Path) -> Option<&'static str> {
        let (lexical, base) = (Snapshot::plain(path).ok()?, Snapshot::plain(root).ok()?);
        let (real, ground) = (fs::canonicalize(path).ok()?, fs::canonicalize(root).ok()?);
        let written = lexical.strip_prefix(&base).ok()?;
        let resolved = real.strip_prefix(&ground).ok()?;
        if written == resolved {
            return None;
        }
        match Crates::strayed(&ground, written) {
            Some(_) => Some(Self::LINKED),
            None if Crates::alike(&ground, written) => None,
            None => Some(Self::RENAMED),
        }
    }

    fn plain(path: &Path) -> bool {
        !path.as_os_str().is_empty()
            && path
                .components()
                .all(|part| matches!(part, std::path::Component::Normal(_)))
    }

    fn owned(
        found: &Json,
        name: String,
        title: &str,
        place: &Path,
        grounds: &(PathBuf, PathBuf),
        called: bool,
        bare: bool,
    ) -> Result<Own, String> {
        let real = fs::canonicalize(place).map_err(|_| String::from(Self::OUTSIDE))?;
        let relative = match (real.strip_prefix(&grounds.0), real.strip_prefix(&grounds.1)) {
            (Ok(relative), _) => relative.to_path_buf(),
            (Err(_), Ok(relative)) if !bare => relative.to_path_buf(),
            (Err(_), Ok(_)) => return Err(String::from(Self::ABSOLUTE)),
            (Err(_), Err(_)) => return Err(String::from(Self::OUTSIDE)),
        };
        let mut targets = Vec::new();
        let mut library = None;
        for target in Self::items(Some(found), "targets") {
            let source = Path::new(&Self::text(target.get("src_path"))).to_path_buf();
            let inner = source
                .strip_prefix(place)
                .or_else(|_| source.strip_prefix(&real))
                .map(Path::to_path_buf)
                .ok()
                .filter(|inner| Self::plain(inner))
                .ok_or_else(|| String::from(Self::SPREAD))?;
            let kinds = Self::items(Some(target), "kind");
            if kinds
                .iter()
                .any(|kind| matches!(kind.as_text(), Some("lib" | "rlib")))
            {
                library = Some(inner.clone());
            }
            targets.push(inner);
        }
        let library = match called {
            true => library.ok_or_else(|| format!("{title} has no library to call"))?,
            false => library.unwrap_or_default(),
        };
        Ok(Own {
            id: Self::text(found.get("id")),
            name,
            manifest: real.join(Crates::MANIFEST),
            relative,
            library,
            targets,
        })
    }

    fn library(target: &Json) -> bool {
        Self::items(Some(target), "kind")
            .iter()
            .any(|kind| Self::LIBRARIES.contains(&kind.as_text().unwrap_or_default()))
    }

    fn named(metadata: &Json, root: &Path, served: &Path) -> Vec<(String, String)> {
        let mut named = Vec::new();
        for package in Self::items(Some(metadata), "packages") {
            let listed = PathBuf::from(Self::text(package.get("manifest_path")));
            let written = listed
                .strip_prefix(root)
                .ok()
                .and_then(|inner| fs::read(served.join(inner)).ok())
                .and_then(|bytes| Manifest::read(&bytes, true))
                .unwrap_or_default();
            let place = |kind: &str, name: &str| {
                written
                    .iter()
                    .position(|path| {
                        path.len() == 3 && path[0] == kind && path[1] == "name" && path[2] == name
                    })
                    .unwrap_or(usize::MAX)
            };
            let mut targets: Vec<(usize, String, String)> = Self::items(Some(package), "targets")
                .iter()
                .filter_map(|target| {
                    let source = PathBuf::from(Self::text(target.get("src_path")));
                    let inner = source.strip_prefix(root).ok()?;
                    let name = Self::text(target.get("name"));
                    let kind = Self::items(Some(target), "kind")
                        .first()
                        .and_then(Json::as_text)
                        .unwrap_or_default();
                    let rank = match Self::library(target) {
                        true => 0,
                        false => place(kind, &name).saturating_add(1),
                    };
                    (Self::plain(inner) && !name.is_empty())
                        .then(|| (rank, inner.display().to_string(), name.replace('-', "_")))
                })
                .collect();
            targets.sort_by_key(|(rank, _, _)| *rank);
            named.extend(targets.into_iter().map(|(_, file, name)| (file, name)));
        }
        named
    }

    fn found(metadata: &Json, root: &Path, manifest: &[u8]) -> String {
        let listed = root.join(Crates::MANIFEST);
        let packages = Self::items(Some(metadata), "packages");
        let top = packages
            .iter()
            .find(|package| Path::new(&Self::text(package.get("manifest_path"))) == listed);
        match Manifest::names(manifest, &[&["package", "autobins"]]).is_empty() {
            true => Self::text(top.and_then(|top| top.get("name"))).replace('-', "_"),
            false => String::new(),
        }
    }

    fn discovered(path: &str, package: &str) -> Option<String> {
        if package.is_empty() {
            return None;
        }
        let parts: Vec<&str> = path.split('/').collect();
        let name = match parts.as_slice() {
            ["src", "main.rs"] => package,
            ["src", "bin", file] => file.strip_suffix(".rs")?,
            ["src", "bin", folder, "main.rs"] => folder,
            _ => return None,
        };
        Some(name.replace('-', "_"))
    }

    fn page(metadata: &Json, root: &Path) -> Result<Own, String> {
        let manifest = root.join(Crates::MANIFEST);
        let top = Self::items(Some(metadata), "packages")
            .iter()
            .find(|package| Path::new(&Self::text(package.get("manifest_path"))) == manifest)
            .ok_or_else(|| String::from("Cargo.toml has no [package]"))?;
        let target = Self::items(Some(top), "targets")
            .iter()
            .find(|target| Self::library(target))
            .ok_or_else(|| String::from(Self::LIBRARYLESS))?;
        let source = PathBuf::from(Self::text(target.get("src_path")));
        let library = source
            .strip_prefix(root)
            .map(Path::to_path_buf)
            .ok()
            .filter(|inner| Self::plain(inner))
            .ok_or_else(|| String::from(Self::UNPLACED))?;
        Ok(Own {
            id: Self::text(top.get("id")),
            name: String::new(),
            relative: PathBuf::new(),
            manifest,
            library: library.clone(),
            targets: vec![library],
        })
    }

    fn beside(workspace: &str, bare: bool) -> String {
        let workspace = match bare {
            true => "a folder above the served folder",
            false => workspace,
        };
        format!(
            "Cargo.toml belongs to the workspace of {workspace}, whose manifest decides the profiles, and a project inside the workspace of a folder above is not supported yet"
        )
    }

    fn chosen(metadata: &Json, top: &str) -> Result<Vec<String>, String> {
        let defaults: Vec<String> = Self::items(Some(metadata), "workspace_default_members")
            .iter()
            .map(|member| Self::text(Some(member)))
            .collect();
        if defaults.is_empty() {
            return Ok(Vec::new());
        }
        if !defaults.iter().any(|member| member == top) {
            return Err(String::from(Self::ASIDE));
        }
        let beside: Vec<String> = defaults
            .into_iter()
            .filter(|member| member != top)
            .collect();
        let packages = Self::items(Some(metadata), "packages");
        let running = beside.iter().any(|member| {
            packages
                .iter()
                .filter(|package| Self::text(package.get("id")) == *member)
                .flat_map(|package| Self::items(Some(package), "targets"))
                .flat_map(|target| Self::items(Some(target), "kind"))
                .any(|kind| kind.as_text() == Some("bin"))
        });
        match running {
            true => Err(String::from(Self::RIVAL)),
            false => Ok(beside),
        }
    }

    fn read(metadata: &Json, root: &Path, served: &Path, bare: bool) -> Result<Graph, Vec<String>> {
        let workspace = Self::text(metadata.get("workspace_root"));
        if Path::new(&workspace) != root {
            return Err(vec![Self::beside(&workspace, bare)]);
        }
        let manifest = root.join(Crates::MANIFEST);
        let packages = Self::items(Some(metadata), "packages");
        let package = |id: &str| {
            packages
                .iter()
                .find(|package| Self::text(package.get("id")) == id)
        };
        let Some(top) = packages
            .iter()
            .find(|package| Path::new(&Self::text(package.get("manifest_path"))) == manifest)
        else {
            return Err(vec![String::from(Self::VIRTUAL)]);
        };
        let top_id = Self::text(top.get("id"));
        let beside = Self::chosen(metadata, &top_id).map_err(|finding| vec![finding])?;
        let nodes = Self::items(metadata.get("resolve"), "nodes");
        let node = |id: &str| nodes.iter().find(|node| Self::text(node.get("id")) == id);
        let mut reached = vec![top_id.clone()];
        let mut next = 0;
        while let Some(id) = reached.get(next).cloned() {
            next += 1;
            for dependency in Self::items(node(&id), "deps") {
                let built = Self::kinds(dependency).any(|kind| kind.is_none());
                let found = Self::text(dependency.get("pkg"));
                if built && !reached.contains(&found) {
                    reached.push(found);
                }
            }
        }
        let pathed = |id: &str| {
            id != top_id
                && package(id)
                    .is_some_and(|found| found.get("source").and_then(Json::as_text).is_none())
        };
        let top_node = node(&top_id);
        let direct_normal = |id: &str| {
            Self::items(top_node, "deps").iter().find_map(|dependency| {
                let normal = Self::kinds(dependency).any(|kind| kind.is_none());
                (normal && Self::text(dependency.get("pkg")) == id)
                    .then(|| Self::text(dependency.get("name")))
            })
        };
        let real = |path: &Path| fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let grounds = (real(root), real(served));
        let (mut findings, mut shipped, mut named) = (Vec::new(), Vec::new(), Vec::new());
        let (mut owned, mut spare) = (Vec::new(), Vec::new());
        let mut say = |finding: String| {
            if !findings.contains(&finding) {
                findings.push(finding);
            }
        };
        let unbuilt: Vec<String> = packages
            .iter()
            .map(|package| Self::text(package.get("id")))
            .filter(|id| pathed(id) && !reached.contains(id))
            .collect();
        for id in reached.iter().chain(&unbuilt) {
            let Some(found) = package(id) else {
                say(format!(
                    "{id} is in the resolution, but cargo did not describe it"
                ));
                continue;
            };
            let name = format!(
                "{} {}",
                Self::text(found.get("name")),
                Self::text(found.get("version"))
            );
            let place = Path::new(&Self::text(found.get("manifest_path")))
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_default();
            let canonical = fs::canonicalize(&place);
            let inside = canonical
                .as_ref()
                .is_ok_and(|real| real.starts_with(&grounds.0) || real.starts_with(&grounds.1));
            let kinds: Vec<&str> = Self::items(Some(found), "targets")
                .iter()
                .flat_map(|target| Self::items(Some(target), "kind"))
                .filter_map(Json::as_text)
                .collect();
            let source = found.get("source").and_then(Json::as_text);
            let local = pathed(id);
            if local && !inside {
                say(String::from(Self::OUTSIDE));
                continue;
            }
            if local
                && canonical
                    .as_ref()
                    .is_ok_and(|real| Self::hidden(real, &grounds, bare))
            {
                say(String::from(Self::DOTTED));
                continue;
            }
            let declared = || {
                reached
                    .iter()
                    .filter(|other| **other == top_id || pathed(other))
                    .filter_map(|other| package(other))
                    .flat_map(|other| Self::items(Some(other), "dependencies"))
                    .filter_map(|dependency| dependency.get("path").and_then(Json::as_text))
                    .filter(|path| real(Path::new(path)) == real(&place))
                    .find_map(|path| Self::linked(Path::new(path), root))
            };
            if local && let Some(finding) = Self::linked(&place, root).or_else(declared) {
                say(String::from(finding));
                continue;
            }
            let title = match local && bare {
                true => String::from(Self::ANONYMOUS),
                false => name.clone(),
            };
            if unbuilt.contains(id) {
                match Self::owned(found, String::new(), &title, &place, &grounds, false, bare) {
                    Ok(own) => spare.push(own),
                    Err(finding) => say(finding),
                }
                continue;
            }
            if kinds.contains(&"custom-build") {
                say(format!(
                    "{title} has a build script, which cargo would run natively"
                ));
            }
            if kinds.contains(&"proc-macro") {
                say(format!(
                    "{title} is a procedural macro, which the compiler would run natively"
                ));
            }
            if *id == top_id {
                continue;
            }
            match source {
                None if !reached
                    .iter()
                    .filter(|other| **other == top_id || pathed(other))
                    .filter_map(|other| package(other))
                    .flat_map(|other| Self::items(Some(other), "dependencies"))
                    .any(|declared| {
                        Self::text(declared.get("name")) == Self::text(found.get("name"))
                            && declared
                                .get("path")
                                .and_then(Json::as_text)
                                .is_some_and(|path| real(Path::new(path)) == real(&place))
                    }) =>
                {
                    say(match bare {
                        true => String::from(Self::PATCHED),
                        false => format!(
                            "{name} is taken from a folder by [patch] or [replace], and only dependencies from crates.io and local libraries named with `path` are prepared"
                        ),
                    });
                }
                None => {
                    let used_by_local = reached
                        .iter()
                        .filter(|other| pathed(other) && *other != id)
                        .any(|other| {
                            Self::items(node(other), "deps").iter().any(|dependency| {
                                Self::text(dependency.get("pkg")) == *id
                                    && Self::kinds(dependency).any(|kind| kind.is_none())
                            })
                        });
                    let extern_name = direct_normal(id);
                    if extern_name.is_none() && !used_by_local {
                        say(match bare {
                            true => String::from(Self::INDIRECT),
                            false => format!(
                                "{title} is a local library that neither the package of the page nor another local library uses as a normal dependency, which is not supported yet"
                            ),
                        });
                        continue;
                    }
                    match Self::owned(
                        found,
                        extern_name.unwrap_or_default(),
                        &title,
                        &place,
                        &grounds,
                        true,
                        bare,
                    ) {
                        Ok(own) => owned.push(own),
                        Err(finding) => say(finding),
                    }
                }
                Some(source) if !Self::CRATES_IO.contains(&source) => {
                    say(format!(
                        "{name} comes from {source}, and only dependencies from crates.io are prepared"
                    ));
                }
                Some(_) if inside => say(format!(
                    "{name} is taken from a folder of the project instead of crates.io, and only dependencies from crates.io are prepared"
                )),
                Some(_) => {
                    shipped.push(place.display().to_string());
                    named.push(name);
                }
            }
        }
        if !findings.is_empty() {
            return Err(findings);
        }
        let direct: Vec<(String, String)> = Self::items(top_node, "deps")
            .iter()
            .filter(|dependency| Self::kinds(dependency).any(|kind| kind.is_none()))
            .map(|dependency| {
                (
                    Self::text(dependency.get("name")),
                    Self::text(dependency.get("pkg")),
                )
            })
            .collect();
        Ok(Graph {
            direct,
            beside,
            shipped,
            packages: named,
            owned,
            spare,
        })
    }
}

struct Crates {
    root: Option<PathBuf>,
    given: PathBuf,
    session: bool,
    bare: bool,
    library: PathBuf,
    home: PathBuf,
    watched: Vec<PathBuf>,
    above: Vec<PathBuf>,
    limit: Duration,
    owned: Mutex<Vec<PathBuf>>,
    claimed: Mutex<HashMap<PathBuf, fs::File>>,
    shared: Mutex<bool>,
    noticed: Mutex<Noticed>,
    unwrapped: Mutex<bool>,
    rustflags: Mutex<Option<String>>,
    plain: Arc<Built>,
    yard: Mutex<Yard>,
    ready: Condvar,
    journal: Arc<Journal>,
}

impl Crates {
    const MANIFEST: &'static str = "Cargo.toml";
    const DISCOVERED: [&'static str; 2] = ["build.rs", "src/lib.rs"];
    const LOCK: &'static str = "Cargo.lock";
    const SESSION: &'static str = "RUSTERPRET_SESSION";
    const KEPT: [&'static str; 3] = ["PATH", "HOME", "TMPDIR"];
    const EMPTIED: [&'static str; 2] = ["RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER"];
    const WRAPPED: &'static str = "RUSTC_WRAPPER";
    const VEILED: &'static [u8] = b"\0interface";
    const UNWRAPPED: &'static str = "RUSTC_WORKSPACE_WRAPPER";
    const COPIES: &'static str = "manifests";
    const CALLS: &'static str = "calls";
    const SHARED: &'static str = "shared";
    const DROPPED: [&'static str; 3] = [
        "CARGO_BUILD_RUSTC_WRAPPER",
        "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER",
        "CARGO_BUILD_TARGET",
    ];
    const FLAGS: [&'static str; 3] = [
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_BUILD_RUSTFLAGS",
    ];
    const ENCODED: &'static str = "CARGO_ENCODED_RUSTFLAGS";
    const DROPPED_SETTING: &'static str = "a setting of cargo in the environment of the server, which a project behind the interface does not get";
    const READ: [&'static str; 2] = ["RUSTFLAGS", "RUSTC_BOOTSTRAP"];
    const HANDED: [&'static str; 14] = [
        "CARGO_HOME",
        "CARGO_TARGET_DIR",
        "CARGO_MANIFEST_DIR",
        "CARGO_MANIFEST_PATH",
        "CARGO_PKG_*",
        "CARGO_CRATE_NAME",
        "CARGO_BIN_NAME",
        "CARGO_BIN_EXE_*",
        "CARGO_PRIMARY_PACKAGE",
        "CARGO_TARGET_TMPDIR",
        "CARGO_MAKEFLAGS",
        "CARGO_CFG_*",
        "CARGO_FEATURE_*",
        "CARGO_DEP_*",
    ];
    const ENVIRONMENT: &'static str =
        "a configuration of cargo sets `[env]`, which a project behind the interface does not get";
    const RESERVED: &'static str = "RUSTERPRET_";
    const ACCEPTED: [&'static str; 8] = [
        "--cfg",
        "--check-cfg",
        "--allow",
        "--warn",
        "--deny",
        "--forbid",
        "--force-warn",
        "--cap-lints",
    ];
    const ACCEPTED_CODEGEN: [&'static str; 2] = ["overflow-checks", "debug-assertions"];
    const AIMED: &'static str = "CARGO_BUILD_TARGET";
    const STALE: &'static str = "Cargo.lock does not fit Cargo.toml";
    const SPECIAL_KIND: &'static str = "a crate takes in a named pipe, a socket or a device and no file, at which the compiler would wait";
    const SPECIAL_ADVICE: &'static str = "Take in an ordinary file instead.";
    const FEATURED: &'static str =
        "Use a version of the crate that builds without `#![feature]`, or another crate.";
    const SETTING: &'static str = "--cargo-limit";
    const LARGEST: u64 = 16 * 1024 * 1024;
    const SOURCES: &'static str = "src";
    const CHECKSUMS: &'static str = ".cargo-checksum.json";
    const MISSING: u8 = 0;
    const FILE: u8 = 1;
    const SPECIAL: u8 = 2;
    const FOLDER: u8 = 3;
    const HEAVY: u8 = 4;
    const UNREAD_FILE: u8 = 5;
    const LINK: u8 = 6;
    const LIMIT: u64 = 600;
    const UNREADABLE: &'static str = "a Cargo.toml or a configuration of cargo above the served folder or in the cargo home is not a regular file, and cargo would wait at it or read what is no file";
    const TAKEN: [&'static str; 3] = ["patch", "replace", "paths"];
    const OUTWARD_NAMES: [&'static str; 2] =
        ["CARGO_BUILD_BUILD_DIR", "CARGO_RESOLVER_LOCKFILE_PATH"];
    const OUTWARD: [(&'static str, &'static str); 2] =
        [("resolver", "lockfile-path"), ("build", "build-dir")];
    const SHELL: &'static str = "/bin/sh";
    const GUARD: &'static str = "exec 3<&0; \"$@\" </dev/null 3<&- & cargo=$!; (while read -r line; do :; done <&3; kill -KILL 0) >/dev/null 2>&1 & guard=$!; exec 3<&-; wait \"$cargo\"; ended=$?; kill -KILL \"$guard\" 2>/dev/null; exit \"$ended\"";
    const MEMBER: &'static str = "believes it's in a workspace";
    const WORKSPACE: &'static str = "by workspace at `";
    const UNREAD: [&'static str; 2] = ["failed to read `", "for workspace member `"];
    const SERVER: &'static str = "the environment of the server";
    const CONFIGURATION: &'static str = "the configuration of cargo";
    const INCLUDED: usize = 64;
    const OUTER_CONFIGURATION: &'static str = "a configuration of cargo outside the served folder";
    const OUTER_INCLUDED: &'static str =
        "a file that a configuration of cargo outside the served folder includes";
    const INCLUDED_INSIDE: &'static str = "a configuration of cargo in the served folder takes in a file outside it with `include`, which is not supported while the interface for programs is on";
    const INCLUDED_FORM: &'static str = "a file of the configuration of cargo in the served folder is reached through a link, has a second name or is no regular file, which is not supported while the interface for programs is on";
    const UNCHECKED: &'static str = "cargo read a configuration file that Rusterpret did not check before, which can happen when a file changes while the dependencies are prepared; the next request prepares them again";
    const ALLOWED: [&'static str; 1] = ["-Zallow-features="];
    const OPTIONS: [&'static str; 2] = ["-Zallow-features=unstable-options", "-Zunstable-options"];
    const SWITCHED: [&'static str; 14] = [
        "unstable.advanced-env=false",
        "unstable.codegen-backend=false",
        "unstable.profile-rustflags=false",
        "unstable.host-config=false",
        "unstable.target-applies-to-host=false",
        "unstable.bindeps=false",
        "unstable.dual-proc-macros=false",
        "unstable.json-target-spec=false",
        "unstable.panic-immediate-abort=false",
        "unstable.public-dependency=false",
        "unstable.section-timings=false",
        "unstable.hint-min-opt-level=false",
        "unstable.profile-hint-mostly-unused=false",
        "unstable.unstable-options=false",
    ];
    const UNTARGETED: &'static str = "no-target-specifications";
    const STAND_IN: &'static str = "src/lib.rs";
    const MESSAGE: &'static str = "message-of-cargo.txt";
    const UNLINKED: &'static str = "/nonexistent/rusterpret-links-no-native-code";
    const OFFLINE: &'static str = "Rusterpret runs cargo offline and downloads nothing: when a source is missing from the cargo home, run cargo fetch in the folder of the project once.";
    const AGAIN: &'static str = "The dependencies are prepared again when Cargo.toml, Cargo.lock or a configuration file of cargo changes, and when the server starts.";
    const PLAYGROUND: &'static str = "rusterpret: a Cargo.toml is not supported in a session of the playground. A session prepares no dependencies, because cargo would run on the machine of the playground. A project with dependencies runs with rusterpret serve on your own machine.";

    fn new(
        (root, given): (Option<PathBuf>, PathBuf),
        library: PathBuf,
        bare: bool,
        limit: Duration,
        journal: Arc<Journal>,
    ) -> Arc<Crates> {
        let home = Self::home();
        let (mut watched, mut above) = (Vec::new(), Vec::new());
        if let Some(root) = &root {
            for folder in root.ancestors() {
                watched.push(folder.join(".cargo/config.toml"));
                watched.push(folder.join(".cargo/config"));
            }
            above.extend(
                root.ancestors()
                    .skip(1)
                    .map(|folder| folder.join(Self::MANIFEST)),
            );
            above.extend(
                library
                    .parent()
                    .into_iter()
                    .flat_map(Path::ancestors)
                    .map(|folder| folder.join(Self::MANIFEST)),
            );
            above.extend(
                library
                    .parent()
                    .into_iter()
                    .flat_map(Path::ancestors)
                    .flat_map(|folder| {
                        [".cargo/config.toml", ".cargo/config"].map(|name| folder.join(name))
                    })
                    .filter(|path| !watched.contains(path)),
            );
        }
        if !home.as_os_str().is_empty() {
            watched.extend([home.join("config.toml"), home.join("config")]);
        }
        Arc::new(Crates {
            root,
            given,
            session: std::env::var_os(Self::SESSION).is_some_and(|value| !value.is_empty()),
            bare,
            library,
            home,
            watched,
            above,
            limit,
            owned: Mutex::default(),
            claimed: Mutex::default(),
            shared: Mutex::default(),
            noticed: Mutex::default(),
            unwrapped: Mutex::default(),
            rustflags: Mutex::default(),
            plain: Arc::new(Built::plain()),
            yard: Mutex::default(),
            ready: Condvar::new(),
            journal,
        })
    }

    fn home() -> PathBuf {
        let named = |name: &str| {
            std::env::var_os(name)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        };
        named("CARGO_HOME")
            .or_else(|| named("HOME").map(|home| home.join(".cargo")))
            .unwrap_or_default()
    }

    fn special(path: &Path) -> bool {
        fs::metadata(path).is_ok_and(|found| !found.is_file() && !found.is_dir())
    }

    fn heavy(path: &Path) -> bool {
        fs::metadata(path).is_ok_and(|found| found.is_file() && found.len() > Self::LARGEST)
    }

    fn regular(path: &Path) -> io::Result<Vec<u8>> {
        let found = fs::metadata(path)?;
        if !found.is_file() {
            return Err(io::Error::other("not a regular file"));
        }
        if found.len() > Self::LARGEST {
            return Err(io::Error::other("larger than the most that is read"));
        }
        Self::bounded(path)
    }

    fn sorted(path: &Path, hasher: &mut DefaultHasher) -> (u8, Option<Vec<u8>>) {
        let code = |error: io::Error| error.raw_os_error().unwrap_or(0);
        let reached = |found: fs::Metadata| {
            if found.is_dir() {
                (Self::FOLDER, 0, None)
            } else if !found.is_file() {
                (Self::SPECIAL, 0, None)
            } else if found.len() > Self::LARGEST {
                (Self::HEAVY, 0, None)
            } else {
                match Self::bounded(path) {
                    Ok(bytes) => (
                        Self::FILE,
                        i32::from(found.permissions().readonly()),
                        Some(bytes),
                    ),
                    Err(error) => (Self::UNREAD_FILE, code(error), None),
                }
            }
        };
        let (sort, failure, bytes) = match fs::symlink_metadata(path) {
            Err(error) => (Self::MISSING, code(error), None),
            Ok(found) if found.is_symlink() => match fs::metadata(path) {
                Ok(found) => reached(found),
                Err(error) => (Self::LINK, code(error), None),
            },
            Ok(found) => reached(found),
        };
        hasher.write_u8(sort);
        hasher.write_i32(failure);
        if sort == Self::FOLDER {
            fs::metadata(path)
                .and_then(|found| found.modified())
                .ok()
                .hash(hasher);
        }
        if let Some(bytes) = &bytes {
            hasher.write_u64(bytes.len() as u64);
            hasher.write(bytes);
        }
        (sort, bytes)
    }

    fn direct(path: &Path, hasher: &mut DefaultHasher) {
        match fs::read_link(path) {
            Ok(aim) => {
                hasher.write_u8(Self::LINK);
                aim.hash(hasher);
            }
            Err(_) => {
                Self::sorted(path, hasher);
            }
        }
    }

    fn named(folder: &Path, hasher: &mut DefaultHasher) {
        let Ok(entries) = fs::read_dir(folder) else {
            hasher.write_u8(Self::MISSING);
            return;
        };
        let mut names: Vec<std::ffi::OsString> = entries
            .flatten()
            .take(Graph::READ + 1)
            .map(|entry| entry.file_name())
            .collect();
        names.sort();
        names.hash(hasher);
    }

    fn unfollowed(ground: &Path, path: &Path, hasher: &mut DefaultHasher) {
        use std::os::unix::fs::PermissionsExt;
        let mut reached = ground.to_path_buf();
        for part in path.strip_prefix(ground).unwrap_or(path) {
            reached.push(part);
            match fs::symlink_metadata(&reached) {
                Ok(found) if found.is_symlink() => {
                    hasher.write_u8(Self::LINK);
                    fs::read_link(&reached).ok().hash(hasher);
                    return;
                }
                Ok(found) if found.is_dir() => hasher.write_u8(Self::FOLDER),
                Ok(found) => {
                    hasher.write_u8(match found.is_file() {
                        true => Self::FILE,
                        false => Self::SPECIAL,
                    });
                    hasher.write_u64(found.len());
                    hasher.write_u32(found.permissions().mode());
                    found.modified().ok().hash(hasher);
                    return;
                }
                Err(error) => {
                    hasher.write_u8(Self::MISSING);
                    hasher.write_i32(error.raw_os_error().unwrap_or(0));
                    return;
                }
            }
        }
    }

    fn bounded(path: &Path) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        fs::File::open(path)?
            .take(Self::LARGEST + 1)
            .read_to_end(&mut bytes)?;
        match bytes.len() as u64 > Self::LARGEST {
            true => Err(io::Error::other("larger than the most that is read")),
            false => Ok(bytes),
        }
    }

    fn odd(&self, root: &Path) -> Vec<String> {
        let ground = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        let mut read: Vec<PathBuf> = vec![root.join(Self::LOCK)];
        read.extend(root.ancestors().map(|folder| folder.join(Self::MANIFEST)));
        read.extend(ground.ancestors().map(|folder| folder.join(Self::MANIFEST)));
        read.extend(self.watched.iter().cloned());
        let mut findings = Vec::new();
        for path in read {
            let heavy = Self::heavy(&path);
            if !heavy && !Self::special(&path) {
                continue;
            }
            let inside = path.starts_with(root) || path.starts_with(&ground);
            let finding = match (self.bare && !inside, heavy) {
                (true, false) => String::from(Self::UNREADABLE),
                (true, true) => format!(
                    "a Cargo.toml or a configuration of cargo above the served folder or in the cargo home is larger than {} MiB, the most Rusterpret reads of such a file",
                    Self::LARGEST / (1024 * 1024)
                ),
                (false, true) => format!(
                    "{} is larger than {} MiB, the most Rusterpret reads of a file of cargo",
                    path.display(),
                    Self::LARGEST / (1024 * 1024)
                ),
                (false, false) => format!(
                    "{} is not a regular file, and cargo would wait at it or read what is no file",
                    path.display()
                ),
            };
            if !findings.contains(&finding) {
                findings.push(finding);
            }
        }
        findings
    }

    fn lexical(path: &Path) -> PathBuf {
        use std::path::Component;
        let mut plain = PathBuf::new();
        for part in path.components() {
            match part {
                Component::CurDir => {}
                Component::ParentDir => match plain.components().next_back() {
                    Some(Component::Normal(_)) => {
                        plain.pop();
                    }
                    Some(Component::RootDir | Component::Prefix(_)) => {}
                    _ => plain.push(Component::ParentDir),
                },
                other => plain.push(other),
            }
        }
        plain
    }

    fn lone(target: &Path) -> bool {
        use std::os::unix::fs::MetadataExt;
        let plain = Self::lexical(target);
        let Ok(kind) = fs::symlink_metadata(&plain) else {
            return plain
                .parent()
                .and_then(|folder| fs::canonicalize(folder).ok())
                .is_some_and(|folder| Some(folder.as_path()) == plain.parent());
        };
        kind.is_file()
            && kind.nlink() == 1
            && fs::canonicalize(&plain).is_ok_and(|real| real == plain)
    }

    fn reached(&self, root: &Path, seeds: &[(PathBuf, Vec<u8>)]) -> Included {
        let ground = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        let within = |path: &Path| {
            let path = Self::lexical(path);
            path.strip_prefix(root)
                .or_else(|_| path.strip_prefix(&ground))
                .ok()
                .map(Path::to_path_buf)
        };
        let mut reach = Included::default();
        let say = |findings: &mut Vec<String>, finding: String| {
            if !findings.contains(&finding) {
                findings.push(finding);
            }
        };
        for (seed, bytes) in seeds {
            let mut seen: Vec<PathBuf> = vec![seed.clone()];
            let mut open = vec![(seed.clone(), bytes.clone(), within(seed).is_some())];
            while let Some((path, bytes, own)) = open.pop() {
                let shown = match self.bare && within(&path).is_none() {
                    true => String::from(Self::OUTER_CONFIGURATION),
                    false => path.display().to_string(),
                };
                let Some(paths) = Manifest::read(&bytes, true) else {
                    say(
                        &mut reach.unread,
                        format!(
                            "{shown} is written in a form in which this version cannot tell whether it has `include`, which is not supported yet"
                        ),
                    );
                    continue;
                };
                let base = path.parent().unwrap_or(Path::new(""));
                let mut named: Vec<&String> = paths
                    .iter()
                    .filter(|key| key.first().is_some_and(|first| first == "include"))
                    .filter_map(|key| match key.len() {
                        2 => key.get(1),
                        3 if key[1] == Manifest::ITEM || key[1] == "path" => key.get(2),
                        _ => None,
                    })
                    .filter(|name| name.ends_with(".toml"))
                    .collect();
                named.dedup();
                for name in named {
                    let target = Self::lexical(&base.join(name));
                    let real = fs::canonicalize(&target).ok().or_else(|| {
                        let folder = fs::canonicalize(target.parent()?).ok()?;
                        Some(folder.join(target.file_name()?))
                    });
                    let inward = within(&target).is_some()
                        || real.as_deref().is_some_and(|real| within(real).is_some());
                    if self.bare && own && !inward {
                        say(&mut reach.findings, String::from(Self::INCLUDED_INSIDE));
                        continue;
                    }
                    if self.bare && inward && !Self::lone(&target) {
                        say(&mut reach.findings, String::from(Self::INCLUDED_FORM));
                        continue;
                    }
                    if seen.contains(&target) {
                        say(
                            &mut reach.cycle,
                            format!(
                                "{shown} includes a file that this configuration of cargo already includes, and cargo ends with `config include cycle detected`"
                            ),
                        );
                        continue;
                    }
                    if reach.files.len() >= Self::INCLUDED {
                        say(
                            &mut reach.findings,
                            format!(
                                "the configurations of cargo include more than {} files, the most Rusterpret follows",
                                Self::INCLUDED
                            ),
                        );
                        break;
                    }
                    seen.push(target.clone());
                    reach.files.push(target.clone());
                    let place = match self.bare && within(&target).is_none() {
                        true => String::from(Self::OUTER_INCLUDED),
                        false => target.display().to_string(),
                    };
                    match Self::regular(&target) {
                        Ok(bytes) => {
                            let inner = own || within(&target).is_some();
                            open.push((target, bytes, inner));
                        }
                        Err(_) if Self::heavy(&target) => say(
                            &mut reach.findings,
                            format!(
                                "{place} is larger than {} MiB, the most Rusterpret reads of a file of cargo",
                                Self::LARGEST / (1024 * 1024)
                            ),
                        ),
                        Err(_) if Self::special(&target) => say(
                            &mut reach.findings,
                            format!(
                                "{place} is not a regular file, and cargo would wait at it or read what is no file"
                            ),
                        ),
                        Err(_) => {}
                    }
                }
            }
        }
        reach
    }

    fn linked_configurations(&self, root: &Path) -> Vec<String> {
        use std::os::unix::fs::MetadataExt;
        let mut findings = Vec::new();
        for path in self.watched.iter().filter(|path| path.starts_with(root)) {
            let folder = path.parent().map(fs::symlink_metadata);
            let folded = folder.is_some_and(|found| found.is_ok_and(|found| found.is_symlink()));
            let file = fs::symlink_metadata(path);
            let linked = file
                .as_ref()
                .is_ok_and(|found| found.is_symlink() || (found.is_file() && found.nlink() > 1));
            if folded || linked {
                let finding = format!(
                    "{} is reached through a link or has a second name, which is not supported while the interface for programs is on: a program behind the interface could write it through the other name",
                    path.display()
                );
                if !findings.contains(&finding) {
                    findings.push(finding);
                }
            }
        }
        findings
    }

    fn quoted_text(text: &str) -> String {
        let mut quoted = String::from('"');
        for letter in text.chars() {
            match letter {
                '"' | '\\' => {
                    quoted.push('\\');
                    quoted.push(letter);
                }
                letter if (letter as u32) < 0x20 || letter as u32 == 0x7f => {
                    let _ = write!(quoted, "\\u{:04x}", letter as u32);
                }
                letter => quoted.push(letter),
            }
        }
        quoted.push('"');
        quoted
    }

    fn mentioned(bytes: &[u8]) -> bool {
        [&b"include"[..], b"\\u", b"\\U"]
            .iter()
            .any(|word| bytes.windows(word.len()).any(|window| window == *word))
    }

    fn sourced(&self, settings: &Json, root: &Path, included: &[PathBuf]) -> Vec<String> {
        let ground = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        let sources = settings.get("source").and_then(Json::members);
        let mut findings = Vec::new();
        for (_, table) in sources.unwrap_or_default() {
            let Some(named) = table.get("directory").and_then(Json::as_text) else {
                continue;
            };
            let named = Path::new(named);
            let mut folders: Vec<PathBuf> = match named.is_absolute() {
                true => vec![named.to_path_buf()],
                false => self
                    .watched
                    .iter()
                    .chain(included)
                    .filter_map(|file| file.parent().and_then(Path::parent))
                    .map(|base| base.join(named))
                    .collect(),
            };
            folders.sort();
            folders.dedup();
            for folder in folders {
                let mut read: Vec<PathBuf> = vec![folder.clone()];
                for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
                    read.push(entry.path().join(Self::MANIFEST));
                    read.push(entry.path().join(Self::CHECKSUMS));
                }
                for path in read {
                    let heavy = Self::heavy(&path);
                    if !heavy && !Self::special(&path) {
                        continue;
                    }
                    let inside = path.starts_with(root) || path.starts_with(&ground);
                    let place = match self.bare && !inside {
                        true => String::from("a file of a directory source of cargo"),
                        false => path.display().to_string(),
                    };
                    let finding = match heavy {
                        true => format!(
                            "{place} is larger than {} MiB, the most Rusterpret reads of a file of cargo",
                            Self::LARGEST / (1024 * 1024)
                        ),
                        false => format!(
                            "{place} is not a regular file, and cargo would wait at it or read what is no file"
                        ),
                    };
                    if !findings.contains(&finding) {
                        findings.push(finding);
                    }
                }
            }
        }
        findings
    }

    fn inputs(&self) -> Option<Inputs> {
        let root = self.root.as_ref()?;
        let mut hasher = DefaultHasher::new();
        let manifest = match Self::sorted(&root.join(Self::MANIFEST), &mut hasher) {
            (_, Some(manifest)) => manifest,
            (Self::SPECIAL | Self::HEAVY, None) => Vec::new(),
            (_, None) => return None,
        };
        let (sort, lock) = Self::sorted(&root.join(Self::LOCK), &mut hasher);
        let owned = self
            .owned
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let mut seeds = Vec::new();
        for path in &self.watched {
            path.hash(&mut hasher);
            if let (_, Some(bytes)) = Self::sorted(path, &mut hasher) {
                seeds.push((path.clone(), bytes));
            }
        }
        if self.bare {
            use std::os::unix::fs::MetadataExt;
            for path in self.watched.iter().filter(|path| path.starts_with(root)) {
                let named = |path: &Path| {
                    fs::symlink_metadata(path)
                        .ok()
                        .map(|found| (found.is_symlink(), found.nlink()))
                };
                named(path).hash(&mut hasher);
                path.parent()
                    .and_then(named)
                    .map(|found| found.0)
                    .hash(&mut hasher);
            }
        }
        if seeds.iter().any(|(_, bytes)| Self::mentioned(bytes)) {
            for path in self.reached(root, &seeds).files {
                path.hash(&mut hasher);
                Self::sorted(&path, &mut hasher);
            }
        }
        for path in &owned {
            path.hash(&mut hasher);
            Self::direct(path, &mut hasher);
        }
        let noticed = self
            .noticed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let Noticed {
            held: noticed,
            shunned,
            listed,
        } = noticed;
        for path in noticed.iter().filter(|path| path.ends_with(Self::MANIFEST)) {
            path.hash(&mut hasher);
            Self::direct(path, &mut hasher);
        }
        if !shunned.is_empty() {
            let ground = fs::canonicalize(root).unwrap_or_else(|_| root.clone());
            for path in &shunned {
                path.hash(&mut hasher);
                Self::unfollowed(&ground, path, &mut hasher);
            }
        }
        for path in &listed {
            path.hash(&mut hasher);
            Self::named(path, &mut hasher);
        }
        let stated = noticed
            .iter()
            .filter(|path| !path.ends_with(Self::MANIFEST));
        for path in stated.chain(&self.above) {
            path.hash(&mut hasher);
            match fs::metadata(path) {
                Ok(found) => {
                    hasher.write_u8(1 + u8::from(!found.is_file()));
                    hasher.write_u64(found.len());
                    found.modified().ok().hash(&mut hasher);
                }
                Err(_) => hasher.write_u8(0),
            }
        }
        let folders = std::iter::once(root.as_path())
            .chain(owned.iter().filter_map(|manifest| manifest.parent()));
        for folder in folders {
            for discovered in Self::DISCOVERED {
                let path = folder.join(discovered);
                path.hash(&mut hasher);
                hasher.write_u8(u8::from(path.is_file()));
            }
        }
        Some(Inputs {
            manifest,
            lock,
            sort,
            mark: hasher.finish().max(1),
        })
    }

    fn mark(&self) -> Option<u64> {
        self.inputs().map(|inputs| inputs.mark)
    }

    fn forget(&self) {
        let mut yard = self.yard.lock().unwrap_or_else(PoisonError::into_inner);
        yard.built = None;
    }

    fn current(self: &Arc<Self>, deadline: Instant) -> Result<Arc<Built>, ()> {
        let mut yard = self.yard.lock().unwrap_or_else(PoisonError::into_inner);
        let mut waited = false;
        loop {
            let Some(mark) = self.mark() else {
                return Ok(Arc::clone(&self.plain));
            };
            if self.session {
                let report = String::from(Self::PLAYGROUND);
                return Ok(Arc::new(Built::failed(mark, Trouble::Unsupported, report)));
            }
            if yard.lapsed && !waited {
                yard.lapsed = false;
                yard.built = None;
            }
            if let Some(built) = yard.built.as_ref().filter(|built| built.mark == mark) {
                return Ok(Arc::clone(built));
            }
            if yard.running.as_ref().map(|running| running.mark) != Some(mark) {
                if let Some(older) = yard.running.take() {
                    Self::stop(older.process);
                }
                yard.issued += 1;
                let serial = yard.issued;
                let crates = Arc::clone(self);
                if let Err(error) = thread::Builder::new().spawn(move || crates.run(serial)) {
                    let report =
                        format!("rusterpret: the dependencies cannot be prepared: {error}");
                    return Ok(Arc::new(Built::failed(mark, Trouble::Compiler, report)));
                }
                yard.running = Some(Running {
                    serial,
                    mark,
                    process: None,
                });
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(());
            }
            yard = self
                .ready
                .wait_timeout(yard, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
            waited = true;
        }
    }

    fn stop(process: Option<ChildStdin>) {
        drop(process);
    }

    fn settle(self: &Arc<Self>, patience: Duration) {
        if self.mark().is_some()
            && !self.session
            && self.current(Instant::now() + patience).is_err()
        {
            self.journal.note(format!(
                "rusterpret: the dependencies are still being prepared after {} s, and the requests wait for them",
                patience.as_secs()
            ));
        }
    }

    fn described(&self) -> Json {
        let Some(mark) = self.mark() else {
            return Json::object([
                ("state", Json::text("none")),
                ("packages", Json::List(Vec::new())),
                ("libraries", Json::List(Vec::new())),
                ("page", Json::List(Vec::new())),
            ]);
        };
        if self.session {
            return Built::failed(mark, Trouble::Unsupported, String::from(Self::PLAYGROUND))
                .described();
        }
        let yard = self.yard.lock().unwrap_or_else(PoisonError::into_inner);
        match yard.built.as_ref().filter(|built| built.mark == mark) {
            Some(built) => built.described(),
            None => Json::object([
                ("state", Json::text("preparing")),
                ("packages", Json::List(Vec::new())),
                ("libraries", Json::List(Vec::new())),
                ("page", Json::List(Vec::new())),
            ]),
        }
    }

    fn owns(&self, serial: u64, change: impl FnOnce(&mut Running)) -> bool {
        let mut yard = self.yard.lock().unwrap_or_else(PoisonError::into_inner);
        match yard.running.as_mut() {
            Some(running) if running.serial == serial => {
                change(running);
                true
            }
            _ => false,
        }
    }

    fn checked(
        &self,
        root: &Path,
        place: &Path,
        copied: &str,
        shown: &str,
        (page, beside): (&str, &[String]),
        serial: u64,
    ) -> Result<Observed, (Trouble, String)> {
        let target = Library::target();
        let folder = place.display().to_string();
        let mut asked = vec![
            "check",
            "--frozen",
            "--message-format=json",
            "--lib",
            "--target",
            &target,
            "--target-dir",
            &folder,
            "--manifest-path",
            copied,
            "-p",
            page,
        ];
        for id in beside {
            asked.extend(["-p", id.as_str()]);
        }
        let records = self.calls(place, serial).join(Shim::RECORDS);
        let _ = fs::remove_dir_all(&records);
        Gate::pass("checking", shown);
        let output = self
            .cargo(root, place, &Self::ALLOWED, &asked, serial)
            .map_err(|error| {
                let report = format!("rusterpret: cargo cannot be started: {error}");
                (Trouble::Compiler, report)
            })?;
        let (mut artifacts, mut messages) = (Vec::new(), String::new());
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            let Some(message) = Json::parse(line) else {
                continue;
            };
            match message.get("reason").and_then(Json::as_text) {
                Some("compiler-artifact") => {
                    let file = Graph::items(Some(&message), "filenames")
                        .iter()
                        .filter_map(Json::as_text)
                        .find(|file| file.ends_with(".rmeta"));
                    if let Some(file) = file {
                        artifacts.push((Graph::text(message.get("package_id")), file.to_owned()));
                    }
                }
                Some("compiler-message") => {
                    let rendered = message
                        .get("message")
                        .and_then(|inner| inner.get("rendered"))
                        .and_then(Json::as_text);
                    messages.push_str(rendered.unwrap_or_default());
                }
                _ => {}
            }
        }
        if let Some(refusal) = self.refused(place, serial) {
            return Err(refusal);
        }
        if !output.status.success() {
            let report = self.failure("check", shown, place, &messages, &output);
            let said = format!("{messages}{}", String::from_utf8_lossy(&output.stderr));
            let trouble = match said.contains(Snapshot::SPECIAL) {
                true => Trouble::Unsupported,
                false => Trouble::Diagnostic,
            };
            return Err((trouble, report));
        }
        let records = fs::read_dir(&records)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| fs::read(entry.path()).ok())
            .filter_map(|bytes| Packet(bytes).open().ok())
            .collect();
        Ok(Observed { artifacts, records })
    }

    fn moved(&self, bytes: &[u8], spellings: &[&Path], inner: &Path) -> Vec<u8> {
        if self.bare {
            return bytes.to_vec();
        }
        let mut moved = bytes.to_vec();
        let to = inner.as_os_str().as_encoded_bytes();
        for spelling in spellings {
            let from = spelling.as_os_str().as_encoded_bytes();
            if from.is_empty() || from == to {
                continue;
            }
            for quote in *b"\"'" {
                let mut written = Vec::with_capacity(moved.len());
                let mut at = 0;
                while at < moved.len() {
                    let rest = &moved[at..];
                    let fits = rest.first() == Some(&quote)
                        && rest[1..].starts_with(from)
                        && rest
                            .get(1 + from.len())
                            .is_some_and(|next| *next == b'/' || *next == quote);
                    if fits {
                        written.push(quote);
                        written.extend_from_slice(to);
                        at += 1 + from.len();
                    } else {
                        written.push(moved[at]);
                        at += 1;
                    }
                }
                moved = written;
            }
        }
        moved
    }

    fn copy(&self, place: &Path, serial: u64) -> PathBuf {
        place
            .join(Self::COPIES)
            .join(format!("{}-{serial}", std::process::id()))
    }

    fn reserved(&self, folder: &Path) -> io::Result<()> {
        use std::os::unix::fs::OpenOptionsExt;
        let mut claimed = self.claimed.lock().unwrap_or_else(PoisonError::into_inner);
        if claimed.contains_key(folder) {
            return Ok(());
        }
        fs::create_dir_all(folder)?;
        let own = std::process::id().to_string();
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let named = entry.file_name();
            let Some((number, pending)) = named.to_str().and_then(|name| {
                name.strip_suffix(".lock")
                    .map(|number| (number, false))
                    .or_else(|| {
                        name.strip_suffix(".lock-pending")
                            .map(|number| (number, true))
                    })
            }) else {
                continue;
            };
            if number == own || !number.bytes().all(|digit| digit.is_ascii_digit()) {
                continue;
            }
            let opened = fs::OpenOptions::new()
                .read(true)
                .custom_flags(Platform::HOST.nofollow | Platform::HOST.nonblock)
                .open(entry.path());
            let Ok(file) = opened else {
                continue;
            };
            if !file.metadata().is_ok_and(|found| found.is_file()) || file.try_lock().is_err() {
                continue;
            }
            if pending {
                let _ = fs::remove_file(entry.path());
                continue;
            }
            let runs = format!("{number}-");
            for run in fs::read_dir(folder).into_iter().flatten().flatten() {
                let ended = run.file_name().to_str().is_some_and(|name| {
                    name.strip_prefix(&runs)
                        .is_some_and(|serial| serial.bytes().all(|digit| digit.is_ascii_digit()))
                });
                if ended && run.file_type().is_ok_and(|kind| kind.is_dir()) {
                    let _ = fs::remove_dir_all(run.path());
                }
            }
            let _ = fs::remove_file(entry.path());
        }
        let pending = folder.join(format!("{own}.lock-pending"));
        let _ = fs::remove_file(&pending);
        let file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .custom_flags(Platform::HOST.nofollow | Platform::HOST.nonblock)
            .open(&pending)?;
        file.try_lock().map_err(io::Error::other)?;
        fs::rename(&pending, folder.join(format!("{own}.lock")))?;
        claimed.insert(folder.to_path_buf(), file);
        Ok(())
    }

    fn calls(&self, place: &Path, serial: u64) -> PathBuf {
        place
            .join(Self::CALLS)
            .join(format!("{}-{serial}", std::process::id()))
    }

    fn refused(&self, place: &Path, serial: u64) -> Option<(Trouble, String)> {
        let text = fs::read_to_string(self.calls(place, serial).join(Shim::REFUSED)).ok()?;
        let mut findings: Vec<String> = Vec::new();
        for line in text.lines() {
            let finding = format!("cargo would start the compiler with {line}");
            if !findings.contains(&finding) {
                findings.push(finding);
            }
        }
        (!findings.is_empty()).then(|| (Trouble::Unsupported, Self::refusal(&findings)))
    }

    fn place(&self, root: &Path) -> PathBuf {
        self.library
            .parent()
            .unwrap_or(&self.library)
            .join("crates")
            .join(format!(
                "{:016x}",
                Sources::mark(
                    &[
                        root.as_os_str().as_encoded_bytes(),
                        if self.bare { Self::VEILED } else { &[] }
                    ]
                    .concat()
                )
            ))
    }

    fn placed(&self, place: &Path, path: &Path) -> String {
        let within = |folder: &Path, name: &str, skipped: usize| {
            Self::spelled(folder).into_iter().find_map(|spelling| {
                let folder = PathBuf::from(
                    <OsString as std::os::unix::ffi::OsStringExt>::from_vec(spelling),
                );
                let inner = path.strip_prefix(&folder).ok()?;
                let rest: PathBuf = inner.components().skip(skipped).collect();
                (inner.components().count() >= skipped).then(|| match rest.as_os_str().is_empty() {
                    true => String::from(name),
                    false => format!("{name}/{}", rest.display()),
                })
            })
        };
        let written = Library::home().unwrap_or_default();
        let kept = self.library.ancestors().nth(2).unwrap_or(&self.library);
        within(&place.join(Self::COPIES), "<copy>", 1)
            .or_else(|| within(&written, "<cache>", 0))
            .or_else(|| within(kept, "<cache>", 0))
            .unwrap_or_else(|| path.display().to_string())
    }

    fn argued(&self, place: &Path, argument: &str) -> String {
        let (head, value) = match argument.split_once('=') {
            Some((head, value)) if value.starts_with('/') => (head, value),
            _ => ("", argument),
        };
        match (value.starts_with('/'), head.is_empty()) {
            (false, _) => argument.to_owned(),
            (true, true) => self.placed(place, Path::new(value)),
            (true, false) => format!("{head}={}", self.placed(place, Path::new(value))),
        }
    }

    fn spelled(path: &Path) -> Vec<Vec<u8>> {
        let mut found = vec![path.as_os_str().as_encoded_bytes().to_vec()];
        if let Ok(real) = fs::canonicalize(path) {
            found.push(real.as_os_str().as_encoded_bytes().to_vec());
        }
        found.retain(|spelling| spelling.len() > 1);
        found
    }

    fn run(&self, serial: u64) {
        let started = Instant::now();
        let label = self
            .root
            .as_ref()
            .map(|root| root.display().to_string())
            .unwrap_or_default();
        self.journal.note(format!(
            "rusterpret: preparing the dependencies of {label} with cargo ..."
        ));
        Gate::pass("dependencies", &label);
        let inputs = self.inputs();
        let read = inputs.as_ref().map_or(0, |inputs| inputs.mark);
        let built = match inputs {
            Some(inputs) if self.owns(serial, |running| running.mark = read) => {
                panic::catch_unwind(AssertUnwindSafe(|| self.build(&inputs, serial)))
                    .unwrap_or_else(|_| {
                        let report = String::from(
                            "rusterpret: internal error while the dependencies were prepared.",
                        );
                        Built::failed(read, Trouble::Compiler, report)
                    })
            }
            _ => Built::plain(),
        };
        let mut yard = self.yard.lock().unwrap_or_else(PoisonError::into_inner);
        let own = yard
            .running
            .as_ref()
            .is_some_and(|running| running.serial == serial);
        let expired = own && yard.expired == serial;
        let detail = match &built.trouble {
            _ if !own => String::from("discarded, because a newer state was asked for"),
            _ if expired => format!(
                "ended, because a call of cargo ran longer than the limit of {} s that {} sets; the next request prepares them again",
                self.limit.as_secs(),
                Self::SETTING
            ),
            None if built.packages.is_empty() => String::from("ready, no dependencies"),
            None => format!("ready: {}", built.packages.join(", ")),
            Some((trouble, _)) => String::from(trouble.name()),
        };
        if own {
            let built = match expired {
                true => Built::failed(
                    built.mark,
                    Trouble::Compiler,
                    format!(
                        "rusterpret: a call of cargo ran longer than the limit of {} s and was ended. The next request prepares the dependencies again. The limit is set with {} <seconds>.\n",
                        self.limit.as_secs(),
                        Self::SETTING
                    ),
                ),
                false => built,
            };
            yard.lapsed = expired;
            yard.built = Some(Arc::new(built));
            yard.running = None;
        }
        drop(yard);
        self.journal.note(format!(
            "prepared the dependencies of {label} in {} ms ({detail})",
            started.elapsed().as_millis()
        ));
        self.ready.notify_all();
    }

    fn unwrap(&self, free: bool) {
        *self
            .unwrapped
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = free;
    }

    fn refusal(findings: &[String]) -> String {
        let listed: Vec<String> = findings
            .iter()
            .map(|finding| format!("  {finding}"))
            .collect();
        format!(
            "rusterpret: the project asks for what this version does not prepare:\n\n{}\n\nRusterpret prepares dependencies from crates.io with cargo check, which runs no code of theirs, and refuses before that what would run natively.\n",
            listed.join("\n")
        )
    }

    fn cargo(
        &self,
        root: &Path,
        place: &Path,
        flags: &[&str],
        arguments: &[&str],
        serial: u64,
    ) -> io::Result<std::process::Output> {
        let toolchain = Path::new(Library::TOOLCHAIN);
        let mut command = Command::new(Self::SHELL);
        command
            .args(["-c", Self::GUARD, "rusterpret-cargo"])
            .arg(toolchain.join("bin/cargo"));
        if self.bare {
            command.env_clear();
            for kept in Self::KEPT {
                if let Some(value) = std::env::var_os(kept) {
                    command.env(kept, value);
                }
            }
        }
        for dropped in Self::DROPPED {
            command.env_remove(dropped);
        }
        if !self.home.as_os_str().is_empty() {
            command.env("CARGO_HOME", &self.home);
        }
        let (calls, exe) = (self.calls(place, serial), std::env::current_exe()?);
        self.reserved(&place.join(Self::CALLS))?;
        fs::create_dir_all(&calls)?;
        fs::write(calls.join(Shim::EMPTY), "")?;
        command
            .env(Self::WRAPPED, &exe)
            .env_remove(Self::UNWRAPPED)
            .env(Shim::SETTING, &calls)
            .env(Shim::COPY, self.copy(&fs::canonicalize(place)?, serial))
            .env(Shim::LIBRARY, &self.library)
            .env(Shim::BARE, "")
            .env(Shim::HOMES, "")
            .env(Shim::OWNED, "")
            .env(Shim::STOOD, "");
        for hook in Gate::HOOKS {
            command.env(hook, std::env::var_os(hook).unwrap_or_default());
        }
        if !*self
            .unwrapped
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
        {
            command.env(Self::UNWRAPPED, "");
        }
        if self.bare {
            let homes = [Some(self.home.clone()), fs::canonicalize(&self.home).ok()]
                .into_iter()
                .flatten()
                .filter(|spelling| spelling.is_absolute());
            command.env(Shim::BARE, "1").env(
                Shim::HOMES,
                std::env::join_paths(homes).map_err(io::Error::other)?,
            );
        } else {
            let owned = self.owned.lock().unwrap_or_else(PoisonError::into_inner);
            let folders = owned.iter().filter_map(|manifest| manifest.parent());
            command.env(
                Shim::OWNED,
                std::env::join_paths(folders).map_err(io::Error::other)?,
            );
        }
        let untargeted = place.join(Self::UNTARGETED);
        fs::create_dir_all(&untargeted)?;
        let manifest = arguments
            .iter()
            .position(|argument| *argument == "--manifest-path")
            .and_then(|at| arguments.get(at + 1))
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join(Self::MANIFEST));
        let lockfile = manifest
            .parent()
            .unwrap_or(root)
            .join(Self::LOCK)
            .display()
            .to_string();
        let shared = *self.shared.lock().unwrap_or_else(PoisonError::into_inner);
        let placed = match shared {
            true => place.join(Self::SHARED).display().to_string(),
            false => place.display().to_string(),
        };
        let snapshot = calls.join(Frozen::FILE).display().to_string();
        let apart = calls.join(Frozen::APART);
        let alive = arguments.contains(&Frozen::ORIGINS) || !apart.is_dir();
        let (folder, frozen): (&Path, &[&str]) = match alive {
            true => (root, &[]),
            false => (apart.as_path(), &["--config", snapshot.as_str()]),
        };
        let pinned = match arguments.first() == Some(&"config") {
            true => Vec::new(),
            false => vec![
                format!("build.build-dir={}", Self::quoted_text(&placed)),
                format!("resolver.lockfile-path={}", Self::quoted_text(&lockfile)),
            ],
        };
        let linker = format!(
            "CARGO_TARGET_{}_LINKER",
            Library::HOST.to_uppercase().replace(['-', '.'], "_")
        );
        let stood = match (alive, self.root.as_deref() == Some(root)) {
            (true, _) => OsString::new(),
            (false, true) => self.given.clone().into_os_string(),
            (false, false) => fs::canonicalize(root)
                .unwrap_or_else(|_| root.to_path_buf())
                .into_os_string(),
        };
        command
            .current_dir(folder)
            .env(Shim::STOOD, stood)
            .env(Shim::SHARED, if shared { "1" } else { "" })
            .args(flags)
            .args(frozen)
            .args(
                Self::SWITCHED
                    .iter()
                    .copied()
                    .chain(pinned.iter().map(String::as_str))
                    .flat_map(|setting| ["--config", setting]),
            )
            .args(arguments)
            .env(linker, Self::UNLINKED)
            .envs(
                self.rustflags
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .clone()
                    .map(|flags| ("CARGO_ENCODED_RUSTFLAGS", flags)),
            )
            .env("RUSTC", toolchain.join("bin/rustc"))
            .env("RUST_TARGET_PATH", &untargeted)
            .env("CARGO_TARGET_DIR", place)
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        Shim::based(&calls, &command, self.bare)?;
        let mut child = command.spawn()?;
        if let Some(pipe) = child.stdin.take() {
            self.owns(serial, move |running| running.process = Some(pipe));
        }
        let output = thread::scope(|scope| {
            let (ended, waited) = mpsc::channel::<()>();
            scope.spawn(move || {
                if waited.recv_timeout(self.limit) == Err(mpsc::RecvTimeoutError::Timeout) {
                    let mut yard = self.yard.lock().unwrap_or_else(PoisonError::into_inner);
                    if let Some(running) = yard.running.as_mut().filter(|own| own.serial == serial)
                    {
                        running.process = None;
                        yard.expired = serial;
                    }
                }
            });
            let output = child.wait_with_output();
            drop(ended);
            output
        });
        self.owns(serial, |running| running.process = None);
        output
    }

    fn unchecked(&self, root: &Path, origins: &[String], included: &[PathBuf]) -> Option<String> {
        use std::os::unix::fs::MetadataExt;
        let real = |path: &Path| {
            let plain = Self::lexical(path);
            fs::canonicalize(&plain).unwrap_or(plain)
        };
        let home = match self.home.as_os_str().is_empty() {
            true => Self::home(),
            false => self.home.clone(),
        };
        let known: Vec<PathBuf> = self
            .watched
            .iter()
            .chain(included)
            .cloned()
            .chain([home.join("config.toml"), home.join("config")])
            .map(|path| real(&path))
            .collect();
        let ground = real(root);
        for origin in origins
            .iter()
            .map(Path::new)
            .filter(|origin| origin.is_absolute())
        {
            let found = real(origin);
            if !known.contains(&found) {
                return Some(String::from(Self::UNCHECKED));
            }
            if found.starts_with(&ground) || Self::lexical(origin).starts_with(&ground) {
                let lone = fs::symlink_metadata(origin)
                    .is_ok_and(|kind| kind.is_file() && kind.nlink() == 1)
                    && found == Self::lexical(origin);
                if !lone {
                    return Some(String::from(Self::INCLUDED_FORM));
                }
            }
        }
        None
    }

    fn frozen(
        &self,
        root: &Path,
        place: &Path,
        serial: u64,
        included: &[PathBuf],
    ) -> Result<(), (Trouble, String)> {
        use std::os::unix::fs::OpenOptionsExt;
        let asked = ["config", "get", Frozen::ORIGINS];
        Gate::snapshot(root);
        let unwritten = |error: io::Error| {
            let report = format!(
                "rusterpret: the snapshot of the configuration of cargo cannot be written: {error}"
            );
            (Trouble::Compiler, report)
        };
        let output = self
            .cargo(root, place, &Self::OPTIONS, &asked, serial)
            .map_err(unwritten)?;
        if !output.status.success() {
            let shown = root.display().to_string();
            return Err((
                Trouble::Diagnostic,
                self.failure("config get", &shown, place, "", &output),
            ));
        }
        let bare = self.bare;
        let given = move |name: &str| !bare && std::env::var_os(name).is_some();
        let (text, origins) = Frozen::of(&String::from_utf8_lossy(&output.stdout), &given)
            .map_err(|finding| (Trouble::Unsupported, Self::refusal(&[finding])))?;
        if self.bare
            && let Some(finding) = self.unchecked(root, &origins, included)
        {
            return Err((Trouble::Unsupported, Self::refusal(&[finding])));
        }
        let calls = self.calls(place, serial);
        let apart = calls.join(Frozen::APART);
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(calls.join(Frozen::FILE))
            .map_err(unwritten)?;
        file.write_all(text.as_bytes()).map_err(unwritten)?;
        fs::create_dir_all(&apart).map_err(unwritten)?;
        let real = |path: &Path| {
            let folder = path
                .parent()
                .and_then(|folder| fs::canonicalize(folder).ok());
            folder.zip(path.file_name().map(OsString::from))
        };
        let known: Vec<_> = self.watched.iter().filter_map(|path| real(path)).collect();
        let stray = apart
            .ancestors()
            .flat_map(|folder| {
                [".cargo/config.toml", ".cargo/config"].map(|name| folder.join(name))
            })
            .filter(|path| fs::symlink_metadata(path).is_ok())
            .find(|path| real(path).is_none_or(|found| !known.contains(&found)));
        match stray {
            None => Ok(()),
            Some(path) => {
                let named = match self.bare {
                    true => String::from("a configuration of cargo above the cache folder"),
                    false => path.display().to_string(),
                };
                let finding = format!(
                    "{named} lies above the cache folder and not above the project: cargo runs in the cache folder and would take it for this project, where cargo run does not. Set RUSTERPRET_CACHE to a folder without it above"
                );
                Err((Trouble::Unsupported, Self::refusal(&[finding])))
            }
        }
    }

    fn table(&self, root: &Path, place: &Path, serial: u64) -> Result<Json, (Trouble, String)> {
        let asked = ["config", "get", "--format", "json"];
        let output = self
            .cargo(root, place, &Self::OPTIONS, &asked, serial)
            .map_err(|error| {
                let report = format!("rusterpret: cargo cannot be started: {error}");
                (Trouble::Compiler, report)
            })?;
        if !output.status.success() {
            let shown = root.display().to_string();
            return Err((
                Trouble::Diagnostic,
                self.failure("config get", &shown, place, "", &output),
            ));
        }
        std::str::from_utf8(&output.stdout)
            .ok()
            .and_then(Json::parse)
            .ok_or_else(|| {
                let report = String::from(
                    "rusterpret: cargo config get answered in a form this version cannot read.",
                );
                (Trouble::Compiler, report)
            })
    }

    fn elsewhere(value: Option<&Json>) -> bool {
        let target = Library::target();
        match value {
            Some(Json::Text(text)) => *text != target,
            Some(Json::List(items)) => items
                .iter()
                .any(|item| item.as_text() != Some(target.as_str())),
            Some(Json::Null) | None => false,
            Some(_) => true,
        }
    }

    fn effective(&self, settings: &Json) -> Option<String> {
        let given = std::env::vars_os().any(|(name, _)| {
            name.to_str().is_some_and(|name| {
                Self::FLAGS.contains(&name)
                    || (name.starts_with("CARGO_TARGET_") && name.ends_with("_RUSTFLAGS"))
            })
        });
        if !self.bare && given {
            return None;
        }
        let target = Library::target();
        let mut tables: Vec<(&String, &Json)> = settings
            .get("target")
            .and_then(Json::members)
            .unwrap_or_default()
            .iter()
            .filter_map(|(key, table)| Some((key, table.get("rustflags")?)))
            .collect();
        tables.sort_by(|one, other| one.0.cmp(other.0));
        let built = Self::words(
            settings
                .get("build")
                .and_then(|build| build.get("rustflags")),
        );
        let chosen = |known: Option<&[(String, Option<String>)]>| {
            let mut flags: Vec<String> = tables
                .iter()
                .filter(|(key, _)| **key == target)
                .flat_map(|(_, value)| Self::words(Some(value)))
                .collect();
            if let Some(known) = known {
                for (key, value) in &tables {
                    if Predicate::holds(key, known) {
                        flags.extend(Self::words(Some(value)));
                    }
                }
            }
            match flags.is_empty() {
                true => built.clone(),
                false => flags,
            }
        };
        let mut flags = chosen(None);
        if tables.iter().any(|(key, _)| key.starts_with("cfg(")) {
            flags = chosen(Some(&Predicate::told(&flags)));
        }
        Some(flags.join("\u{1f}"))
    }

    fn words(value: Option<&Json>) -> Vec<String> {
        match value {
            Some(Json::Text(text)) => text.split_whitespace().map(str::to_owned).collect(),
            Some(Json::List(items)) => items.iter().map(|item| Graph::text(Some(item))).collect(),
            Some(Json::Null) | None => Vec::new(),
            Some(other) => vec![Graph::text(Some(other))],
        }
    }

    fn unaccepted(words: &[String]) -> Option<String> {
        let (settings, inputs) = match Setting::read(words) {
            Ok(read) => read,
            Err(name) => return Some(name),
        };
        if let Some(input) = inputs.first() {
            return Some(words[*input].clone());
        }
        settings
            .iter()
            .find(|setting| match setting.name.as_str() {
                "--codegen" => !Self::ACCEPTED_CODEGEN.contains(&setting.key().as_str()),
                name => !Self::ACCEPTED.contains(&name),
            })
            .map(Setting::shown)
    }

    fn flagged(&self, settings: &Json) -> Vec<String> {
        let flags = |place: &str, name: &str, flag: &str| {
            format!(
                "{place} sets {name} with {flag}, and this flag for the compiler is not applied yet: cargo run compiles the page and its libraries with it"
            )
        };
        let aimed = |place: &str, name: &str| {
            format!(
                "{place} sets {name} to another target than {}, for which Rusterpret prepares",
                Library::target()
            )
        };
        let foreign = Library::target() != Library::HOST;
        let elsewhere = |place: &str, name: &str| {
            format!(
                "{place} sets {name}, and Rusterpret prepares for {}, another target than this machine: cargo run would choose the flags of a target by this machine",
                Library::target()
            )
        };
        let mut findings = Vec::new();
        let set = settings.get("env").and_then(Json::members);
        if self.bare && set.is_some_and(|names| !names.is_empty()) {
            findings.push(String::from(Self::ENVIRONMENT));
        }
        for (name, _) in set.into_iter().flatten() {
            if name.starts_with(Self::RESERVED) {
                findings.push(format!(
                    "a configuration of cargo sets `{name}` under `[env]`, a name reserved for Rusterpret"
                ));
            }
        }
        let mut names: Vec<(String, String)> = std::env::vars_os()
            .filter_map(|(name, value)| Some((name.into_string().ok()?, value)))
            .map(|(name, value)| (name, value.to_string_lossy().into_owned()))
            .filter(|(_, value)| !value.trim().is_empty())
            .collect();
        names.sort();
        let mut dropped: Vec<String> = std::env::vars_os()
            .filter(|_| self.bare)
            .filter_map(|(name, _)| name.into_string().ok())
            .filter(|name| {
                let own = Self::HANDED
                    .iter()
                    .any(|known| match known.strip_suffix('*') {
                        Some(start) => name.starts_with(start),
                        None => name == known,
                    });
                (name.starts_with("CARGO_") || Self::READ.contains(&name.as_str())) && !own
            })
            .collect();
        dropped.sort();
        if !dropped.is_empty() {
            eprintln!(
                "rusterpret: {} sets {}, and while the interface for programs is on cargo runs without the environment of the server, so the project is refused",
                Self::SERVER,
                dropped.join(", ")
            );
            findings.push(String::from(Self::DROPPED_SETTING));
        }
        for (name, value) in names.iter().filter(|_| !self.bare) {
            let targeted = name.starts_with("CARGO_TARGET_") && name.ends_with("_RUSTFLAGS");
            if Self::FLAGS.contains(&name.as_str()) || targeted {
                let separator = match name == Self::ENCODED {
                    true => '\u{1f}',
                    false => ' ',
                };
                let words: Vec<String> = value
                    .split(separator)
                    .filter(|word| !word.is_empty())
                    .map(str::to_owned)
                    .collect();
                if targeted && foreign {
                    findings.push(elsewhere(Self::SERVER, name));
                } else if self.bare {
                    findings.push(format!(
                        "{} sets {name}, and while the interface for programs is on cargo runs without the environment of the server, so these flags for the compiler are not applied: cargo run compiles the page and its libraries with them",
                        Self::SERVER
                    ));
                } else if let Some(flag) = Self::unaccepted(&words) {
                    findings.push(flags(Self::SERVER, name, &flag));
                }
            }
            if Self::OUTWARD_NAMES.contains(&name.as_str()) {
                findings.push(format!(
                    "{} sets {name}, with which cargo would read and write outside the folders Rusterpret gives it",
                    Self::SERVER
                ));
            }
            if name == Self::AIMED && *value != Library::target() {
                findings.push(aimed(Self::SERVER, name));
            }
        }
        let build = settings.get("build");
        if let Some(flag) =
            Self::unaccepted(&Self::words(build.and_then(|build| build.get("rustflags"))))
        {
            findings.push(flags(Self::CONFIGURATION, "build.rustflags", &flag));
        }
        if Self::elsewhere(build.and_then(|build| build.get("target"))) {
            findings.push(aimed(Self::CONFIGURATION, "build.target"));
        }
        for (table, key) in Self::OUTWARD {
            let set = settings
                .get(table)
                .and_then(|found| found.get(key))
                .is_some_and(|value| !matches!(value, Json::Null));
            if set {
                findings.push(format!(
                    "{} sets `{table}.{key}`, with which cargo would read and write outside the folders Rusterpret gives it",
                    Self::CONFIGURATION
                ));
            }
        }
        for table in Self::TAKEN {
            if settings.get(table).is_some() {
                findings.push(format!(
                    "{} sets `{table}`, and a package that [patch], [replace] or paths takes from another place is not supported yet",
                    Self::CONFIGURATION
                ));
            }
        }
        let targets = settings.get("target").and_then(Json::members);
        for (target, table) in targets.unwrap_or_default() {
            let words = Self::words(table.get("rustflags"));
            let name = format!("target.{target}.rustflags");
            if foreign && !words.is_empty() {
                findings.push(elsewhere(Self::CONFIGURATION, &name));
            } else if let Some(flag) = Self::unaccepted(&words) {
                findings.push(flags(Self::CONFIGURATION, &name, &flag));
            }
        }
        findings
    }

    fn configured(settings: &Json) -> Result<(), (Trouble, String)> {
        let findings: Vec<String> = settings
            .get("unstable")
            .and_then(Json::members)
            .unwrap_or_default()
            .iter()
            .filter(|(_, value)| !matches!(value, Json::Flag(_)))
            .map(|(name, _)| {
                format!(
                    "the configuration of cargo sets unstable.{name}, and while the interface for programs is on only settings of the table unstable that are true or false are taken"
                )
            })
            .collect();
        match findings.is_empty() {
            true => Ok(()),
            false => Err((Trouble::Unsupported, Self::refusal(&findings))),
        }
    }

    const PROFILED: char = '\u{1f}';
    const SHARING: [&'static str; 4] = ["0", "1", "s", "z"];

    fn profile(unit: &Json) -> Option<String> {
        let kinds = Graph::items(unit.get("target"), "kind");
        let built = kinds
            .iter()
            .filter_map(Json::as_text)
            .any(|kind| kind == "custom-build" || kind == "proc-macro");
        if built {
            return None;
        }
        let profile = unit.get("profile")?;
        let checks = match profile.get("overflow_checks")? {
            Json::Flag(on) => *on,
            _ => return None,
        };
        let level = match profile.get("opt_level")? {
            Json::Text(level) => level.clone(),
            Json::Number(level) => level.to_string(),
            _ => return None,
        };
        let crate_name =
            Graph::text(unit.get("target").and_then(|target| target.get("name"))).replace('-', "_");
        let shares = Self::SHARING.contains(&level.as_str());
        let parted = Self::PROFILED;
        Some(format!("{crate_name}{parted}{checks}{parted}{shares}"))
    }

    fn profiles(plan: &Json, top: &str) -> Vec<String> {
        let units = Graph::items(Some(plan), "units");
        let below = |at: usize| {
            let mut reached = vec![false; units.len()];
            let mut open = vec![at];
            while let Some(next) = open.pop() {
                for dependency in Graph::items(Some(&units[next]), "dependencies") {
                    let index = match dependency.get("index") {
                        Some(Json::Number(index)) => index.parse::<usize>().ok(),
                        _ => None,
                    };
                    if let Some(index) = index.filter(|index| *index < units.len())
                        && !reached[index]
                    {
                        reached[index] = true;
                        open.push(index);
                    }
                }
            }
            let mut names: Vec<String> = reached
                .iter()
                .enumerate()
                .filter(|(_, reached)| **reached)
                .map(|(index, _)| {
                    Graph::text(
                        units[index]
                            .get("target")
                            .and_then(|target| target.get("name")),
                    )
                    .replace('-', "_")
                })
                .collect();
            names.sort();
            names.dedup();
            names.join(",")
        };
        let checks = |unit: &Json| {
            unit.get("profile")
                .and_then(|profile| profile.get("overflow_checks"))
                .and_then(|value| match value {
                    Json::Flag(on) => Some(*on),
                    _ => None,
                })
        };
        let paged = units
            .iter()
            .find(|unit| Graph::text(unit.get("pkg_id")) == top)
            .and_then(checks);
        let uniform = units
            .iter()
            .filter(|unit| Self::profile(unit).is_some())
            .all(|unit| checks(unit) == paged);
        if uniform {
            return Vec::new();
        }
        let mut profiles: Vec<String> = units
            .iter()
            .enumerate()
            .filter(|(_, unit)| Graph::text(unit.get("pkg_id")) != top)
            .filter_map(|(at, unit)| {
                Self::profile(unit)
                    .map(|profile| format!("{profile}{}{}", Self::PROFILED, below(at)))
            })
            .collect();
        profiles.sort();
        profiles.dedup();
        profiles
    }

    fn units(
        &self,
        root: &Path,
        place: &Path,
        copied: &str,
        graph: &Graph,
        top: &str,
        serial: u64,
    ) -> Result<Json, (Trouble, String)> {
        let target = Library::target();
        let mut owned: Vec<&str> = graph.owned.iter().map(|own| own.id.as_str()).collect();
        owned.push(top);
        owned.extend(graph.beside.iter().map(String::as_str));
        let mut asked = vec![
            "check",
            "--frozen",
            "--unit-graph",
            "--lib",
            "--target",
            &target,
            "--manifest-path",
            copied,
            "-p",
            top,
        ];
        for id in graph.direct.iter().map(|(_, id)| id).chain(&graph.beside) {
            asked.extend(["-p", id.as_str()]);
        }
        let output = self
            .cargo(root, place, &Self::OPTIONS, &asked, serial)
            .map_err(|error| {
                let report = format!("rusterpret: cargo cannot be started: {error}");
                (Trouble::Compiler, report)
            })?;
        if let Some(refusal) = self.refused(place, serial) {
            return Err(refusal);
        }
        if !output.status.success() {
            return Err((
                Trouble::Diagnostic,
                self.failure("check --unit-graph", copied, place, "", &output),
            ));
        }
        let Some(plan) = std::str::from_utf8(&output.stdout)
            .ok()
            .and_then(Json::parse)
        else {
            let report = String::from(
                "rusterpret: cargo check --unit-graph answered in a form this version cannot read.",
            );
            return Err((Trouble::Compiler, report));
        };
        let mut findings = Vec::new();
        let units = Graph::items(Some(&plan), "units");
        let mut seen: Vec<(String, String)> = Vec::new();
        for unit in units {
            let id = Graph::text(unit.get("pkg_id"));
            if id == top {
                continue;
            }
            let Some(profile) = Self::profile(unit) else {
                continue;
            };
            let (crate_name, _) = profile.split_once(Self::PROFILED).unwrap_or_default();
            let crate_name = crate_name.to_owned();
            match seen.iter().find(|(known, _)| *known == crate_name) {
                Some((_, other)) if *other != profile => {
                    let finding = format!(
                        "two packages of the graph build a crate named `{crate_name}` with other overflow checks or another optimization: the interpreter tells crates apart by their name for these settings. Give both the same settings"
                    );
                    if !findings.contains(&finding) {
                        findings.push(finding);
                    }
                }
                Some(_) => {}
                None => seen.push((crate_name, profile)),
            }
        }
        for unit in units {
            let id = Graph::text(unit.get("pkg_id"));
            let (_, named) = id.split_once('#').unwrap_or((id.as_str(), id.as_str()));
            let source = id.split_once('#').map_or(id.as_str(), |(source, _)| source);
            let kinds = Graph::items(unit.get("target"), "kind");
            let mut found = Vec::new();
            if source.starts_with("path+") && !owned.contains(&id.as_str()) {
                let pathed = String::from(
                    "a unit of a path dependency would be built, and only dependencies from crates.io are prepared",
                );
                if !findings.contains(&pathed) {
                    findings.push(pathed);
                }
                continue;
            }
            if Graph::text(unit.get("mode")) == "run-custom-build" {
                found.push(format!("{named} would run a build script natively"));
            }
            if kinds
                .iter()
                .any(|kind| kind.as_text() == Some("proc-macro"))
            {
                found.push(format!(
                    "{named} is a procedural macro, which the compiler would run natively"
                ));
            }
            if matches!(unit.get("platform"), None | Some(Json::Null)) {
                found.push(format!(
                    "{named} would be built for the machine itself, to run natively"
                ));
            }
            if !Graph::CRATES_IO.contains(&source) && !owned.contains(&id.as_str()) {
                found.push(format!(
                    "{named} comes from {source}, and only dependencies from crates.io are prepared"
                ));
            }
            for finding in found {
                if !findings.contains(&finding) {
                    findings.push(finding);
                }
            }
        }
        match findings.is_empty() {
            true => Ok(plan),
            false => Err((Trouble::Unsupported, Self::refusal(&findings))),
        }
    }

    fn featured(message: &str) -> Option<String> {
        if !message.contains("error[E0725]") {
            return None;
        }
        let named = message
            .split("could not compile `")
            .nth(1)
            .and_then(|rest| rest.split('`').next())
            .filter(|name| {
                !name.is_empty()
                    && name.chars().all(|letter| {
                        letter.is_ascii_alphanumeric() || letter == '-' || letter == '_'
                    })
            });
        Some(match named {
            Some(name) => format!(
                "the crate `{name}` asks for an unstable feature of the compiler with `#![feature]`, which Rusterpret does not allow"
            ),
            None => String::from(
                "a crate asks for an unstable feature of the compiler with `#![feature]`, which Rusterpret does not allow",
            ),
        })
    }

    fn kind(message: &str) -> (&'static str, &'static str) {
        let has = |part: &str| message.contains(part);
        if has("cannot update the lock file") {
            (
                Self::STALE,
                "Run cargo generate-lockfile or cargo build in the folder of the project once.",
            )
        } else if has("not in the list of allowed features") || has("` is required") {
            (
                "a manifest asks for an unstable feature of cargo, which Rusterpret does not allow",
                "Remove cargo-features and the settings that need them from Cargo.toml.",
            )
        } else if has("--frozen") || has("--offline") || has("attempting to make an HTTP request") {
            (
                "a source is missing from the cargo home, and cargo runs offline",
                Self::OFFLINE,
            )
        } else if has(Self::MEMBER) {
            (
                "cargo takes the copy of Cargo.toml for a member of a workspace",
                "Set RUSTERPRET_CACHE to a folder outside every Cargo project.",
            )
        } else if has("failed searching for potential workspace") {
            (
                "a Cargo.toml in a folder above the project cannot be read, where cargo looks for a workspace",
                "Correct that file, or add an empty [workspace] to the Cargo.toml of the project.",
            )
        } else if has("failed to parse manifest") || has("failed to read") || has("failed to load")
        {
            (
                "a manifest that the project names cannot be read",
                "Check the paths and the syntax of Cargo.toml.",
            )
        } else {
            ("cargo ended with an error", "")
        }
    }

    fn failure(
        &self,
        step: &str,
        shown: &str,
        place: &Path,
        rendered: &str,
        output: &std::process::Output,
    ) -> String {
        let error = String::from_utf8_lossy(&output.stderr);
        let message = format!("{rendered}{}", error.trim_end());
        let heading = |shown: &str| {
            format!(
                "rusterpret: cargo {step} ended with {} for {shown}, so the dependencies are not prepared.",
                output.status
            )
        };
        let head = heading(shown);
        let special = message
            .contains(Snapshot::SPECIAL)
            .then(|| String::from(Self::SPECIAL_KIND));
        let (kind, advice) = match (Self::featured(&message), special) {
            (Some(kind), _) => (kind, Self::FEATURED),
            (None, Some(kind)) => (kind, Self::SPECIAL_ADVICE),
            (None, None) => {
                let (kind, advice) = Self::kind(&message);
                (kind.to_owned(), advice)
            }
        };
        if !self.bare {
            return format!(
                "{head} Kind: {kind}. {advice} {}\n\n{message}\n",
                Self::AGAIN
            );
        }
        let file = place.join(Self::MESSAGE);
        let kept = fs::create_dir_all(place)
            .and_then(|()| fs::write(&file, format!("{head}\n\n{message}\n")));
        let whereabouts = |file: &str| match &kept {
            Ok(()) => format!("in {file} on the machine of the server"),
            Err(failure) => {
                format!("nowhere, because {file} could not be written: {failure}")
            }
        };
        let noted = |head: &str, whereabouts: &str| {
            format!("{head} Kind: {kind}. The message of cargo is {whereabouts}.")
        };
        let hidden = heading(&self.placed(place, Path::new(shown)));
        let whereabouts = (
            whereabouts(&file.display().to_string()),
            whereabouts(&self.placed(place, &file)),
        );
        self.journal.parted(
            &noted(&head, &whereabouts.0),
            &noted(&hidden, &whereabouts.1),
        );
        let (head, whereabouts) = (hidden, whereabouts.1);
        format!(
            "{head} Kind: {kind}. {advice} While the interface for programs is on, the message of cargo is shown neither here nor in the log, because cargo quotes the files it reads, also outside the served folder; it is {whereabouts}. {}\n",
            Self::AGAIN
        )
    }

    fn metadata(
        &self,
        root: &Path,
        place: &Path,
        manifest: &Path,
        serial: u64,
    ) -> Result<Json, (Trouble, String)> {
        let shown = manifest.display().to_string();
        let target = Library::target();
        let asked = [
            "metadata",
            "--format-version",
            "1",
            "--frozen",
            "--filter-platform",
            &target,
            "--manifest-path",
            &shown,
        ];
        let output = self
            .cargo(root, place, &Self::ALLOWED, &asked, serial)
            .map_err(|error| {
                let report = format!("rusterpret: cargo cannot be started: {error}");
                (Trouble::Compiler, report)
            })?;
        if !output.status.success() {
            return Err((
                Trouble::Diagnostic,
                self.failure("metadata", &shown, place, "", &output),
            ));
        }
        std::str::from_utf8(&output.stdout)
            .ok()
            .and_then(Json::parse)
            .ok_or_else(|| {
                let report = String::from(
                    "rusterpret: cargo metadata answered in a form this version cannot read.",
                );
                (Trouble::Compiler, report)
            })
    }

    fn alike(ground: &Path, inner: &Path) -> bool {
        use std::os::unix::fs::MetadataExt;
        let mut reached = ground.to_path_buf();
        for part in inner {
            let Ok(written) = fs::symlink_metadata(reached.join(part)) else {
                return false;
            };
            if !written.is_dir() {
                return false;
            }
            let mut listed = match fs::read_dir(&reached) {
                Ok(listed) => listed.flatten().take(Graph::READ + 1).collect::<Vec<_>>(),
                Err(_) => return false,
            };
            if listed.len() > Graph::READ {
                return false;
            }
            let same = listed.drain(..).find(|entry| {
                entry.metadata().is_ok_and(|found| {
                    found.is_dir() && found.dev() == written.dev() && found.ino() == written.ino()
                })
            });
            let Some(same) = same else {
                return false;
            };
            reached.push(same.file_name());
        }
        true
    }

    fn strayed(ground: &Path, inner: &Path) -> Option<String> {
        let mut reached = ground.to_path_buf();
        for part in inner {
            reached.push(part);
            match fs::symlink_metadata(&reached) {
                Ok(found) if found.is_symlink() => {
                    let inside =
                        fs::canonicalize(&reached).is_ok_and(|real| real.starts_with(ground));
                    return Some(String::from(match inside {
                        true => Graph::LINKED,
                        false => Graph::OUTSIDE,
                    }));
                }
                Ok(_) => {}
                Err(_) => return None,
            }
        }
        None
    }

    fn quoted(message: &str) -> Vec<PathBuf> {
        let mut found = Vec::new();
        for opening in Self::UNREAD {
            let mut rest = message;
            while let Some(at) = rest.find(opening) {
                rest = &rest[at + opening.len()..];
                let end = rest.find('`').unwrap_or(rest.len());
                let path = Path::new(&rest[..end]);
                let folder = match path.ends_with(Self::MANIFEST) {
                    true => path.parent().unwrap_or(path),
                    false => path,
                };
                found.push(Snapshot::plain(folder).unwrap_or_else(|_| folder.to_path_buf()));
                rest = &rest[end..];
            }
        }
        found
    }

    fn taken(
        &self,
        scratch: &Scratch,
        (ground, root, inner): (&Path, &Path, &Path),
        named: &Path,
        findings: &mut Vec<String>,
    ) -> io::Result<bool> {
        let file = named.join(Self::MANIFEST);
        let real = ground.join(&file);
        let found = Files::stat(ground, &real)
            .ok()
            .filter(fs::Metadata::is_file);
        let mut bytes = Vec::new();
        let read = found.is_some()
            && Files::bound(ground, &real)
                .and_then(|opened| opened.take(Self::LARGEST + 1).read_to_end(&mut bytes))
                .is_ok();
        let heavy = found.is_some_and(|found| found.len() > Self::LARGEST)
            || bytes.len() as u64 > Self::LARGEST;
        if heavy {
            findings.push(format!(
                "the Cargo.toml of a path dependency is larger than {} MiB, the most Rusterpret reads of a file of cargo",
                Self::LARGEST / 1024 / 1024
            ));
            return Ok(false);
        }
        if !read {
            if Self::special(&real) && Self::strayed(ground, &file).is_none() {
                findings.push(String::from(
                    "the Cargo.toml of a path dependency is not a regular file",
                ));
            }
            findings.extend(Self::strayed(ground, &file));
            return Ok(false);
        }
        let kept = fs::canonicalize(ground.join(named))
            .is_ok_and(|real| real.strip_prefix(ground).is_ok_and(|real| real == named));
        if !kept && !Self::alike(ground, named) {
            findings.push(String::from(Graph::RENAMED));
            return Ok(false);
        }
        let stand_in = named.join(Self::STAND_IN);
        let bytes = self.moved(&bytes, &[ground, root], inner);
        scratch.lay(&[
            (file.as_path(), bytes.as_slice()),
            (stand_in.as_path(), &[]),
        ])?;
        Ok(true)
    }

    fn traced(&self, root: &Path, place: &Path, inputs: &Inputs, serial: u64) -> (Trail, Noticed) {
        let mut noticed = Noticed::default();
        let traced = self.followed(root, place, inputs, serial, &mut noticed);
        (traced, noticed)
    }

    fn followed(
        &self,
        root: &Path,
        place: &Path,
        inputs: &Inputs,
        serial: u64,
        noticed: &mut Noticed,
    ) -> Trail {
        let shown = root.join(Self::MANIFEST).display().to_string();
        let unwritten = |error: io::Error| {
            let report =
                format!("rusterpret: the copy of {shown} for cargo cannot be written: {error}");
            (Trouble::Compiler, report)
        };
        let ground = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        let scratch = Scratch(place.join("manifests").join(format!(
            "{:016x}-{}-{serial}-paths",
            inputs.mark,
            std::process::id()
        )));
        scratch
            .lay(&[
                (Path::new(Self::MANIFEST), inputs.manifest.as_slice()),
                (Path::new(Self::STAND_IN), &[]),
            ])
            .map_err(unwritten)?;
        let inner = fs::canonicalize(&scratch.0).map_err(unwritten)?;
        let moved = self.moved(&inputs.manifest, &[&ground, root], &inner);
        scratch
            .lay(&[(Path::new(Self::MANIFEST), moved.as_slice())])
            .map_err(unwritten)?;
        let copy = inner.display().to_string();
        let target = Library::target();
        let mut folders = vec![PathBuf::new()];
        let mut findings: Vec<String> = Vec::new();
        let mut ways: [Vec<PathBuf>; 2] = [Vec::new(), Vec::new()];
        let mut hollow: Vec<(PathBuf, bool)> = Vec::new();
        let mut shut = false;
        let grounds = (ground.clone(), ground.clone());
        let tidy = |named: Vec<String>| -> Vec<String> {
            named.iter().map(|named| Graph::tidy(named)).collect()
        };
        let members = tidy(Manifest::listed(
            &inputs.manifest,
            &["workspace", "members"],
        ));
        let excluded = tidy(Manifest::listed(
            &inputs.manifest,
            &["workspace", "exclude"],
        ));
        let left = |folder: &Path| {
            excluded.iter().any(|named| folder.starts_with(named))
                && !members.iter().any(|named| folder.starts_with(named))
        };
        for pattern in &members {
            if pattern.starts_with('/') {
                findings.push(String::from(Graph::FIXED));
                continue;
            }
            if !Graph::plain(Path::new(pattern)) {
                continue;
            }
            let wild = Graph::wild(pattern);
            let mut listed = Vec::new();
            let found = match wild {
                false => Ok(vec![PathBuf::from(pattern)]),
                true => Graph::matched(&ground, self.bare, pattern, &mut listed),
            };
            noticed
                .listed
                .extend(listed.iter().map(|folder| ground.join(folder)));
            let found = match found {
                Ok(found) => found,
                Err(finding) => {
                    findings.push(finding);
                    continue;
                }
            };
            for folder in found {
                if folders.contains(&folder) || hollow.iter().any(|(known, _)| *known == folder) {
                    continue;
                }
                let real = ground.join(&folder);
                let filed = !fs::metadata(&real).is_ok_and(|found| found.is_dir());
                if wild && (filed || left(&folder)) {
                    match filed {
                        true => scratch.lay(&[(folder.as_path(), &[])]),
                        false => scratch.hollow(&folder),
                    }
                    .map_err(unwritten)?;
                    hollow.push((folder, !filed));
                    continue;
                }
                if Graph::hidden(&real, &grounds, self.bare) {
                    findings.push(String::from(Graph::DOTTED));
                    continue;
                }
                if self
                    .taken(&scratch, (&ground, root, &inner), &folder, &mut findings)
                    .map_err(unwritten)?
                {
                    noticed.held.extend([
                        real.clone(),
                        real.join(Self::SOURCES),
                        real.join(Self::MANIFEST),
                    ]);
                    folders.push(folder);
                } else {
                    noticed.shunned.push(real.join(Self::MANIFEST));
                    shut = true;
                }
            }
        }
        let mut next = match findings.is_empty() {
            true => 0,
            false => folders.len(),
        };
        let mut told: Vec<PathBuf> = Vec::new();
        while let Some(folder) = folders.get(next).cloned() {
            let manifest = inner.join(&folder).join(Self::MANIFEST);
            if told.contains(&manifest) {
                next += 1;
                continue;
            }
            let named = manifest.display().to_string();
            let asked = [
                "metadata",
                "--no-deps",
                "--format-version",
                "1",
                "--frozen",
                "--filter-platform",
                &target,
                "--manifest-path",
                &named,
            ];
            let mut output = self
                .cargo(root, place, &Self::ALLOWED, &asked, serial)
                .map_err(|error| {
                    let report = format!("rusterpret: cargo cannot be started: {error}");
                    (Trouble::Compiler, report)
                })?;
            let mut paths: Vec<PathBuf> = Vec::new();
            let failed = !output.status.success();
            if failed {
                let message = String::from_utf8_lossy(&output.stderr).into_owned();
                if message.contains(Self::MEMBER) {
                    let mut report = self.failure("metadata", &named, place, "", &output);
                    self.above(&inner, &mut report);
                    return Err((Trouble::Diagnostic, report));
                }
                if let Some(above) = Self::claimed(&message, &inner) {
                    return Err((Trouble::Unsupported, self.claim(above)));
                }
                paths = Self::quoted(&message);
                if paths.is_empty() {
                    output.stderr = message.replace(&copy, &ground.display().to_string()).into();
                    let report = self.failure("metadata", &shown, place, "", &output);
                    return Err((Trouble::Diagnostic, report));
                }
            } else {
                let described = std::str::from_utf8(&output.stdout)
                    .ok()
                    .and_then(Json::parse);
                let workspace = Graph::text(
                    described
                        .as_ref()
                        .and_then(|told| told.get("workspace_root")),
                );
                if folder.as_os_str().is_empty() && Path::new(&workspace) != inner {
                    return Err((Trouble::Unsupported, self.claim(workspace)));
                }
                if folder.as_os_str().is_empty() {
                    let top = Graph::items(described.as_ref(), "packages")
                        .iter()
                        .find(|package| {
                            Path::new(&Graph::text(package.get("manifest_path"))) == manifest
                        })
                        .map(|package| Graph::text(package.get("id")));
                    if top.is_none() {
                        let finding = String::from(Graph::VIRTUAL);
                        return Err((Trouble::Unsupported, Self::refusal(&[finding])));
                    }
                }
                for package in Graph::items(described.as_ref(), "packages") {
                    let own = PathBuf::from(Graph::text(package.get("manifest_path")));
                    if own != manifest && !own.starts_with(&inner) {
                        continue;
                    }
                    for dependency in Graph::items(Some(package), "dependencies") {
                        if let Some(path) = dependency.get("path").and_then(Json::as_text) {
                            paths.push(PathBuf::from(path));
                        }
                    }
                    told.push(own);
                }
                next += 1;
            }
            let before = (folders.len(), findings.len());
            for path in paths {
                let within = path
                    .strip_prefix(&ground)
                    .or_else(|_| path.strip_prefix(root));
                let named = match (path.strip_prefix(&inner), within) {
                    (Ok(named), _) => named,
                    (Err(_), Ok(named)) if !failed && !self.bare => named,
                    (Err(_), found) => {
                        let finding = match (failed, found.is_ok()) {
                            (true, _) => Graph::BEYOND,
                            (false, true) => Graph::ABSOLUTE,
                            (false, false) => Graph::OUTSIDE,
                        };
                        findings.push(String::from(finding));
                        continue;
                    }
                };
                let way = usize::from(path.strip_prefix(&inner).is_err());
                if !failed && Graph::plain(named) && !ways[way].iter().any(|known| known == named) {
                    ways[way].push(named.to_path_buf());
                }
                if !Graph::plain(named) || folders.iter().any(|known| known == named) {
                    continue;
                }
                if Graph::hidden(
                    &ground.join(named),
                    &(ground.clone(), ground.clone()),
                    self.bare,
                ) {
                    findings.push(String::from(Graph::DOTTED));
                    continue;
                }
                if self
                    .taken(&scratch, (&ground, root, &inner), named, &mut findings)
                    .map_err(unwritten)?
                {
                    folders.push(named.to_path_buf());
                } else {
                    noticed
                        .shunned
                        .push(ground.join(named).join(Self::MANIFEST));
                    shut = true;
                }
            }
            if failed && before == (folders.len(), findings.len()) {
                let message = String::from_utf8_lossy(&output.stderr).into_owned();
                output.stderr = message.replace(&copy, &ground.display().to_string()).into();
                let report = self.failure("metadata", &shown, place, "", &output);
                return Err((Trouble::Diagnostic, report));
            }
            if failed && findings.len() > before.1 {
                break;
            }
        }
        if ways[1].iter().any(|named| ways[0].contains(named)) {
            findings.push(String::from(Graph::TWOFOLD));
        }
        for table in Manifest::names(&inputs.manifest, &[&["patch"], &["replace"]]) {
            findings.push(match table == Manifest::UNREAD {
                true => String::from(
                    "Cargo.toml is written in a form in which this version cannot tell whether it has [patch] or [replace], which are not supported yet",
                ),
                false => format!(
                    "Cargo.toml names `{table}`, and a package that [patch] or [replace] takes from another place is not supported yet"
                ),
            });
        }
        findings.sort();
        findings.dedup();
        if !self.bare
            && !shut
            && findings.iter().any(|finding| finding == Graph::OUTSIDE)
            && let Err((Trouble::Unsupported, report)) = self.rooted(root, place, serial)
        {
            return Err((Trouble::Unsupported, report));
        }
        let chosen = Manifest::listed(&inputs.manifest, &["workspace", "default-members"]);
        if findings.is_empty()
            && !chosen.is_empty()
            && let Ok(Some(told)) = self.surveyed(root, place, serial)
        {
            let manifest = root.join(Self::MANIFEST);
            let finding = Graph::items(Some(&told), "packages")
                .iter()
                .find(|package| Path::new(&Graph::text(package.get("manifest_path"))) == manifest)
                .and_then(|package| Graph::chosen(&told, &Graph::text(package.get("id"))).err());
            if let Some(finding) = finding {
                return Err((Trouble::Unsupported, Self::refusal(&[finding])));
            }
        }
        match findings.is_empty() {
            true => Ok((scratch, folders, hollow)),
            false => Err((Trouble::Unsupported, Self::refusal(&findings))),
        }
    }

    fn spare(lock: &[u8], seen: &Json) -> bool {
        let packages = Graph::items(Some(seen), "packages");
        let quoted = |line: &str, key: &str| {
            line.strip_prefix(key)
                .map(|rest| rest.trim().trim_matches('"').to_owned())
        };
        let text = String::from_utf8_lossy(lock);
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            if line.trim() != "[[package]]" {
                continue;
            }
            let name = lines.next().and_then(|line| quoted(line, "name ="));
            let version = lines.next().and_then(|line| quoted(line, "version ="));
            let (Some(name), Some(version)) = (name, version) else {
                return true;
            };
            let sourced = lines
                .by_ref()
                .take_while(|line| !line.trim().is_empty())
                .any(|line| line.starts_with("source ="));
            let planned = packages.iter().any(|package| {
                Graph::text(package.get("name")) == name
                    && Graph::text(package.get("version")) == version
            });
            if !sourced && !planned {
                return true;
            }
        }
        false
    }

    fn rebuilt(&self, fresh: &Inputs, serial: u64) -> Built {
        self.owns(serial, |running| running.mark = fresh.mark);
        let mut built = self.build(fresh, serial);
        built.written.push(String::from(Self::LOCK));
        built
    }

    fn rooted(&self, root: &Path, place: &Path, serial: u64) -> Result<(), (Trouble, String)> {
        let described = self.surveyed(root, place, serial)?;
        let workspace = Graph::text(
            described
                .as_ref()
                .and_then(|told| told.get("workspace_root")),
        );
        match Path::new(&workspace) == root {
            true => Ok(()),
            false => Err((
                Trouble::Unsupported,
                Self::refusal(&[Graph::beside(&workspace, self.bare)]),
            )),
        }
    }

    fn surveyed(
        &self,
        root: &Path,
        place: &Path,
        serial: u64,
    ) -> Result<Option<Json>, (Trouble, String)> {
        let shown = root.join(Self::MANIFEST).display().to_string();
        let target = Library::target();
        let asked = [
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--frozen",
            "--filter-platform",
            &target,
            "--manifest-path",
            &shown,
        ];
        let output = self
            .cargo(root, place, &Self::ALLOWED, &asked, serial)
            .map_err(|error| {
                let report = format!("rusterpret: cargo cannot be started: {error}");
                (Trouble::Compiler, report)
            })?;
        if !output.status.success() {
            return Err((
                Trouble::Diagnostic,
                self.failure("metadata", &shown, place, "", &output),
            ));
        }
        Ok(std::str::from_utf8(&output.stdout)
            .ok()
            .and_then(Json::parse))
    }

    fn relocked(
        &self,
        root: &Path,
        place: &Path,
        copy: &Scratch,
        stale: Option<&[u8]>,
        sure: bool,
        serial: u64,
    ) -> Result<Option<Inputs>, (Trouble, String)> {
        let lock = root.join(Self::LOCK);
        let shown = root.join(Self::MANIFEST).display().to_string();
        let unwritten = |error: io::Error| {
            let report = format!(
                "rusterpret: {} cannot be written anew: {error}. {}\n",
                Self::LOCK,
                Self::AGAIN
            );
            (Trouble::Diagnostic, report)
        };
        let writable = || -> Result<(), (Trouble, String)> {
            match fs::symlink_metadata(&lock) {
                Ok(found) if found.is_symlink() => Err((
                    Trouble::Unsupported,
                    Self::refusal(&[format!(
                        "{} is a link and does not fit Cargo.toml or leads nowhere: cargo run would write through the link, and Rusterpret neither writes through a link nor replaces one",
                        Self::LOCK
                    )]),
                )),
                Ok(_) if fs::OpenOptions::new().write(true).open(&lock).is_err() => Err((
                    Trouble::Diagnostic,
                    format!(
                        "rusterpret: {} does not fit Cargo.toml and may not be written, so cargo run fails at it as well: Permission denied. {}\n",
                        lock.display(),
                        Self::AGAIN
                    ),
                )),
                _ => Ok(()),
            }
        };
        if sure {
            writable()?;
        }
        self.rooted(root, place, serial)?;
        if let Some(stale) = stale {
            copy.lay(&[(Path::new(Self::LOCK), stale)])
                .map_err(unwritten)?;
        }
        let inner = fs::canonicalize(&copy.0).map_err(unwritten)?;
        let named = inner.join(Self::MANIFEST).display().to_string();
        let target = Library::target();
        let asked = [
            "metadata",
            "--format-version",
            "1",
            "--offline",
            "--filter-platform",
            &target,
            "--manifest-path",
            &named,
        ];
        let mut output = self
            .cargo(root, place, &Self::ALLOWED, &asked, serial)
            .map_err(|error| {
                let report = format!("rusterpret: cargo cannot be started: {error}");
                (Trouble::Compiler, report)
            })?;
        let failure = match output.status.success() {
            true => None,
            false => {
                let ground = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
                let message = String::from_utf8_lossy(&output.stderr).into_owned();
                output.stderr = message
                    .replace(&inner.display().to_string(), &ground.display().to_string())
                    .into();
                let report = self.failure("metadata", &shown, place, "", &output);
                Some((Trouble::Diagnostic, report))
            }
        };
        let fresh = match (Self::regular(&inner.join(Self::LOCK)), failure.clone()) {
            (Ok(fresh), _) => fresh,
            (Err(_), Some(failure)) => return Err(failure),
            (Err(error), None) => return Err(unwritten(error)),
        };
        if Some(fresh.as_slice()) == stale {
            return failure.map_or(Ok(None), Err);
        }
        if !sure || failure.is_some() {
            match (writable(), failure.clone()) {
                (Ok(()), _) => {}
                (Err(_), Some(failure)) => return Err(failure),
                (Err(refusal), None) => return Err(refusal),
            }
        }
        if Self::regular(&lock).ok().as_deref() != stale {
            return failure.map_or_else(|| Ok(self.inputs()), Err);
        }
        let beside = root.join(format!(
            ".{}.rusterpret-{}-{serial}",
            Self::LOCK,
            std::process::id()
        ));
        let laid = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&beside)
            .and_then(|mut file| {
                file.write_all(&fresh)?;
                file.sync_all()
            })
            .and_then(|()| fs::rename(&beside, &lock));
        if let Err(error) = laid {
            let _ = fs::remove_file(&beside);
            return Err(unwritten(error));
        }
        self.journal.note(format!(
            "rusterpret: wrote {} anew, as cargo run does, because it {}",
            lock.display(),
            match stale {
                Some(_) => "did not fit Cargo.toml",
                None => "was missing",
            }
        ));
        failure.map_or_else(|| Ok(self.inputs()), Err)
    }

    fn claimed(message: &str, inner: &Path) -> Option<String> {
        let rest = &message[message.find(Self::WORKSPACE)? + Self::WORKSPACE.len()..];
        let manifest = Path::new(&rest[..rest.find('`')?]);
        let folder = manifest.parent()?;
        (folder != inner && inner.starts_with(folder)).then(|| folder.display().to_string())
    }

    fn claim(&self, workspace: String) -> String {
        let above = match self.bare {
            true => String::from("a folder above the cache folder"),
            false => workspace,
        };
        Self::refusal(&[format!(
            "a Cargo.toml in {above} takes the copy of the project in the cache folder for a member of its workspace, and cargo would prepare the project by the settings of that workspace. Set RUSTERPRET_CACHE to a folder outside every Cargo project"
        )])
    }

    fn above(&self, inner: &Path, report: &mut String) {
        let above = inner
            .ancestors()
            .skip(1)
            .map(|folder| folder.join(Self::MANIFEST))
            .find(|manifest| manifest.is_file());
        if let Some(above) = above {
            let _ = write!(
                report,
                "\nrusterpret: the private copy of Cargo.toml lies in the cache folder, below {}, and cargo may take the copy as a member of that workspace. Set RUSTERPRET_CACHE to a folder outside every Cargo project.\n",
                match self.bare {
                    true => String::from("a Cargo.toml in a folder above the cache folder"),
                    false => above.display().to_string(),
                }
            );
        }
    }

    fn build(&self, inputs: &Inputs, serial: u64) -> Built {
        let Some(root) = self.root.as_ref() else {
            return Built::plain();
        };
        let mark = inputs.mark;
        let failed = |trouble: Trouble, report: String| Built::failed(mark, trouble, report);
        let manifest = root.join(Self::MANIFEST);
        let shown = manifest.display().to_string();
        let seeds: Vec<(PathBuf, Vec<u8>)> = self
            .watched
            .iter()
            .filter_map(|path| Some((path.clone(), Self::regular(path).ok()?)))
            .collect();
        let reach = self.reached(root, &seeds);
        let mut odd = self.odd(root);
        if self.bare {
            odd.extend(self.linked_configurations(root));
        }
        if odd.is_empty() {
            odd = reach.findings.clone();
        }
        if !odd.is_empty() {
            return failed(Trouble::Unsupported, Self::refusal(&odd));
        }
        if !reach.cycle.is_empty() {
            return failed(
                Trouble::Diagnostic,
                format!("rusterpret: {}. {}\n", reach.cycle.join(".\n"), Self::AGAIN),
            );
        }
        if inputs.sort == Self::UNREAD_FILE {
            return failed(
                Trouble::Diagnostic,
                format!(
                    "rusterpret: {} cannot be read, so cargo cannot read it either: Permission denied. {}\n",
                    root.join(Self::LOCK).display(),
                    Self::AGAIN
                ),
            );
        }
        if inputs.sort == Self::FOLDER {
            return failed(
                Trouble::Diagnostic,
                format!(
                    "rusterpret: {} is a folder and no file, so cargo cannot read it: Is a directory. {}\n",
                    root.join(Self::LOCK).display(),
                    Self::AGAIN
                ),
            );
        }
        let place = self.place(root);
        self.unwrap(false);
        let _calls = Scratch(self.calls(&place, serial));
        if let Err((trouble, report)) = self.frozen(root, &place, serial, &reach.files) {
            return failed(trouble, report);
        }
        let settings = match self.table(root, &place, serial) {
            Ok(settings) => settings,
            Err((trouble, report)) => return failed(trouble, report),
        };
        let named = settings
            .get("build")
            .and_then(|build| build.get("rustc-workspace-wrapper"))
            .is_some_and(|wrapper| !matches!(wrapper, Json::Null));
        self.unwrap(!named && std::env::var_os(Self::UNWRAPPED).is_none());
        let mut flagged = reach.unread.clone();
        if flagged.is_empty() {
            flagged = self.flagged(&settings);
        }
        if flagged.is_empty() {
            flagged = self.sourced(&settings, root, &reach.files);
        }
        if !flagged.is_empty() {
            return failed(Trouble::Unsupported, Self::refusal(&flagged));
        }
        *self
            .rustflags
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = self.effective(&settings);
        if self.bare
            && let Err((trouble, report)) = Self::configured(&settings)
        {
            return failed(trouble, report);
        }
        let (traced, noticed) = self.traced(root, &place, inputs, serial);
        let mark = self.noticing(&noticed, serial).unwrap_or(mark);
        let failed = |trouble: Trouble, report: String| Built::failed(mark, trouble, report);
        let (copy, named, hollow) = match traced {
            Ok(traced) => traced,
            Err((trouble, report)) => return failed(trouble, report),
        };
        let Some(lock) = &inputs.lock else {
            let fresh = match self.relocked(root, &place, &copy, None, true, serial) {
                Ok(Some(fresh)) if fresh.mark != mark => fresh,
                Ok(_) => {
                    return failed(
                        Trouble::Diagnostic,
                        format!(
                            "rusterpret: {shown} has no {} beside it, and none was written. {}\n",
                            Self::LOCK,
                            Self::AGAIN
                        ),
                    );
                }
                Err((Trouble::Unsupported, report)) => {
                    return failed(Trouble::Unsupported, report);
                }
                Err((trouble, report)) if root.join(Self::LOCK).is_file() => {
                    return failed(trouble, report);
                }
                Err((trouble, report)) => {
                    return failed(
                        trouble,
                        format!(
                            "rusterpret: {shown} has no {} beside it, and it cannot be written as cargo run writes it without the network. Run cargo generate-lockfile or cargo build once in {}.\n\n{report}",
                            Self::LOCK,
                            root.display()
                        ),
                    );
                }
            };
            drop(copy);
            return self.rebuilt(&fresh, serial);
        };
        let seen = match self.metadata(root, &place, &manifest, serial) {
            Ok(seen) => seen,
            Err((trouble, report)) if report.contains(Self::STALE) => {
                let fresh =
                    match self.relocked(root, &place, &copy, Some(lock.as_slice()), true, serial) {
                        Ok(Some(fresh)) if fresh.mark != mark => fresh,
                        Ok(_) => return failed(trouble, report),
                        Err((trouble, report)) => return failed(trouble, report),
                    };
                drop(copy);
                return self.rebuilt(&fresh, serial);
            }
            Err((trouble, report)) => return failed(trouble, report),
        };
        if Self::spare(lock, &seen) {
            match self.relocked(root, &place, &copy, Some(lock.as_slice()), false, serial) {
                Ok(Some(fresh)) if fresh.mark != mark => {
                    drop(copy);
                    return self.rebuilt(&fresh, serial);
                }
                Ok(_) => {}
                Err((trouble, report)) => return failed(trouble, report),
            }
        }
        drop(copy);
        let real = match Graph::read(&seen, root, root, self.bare) {
            Ok(real) => real,
            Err(findings) => return failed(Trouble::Unsupported, Self::refusal(&findings)),
        };
        let ground = fs::canonicalize(root).unwrap_or_else(|_| root.clone());
        let unbuilt: Vec<PathBuf> = named
            .into_iter()
            .filter(|folder| !folder.as_os_str().is_empty())
            .filter(|folder| {
                real.owned
                    .iter()
                    .chain(&real.spare)
                    .all(|own| own.relative != *folder)
            })
            .collect();
        let mark = self
            .owning(&real, &ground, &unbuilt, serial)
            .unwrap_or(mark);
        let failed = |trouble: Trouble, report: String| Built::failed(mark, trouble, report);
        let mut files: Vec<(PathBuf, Vec<u8>)> = vec![
            (PathBuf::from(Self::MANIFEST), inputs.manifest.clone()),
            (PathBuf::from(Self::LOCK), lock.clone()),
            (PathBuf::from(Self::STAND_IN), Vec::new()),
        ];
        for own in real.owned.iter().chain(&real.spare) {
            let mut bytes = Vec::new();
            let read = Files::bound(&ground, &own.manifest)
                .and_then(|mut file| file.read_to_end(&mut bytes));
            if let Err(error) = read {
                return failed(
                    Trouble::Diagnostic,
                    format!(
                        "rusterpret: the manifest of the local library {} cannot be read: {error}. {}\n",
                        own.relative.display(),
                        Self::AGAIN
                    ),
                );
            }
            files.push((own.relative.join(Self::MANIFEST), bytes));
            for target in &own.targets {
                files.push((own.relative.join(target), Vec::new()));
            }
        }
        for folder in &unbuilt {
            let mut bytes = Vec::new();
            let read = Files::bound(&ground, &ground.join(folder).join(Self::MANIFEST))
                .and_then(|mut file| file.read_to_end(&mut bytes));
            if let Err(error) = read {
                return failed(
                    Trouble::Diagnostic,
                    format!(
                        "rusterpret: the manifest of the local library {} cannot be read: {error}. {}\n",
                        folder.display(),
                        Self::AGAIN
                    ),
                );
            }
            files.push((folder.join(Self::MANIFEST), bytes));
            files.push((folder.join(Self::STAND_IN), Vec::new()));
        }
        let scratch = Scratch(self.copy(&place, serial));
        let laying: Vec<(&Path, &[u8])> = files
            .iter()
            .map(|(path, bytes)| (path.as_path(), bytes.as_slice()))
            .collect();
        let laid = scratch.lay(&laying).and_then(|()| {
            hollow.iter().try_for_each(|(inner, folder)| match folder {
                true => scratch.hollow(inner),
                false => scratch.lay(&[(inner.as_path(), &[])]),
            })
        });
        let inner = match laid.and_then(|()| fs::canonicalize(&scratch.0)) {
            Ok(inner) => inner,
            Err(error) => {
                return failed(
                    Trouble::Compiler,
                    format!("rusterpret: the copy of {shown} for cargo cannot be written: {error}"),
                );
            }
        };
        let rewritten = files
            .iter()
            .filter(|(path, _)| path.file_name() == Some(std::ffi::OsStr::new(Self::MANIFEST)))
            .map(|(path, bytes)| (path.clone(), self.moved(bytes, &[&ground, root], &inner)))
            .collect::<Vec<(PathBuf, Vec<u8>)>>();
        let relaid: Vec<(&Path, &[u8])> = rewritten
            .iter()
            .map(|(path, bytes)| (path.as_path(), bytes.as_slice()))
            .collect();
        if let Err(error) = scratch.lay(&relaid) {
            return failed(
                Trouble::Compiler,
                format!("rusterpret: the copy of {shown} for cargo cannot be written: {error}"),
            );
        }
        let copied = inner.join(Self::MANIFEST);
        let metadata = match self.metadata(root, &place, &copied, serial) {
            Ok(metadata) => metadata,
            Err((trouble, mut report)) => {
                self.above(&inner, &mut report);
                return failed(trouble, report);
            }
        };
        let graph = match Graph::read(&metadata, &inner, root, self.bare) {
            Ok(graph) => graph,
            Err(findings) => return failed(Trouble::Unsupported, Self::refusal(&findings)),
        };
        let page = match Graph::page(&metadata, &inner) {
            Ok(page) => page,
            Err(finding) => return failed(Trouble::Unsupported, Self::refusal(&[finding])),
        };
        if page.library != Path::new(Self::STAND_IN)
            && let Err(error) = scratch.lay(&[(page.library.as_path(), &[][..])])
        {
            return failed(
                Trouble::Compiler,
                format!("rusterpret: the copy of {shown} for cargo cannot be written: {error}"),
            );
        }
        let copied = copied.display().to_string();
        let profiles = match self.units(root, &place, &copied, &graph, &page.id, serial) {
            Ok(plan) => Self::profiles(&plan, &page.id),
            Err((trouble, report)) => return failed(trouble, report),
        };
        let shared = !profiles.is_empty();
        if shared && Library::target() != Library::HOST {
            let finding = String::from(
                "a package of the project has other overflow checks than the page while the page is analysed for another target, which this version does not follow per instance yet",
            );
            return failed(Trouble::Unsupported, Self::refusal(&[finding]));
        }
        *self.shared.lock().unwrap_or_else(PoisonError::into_inner) = shared;
        let folders: Vec<[PathBuf; 2]> = std::iter::once([inner.clone(), inner.clone()])
            .chain(
                graph
                    .owned
                    .iter()
                    .map(|own| [inner.join(&own.relative), ground.join(&own.relative)]),
            )
            .collect();
        let own: Vec<&str> = std::iter::once(page.id.as_str())
            .chain(graph.owned.iter().map(|own| own.id.as_str()))
            .collect();
        let mut checked = match self.checked(
            root,
            &place,
            &copied,
            &shown,
            (&page.id, &graph.beside),
            serial,
        ) {
            Ok(checked) => checked,
            Err((trouble, report)) => return failed(trouble, report),
        };
        if !folders
            .iter()
            .all(|places| places.iter().any(|folder| checked.recorded(folder)))
        {
            checked.cleared(&own, &place);
            checked = match self.checked(
                root,
                &place,
                &copied,
                &shown,
                (&page.id, &graph.beside),
                serial,
            ) {
                Ok(checked) => checked,
                Err((trouble, report)) => return failed(trouble, report),
            };
        }
        let _ = fs::remove_file(self.calls(&place, serial).join(Frozen::FILE));
        Gate::unsnapshotted(root);
        let mut sources = Vec::new();
        for own in &graph.owned {
            let Some(origin) = real
                .owned
                .iter()
                .find(|found| found.relative == own.relative)
            else {
                return failed(
                    Trouble::Compiler,
                    String::from(
                        "rusterpret: the copy for cargo names a local library that the project does not.",
                    ),
                );
            };
            let placed = checked
                .artifacts
                .iter()
                .find(|(id, _)| *id == own.id)
                .map(|(_, file)| file.clone())
                .unwrap_or_default();
            sources.push((
                placed,
                origin.relative.join(&origin.library).display().to_string(),
            ));
        }
        let recorded = |places: &[PathBuf; 2]| {
            let mut found = checked
                .of(&places[0])
                .chain(checked.of(&places[1]).filter(|_| places[0] != places[1]));
            match (found.next(), found.next()) {
                (Some(record), None) => Ok(record),
                (None, _) => Err((
                    Trouble::Compiler,
                    String::from(
                        "rusterpret: cargo did not start the compiler for a package of the project in this run, so its settings are not known.",
                    ),
                )),
                (Some(_), Some(_)) => Err((
                    Trouble::Compiler,
                    String::from(
                        "rusterpret: cargo started the compiler more than once for a package of the project, and this version expects one library of each.",
                    ),
                )),
            }
        };
        let (from, to) = (inner.display().to_string(), root.display().to_string());
        let paged = recorded(&folders[0])
            .and_then(|record| Taken::of(record, &sources, &self.library, (&from, &to)));
        let (edition, options, environment) = match paged {
            Ok(taken) => (taken.edition.clone(), taken.paged(), taken.environment),
            Err((trouble, report)) => return failed(trouble, report),
        };
        let mut unordered = Vec::new();
        for ((own, (_, source)), places) in graph.owned.iter().zip(&sources).zip(&folders[1..]) {
            let taken = recorded(places)
                .and_then(|record| Taken::of(record, &sources, &self.library, (&from, &to)));
            match taken {
                Ok(taken) => unordered.push(Local {
                    name: own.name.clone(),
                    path: own.relative.display().to_string(),
                    source: source.clone(),
                    crate_name: taken.crate_name.clone(),
                    arguments: taken.crafted(shared),
                    uses: taken.uses,
                    environment: taken.environment,
                }),
                Err((trouble, report)) => return failed(trouble, report),
            }
        }
        let mut locals: Vec<Local> = Vec::new();
        while !unordered.is_empty() {
            let Some(ready) = unordered.iter().position(|local| {
                local
                    .uses
                    .iter()
                    .all(|used| locals.iter().any(|placed| placed.source == used.source))
            }) else {
                return failed(
                    Trouble::Compiler,
                    String::from(
                        "rusterpret: the local libraries use each other in a circle, which cargo does not plan.",
                    ),
                );
            };
            locals.push(unordered.remove(ready));
        }
        checked.cleared(&own, &place);
        let shown_page = options
            .iter()
            .map(|argument| match self.bare {
                true => self.argued(&place, argument),
                false => argument.clone(),
            })
            .collect();
        let shown_arguments = locals
            .iter()
            .map(|local| {
                local
                    .arguments
                    .iter()
                    .map(|argument| match self.bare {
                        true => self.argued(&place, argument),
                        false => argument.clone(),
                    })
                    .collect()
            })
            .collect();
        Built {
            mark,
            edition,
            options,
            shipped: graph.shipped,
            packages: graph.packages,
            locals,
            shown: shown_arguments,
            page: shown_page,
            named: Graph::named(&metadata, &inner, root),
            found: Graph::found(&metadata, &inner, &inputs.manifest),
            environment,
            written: Vec::new(),
            trouble: None,
            profiles,
        }
    }

    fn noticing(&self, noticed: &Noticed, serial: u64) -> Option<u64> {
        let mut yard = self.yard.lock().unwrap_or_else(PoisonError::into_inner);
        {
            let mut held = self.noticed.lock().unwrap_or_else(PoisonError::into_inner);
            if held.none() && noticed.none() {
                return None;
            }
            *held = noticed.clone();
        }
        let mark = self.mark()?;
        if let Some(running) = yard
            .running
            .as_mut()
            .filter(|running| running.serial == serial)
        {
            running.mark = mark;
        }
        Some(mark)
    }

    fn owning(&self, real: &Graph, ground: &Path, unbuilt: &[PathBuf], serial: u64) -> Option<u64> {
        let mut yard = self.yard.lock().unwrap_or_else(PoisonError::into_inner);
        let noticed = self
            .noticed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        *self.owned.lock().unwrap_or_else(PoisonError::into_inner) = real
            .owned
            .iter()
            .map(|own| own.manifest.clone())
            .chain(
                real.spare
                    .iter()
                    .map(|own| own.manifest.clone())
                    .chain(
                        unbuilt
                            .iter()
                            .map(|folder| ground.join(folder).join(Self::MANIFEST)),
                    )
                    .filter(|manifest| !noticed.held.contains(manifest)),
            )
            .collect();
        let mark = self.mark()?;
        if let Some(running) = yard
            .running
            .as_mut()
            .filter(|running| running.serial == serial)
        {
            running.mark = mark;
        }
        Some(mark)
    }
}

struct Observed {
    artifacts: Vec<(String, String)>,
    records: Vec<Record>,
}

impl Observed {
    const UNITS: &'static str = "build";
    const OUTPUT: &'static str = "out";

    fn of(&self, folder: &Path) -> std::vec::IntoIter<&Record> {
        use std::os::unix::fs::MetadataExt;
        let wanted = format!("{}={}", Taken::PLACED, folder.display());
        let exact: Vec<&Record> = self
            .records
            .iter()
            .filter(|record| record.environment.contains(&wanted))
            .collect();
        if !exact.is_empty() {
            return exact.into_iter();
        }
        let start = format!("{}=", Taken::PLACED);
        let real = |path: &Path| path.parent().and_then(|above| fs::canonicalize(above).ok());
        let own = fs::metadata(folder)
            .ok()
            .map(|found| (found.dev(), found.ino()));
        let above = real(folder);
        let respelled: Vec<&Record> = self
            .records
            .iter()
            .filter(|record| {
                record
                    .environment
                    .iter()
                    .filter_map(|entry| entry.strip_prefix(&start))
                    .any(|placed| {
                        let spelled = Path::new(placed);
                        own.is_some()
                            && real(spelled) == above
                            && fs::symlink_metadata(spelled)
                                .ok()
                                .filter(fs::Metadata::is_dir)
                                .map(|found| (found.dev(), found.ino()))
                                == own
                    })
            })
            .collect();
        respelled.into_iter()
    }

    fn recorded(&self, folder: &Path) -> bool {
        self.of(folder).next().is_some()
    }

    fn cleared(&self, own: &[&str], place: &Path) {
        for (_, file) in self
            .artifacts
            .iter()
            .filter(|(id, _)| own.contains(&id.as_str()))
        {
            let output = Path::new(file).parent();
            let unit = output.and_then(Path::parent);
            let units = unit.and_then(Path::parent).and_then(Path::parent);
            let known = output.and_then(Path::file_name) == Some(Self::OUTPUT.as_ref())
                && units.and_then(Path::file_name) == Some(Self::UNITS.as_ref());
            if let Some(unit) = unit.filter(|unit| known && unit.starts_with(place)) {
                let _ = fs::remove_dir_all(unit);
            }
        }
    }
}

struct Taken {
    crate_name: String,
    edition: String,
    settings: Vec<Setting>,
    uses: Vec<Use>,
    environment: Vec<String>,
    library: String,
    incremental: bool,
}

impl Taken {
    const PLACED: &'static str = "CARGO_MANIFEST_DIR";
    const INCREMENTAL: &'static str = "-Cincremental";
    const ABORTING: &'static str =
        "the settings of the compiler ask for panic = \"abort\", which is not supported yet";
    const PROFILED: [&'static str; 3] = ["opt-level", "debug-assertions", "overflow-checks"];
    const OFF: [&'static str; 5] = ["off", "no", "n", "false", "0"];

    fn of(
        record: &Record,
        placed: &[(String, String)],
        library: &Path,
        moved: (&str, &str),
    ) -> Result<Taken, (Trouble, String)> {
        let unread = |name: String| {
            let report = format!(
                "rusterpret: cargo started the compiler with {name}, which this version cannot read."
            );
            (Trouble::Compiler, report)
        };
        let (read, _) = Setting::read(&record.arguments).map_err(unread)?;
        let mut taken = Taken {
            crate_name: String::new(),
            edition: String::from(Job::EDITION),
            settings: Vec::new(),
            uses: Vec::new(),
            environment: record
                .environment
                .iter()
                .map(|entry| Self::moved(entry, moved))
                .collect(),
            library: library.display().to_string(),
            incremental: record
                .arguments
                .iter()
                .any(|word| word.starts_with("incremental=") || word.starts_with("-Cincremental=")),
        };
        for setting in read {
            let value = setting.value.clone().unwrap_or_default();
            match (setting.standing(false), setting.name.as_str()) {
                (Standing::Refused, _) => return Err(unread(setting.shown())),
                (Standing::Quiet, _) => {}
                (Standing::Taken, "--crate-name") => taken.crate_name = value,
                (Standing::Taken, "--edition") => taken.edition = value,
                (Standing::Taken, "--codegen") if value == "panic=abort" => {
                    let findings = [String::from(Self::ABORTING)];
                    return Err((Trouble::Unsupported, Crates::refusal(&findings)));
                }
                (Standing::Taken, "--extern") => {
                    let (name, file) = value.split_once('=').unwrap_or((value.as_str(), ""));
                    let name = name.rsplit(':').next().unwrap_or(name);
                    match placed.iter().find(|(found, _)| found == file) {
                        Some((_, source)) if !file.is_empty() => taken.uses.push(Use {
                            name: name.to_owned(),
                            source: source.clone(),
                        }),
                        _ => taken.settings.push(setting),
                    }
                }
                (Standing::Taken, _) => taken.settings.push(setting),
            }
        }
        Ok(taken)
    }

    fn moved(entry: &str, (from, to): (&str, &str)) -> String {
        let Some((name, value)) = entry.split_once('=') else {
            return entry.to_owned();
        };
        match value.strip_prefix(from) {
            Some(rest) if rest.is_empty() || rest.starts_with('/') => format!("{name}={to}{rest}"),
            _ => entry.to_owned(),
        }
    }

    fn profiled(setting: &Setting) -> bool {
        setting.name == "-O"
            || (setting.name == "--codegen" && Self::PROFILED.contains(&setting.key().as_str()))
    }

    fn stated(&self, key: &str) -> Option<&str> {
        self.settings
            .iter()
            .rev()
            .filter(|setting| setting.name == "--codegen" && setting.key() == key)
            .map(|setting| {
                let value = setting.value.as_deref().unwrap_or_default();
                value.split_once('=').map_or("on", |(_, state)| state)
            })
            .next()
    }

    fn paged(&self) -> Vec<String> {
        let unoptimized = !self.settings.iter().any(|setting| setting.name == "-O")
            && self.stated("opt-level").is_none_or(|level| level == "0");
        let on = |state: &str| !Self::OFF.contains(&state);
        let asserting = self.stated("debug-assertions").map_or(unoptimized, on);
        let checking = self.stated("overflow-checks").map_or(asserting, on);
        let mut options: Vec<String> = self
            .settings
            .iter()
            .filter(|setting| !Self::profiled(setting) && setting.name != "--crate-type")
            .flat_map(|setting| setting.words.iter().cloned())
            .collect();
        for (name, state) in [
            ("debug-assertions", asserting),
            ("overflow-checks", checking),
        ] {
            let state = if state { "on" } else { "off" };
            options.extend([String::from("-C"), format!("{name}={state}")]);
        }
        options
    }

    fn crafted(&self, shared: bool) -> Vec<String> {
        let mut arguments = vec![
            String::from("--crate-name"),
            self.crate_name.clone(),
            format!("--edition={}", self.edition),
        ];
        arguments.extend(
            self.settings
                .iter()
                .flat_map(|setting| setting.words.iter().cloned()),
        );
        arguments.extend(
            [
                "--emit=dep-info,metadata",
                "-C",
                "embed-bitcode=no",
                "--target",
                &Library::target(),
                "-Zalways-encode-mir",
                "--sysroot",
                &self.library,
            ]
            .map(String::from),
        );
        if shared {
            arguments.push(String::from(Shim::LISTED));
            if self.incremental {
                arguments.push(String::from(Self::INCREMENTAL));
            }
        }
        arguments
    }
}

struct Script {
    file: PathBuf,
    name: String,
    root: PathBuf,
    hidden: Option<String>,
}

impl Script {
    fn border(&self) -> &Path {
        match self.root.as_os_str().is_empty() {
            true => self.file.parent().unwrap_or(Path::new("")),
            false => &self.root,
        }
    }
}

enum Page {
    Script(Script),
    File(PathBuf),
    Moved(String),
    Missing(String),
}

impl Page {
    fn answer(self, path: &str, folder: &Path) -> Result<Response, Script> {
        match self {
            Page::Script(script) => Err(script),
            Page::File(file) => Ok(
                match Files::bound(folder, &file)
                    .and_then(|opened| opened.metadata().map(|data| (opened, data)))
                {
                    Ok((opened, data)) if data.is_file() => {
                        Response::open(MediaType::of(&file), opened, data.len())
                    }
                    _ => Response::text(Status::NotFound, format!("Not found: {path}")),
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
    given: PathBuf,
}

impl Site {
    fn open(target: &str) -> Option<Site> {
        let path = Path::new(target);
        let root = fs::canonicalize(path).ok()?;
        let given = Self::logical(path, &root);
        if root.is_dir() {
            return Some(Site {
                root,
                single: None,
                given,
            });
        }
        (root.is_file() && path.extension().is_some_and(|extension| extension == "rs")).then(|| {
            Site {
                root,
                single: Some(target.to_owned()),
                given,
            }
        })
    }

    fn logical(path: &Path, root: &Path) -> PathBuf {
        use std::os::unix::fs::MetadataExt;
        let same = |one: &Path, other: &Path| {
            let mark = |path: &Path| {
                fs::metadata(path)
                    .ok()
                    .map(|found| (found.dev(), found.ino()))
            };
            mark(one).is_some() && mark(one) == mark(other)
        };
        let here = std::env::var_os("PWD")
            .map(PathBuf::from)
            .filter(|here| here.is_absolute() && same(here, Path::new(".")))
            .or_else(|| std::env::current_dir().ok());
        let joined = match (path.is_absolute(), here) {
            (true, _) => path.to_path_buf(),
            (false, Some(here)) => here.join(path),
            (false, None) => return root.to_path_buf(),
        };
        let mut logical = PathBuf::new();
        for part in joined.components() {
            match part {
                std::path::Component::CurDir => {}
                std::path::Component::ParentDir => {
                    logical.pop();
                }
                other => logical.push(other),
            }
        }
        match same(&logical, root) {
            true => logical,
            false => root.to_path_buf(),
        }
    }

    fn label(&self) -> String {
        self.single
            .clone()
            .unwrap_or_else(|| self.root.display().to_string())
    }

    fn own(&self) -> Option<String> {
        let name = self.single.as_ref().and(self.root.file_name())?;
        Some(name.to_string_lossy().into_owned())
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
            .any(|part| Dot::leads(part.as_bytes()) || part.contains(['\\', '\0']))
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
            if !last.contains('.')
                && let Page::Script(script) = self.entry(&relative, path)
            {
                return Page::Script(Script {
                    hidden: Some(relative.display().to_string()),
                    ..script
                });
            }
            return Self::file(file, path);
        }
        let folder = format!("/{}/", path.trim_start_matches('/'));
        match self.entry(&relative, path) {
            Page::Missing(message) => {
                match self.root.join(&relative).is_dir() && self.listed(&relative) {
                    true if query.is_empty() => Page::Moved(folder),
                    true => Page::Moved(format!("{folder}?{query}")),
                    false if last.contains('.') => missing(),
                    false => Page::Missing(message),
                }
            }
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

    fn denied(file: &str) -> Refusal {
        Refusal::Denied(format!("{file} is not a file this server may touch"))
    }

    fn named(&self, file: &str) -> Result<PathBuf, Refusal> {
        if let Some(own) = self.own() {
            return (own == file)
                .then(|| self.root.clone())
                .ok_or_else(|| Self::denied(file));
        }
        let segments: Vec<&str> = file.split('/').collect();
        let plain = segments.iter().all(|part| {
            !part.is_empty()
                && !Dot::leads(part.as_bytes())
                && !part
                    .chars()
                    .any(|character| character.is_control() || character == '\\')
        });
        plain
            .then(|| self.root.join(segments.iter().collect::<PathBuf>()))
            .ok_or_else(|| Self::denied(file))
    }

    fn holds(reach: &Path, path: &Path) -> bool {
        let mut existing = path;
        while fs::symlink_metadata(existing).is_err() {
            match existing.parent() {
                Some(parent) => existing = parent,
                None => return false,
            }
        }
        let Ok(real) = fs::canonicalize(existing) else {
            return false;
        };
        let rest = path.strip_prefix(existing).unwrap_or(Path::new(""));
        real.strip_prefix(reach).is_ok_and(|inner| {
            inner.components().chain(rest.components()).all(|component| {
                matches!(component, std::path::Component::Normal(part) if !Dot::leads(part.as_encoded_bytes()))
            })
        })
    }

    fn folder(&self) -> &Path {
        match self.single {
            Some(_) => self.root.parent().unwrap_or(&self.root),
            None => &self.root,
        }
    }

    fn inside(&self, relative: &Path) -> Option<PathBuf> {
        let file = fs::canonicalize(self.root.join(relative)).ok()?;
        let reached = file.strip_prefix(&self.root).ok()?;
        let visible = reached.components().all(
            |component| matches!(component, std::path::Component::Normal(part) if !Dot::leads(part.as_encoded_bytes())),
        );
        (visible && file.is_file() && self.spelled(relative, reached)).then_some(file)
    }

    fn spelled(&self, relative: &Path, reached: &Path) -> bool {
        (reached == relative && !self.folds(relative)) || self.listed(relative)
    }

    fn folds(&self, relative: &Path) -> bool {
        if cfg!(target_os = "macos") {
            return false;
        }
        let mut folder = self.root.clone();
        relative.components().any(|component| {
            let name = component.as_os_str().to_string_lossy();
            let turned: String = name
                .chars()
                .map(|character| match character.is_ascii_lowercase() {
                    true => character.to_ascii_uppercase(),
                    false => character.to_ascii_lowercase(),
                })
                .collect();
            let folded = turned == name || fs::symlink_metadata(folder.join(&turned)).is_ok();
            folder.push(component);
            folded
        })
    }

    fn listed(&self, relative: &Path) -> bool {
        let mut folder = self.root.clone();
        relative.components().all(|component| {
            let name = component.as_os_str();
            let found = fs::read_dir(&folder)
                .is_ok_and(|entries| entries.flatten().any(|entry| entry.file_name() == name));
            folder.push(name);
            found
        })
    }
}

struct MediaType;

impl MediaType {
    const TEXT: &'static str = "text/plain; charset=utf-8";
    const HTML: &'static str = "text/html; charset=utf-8";
    const JSON: &'static str = "application/json";

    const NAMED: [&'static str; 21] = [
        "html",
        "css",
        "js",
        "json",
        "webmanifest",
        "txt",
        "xml",
        "svg",
        "png",
        "jpg",
        "gif",
        "webp",
        "avif",
        "ico",
        "wasm",
        "woff",
        "woff2",
        "pdf",
        "mp4",
        "webm",
        "mp3",
    ];

    fn named(media: &str) -> Option<&'static str> {
        Self::NAMED
            .iter()
            .map(|extension| Self::of(Path::new(extension).with_extension(extension).as_path()))
            .find(|known| *known == media)
    }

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
    Accepted,
    Unauthorized,
    Forbidden,
    PayloadTooLarge,
    UnsupportedMediaType,
    Page(u8),
}

impl Status {
    const PAGE: [&'static str; 17] = [
        "200 OK",
        "201 Created",
        "202 Accepted",
        "301 Moved Permanently",
        "302 Found",
        "303 See Other",
        "307 Temporary Redirect",
        "308 Permanent Redirect",
        "400 Bad Request",
        "403 Forbidden",
        "404 Not Found",
        "409 Conflict",
        "410 Gone",
        "422 Unprocessable Content",
        "429 Too Many Requests",
        "500 Internal Server Error",
        "503 Service Unavailable",
    ];

    fn page(code: u16) -> Option<Status> {
        let code = code.to_string();
        Self::PAGE
            .iter()
            .position(|line| line.split(' ').next() == Some(code.as_str()))
            .map(|index| Status::Page(index as u8))
    }

    fn pages() -> String {
        let codes: Vec<&str> = Self::PAGE
            .iter()
            .filter_map(|line| line.split(' ').next())
            .collect();
        codes.join(", ")
    }

    fn line(self) -> &'static str {
        match self {
            Status::Page(index) => Self::PAGE[usize::from(index)],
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
            Status::Accepted => "202 Accepted",
            Status::Unauthorized => "401 Unauthorized",
            Status::Forbidden => "403 Forbidden",
            Status::PayloadTooLarge => "413 Content Too Large",
            Status::UnsupportedMediaType => "415 Unsupported Media Type",
        }
    }

    fn number(self) -> u16 {
        self.line()
            .split(' ')
            .next()
            .and_then(|number| number.parse().ok())
            .unwrap_or(500)
    }

    fn of(code: u16) -> Option<Status> {
        let fixed = [
            Status::MethodNotAllowed,
            Status::RequestTimeout,
            Status::HeaderTooLarge,
            Status::NotImplemented,
            Status::Unauthorized,
            Status::PayloadTooLarge,
            Status::UnsupportedMediaType,
        ];
        Self::page(code).or_else(|| fixed.into_iter().find(|status| status.number() == code))
    }
}

#[derive(Default)]
struct Aside {
    notices: Option<(Option<u64>, Arc<Notices>)>,
    mistake: Option<Mistake>,
}

impl Aside {
    fn noticed(&self) -> Option<&(Option<u64>, Arc<Notices>)> {
        self.notices.as_ref()
    }
}

struct Response {
    status: Status,
    media: &'static str,
    body: Vec<u8>,
    stream: Option<(fs::File, u64)>,
    headers: Vec<(&'static str, String)>,
    printed: Vec<u8>,
    aside: Option<Box<Aside>>,
}

impl Response {
    const FIXED_HEADERS: &'static str = "Cache-Control: no-store\r\n\
        X-Content-Type-Options: nosniff\r\n\
        Referrer-Policy: no-referrer\r\n\
        Connection: close\r\n";
    const PAGE_POLICY: &'static str = "default-src 'self'; frame-ancestors 'none'";
    const STRICT_POLICY: &'static str = "default-src 'none'; frame-ancestors 'none'";
    const POLICY: &'static str = "Content-Security-Policy";

    fn text(status: Status, body: impl Into<String>) -> Response {
        Response {
            status,
            media: MediaType::TEXT,
            body: body.into().into_bytes(),
            stream: None,
            headers: Vec::new(),
            printed: Vec::new(),
            aside: None,
        }
    }

    fn file(media: &'static str, body: Vec<u8>) -> Response {
        Response {
            status: Status::Ok,
            media,
            body,
            stream: None,
            headers: Vec::new(),
            printed: Vec::new(),
            aside: None,
        }
    }

    fn json(status: Status, value: &Json) -> Response {
        Response {
            status,
            ..Response::file(MediaType::JSON, value.render().into_bytes())
        }
    }

    fn status(mut self, status: Status) -> Response {
        self.status = status;
        self
    }

    fn printing(mut self, printed: &[u8]) -> Response {
        self.printed = printed.to_vec();
        self
    }

    fn open(media: &'static str, file: fs::File, length: u64) -> Response {
        Response {
            status: Status::Ok,
            media,
            body: Vec::new(),
            stream: Some((file, length)),
            headers: Vec::new(),
            printed: Vec::new(),
            aside: None,
        }
    }

    fn policy(&self) -> &str {
        let own = self.headers.iter().find(|(name, _)| *name == Self::POLICY);
        match own {
            Some((_, policy)) => policy,
            None if self.media == MediaType::HTML => Self::PAGE_POLICY,
            None => Self::STRICT_POLICY,
        }
    }

    fn guarded(self, policy: impl Into<String>) -> Response {
        self.header(Self::POLICY, policy)
    }

    fn sent(&self) -> impl Iterator<Item = &(&'static str, String)> {
        self.headers
            .iter()
            .filter(|(name, _)| *name != Self::POLICY)
    }

    fn mistaken(mut self, mistake: Mistake) -> Response {
        self = self.header(Mistake::HEADER, mistake.kind);
        self.aside.get_or_insert_default().mistake = Some(mistake);
        self
    }

    fn noticed(mut self, version: Option<u64>, notices: Arc<Notices>) -> Response {
        self.aside.get_or_insert_default().notices = Some((version, notices));
        self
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
        for (name, value) in self.sent() {
            let _ = write!(summary, " {name}={value}");
        }
        summary
    }

    fn head(&self) -> String {
        let mut head = format!(
            "HTTP/1.1 {}\r\nContent-Type: {}\r\n{}: {}\r\n{}Content-Length: {}\r\n",
            self.status.line(),
            self.media,
            Self::POLICY,
            self.policy(),
            Self::FIXED_HEADERS,
            self.stream
                .as_ref()
                .map_or(self.body.len() as u64, |(_, length)| *length)
        );
        for (name, value) in self.sent() {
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
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Request {
    const HEAD_LIMIT: usize = 8 * 1024;
    const BODY_LIMIT: usize = 4 * 1024 * 1024;
    const FORM_LIMIT: usize = 64 * 1024;
    const FORM: &'static str = "application/x-www-form-urlencoded";

    fn get(target: impl Into<String>) -> Request {
        Request {
            method: String::from("GET"),
            target: target.into(),
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    fn post(target: impl Into<String>, form: String) -> Request {
        Request {
            method: String::from("POST"),
            target: target.into(),
            headers: vec![(String::from("content-type"), String::from(Self::FORM))],
            body: form.into_bytes(),
        }
    }

    fn large(limit: usize) -> Response {
        Response::text(
            Status::PayloadTooLarge,
            format!("The request body is too large: this server takes at most {limit} bytes here."),
        )
    }

    fn more(stream: &mut TcpStream, bytes: &mut Vec<u8>) -> Result<(), Option<Response>> {
        let mut chunk = [0u8; 1024];
        match stream.read(&mut chunk) {
            Ok(count) if count > 0 => {
                bytes.extend_from_slice(&chunk[..count]);
                Ok(())
            }
            _ if bytes.is_empty() => Err(None),
            Ok(_) => Err(Some(Response::text(
                Status::BadRequest,
                "Incomplete HTTP request.",
            ))),
            Err(_) => Err(Some(Response::text(
                Status::RequestTimeout,
                "The request did not arrive in time.",
            ))),
        }
    }

    fn read(
        stream: &mut TcpStream,
        head: &mut Vec<u8>,
    ) -> Result<(Request, Vec<u8>), Option<Response>> {
        let end = loop {
            let scanned = head.len().saturating_sub(3);
            Self::more(stream, head)?;
            let found = head[scanned..]
                .windows(4)
                .position(|window| window == b"\r\n\r\n");
            if let Some(found) = found {
                break scanned + found + 4;
            }
            if head.len() > Self::HEAD_LIMIT {
                return Err(Some(Response::text(
                    Status::HeaderTooLarge,
                    "The request header is too large.",
                )));
            }
        };
        let request = Self::parse(&head[..end]).ok_or_else(|| {
            Some(Response::text(
                Status::BadRequest,
                "Malformed HTTP request.",
            ))
        })?;
        Ok((request, head.split_off(end)))
    }

    fn aimed(head: &[u8]) -> String {
        let line = head
            .split(|byte| matches!(byte, b'\r' | b'\n'))
            .next()
            .unwrap_or_default();
        let target = line.split(|byte| *byte == b' ').nth(1).unwrap_or_default();
        String::from_utf8_lossy(target).into_owned()
    }

    fn fill(
        &mut self,
        stream: &mut TcpStream,
        mut body: Vec<u8>,
        limit: usize,
    ) -> Result<(), Option<Response>> {
        let refused = |status, text: &str| Some(Response::text(status, text));
        let length = match self.header("content-length") {
            Ok(Some(length)) => length
                .parse::<usize>()
                .map_err(|_| refused(Status::BadRequest, "Malformed HTTP request."))?,
            Ok(None) if self.header("transfer-encoding") == Ok(None) => 0,
            _ => return Err(refused(Status::BadRequest, "Malformed HTTP request.")),
        };
        if length > limit {
            return Err(Some(Self::large(limit)));
        }
        let waited = matches!(self.header("expect"), Ok(Some(expected)) if expected.eq_ignore_ascii_case("100-continue"));
        if waited && body.len() < length {
            stream
                .write_all(b"HTTP/1.1 100 Continue\r\n\r\n")
                .map_err(|_| None)?;
        }
        while body.len() < length {
            Self::more(stream, &mut body)?;
        }
        body.truncate(length);
        self.body = body;
        Ok(())
    }

    fn parse(head: &[u8]) -> Option<Request> {
        let mut lines = std::str::from_utf8(head).ok()?.split("\r\n");
        let line = lines.next()?;
        let mut parts = line.split(' ');
        let (method, target, version) = (parts.next()?, parts.next()?, parts.next()?);
        let sound = parts.next().is_none()
            && matches!(version, "HTTP/1.0" | "HTTP/1.1")
            && target.starts_with('/')
            && !method.is_empty()
            && !line.chars().any(char::is_control);
        let headers = lines
            .take_while(|line| !line.is_empty())
            .filter_map(|line| line.split_once(':'))
            .filter(|(name, value)| {
                !name.is_empty()
                    && !value
                        .chars()
                        .any(|character| character.is_control() && character != '\t')
            })
            .map(|(name, value)| (name.to_ascii_lowercase(), value.trim().to_owned()))
            .collect();
        sound.then(|| Request {
            method: method.to_owned(),
            target: target.to_owned(),
            headers,
            body: Vec::new(),
        })
    }

    fn header(&self, name: &str) -> Result<Option<&str>, ()> {
        let mut values = self
            .headers
            .iter()
            .filter(|(known, _)| known == name)
            .map(|(_, value)| value.as_str());
        match (values.next(), values.next()) {
            (found, None) => Ok(found),
            _ => Err(()),
        }
    }

    fn encode(text: &str) -> String {
        let mut encoded = String::new();
        for byte in text.bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                encoded.push(char::from(byte));
            } else {
                let _ = write!(encoded, "%{byte:02X}");
            }
        }
        encoded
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

    fn field(source: &str, name: &str, noun: &str) -> Result<Option<String>, String> {
        let mut values = source.split('&').filter_map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            (Self::decode(key, true).as_deref() == Some(name)).then(|| Self::decode(value, true))
        });
        match (values.next(), values.next()) {
            (None, _) => Ok(None),
            (Some(_), Some(_)) => Err(format!("{noun} {name} was given more than once.")),
            (Some(value), None) => value
                .map(Some)
                .ok_or_else(|| format!("{noun} {name} is not valid percent-encoded UTF-8.")),
        }
    }

    fn form(&self) -> bool {
        let length = self.header("content-length").ok().flatten();
        let media = self.header("content-type");
        match media {
            Ok(None) => matches!(length, None | Some("0")),
            Ok(Some(media)) => media
                .split(';')
                .next()
                .is_some_and(|kind| kind.trim().eq_ignore_ascii_case(Self::FORM)),
            Err(()) => false,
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

    const FIXED: [&'static str; 4] = [
        "outside.txt",
        "beside/secret.rs",
        "site/.env",
        "site/.hidden/secret.txt",
    ];
    const CHANGES: [&'static str; 3] = ["wrote ", "moved ", "removed "];
    const TOKEN: &'static str = "fuzz";
    const HOST: &'static str = "127.0.0.1:1";

    fn lay(base: &Path, below: &str) {
        for (name, content) in Self::FILES {
            if name.starts_with(below) {
                let file = base.join(name);
                fs::create_dir_all(file.parent().expect("parent")).expect("fuzz folder");
                fs::write(file, content).expect("fuzz file");
            }
        }
        #[cfg(unix)]
        for (target, link) in [("outside.txt", "site/link.txt"), ("beside", "site/beside")] {
            let _ = std::os::unix::fs::symlink(base.join(target), base.join(link));
        }
    }

    fn laid(name: &str) -> Site {
        let base =
            std::env::temp_dir().join(format!("rusterpret-fuzz-{name}-{}", std::process::id()));
        Self::lay(&base, "");
        Site::open(&base.join("site").display().to_string()).expect("fuzz site")
    }

    fn site() -> &'static Site {
        static SITE: std::sync::OnceLock<Site> = std::sync::OnceLock::new();
        SITE.get_or_init(|| Self::laid("request"))
    }

    fn server() -> &'static Server {
        static SERVER: std::sync::OnceLock<Server> = std::sync::OnceLock::new();
        SERVER.get_or_init(|| {
            let site = Self::laid("message");
            let journal = Arc::new(Journal {
                voice: Voice::Silent,
                kept: Mutex::default(),
            });
            Server {
                workshop: Workshop {
                    shelf: Mutex::default(),
                    crates: Crates::new(
                        (None, PathBuf::new()),
                        PathBuf::new(),
                        true,
                        Duration::from_secs(Crates::LIMIT),
                        Arc::clone(&journal),
                    ),
                    workers: Workers {
                        library: PathBuf::new(),
                        patience: Duration::from_secs(1),
                        within: site.root.display().to_string(),
                        pool: Mutex::default(),
                        freed: Condvar::new(),
                        holdings: Mutex::default(),
                    },
                    stock: Larder {
                        cache: None,
                        limit: Duration::from_secs(Crates::LIMIT),
                        patience: Duration::from_secs(1),
                        journal: Arc::clone(&journal),
                        shelved: Larder::stocked(true),
                        placed: true,
                        tenancy: Mutex::default(),
                    },
                    journal: Arc::clone(&journal),
                },
                site,
                limits: Limits::DEFAULT,
                arenas: Arenas::default(),
                journal,
                access: Some((
                    Access {
                        token: String::from(Self::TOKEN),
                        hosts: [String::from(Self::HOST), String::from("localhost:1")],
                    },
                    false,
                )),
                address: None,
                hosts: Vec::new(),
            }
        })
    }

    fn sound(response: &Response, data: &[u8]) {
        let head = response.head();
        let lines = head.strip_suffix("\r\n\r\n").expect("end of the head");
        assert!(
            lines
                .split("\r\n")
                .all(|line| !line.chars().any(char::is_control)),
            "{data:?} is answered with the head {head:?}"
        );
        if response.media == MediaType::JSON && !response.body.is_empty() {
            let text = std::str::from_utf8(&response.body).expect("a JSON answer in UTF-8");
            assert!(
                Json::parse(text).is_some(),
                "{data:?} is answered with {text:?}, which is not JSON"
            );
        }
    }

    pub fn message(data: &[u8]) {
        let server = Self::server();
        let base = server.site.root.parent().expect("folder of the fuzz site");
        let before = server.journal.told(None, 0).0;
        if let Some((reply, error)) = std::str::from_utf8(data)
            .ok()
            .and_then(|text| Mcp { desk: server }.line(text))
        {
            let written = reply.render();
            assert!(
                !written.contains('\n'),
                "the answer to {data:?} holds a line feed: {written}"
            );
            assert_eq!(
                Json::parse(&written).as_ref(),
                Some(&reply),
                "the answer to {data:?} is not read back as it was written"
            );
            let (replies, batch) = match &reply {
                Json::List(replies) => (replies.iter().collect(), true),
                one => (vec![one], false),
            };
            assert!(
                !replies.is_empty(),
                "{data:?} is answered with an empty list"
            );
            for one in replies {
                assert_eq!(
                    one.get("jsonrpc").and_then(Json::as_text),
                    Some("2.0"),
                    "{written}"
                );
                assert_ne!(
                    one.get("result").is_some(),
                    one.get("error").is_some(),
                    "{written}"
                );
            }
            assert!(
                batch || reply.get("error").is_some() == error.is_some(),
                "{written}"
            );
        }
        let end = data.windows(4).position(|window| window == b"\r\n\r\n");
        let asked = end.and_then(|end| Some((Request::parse(&data[..end + 4])?, &data[end + 4..])));
        if let Some((mut request, body)) = asked
            && request.route().0.starts_with(Access::PREFIX)
        {
            request.body = body.to_vec();
            Self::sound(&server.respond(&request), data);
        }
        for name in Self::FIXED {
            let content = Self::FILES
                .iter()
                .find(|(known, _)| *known == name)
                .map(|(_, content)| content.as_bytes());
            assert_eq!(
                fs::read(base.join(name)).ok().as_deref(),
                content,
                "{data:?} changed {name}"
            );
        }
        for (folder, entries) in [("", 3), ("beside", 1)] {
            assert_eq!(
                fs::read_dir(base.join(folder)).map(Iterator::count).ok(),
                Some(entries),
                "{data:?} changed the entries of the folder {folder:?} outside the site"
            );
        }
        let (_, lines) = server.journal.told(Some(before), Journal::KEPT);
        let changed = lines
            .iter()
            .any(|(_, line, _)| Self::CHANGES.iter().any(|change| line.starts_with(change)));
        if changed {
            fs::remove_dir_all(&server.site.root).expect("the fuzz site is removed");
            Self::lay(base, "site/");
        }
    }

    fn listed(site: &Site, file: &Path, allowed: &[&str]) -> bool {
        allowed.iter().any(|name| site.root.join(name) == file)
    }

    pub fn inputs(data: &[u8]) {
        let query = String::from_utf8_lossy(data);
        let request = Request::get(format!("/?{query}"));
        let Ok(Some(text)) = Request::field(request.route().1, "x", "Parameter") else {
            return;
        };
        assert_eq!(
            Request::decode(&Request::encode(&text), true).as_deref(),
            Some(text.as_str()),
            "percent-encoding of {text:?} in a query"
        );
        Self::agrees::<i8>(&text, 1, true);
        Self::agrees::<u8>(&text, 1, false);
        Self::agrees::<i16>(&text, 2, true);
        Self::agrees::<u16>(&text, 2, false);
        Self::agrees::<i32>(&text, 4, true);
        Self::agrees::<u32>(&text, 4, false);
        Self::agrees::<i64>(&text, 8, true);
        Self::agrees::<u64>(&text, 8, false);
        let wide = Self::bytes(
            Shape::Integer {
                size: Shape::WIDE,
                signed: true,
            }
            .parse(&text),
        );
        assert_eq!(
            wide,
            text.parse::<i128>()
                .ok()
                .map(|value| value.to_le_bytes().to_vec()),
            "{text:?} as i128"
        );
        let wide = Self::bytes(
            Shape::Integer {
                size: Shape::WIDE,
                signed: false,
            }
            .parse(&text),
        );
        assert_eq!(
            wide,
            text.parse::<u128>()
                .ok()
                .map(|value| value.to_le_bytes().to_vec()),
            "{text:?} as u128"
        );
        let flag = Self::bytes(Shape::Flag.parse(&text));
        let expected = text.parse::<bool>().ok().map(|value| vec![u8::from(value)]);
        assert_eq!(flag, expected, "{text:?} as bool");
        let given = Self::bytes(Shape::Text.parse(&text));
        assert_eq!(given.as_deref(), Some(text.as_bytes()), "{text:?} as text");
    }

    fn bytes(input: Option<Input>) -> Option<Vec<u8>> {
        input.map(|input| match input {
            Input::Bytes(bytes) => bytes,
            Input::Text(text) => text.into_bytes(),
        })
    }

    fn agrees<T: std::str::FromStr + Into<i128>>(text: &str, size: u8, signed: bool) {
        let parsed = Self::bytes(Shape::Integer { size, signed }.parse(text));
        let expected = text
            .parse::<T>()
            .ok()
            .map(|value| value.into().to_le_bytes()[..usize::from(size)].to_vec());
        assert_eq!(
            parsed, expected,
            "{text:?} as an integer of {size} bytes, signed {signed}"
        );
    }

    pub fn json(data: &[u8]) {
        assert_eq!(
            Base64::decode(&Base64::encode(data)).as_deref(),
            Some(data),
            "base64 of {data:?}"
        );
        let Ok(text) = std::str::from_utf8(data) else {
            return;
        };
        assert_eq!(
            Request::decode(&Request::encode(text), false).as_deref(),
            Some(text),
            "percent-encoding of {text:?}"
        );
        let Some(value) = Json::parse(text) else {
            return;
        };
        let written = value.render();
        assert!(
            !written.contains('\n'),
            "a written value holds a line feed: {written}"
        );
        assert_eq!(
            Json::parse(&written).as_ref(),
            Some(&value),
            "{text:?} was written as {written}"
        );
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
        let _ = Request::field(request.route().1, "x", "Parameter");
        let _ = Request::field(&String::from_utf8_lossy(data), "x", "Form field");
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
        if let Ok(response) = page.answer(path, site.folder()) {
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

#[derive(Clone, Debug, PartialEq)]
enum Json {
    Null,
    Flag(bool),
    Number(String),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    const DEPTH: usize = 64;

    fn parse(text: &str) -> Option<Json> {
        let mut scan = Scan {
            bytes: text.as_bytes(),
            at: 0,
        };
        let value = scan.value(0)?;
        scan.space();
        (scan.at == scan.bytes.len()).then_some(value)
    }

    fn text(value: impl Into<String>) -> Json {
        Json::Text(value.into())
    }

    fn whole(value: impl fmt::Display) -> Json {
        Json::Number(value.to_string())
    }

    fn object<const N: usize>(members: [(&str, Json); N]) -> Json {
        Json::Object(
            members
                .into_iter()
                .map(|(name, value)| (name.to_owned(), value))
                .collect(),
        )
    }

    fn get(&self, name: &str) -> Option<&Json> {
        match self {
            Json::Object(members) => members
                .iter()
                .find(|(known, _)| known == name)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    fn as_text(&self) -> Option<&str> {
        match self {
            Json::Text(text) => Some(text),
            _ => None,
        }
    }

    fn as_whole(&self) -> Option<i128> {
        match self {
            Json::Number(number) => number.parse().ok(),
            _ => None,
        }
    }

    fn items(&self) -> &[Json] {
        match self {
            Json::List(items) => items,
            _ => &[],
        }
    }

    fn members(&self) -> Option<&[(String, Json)]> {
        match self {
            Json::Object(members) => Some(members),
            _ => None,
        }
    }

    fn render(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Flag(true) => out.push_str("true"),
            Json::Flag(false) => out.push_str("false"),
            Json::Number(number) => out.push_str(number),
            Json::Text(text) => Self::quote(text, out),
            Json::List(items) => {
                out.push('[');
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
            Json::Object(members) => {
                out.push('{');
                for (index, (name, value)) in members.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    Self::quote(name, out);
                    out.push(':');
                    value.write(out);
                }
                out.push('}');
            }
        }
    }

    fn quote(text: &str, out: &mut String) {
        out.push('"');
        for character in text.chars() {
            Self::escape(character, out);
        }
        out.push('"');
    }

    fn escape(character: char, out: &mut impl fmt::Write) {
        let _ = match character {
            '"' => out.write_str("\\\""),
            '\\' => out.write_str("\\\\"),
            '\n' => out.write_str("\\n"),
            '\r' => out.write_str("\\r"),
            '\t' => out.write_str("\\t"),
            control if u32::from(control) < 0x20 => {
                write!(out, "\\u{:04x}", u32::from(control))
            }
            other => out.write_char(other),
        };
    }

    fn spent(text: &str) -> usize {
        let mut tally = Tally(0);
        for character in text.chars() {
            Self::escape(character, &mut tally);
        }
        tally.0
    }
}

struct Tally(usize);

impl fmt::Write for Tally {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.0 += text.len();
        Ok(())
    }
}

struct Scan<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Scan<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn take(&mut self, byte: u8) -> bool {
        let found = self.peek() == Some(byte);
        self.at += usize::from(found);
        found
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn word(&mut self, word: &str, value: Json) -> Option<Json> {
        let found = self.bytes[self.at..].starts_with(word.as_bytes());
        self.at += word.len();
        found.then_some(value)
    }

    fn value(&mut self, depth: usize) -> Option<Json> {
        self.space();
        match self.peek()? {
            b'n' => self.word("null", Json::Null),
            b't' => self.word("true", Json::Flag(true)),
            b'f' => self.word("false", Json::Flag(false)),
            b'"' => self.string().map(Json::Text),
            b'[' if depth < Json::DEPTH => self.list(depth),
            b'{' if depth < Json::DEPTH => self.object(depth),
            b'-' | b'0'..=b'9' => self.number(),
            _ => None,
        }
    }

    fn list(&mut self, depth: usize) -> Option<Json> {
        self.at += 1;
        let mut items = Vec::new();
        self.space();
        if self.take(b']') {
            return Some(Json::List(items));
        }
        loop {
            items.push(self.value(depth + 1)?);
            self.space();
            if self.take(b']') {
                return Some(Json::List(items));
            }
            if !self.take(b',') {
                return None;
            }
        }
    }

    fn object(&mut self, depth: usize) -> Option<Json> {
        self.at += 1;
        let mut members = Vec::new();
        self.space();
        if self.take(b'}') {
            return Some(Json::Object(members));
        }
        loop {
            self.space();
            if self.peek()? != b'"' {
                return None;
            }
            let name = self.string()?;
            self.space();
            if !self.take(b':') {
                return None;
            }
            members.push((name, self.value(depth + 1)?));
            self.space();
            if self.take(b'}') {
                break;
            }
            if !self.take(b',') {
                return None;
            }
        }
        let mut names: Vec<&str> = members.iter().map(|(name, _)| name.as_str()).collect();
        names.sort_unstable();
        let unique = names.windows(2).all(|pair| pair[0] != pair[1]);
        unique.then_some(Json::Object(members))
    }

    fn digits(&mut self) -> bool {
        let start = self.at;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.at += 1;
        }
        self.at > start
    }

    fn number(&mut self) -> Option<Json> {
        let start = self.at;
        self.take(b'-');
        let whole = match self.peek()? {
            b'0' => self.take(b'0'),
            _ => self.digits(),
        };
        let fraction = !self.take(b'.') || self.digits();
        let exponent = !(self.take(b'e') || self.take(b'E')) || {
            let _ = self.take(b'+') || self.take(b'-');
            self.digits()
        };
        let text = std::str::from_utf8(&self.bytes[start..self.at]).ok()?;
        (whole && fraction && exponent).then(|| Json::Number(text.to_owned()))
    }

    fn string(&mut self) -> Option<String> {
        self.at += 1;
        let mut text = Vec::new();
        loop {
            let byte = self.peek()?;
            self.at += 1;
            match byte {
                b'"' => return String::from_utf8(text).ok(),
                b'\\' => {
                    let escape = self.peek()?;
                    self.at += 1;
                    match escape {
                        b'"' | b'\\' | b'/' => text.push(escape),
                        b'b' => text.push(8),
                        b'f' => text.push(12),
                        b'n' => text.push(b'\n'),
                        b'r' => text.push(b'\r'),
                        b't' => text.push(b'\t'),
                        b'u' => {
                            let mut buffer = [0u8; 4];
                            let character = self.unicode()?;
                            text.extend_from_slice(character.encode_utf8(&mut buffer).as_bytes());
                        }
                        _ => return None,
                    }
                }
                0..=0x1F => return None,
                other => text.push(other),
            }
        }
    }

    fn hex(&mut self) -> Option<u32> {
        let digits = self.bytes.get(self.at..self.at + 4)?;
        self.at += 4;
        digits.iter().try_fold(0u32, |value, digit| {
            Some(value * 16 + char::from(*digit).to_digit(16)?)
        })
    }

    fn unicode(&mut self) -> Option<char> {
        let first = self.hex()?;
        if !(0xD800..0xDC00).contains(&first) {
            return char::from_u32(first);
        }
        if !(self.take(b'\\') && self.take(b'u')) {
            return None;
        }
        let second = self.hex()?;
        (0xDC00..0xE000)
            .contains(&second)
            .then(|| char::from_u32(0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)))?
    }
}

enum Voice {
    Output,
    Error,
    #[cfg(fuzzing)]
    Silent,
}

struct Kept {
    last: u64,
    marks: VecDeque<(u64, usize)>,
    text: VecDeque<u8>,
    tags: VecDeque<(u64, String)>,
    tagged: usize,
}

impl Default for Kept {
    fn default() -> Kept {
        Kept {
            last: 0,
            marks: VecDeque::with_capacity(Journal::KEPT),
            text: VecDeque::with_capacity(Journal::ROOM),
            tags: VecDeque::new(),
            tagged: 0,
        }
    }
}

impl Kept {
    fn push(&mut self, line: &str) {
        self.last += 1;
        while self.marks.len() >= Journal::KEPT || self.text.len() + line.len() > Journal::ROOM {
            match self.marks.pop_front() {
                Some((_, length)) => drop(self.text.drain(..length)),
                None => return,
            }
        }
        self.text.extend(line.bytes());
        self.marks.push_back((self.last, line.len()));
    }

    fn tag(&mut self, tag: String) {
        self.tagged += tag.len();
        self.tags.push_back((self.last, tag));
        let oldest = self.marks.front().map_or(self.last, |(number, _)| *number);
        while let Some((number, tag)) = self.tags.front()
            && (*number < oldest || self.tagged > Journal::ROOM)
        {
            self.tagged -= tag.len();
            self.tags.pop_front();
        }
    }

    fn tagged(&self, number: u64) -> Option<&str> {
        let found = self.tags.binary_search_by_key(&number, |(known, _)| *known);
        found.ok().map(|at| self.tags[at].1.as_str())
    }

    fn lines(&self, after: Option<u64>, most: usize) -> Vec<(u64, String)> {
        let skipped = match after {
            Some(number) => self
                .marks
                .iter()
                .filter(|(known, _)| *known <= number)
                .count(),
            None => self.marks.len().saturating_sub(most),
        };
        let mut start: usize = self
            .marks
            .iter()
            .take(skipped)
            .map(|(_, length)| length)
            .sum();
        let mut lines = Vec::new();
        for (number, length) in self.marks.iter().skip(skipped).take(most) {
            let bytes: Vec<u8> = self.text.range(start..start + length).copied().collect();
            lines.push((*number, String::from_utf8_lossy(&bytes).into_owned()));
            start += length;
        }
        lines
    }
}

struct Journal {
    voice: Voice,
    kept: Mutex<Kept>,
}

impl Journal {
    const KEPT: usize = 2_000;
    const WIDTH: usize = 1_024;
    const ROOM: usize = 512 * 1024;

    fn new(aloud: bool) -> Journal {
        Journal {
            voice: if aloud { Voice::Output } else { Voice::Error },
            kept: Mutex::default(),
        }
    }

    fn note(&self, text: impl AsRef<str>) {
        self.print(text.as_ref().as_bytes());
    }

    fn print(&self, bytes: &[u8]) {
        self.aloud(bytes);
        self.keep(bytes);
    }

    fn tagged(&self, text: String, tag: Option<Json>) {
        self.aloud(text.as_bytes());
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        Self::stored(&mut kept, text.as_bytes());
        if let Some(tag) = tag {
            kept.tag(tag.render());
        }
    }

    fn parted(&self, shown: &str, kept: &str) {
        self.aloud(shown.as_bytes());
        self.keep(kept.as_bytes());
    }

    fn aloud(&self, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        let ended = bytes.ends_with(b"\n");
        let shown = |mut out: Box<dyn Write>| {
            let _ = out.write_all(bytes);
            if !ended {
                let _ = out.write_all(b"\n");
            }
            let _ = out.flush();
        };
        match self.voice {
            Voice::Output => shown(Box::new(io::stdout().lock())),
            Voice::Error => shown(Box::new(io::stderr().lock())),
            #[cfg(fuzzing)]
            Voice::Silent => {}
        }
    }

    fn keep(&self, bytes: &[u8]) {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        Self::stored(&mut kept, bytes);
    }

    fn stored(kept: &mut Kept, bytes: &[u8]) {
        for line in String::from_utf8_lossy(bytes).lines() {
            if line.len() > Self::WIDTH {
                kept.push(&format!(
                    "{} ... ({} bytes)",
                    &line[..line.floor_char_boundary(Self::WIDTH)],
                    line.len()
                ));
            } else {
                kept.push(line);
            }
        }
    }

    fn told(&self, after: Option<u64>, most: usize) -> (u64, Vec<(u64, String, Option<Json>)>) {
        let kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let lines = kept.lines(after, most).into_iter().map(|(number, text)| {
            let tag = kept.tagged(number).and_then(Json::parse);
            (number, text, tag)
        });
        (kept.last, lines.collect())
    }
}

struct Base64;

impl Base64 {
    const LETTERS: &'static [u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    fn encode(bytes: &[u8]) -> String {
        let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
        for group in bytes.chunks(3) {
            let word = group
                .iter()
                .fold(0u32, |word, byte| (word << 8) | u32::from(*byte))
                << (8 * (3 - group.len()));
            for place in 0..4 {
                let letter = Self::LETTERS[((word >> (18 - 6 * place)) & 63) as usize];
                text.push(if place <= group.len() {
                    char::from(letter)
                } else {
                    '='
                });
            }
        }
        text
    }

    fn decode(text: &str) -> Option<Vec<u8>> {
        let letters = text.trim_end_matches('=').as_bytes();
        let mut bytes = Vec::with_capacity(letters.len() * 3 / 4);
        for group in letters.chunks(4) {
            let mut word = 0u32;
            for letter in group {
                let value = Self::LETTERS.iter().position(|known| known == letter)?;
                word = (word << 6) | value as u32;
            }
            word <<= 6 * (4 - group.len());
            let count = match group.len() {
                4 => 3,
                3 => 2,
                2 => 1,
                _ => return None,
            };
            bytes.extend_from_slice(&word.to_be_bytes()[1..=count]);
        }
        Some(bytes)
    }
}

enum Refusal {
    Invalid(String),
    Missing(String),
    Denied(String),
    Failed(String),
}

impl Refusal {
    fn status(&self) -> Status {
        match self {
            Refusal::Invalid(_) => Status::BadRequest,
            Refusal::Missing(_) => Status::NotFound,
            Refusal::Denied(_) => Status::Forbidden,
            Refusal::Failed(_) => Status::InternalServerError,
        }
    }

    fn kind(&self) -> &'static str {
        match self {
            Refusal::Invalid(_) => "invalid",
            Refusal::Missing(_) => "missing",
            Refusal::Denied(_) => "denied",
            Refusal::Failed(_) => "failed",
        }
    }

    fn message(&self) -> &str {
        match self {
            Refusal::Invalid(message)
            | Refusal::Missing(message)
            | Refusal::Denied(message)
            | Refusal::Failed(message) => message,
        }
    }

    fn json(&self) -> Json {
        Json::object([(
            "error",
            Json::object([
                ("kind", Json::text(self.kind())),
                ("message", Json::text(self.message())),
            ]),
        )])
    }

    fn response(&self) -> Response {
        Response::json(self.status(), &self.json())
    }

    fn answer(result: Result<Json, Refusal>) -> Response {
        match result {
            Ok(result) => Response::json(Status::Ok, &result),
            Err(refusal) => refusal.response(),
        }
    }

    fn told(error: &Json) -> Refusal {
        let message = error
            .get("message")
            .and_then(Json::as_text)
            .unwrap_or("the session gave no reason")
            .to_owned();
        match error.get("kind").and_then(Json::as_text) {
            Some("invalid") => Refusal::Invalid(message),
            Some("missing") => Refusal::Missing(message),
            Some("denied") => Refusal::Denied(message),
            _ => Refusal::Failed(message),
        }
    }
}

struct Arguments<'a>(&'a [(String, Json)]);

impl<'a> Arguments<'a> {
    fn of(operation: &Operation, given: &'a Json) -> Result<Arguments<'a>, Refusal> {
        let members = given
            .members()
            .ok_or_else(|| Refusal::Invalid(String::from("the arguments must be a JSON object")))?;
        let schema = Json::parse(operation.input).unwrap_or(Json::Null);
        let known = schema
            .get("properties")
            .and_then(Json::members)
            .unwrap_or(&[]);
        match members
            .iter()
            .find(|(name, _)| !known.iter().any(|(property, _)| property == name))
        {
            Some((name, _)) => Err(Refusal::Invalid(format!(
                "`{}` takes no argument `{name}`",
                operation.name
            ))),
            None => Ok(Arguments(members)),
        }
    }

    fn find(&self, name: &str) -> Option<&'a Json> {
        self.0
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, value)| value)
            .filter(|value| **value != Json::Null)
    }

    fn text(&self, name: &str) -> Result<Option<&'a str>, Refusal> {
        match self.find(name) {
            None => Ok(None),
            Some(value) => value
                .as_text()
                .map(Some)
                .ok_or_else(|| Refusal::Invalid(format!("the argument `{name}` must be a string"))),
        }
    }

    fn required(&self, name: &str) -> Result<&'a str, Refusal> {
        self.text(name)?
            .ok_or_else(|| Refusal::Invalid(format!("the argument `{name}` is missing")))
    }

    fn whole(&self, name: &str) -> Result<Option<u64>, Refusal> {
        match self.find(name) {
            None => Ok(None),
            Some(value) => value
                .as_whole()
                .and_then(|number| u64::try_from(number).ok())
                .map(Some)
                .ok_or_else(|| {
                    Refusal::Invalid(format!(
                        "the argument `{name}` must be a whole number that is not negative"
                    ))
                }),
        }
    }

    fn form(&self, query: &str) -> Result<Option<String>, Refusal> {
        if self.find("form").is_none() {
            return Ok(None);
        }
        if !query.is_empty() {
            return Err(Refusal::Invalid(String::from(
                "give either `arguments` or `form`: a form is answered by `post`, which reads only the form",
            )));
        }
        self.query("form").map(Some)
    }

    fn query(&self, name: &str) -> Result<String, Refusal> {
        let Some(value) = self.find(name) else {
            return Ok(String::new());
        };
        let members = value.members().ok_or_else(|| {
            Refusal::Invalid(format!("the argument `{name}` must be a JSON object"))
        })?;
        let mut pairs = Vec::new();
        for (parameter, value) in members {
            let text = match value {
                Json::Text(text) => text.clone(),
                Json::Number(number) => number.clone(),
                Json::Flag(flag) => flag.to_string(),
                _ => {
                    return Err(Refusal::Invalid(format!(
                        "the value of `{parameter}` must be a string, a number or a boolean"
                    )));
                }
            };
            pairs.push(format!(
                "{}={}",
                Request::encode(parameter),
                Request::encode(&text)
            ));
        }
        Ok(pairs.join("&"))
    }
}

struct Operation {
    name: &'static str,
    title: &'static str,
    summary: &'static str,
    input: &'static str,
    output: &'static str,
    changes: bool,
    runs: bool,
}

impl Operation {
    fn reads_only(&self) -> bool {
        !self.changes && !self.runs
    }

    fn json(&self) -> Json {
        Json::object([
            ("name", Json::text(self.name)),
            ("title", Json::text(self.title)),
            ("description", Json::text(self.summary)),
            ("changes_files", Json::Flag(self.changes)),
            ("runs_pages", Json::Flag(self.runs)),
            (
                "input_schema",
                Json::parse(self.input).unwrap_or(Json::Null),
            ),
            (
                "output_schema",
                Json::parse(self.output).unwrap_or(Json::Null),
            ),
        ])
    }
}

struct Control<'a> {
    server: &'a Server,
}

impl Control<'_> {
    const LIMIT: usize = 1024 * 1024;
    const LISTED: usize = 5_000;
    const DEPTH: usize = 32;
    const LINES: u64 = 200;
    const OUTSIDE: &'static str = "<outside>";
    const ANSWER: &'static str = concat!(
        r#"{"type":"object","properties":{"status":{"type":"integer","description":"The HTTP status a browser gets."},"content_type":{"type":"string"},"headers":{"type":"object","additionalProperties":{"type":"string"}},"body":{"type":"string"},"encoding":{"type":"string","enum":["utf-8","base64"],"description":"How `body` is written: as text, or in base64 when it is not plain text."},"bytes":{"type":"integer","description":"Length of the whole body."},"truncated":{"type":"boolean","description":"True when `body` holds only the beginning."},"printed":{"type":"string","description":"What the page wrote to standard output and standard error, at most the first 1048576 bytes of it."},"printed_bytes":{"type":"integer","description":"Length of everything the page wrote."},"#,
        diagnostics_schema!(),
        ",",
        error_schema!(),
        r#"},"required":["status","content_type","headers","body","encoding","bytes","truncated","printed","printed_bytes"],"additionalProperties":false}"#
    );
    const OPERATIONS: [Operation; 11] = [
        Operation {
            name: "about",
            title: "About this server",
            summary: "Version, toolchain, what is served, the limits of a request and the names of all operations.",
            input: r#"{"type":"object","properties":{},"additionalProperties":false}"#,
            output: r#"{"type":"object","properties":{"name":{"type":"string"},"version":{"type":"string"},"toolchain":{"type":"string"},"host":{"type":"string"},"serving":{"type":"string","description":"The served folder or file."},"mode":{"type":"string","enum":["file","folder"]},"address":{"type":["string","null"],"description":"Where a browser reaches the site, or null when this server does not listen."},"limits":{"type":"object","properties":{"steps":{"type":"integer"},"calls":{"type":"integer"},"stack_bytes":{"type":"integer"},"heap_bytes":{"type":"integer"}},"required":["steps","calls","stack_bytes","heap_bytes"],"additionalProperties":false},"analysis_limit_seconds":{"type":"integer"},"prepared_pages":{"type":"integer","description":"Pages whose prepared program the server holds in memory."},"operations":{"type":"array","items":{"type":"string"}}},"required":["name","version","toolchain","host","serving","mode","address","limits","analysis_limit_seconds","prepared_pages","operations"],"additionalProperties":false}"#,
            changes: false,
            runs: false,
        },
        Operation {
            name: "pages",
            title: "List pages and files",
            summary: "Every file of the served folder with the address that answers for it. A `.rs` file is a program, every other file is delivered as it is.",
            input: r#"{"type":"object","properties":{},"additionalProperties":false}"#,
            output: r#"{"type":"object","properties":{"pages":{"type":"array","items":{"type":"object","properties":{"file":{"type":"string"},"address":{"type":["string","null"],"description":"The address that answers for the file, or null when none does."},"kind":{"type":"string","enum":["program","file"]},"hidden_by":{"type":"string","description":"The program that answers at the short address instead of this file."}},"required":["file","address","kind"],"additionalProperties":false}},"truncated":{"type":"boolean","description":"True when the folder has more files than one answer lists."}},"required":["pages","truncated"],"additionalProperties":false}"#,
            changes: false,
            runs: false,
        },
        Operation {
            name: "describe",
            title: "Describe a page",
            summary: concat!(
                "Prepares the page behind an address as a request would and says what it is: the parameters `run` takes with their Rust types, what it returns, the parameters of `post` when the page takes a form, the files it was built from, the warnings of the compiler, or its diagnostic when it does not compile, then also as `error`. The entry points `pub fn run` and `pub fn post` of a page are functions ",
                entry_rule!(),
                "."
            ),
            input: r#"{"type":"object","properties":{"page":{"type":"string","description":"Address of the page, for example / or /double."}},"required":["page"],"additionalProperties":false}"#,
            output: concat!(
                r#"{"type":"object","properties":{"page":{"type":"string"},"kind":{"type":"string","enum":["program","file","moved"]},"file":{"type":"string"},"content_type":{"type":"string"},"bytes":{"type":"integer"},"location":{"type":"string","description":"Where a moved address leads."},"version":{"type":"integer","description":"Counts the preparations of this page."},"prepared":{"type":"string","description":"Whether this call prepared the page or found it prepared."},"hides":{"type":"string","description":"A file next to the program that the program answers for."},"sources":{"type":"array","items":{"type":"object","properties":{"file":{"type":"string"},"found":{"type":"boolean"}},"required":["file","found"],"additionalProperties":false}},"state":{"type":"string","description":"ready, or the kind of trouble that keeps the page from running."},"parameters":{"type":"array","items":{"type":"object","properties":{"name":{"type":"string"},"type":{"type":"string"},"example":{"type":"string"}},"required":["name","type","example"],"additionalProperties":false}},"returns":{"type":"string","enum":["integer","text","response"]},"form":{"type":"object","description":"The entry point `post`, which answers a form sent with POST.","properties":{"parameters":{"type":"array","items":{"type":"object","properties":{"name":{"type":"string"},"type":{"type":"string"},"example":{"type":"string"}},"required":["name","type","example"],"additionalProperties":false}},"returns":{"type":"string","enum":["integer","text","response"]}},"required":["parameters","returns"],"additionalProperties":false},"library_functions":{"type":"object","properties":{"kept":{"type":"integer"},"translated":{"type":"integer"}},"required":["kept","translated"],"additionalProperties":false},"dependencies":{"type":"object","description":"The dependencies of the project from Cargo.toml.","properties":{"state":{"type":"string","description":"none without a Cargo.toml, preparing, ready, or the kind of trouble that keeps them from being prepared."},"packages":{"type":"array","items":{"type":"string"}},"libraries":{"type":"array","description":"The local libraries of the project, each with its crate name, its folder, the arguments of the compiler that cargo planned for it and the local libraries it uses.","items":{"type":"object","properties":{"name":{"type":"string"},"path":{"type":"string"},"arguments":{"type":"array","items":{"type":"string"}},"uses":{"type":"array","items":{"type":"string"}}},"required":["name","path","arguments","uses"],"additionalProperties":false}},"page":{"type":"array","description":"The settings of the compiler that the page takes from the unit of its package in cargo's plan.","items":{"type":"string"}},"written":{"type":"array","description":"Files of the project that Rusterpret wrote while it prepared the dependencies, as cargo run does: Cargo.lock when it did not fit Cargo.toml.","items":{"type":"string"}},"report":{"type":"string"}},"required":["state","packages","libraries","page"],"additionalProperties":false},"report":{"type":"string","description":"The diagnostic of the compiler or the reason the page cannot run."},"#,
                diagnostics_schema!(),
                ",",
                error_schema!(),
                r#"},"required":["page","kind"],"additionalProperties":false}"#
            ),
            changes: false,
            runs: false,
        },
        Operation {
            name: "run",
            title: "Run a page",
            summary: concat!(
                "Runs the page behind an address with named arguments, exactly as a GET request with these parameters does. With `form` it sends these fields as a form with POST instead, and `pub fn post` of the page answers. Returns the status, the body, the headers, among them `Location`, the text the page printed, the warnings or the diagnostic of the compiler as data, and for a page that failed `error`: the kind of the error, its message, its place and the chain of calls as data. The entry points `pub fn run` and `pub fn post` of a page are functions ",
                entry_rule!(),
                "."
            ),
            input: r#"{"type":"object","properties":{"page":{"type":"string","description":"Address of the page without a query, for example /double."},"arguments":{"type":"object","description":"Values for the parameters of `run` by name. Strings, numbers and booleans.","additionalProperties":{"type":["string","number","boolean"]}},"form":{"type":"object","description":"Fields of a form by name. When given, the page is asked with POST and its `pub fn post` answers.","additionalProperties":{"type":["string","number","boolean"]}}},"required":["page"],"additionalProperties":false}"#,
            output: Self::ANSWER,
            changes: false,
            runs: true,
        },
        Operation {
            name: "get",
            title: "Request an address",
            summary: "Answers an address as a browser gets it, pages and files alike, with the query written into the address. Returns the status, the headers and the body, as text or in base64.",
            input: r#"{"type":"object","properties":{"address":{"type":"string","description":"Path and query, for example /double?x=21 or /favicon.svg."}},"required":["address"],"additionalProperties":false}"#,
            output: Self::ANSWER,
            changes: false,
            runs: true,
        },
        Operation {
            name: "evaluate",
            title: "Run Rust source that is not on disk",
            summary: "Analyses and runs a source text with `pub fn run` without writing a file. The modules it declares and the files it includes are read from the served folder. Returns what `run` returns, or with `form` what `pub fn post` returns.",
            input: r#"{"type":"object","properties":{"source":{"type":"string","description":"Rust source with `pub fn run`."},"arguments":{"type":"object","description":"Values for the parameters of `run` by name.","additionalProperties":{"type":["string","number","boolean"]}},"form":{"type":"object","description":"Fields of a form by name. When given, the page is asked with POST and its `pub fn post` answers.","additionalProperties":{"type":["string","number","boolean"]}},"name":{"type":"string","description":"File name used in diagnostics, ending in .rs. Default: evaluate.rs."}},"required":["source"],"additionalProperties":false}"#,
            output: Self::ANSWER,
            changes: false,
            runs: true,
        },
        Operation {
            name: "read",
            title: "Read a file",
            summary: "The content of a file of the served folder, Rust sources included, as text or in base64.",
            input: r#"{"type":"object","properties":{"file":{"type":"string","description":"Path relative to the served folder, for example index.rs or blog/post.rs."}},"required":["file"],"additionalProperties":false}"#,
            output: r#"{"type":"object","properties":{"file":{"type":"string"},"content":{"type":"string"},"encoding":{"type":"string","enum":["utf-8","base64"]},"bytes":{"type":"integer"}},"required":["file","content","encoding","bytes"],"additionalProperties":false}"#,
            changes: false,
            runs: false,
        },
        Operation {
            name: "write",
            title: "Write a file",
            summary: "Creates or replaces a file of the served folder with the given content, as text or in base64 for a file that is not text. The next request for a page that uses it runs the new code.",
            input: r#"{"type":"object","properties":{"file":{"type":"string","description":"Path relative to the served folder."},"content":{"type":"string","description":"The whole new content of the file."},"encoding":{"type":"string","enum":["utf-8","base64"],"description":"How `content` is written. Default: utf-8."}},"required":["file","content"],"additionalProperties":false}"#,
            output: r#"{"type":"object","properties":{"file":{"type":"string"},"bytes":{"type":"integer"},"created":{"type":"boolean","description":"True when the file did not exist before."}},"required":["file","bytes","created"],"additionalProperties":false}"#,
            changes: true,
            runs: false,
        },
        Operation {
            name: "move",
            title: "Move or rename a file",
            summary: "Moves a file or a folder of the served folder to another path inside it. Nothing is replaced: the new path must be free. A link is not moved.",
            input: r#"{"type":"object","properties":{"from":{"type":"string","description":"Path relative to the served folder."},"to":{"type":"string","description":"New path relative to the served folder."}},"required":["from","to"],"additionalProperties":false}"#,
            output: r#"{"type":"object","properties":{"from":{"type":"string"},"to":{"type":"string"},"moved":{"type":"boolean"}},"required":["from","to","moved"],"additionalProperties":false}"#,
            changes: true,
            runs: false,
        },
        Operation {
            name: "remove",
            title: "Remove a file",
            summary: "Deletes one file or one empty folder of the served folder. Of a link it deletes the link, never what the link leads to.",
            input: r#"{"type":"object","properties":{"file":{"type":"string","description":"Path relative to the served folder."}},"required":["file"],"additionalProperties":false}"#,
            output: r#"{"type":"object","properties":{"file":{"type":"string"},"removed":{"type":"boolean"}},"required":["file","removed"],"additionalProperties":false}"#,
            changes: true,
            runs: false,
        },
        Operation {
            name: "log",
            title: "Read the server log",
            summary: "Lines of the server log: preparations, requests, and what pages printed, and with the line of a request that failed its `error` as data. Without `after` the newest lines, with `after` the lines that follow that line number. `last` is the number of the newest line.",
            input: r#"{"type":"object","properties":{"after":{"type":"integer","description":"Return only lines with a larger number."},"limit":{"type":"integer","description":"At most this many lines, 200 by default, 1000 at most."}},"additionalProperties":false}"#,
            output: concat!(
                r#"{"type":"object","properties":{"last":{"type":"integer","description":"Number of the newest line the server has written."},"lines":{"type":"array","items":{"type":"object","properties":{"number":{"type":"integer"},"text":{"type":"string"},"#,
                error_schema!(),
                r#"},"required":["number","text"],"additionalProperties":false}}},"required":["last","lines"],"additionalProperties":false}"#
            ),
            changes: false,
            runs: false,
        },
    ];

    fn operation(name: &str) -> Option<&'static Operation> {
        Self::OPERATIONS
            .iter()
            .find(|operation| operation.name == name)
    }

    fn index() -> Json {
        Json::object([
            ("name", Json::text("rusterpret")),
            ("version", Json::text(env!("CARGO_PKG_VERSION"))),
            (
                "operations",
                Json::List(Self::OPERATIONS.iter().map(Operation::json).collect()),
            ),
        ])
    }

    fn call(&self, name: &str, given: &Json) -> Result<Json, Refusal> {
        let operation = Self::operation(name)
            .ok_or_else(|| Refusal::Missing(format!("there is no operation `{name}`")))?;
        let arguments = Arguments::of(operation, given)?;
        match operation.name {
            "about" => Ok(self.about()),
            "pages" => Ok(self.pages()),
            "describe" => self.describe(arguments.required("page")?),
            "run" => {
                let page = arguments.required("page")?;
                if page.contains(['?', '#']) {
                    return Err(Refusal::Invalid(String::from(
                        "the argument `page` is an address without a query: the values go into `arguments`",
                    )));
                }
                let query = arguments.query("arguments")?;
                if let Some(form) = arguments.form(&query)? {
                    Self::route(page, "page")?;
                    return self.shown(self.server.submitted(&Request::post(page, form)));
                }
                let address = if query.is_empty() {
                    page.to_owned()
                } else {
                    format!("{page}?{query}")
                };
                self.get(&address)
            }
            "get" => self.get(arguments.required("address")?),
            "evaluate" => {
                let query = arguments.query("arguments")?;
                let request = match arguments.form(&query)? {
                    Some(form) => Request::post("/", form),
                    None => Request::get(format!("/?{query}")),
                };
                self.evaluate(
                    arguments.required("source")?,
                    &request,
                    arguments.text("name")?.unwrap_or("evaluate.rs"),
                )
            }
            "read" => self.read(arguments.required("file")?),
            "write" => self.write(
                arguments.required("file")?,
                arguments.required("content")?,
                arguments.text("encoding")?.unwrap_or("utf-8"),
            ),
            "move" => self.moved(arguments.required("from")?, arguments.required("to")?),
            "remove" => self.remove(arguments.required("file")?),
            _ => Ok(self.log(
                arguments.whole("after")?,
                arguments.whole("limit")?.unwrap_or(Self::LINES),
            )),
        }
    }

    fn about(&self) -> Json {
        let server = self.server;
        let limits = Json::object([
            ("steps", Json::whole(server.limits.steps)),
            ("calls", Json::whole(server.limits.depth)),
            ("stack_bytes", Json::whole(server.limits.stack)),
            ("heap_bytes", Json::whole(server.limits.memory)),
        ]);
        let names = Self::OPERATIONS
            .iter()
            .map(|operation| Json::text(operation.name))
            .collect();
        Json::object([
            ("name", Json::text("rusterpret")),
            ("version", Json::text(env!("CARGO_PKG_VERSION"))),
            ("toolchain", Json::text(Library::name())),
            ("host", Json::text(Library::HOST)),
            ("serving", Json::text(server.site.label())),
            (
                "address",
                server.address.map_or(Json::Null, |address| {
                    Json::text(format!("http://{address}/"))
                }),
            ),
            (
                "mode",
                Json::text(if server.site.single.is_some() {
                    "file"
                } else {
                    "folder"
                }),
            ),
            ("limits", limits),
            (
                "analysis_limit_seconds",
                Json::whole(server.workshop.workers.patience.as_secs()),
            ),
            ("prepared_pages", Json::whole(server.workshop.held())),
            ("operations", Json::List(names)),
        ])
    }

    fn address(segments: &[String], folder: bool) -> String {
        let mut address = String::new();
        for segment in segments {
            address.push('/');
            address.push_str(&Request::encode(segment));
        }
        if folder || address.is_empty() {
            address.push('/');
        }
        address
    }

    fn entry(&self, segments: &[String]) -> Option<Json> {
        let site = &self.server.site;
        let real = site.inside(&segments.iter().collect::<PathBuf>())?;
        let (last, folder) = segments.split_last()?;
        let stem = |extension: &str| last.strip_suffix(extension).map(str::to_owned);
        let short = |stem: String| {
            if stem == "index" {
                Self::address(folder, true)
            } else {
                Self::address(&[folder, &[stem]].concat(), false)
            }
        };
        let beside = |stem: &str| [folder, &[format!("{stem}.rs")]].concat();
        let bare = (!last.contains('.')).then(|| last.clone());
        let program = stem(".html").or(bare).filter(|stem| {
            site.inside(&beside(stem).iter().collect::<PathBuf>())
                .is_some()
        });
        let (kind, address) = match (stem(".rs"), stem(".html"), &program) {
            (Some(stem), _, _) => ("program", short(stem)),
            (None, Some(stem), None) => ("file", short(stem)),
            _ => ("file", Self::address(segments, false)),
        };
        let answers = |address: &String| match site.page(address, "") {
            Page::Script(script) => script.file == real,
            Page::File(found) => found == real,
            Page::Moved(_) | Page::Missing(_) => false,
        };
        let address = [address, Self::address(segments, false)]
            .into_iter()
            .find(answers);
        let mut members = vec![
            (String::from("file"), Json::text(segments.join("/"))),
            (
                String::from("address"),
                address.map_or(Json::Null, Json::text),
            ),
            (String::from("kind"), Json::text(kind)),
        ];
        if let Some(stem) = program {
            members.push((
                String::from("hidden_by"),
                Json::text(beside(&stem).join("/")),
            ));
        }
        Some(Json::Object(members))
    }

    fn pages(&self) -> Json {
        let site = &self.server.site;
        if let Some(own) = site.own() {
            let entry = Json::object([
                ("file", Json::text(own)),
                ("address", Json::text("/")),
                ("kind", Json::text("program")),
            ]);
            return Json::object([
                ("pages", Json::List(vec![entry])),
                ("truncated", Json::Flag(false)),
            ]);
        }
        let mut found: Vec<Vec<String>> = Vec::new();
        let mut folders: Vec<Vec<String>> = vec![Vec::new()];
        let mut truncated = false;
        'walk: while let Some(folder) = folders.pop() {
            let path = site.root.join(folder.iter().collect::<PathBuf>());
            let Ok(entries) = fs::read_dir(&path) else {
                continue;
            };
            for entry in entries.flatten() {
                let (Ok(name), Ok(kind)) = (entry.file_name().into_string(), entry.file_type())
                else {
                    continue;
                };
                if Dot::leads(name.as_bytes()) {
                    continue;
                }
                let segments = [folder.as_slice(), &[name]].concat();
                if kind.is_dir() {
                    if segments.len() < Self::DEPTH {
                        folders.push(segments);
                    }
                } else if found.len() < Self::LISTED {
                    found.push(segments);
                } else {
                    truncated = true;
                    break 'walk;
                }
            }
        }
        found.sort();
        let pages = found
            .iter()
            .filter_map(|segments| self.entry(segments))
            .collect();
        Json::object([
            ("pages", Json::List(pages)),
            ("truncated", Json::Flag(truncated)),
        ])
    }

    fn route<'b>(address: &'b str, name: &str) -> Result<(&'b str, &'b str), Refusal> {
        let plain = address.starts_with('/')
            && !address.starts_with(Access::PREFIX)
            && !address
                .chars()
                .any(|character| character.is_control() || character == ' ');
        if !plain {
            return Err(Refusal::Invalid(format!(
                "the argument `{name}` must be an address of this site that starts with /"
            )));
        }
        Ok(address.split_once('?').unwrap_or((address, "")))
    }

    fn describe(&self, page: &str) -> Result<Json, Refusal> {
        let (path, _) = Self::route(page, "page")?;
        let site = &self.server.site;
        let script = match site.page(path, "") {
            Page::Script(script) => script,
            Page::File(file) => {
                let shown = file.strip_prefix(&site.root).unwrap_or(&file);
                let data = Files::stat(site.folder(), &file)
                    .ok()
                    .filter(fs::Metadata::is_file)
                    .ok_or_else(|| Refusal::Missing(format!("Not found: {path}")))?;
                return Ok(Json::object([
                    ("page", Json::text(path)),
                    ("kind", Json::text("file")),
                    ("file", Json::text(shown.display().to_string())),
                    ("content_type", Json::text(MediaType::of(&file))),
                    ("bytes", Json::whole(data.len())),
                ]));
            }
            Page::Moved(location) => {
                return Ok(Json::object([
                    ("page", Json::text(path)),
                    ("kind", Json::text("moved")),
                    ("location", Json::text(location)),
                ]));
            }
            Page::Missing(message) => return Err(Refusal::Missing(message)),
        };
        let (prepared, share) = self.server.workshop.prepared(&script).map_err(|error| {
            Refusal::Failed(format!("rusterpret: cannot read {}: {error}", script.name))
        })?;
        let mut members = vec![
            (String::from("page"), Json::text(path)),
            (String::from("kind"), Json::text("program")),
            (
                String::from("file"),
                Json::text(site.own().unwrap_or_else(|| script.name.clone())),
            ),
            (String::from("version"), Json::whole(prepared.version)),
            (String::from("prepared"), Json::text(share.name())),
        ];
        if let Some(hidden) = &script.hidden {
            members.push((String::from("hides"), Json::text(hidden.clone())));
        }
        let sources = prepared
            .sources
            .iter()
            .filter(|seen| !seen.refused)
            .filter_map(|seen| {
                let plain = Snapshot::plain(Path::new(&seen.path)).ok()?;
                let inner: Vec<String> = plain
                    .strip_prefix(site.folder())
                    .ok()?
                    .components()
                    .map(|part| part.as_os_str().to_string_lossy().into_owned())
                    .collect();
                Some(Json::object([
                    ("file", Json::text(inner.join("/"))),
                    ("found", Json::Flag(seen.mark.is_some())),
                ]))
            })
            .collect();
        members.push((String::from("sources"), Json::List(sources)));
        members.push((
            String::from("dependencies"),
            self.server.workshop.crates.described(),
        ));
        match &prepared.outcome {
            Outcome::Ready(program) => {
                let (parameters, returns, media) = Self::described(&program.run);
                if let Some(post) = &program.post {
                    let (parameters, returns, _) = Self::described(post);
                    members.push((
                        String::from("form"),
                        Json::object([
                            ("parameters", parameters),
                            ("returns", Json::text(returns)),
                        ]),
                    ));
                }
                members.extend([
                    (String::from("state"), Json::text("ready")),
                    (String::from("parameters"), parameters),
                    (String::from("returns"), Json::text(returns)),
                    (String::from("content_type"), Json::text(media)),
                    (
                        String::from("library_functions"),
                        Json::object([
                            ("kept", Json::whole(program.kept)),
                            ("translated", Json::whole(program.added)),
                        ]),
                    ),
                ]);
            }
            Outcome::Rejected(trouble, report) => {
                let mistake = Mistake::rejected(*trouble, report, &prepared.notices);
                members.extend([
                    (String::from("state"), Json::text(trouble.name())),
                    (String::from("report"), Json::text(report.clone())),
                    (
                        String::from("error"),
                        self.told_of(&mistake, trouble.status(), Some(prepared.version)),
                    ),
                ]);
            }
        }
        members.push((
            String::from("diagnostics"),
            self.diagnostics(Some(prepared.version), &prepared.notices),
        ));
        Ok(Json::Object(members))
    }

    fn described(entry: &Entry) -> (Json, &'static str, &'static str) {
        let parameters = entry
            .parameters
            .iter()
            .map(|parameter| {
                Json::object([
                    ("name", Json::text(parameter.name.clone())),
                    ("type", Json::text(parameter.shown.clone())),
                    ("example", Json::text(parameter.shape.example())),
                ])
            })
            .collect();
        let (returns, media) = match entry.output {
            Output::Integer { .. } => ("integer", MediaType::TEXT),
            Output::Text { .. } => ("text", MediaType::HTML),
            Output::Page { .. } => ("response", MediaType::HTML),
        };
        (Json::List(parameters), returns, media)
    }

    fn told(bytes: Vec<u8>, cut: bool) -> (&'static str, String) {
        let plain = |text: &str| {
            !text
                .chars()
                .any(|character| character.is_control() && !matches!(character, '\t' | '\n' | '\r'))
        };
        let whole = match std::str::from_utf8(&bytes) {
            Ok(_) => bytes.len(),
            Err(error) if cut && error.error_len().is_none() => error.valid_up_to(),
            Err(_) => return ("base64", Base64::encode(&bytes)),
        };
        match std::str::from_utf8(&bytes[..whole]) {
            Ok(text) if plain(text) => ("utf-8", text.to_owned()),
            _ => ("base64", Base64::encode(&bytes)),
        }
    }

    fn shown(&self, mut response: Response) -> Result<Json, Refusal> {
        let error = self.mistake(&response);
        let (body, bytes) = match response.stream.take() {
            Some((file, length)) => {
                let mut body = Vec::new();
                file.take(Self::LIMIT as u64)
                    .read_to_end(&mut body)
                    .map_err(|error| {
                        Refusal::Failed(format!("the file cannot be read: {error}"))
                    })?;
                (body, length)
            }
            None => {
                let length = response.body.len() as u64;
                response.body.truncate(Self::LIMIT);
                (response.body, length)
            }
        };
        let truncated = bytes > body.len() as u64;
        let (encoding, text) = Self::told(body, truncated);
        let headers = response
            .headers
            .iter()
            .map(|(name, value)| ((*name).to_owned(), Json::text(value.clone())))
            .collect();
        let mut answer = vec![
            (
                String::from("status"),
                Json::whole(response.status.number()),
            ),
            (String::from("content_type"), Json::text(response.media)),
            (String::from("headers"), Json::Object(headers)),
            (String::from("body"), Json::text(text)),
            (String::from("encoding"), Json::text(encoding)),
            (String::from("bytes"), Json::whole(bytes)),
            (String::from("truncated"), Json::Flag(truncated)),
            (
                String::from("printed"),
                Json::text(String::from_utf8_lossy(
                    &response.printed[..response.printed.len().min(Self::LIMIT)],
                )),
            ),
            (
                String::from("printed_bytes"),
                Json::whole(response.printed.len()),
            ),
        ];
        if let Some((version, notices)) = response.aside.as_deref().and_then(Aside::noticed) {
            answer.push((
                String::from("diagnostics"),
                self.diagnostics(*version, notices),
            ));
        }
        answer.extend(error.map(|error| (String::from("error"), error)));
        Ok(Json::Object(answer))
    }

    fn mistake(&self, response: &Response) -> Option<Json> {
        let aside = response.aside.as_deref()?;
        let mistake = aside.mistake.as_ref()?;
        let version = aside.noticed().and_then(|(version, _)| *version);
        Some(self.told_of(mistake, response.status, version))
    }

    fn told_of(&self, mistake: &Mistake, status: Status, version: Option<u64>) -> Json {
        let (shown, placed) = (|text: &str| text.to_owned(), |file: &str| self.sited(file));
        mistake.json(status.number(), version, &shown, &placed)
    }

    fn sited(&self, file: &str) -> String {
        let path = Path::new(file);
        let inside = path.is_relative()
            && path
                .components()
                .all(|part| matches!(part, std::path::Component::Normal(_)));
        match inside || file.starts_with('<') {
            true => file.to_owned(),
            false => self.placed(file),
        }
    }

    fn diagnostics(&self, version: Option<u64>, notices: &Notices) -> Json {
        let (shown, placed) = (|text: &str| text.to_owned(), |file: &str| self.placed(file));
        let items = notices
            .items
            .iter()
            .map(|notice| notice.json(&shown, &placed))
            .collect();
        let mut members = Vec::new();
        if let Some(version) = version {
            members.push((String::from("version"), Json::whole(version)));
        }
        members.extend([
            (String::from("items"), Json::List(items)),
            (String::from("truncated"), Json::Flag(notices.truncated)),
            (String::from("omitted"), Json::whole(notices.omitted)),
        ]);
        Json::Object(members)
    }

    fn placed(&self, file: &str) -> String {
        if let Ok(inner) = Path::new(file).strip_prefix(self.server.site.folder()) {
            let parts: Vec<String> = inner
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect();
            return parts.join("/");
        }
        match file.starts_with('<') {
            true => file.to_owned(),
            false => String::from(Self::OUTSIDE),
        }
    }

    fn get(&self, address: &str) -> Result<Json, Refusal> {
        Self::route(address, "address")?;
        self.shown(self.server.reply(&Request::get(address)))
    }

    fn evaluate(&self, source: &str, request: &Request, name: &str) -> Result<Json, Refusal> {
        let plain = name.ends_with(".rs")
            && !Dot::leads(name.as_bytes())
            && !name
                .chars()
                .any(|character| character.is_control() || matches!(character, '/' | '\\'));
        if !plain {
            return Err(Refusal::Invalid(String::from(
                "the argument `name` must be a plain file name that ends in .rs",
            )));
        }
        let server = self.server;
        let started = Instant::now();
        let (outcome, notices) = match server.workshop.built() {
            Ok(built) => {
                let ((outcome, _, notices), _) =
                    server
                        .workshop
                        .examined(name, source, server.site.folder(), built);
                (outcome, notices)
            }
            Err((trouble, report)) => (Outcome::Rejected(trouble, report), Notices::default()),
        };
        let response = match &outcome {
            _ if request.body.len() > Request::FORM_LIMIT => Request::large(Request::FORM_LIMIT),
            Outcome::Ready(program) => server.execute(program, request),
            Outcome::Rejected(trouble, report) => trouble
                .response(report.clone())
                .mistaken(Mistake::rejected(*trouble, report, &notices)),
        }
        .noticed(None, Arc::new(notices));
        server.journal.print(&response.printed);
        server.journal.tagged(
            format!(
                "evaluated {name} in {} ms -> {}",
                started.elapsed().as_millis(),
                response.summary()
            ),
            self.mistake(&response),
        );
        self.shown(response)
    }

    fn files(&self, file: &str) -> Result<Files, Refusal> {
        self.server.site.named(file)?;
        Ok(self.server.files(true, Access::PREFIX))
    }

    fn absent(files: &Files, file: &str) -> Refusal {
        match files.dangles(file.as_bytes()) {
            true => Site::denied(file),
            false => Refusal::Missing(format!("there is no file {file}")),
        }
    }

    fn refused(file: &str, doing: &str, mishap: Mishap) -> Refusal {
        match mishap {
            Mishap::Outside(_) | Mishap::Hidden(_) => Site::denied(file),
            Mishap::Code(Files::MISSING | Files::NO_FOLDER) => {
                Refusal::Missing(format!("there is no file {file}"))
            }
            Mishap::Code(code) => Refusal::Failed(format!(
                "{file} cannot be {doing}: {}",
                io::Error::from_raw_os_error(code)
            )),
            Mishap::Unbound(_) => Refusal::Failed(format!(
                "{file} cannot be {doing} on a file system that names no file relative to an open folder (through `/proc/self/fd` or `/.vol`)"
            )),
            _ => Refusal::Failed(format!("{file} cannot be {doing}")),
        }
    }

    fn read(&self, file: &str) -> Result<Json, Refusal> {
        let files = self.files(file)?;
        let options = Files::unfollowed(false);
        let (opened, data) = files
            .followed(files.platform.here, file.as_bytes(), true, |reach| {
                match reach.folder.symlink_metadata(&reach.name) {
                    Ok(data) if data.is_symlink() => return Err(Mishap::Code(Files::LOOP)),
                    Ok(data) if data.is_file() => {}
                    _ => return Err(Mishap::Code(Files::MISSING)),
                }
                let opened = reach
                    .folder
                    .open_file_with(&reach.name, &options)
                    .map_err(Files::failed)?;
                let data = opened.metadata().map_err(Files::failed)?;
                Ok((opened, data))
            })
            .map_err(|mishap| match mishap {
                Mishap::Code(Files::MISSING | Files::NO_FOLDER) => Self::absent(&files, file),
                other => Self::refused(file, "read", other),
            })?;
        if !data.is_file() {
            return Err(Refusal::Missing(format!("there is no file {file}")));
        }
        if data.len() > Self::LIMIT as u64 {
            return Err(Refusal::Invalid(format!(
                "{file} has {} bytes, and `read` returns at most {}",
                data.len(),
                Self::LIMIT
            )));
        }
        let mut content = Vec::new();
        opened
            .take(Self::LIMIT as u64)
            .read_to_end(&mut content)
            .map_err(|error| Refusal::Failed(format!("{file} cannot be read: {error}")))?;
        let bytes = content.len();
        let (encoding, text) = Self::told(content, false);
        Ok(Json::object([
            ("file", Json::text(file)),
            ("content", Json::text(text)),
            ("encoding", Json::text(encoding)),
            ("bytes", Json::whole(bytes)),
        ]))
    }

    fn write(&self, file: &str, content: &str, encoding: &str) -> Result<Json, Refusal> {
        let decoded;
        let content = match encoding {
            "utf-8" => content.as_bytes(),
            "base64" => {
                decoded = Base64::decode(content).ok_or_else(|| {
                    Refusal::Invalid(String::from("the argument `content` is not valid base64"))
                })?;
                decoded.as_slice()
            }
            _ => {
                return Err(Refusal::Invalid(String::from(
                    "the argument `encoding` must be utf-8 or base64",
                )));
            }
        };
        if content.len() > Self::LIMIT {
            return Err(Refusal::Invalid(format!(
                "the content has {} bytes, and `write` takes at most {}",
                content.len(),
                Self::LIMIT
            )));
        }
        let files = self.files(file)?;
        if files.dangles(file.as_bytes()) {
            return Err(Site::denied(file));
        }
        let refused = |mishap| match mishap {
            Mishap::Code(code) => Refusal::Failed(format!(
                "{file} cannot be written: {}",
                io::Error::from_raw_os_error(code)
            )),
            other => Self::refused(file, "written", other),
        };
        files.made(file.as_bytes()).map_err(refused)?;
        let options = Files::unfollowed(true);
        let created = files
            .followed(files.platform.here, file.as_bytes(), true, |reach| {
                let created = Files::missing(reach);
                let mut opened = reach
                    .folder
                    .open_file_with(&reach.name, &options)
                    .map_err(Files::failed)?;
                opened.write_all(content).map_err(Files::failed)?;
                Ok(created)
            })
            .map_err(refused)?;
        self.server.journal.note(format!(
            "wrote {file} ({} bytes{})",
            content.len(),
            if created { ", new" } else { "" }
        ));
        Ok(Json::object([
            ("file", Json::text(file)),
            ("bytes", Json::whole(content.len())),
            ("created", Json::Flag(created)),
        ]))
    }

    fn moved(&self, from: &str, to: &str) -> Result<Json, Refusal> {
        let files = self.files(from)?;
        let failed =
            |error: io::Error| Refusal::Failed(format!("{from} cannot be moved to {to}: {error}"));
        let source = match files.parent(from.as_bytes()) {
            Ok(source) => Some(source),
            Err(Mishap::Code(_)) if files.dangles(from.as_bytes()) => {
                return Err(Site::denied(from));
            }
            Err(Mishap::Code(Files::MISSING | Files::NO_FOLDER)) => None,
            Err(Mishap::Code(code)) => return Err(failed(io::Error::from_raw_os_error(code))),
            Err(mishap) => return Err(Self::refused(from, "moved", mishap)),
        };
        let found = source
            .as_ref()
            .and_then(|source| source.folder.symlink_metadata(&source.name).ok());
        if found.as_ref().is_some_and(fs::Metadata::is_symlink) {
            return Err(Refusal::Invalid(format!(
                "{from} is a link, and `move` moves no links: where a link leads depends on where it lies"
            )));
        }
        self.server.site.named(to)?;
        if files.barred(to.as_bytes()) {
            return Err(Site::denied(to));
        }
        let target = match files.parent(to.as_bytes()) {
            Ok(target) => Some(target),
            Err(Mishap::Code(_)) => None,
            Err(mishap) => return Err(Self::refused(to, "moved", mishap)),
        };
        let (Some(source), Some(_)) = (source, found) else {
            return Err(Refusal::Missing(format!("there is no file {from}")));
        };
        if let Some(target) = &target
            && target.folder.symlink_metadata(&target.name).is_ok()
        {
            return Err(Refusal::Invalid(format!(
                "{to} exists already, and `move` replaces nothing"
            )));
        }
        if Path::new(to).starts_with(from) {
            return Err(Refusal::Invalid(format!("{to} lies inside {from}")));
        }
        let refused = |mishap| match mishap {
            Mishap::Code(code) => failed(io::Error::from_raw_os_error(code)),
            other => Self::refused(to, "moved", other),
        };
        let target = match target {
            Some(target) => target,
            None => {
                files.made(to.as_bytes()).map_err(refused)?;
                files.parent(to.as_bytes()).map_err(refused)?
            }
        };
        source
            .folder
            .rename(&source.name, &target.folder, &target.name)
            .map_err(failed)?;
        self.server.workshop.tidy();
        self.server.journal.note(format!("moved {from} to {to}"));
        Ok(Json::object([
            ("from", Json::text(from)),
            ("to", Json::text(to)),
            ("moved", Json::Flag(true)),
        ]))
    }

    fn remove(&self, file: &str) -> Result<Json, Refusal> {
        let files = self.files(file)?;
        let reach = files
            .parent(file.as_bytes())
            .map_err(|mishap| match mishap {
                Mishap::Code(Files::MISSING | Files::NO_FOLDER) => Self::absent(&files, file),
                other => Self::refused(file, "removed", other),
            })?;
        let data = reach
            .folder
            .symlink_metadata(&reach.name)
            .map_err(|_| Refusal::Missing(format!("there is no file {file}")))?;
        let failed =
            |error: io::Error| Refusal::Failed(format!("{file} cannot be removed: {error}"));
        if data.is_dir() {
            reach
                .folder
                .remove_dir(&reach.name)
                .map_err(|error| match error.kind() {
                    io::ErrorKind::DirectoryNotEmpty => {
                        Refusal::Invalid(format!("the folder {file} is not empty"))
                    }
                    _ => failed(error),
                })?;
        } else {
            reach.folder.remove_file(&reach.name).map_err(failed)?;
        }
        self.server.workshop.tidy();
        self.server.journal.note(format!("removed {file}"));
        Ok(Json::object([
            ("file", Json::text(file)),
            ("removed", Json::Flag(true)),
        ]))
    }

    fn log(&self, after: Option<u64>, limit: u64) -> Json {
        let most = usize::try_from(limit.min(1_000)).unwrap_or(1_000);
        let (last, lines) = self.server.journal.told(after, most);
        let lines = lines
            .into_iter()
            .map(|(number, text, tag)| {
                let mut members = vec![
                    (String::from("number"), Json::whole(number)),
                    (String::from("text"), Json::text(text)),
                ];
                members.extend(tag.map(|tag| (String::from("error"), tag)));
                Json::Object(members)
            })
            .collect();
        Json::object([("last", Json::whole(last)), ("lines", Json::List(lines))])
    }
}

struct Access {
    token: String,
    hosts: [String; 2],
}

impl Access {
    const PREFIX: &'static str = "/.rusterpret/";
    const SETTING: &'static str = "RUSTERPRET_TOKEN";

    fn open(port: u16) -> (Access, bool) {
        let given = std::env::var(Self::SETTING).ok().filter(|token| {
            !token.is_empty() && token.chars().all(|character| character.is_ascii_graphic())
        });
        let own = given.is_none();
        let access = Access {
            token: given.unwrap_or_else(Self::random),
            hosts: Self::hosts(port),
        };
        (access, own)
    }

    fn random() -> String {
        let mut bytes = [0u8; 16];
        let system =
            fs::File::open("/dev/urandom").and_then(|mut source| source.read_exact(&mut bytes));
        if system.is_err() {
            for half in bytes.chunks_mut(8) {
                half.copy_from_slice(&RandomState::new().build_hasher().finish().to_le_bytes());
            }
        }
        bytes.iter().fold(String::new(), |mut token, byte| {
            let _ = write!(token, "{byte:02x}");
            token
        })
    }

    fn addressed(hosts: &[String], request: &Request) -> bool {
        let local = matches!(request.header("host"), Ok(Some(host)) if hosts.iter().any(|known| known == host));
        let origin = match request.header("origin") {
            Ok(None) => true,
            Ok(Some(origin)) => hosts
                .iter()
                .any(|known| origin.strip_prefix("http://") == Some(known.as_str())),
            Err(()) => false,
        };
        let fetched = !matches!(
            request.header("sec-fetch-site"),
            Ok(Some("cross-site" | "same-site")) | Err(())
        );
        local && origin && fetched
    }

    fn hosts(port: u16) -> [String; 2] {
        [format!("127.0.0.1:{port}"), format!("localhost:{port}")]
    }

    fn same(left: &str, right: &str) -> bool {
        left.len() == right.len()
            && left
                .bytes()
                .zip(right.bytes())
                .fold(0u8, |difference, (one, other)| difference | (one ^ other))
                == 0
    }

    fn refusal(&self, request: &Request) -> Option<Response> {
        let refused =
            |status, kind: &str, message: &str| Some(Self::refused(status, kind, message));
        if !Self::addressed(&self.hosts, request) {
            return refused(
                Status::Forbidden,
                "denied",
                "This interface answers only requests that are addressed to 127.0.0.1 or localhost and that come from no other origin.",
            );
        }
        let token = request
            .header("authorization")
            .ok()
            .flatten()
            .and_then(|value| value.strip_prefix("Bearer "));
        if !token.is_some_and(|token| Self::same(token, &self.token)) {
            return refused(
                Status::Unauthorized,
                "unauthorized",
                "This interface needs the token of the server: Authorization: Bearer <token>.",
            )
            .map(|response| response.header("WWW-Authenticate", "Bearer"));
        }
        Self::misshaped(request)
    }

    fn refused(status: Status, kind: &str, message: &str) -> Response {
        let error = Json::object([("kind", Json::text(kind)), ("message", Json::text(message))]);
        Response::json(status, &Json::object([("error", error)]))
    }

    fn misshaped(request: &Request) -> Option<Response> {
        let json = request
            .header("content-type")
            .ok()
            .flatten()
            .is_some_and(|media| {
                media
                    .split(';')
                    .next()
                    .is_some_and(|kind| kind.trim().eq_ignore_ascii_case(MediaType::JSON))
            });
        match request.method.as_str() {
            "GET" => None,
            "POST" if json || request.body.is_empty() => None,
            "POST" => Some(Self::refused(
                Status::UnsupportedMediaType,
                "invalid",
                "The body of a POST request must be JSON: Content-Type: application/json.",
            )),
            _ => Some(
                Self::refused(
                    Status::MethodNotAllowed,
                    "invalid",
                    "Only GET and POST are supported.",
                )
                .header("Allow", "GET, POST"),
            ),
        }
    }
}

struct Prompt {
    name: &'static str,
    title: &'static str,
    summary: &'static str,
    arguments: &'static [(&'static str, &'static str)],
    text: &'static str,
}

impl Prompt {
    const ALL: [Prompt; 3] = [
        Prompt {
            name: "new-page",
            title: "Create a page",
            summary: "Write a new page, check that it compiles and run it.",
            arguments: &[
                (
                    "address",
                    "Address the page shall answer at, for example /hello or /shop/cart.",
                ),
                ("purpose", "What the page shall do."),
            ],
            text: concat!(
                "Create a Rusterpret page at the address {address}. It shall do this: {purpose}\n\nWork with the tools of this server:\n1. Call `pages` to see which files exist and which address belongs to which file. The page for /name is the file name.rs, the page for a folder is its index.rs.\n2. Write the file with `write`. A page is a Rust file with `pub fn run` ",
                entry_rule!(),
                ". The parameters of `run` are the query parameters of the address, by name. An integer is sent as plain text, text as HTML.\n3. Call `describe` for {address}. If `state` is not `ready`, read `report`, correct the file and describe it again.\n4. Call `run` with example values for every parameter and check `status` and `body`. Status 500 carries a panic message. Status 501 names something the interpreter cannot run yet: write that part another way.\n5. Say which file you wrote and with which address it is called."
            ),
        },
        Prompt {
            name: "fix-page",
            title: "Repair a page",
            summary: "Find out why a page does not answer as it should and correct its source.",
            arguments: &[("page", "Address of the page, for example /double.")],
            text: "The page {page} does not answer as it should. Find the cause and repair it.\n\nWork with the tools of this server:\n1. Call `describe` for {page}. `state` says whether it compiles, `report` carries the compiler's diagnostic, `diagnostics` the same and the warnings as data with file, line and column, `sources` lists the files it is built from.\n2. Read these files with `read`.\n3. Call `run` with the values that go wrong. `status`, `body` and `printed` show what a browser gets, and `log` shows what the server wrote.\n4. Correct the source with `write` and run the page again until it answers as it should.\n5. Say what was wrong and what you changed.",
        },
        Prompt {
            name: "explain-page",
            title: "Explain a page",
            summary: "Say what a page does, which parameters it takes and from which files it is built.",
            arguments: &[("page", "Address of the page, for example /double.")],
            text: "Explain what the page {page} does.\n\nWork with the tools of this server:\n1. Call `describe` for {page} to see its parameters with their Rust types and the files it is built from.\n2. Read these files with `read`.\n3. Call `run` with a few example values and look at the answers.\n4. Say what each parameter means, what the page returns, and which file holds which part.",
        },
    ];

    fn json(&self) -> Json {
        let arguments = self
            .arguments
            .iter()
            .map(|(name, summary)| {
                Json::object([
                    ("name", Json::text(*name)),
                    ("description", Json::text(*summary)),
                    ("required", Json::Flag(true)),
                ])
            })
            .collect();
        Json::object([
            ("name", Json::text(self.name)),
            ("title", Json::text(self.title)),
            ("description", Json::text(self.summary)),
            ("arguments", Json::List(arguments)),
        ])
    }

    fn filled(&self, given: Option<&Json>) -> Result<String, String> {
        let members = match given {
            None | Some(Json::Null) => &[],
            Some(given) => given
                .members()
                .ok_or("Invalid params: `arguments` must be an object")?,
        };
        if let Some((name, _)) = members
            .iter()
            .find(|(name, _)| !self.arguments.iter().any(|(known, _)| known == name))
        {
            return Err(format!(
                "Invalid params: the prompt `{}` takes no argument `{name}`",
                self.name
            ));
        }
        let mut text = String::new();
        for (index, part) in self.text.split(['{', '}']).enumerate() {
            if index % 2 == 0 {
                text.push_str(part);
                continue;
            }
            let value = members
                .iter()
                .find(|(name, _)| name == part)
                .map(|(_, value)| value);
            match value {
                Some(Json::Text(value)) if !value.trim().is_empty() => text.push_str(value),
                Some(Json::Text(_)) | None => {
                    return Err(format!(
                        "Invalid params: the prompt `{}` needs the argument `{part}`",
                        self.name
                    ));
                }
                Some(_) => {
                    return Err(format!(
                        "Invalid params: the argument `{part}` must be a string"
                    ));
                }
            }
        }
        Ok(text)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Era {
    Legacy,
    Modern,
}

struct Rpc {
    code: i64,
    message: String,
    data: Option<Json>,
    status: Status,
}

impl Rpc {
    const PARSE: i64 = -32700;
    const REQUEST: i64 = -32600;
    const METHOD: i64 = -32601;
    const PARAMS: i64 = -32602;
    const INTERNAL: i64 = -32603;
    const GONE: i64 = -32002;
    const HEADERS: i64 = -32020;
    const VERSION: i64 = -32022;

    fn new(code: i64, message: impl Into<String>) -> Rpc {
        Rpc {
            code,
            message: message.into(),
            data: None,
            status: match code {
                Self::PARSE | Self::REQUEST | Self::HEADERS | Self::VERSION => Status::BadRequest,
                _ => Status::Ok,
            },
        }
    }

    fn answered(mut self, status: Status) -> Rpc {
        self.status = status;
        self
    }

    fn json(&self, id: Option<&Json>) -> Json {
        let mut error = vec![
            (String::from("code"), Json::whole(self.code)),
            (String::from("message"), Json::text(self.message.clone())),
        ];
        if let Some(data) = &self.data {
            error.push((String::from("data"), data.clone()));
        }
        let mut members = vec![(String::from("jsonrpc"), Json::text("2.0"))];
        if let Some(id) = id {
            members.push((String::from("id"), id.clone()));
        }
        members.push((String::from("error"), Json::Object(error)));
        Json::Object(members)
    }
}

trait Desk {
    fn call(&self, name: &str, given: &Json) -> Result<Json, Refusal>;

    fn place(&self) -> (PathBuf, bool);
}

impl Desk for Server {
    fn call(&self, name: &str, given: &Json) -> Result<Json, Refusal> {
        Control { server: self }.call(name, given)
    }

    fn place(&self) -> (PathBuf, bool) {
        (self.site.root.clone(), self.site.single.is_some())
    }
}

struct Mcp<'a> {
    desk: &'a dyn Desk,
}

impl Mcp<'_> {
    const MODERN: &'static str = "2026-07-28";
    const LEGACY: [&'static str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
    const VERSION: &'static str = "io.modelcontextprotocol/protocolVersion";
    const CAPABILITIES: &'static str = "io.modelcontextprotocol/clientCapabilities";
    const IDENTITY: &'static str = "io.modelcontextprotocol/serverInfo";
    const NAMED: [(&'static str, &'static str); 3] = [
        ("tools/call", "name"),
        ("resources/read", "uri"),
        ("prompts/get", "name"),
    ];
    const SOURCE: &'static str = "text/x-rust";
    const STABLE: u64 = 3_600_000;
    const BATCH: usize = 16;
    const INSTRUCTIONS: &'static str = concat!(
        "Rusterpret serves a folder of Rust files as web pages without a build step. Every .rs file with `pub fn run` is a page. Its entry points `pub fn run` and, for a form, `pub fn post` are functions ",
        entry_rule!(),
        ". The parameters are taken by name from the query of the address, or from the fields of the form. `pages` lists them, `describe` shows the parameters of a page and whether it compiles, `run` calls it, or sends it a form when `form` is given, which `pub fn post` of the page answers, `read` and `write` edit its source, and the next `run` executes the new code. `move` renames a file, `remove` deletes one. `evaluate` runs a source text without writing a file, `get` answers any address as a browser gets it, `log` shows what pages printed, `about` says where a browser reaches the site. A result carries the HTTP status a browser would get: 500 with the compiler's diagnostic or a panic message, 501 when the program reaches something the interpreter cannot run yet. `diagnostics` gives the warnings and errors of the compiler as data, with the `version` of the prepared page they belong to."
    );

    fn serve(server: &Server) -> ExitCode {
        server.workshop.workers.warm();
        let mcp = Mcp { desk: server };
        let limit = Request::BODY_LIMIT as u64 + 1;
        let mut input = io::stdin().lock();
        let mut out = io::stdout().lock();
        let mut line = Vec::new();
        loop {
            line.clear();
            if !matches!((&mut input).take(limit).read_until(b'\n', &mut line), Ok(count) if count > 0)
            {
                return ExitCode::SUCCESS;
            }
            let mut ended = line.ends_with(b"\n");
            let oversized = !ended && line.len() as u64 == limit;
            while oversized && !ended {
                line.clear();
                match (&mut input).take(limit).read_until(b'\n', &mut line) {
                    Ok(count) if count > 0 => ended = line.ends_with(b"\n"),
                    _ => return ExitCode::SUCCESS,
                }
            }
            let reply = if oversized {
                Some(Rpc::new(Rpc::REQUEST, "Invalid request: the message is too large").json(None))
            } else {
                match std::str::from_utf8(&line) {
                    Ok(text) if text.trim().is_empty() => None,
                    Ok(text) => panic::catch_unwind(AssertUnwindSafe(|| mcp.line(text)))
                        .unwrap_or_else(|_| {
                            let asked = Json::parse(text);
                            let id = asked.as_ref().and_then(|asked| asked.get("id"));
                            let error = Rpc::new(
                                Rpc::INTERNAL,
                                "Internal error: the server panicked while it answered",
                            );
                            id.map(|id| (error.json(Some(id)), None))
                        })
                        .map(|(reply, _)| reply),
                    Err(_) => Some(Rpc::new(Rpc::PARSE, "Parse error").json(None)),
                }
            };
            if let Some(reply) = reply {
                let mut text = reply.render();
                text.push('\n');
                if out
                    .write_all(text.as_bytes())
                    .and_then(|()| out.flush())
                    .is_err()
                {
                    return ExitCode::SUCCESS;
                }
            }
        }
    }

    fn line(&self, text: &str) -> Option<(Json, Option<Rpc>)> {
        match Json::parse(text) {
            Some(message) => self.answers(&message),
            None => {
                let error = Rpc::new(Rpc::PARSE, "Parse error");
                Some((error.json(None), Some(error)))
            }
        }
    }

    fn answers(&self, message: &Json) -> Option<(Json, Option<Rpc>)> {
        let Json::List(batch) = message else {
            return self.answer(message);
        };
        if batch.is_empty() || batch.len() > Self::BATCH {
            let error = Rpc::new(
                Rpc::REQUEST,
                format!(
                    "Invalid request: an array carries 1 to {} messages",
                    Self::BATCH
                ),
            );
            return Some((error.json(None), Some(error)));
        }
        let later = |one: &Json| {
            let meta = one.get("params").and_then(|params| params.get("_meta"));
            one.get("method").and_then(Json::as_text) == Some("server/discover")
                || meta.is_some_and(|meta| meta.get(Self::VERSION).is_some())
        };
        let replies: Vec<Json> = batch
            .iter()
            .filter_map(|one| {
                if later(one) {
                    let error = Rpc::new(
                        Rpc::REQUEST,
                        "Invalid request: the revision 2026-07-28 has no arrays of messages",
                    );
                    let id = one
                        .get("id")
                        .filter(|id| matches!(id, Json::Text(_) | Json::Number(_)));
                    return one.get("id").map(|_| error.json(id));
                }
                self.answer(one).map(|(reply, _)| reply)
            })
            .collect();
        (!replies.is_empty()).then_some((Json::List(replies), None))
    }

    fn answer(&self, message: &Json) -> Option<(Json, Option<Rpc>)> {
        let id = message
            .get("id")
            .filter(|id| matches!(id, Json::Text(_) | Json::Number(_)));
        let method = message.get("method").and_then(Json::as_text);
        let sound = message.get("jsonrpc").and_then(Json::as_text) == Some("2.0")
            && message.get("id").is_none_or(|_| id.is_some());
        let Some(method) = method.filter(|_| sound) else {
            let reply = message.get("result").is_some() || message.get("error").is_some();
            if reply && sound {
                return None;
            }
            let error = Rpc::new(Rpc::REQUEST, "Invalid request");
            return Some((error.json(id), Some(error)));
        };
        let id = id?;
        let empty = Json::Object(Vec::new());
        let params = message.get("params").unwrap_or(&empty);
        match self.dispatch(method, params) {
            Ok(result) => Some((
                Json::object([
                    ("jsonrpc", Json::text("2.0")),
                    ("id", id.clone()),
                    ("result", result),
                ]),
                None,
            )),
            Err(error) => Some((error.json(Some(id)), Some(error))),
        }
    }

    fn era(method: &str, params: &Json) -> Result<Era, Rpc> {
        let meta = params.get("_meta");
        let version = meta.and_then(|meta| meta.get(Self::VERSION));
        if version.is_none() && method != "server/discover" {
            return Ok(Era::Legacy);
        }
        let requested = version.and_then(Json::as_text).ok_or_else(|| {
            Rpc::new(
                Rpc::PARAMS,
                format!("Invalid params: `_meta` needs `{}`", Self::VERSION),
            )
            .answered(Status::BadRequest)
        })?;
        if requested != Self::MODERN {
            return Err(Rpc {
                data: Some(Json::object([
                    ("supported", Json::List(vec![Json::text(Self::MODERN)])),
                    ("requested", Json::text(requested)),
                ])),
                ..Rpc::new(Rpc::VERSION, "Unsupported protocol version")
            });
        }
        let capable = meta
            .and_then(|meta| meta.get(Self::CAPABILITIES))
            .is_some_and(|capabilities| capabilities.members().is_some());
        if !capable {
            return Err(Rpc::new(
                Rpc::PARAMS,
                format!("Invalid params: `_meta` needs `{}`", Self::CAPABILITIES),
            )
            .answered(Status::BadRequest));
        }
        Ok(Era::Modern)
    }

    fn identity() -> Json {
        Json::object([
            ("name", Json::text("rusterpret")),
            ("title", Json::text("Rusterpret")),
            ("version", Json::text(env!("CARGO_PKG_VERSION"))),
        ])
    }

    fn capabilities() -> Json {
        Json::object([
            ("tools", Json::Object(Vec::new())),
            ("resources", Json::Object(Vec::new())),
            ("prompts", Json::Object(Vec::new())),
        ])
    }

    fn complete(era: Era, mut members: Vec<(String, Json)>, cache: Option<(u64, &str)>) -> Json {
        if era == Era::Modern {
            members.insert(0, (String::from("resultType"), Json::text("complete")));
            if let Some((ttl, scope)) = cache {
                members.push((String::from("ttlMs"), Json::whole(ttl)));
                members.push((String::from("cacheScope"), Json::text(scope)));
            }
            members.push((
                String::from("_meta"),
                Json::object([(Self::IDENTITY, Self::identity())]),
            ));
        }
        Json::Object(members)
    }

    fn dispatch(&self, method: &str, params: &Json) -> Result<Json, Rpc> {
        let era = Self::era(method, params)?;
        let unknown = || {
            Rpc::new(Rpc::METHOD, format!("Method not found: {method}")).answered(match era {
                Era::Modern => Status::NotFound,
                Era::Legacy => Status::Ok,
            })
        };
        let first = |name: &str| match params.get("cursor") {
            None | Some(Json::Null) => Ok(()),
            Some(_) => Err(Rpc::new(
                Rpc::PARAMS,
                format!("Invalid params: `{name}` has one page and takes no cursor"),
            )),
        };
        match (method, era) {
            ("initialize", Era::Legacy) => {
                let requested = params.get("protocolVersion").and_then(Json::as_text);
                let version = Self::LEGACY
                    .into_iter()
                    .find(|known| Some(*known) == requested)
                    .unwrap_or(Self::LEGACY[0]);
                Ok(Json::object([
                    ("protocolVersion", Json::text(version)),
                    ("capabilities", Self::capabilities()),
                    ("serverInfo", Self::identity()),
                    ("instructions", Json::text(Self::INSTRUCTIONS)),
                ]))
            }
            ("ping", Era::Legacy) => Ok(Json::Object(Vec::new())),
            ("server/discover", Era::Modern) => Ok(Self::complete(
                era,
                vec![
                    (
                        String::from("supportedVersions"),
                        Json::List(vec![Json::text(Self::MODERN)]),
                    ),
                    (String::from("capabilities"), Self::capabilities()),
                    (String::from("instructions"), Json::text(Self::INSTRUCTIONS)),
                ],
                Some((Self::STABLE, "public")),
            )),
            ("tools/list", _) => {
                first(method)?;
                let tools = Control::OPERATIONS.iter().map(Self::tool).collect();
                Ok(Self::complete(
                    era,
                    vec![(String::from("tools"), Json::List(tools))],
                    Some((Self::STABLE, "public")),
                ))
            }
            ("tools/call", _) => self.call(era, params),
            ("resources/list", _) => {
                first(method)?;
                Ok(Self::complete(
                    era,
                    vec![(String::from("resources"), Json::List(self.resources()))],
                    Some((0, "private")),
                ))
            }
            ("resources/templates/list", _) => {
                first(method)?;
                Ok(Self::complete(
                    era,
                    vec![(
                        String::from("resourceTemplates"),
                        Json::List(self.templates()),
                    )],
                    Some((Self::STABLE, "public")),
                ))
            }
            ("resources/read", _) => self.resource(era, params),
            ("prompts/list", _) => {
                first(method)?;
                let prompts = Prompt::ALL.iter().map(Prompt::json).collect();
                Ok(Self::complete(
                    era,
                    vec![(String::from("prompts"), Json::List(prompts))],
                    Some((Self::STABLE, "public")),
                ))
            }
            ("prompts/get", _) => {
                let name = params
                    .get("name")
                    .and_then(Json::as_text)
                    .ok_or_else(|| Rpc::new(Rpc::PARAMS, "Invalid params: `name` is missing"))?;
                let prompt = Prompt::ALL
                    .iter()
                    .find(|prompt| prompt.name == name)
                    .ok_or_else(|| Rpc::new(Rpc::PARAMS, format!("Unknown prompt: {name}")))?;
                let text = prompt
                    .filled(params.get("arguments"))
                    .map_err(|message| Rpc::new(Rpc::PARAMS, message))?;
                let message = Json::object([
                    ("role", Json::text("user")),
                    (
                        "content",
                        Json::object([("type", Json::text("text")), ("text", Json::text(text))]),
                    ),
                ]);
                Ok(Self::complete(
                    era,
                    vec![
                        (String::from("description"), Json::text(prompt.summary)),
                        (String::from("messages"), Json::List(vec![message])),
                    ],
                    None,
                ))
            }
            _ => Err(unknown()),
        }
    }

    fn tool(operation: &Operation) -> Json {
        Json::object([
            ("name", Json::text(operation.name)),
            ("title", Json::text(operation.title)),
            ("description", Json::text(operation.summary)),
            (
                "inputSchema",
                Json::parse(operation.input).unwrap_or(Json::Null),
            ),
            (
                "outputSchema",
                Json::parse(operation.output).unwrap_or(Json::Null),
            ),
            (
                "annotations",
                Json::object([
                    ("readOnlyHint", Json::Flag(operation.reads_only())),
                    ("destructiveHint", Json::Flag(!operation.reads_only())),
                    ("openWorldHint", Json::Flag(false)),
                ]),
            ),
        ])
    }

    fn call(&self, era: Era, params: &Json) -> Result<Json, Rpc> {
        let name = params
            .get("name")
            .and_then(Json::as_text)
            .ok_or_else(|| Rpc::new(Rpc::PARAMS, "Invalid params: `name` is missing"))?;
        if Control::operation(name).is_none() {
            return Err(Rpc::new(Rpc::PARAMS, format!("Unknown tool: {name}")));
        }
        let empty = Json::Object(Vec::new());
        let given = match params.get("arguments") {
            None | Some(Json::Null) => &empty,
            Some(given) if given.members().is_some() => given,
            Some(_) => {
                return Err(Rpc::new(
                    Rpc::PARAMS,
                    "Invalid params: `arguments` must be an object",
                ));
            }
        };
        let (text, structured) = match self.desk.call(name, given) {
            Ok(result) => (result.render(), Some(result)),
            Err(refusal) => (refusal.json().render(), None),
        };
        let mut members = vec![(
            String::from("content"),
            Json::List(vec![Json::object([
                ("type", Json::text("text")),
                ("text", Json::text(text)),
            ])]),
        )];
        let failed = structured.is_none();
        if let Some(structured) = structured {
            members.push((String::from("structuredContent"), structured));
        }
        members.push((String::from("isError"), Json::Flag(failed)));
        Ok(Self::complete(era, members, None))
    }

    fn located(&self, file: &str) -> String {
        let path = match self.desk.place() {
            (root, true) => root,
            (root, false) => root.join(file),
        };
        let segments: Vec<String> = path
            .components()
            .filter_map(|component| match component {
                std::path::Component::Normal(part) => {
                    Some(Request::encode(&part.to_string_lossy()))
                }
                _ => None,
            })
            .collect();
        format!("file:///{}", segments.join("/"))
    }

    fn media(file: &str) -> String {
        if Site::source(Path::new(file)) {
            return String::from(Self::SOURCE);
        }
        let media = MediaType::of(Path::new(file));
        media.split(';').next().unwrap_or(media).to_owned()
    }

    fn templates(&self) -> Vec<Json> {
        if self.desk.place().1 {
            return Vec::new();
        }
        vec![Json::object([
            (
                "uriTemplate",
                Json::text(format!("{}/{{+path}}", self.located(""))),
            ),
            ("name", Json::text("file")),
            ("title", Json::text("A file of the served folder")),
            (
                "description",
                Json::text(
                    "Any file of the served folder by its path, for example index.rs or blog/post.rs.",
                ),
            ),
        ])]
    }

    fn resources(&self) -> Vec<Json> {
        let listed = self.desk.call("pages", &Json::Object(Vec::new()));
        let Some(Json::List(pages)) = listed.as_ref().ok().and_then(|listed| listed.get("pages"))
        else {
            return Vec::new();
        };
        pages
            .iter()
            .filter_map(|page| page.get("file").and_then(Json::as_text))
            .map(|file| {
                Json::object([
                    ("uri", Json::text(self.located(file))),
                    ("name", Json::text(file)),
                    ("mimeType", Json::text(Self::media(file))),
                ])
            })
            .collect()
    }

    fn resource(&self, era: Era, params: &Json) -> Result<Json, Rpc> {
        let uri = params
            .get("uri")
            .and_then(Json::as_text)
            .ok_or_else(|| Rpc::new(Rpc::PARAMS, "Invalid params: `uri` is missing"))?;
        let code = match era {
            Era::Modern => Rpc::PARAMS,
            Era::Legacy => Rpc::GONE,
        };
        let missing = || Rpc {
            data: Some(Json::object([("uri", Json::text(uri))])),
            ..Rpc::new(code, "Resource not found")
        };
        let base = self.located("");
        let file = match self.desk.place() {
            (root, true) if uri == base => root
                .file_name()
                .map(|name| name.to_string_lossy().into_owned()),
            (_, true) => None,
            (_, false) => uri
                .strip_prefix(base.trim_end_matches('/'))
                .and_then(|rest| rest.strip_prefix('/'))
                .and_then(|rest| Request::decode(rest, false)),
        };
        let file = file.ok_or_else(missing)?;
        let asked = Json::object([("file", Json::text(file.clone()))]);
        let read = match self.desk.call("read", &asked) {
            Ok(read) => read,
            Err(Refusal::Failed(message)) => return Err(Rpc::new(Rpc::INTERNAL, message)),
            Err(_) => return Err(missing()),
        };
        let content = read.get("content").cloned().unwrap_or(Json::Null);
        let kind = match read.get("encoding").and_then(Json::as_text) {
            Some("base64") => "blob",
            _ => "text",
        };
        let entry = Json::object([
            ("uri", Json::text(uri)),
            ("mimeType", Json::text(Self::media(&file))),
            (kind, content),
        ]);
        Ok(Self::complete(
            era,
            vec![(String::from("contents"), Json::List(vec![entry]))],
            Some((0, "private")),
        ))
    }

    fn plain(value: &str) -> Option<String> {
        match value
            .strip_prefix("=?base64?")
            .and_then(|rest| rest.strip_suffix("?="))
        {
            Some(encoded) => String::from_utf8(Base64::decode(encoded)?).ok(),
            None => Some(value.to_owned()),
        }
    }

    fn mismatch(request: &Request, message: &Json) -> Option<Rpc> {
        let differs = |header: &str, shown: &str, body: &str| {
            let sent = request.header(header).ok().flatten().and_then(Self::plain);
            (sent.as_deref() != Some(body)).then(|| {
                Rpc::new(
                    Rpc::HEADERS,
                    format!(
                        "Header mismatch: {shown} header value '{}' does not match body value '{body}'",
                        sent.unwrap_or_default()
                    ),
                )
            })
        };
        let empty = Json::Object(Vec::new());
        let params = message.get("params").unwrap_or(&empty);
        let method = message.get("method").and_then(Json::as_text).unwrap_or("");
        let version = params
            .get("_meta")
            .and_then(|meta| meta.get(Self::VERSION))
            .and_then(Json::as_text);
        let sent = request.header("mcp-protocol-version").ok().flatten();
        if version.is_none() && sent != Some(Self::MODERN) && method != "server/discover" {
            let known = sent.is_none_or(|sent| Self::LEGACY.contains(&sent));
            return (!known).then(|| {
                Rpc::new(
                    Rpc::REQUEST,
                    "Invalid request: the MCP-Protocol-Version header names a version this server does not support",
                )
            });
        }
        let named = Self::NAMED
            .iter()
            .find(|(known, _)| *known == method)
            .map(|(_, field)| params.get(field).and_then(Json::as_text).unwrap_or(""));
        differs(
            "mcp-protocol-version",
            "MCP-Protocol-Version",
            version.unwrap_or(""),
        )
        .or_else(|| differs("mcp-method", "Mcp-Method", method))
        .or_else(|| named.and_then(|name| differs("mcp-name", "Mcp-Name", name)))
    }

    fn http(&self, request: &Request) -> Response {
        if request.method != "POST" {
            return Response::json(
                Status::MethodNotAllowed,
                &Rpc::new(
                    Rpc::REQUEST,
                    "Invalid request: this endpoint takes POST only",
                )
                .json(None),
            )
            .header("Allow", "POST");
        }
        let parsed = std::str::from_utf8(&request.body)
            .ok()
            .and_then(Json::parse);
        let Some(message) = parsed else {
            let error = Rpc::new(Rpc::PARSE, "Parse error");
            return Response::json(error.status, &error.json(None));
        };
        let asked = message.get("method").is_some() && message.get("id").is_some();
        if let Some(error) = Self::mismatch(request, &message).filter(|_| asked) {
            return Response::json(error.status, &error.json(message.get("id")));
        }
        match self.answers(&message) {
            Some((reply, None)) => Response::json(Status::Ok, &reply),
            Some((reply, Some(error))) => Response::json(error.status, &reply),
            None => Response::file(MediaType::JSON, Vec::new()).status(Status::Accepted),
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
    journal: Arc<Journal>,
    access: Option<(Access, bool)>,
    address: Option<SocketAddr>,
    hosts: Vec<String>,
}

impl Server {
    const PORT: u16 = 8787;
    const ASKED: usize = 200;
    const PATIENCE: Duration = Duration::from_secs(5);
    const LINGER: Duration = Duration::from_millis(200);
    const DRAIN: Duration = Duration::from_secs(2);

    fn bind(port: u16) -> io::Result<TcpListener> {
        TcpListener::bind((Ipv4Addr::LOCALHOST, port))
    }

    fn announce(&self) {
        let Some(address) = self.address else {
            return;
        };
        self.journal.note(format!(
            "rusterpret {} serving {}",
            env!("CARGO_PKG_VERSION"),
            self.site.label()
        ));
        self.journal.note(format!("http://{address}/"));
        if let Some((access, own)) = &self.access {
            let token = if *own {
                access.token.as_str()
            } else {
                "from RUSTERPRET_TOKEN"
            };
            self.journal.note(format!(
                "api http://{address}{}api and mcp http://{address}{}mcp, token {token}",
                Access::PREFIX,
                Access::PREFIX
            ));
        }
    }

    fn accept(listener: &TcpListener, handle: impl Fn(TcpStream) + Send + Sync + 'static) {
        let handle = Arc::new(handle);
        for connection in listener.incoming() {
            let stream = match connection {
                Ok(stream) => stream,
                Err(error) => {
                    eprintln!("connection not accepted: {error}");
                    continue;
                }
            };
            let handle = Arc::clone(&handle);
            if let Err(error) = thread::Builder::new().spawn(move || handle(stream)) {
                eprintln!("connection not handled: {error}");
            }
        }
    }

    fn listen(self: &Arc<Self>, listener: &TcpListener) {
        let server = Arc::clone(self);
        Self::accept(listener, move |stream| server.handle(stream));
    }

    fn handle(&self, stream: TcpStream) {
        Self::attend(
            stream,
            &self.journal,
            |request| self.awaited(request),
            |request| self.arrived(request),
            |_, response| response,
        );
    }

    fn attend(
        mut stream: TcpStream,
        journal: &Journal,
        awaited: impl Fn(&Request) -> Option<usize>,
        reply: impl Fn(&Request) -> Response,
        unread: impl Fn(&str, Response) -> Response,
    ) {
        let timeouts = stream
            .set_read_timeout(Some(Self::PATIENCE))
            .and_then(|()| stream.set_write_timeout(Some(Self::PATIENCE)));
        if let Err(error) = timeouts {
            eprintln!("connection dropped: {error}");
            return;
        }
        let mut head = Vec::new();
        let read = Request::read(&mut stream, &mut head).and_then(|(mut request, rest)| {
            if let Some(limit) = awaited(&request) {
                request.fill(&mut stream, rest, limit)?;
            }
            Ok(request)
        });
        let response = match read {
            Ok(request) => reply(&request),
            Err(Some(response)) => {
                let response = unread(&Request::aimed(&head), response);
                journal.note(format!("unreadable request -> {}", response.summary()));
                response
            }
            Err(None) => return,
        };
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
        let mut rest = [0u8; 16 * 1024];
        let mut budget = 2 * Request::BODY_LIMIT;
        let patience = Instant::now() + Self::DRAIN;
        while budget > 0 && Instant::now() < patience {
            match stream.read(&mut rest) {
                Ok(count) if count > 0 => budget = budget.saturating_sub(count),
                _ => break,
            }
        }
    }

    fn awaited(&self, request: &Request) -> Option<usize> {
        if request.method != "POST" {
            return None;
        }
        let path = request.route().0;
        if path.starts_with(Access::PREFIX) {
            let (access, _) = self.access.as_ref()?;
            return access
                .refusal(request)
                .is_none()
                .then_some(Request::BODY_LIMIT);
        }
        self.form(request).is_none().then_some(Request::FORM_LIMIT)
    }

    fn form(&self, request: &Request) -> Option<Response> {
        if !Access::addressed(&self.hosts, request) {
            return Some(Response::text(
                Status::Forbidden,
                "A page takes a form only from its own address: a request to 127.0.0.1 or localhost on the port of this server, sent from no other origin.",
            ));
        }
        (!request.form()).then(|| {
            Response::text(
                Status::UnsupportedMediaType,
                format!(
                    "A form is sent as {}. Other encodings, such as multipart/form-data, are not supported yet.",
                    Request::FORM
                ),
            )
        })
    }

    fn arrived(&self, request: &Request) -> Response {
        let asked = request.header("host");
        let open = self.workshop.workers.within.is_empty()
            || (self.access.is_some() && request.route().0.starts_with(Access::PREFIX))
            || matches!(asked, Ok(Some(host)) if self.hosts.iter().any(|known| known == host));
        if open {
            return self.reply(request);
        }
        let asked: String = match asked {
            Ok(Some(host)) => host.chars().take(Self::ASKED).collect(),
            _ => String::from("no single name"),
        };
        let response = Response::text(
            Status::Forbidden,
            format!(
                "While its interface for programs is on, this server answers only requests addressed to {}, and this request asked for {asked}. To reach it under that name, start it with --host {asked}.",
                self.hosts.join(" or ")
            ),
        );
        self.noted(request, response)
    }

    fn reply(&self, request: &Request) -> Response {
        let response = self.respond(request);
        self.noted(request, response)
    }

    fn submitted(&self, request: &Request) -> Response {
        let (path, query) = request.route();
        let response = match request.body.len() > Request::FORM_LIMIT {
            true => Request::large(Request::FORM_LIMIT),
            false => self.served(request, path, query, true),
        };
        self.noted(request, response)
    }

    fn noted(&self, request: &Request, response: Response) -> Response {
        self.journal.print(&response.printed);
        self.journal.tagged(
            format!("{} -> {}", request.summary(), response.summary()),
            Control { server: self }.mistake(&response),
        );
        response
    }

    fn respond(&self, request: &Request) -> Response {
        let (path, query) = request.route();
        if let (Some((access, _)), Some(rest)) = (&self.access, path.strip_prefix(Access::PREFIX)) {
            return access
                .refusal(request)
                .unwrap_or_else(|| self.interface(request, rest, query));
        }
        let posted = match request.method.as_str() {
            "GET" => false,
            "POST" if !path.starts_with(Access::PREFIX) => true,
            _ => {
                return Response::text(
                    Status::MethodNotAllowed,
                    "Only GET and POST are supported.",
                )
                .header("Allow", "GET, POST");
            }
        };
        if let Some(refusal) = posted.then(|| self.form(request)).flatten() {
            return refusal;
        }
        self.served(request, path, query, posted)
    }

    fn files(&self, walled: bool, address: &str) -> Files {
        let walled = walled.then(|| self.site.single.is_some().then(|| self.site.root.clone()));
        Files::new(
            self.site.folder(),
            walled,
            Arc::clone(&self.journal),
            address,
            self.limits.lock,
        )
    }

    fn served(&self, request: &Request, path: &str, query: &str, posted: bool) -> Response {
        let page = self.site.page(path, query);
        if posted && matches!(page, Page::File(_) | Page::Moved(_)) {
            return Response::text(
                Status::MethodNotAllowed,
                "Only a Rust page with `pub fn post` takes a form.",
            )
            .header("Allow", "GET");
        }
        match page.answer(path, self.site.folder()) {
            Ok(response) => response,
            Err(script) => self.script(request, &script),
        }
    }

    fn given(operation: &Operation, request: &Request, query: &str) -> Result<Json, Refusal> {
        let malformed = || Refusal::Invalid(String::from("the body is not valid JSON"));
        if request.method == "POST" {
            if request.body.is_empty() {
                return Ok(Json::Object(Vec::new()));
            }
            let text = std::str::from_utf8(&request.body).map_err(|_| malformed())?;
            return Json::parse(text).ok_or_else(malformed);
        }
        if operation.changes {
            return Err(Refusal::Invalid(format!(
                "`{}` changes files and needs a POST request",
                operation.name
            )));
        }
        let schema = Json::parse(operation.input).unwrap_or(Json::Null);
        let mut members = Vec::new();
        for pair in query.split('&').filter(|pair| !pair.is_empty()) {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            let decoded = Request::decode(name, true).zip(Request::decode(value, true));
            let (name, value) = decoded.ok_or_else(|| {
                Refusal::Invalid(String::from("the query is not valid percent-encoded UTF-8"))
            })?;
            let text = schema
                .get("properties")
                .and_then(|properties| properties.get(&name))
                .and_then(|property| property.get("type"))
                .is_none_or(|kind| kind.as_text() == Some("string"));
            let value = if text {
                Json::Text(value)
            } else {
                Json::parse(&value).ok_or_else(|| {
                    Refusal::Invalid(format!("the value of `{name}` is not valid JSON"))
                })?
            };
            members.push((name, value));
        }
        Ok(Json::Object(members))
    }

    fn interface(&self, request: &Request, rest: &str, query: &str) -> Response {
        let control = Control { server: self };
        if rest == "mcp" {
            return Mcp { desk: self }.http(request);
        }
        if rest == "api" {
            return Response::json(Status::Ok, &Control::index());
        }
        let Some(operation) = rest.strip_prefix("api/").and_then(Control::operation) else {
            return Refusal::Missing(format!("there is nothing at {}{rest}", Access::PREFIX))
                .response();
        };
        Refusal::answer(
            Self::given(operation, request, query)
                .and_then(|given| control.call(operation.name, &given)),
        )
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
            Outcome::Rejected(trouble, report) => trouble
                .response(report.clone())
                .mistaken(Mistake::rejected(*trouble, report, &prepared.notices)),
        };
        let response = response
            .noticed(Some(prepared.version), Arc::clone(&prepared.notices))
            .header("X-Rusterpret-Version", prepared.version.to_string())
            .header("X-Rusterpret-Prepared", share.name());
        match &script.hidden {
            Some(hidden) => response.header("X-Rusterpret-Hidden", hidden.clone()),
            None => response,
        }
    }

    fn execute(&self, program: &Program, request: &Request) -> Response {
        let (entry, source, noun) = match (request.method.as_str(), &program.post) {
            ("POST", Some(post)) => match std::str::from_utf8(&request.body) {
                Ok(body) => (post, body, "Form field"),
                Err(_) => {
                    return Response::text(Status::BadRequest, "The form is not valid UTF-8.");
                }
            },
            ("POST", None) => {
                return Response::text(
                    Status::MethodNotAllowed,
                    "This page takes no form: it has no `pub fn post`.",
                )
                .header("Allow", "GET");
            }
            _ => (&program.run, request.route().1, "Parameter"),
        };
        let mut inputs = Vec::new();
        for parameter in &entry.parameters {
            let name = &parameter.name;
            let given = match Request::field(source, name, noun) {
                Ok(given) => given,
                Err(message) => return Response::text(Status::BadRequest, message),
            };
            let Some(text) = given else {
                if let Some(input) = parameter.shape.missing() {
                    inputs.push(input);
                    continue;
                }
                let example = match entry.name.as_str() {
                    Lowering::RUN => format!(
                        " Example: {}?{name}={}",
                        request.route().0,
                        parameter.shape.example()
                    ),
                    _ => String::new(),
                };
                return Response::text(
                    Status::BadRequest,
                    format!(
                        "{noun} {name} is missing: `{}` takes `{name}: {}`.{example}",
                        entry.name, parameter.shown
                    ),
                );
            };
            match parameter.shape.parse(&text) {
                Some(input) => inputs.push(input),
                None => {
                    return Response::text(
                        Status::BadRequest,
                        format!(
                            "{noun} {name} {}.",
                            parameter.shape.expectation(&parameter.shown)
                        ),
                    );
                }
            }
        }
        let walled = !self.workshop.workers.within.is_empty();
        let files = self.files(walled, request.route().0);
        match Machine::run(program, entry, self.limits, &inputs, &self.arenas, files) {
            Ok(run) => {
                let response = match run.answer {
                    Answer::Text(text) => Response::file(MediaType::HTML, text.into_bytes()),
                    Answer::Number(number) => Response::text(Status::Ok, number),
                    Answer::Page {
                        status,
                        location,
                        body,
                    } => Self::page(entry, status, location, body).unwrap_or_else(|report| {
                        let mistake = Mistake::answered(entry, &report);
                        Trouble::Runtime.response(report).mistaken(mistake)
                    }),
                };
                response
                    .header("X-Rusterpret-Steps", run.steps.to_string())
                    .printing(&run.printed)
            }
            Err(mut failure) => {
                let response = failure
                    .trouble()
                    .response(failure.to_string())
                    .printing(&std::mem::take(&mut failure.printed));
                match Mistake::failed(failure) {
                    Some(mistake) => response.mistaken(mistake),
                    None => response,
                }
            }
        }
    }
}

impl Server {
    const LOCATION: usize = 2048;

    fn page(
        entry: &Entry,
        status: u16,
        location: Option<String>,
        body: String,
    ) -> Result<Response, String> {
        let name = &entry.name;
        let Some(line) = Status::page(status) else {
            return Err(format!(
                "rusterpret: `{name}` answered with the status {status}, which this version does not send. It sends {}.",
                Status::pages()
            ));
        };
        let response = Response::file(MediaType::HTML, body.into_bytes()).status(line);
        match location {
            Some(location) if Self::local(&location) => Ok(response.header("Location", location)),
            Some(location) => Err(format!(
                "rusterpret: `{name}` answered with the location {location:?}, which is not a path on this server. A location starts with a single `/` and holds no spaces or control characters."
            )),
            None if (300..400).contains(&status) => Err(format!(
                "rusterpret: `{name}` answered with the status {status} and no location."
            )),
            None => Ok(response),
        }
    }

    fn local(location: &str) -> bool {
        location.starts_with('/')
            && !location.starts_with("//")
            && !location.starts_with("/\\")
            && location.len() <= Self::LOCATION
            && location
                .chars()
                .all(|character| character.is_ascii_graphic())
    }
}

struct Hull {
    program: PathBuf,
    kernel: PathBuf,
    image: PathBuf,
    memory: u64,
    processors: u64,
}

impl Hull {
    const PORT: u32 = 1024;
    const SOCKET: &'static str = "session.sock";
    const PLAN: &'static str = "machine.json";
    const START: &'static str =
        "reboot=k panic=1 pci=off ro quiet 8250.nr_uarts=0 init=/sbin/rusterpret-guest";
    const MEMORY: u64 = 1024;
    const LARGEST: u64 = 65_536;
    const PROCESSORS: u64 = 1;
    const MOST: u64 = 32;
    const PATIENCE: Duration = Duration::from_secs(30);
    const GREETING: Duration = Duration::from_secs(5);
    const PAUSE: Duration = Duration::from_millis(20);

    fn plan(&self) -> Json {
        let shown = |path: &Path| Json::text(path.display().to_string());
        let start = Json::object([
            ("kernel_image_path", shown(&self.kernel)),
            ("boot_args", Json::text(Self::START)),
        ]);
        let runtime = Json::object([
            ("drive_id", Json::text("runtime")),
            ("path_on_host", shown(&self.image)),
            ("is_root_device", Json::Flag(true)),
            ("is_read_only", Json::Flag(true)),
        ]);
        let size = Json::object([
            ("vcpu_count", Json::whole(self.processors)),
            ("mem_size_mib", Json::whole(self.memory)),
            ("smt", Json::Flag(false)),
        ]);
        let reach = Json::object([
            ("guest_cid", Json::whole(3)),
            ("uds_path", Json::text(Self::SOCKET)),
        ]);
        Json::object([
            ("boot-source", start),
            ("drives", Json::List(vec![runtime])),
            ("machine-config", size),
            ("network-interfaces", Json::List(Vec::new())),
            ("vsock", reach),
        ])
    }

    fn start(&self, folder: &Path) -> io::Result<(Plug, Line)> {
        fs::write(folder.join(Self::PLAN), self.plan().render())?;
        let mut process = Command::new(&self.program)
            .args(["--no-api", "--config-file", Self::PLAN])
            .current_dir(folder)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let reached = Self::reached(folder, &mut process)
            .and_then(|(input, output)| Ok((input.try_clone()?, input, output)));
        match reached {
            Ok((link, input, output)) => Ok((
                Plug {
                    process,
                    link: Some(link),
                },
                Line {
                    input: Box::new(input),
                    output: Box::new(BufReader::new(output)),
                    asked: 0,
                },
            )),
            Err(error) => {
                let _ = process.kill();
                let _ = process.wait();
                Err(error)
            }
        }
    }

    fn reached(folder: &Path, process: &mut Child) -> io::Result<(UnixStream, UnixStream)> {
        let held = fs::File::open(folder)?;
        let socket = format!("/proc/self/fd/{}/{}", held.as_raw_fd(), Self::SOCKET);
        let patience = Instant::now() + Self::PATIENCE;
        loop {
            if let Some(status) = process.try_wait()? {
                return Err(io::Error::other(format!(
                    "the virtual machine ended before a session answered ({status})"
                )));
            }
            if let Ok(greeted) = Self::greeted(&socket) {
                return Ok(greeted);
            }
            if Instant::now() >= patience {
                return Err(io::Error::other(format!(
                    "no session answered in the virtual machine within {} s",
                    Self::PATIENCE.as_secs()
                )));
            }
            thread::sleep(Self::PAUSE);
        }
    }

    fn greeted(socket: &str) -> io::Result<(UnixStream, UnixStream)> {
        let mut stream = UnixStream::connect(socket)?;
        stream.set_read_timeout(Some(Self::GREETING))?;
        stream.write_all(format!("CONNECT {}\n", Self::PORT).as_bytes())?;
        let mut answer = Vec::new();
        let mut byte = [0u8; 1];
        while answer.len() < 32 && !answer.ends_with(b"\n") && stream.read(&mut byte)? == 1 {
            answer.push(byte[0]);
        }
        if !answer.starts_with(b"OK ") || !answer.ends_with(b"\n") {
            return Err(io::Error::other("nothing listens in the virtual machine"));
        }
        stream.set_read_timeout(None)?;
        let other = stream.try_clone()?;
        Ok((stream, other))
    }
}

enum Border {
    Local(PathBuf),
    Machine(Hull),
}

impl Border {
    fn name(&self) -> &'static str {
        match self {
            Border::Local(_) => "none",
            Border::Machine(_) => "machine",
        }
    }

    fn open(&self, folder: &Path) -> io::Result<(Plug, Line)> {
        match self {
            Border::Local(cache) => {
                let mut process = Command::new(std::env::current_exe()?)
                    .arg("mcp")
                    .arg(folder)
                    .env(Crates::SESSION, "1")
                    .env(Library::CACHE, cache)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::inherit())
                    .spawn()?;
                let Some((input, output)) = process.stdin.take().zip(process.stdout.take()) else {
                    let _ = process.kill();
                    let _ = process.wait();
                    return Err(io::Error::other("the session has no input and no output"));
                };
                Ok((
                    Plug {
                        process,
                        link: None,
                    },
                    Line {
                        input: Box::new(input),
                        output: Box::new(BufReader::new(output)),
                        asked: 0,
                    },
                ))
            }
            Border::Machine(hull) => hull.start(folder),
        }
    }
}

struct Plug {
    process: Child,
    link: Option<UnixStream>,
}

impl Plug {
    fn pull(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
        if let Some(link) = &self.link {
            let _ = link.shutdown(Shutdown::Both);
        }
    }
}

struct Line {
    input: Box<dyn Write + Send>,
    output: Box<dyn BufRead + Send>,
    asked: u64,
}

impl Line {
    const LONGEST: u64 = 16 * 1024 * 1024;

    fn ask(&mut self, name: &str, given: &Json) -> Result<Result<Json, Refusal>, String> {
        self.asked += 1;
        let asked = Json::whole(self.asked);
        let call = Json::object([("name", Json::text(name)), ("arguments", given.clone())]);
        let message = Json::object([
            ("jsonrpc", Json::text("2.0")),
            ("id", asked.clone()),
            ("method", Json::text("tools/call")),
            ("params", call),
        ]);
        let mut text = message.render();
        text.push('\n');
        self.input
            .write_all(text.as_bytes())
            .and_then(|()| self.input.flush())
            .map_err(|error| format!("it takes no input ({error})"))?;
        let mut line = Vec::new();
        let read = (&mut self.output)
            .take(Self::LONGEST)
            .read_until(b'\n', &mut line)
            .map_err(|error| format!("it gives no output ({error})"))?;
        if read == 0 {
            return Err(String::from("its process is gone"));
        }
        if !line.ends_with(b"\n") {
            return Err(String::from("its answer was cut off or too long"));
        }
        let unread = || String::from("its answer cannot be read");
        let reply = std::str::from_utf8(&line)
            .ok()
            .and_then(Json::parse)
            .filter(|reply| reply.get("id") == Some(&asked))
            .ok_or_else(unread)?;
        let result = reply.get("result").ok_or_else(unread)?;
        if let (Some(Json::Flag(false)), Some(content)) =
            (result.get("isError"), result.get("structuredContent"))
        {
            return Ok(Ok(content.clone()));
        }
        let told = match result.get("content") {
            Some(Json::List(parts)) => parts.first(),
            _ => None,
        };
        told.and_then(|part| part.get("text"))
            .and_then(Json::as_text)
            .and_then(Json::parse)
            .as_ref()
            .and_then(|told| told.get("error"))
            .map(|error| Err(Refusal::told(error)))
            .ok_or_else(unread)
    }
}

struct Session {
    token: String,
    key: String,
    folder: PathBuf,
    plug: Mutex<Plug>,
    line: Mutex<Line>,
    born: Instant,
    used: Mutex<Instant>,
    asked: Mutex<Option<Instant>>,
}

impl Desk for Session {
    fn call(&self, name: &str, given: &Json) -> Result<Json, Refusal> {
        let mut line = self.line.lock().unwrap_or_else(PoisonError::into_inner);
        *self.asked.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
        let answer = line.ask(name, given);
        *self.asked.lock().unwrap_or_else(PoisonError::into_inner) = None;
        *self.used.lock().unwrap_or_else(PoisonError::into_inner) = Instant::now();
        answer.unwrap_or_else(|reason| {
            self.stop();
            Err(Refusal::Failed(format!(
                "the session has ended: {reason}. Start a new session."
            )))
        })
    }

    fn place(&self) -> (PathBuf, bool) {
        let about = self.call("about", &Json::Object(Vec::new()));
        let serving = about
            .as_ref()
            .ok()
            .and_then(|about| about.get("serving"))
            .and_then(Json::as_text);
        (PathBuf::from(serving.unwrap_or("/")), false)
    }
}

impl Session {
    fn rested(&self) -> Duration {
        if matches!(self.line.try_lock(), Err(TryLockError::WouldBlock)) {
            return Duration::ZERO;
        }
        self.used
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .elapsed()
    }

    fn waited(&self) -> Duration {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .map_or(Duration::ZERO, |asked| asked.elapsed())
    }

    fn stop(&self) {
        self.plug
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pull();
    }

    fn end(&self) {
        self.stop();
        let _ = fs::remove_dir_all(&self.folder);
    }
}

struct Chosen {
    port: u16,
    preview: Option<u16>,
    most: usize,
    idle: Duration,
    hosts: Vec<String>,
    hull: Option<Hull>,
    life: Duration,
    patience: Duration,
}

struct Playground {
    border: Border,
    seats: Mutex<Vec<Arc<Session>>>,
    changed: Condvar,
    most: usize,
    idle: Duration,
    life: Duration,
    patience: Duration,
    home: PathBuf,
    hosts: Vec<String>,
    port: u16,
    preview: u16,
    journal: Arc<Journal>,
}

impl Playground {
    const PAGE: &'static str = include_str!("playground/index.html");
    const STYLE: &'static str = include_str!("playground/styles.css");
    const SCRIPT: &'static str = include_str!("playground/app.js");
    const ICON: &'static str = include_str!("playground/favicon.svg");
    const MANIFEST: &'static str = include_str!("playground/manifest.webmanifest");
    const SEED: &'static str = include_str!("../examples/playground/index.rs");
    const FILE: &'static str = "index.rs";
    const PREVIEW: &'static str = "/.rusterpret/preview/";
    const OPEN: &'static str = "/.rusterpret/playground/session";
    const RESET: &'static str = "/.rusterpret/playground/reset";
    const API: &'static str = "/.rusterpret/api";
    const MCP: &'static str = "/.rusterpret/mcp";
    const SEATS: usize = 8;
    const MOST: usize = 1_000;
    const IDLE: u64 = 600;
    const LIFE: u64 = 3_600;
    const PATIENCE: u64 = 120;
    const LONGEST: u64 = 86_400;
    const SHOWN: usize = 4;
    const NAME: usize = 200;
    const PASSED: [&'static str; 8] = [
        "Location",
        "Allow",
        "X-Rusterpret-Version",
        "X-Rusterpret-Prepared",
        "X-Rusterpret-Error",
        "X-Rusterpret-Error-Kind",
        "X-Rusterpret-Steps",
        "X-Rusterpret-Hidden",
    ];

    fn chosen(rest: &[&str]) -> Option<Chosen> {
        let mut chosen = Chosen {
            port: Server::PORT,
            preview: Some(0),
            most: Self::SEATS,
            idle: Duration::from_secs(Self::IDLE),
            hosts: Vec::new(),
            hull: None,
            life: Duration::from_secs(Self::LIFE),
            patience: Duration::from_secs(Self::PATIENCE),
        };
        let mut parts: [Option<PathBuf>; 3] = [None, None, None];
        let (mut memory, mut processors) = (Hull::MEMORY, Hull::PROCESSORS);
        let (mut shared, mut apart) = (false, false);
        let mut rest = rest.iter();
        while let Some(name) = rest.next() {
            if *name == "--one-address" {
                shared = true;
                chosen.preview = None;
                continue;
            }
            let value = rest.next()?;
            match *name {
                "--port" => chosen.port = value.parse().ok()?,
                "--preview-port" => {
                    apart = true;
                    chosen.preview = Some(value.parse().ok()?);
                }
                "--sessions" => {
                    chosen.most = value
                        .parse()
                        .ok()
                        .filter(|most| (1..=Self::MOST).contains(most))?;
                }
                "--idle" | "--lifetime" | "--call-limit" => {
                    let seconds = value
                        .parse()
                        .ok()
                        .filter(|seconds| (1..=Self::LONGEST).contains(seconds))?;
                    let limit = Duration::from_secs(seconds);
                    match *name {
                        "--idle" => chosen.idle = limit,
                        "--lifetime" => chosen.life = limit,
                        _ => chosen.patience = limit,
                    }
                }
                "--host"
                    if !value.is_empty() && value.chars().all(|sign| sign.is_ascii_graphic()) =>
                {
                    chosen.hosts.push((*value).to_owned());
                }
                "--machine" => parts[0] = Some(PathBuf::from(value)),
                "--kernel" => parts[1] = Some(PathBuf::from(value)),
                "--image" => parts[2] = Some(PathBuf::from(value)),
                "--memory" => {
                    memory = value
                        .parse()
                        .ok()
                        .filter(|memory| (128..=Hull::LARGEST).contains(memory))?;
                }
                "--processors" => {
                    processors = value
                        .parse()
                        .ok()
                        .filter(|processors| (1..=Hull::MOST).contains(processors))?;
                }
                _ => return None,
            }
        }
        chosen.hull = match parts {
            [Some(program), Some(kernel), Some(image)] => Some(Hull {
                program,
                kernel,
                image,
                memory,
                processors,
            }),
            [None, None, None] => None,
            _ => return None,
        };
        (!(shared && apart)).then_some(chosen)
    }

    fn border(hull: Option<Hull>, cache: PathBuf) -> Result<Border, String> {
        let Some(hull) = hull else {
            return Ok(Border::Local(cache));
        };
        if !cfg!(target_os = "linux") {
            return Err(String::from(
                "a virtual machine for a session needs Linux with KVM",
            ));
        }
        let found = |path: &Path| {
            fs::canonicalize(path)
                .ok()
                .filter(|path| path.is_file())
                .ok_or_else(|| format!("{} is not a file", path.display()))
        };
        Ok(Border::Machine(Hull {
            program: found(&hull.program)?,
            kernel: found(&hull.kernel)?,
            image: found(&hull.image)?,
            ..hull
        }))
    }

    fn run(rest: &[&str]) -> ExitCode {
        let Some(chosen) = Self::chosen(rest) else {
            eprintln!("{}", Cli::USAGE);
            return ExitCode::from(2);
        };
        let bound = |port: u16| {
            Server::bind(port)
                .and_then(|listener| Ok((listener.local_addr()?.port(), listener)))
                .inspect_err(|error| {
                    eprintln!("rusterpret: cannot serve on 127.0.0.1:{port}: {error}")
                })
        };
        let Ok((port, listener)) = bound(chosen.port) else {
            return ExitCode::FAILURE;
        };
        let other = match chosen.preview.map(bound) {
            None => None,
            Some(Ok(bound)) => Some(bound),
            Some(Err(_)) => return ExitCode::FAILURE,
        };
        let preview = other.as_ref().map_or(port, |(preview, _)| *preview);
        let journal = Arc::new(Journal::new(true));
        let cache = match Library::settled(None) {
            Ok(cache) => cache,
            Err((code, refused)) => {
                eprintln!("rusterpret: {refused}");
                return code;
            }
        };
        let limit = Duration::from_secs(Crates::LIMIT);
        let _tenancy = Tenancy::taken(&Library::places(&cache, true).0);
        if let Err((_, report)) = Library::prepare(&cache, &journal, limit, true) {
            eprint!("{report}");
            return ExitCode::FAILURE;
        }
        let home = std::env::temp_dir().join(format!("rusterpret-playground-{port}"));
        let _ = fs::remove_dir_all(&home);
        if let Err(error) = fs::create_dir_all(&home) {
            eprintln!(
                "rusterpret: cannot keep sessions in {}: {error}",
                home.display()
            );
            return ExitCode::FAILURE;
        }
        let mut hosts = Access::hosts(port).to_vec();
        hosts.extend(chosen.hosts);
        let border = match Self::border(chosen.hull, cache) {
            Ok(border) => border,
            Err(message) => {
                eprintln!("rusterpret: {message}");
                return ExitCode::from(2);
            }
        };
        let playground = Arc::new(Playground {
            border,
            seats: Mutex::default(),
            changed: Condvar::new(),
            most: chosen.most,
            idle: chosen.idle,
            life: chosen.life,
            patience: chosen.patience,
            home,
            hosts,
            port,
            preview,
            journal,
        });
        playground.announce();
        Tether::hold();
        let keeper = Arc::clone(&playground);
        let kept = thread::Builder::new().spawn(move || keeper.keep());
        let shown = other.map(|(preview, other)| {
            let playground = Arc::clone(&playground);
            thread::Builder::new().spawn(move || {
                Server::accept(&other, move |stream| playground.handle(stream, preview));
            })
        });
        if let Some(error) = kept.err().or(shown.and_then(Result::err)) {
            eprintln!("rusterpret: the playground cannot start: {error}");
            return ExitCode::FAILURE;
        }
        Server::accept(&listener, move |stream| playground.handle(stream, port));
        ExitCode::SUCCESS
    }

    fn announce(&self) {
        let journal = &self.journal;
        journal.note(format!(
            "rusterpret {} playground, at most {} sessions, each ends after {} s without use, after {} s at the latest and when a call to it takes longer than {} s, kept in {}",
            env!("CARGO_PKG_VERSION"),
            self.most,
            self.idle.as_secs(),
            self.life.as_secs(),
            self.patience.as_secs(),
            self.home.display()
        ));
        journal.note(format!("http://127.0.0.1:{}/", self.port));
        if self.preview == self.port {
            journal.note("previews at the same address: only the sandbox of the browser keeps a preview apart from the application");
        } else {
            journal.note(format!(
                "previews at http://127.0.0.1:{}{}",
                self.preview,
                Self::PREVIEW
            ));
        }
        match &self.border {
            Border::Local(_) => journal.note(
                "isolation: none. Every session is a process of this user, so this is for development only",
            ),
            Border::Machine(hull) => journal.note(format!(
                "isolation: a virtual machine for every session, started by {} with the kernel {} and the read-only image {}, {} MiB, {} processors, no network device",
                hull.program.display(),
                hull.kernel.display(),
                hull.image.display(),
                hull.memory,
                hull.processors
            )),
        }
    }

    fn handle(&self, stream: TcpStream, door: u16) {
        Server::attend(
            stream,
            &self.journal,
            |request| self.awaited(request, door),
            |request| self.reply(request, door),
            |target, response| self.unread(door, target, response),
        );
    }

    fn previewed(&self, door: u16, path: &str) -> bool {
        door == self.preview && (self.preview != self.port || path.starts_with(Self::PREVIEW))
    }

    fn unread(&self, door: u16, target: &str, response: Response) -> Response {
        match self.previewed(door, target) {
            true => response.guarded(self.shield()),
            false => response,
        }
    }

    fn short(key: &str) -> String {
        key.chars().take(Self::SHOWN).collect()
    }

    fn veiled(text: &str) -> String {
        let mut parts = text.split(Self::PREVIEW);
        let mut veiled = String::from(parts.next().unwrap_or_default());
        for part in parts {
            let (key, rest) = part.split_once('/').unwrap_or((part, ""));
            veiled.push_str(Self::PREVIEW);
            veiled.push_str(&Self::short(key));
            veiled.push_str("…/");
            veiled.push_str(rest);
        }
        veiled
    }

    fn reply(&self, request: &Request, door: u16) -> Response {
        let response = self.respond(request, door);
        self.journal.note(Self::veiled(&format!(
            "{} -> {}",
            request.summary(),
            response.summary()
        )));
        response
    }

    fn named(&self, request: &Request) -> bool {
        matches!(request.header("host"), Ok(Some(host)) if self.hosts.iter().any(|known| known == host))
    }

    fn own(&self, request: &Request) -> bool {
        let fetched = request.header("sec-fetch-site");
        let origin = match request.header("origin") {
            Ok(None) => true,
            Ok(Some(origin)) => {
                fetched == Ok(Some("same-origin"))
                    || origin.split_once("://").is_some_and(|(scheme, host)| {
                        matches!(scheme, "http" | "https")
                            && self.hosts.iter().any(|known| known == host)
                    })
            }
            Err(()) => false,
        };
        let apart = matches!(fetched, Ok(Some("cross-site" | "same-site")) | Err(()));
        self.named(request) && origin && !apart
    }

    fn seated(&self, known: impl Fn(&Session) -> bool) -> Option<Arc<Session>> {
        let seats = self.seats.lock().unwrap_or_else(PoisonError::into_inner);
        seats.iter().find(|seat| known(seat)).cloned()
    }

    fn bearer(&self, request: &Request) -> Option<Arc<Session>> {
        let token = request
            .header("authorization")
            .ok()
            .flatten()
            .and_then(|value| value.strip_prefix("Bearer "))?;
        self.seated(|seat| Access::same(token, &seat.token))
    }

    fn keyed(&self, key: &str) -> Option<Arc<Session>> {
        self.seated(|seat| Access::same(key, &seat.key))
    }

    fn awaited(&self, request: &Request, door: u16) -> Option<usize> {
        if request.method != "POST" {
            return None;
        }
        let path = request.route().0;
        if let Some(rest) = path.strip_prefix(Self::PREVIEW) {
            let known = door == self.preview
                && rest
                    .split_once('/')
                    .is_some_and(|(key, _)| self.keyed(key).is_some());
            return (known && request.form()).then_some(Request::FORM_LIMIT);
        }
        let known = door == self.port
            && self.own(request)
            && (path == Self::OPEN || self.bearer(request).is_some());
        known.then_some(Request::BODY_LIMIT)
    }

    fn absent() -> Response {
        Response::text(Status::NotFound, "Not found.")
    }

    fn respond(&self, request: &Request, door: u16) -> Response {
        let (path, query) = request.route();
        if self.previewed(door, path) {
            let shown = match path.strip_prefix(Self::PREVIEW) {
                Some(rest) => self.shown(request, rest, query),
                None => Self::absent(),
            };
            return shown.guarded(self.shield());
        }
        if path.starts_with(Self::PREVIEW) {
            return Self::absent();
        }
        if !self.named(request) {
            let asked: String = match request.header("host") {
                Ok(Some(host)) => host.chars().take(Self::NAME).collect(),
                _ => String::from("no single name"),
            };
            return Response::text(
                Status::Forbidden,
                format!(
                    "This playground answers at http://127.0.0.1:{}/ only, and this request asked for {asked}. To reach it under that name, start it with --host {asked}.",
                    self.port
                ),
            )
            .header("X-Rusterpret-Asked", asked);
        }
        let asset = |media, body: &str| Response::file(media, body.as_bytes().to_vec());
        let named = |name: &str| MediaType::of(Path::new(name));
        match path {
            "/" | "/styles.css" | "/app.js" | "/favicon.svg" | "/manifest.webmanifest"
                if request.method != "GET" =>
            {
                Response::text(Status::MethodNotAllowed, "Only GET is supported here.")
                    .header("Allow", "GET")
            }
            "/" => asset(MediaType::HTML, Self::PAGE).guarded(self.frame()),
            "/styles.css" => asset(named(path), Self::STYLE),
            "/app.js" => asset(named(path), Self::SCRIPT),
            "/favicon.svg" => asset(named(path), Self::ICON),
            "/manifest.webmanifest" => asset(named(path), Self::MANIFEST),
            _ if [Self::OPEN, Self::RESET, Self::MCP].contains(&path)
                || path.starts_with(Self::API) =>
            {
                self.managed(request, path, query)
            }
            _ => Self::absent(),
        }
    }

    fn frame(&self) -> String {
        let framed = match self.preview == self.port {
            true => String::from("'self'"),
            false => format!(
                "http://127.0.0.1:{} http://localhost:{}",
                self.preview, self.preview
            ),
        };
        format!("default-src 'self'; frame-src {framed}; frame-ancestors 'none'")
    }

    fn shield(&self) -> String {
        let framing = match self.preview == self.port {
            true => String::from("'self'"),
            false => self
                .hosts
                .iter()
                .map(|host| format!("http://{host}"))
                .collect::<Vec<String>>()
                .join(" "),
        };
        format!("sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors {framing}")
    }

    fn managed(&self, request: &Request, path: &str, query: &str) -> Response {
        if !self.own(request) {
            return Access::refused(
                Status::Forbidden,
                "denied",
                "This playground answers only requests that come from its own page or from no page at all.",
            );
        }
        let posted = request.method == "POST";
        let unposted = || {
            Access::refused(
                Status::MethodNotAllowed,
                "invalid",
                "Only POST is supported here.",
            )
            .header("Allow", "POST")
        };
        if path == Self::OPEN {
            return match posted {
                true => self.open(request),
                false => unposted(),
            };
        }
        let Some(session) = self.bearer(request) else {
            return Access::refused(
                Status::Unauthorized,
                "unauthorized",
                "This session does not exist or has ended. A session ends when it is reset, when it was not used for a while, at its longest lifetime and when a call to it takes too long.",
            )
            .header("WWW-Authenticate", "Bearer");
        };
        if path == Self::RESET {
            if !posted {
                return unposted();
            }
            self.close(&session, "was reset");
            return self.open(request);
        }
        if let Some(refusal) = Access::misshaped(request) {
            return refusal;
        }
        if path == Self::MCP {
            return Mcp {
                desk: session.as_ref(),
            }
            .http(request);
        }
        let rest = &path[Self::API.len()..];
        if rest.is_empty() {
            return Response::json(Status::Ok, &Control::index());
        }
        let Some(operation) = rest.strip_prefix('/').and_then(Control::operation) else {
            return Refusal::Missing(format!("there is nothing at {path}")).response();
        };
        Refusal::answer(
            Server::given(operation, request, query)
                .and_then(|given| session.call(operation.name, &given)),
        )
    }

    fn open(&self, request: &Request) -> Response {
        let (token, key) = (Access::random(), Access::random());
        let folder = self.home.join(&key);
        let mut seats = self.seats.lock().unwrap_or_else(PoisonError::into_inner);
        if seats.len() >= self.most {
            return Access::refused(
                Status::ServiceUnavailable,
                "busy",
                &format!(
                    "All {} sessions of this playground are in use. A session ends after {} s without use, so try again in a while.",
                    self.most,
                    self.idle.as_secs()
                ),
            );
        }
        let (plug, line) = match fs::create_dir_all(&folder)
            .and_then(|()| self.border.open(&folder))
        {
            Ok(opened) => opened,
            Err(error) => {
                let _ = fs::remove_dir_all(&folder);
                return Refusal::Failed(format!("the session cannot start: {error}")).response();
            }
        };
        let session = Arc::new(Session {
            token,
            key,
            folder,
            plug: Mutex::new(plug),
            line: Mutex::new(line),
            born: Instant::now(),
            used: Mutex::new(Instant::now()),
            asked: Mutex::default(),
        });
        seats.push(Arc::clone(&session));
        let used = seats.len();
        drop(seats);
        self.changed.notify_all();
        let seed = Json::object([
            ("file", Json::text(Self::FILE)),
            ("content", Json::text(Self::SEED)),
        ]);
        if let Err(refusal) = session.call("write", &seed) {
            self.close(&session, "did not start");
            return refusal.response();
        }
        self.journal.note(format!(
            "session {}… opened, {used} of {} in use",
            Self::short(&session.key),
            self.most
        ));
        Response::json(
            Status::Ok,
            &Json::object([
                ("session", Json::text(session.token.clone())),
                ("preview", Json::text(self.address(request, &session.key))),
                ("file", Json::text(Self::FILE)),
                ("idle_seconds", Json::whole(self.idle.as_secs())),
                ("isolation", Json::text(self.border.name())),
            ]),
        )
    }

    fn address(&self, request: &Request, key: &str) -> String {
        if self.preview == self.port {
            return format!("{}{key}/", &Self::PREVIEW[1..]);
        }
        let host = request.header("host").ok().flatten().unwrap_or_default();
        let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
        format!("http://{name}:{}{}{key}/", self.preview, Self::PREVIEW)
    }

    fn close(&self, session: &Arc<Session>, why: &str) {
        self.seats
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|seat| !Arc::ptr_eq(seat, session));
        session.end();
        self.journal
            .note(format!("session {}… {why}", Self::short(&session.key)));
    }

    fn due(&self, seat: &Session) -> Option<String> {
        if seat.waited() >= self.patience {
            return Some(format!(
                "because a call to it took longer than {} s",
                self.patience.as_secs()
            ));
        }
        if seat.born.elapsed() >= self.life {
            return Some(format!(
                "after {} s, the longest a session lasts",
                self.life.as_secs()
            ));
        }
        (seat.rested() >= self.idle).then(|| format!("after {} s without use", self.idle.as_secs()))
    }

    fn rest(&self, seat: &Session) -> Duration {
        self.idle
            .saturating_sub(seat.rested())
            .min(self.patience.saturating_sub(seat.waited()))
            .min(self.life.saturating_sub(seat.born.elapsed()))
    }

    fn keep(&self) {
        let mut seats = self.seats.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            let mut stale = Vec::new();
            seats.retain(|seat| match self.due(seat) {
                Some(why) => {
                    stale.push((Arc::clone(seat), why));
                    false
                }
                None => true,
            });
            if !stale.is_empty() {
                drop(seats);
                for (seat, why) in stale {
                    seat.end();
                    self.journal
                        .note(format!("session {}… ended {why}", Self::short(&seat.key)));
                }
                seats = self.seats.lock().unwrap_or_else(PoisonError::into_inner);
                continue;
            }
            let next = seats.iter().map(|seat| self.rest(seat)).min();
            seats = match next {
                Some(wait) => {
                    self.changed
                        .wait_timeout(seats, wait.max(Duration::from_millis(10)))
                        .unwrap_or_else(PoisonError::into_inner)
                        .0
                }
                None => self
                    .changed
                    .wait(seats)
                    .unwrap_or_else(PoisonError::into_inner),
            };
        }
    }

    fn fields(request: &Request) -> Result<Json, Response> {
        if !request.form() {
            return Err(Response::text(
                Status::UnsupportedMediaType,
                format!("A form is sent as {}.", Request::FORM),
            ));
        }
        let unread = || Response::text(Status::BadRequest, "The form cannot be read.");
        let body = std::str::from_utf8(&request.body).map_err(|_| unread())?;
        let mut members = Vec::new();
        for pair in body.split('&').filter(|pair| !pair.is_empty()) {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            let (name, value) = Request::decode(name, true)
                .zip(Request::decode(value, true))
                .ok_or_else(unread)?;
            members.push((name, Json::Text(value)));
        }
        Ok(Json::Object(members))
    }

    fn shown(&self, request: &Request, rest: &str, query: &str) -> Response {
        let Some((key, inner)) = rest.split_once('/') else {
            return Self::absent();
        };
        let Some(session) = self.keyed(key) else {
            return Response::text(
                Status::NotFound,
                "This preview has ended together with its session.",
            );
        };
        let page = format!("/{inner}");
        let result = match request.method.as_str() {
            "GET" => {
                let address = match query.is_empty() {
                    true => page,
                    false => format!("{page}?{query}"),
                };
                session.call("get", &Json::object([("address", Json::text(address))]))
            }
            "POST" => match Self::fields(request) {
                Ok(form) => session.call(
                    "run",
                    &Json::object([("page", Json::text(page)), ("form", form)]),
                ),
                Err(response) => return response,
            },
            _ => {
                return Response::text(
                    Status::MethodNotAllowed,
                    "Only GET and POST are supported.",
                )
                .header("Allow", "GET, POST");
            }
        };
        match result {
            Ok(answer) => Self::passed(&answer, &format!("{}{key}", Self::PREVIEW)),
            Err(refusal) => Response::text(refusal.status(), refusal.message()),
        }
    }

    fn passed(answer: &Json, mount: &str) -> Response {
        let text = |name: &str| answer.get(name).and_then(Json::as_text);
        let status = answer
            .get("status")
            .and_then(Json::as_whole)
            .and_then(|code| u16::try_from(code).ok())
            .and_then(Status::of);
        let body = match text("encoding") {
            Some("base64") => text("body").and_then(Base64::decode),
            _ => text("body").map(|body| body.as_bytes().to_vec()),
        };
        let (Some(status), Some(body)) = (status, body) else {
            return Response::text(
                Status::InternalServerError,
                "The session answered in a form this playground cannot show.",
            );
        };
        let media = text("content_type")
            .and_then(MediaType::named)
            .unwrap_or("application/octet-stream");
        let mut response = Response::file(media, body).status(status);
        let headers = answer.get("headers");
        for name in Self::PASSED {
            let value = headers
                .and_then(|headers| headers.get(name))
                .and_then(Json::as_text);
            match value {
                Some(value) if name != "Location" => response = response.header(name, value),
                Some(value) if Server::local(value) => {
                    response = response.header(name, format!("{mount}{value}"));
                }
                _ => {}
            }
        }
        response
    }
}

enum Passage {
    Clear,
    Through(PathBuf),
    Endless(PathBuf),
}

enum Whereabouts {
    Known(PathBuf),
    Untold,
    Changing,
    Barred(String),
}

struct Library;

impl Library {
    const TOOLCHAIN: &'static str = env!("RUSTERPRET_TOOLCHAIN");
    const HOST: &'static str = env!("RUSTERPRET_HOST");

    fn name() -> String {
        Path::new(Self::TOOLCHAIN)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    }
    const RECIPE: &'static str = "2";
    const POLL: Duration = Duration::from_millis(50);
    const PLACED: &'static str = "-placed";

    fn target() -> String {
        std::env::var(Gate::TARGET)
            .ok()
            .filter(|target| !target.is_empty())
            .unwrap_or_else(|| String::from(Self::HOST))
    }

    const SOURCES: &'static str = "lib/rustlib/src/rust/library";
    const FLAGS: &'static str = "-Zalways-encode-mir --cfg miri";
    const LINKER: &'static str = "cc";
    const AWAY: &'static str = "Take the setting out of that file, or set RUSTERPRET_CACHE to a folder that has no configuration of cargo in a folder above it. The next request prepares the standard library again.";
    const PROFILE: [(&'static str, &'static str); 10] = [
        ("opt-level", "3"),
        ("debug", "false"),
        ("debug-assertions", "false"),
        ("overflow-checks", "false"),
        ("lto", "false"),
        ("panic", "unwind"),
        ("incremental", "false"),
        ("codegen-units", "16"),
        ("strip", "debuginfo"),
        ("rpath", "false"),
    ];
    const SPARED: [&'static str; 1] = ["split-debuginfo"];
    const BUILD: [&'static str; 11] = [
        "jobs",
        "rustc",
        "rustc-wrapper",
        "rustc-workspace-wrapper",
        "rustdoc",
        "rustflags",
        "rustdocflags",
        "target",
        "target-dir",
        "incremental",
        "dep-info-basedir",
    ];
    const TARGET: [&'static str; 2] = ["runner", "rustflags"];
    const SOURCE: &'static str = "rusterpret-std";
    const KEPT: [&'static str; 5] = ["PATH", "HOME", "TMPDIR", "SDKROOT", "DEVELOPER_DIR"];
    const HARMLESS: [&'static str; 11] = [
        "alias",
        "term",
        "net",
        "http",
        "registries",
        "registry",
        "cargo-new",
        "credential-alias",
        "doc",
        "future-incompat-report",
        "install",
    ];
    const MANIFEST: &'static str = "[package]\nname = \"rusterpret_probe\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\npath = \"src/lib.rs\"\n\n[workspace]\n";

    const CACHE: &'static str = "RUSTERPRET_CACHE";
    const LINKS: usize = 40;
    const APART: &'static str = "While the interface for programs is on, a program could change what Rusterpret prepared there. Set RUSTERPRET_CACHE to a folder outside the served folder, or to one below a first name in it that starts with a dot.";

    fn resolved(path: &Path) -> Whereabouts {
        let Ok(whole) = std::path::absolute(path) else {
            return Whereabouts::Untold;
        };
        let parts: Vec<std::path::Component<'_>> = whole.components().collect();
        let looks =
            (0..=parts.len()).try_fold(Whereabouts::Changing, |_, _| match Self::looked(&parts) {
                Ok(decided) => Err(decided),
                Err(open) => Ok(open),
            });
        match looks {
            Ok(place) | Err(place) => place,
        }
    }

    fn looked(parts: &[std::path::Component<'_>]) -> Result<Whereabouts, Whereabouts> {
        let found = (1..=parts.len()).rev().find_map(|kept| {
            let base: PathBuf = parts[..kept].iter().collect();
            fs::canonicalize(base)
                .ok()
                .map(|real| (real, &parts[kept..]))
        });
        let Some((real, rest)) = found else {
            return Ok(Whereabouts::Untold);
        };
        let Some(first) = rest.first() else {
            return Ok(Whereabouts::Known(real));
        };
        let next = real.join(first);
        Gate::start(&next);
        match fs::symlink_metadata(&next) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let plain = rest
                    .iter()
                    .all(|part| matches!(part, std::path::Component::Normal(_)));
                Ok(match plain {
                    true => {
                        Whereabouts::Known(rest.iter().fold(real, |whole, part| whole.join(part)))
                    }
                    false => Whereabouts::Untold,
                })
            }
            Err(error) => Ok(Whereabouts::Barred(format!("{}: {error}", next.display()))),
            Ok(entry) if entry.is_symlink() => match fs::metadata(&next) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => Err(Whereabouts::Untold),
                Err(error) => Ok(Whereabouts::Barred(format!("{}: {error}", next.display()))),
                Ok(_) => Err(Whereabouts::Changing),
            },
            Ok(_) => Err(Whereabouts::Changing),
        }
    }

    fn open(path: &Path, served: &Path) -> Option<std::ffi::OsString> {
        let first = path.strip_prefix(served).ok()?.components().next()?;
        let name = first.as_os_str();
        (!Dot::leads(name.as_encoded_bytes())).then(|| name.to_owned())
    }

    fn passage(home: &Path, served: &Path) -> Passage {
        let Ok(whole) = std::path::absolute(home) else {
            return Passage::Clear;
        };
        let parted = |path: &Path| -> Vec<std::ffi::OsString> {
            path.components()
                .rev()
                .map(|part| part.as_os_str().to_owned())
                .collect()
        };
        let (mut ahead, mut reached, mut links) = (parted(&whole), PathBuf::new(), 0);
        while let Some(part) = ahead.pop() {
            match part.as_encoded_bytes() {
                b"/" => reached = PathBuf::from("/"),
                b"." => {}
                b".." => {
                    reached.pop();
                }
                _ => {
                    let entry = reached.join(&part);
                    if Self::open(&entry, served).is_some() {
                        return Passage::Through(entry);
                    }
                    match fs::read_link(&entry) {
                        Ok(_) if links == Self::LINKS => return Passage::Endless(entry),
                        Ok(target) => {
                            links += 1;
                            ahead.extend(parted(&target));
                        }
                        Err(_) => {
                            let plain =
                                fs::symlink_metadata(&entry).is_ok_and(|found| !found.is_symlink());
                            reached = match plain {
                                true => fs::canonicalize(&entry).unwrap_or(entry),
                                false => entry,
                            };
                        }
                    }
                }
            }
        }
        Passage::Clear
    }

    fn settled(served: Option<&Path>) -> Result<PathBuf, (ExitCode, String)> {
        let failed = |message: String| (ExitCode::FAILURE, message);
        let home = Self::home().ok_or_else(|| {
            failed(String::from(
                "no cache folder: set HOME or RUSTERPRET_CACHE",
            ))
        })?;
        if let Some(refused) = served.and_then(|folder| Self::crossed(&home, folder)) {
            return Err(refused);
        }
        fs::create_dir_all(&home).map_err(|error| {
            failed(format!(
                "the cache folder {} cannot be made: {error}",
                home.display()
            ))
        })?;
        let kept = fs::canonicalize(&home).map_err(|error| {
            failed(format!(
                "the cache folder {} cannot be found after it was made: {error}",
                home.display()
            ))
        })?;
        match served.and_then(|folder| Self::crossed(&kept, folder)) {
            Some(refused) => Err(refused),
            None => Ok(kept),
        }
    }

    fn crossed(home: &Path, folder: &Path) -> Option<(ExitCode, String)> {
        let refused =
            |reason: String| Some((ExitCode::from(2), format!("{reason}. {}", Self::APART)));
        let served = match Self::resolved(folder) {
            Whereabouts::Known(served) => served,
            Whereabouts::Untold | Whereabouts::Changing | Whereabouts::Barred(_) => {
                folder.to_path_buf()
            }
        };
        let walked = Self::passage(home, &served);
        if let Passage::Endless(entry) = &walked {
            return Some((
                ExitCode::from(2),
                format!(
                    "the path of the cache folder {} does not end: after {} links it leads through one more, {}, as links that lead to each other do. Set RUSTERPRET_CACHE to a folder",
                    home.display(),
                    Self::LINKS,
                    entry.display()
                ),
            ));
        }
        let cache = match Self::resolved(home) {
            Whereabouts::Known(cache) => cache,
            Whereabouts::Untold => {
                return refused(format!(
                    "where the cache folder {} ends cannot be told before it exists, because a link on its way leads to nothing yet or `..` follows a folder that does not exist yet",
                    home.display()
                ));
            }
            Whereabouts::Changing => {
                return Some((
                    ExitCode::FAILURE,
                    format!(
                        "the path of the cache folder {} changed while Rusterpret looked where it leads, as it does when another server makes the folder at the same moment. Start again.",
                        home.display()
                    ),
                ));
            }
            Whereabouts::Barred(found) => {
                return Some((
                    ExitCode::FAILURE,
                    format!(
                        "the path of the cache folder {} cannot be followed: {found}",
                        home.display()
                    ),
                ));
            }
        };
        if served.starts_with(&cache) {
            return refused(format!(
                "the served folder {} lies inside the cache folder {}",
                folder.display(),
                home.display()
            ));
        }
        if let Some(name) = Self::open(&cache, &served) {
            return refused(format!(
                "the cache folder {} lies inside the served folder {} below {}, a name that does not start with a dot",
                home.display(),
                folder.display(),
                name.display()
            ));
        }
        let Passage::Through(entry) = walked else {
            return None;
        };
        Some((
            ExitCode::from(2),
            format!(
                "the path of the cache folder {} leads through {}, which lies in the part of the served folder {} that a program can change while the interface for programs is on. A program could then decide where the next start puts the cache. Set RUSTERPRET_CACHE to the folder the path leads to: {}",
                home.display(),
                entry.display(),
                folder.display(),
                cache.display()
            ),
        ))
    }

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
        named(Self::CACHE)
            .or_else(|| named("XDG_CACHE_HOME").map(|cache| cache.join("rusterpret")))
            .or_else(|| named("HOME").map(|home| home.join(below)))
    }

    fn prepare(
        home: &Path,
        journal: &Journal,
        limit: Duration,
        placed: bool,
    ) -> Result<PathBuf, (Trouble, String)> {
        let toolchain = Path::new(Self::TOOLCHAIN);
        let name = Self::name();
        let (folder, library, ready) = Self::places(home, placed);
        if ready.is_file() {
            return Ok(library);
        }
        Self::build(
            toolchain,
            &name,
            (&folder, &library, &ready),
            journal,
            limit,
            placed,
        )?;
        Ok(library)
    }

    fn places(home: &Path, placed: bool) -> (PathBuf, PathBuf, PathBuf) {
        let target = Self::target();
        let other = match target == Self::HOST {
            true => String::new(),
            false => format!("-for-{target}"),
        };
        let kind = match placed {
            true => Self::PLACED,
            false => "",
        };
        let folder = home.join(format!(
            "{}-{}-{}{other}{kind}",
            env!("CARGO_PKG_VERSION"),
            Self::RECIPE,
            Self::name()
        ));
        (folder.clone(), folder.join("library"), folder.join("ready"))
    }

    fn encoded(toolchain: &Path, placed: bool) -> String {
        let shown = Stock::TOOLCHAIN.trim_end_matches('/');
        let mut flags: Vec<String> = Self::FLAGS.split(' ').map(String::from).collect();
        if !placed {
            return Self::FLAGS.replace(' ', "\u{1f}");
        }
        let mut spellings = Crates::spelled(toolchain);
        spellings.sort_by_key(|spelling| std::cmp::Reverse(spelling.len()));
        for spelling in spellings {
            flags.push(format!(
                "--remap-path-prefix={}={shown}",
                String::from_utf8_lossy(&spelling)
            ));
        }
        flags.join("\u{1f}")
    }

    fn cargo(toolchain: &Path, project: &Path, folder: &Path, placed: bool) -> Command {
        let mut command = Command::new(Crates::SHELL);
        command
            .args(["-c", Crates::GUARD, "rusterpret-cargo"])
            .arg(toolchain.join("bin/cargo"))
            .current_dir(project)
            .env_clear()
            .envs(
                Self::KEPT
                    .iter()
                    .filter_map(|kept| Some((*kept, std::env::var_os(kept)?))),
            )
            .env("RUSTC", toolchain.join("bin/rustc"))
            .env("CARGO_ENCODED_RUSTFLAGS", Self::encoded(toolchain, placed))
            .env("CARGO_HOME", folder.join("cargo"))
            .env(
                format!(
                    "CARGO_TARGET_{}_LINKER",
                    Self::HOST.to_uppercase().replace(['-', '.'], "_")
                ),
                Self::LINKER,
            )
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for emptied in Crates::EMPTIED {
            command.env(emptied, "");
        }
        for (key, value) in Self::PROFILE {
            command.env(
                format!(
                    "CARGO_PROFILE_RELEASE_{}",
                    key.to_uppercase().replace('-', "_")
                ),
                value,
            );
        }
        command
    }

    fn ran(mut command: Command, limit: Duration) -> io::Result<std::process::Output> {
        let mut child = command.spawn()?;
        let held = Mutex::new(child.stdin.take());
        thread::scope(|scope| {
            let (ended, waited) = mpsc::channel::<()>();
            let held = &held;
            let watch = scope.spawn(move || {
                let late = waited.recv_timeout(limit) == Err(RecvTimeoutError::Timeout);
                if late {
                    held.lock().unwrap_or_else(PoisonError::into_inner).take();
                }
                late
            });
            let output = child.wait_with_output();
            drop(ended);
            match watch.join().unwrap_or(false) {
                true => Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!(
                        "a call of cargo ran longer than the limit of {} s and was ended. The limit is set with {} <seconds>",
                        limit.as_secs(),
                        Crates::SETTING
                    ),
                )),
                false => output,
            }
        })
    }

    fn configured(
        toolchain: &Path,
        project: &Path,
        folder: &Path,
        limit: Duration,
    ) -> Result<Vec<String>, (Trouble, String)> {
        let refused = |findings: Vec<String>| {
            let listed: Vec<String> = findings
                .iter()
                .map(|finding| format!("  {finding}"))
                .collect();
            (
                Trouble::Unsupported,
                format!(
                    "rusterpret: the standard library is not prepared, because a configuration of cargo above the folder of the cache would change it:\n\n{}\n\n{}\n",
                    listed.join("\n"),
                    Self::AWAY
                ),
            )
        };
        let mut findings = Vec::new();
        for above in project.ancestors() {
            for name in [".cargo/config.toml", ".cargo/config"] {
                let path = above.join(name);
                let mut hasher = DefaultHasher::new();
                let (sort, bytes) = Crates::sorted(&path, &mut hasher);
                let trouble = match sort {
                    Crates::MISSING => continue,
                    Crates::FILE => bytes
                        .and_then(|bytes| {
                            Manifest::names(&bytes, &[&["include"]])
                                .into_iter()
                                .next()
                        })
                        .map(|named| match named == Manifest::UNREAD {
                            true => "is written in a form in which this version cannot tell whether it has `include`",
                            false => "names `include`, and cargo would read other files for it",
                        }),
                    Crates::HEAVY => {
                        Some("is larger than the most Rusterpret reads of a file of cargo")
                    }
                    Crates::SPECIAL => Some(
                        "is not a regular file, and cargo would wait at it or read what is no file",
                    ),
                    _ => None,
                };
                if let Some(trouble) = trouble {
                    findings.push(format!("{} {trouble}", path.display()));
                }
            }
        }
        if !findings.is_empty() {
            return Err(refused(findings));
        }
        let mut asked = Self::cargo(toolchain, project, folder, false);
        asked.args(["-Zunstable-options", "config", "get", "--format", "json"]);
        let failed = |told: String| {
            (
                Trouble::Unsupported,
                format!(
                    "rusterpret: the standard library is not prepared, because cargo cannot read its configuration above the folder of the cache:\n\n{told}\n\n{}\n",
                    Self::AWAY
                ),
            )
        };
        let output = Self::ran(asked, limit).map_err(|error| match error.kind() {
            io::ErrorKind::TimedOut => (
                Trouble::Compiler,
                format!("rusterpret: cannot prepare the standard library: {error}\n"),
            ),
            _ => failed(error.to_string()),
        })?;
        if !output.status.success() {
            return Err(failed(
                String::from_utf8_lossy(&output.stderr)
                    .trim_end()
                    .to_owned(),
            ));
        }
        let settings = std::str::from_utf8(&output.stdout)
            .ok()
            .and_then(Json::parse)
            .ok_or_else(|| {
                failed(String::from(
                    "cargo config get answered in a form this version cannot read",
                ))
            })?;
        let mut switched = Vec::new();
        let named = |table: &str, key: &str| {
            format!(
                "it sets `{table}.{key}`, which Rusterpret cannot keep from the build of the standard library"
            )
        };
        for (table, value) in settings.members().unwrap_or_default() {
            let members = value.members().unwrap_or_default();
            match table.as_str() {
                "build" => {
                    for (key, _) in members {
                        if !Self::BUILD.contains(&key.as_str()) {
                            findings.push(named(table, key));
                        }
                    }
                }
                "target" => {
                    for (target, table) in members {
                        for (key, _) in table.members().unwrap_or_default() {
                            let own = target == Self::HOST && key == "linker";
                            if !own && !Self::TARGET.contains(&key.as_str()) {
                                findings.push(named(&format!("target.{target}"), key));
                            }
                        }
                    }
                }
                "profile" => {
                    for (profile, table) in members {
                        if profile != "release" {
                            continue;
                        }
                        for (key, _) in table.members().unwrap_or_default() {
                            let known = Self::PROFILE.iter().any(|(own, _)| own == key);
                            if !known && !Self::SPARED.contains(&key.as_str()) {
                                findings.push(named("profile.release", key));
                            }
                        }
                    }
                }
                "unstable" => {
                    for (key, value) in members {
                        match value {
                            Json::Flag(_) => switched.push(format!("unstable.{key}=false")),
                            _ => findings.push(named(table, key)),
                        }
                    }
                }
                "source" => {
                    for (key, _) in members {
                        if key == Self::SOURCE {
                            findings.push(named(table, key));
                        }
                    }
                }
                other if Self::HARMLESS.contains(&other) => {}
                other => findings.push(format!(
                    "it sets `{other}`, which Rusterpret cannot keep from the build of the standard library"
                )),
            }
        }
        match findings.is_empty() {
            true => Ok(switched),
            false => Err(refused(findings)),
        }
    }

    fn build(
        toolchain: &Path,
        name: &str,
        (folder, library, ready): (&Path, &Path, &Path),
        journal: &Journal,
        limit: Duration,
        placed: bool,
    ) -> Result<(), (Trouble, String)> {
        let failed = |error: String| {
            (
                Trouble::Compiler,
                format!("rusterpret: cannot prepare the standard library: {error}\n"),
            )
        };
        let unwritten = |error: io::Error| failed(error.to_string());
        let unmade = |error: io::Error| failed(format!("{}: {error}", folder.display()));
        fs::create_dir_all(folder).map_err(unmade)?;
        let lock = fs::File::create(folder.join("lock")).map_err(unmade)?;
        let began = Instant::now();
        let mut waited = false;
        loop {
            match lock.try_lock() {
                Ok(()) => break,
                Err(fs::TryLockError::Error(error)) => return Err(unwritten(error)),
                Err(fs::TryLockError::WouldBlock) if began.elapsed() >= limit => {
                    return Err(failed(format!(
                        "another process has held its preparation for longer than the limit of {} s. The limit is set with {} <seconds>",
                        limit.as_secs(),
                        Crates::SETTING
                    )));
                }
                Err(fs::TryLockError::WouldBlock) => {
                    if !waited {
                        journal.note(
                            "rusterpret: waiting for another process that prepares the standard library ...",
                        );
                    }
                    waited = true;
                    thread::sleep(Self::POLL);
                }
            }
        }
        if ready.is_file() {
            return Ok(());
        }
        let sources = toolchain.join(Self::SOURCES);
        if !sources.join("Cargo.toml").is_file() {
            return Err(failed(format!(
                "the sources of the standard library are missing. Install them with: rustup component add rust-src --toolchain {name}"
            )));
        }
        let (project, target) = (folder.join("project"), folder.join("target"));
        fs::create_dir_all(project.join("src")).map_err(unwritten)?;
        fs::write(project.join("Cargo.toml"), Self::MANIFEST).map_err(unwritten)?;
        fs::write(project.join("src/lib.rs"), "").map_err(unwritten)?;
        let switched = Self::configured(toolchain, &project, folder, limit)?;
        journal.note(
            "rusterpret: preparing the standard library for interpretation (once, about 15 seconds) ...",
        );
        let _ = fs::remove_dir_all(&target);
        let asked = |plan: bool| {
            let mut command = Self::cargo(toolchain, &project, folder, placed);
            command
                .args([
                    "check",
                    "--release",
                    "--offline",
                    "-Zbuild-std=std,panic_unwind,test",
                ])
                .args(match plan {
                    true => &["-Zunstable-options", "--unit-graph"][..],
                    false => &[][..],
                })
                .args(["--target", &Self::target(), "--target-dir"])
                .arg(&target)
                .arg("--config")
                .arg(format!(
                    "source.crates-io.replace-with=\"{}\"",
                    Self::SOURCE
                ))
                .arg("--config")
                .arg(format!(
                    "source.{}.directory={}",
                    Self::SOURCE,
                    Crates::quoted_text(&sources.join("vendor").display().to_string())
                ))
                .args(switched.iter().flat_map(|setting| ["--config", setting]));
            command
        };
        let planned = Self::ran(asked(true), limit).map_err(unwritten)?;
        if !planned.status.success() {
            return Err(failed(format!(
                "cargo ended with {}\n{}",
                planned.status,
                String::from_utf8_lossy(&planned.stderr)
            )));
        }
        let plan = std::str::from_utf8(&planned.stdout)
            .ok()
            .and_then(Json::parse);
        let own: Vec<PathBuf> = [&sources, &project]
            .into_iter()
            .filter_map(|folder| fs::canonicalize(folder).ok())
            .collect();
        let units = Graph::items(plan.as_ref(), "units");
        let foreign = units
            .iter()
            .map(|unit| Graph::text(unit.get("target").and_then(|target| target.get("src_path"))))
            .find(|source| {
                !fs::canonicalize(source)
                    .is_ok_and(|real| own.iter().any(|folder| real.starts_with(folder)))
            });
        if own.len() != 2 || units.is_empty() || foreign.is_some() {
            return Err((
                Trouble::Unsupported,
                format!(
                    "rusterpret: the standard library is not prepared, because cargo would take a package of it from another place than the sources of the toolchain: {}\n\n{}\n",
                    foreign.unwrap_or_else(|| String::from("its plan names no package")),
                    Self::AWAY
                ),
            ));
        }
        let command = asked(false);
        let output = Self::ran(command, limit).map_err(unwritten)?;
        if !output.status.success() {
            return Err(failed(format!(
                "cargo ended with {}\n{}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            )));
        }
        let files = library.join("lib/rustlib").join(Self::target()).join("lib");
        fs::create_dir_all(&files).map_err(unwritten)?;
        Self::collect(&target, &files).map_err(unwritten)?;
        fs::write(ready, Self::FLAGS).map_err(unwritten)?;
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

struct Options {
    port: Option<u16>,
    patience: Duration,
    lock: Duration,
    cargo: Duration,
    api: bool,
    hosts: Vec<String>,
    target: Option<String>,
}

struct Cli;

impl Cli {
    const VERSION: [&'static str; 2] = ["--version", "-V"];
    const API: &'static str = "--api";
    const USAGE: &'static str = "usage: rusterpret [serve] [<folder> | <file.rs>] [--port <port>] [--analysis-limit <seconds>] [--cargo-limit <seconds>] [--lock-limit <seconds>] [--api [--host <name>]]\n       rusterpret mcp [<folder> | <file.rs>] [--port <port> [--api] [--host <name>]] [--analysis-limit <seconds>] [--cargo-limit <seconds>] [--lock-limit <seconds>]\n       rusterpret playground [--port <port>] [--preview-port <port> | --one-address] [--sessions <number>] [--idle <seconds>] [--lifetime <seconds>] [--call-limit <seconds>] [--host <name>] [--machine <program> --kernel <file> --image <file> [--memory <MiB>] [--processors <number>]]\n       rusterpret cache [prune [--all] [--dry-run]]\n       rusterpret --version | -V";

    fn options(rest: &[&str], served: bool) -> Option<Options> {
        let mut options = Options {
            port: served.then_some(Server::PORT),
            patience: Duration::from_secs(Workers::PATIENCE),
            lock: Limits::DEFAULT.lock,
            cargo: Duration::from_secs(Crates::LIMIT),
            api: false,
            hosts: Vec::new(),
            target: None,
        };
        let mut rest = rest.iter();
        while let Some(name) = rest.next() {
            match *name {
                Self::API => options.api = true,
                "--host" => {
                    let host = rest.next().filter(|host| {
                        !host.is_empty() && host.chars().all(|sign| sign.is_ascii_graphic())
                    })?;
                    options.hosts.push((*host).to_owned());
                }
                "--port" => options.port = Some(rest.next()?.parse().ok()?),
                name if [Workers::SETTING, Limits::LOCK, Crates::SETTING].contains(&name) => {
                    let seconds = rest
                        .next()?
                        .parse()
                        .ok()
                        .filter(|seconds| (1..=Workers::LONGEST).contains(seconds))?;
                    let limit = Duration::from_secs(seconds);
                    match name {
                        Limits::LOCK => options.lock = limit,
                        Crates::SETTING => options.cargo = limit,
                        _ => options.patience = limit,
                    }
                }
                target if !target.starts_with("--") && options.target.is_none() => {
                    options.target = Some(target.to_owned());
                }
                _ => return None,
            }
        }
        let named = options.hosts.is_empty() || (options.api || !served);
        (options.port.is_some() || (!options.api && options.hosts.is_empty()))
            .then_some(options)
            .filter(|_| named)
    }

    fn parted(arguments: Vec<String>) -> Vec<String> {
        arguments
            .into_iter()
            .flat_map(|argument| match argument.split_once('=') {
                Some((name, value)) if argument.starts_with("--") && name != Self::API => {
                    vec![name.to_owned(), value.to_owned()]
                }
                _ => vec![argument],
            })
            .collect()
    }

    fn run() -> ExitCode {
        if let Some(shim) = Shim::active() {
            return shim.run(std::env::args_os().skip(1).collect());
        }
        let arguments: Vec<String> = match std::env::args_os()
            .skip(1)
            .map(OsString::into_string)
            .collect()
        {
            Ok(arguments) => arguments,
            Err(argument) => {
                eprintln!(
                    "rusterpret: the argument {} is not valid UTF-8, and Rusterpret takes only folders, files and options named in UTF-8",
                    argument.to_string_lossy()
                );
                return ExitCode::from(2);
            }
        };
        if arguments == [Craft::FLAG] {
            return Craft::work();
        }
        if arguments.first().map(String::as_str) == Some(Enclosed::FLAG) {
            return Enclosed::work(&arguments[1..]);
        }
        match arguments.as_slice() {
            [flag, library] if flag == Worker::FLAG => return Frontend::work(library, None),
            [flag, library, within, home] if flag == Worker::FLAG => {
                return Frontend::work(library, Some((within, home)));
            }
            _ => {}
        }
        let arguments = Self::parted(arguments);
        let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
        if let [flag] = arguments.as_slice()
            && Self::VERSION.contains(flag)
        {
            println!("rusterpret {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        if let ["playground", rest @ ..] = arguments.as_slice() {
            return Playground::run(rest);
        }
        if let ["cache", rest @ ..] = arguments.as_slice() {
            return Pantry::run(rest);
        }
        let (served, rest) = match arguments.as_slice() {
            ["serve", rest @ ..] => (true, rest),
            ["mcp", rest @ ..] => (false, rest),
            rest => (true, rest),
        };
        let Some(options) = Self::options(rest, served) else {
            eprintln!("{}", Self::USAGE);
            return ExitCode::from(2);
        };
        let target = options.target.as_deref().unwrap_or(".");
        let Some(site) = Site::open(target) else {
            eprintln!("rusterpret: {target} is neither a folder nor a readable .rs file");
            return ExitCode::from(2);
        };
        let listener = match options.port.map(Server::bind).transpose() {
            Ok(listener) => listener,
            Err(error) => {
                eprintln!(
                    "rusterpret: cannot serve on 127.0.0.1:{}: {error}",
                    options.port.unwrap_or_default()
                );
                return ExitCode::FAILURE;
            }
        };
        let address = listener
            .as_ref()
            .and_then(|listener| listener.local_addr().ok());
        let hosts = address.map_or_else(Vec::new, |address| {
            let mut hosts = Access::hosts(address.port()).to_vec();
            hosts.extend(options.hosts);
            hosts
        });
        let journal = Arc::new(Journal::new(served));
        let guarded = options.api || !served;
        let cache = match Library::settled(guarded.then(|| site.folder())) {
            Ok(cache) => cache,
            Err((code, refused)) => {
                eprintln!("rusterpret: {refused}");
                return code;
            }
        };
        let (_, library, _) = Library::places(&cache, guarded);
        let shelves = cache.clone();
        let stock = Larder {
            cache: Some(cache),
            limit: options.cargo,
            patience: options.patience,
            journal: Arc::clone(&journal),
            shelved: Larder::stocked(false),
            placed: guarded,
            tenancy: Mutex::default(),
        };
        let stocked = match stock.first() {
            Ok(()) => true,
            Err((_, report)) => {
                journal.note(report.trim_end());
                journal.note(
                    "rusterpret: the server starts without the standard library, and every page answers with this reason until it is prepared",
                );
                false
            }
        };
        let access = address
            .filter(|_| options.api)
            .map(|address| Access::open(address.port()));
        let within = if options.api || !served {
            site.root.display().to_string()
        } else {
            String::new()
        };
        let crates = Crates::new(
            (
                site.single.is_none().then(|| site.root.clone()),
                site.given.clone(),
            ),
            library.clone(),
            !within.is_empty(),
            options.cargo,
            Arc::clone(&journal),
        );
        if stocked {
            crates.settle(options.patience);
        }
        let server = Arc::new(Server {
            site,
            workshop: Workshop {
                shelf: Mutex::default(),
                crates,
                stock,
                workers: Workers {
                    library,
                    patience: options.patience,
                    within,
                    pool: Mutex::default(),
                    freed: Condvar::new(),
                    holdings: Mutex::default(),
                },
                journal: Arc::clone(&journal),
            },
            limits: Limits::chosen(options.lock),
            arenas: Arenas::default(),
            journal,
            access,
            address,
            hosts,
        });
        server.announce();
        if let Some(told) = Pantry::told(&shelves) {
            server.journal.note(told);
        }
        match listener {
            Some(listener) if served => {
                Tether::hold();
                server.workshop.workers.warm();
                server.listen(&listener);
                ExitCode::SUCCESS
            }
            Some(listener) => {
                let site = Arc::clone(&server);
                match thread::Builder::new().spawn(move || site.listen(&listener)) {
                    Ok(_) => Mcp::serve(&server),
                    Err(error) => {
                        eprintln!("rusterpret: the site cannot be served: {error}");
                        ExitCode::FAILURE
                    }
                }
            }
            None => Mcp::serve(&server),
        }
    }
}

fn main() -> ExitCode {
    Cli::run()
}
