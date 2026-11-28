use cranelift_codegen::ir::{
    self, AbiParam, Block, BlockArg, FuncRef, InstBuilder, MemFlagsData, UserFuncName, condcodes::IntCC, types,
};
use cranelift_codegen::settings::{self, Configurable};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{FuncId, Linkage, Module, default_libcall_names};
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
        println!("{label:<62} {:>9.3} ms", duration.as_secs_f64() * 1000.0);
    }
}

struct Checked;

impl Checked {
    fn fib(n: i32, depth: usize, steps: &mut u64) -> Result<i32, Fault> {
        if n < 2 {
            return Ok(n);
        }
        *steps += 2;
        if *steps > Words::STEPS {
            return Err(Fault::Steps);
        }
        if depth + 1 >= Words::DEPTH {
            return Err(Fault::Depth);
        }
        let left = Checked::fib(n.checked_sub(1).ok_or(Fault::Overflow)?, depth + 1, steps)?;
        let right = Checked::fib(n.checked_sub(2).ok_or(Fault::Overflow)?, depth + 1, steps)?;
        left.checked_add(right).ok_or(Fault::Overflow)
    }

    fn sum(n: i32) -> Result<i32, Fault> {
        let mut steps = 0u64;
        let mut index = 0i32;
        let mut total = 0i32;
        while index < black_box(n) {
            total = total.checked_add(3).ok_or(Fault::Overflow)?;
            index = index.checked_add(1).ok_or(Fault::Overflow)?;
            steps += 1;
            if steps > Words::STEPS {
                return Err(Fault::Steps);
            }
        }
        Ok(total)
    }
}

#[repr(C)]
struct Context {
    steps: u64,
    fault: i32,
}

#[derive(Clone, Copy, PartialEq)]
enum Safety {
    Memory,
    Register,
    Raw,
}

impl Safety {
    fn label(self) -> &'static str {
        match self {
            Safety::Memory => "checked, counter in memory",
            Safety::Register => "checked, counter in register",
            Safety::Raw => "unchecked",
        }
    }
}

struct Compiled {
    module: Option<JITModule>,
    entry: extern "C" fn(*mut Context, i32) -> i32,
    bytes: usize,
}

impl Compiled {
    fn run(&self, argument: i32) -> Result<i32, Fault> {
        let mut context = Context { steps: 0, fault: 0 };
        let value = (self.entry)(&mut context, argument);
        match context.fault {
            0 => Ok(value),
            1 => Err(Fault::Overflow),
            2 => Err(Fault::Steps),
            _ => Err(Fault::Depth),
        }
    }
}

impl Drop for Compiled {
    fn drop(&mut self) {
        if let Some(module) = self.module.take() {
            unsafe { module.free_memory() };
        }
    }
}

struct Jit;

impl Jit {
    fn module(level: &str) -> JITModule {
        let mut flags = settings::builder();
        flags.set("use_colocated_libcalls", "false").expect("flag");
        flags.set("is_pic", "false").expect("flag");
        flags.set("opt_level", level).expect("flag");
        flags.set("enable_verifier", "false").expect("flag");
        let isa = cranelift_native::builder().expect("host").finish(settings::Flags::new(flags)).expect("isa");
        JITModule::new(JITBuilder::with_isa(isa, default_libcall_names()))
    }

