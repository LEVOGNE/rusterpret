#![feature(rustc_private)]

extern crate rustc_abi;
extern crate rustc_driver;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_span;
extern crate rustc_target;

mod machine;

use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::process::{Command, ExitCode};

use rustc_driver::{Callbacks, Compilation};
use rustc_hir::def::DefKind;
use rustc_interface::interface::Compiler;
use rustc_middle::mir;
use rustc_middle::ty::{self, Instance, InstanceKind, ShimKind, Ty, TyCtxt};
use rustc_target::callconv::PassMode;

struct Exports(HashSet<String>);

impl Exports {
    fn read(files: &str) -> Exports {
        let mut names = HashSet::new();
        for file in files.split(':') {
            let output = Command::new("nm")
                .args(["-gU", file])
                .output()
                .expect("nm must run");
            for line in String::from_utf8_lossy(&output.stdout).lines() {
                if let Some(name) = line.split_whitespace().nth(2) {
                    names.insert(name.strip_prefix('_').unwrap_or(name).to_owned());
                }
            }
        }
        Exports(names)
    }
}

struct Survey<'tcx> {
    tcx: TyCtxt<'tcx>,
    exports: Exports,
    seen: HashSet<Instance<'tcx>>,
    queue: VecDeque<Instance<'tcx>>,
    interpreted: usize,
    local: usize,
    blocks: usize,
    native: BTreeMap<String, String>,
    intrinsics: BTreeMap<String, usize>,
    foreign: BTreeMap<String, bool>,
    virtuals: BTreeSet<String>,
    gaps: BTreeSet<String>,
    constructors: BTreeSet<String>,
    indirect: usize,
    plans: Vec<String>,
    census: BTreeMap<String, usize>,
    largest: Vec<(usize, String)>,
}

impl<'tcx> Survey<'tcx> {
    fn count(&mut self, key: String) {
        *self.census.entry(key).or_default() += 1;
    }

    fn census(&mut self, instance: Instance<'tcx>, body: &mir::Body<'tcx>) {
        self.largest.push((body.basic_blocks.len(), self.path(instance)));
        for declaration in body.local_decls.iter() {
            let ty = self.monomorphic(instance, declaration.ty);
            let key = match self.tcx.layout_of(Self::environment().as_query_input(ty)) {
                Ok(layout) => format!("layout {:?}", std::mem::discriminant(&layout.backend_repr)).replace("Discriminant", ""),
                Err(_) => String::from("layout error"),
            };
            let kind = match ty.kind() {
                ty::Bool | ty::Char | ty::Int(_) | ty::Uint(_) | ty::Float(_) => format!("type {ty}"),
                ty::Adt(..) => String::from("type struct/enum/union"),
                ty::Ref(..) => String::from("type reference"),
                ty::RawPtr(..) => String::from("type raw pointer"),
                ty::Tuple(parts) if parts.is_empty() => String::from("type unit"),
                ty::Tuple(_) => String::from("type tuple"),
                ty::Array(..) => String::from("type array"),
                ty::Slice(_) | ty::Str => String::from("type slice/str"),
                ty::FnDef(..) => String::from("type fn item"),
                ty::FnPtr(..) => String::from("type fn pointer"),
                ty::Closure(..) => String::from("type closure"),
                ty::Dynamic(..) => String::from("type dyn"),
                ty::Never => String::from("type never"),
                other => format!("type other {other:?}").chars().take(40).collect(),
            };
            self.count(key);
            self.count(kind);
        }
        for data in body.basic_blocks.iter() {
            for statement in &data.statements {
                let key = match &statement.kind {
                    mir::StatementKind::Assign(assign) => {
                        for element in assign.0.projection.iter() {
                            self.count(format!("projection {:?}", element).split(['(', ' ']).take(2).collect::<Vec<_>>().join(" "));
                        }
                        match &assign.1 {
                            mir::Rvalue::BinaryOp(operator, _) => format!("rvalue BinaryOp {operator:?}"),
                            mir::Rvalue::UnaryOp(operator, _) => format!("rvalue UnaryOp {operator:?}"),
                            mir::Rvalue::Cast(kind, ..) => format!("rvalue Cast {kind:?}").split('(').next().unwrap_or("").to_owned() + &match kind {
                                mir::CastKind::PointerCoercion(coercion, _) => format!(" {coercion:?}"),
                                _ => String::new(),
                            },
                            mir::Rvalue::Aggregate(kind, _) => format!("rvalue Aggregate {}", format!("{kind:?}").split('(').next().unwrap_or("")),
                            mir::Rvalue::Ref(_, kind, _) => format!("rvalue Ref {kind:?}"),
                            mir::Rvalue::RawPtr(kind, _) => format!("rvalue RawPtr {kind:?}"),
                            other => format!("rvalue {}", format!("{other:?}").split(['(', ' ']).next().unwrap_or("")),
                        }
                    }
                    other => format!("statement {}", format!("{other:?}").split(['(', ' ']).next().unwrap_or("")),
                };
                self.count(key);
            }
            let key = match &data.terminator().kind {
                mir::TerminatorKind::Call { .. } => String::from("terminator Call"),
                other => format!("terminator {}", format!("{:?}", other.name())),
            };
            self.count(key);
        }
    }