    fn compile(functions: &[Function], safety: Safety, level: &str) -> Compiled {
        let mut module = Jit::module(level);
        let mut inner = module.make_signature();
        inner.params.push(AbiParam::new(types::I64));
        inner.params.push(AbiParam::new(types::I32));
        inner.params.push(AbiParam::new(types::I32));
        inner.returns.push(AbiParam::new(types::I32));
        inner.returns.push(AbiParam::new(types::I32));
        let ids: Vec<FuncId> = (0..functions.len())
            .map(|index| module.declare_function(&format!("f{index}"), Linkage::Local, &inner).expect("declare"))
            .collect();
        let mut context = module.make_context();
        let mut builder_context = FunctionBuilderContext::new();
        let mut bytes = 0;
        for (index, function) in functions.iter().enumerate() {
            context.func.signature = inner.clone();
            context.func.name = UserFuncName::user(0, ids[index].as_u32());
            Jit::body(&mut module, &mut context.func, &mut builder_context, function, &ids, safety);
            module.define_function(ids[index], &mut context).expect("define");
            bytes += context.compiled_code().map_or(0, |code| code.code_buffer().len());
            module.clear_context(&mut context);
        }
        let mut outer = module.make_signature();
        outer.params.push(AbiParam::new(types::I64));
        outer.params.push(AbiParam::new(types::I32));
        outer.returns.push(AbiParam::new(types::I32));
        let entry = module.declare_function("entry", Linkage::Local, &outer).expect("declare");
        context.func.signature = outer;
        context.func.name = UserFuncName::user(0, entry.as_u32());
        {
            let mut builder = FunctionBuilder::new(&mut context.func, &mut builder_context);
            let block = builder.create_block();
            builder.append_block_params_for_function_params(block);
            builder.switch_to_block(block);
            let pointer = builder.block_params(block)[0];
            let argument = builder.block_params(block)[1];
            let callee = module.declare_func_in_func(ids[0], builder.func);
            let depth = builder.ins().iconst(types::I32, 0);
            let call = builder.ins().call(callee, &[pointer, argument, depth]);
            let (value, fault) = (builder.inst_results(call)[0], builder.inst_results(call)[1]);
            builder.ins().store(MemFlagsData::trusted(), fault, pointer, 8);
            builder.ins().return_(&[value]);
            builder.seal_all_blocks();
            builder.finalize(module.target_config());
        }
        module.define_function(entry, &mut context).expect("define");
        bytes += context.compiled_code().map_or(0, |code| code.code_buffer().len());
        module.clear_context(&mut context);
        module.finalize_definitions().expect("finalize");
        let address = module.get_finalized_function(entry);
        let entry = unsafe { std::mem::transmute::<*const u8, extern "C" fn(*mut Context, i32) -> i32>(address) };
        Compiled { module: Some(module), entry, bytes }
    }

    fn body(
        module: &mut JITModule,
        target: &mut ir::Function,
        builder_context: &mut FunctionBuilderContext,
        function: &Function,
        ids: &[FuncId],
        safety: Safety,
    ) {
        let config = module.target_config();
        let mut builder = FunctionBuilder::new(target, builder_context);
        let start = builder.create_block();
        builder.append_block_params_for_function_params(start);
        let blocks: Vec<Block> = function.code.iter().map(|_| builder.create_block()).collect();
        let fail = builder.create_block();
        builder.append_block_param(fail, types::I32);
        let callees: Vec<FuncRef> = ids.iter().map(|id| module.declare_func_in_func(*id, builder.func)).collect();
        builder.switch_to_block(start);
        let pointer = builder.block_params(start)[0];
        let argument = builder.block_params(start)[1];
        let depth = builder.block_params(start)[2];
        let slots: Vec<Variable> = (0..function.slots).map(|_| builder.declare_var(types::I32)).collect();
        let zero = builder.ins().iconst(types::I32, 0);
        for slot in &slots {
            builder.def_var(*slot, zero);
        }
        builder.def_var(slots[1], argument);
        let counter = builder.declare_var(types::I64);
        let mut lowering = Lowering { builder, fail, pointer, safety, counter };
        lowering.reload();
        lowering.builder.ins().jump(blocks[0], &[]);
        for (index, op) in function.code.iter().enumerate() {
            lowering.builder.switch_to_block(blocks[index]);
            let next = blocks.get(index + 1).copied();
            match *op {
                Op::LessImm { dst, a, imm } => {
                    let value = lowering.builder.use_var(slots[a as usize]);
                    let flag = lowering.builder.ins().icmp_imm(IntCC::SignedLessThan, value, i64::from(imm));
                    let wide = lowering.builder.ins().uextend(types::I32, flag);
                    lowering.builder.def_var(slots[dst as usize], wide);
                }
                Op::Less { dst, a, b } => {
                    let left = lowering.builder.use_var(slots[a as usize]);
                    let right = lowering.builder.use_var(slots[b as usize]);
                    let flag = lowering.builder.ins().icmp(IntCC::SignedLessThan, left, right);
                    let wide = lowering.builder.ins().uextend(types::I32, flag);
                    lowering.builder.def_var(slots[dst as usize], wide);
                }
                Op::JumpIfFalse { cond, target } => {
                    let value = lowering.builder.use_var(slots[cond as usize]);
                    lowering.builder.ins().brif(value, next.expect("next"), &[], blocks[target as usize], &[]);
                    continue;
                }
                Op::Jump { target } => {
                    lowering.step(1);
                    lowering.builder.ins().jump(blocks[target as usize], &[]);
                    continue;
                }
                Op::Move { dst, src } => {
                    let value = lowering.builder.use_var(slots[src as usize]);
                    lowering.builder.def_var(slots[dst as usize], value);
                }
                Op::Set { dst, imm } => {
                    let value = lowering.builder.ins().iconst(types::I32, i64::from(imm));
                    lowering.builder.def_var(slots[dst as usize], value);
                }
                Op::SubImm { dst, a, imm } => {
                    let left = lowering.builder.use_var(slots[a as usize]);
                    let right = lowering.builder.ins().iconst(types::I32, i64::from(imm));
                    let value = lowering.arithmetic(left, right, false);
                    lowering.builder.def_var(slots[dst as usize], value);
                }
                Op::AddImm { dst, a, imm } => {
                    let left = lowering.builder.use_var(slots[a as usize]);
                    let right = lowering.builder.ins().iconst(types::I32, i64::from(imm));
                    let value = lowering.arithmetic(left, right, true);
                    lowering.builder.def_var(slots[dst as usize], value);
                }
                Op::Add { dst, a, b } => {
                    let left = lowering.builder.use_var(slots[a as usize]);
                    let right = lowering.builder.use_var(slots[b as usize]);
                    let value = lowering.arithmetic(left, right, true);
                    lowering.builder.def_var(slots[dst as usize], value);
                }
                Op::Call { function: callee, argument, dst } => {
                    lowering.step(1);
                    if safety != Safety::Raw {
                        let deep = lowering.builder.ins().icmp_imm(
                            IntCC::SignedGreaterThanOrEqual,
                            depth,
                            (Words::DEPTH - 1) as i64,
                        );
                        lowering.guard(deep, 3);
                    }
                    let value = lowering.builder.use_var(slots[argument as usize]);
                    let deeper = lowering.builder.ins().iadd_imm(depth, 1);
                    lowering.flush();
                    let call = lowering.builder.ins().call(callees[callee as usize], &[pointer, value, deeper]);
                    let (result, fault) =
                        (lowering.builder.inst_results(call)[0], lowering.builder.inst_results(call)[1]);
                    lowering.reload();
                    if safety != Safety::Raw {
                        let go = lowering.builder.create_block();
                        lowering.builder.ins().brif(fault, fail, &[BlockArg::Value(fault)], go, &[]);
                        lowering.builder.switch_to_block(go);
                    }
                    lowering.builder.def_var(slots[dst as usize], result);
                }
                Op::Return => {
                    lowering.flush();
                    let value = lowering.builder.use_var(slots[0]);
                    let ok = lowering.builder.ins().iconst(types::I32, 0);
                    lowering.builder.ins().return_(&[value, ok]);
                    continue;
                }
                Op::JumpUnlessLessImm { .. } | Op::JumpUnlessLess { .. } => unreachable!(),
            }
            lowering.builder.ins().jump(next.expect("next"), &[]);
        }
        lowering.builder.switch_to_block(fail);
        let fault = lowering.builder.block_params(fail)[0];
        let nothing = lowering.builder.ins().iconst(types::I32, 0);
        lowering.builder.ins().return_(&[nothing, fault]);
        lowering.builder.seal_all_blocks();
        lowering.builder.finalize(config);
    }
}