    const LIMIT: usize = 100_000;

    fn environment() -> ty::TypingEnv<'tcx> {
        ty::TypingEnv::fully_monomorphized()
    }

    fn run(&mut self) {
        let roots: Vec<_> = self
            .tcx
            .hir_body_owners()
            .filter(|owner| matches!(self.tcx.def_kind(*owner), DefKind::Fn | DefKind::AssocFn))
            .filter(|owner| self.tcx.generics_of(*owner).count() == 0)
            .map(|owner| Instance::mono(self.tcx, owner.to_def_id()))
            .collect();
        self.queue.extend(roots);
        while let Some(instance) = self.queue.pop_front() {
            if self.seen.len() >= Self::LIMIT {
                println!("LIMIT of {} instances reached", Self::LIMIT);
                break;
            }
            if self.seen.insert(instance) {
                self.visit(instance);
            }
        }
    }

    fn path(&self, instance: Instance<'tcx>) -> String {
        self.tcx
            .def_path_str_with_args(instance.def_id(), instance.args)
    }

    fn visit(&mut self, instance: Instance<'tcx>) {
        let def_id = instance.def_id();
        match instance.def {
            InstanceKind::Intrinsic(_) | InstanceKind::LlvmIntrinsic(_) => {
                *self
                    .intrinsics
                    .entry(self.tcx.item_name(def_id).to_string())
                    .or_default() += 1;
                return;
            }
            InstanceKind::Virtual(..) => {
                self.virtuals.insert(self.path(instance));
                return;
            }
            InstanceKind::Shim(ShimKind::DropGlue(_, None)) => return,
            InstanceKind::Item(_) => {
                let symbol = self.tcx.symbol_name(instance).name.to_owned();
                if self.tcx.is_foreign_item(def_id) {
                    let exported = self.exports.0.contains(&symbol);
                    self.foreign.insert(symbol, exported);
                    return;
                }
                if !def_id.is_local() && self.exports.0.contains(&symbol) {
                    let abi = self.abi(instance);
                    let path = self.path(instance);
                    if path.starts_with("probe::") {
                        self.plans.push(format!("PLAN {path} {symbol} {abi}"));
                    }
                    self.native.insert(path, abi);
                    return;
                }
                if matches!(self.tcx.def_kind(def_id), DefKind::Ctor(..)) {
                    self.constructors.insert(self.path(instance));
                    return;
                }
                if !self.tcx.is_mir_available(def_id) {
                    self.gaps.insert(format!("{} [{symbol}]", self.path(instance)));
                    return;
                }
            }
            _ => {}
        }
        self.walk(instance);
    }

    fn monomorphic(&self, instance: Instance<'tcx>, ty: Ty<'tcx>) -> Ty<'tcx> {
        instance.instantiate_mir_and_normalize_erasing_regions(
            self.tcx,
            Self::environment(),
            ty::EarlyBinder::bind(self.tcx, ty),
        )
    }

    fn walk(&mut self, instance: Instance<'tcx>) {
        self.interpreted += 1;
        if instance.def_id().is_local() {
            self.local += 1;
        }
        let body = self.tcx.instance_mir(instance.def);
        self.blocks += body.basic_blocks.len();
        self.census(instance, body);
        for data in body.basic_blocks.iter() {
            match &data.terminator().kind {
                mir::TerminatorKind::Call { func, .. } | mir::TerminatorKind::TailCall { func, .. } => {
                    let ty = self.monomorphic(instance, func.ty(body, self.tcx));
                    match *ty.kind() {
                        ty::FnDef(def_id, bound) => {
                            let Some(args) = bound.no_bound_vars() else {
                                self.gaps.insert(String::from("call with bound variables"));
                                continue;
                            };
                            match Instance::try_resolve(self.tcx, Self::environment(), def_id, args) {
                                Ok(Some(callee)) => self.queue.push_back(callee),
                                _ => {
                                    self.gaps.insert(format!(
                                        "unresolved {}",
                                        self.tcx.def_path_str_with_args(def_id, args)
                                    ));
                                }
                            }
                        }
                        _ => self.indirect += 1,
                    }
                }
                mir::TerminatorKind::Drop { place, .. } => {
                    let ty = self.monomorphic(instance, place.ty(body, self.tcx).ty);
                    self.queue
                        .push_back(Instance::resolve_drop_glue(self.tcx, ty));
                }
                _ => {}
            }
        }
    }

    fn mode(mode: &PassMode, size: u64) -> String {
        match mode {
            PassMode::Ignore => String::from("ignore"),
            PassMode::Direct(_) => format!("direct:{size}"),
            PassMode::Pair(..) => format!("pair:{size}"),
            PassMode::Cast { .. } => format!("cast:{size}"),
            PassMode::Indirect { .. } => format!("indirect:{size}"),
            PassMode::IndirectUnsized { .. } => format!("unsized:{size}"),
        }
    }

    fn abi(&self, instance: Instance<'tcx>) -> String {
        let query = Self::environment().as_query_input((instance, ty::List::empty()));
        match self.tcx.fn_abi_of_instance(query) {
            Ok(abi) => {
                let arguments: Vec<String> = abi
                    .args
                    .iter()
                    .map(|argument| Self::mode(&argument.mode, argument.layout.size.bytes()))
                    .collect();
                format!(
                    "args={} ret={}",
                    if arguments.is_empty() { String::from("-") } else { arguments.join(",") },
                    Self::mode(&abi.ret.mode, abi.ret.layout.size.bytes())
                )
            }
            Err(error) => format!("abi-error:{error:?}"),
        }
    }

    fn vtables(&self) {
        for owner in self.tcx.hir_body_owners() {
            if !matches!(self.tcx.def_kind(owner), DefKind::Fn | DefKind::Closure) {
                continue;
            }
            let body = self.tcx.optimized_mir(owner.to_def_id());
            for data in body.basic_blocks.iter() {
                for statement in &data.statements {
                    let mir::StatementKind::Assign(assign) = &statement.kind else {
                        continue;
                    };
                    let mir::Rvalue::Cast(mir::CastKind::PointerCoercion(coercion, _), operand, target) = &assign.1 else {
                        continue;
                    };
                    let source = operand.ty(body, self.tcx);
                    println!("COERCION {coercion:?} {source} -> {target}");
                    if let ty::FnDef(def_id, bound) = source.kind()
                        && let Some(args) = bound.no_bound_vars()
                    {
                        let instance = Instance::mono(self.tcx, *def_id);
                        let _ = args;
                        println!("  CALLBACK {} {}", self.path(instance), self.abi(instance));
                    }
                    let (Some(from), Some(to)) = (source.builtin_deref(true), target.builtin_deref(true)) else {
                        continue;
                    };
                    let ty::Dynamic(predicates, ..) = to.kind() else {
                        continue;
                    };
                    let Some(principal) = predicates.principal() else {
                        continue;
                    };
                    let trait_ref = principal.skip_binder().with_self_ty(self.tcx, from);
                    for (index, entry) in self.tcx.vtable_entries(trait_ref).iter().enumerate() {
                        match entry {
                            ty::VtblEntry::Method(instance) => println!(
                                "  VTABLE {from} as {to} [{index}] method {} {}",
                                self.path(*instance),
                                self.abi(*instance)
                            ),
                            other => println!("  VTABLE {from} as {to} [{index}] {other:?}"),
                        }
                    }
                }
            }
        }
    }

    fn layouts(&self) {
        for owner in self.tcx.hir_body_owners() {
            if self.tcx.def_kind(owner) != DefKind::Fn {
                continue;
            }
            let body = self.tcx.optimized_mir(owner.to_def_id());
            let mut shown = HashSet::new();
            for declaration in body.local_decls.iter() {
                let ty = declaration.ty;
                if let ty::Adt(definition, _) = ty.kind()
                    && self.tcx.def_path_str(definition.did()).starts_with("probe::")
                    && shown.insert(ty)
                {
                    let layout = self
                        .tcx
                        .layout_of(Self::environment().as_query_input(ty))
                        .expect("layout");
                    let offsets: Vec<String> = (0..layout.fields.count())
                        .map(|field| layout.fields.offset(field).bytes().to_string())
                        .collect();
                    println!(
                        "LAYOUT {ty} size={} align={} offsets={}",
                        layout.size.bytes(),
                        layout.align.bytes(),
                        offsets.join(",")
                    );
                }
            }
        }
    }

    fn report(&self) {
        println!("instances visited: {}", self.seen.len());
        println!(
            "interpreted (MIR available): {} functions, {} of them in user code, {} blocks",
            self.interpreted, self.local, self.blocks
        );
        println!("native calls (exported symbol): {}", self.native.len());
        for (path, abi) in &self.native {
            println!("  NATIVE {path}  {abi}");
        }
        let calls: usize = self.intrinsics.values().sum();
        println!("intrinsics: {} distinct ({calls} uses)", self.intrinsics.len());
        println!(
            "  {}",
            self.intrinsics.keys().cloned().collect::<Vec<_>>().join(", ")
        );
        println!("foreign functions: {}", self.foreign.len());
        for (symbol, exported) in &self.foreign {
            println!("  FOREIGN {symbol} exported={exported}");
        }
        println!("virtual calls (dyn Trait): {}", self.virtuals.len());
        for path in &self.virtuals {
            println!("  VIRTUAL {path}");
        }
        println!("indirect calls (fn pointers): {}", self.indirect);
        println!("constructors used as functions: {}", self.constructors.len());
        for path in &self.constructors {
            println!("  CONSTRUCTOR {path}");
        }
        println!("GAPS (neither MIR nor symbol): {}", self.gaps.len());
        for gap in self.gaps.iter().take(60) {
            println!("  GAP {gap}");
        }
        for plan in &self.plans {
            println!("{plan}");
        }
        for (key, count) in &self.census {
            println!("CENSUS {count:>6} {key}");
        }
        let mut largest = self.largest.clone();
        largest.sort_by(|a, b| b.0.cmp(&a.0));
        for (blocks, path) in largest.iter().take(8) {
            println!("LARGEST {blocks:>4} blocks {}", path.chars().take(120).collect::<String>());
        }
    }
}