struct Lowering<'b> {
    builder: FunctionBuilder<'b>,
    fail: Block,
    pointer: ir::Value,
    safety: Safety,
    counter: Variable,
}

impl Lowering<'_> {
    fn reload(&mut self) {
        if self.safety == Safety::Register {
            let steps = self.builder.ins().load(types::I64, MemFlagsData::trusted(), self.pointer, 0);
            self.builder.def_var(self.counter, steps);
        } else {
            let zero = self.builder.ins().iconst(types::I64, 0);
            self.builder.def_var(self.counter, zero);
        }
    }

    fn flush(&mut self) {
        if self.safety == Safety::Register {
            let steps = self.builder.use_var(self.counter);
            self.builder.ins().store(MemFlagsData::trusted(), steps, self.pointer, 0);
        }
    }

    fn guard(&mut self, condition: ir::Value, code: i64) {
        let go = self.builder.create_block();
        let fault = self.builder.ins().iconst(types::I32, code);
        self.builder.ins().brif(condition, self.fail, &[BlockArg::Value(fault)], go, &[]);
        self.builder.switch_to_block(go);
    }

    fn step(&mut self, count: i64) {
        if self.safety == Safety::Raw {
            return;
        }
        let more = if self.safety == Safety::Register {
            let steps = self.builder.use_var(self.counter);
            let more = self.builder.ins().iadd_imm(steps, count);
            self.builder.def_var(self.counter, more);
            more
        } else {
            let steps = self.builder.ins().load(types::I64, MemFlagsData::trusted(), self.pointer, 0);
            let more = self.builder.ins().iadd_imm(steps, count);
            self.builder.ins().store(MemFlagsData::trusted(), more, self.pointer, 0);
            more
        };
        let over = self.builder.ins().icmp_imm(IntCC::UnsignedGreaterThan, more, Words::STEPS as i64);
        self.guard(over, 2);
    }

    fn arithmetic(&mut self, left: ir::Value, right: ir::Value, add: bool) -> ir::Value {
        if self.safety == Safety::Raw {
            return if add { self.builder.ins().iadd(left, right) } else { self.builder.ins().isub(left, right) };
        }
        let (value, overflow) = if add {
            self.builder.ins().sadd_overflow(left, right)
        } else {
            self.builder.ins().ssub_overflow(left, right)
        };
        self.guard(overflow, 1);
        value
    }
}

impl Bench {
    fn compile_time(functions: &[Function], safety: Safety, level: &str) -> (Duration, usize) {
        let mut samples: Vec<Duration> = (0..25)
            .map(|_| {
                let started = Instant::now();
                let compiled = Jit::compile(functions, safety, level);
                let elapsed = started.elapsed();
                black_box(compiled.bytes);
                elapsed
            })
            .collect();
        samples.sort();
        (samples[samples.len() / 2], Jit::compile(functions, safety, level).bytes)
    }

    fn jit(name: &str, functions: &[Function], argument: i32, expected: i32) {
        for safety in [Safety::Memory, Safety::Register, Safety::Raw] {
            for level in ["none", "speed"] {
                let (compile, bytes) = Bench::compile_time(functions, safety, level);
                let compiled = Jit::compile(functions, safety, level);
                let label = format!("{name} JIT {}, {level}", safety.label());
                let run = Bench::median(|| compiled.run(argument).expect("jit"), expected);
                println!(
                    "{label:<62} {:>9.3} ms   compile {:>7.1} us   {bytes} bytes",
                    run.as_secs_f64() * 1000.0,
                    compile.as_secs_f64() * 1e6
                );
            }
        }
    }
}

struct Faults;

impl Faults {
    fn show(label: &str, result: Result<i32, Fault>) {
        println!("{label:<62} {result:?}");
    }

    fn check() {
        let overflow = vec![Function {
            slots: 3,
            code: vec![Op::Set { dst: 2, imm: i32::MAX }, Op::AddImm { dst: 0, a: 2, imm: 1 }, Op::Return],
        }];
        let forever = vec![Function { slots: 2, code: vec![Op::Jump { target: 0 }] }];
        let deep = vec![Function {
            slots: 3,
            code: vec![Op::Call { function: 0, argument: 1, dst: 2 }, Op::Move { dst: 0, src: 2 }, Op::Return],
        }];
        for (name, program) in [("overflow", &overflow), ("endless loop", &forever), ("endless recursion", &deep)] {
            Faults::show(&format!("{name} interpreter B"), Words::run(program, 1));
            Faults::show(&format!("{name} JIT memory counter"), Jit::compile(program, Safety::Memory, "speed").run(1));
            Faults::show(&format!("{name} JIT register counter"), Jit::compile(program, Safety::Register, "speed").run(1));
        }
    }
}

fn main() {
    let fib = Programs::fib();
    let sum = Programs::sum();
    let n = 1_000_000;
    Faults::check();
    Bench::row("fib(27) native LLVM release", Bench::median(|| Native::fib(black_box(27)), 196_418));
    Bench::row(
        "fib(27) native LLVM checked",
        Bench::median(|| Checked::fib(black_box(27), 0, &mut 0).expect("fib"), 196_418),
    );
    Bench::row("fib(27) B typed words", Bench::median(|| Words::run(&fib, 27).expect("fib"), 196_418));
    let fused_fib = Fused::program(&fib);
    let fused_sum = Fused::program(&sum);
    Bench::row("fib(27) E fused, unchecked slots", Bench::median(|| Fast::run(&fused_fib, 27).expect("fib"), 196_418));
    Bench::jit("fib(27)", &fib, 27, 196_418);
    Bench::row("sum loop 1,000,000 native LLVM release", Bench::median(|| Native::sum(n), 3 * n));
    Bench::row("sum loop 1,000,000 native LLVM checked", Bench::median(|| Checked::sum(n).expect("sum"), 3 * n));
    Bench::row("sum loop 1,000,000 B typed words", Bench::median(|| Words::run(&sum, n).expect("sum"), 3 * n));
    Bench::row("sum loop 1,000,000 E fused, unchecked slots", Bench::median(|| Fast::run(&fused_sum, n).expect("sum"), 3 * n));
    Bench::jit("sum loop 1,000,000", &sum, n, 3 * n);
}