struct Analyzer {
    exports: String,
}

impl Callbacks for Analyzer {
    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        let mut survey = Survey {
            tcx,
            exports: Exports::read(&self.exports),
            seen: HashSet::new(),
            queue: VecDeque::new(),
            interpreted: 0,
            local: 0,
            blocks: 0,
            native: BTreeMap::new(),
            intrinsics: BTreeMap::new(),
            foreign: BTreeMap::new(),
            virtuals: BTreeSet::new(),
            gaps: BTreeSet::new(),
            constructors: BTreeSet::new(),
            indirect: 0,
            plans: Vec::new(),
            census: BTreeMap::new(),
            largest: Vec::new(),
        };
        survey.layouts();
        survey.vtables();
        survey.run();
        survey.report();
        Compilation::Stop
    }
}

struct Frontend;

impl Callbacks for Frontend {
    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        for owner in tcx.hir_body_owners() {
            if matches!(tcx.def_kind(owner), DefKind::Fn | DefKind::AssocFn | DefKind::Closure) {
                let _ = tcx.optimized_mir(owner.to_def_id());
            }
        }
        Compilation::Stop
    }
}

struct Walk {
    exports: String,
    instances: usize,
}

impl Callbacks for Walk {
    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        let mut survey = Survey {
            tcx,
            exports: Exports::read(&self.exports),
            seen: HashSet::new(),
            queue: VecDeque::new(),
            interpreted: 0,
            local: 0,
            blocks: 0,
            native: BTreeMap::new(),
            intrinsics: BTreeMap::new(),
            foreign: BTreeMap::new(),
            virtuals: BTreeSet::new(),
            gaps: BTreeSet::new(),
            constructors: BTreeSet::new(),
            indirect: 0,
            plans: Vec::new(),
            census: BTreeMap::new(),
            largest: Vec::new(),
        };
        survey.run();
        self.instances = survey.seen.len();
        Compilation::Stop
    }
}

struct Exec {
    natives: String,
    x: i32,
}

impl Callbacks for Exec {
    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        let natives: &'static machine::Natives = Box::leak(Box::new(machine::Natives::open(&self.natives)));
        let run = tcx
            .hir_body_owners()
            .find(|owner| tcx.def_kind(*owner) == DefKind::Fn && tcx.item_name(owner.to_def_id()).as_str() == "run")
            .expect("run");
        let instance = Instance::mono(tcx, run.to_def_id());
        let body = tcx.instance_mir(instance.def);
        let size = tcx
            .layout_of(ty::TypingEnv::fully_monomorphized().as_query_input(body.return_ty()))
            .expect("layout")
            .size
            .bytes();
        let mut times = Vec::new();
        let mut answer = String::new();
        for round in 0..30 {
            let mut machine = machine::Machine::new(tcx, natives);
            let started = std::time::Instant::now();
            let result = machine.call(instance, vec![self.x.to_le_bytes().to_vec()], size);
            times.push(started.elapsed().as_secs_f64() * 1000.0);
            if round == 0 {
                answer = match &result {
                    Ok(bytes) if bytes.len() == 4 => format!("run({}) = {}", self.x, i32::from_le_bytes(bytes[..4].try_into().expect("four"))),
                    Ok(bytes) => format!("run({}) returned {} bytes", self.x, bytes.len()),
                    Err(error) => format!("STOPPED: {error}"),
                };
                let mut natives_used: Vec<&String> = machine.log.iter().collect();
                natives_used.sort();
                natives_used.dedup();
                println!("{answer}");
                println!(
                    "steps {} (statements and terminators), interpreted calls {}, native calls {}, intrinsics {}, deepest stack {}",
                    machine.counters.steps,
                    machine.counters.interpreted_calls,
                    machine.counters.native_calls,
                    machine.counters.intrinsic_calls,
                    machine.counters.frames_max
                );
                for line in natives_used {
                    println!("  {line}");
                }
                if result.is_err() {
                    break;
                }
            }
        }
        let first = times[0];
        let mut rest = times[1..].to_vec();
        rest.sort_by(f64::total_cmp);
        if !rest.is_empty() {
            println!("time: first {first:.3} ms, then median {:.3} ms", rest[rest.len() / 2]);
        }
        Compilation::Stop
    }
}

struct Probe {
    natives: String,
    x: i32,
    value: Option<i32>,
}

impl Callbacks for Probe {
    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        let natives: &'static machine::Natives = Box::leak(Box::new(machine::Natives::open(&self.natives)));
        let run = tcx
            .hir_body_owners()
            .find(|owner| tcx.def_kind(*owner) == DefKind::Fn && tcx.item_name(owner.to_def_id()).as_str() == "run")
            .expect("run");
        let instance = Instance::mono(tcx, run.to_def_id());
        let mut machine = machine::Machine::new(tcx, natives);
        self.value = machine
            .call(instance, vec![self.x.to_le_bytes().to_vec()], 4)
            .ok()
            .map(|bytes| i32::from_le_bytes(bytes[..4].try_into().expect("four")));
        Compilation::Stop
    }
}

struct Repeat;

impl Repeat {
    fn run(arguments: &[String], rounds: usize) {
        let mut samples = Vec::new();
        for _ in 0..rounds {
            let started = std::time::Instant::now();
            let _ = rustc_driver::catch_fatal_errors(|| rustc_driver::compiler_entrypoint(arguments, &mut Frontend));
            samples.push(started.elapsed().as_secs_f64() * 1000.0);
        }
        let first = samples[0];
        let mut rest = samples[1..].to_vec();
        rest.sort_by(f64::total_cmp);
        println!(
            "in-process frontend with optimized MIR: first {first:.1} ms, then median {:.1} ms, min {:.1} ms, max {:.1} ms",
            rest[rest.len() / 2],
            rest[0],
            rest[rest.len() - 1]
        );
    }
}

fn main() -> ExitCode {
    let mut arguments: Vec<String> = std::env::args().collect();
    let exports = arguments.remove(1);
    if exports == "repeat" {
        Repeat::run(&arguments, 20);
        return ExitCode::SUCCESS;
    }
    if let Some(rest) = exports.strip_prefix("bytes=") {
        let (count, natives) = rest.split_once('@').expect("bytes=<count>@<natives>");
        let mut text = Vec::new();
        for position in 0..count.parse::<i32>().expect("count") {
            let mut exec = Probe { natives: natives.to_owned(), x: position, value: None };
            let _ = rustc_driver::catch_fatal_errors(|| rustc_driver::compiler_entrypoint(&arguments, &mut exec));
            match exec.value {
                Some(byte) if byte >= 0 => text.push(byte as u8),
                _ => break,
            }
        }
        println!("interpreted text: {}", String::from_utf8_lossy(&text));
        return ExitCode::SUCCESS;
    }
    if let Some(rest) = exports.strip_prefix("exec=") {
        let (x, natives) = rest.split_once('@').expect("exec=<x>@<natives>");
        let mut exec = Exec { natives: natives.to_owned(), x: x.parse().expect("x") };
        let _ = rustc_driver::catch_fatal_errors(|| rustc_driver::compiler_entrypoint(&arguments, &mut exec));
        return ExitCode::SUCCESS;
    }
    if let Some(exports) = exports.strip_prefix("walk=") {
        let mut samples = Vec::new();
        let mut instances = 0;
        for _ in 0..20 {
            let mut walk = Walk { exports: exports.to_owned(), instances: 0 };
            let started = std::time::Instant::now();
            let _ = rustc_driver::catch_fatal_errors(|| rustc_driver::compiler_entrypoint(&arguments, &mut walk));
            samples.push(started.elapsed().as_secs_f64() * 1000.0);
            instances = walk.instances;
        }
        let first = samples[0];
        let mut rest = samples[1..].to_vec();
        rest.sort_by(f64::total_cmp);
        println!(
            "in-process frontend plus walk over {instances} instances: first {first:.1} ms, then median {:.1} ms, min {:.1} ms",
            rest[rest.len() / 2],
            rest[0]
        );
        return ExitCode::SUCCESS;
    }
    let mut analyzer = Analyzer { exports };
    match rustc_driver::catch_fatal_errors(|| rustc_driver::compiler_entrypoint(&arguments, &mut analyzer)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
