use std::collections::HashMap;
use std::ffi::{CString, c_char, c_int, c_void};

use rustc_abi::{BackendRepr, FieldsShape, Size, TagEncoding, VariantIdx, Variants};
use rustc_middle::mir::interpret::{AllocId, GlobalAlloc, Scalar};
use rustc_middle::mir::{self, BasicBlock, Body, ConstValue, Local};
use rustc_middle::ty::layout::{LayoutCx, TyAndLayout};
use rustc_middle::ty::{self, Instance, InstanceKind, ShimKind, Ty, TyCtxt};
use rustc_target::callconv::PassMode;

unsafe extern "C" {
    fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

#[repr(C)]
struct Memory([u64; 16]);

#[repr(C)]
struct Two(u64, u64);

thread_local! {
    static CURRENT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

macro_rules! trampolines {
    ($($name:ident = $slot:expr),* $(,)?) => {
        $(
            extern "C-unwind" fn $name(a: u64, b: u64, c: u64, d: u64, e: u64, f: u64, g: u64, h: u64) -> Two {
                Trampolines::enter($slot, [a, b, c, d, e, f, g, h])
            }
        )*
        impl Trampolines {
            const TABLE: [extern "C-unwind" fn(u64, u64, u64, u64, u64, u64, u64, u64) -> Two; 32] = [$($name),*];
        }
    };
}

trampolines!(
    t0 = 0, t1 = 1, t2 = 2, t3 = 3, t4 = 4, t5 = 5, t6 = 6, t7 = 7, t8 = 8, t9 = 9, t10 = 10, t11 = 11, t12 = 12,
    t13 = 13, t14 = 14, t15 = 15, t16 = 16, t17 = 17, t18 = 18, t19 = 19, t20 = 20, t21 = 21, t22 = 22, t23 = 23,
    t24 = 24, t25 = 25, t26 = 26, t27 = 27, t28 = 28, t29 = 29, t30 = 30, t31 = 31,
);

struct Trampolines;

impl Trampolines {
    fn address(slot: usize) -> u64 {
        Self::TABLE[slot] as usize as u64
    }

    fn slot(address: u64) -> Option<usize> {
        (0..Self::TABLE.len()).find(|slot| Self::address(*slot) == address)
    }

    fn enter(slot: usize, words: [u64; 8]) -> Two {
        let machine = CURRENT.with(|current| current.get());
        assert!(machine != 0, "trampoline entered without a running machine");
        let machine = unsafe { &mut *(machine as *mut Machine<'static>) };
        match machine.reenter(slot, words) {
            Ok(two) => two,
            Err(error) => panic!("interpreted callback failed: {error}"),
        }
    }
}

pub struct Natives {
    handles: Vec<*mut c_void>,
}

impl Natives {
    pub fn open(paths: &str) -> Natives {
        let handles = paths
            .split(':')
            .map(|path| {
                let name = CString::new(path).expect("path");
                let handle = unsafe { dlopen(name.as_ptr(), 2) };
                assert!(!handle.is_null(), "dlopen {path} failed");
                handle
            })
            .collect();
        Natives { handles }
    }

    fn find(&self, symbol: &str) -> Option<usize> {
        let name = CString::new(symbol).ok()?;
        self.handles.iter().find_map(|handle| {
            let address = unsafe { dlsym(*handle, name.as_ptr()) };
            (!address.is_null()).then_some(address as usize)
        })
    }
}

struct Frame<'tcx> {
    instance: Instance<'tcx>,
    body: &'tcx Body<'tcx>,
    block: BasicBlock,
    statement: usize,
    storage: Vec<u128>,
    locals: Vec<u64>,
    destination: u64,
    destination_size: u64,
    next: Option<BasicBlock>,
    location: u64,
}

#[derive(Clone, Copy)]
struct Place<'tcx> {
    address: u64,
    layout: TyAndLayout<'tcx>,
    meta: Option<u64>,
    variant: Option<VariantIdx>,
}

pub struct Counters {
    pub steps: u64,
    pub interpreted_calls: u64,
    pub native_calls: u64,
    pub intrinsic_calls: u64,
    pub frames_max: usize,
}

pub struct Machine<'tcx> {
    tcx: TyCtxt<'tcx>,
    cx: LayoutCx<'tcx>,
    natives: &'tcx Natives,
    frames: Vec<Frame<'tcx>>,
    statics: HashMap<AllocId, u64>,
    leaked: Vec<Vec<u128>>,
    callbacks: Vec<Instance<'tcx>>,
    pending_location: u64,
    vtables: HashMap<(Ty<'tcx>, Option<ty::PolyExistentialTraitRef<'tcx>>), u64>,
    pub counters: Counters,
    pub log: Vec<String>,
}

type Outcome<T> = Result<T, String>;

impl<'tcx> Machine<'tcx> {
    pub fn new(tcx: TyCtxt<'tcx>, natives: &'tcx Natives) -> Machine<'tcx> {
        Machine {
            tcx,
            cx: LayoutCx::new(tcx, ty::TypingEnv::fully_monomorphized()),
            natives,
            frames: Vec::new(),
            statics: HashMap::new(),
            leaked: Vec::new(),
            callbacks: Vec::new(),
            pending_location: 0,
            vtables: HashMap::new(),
            counters: Counters { steps: 0, interpreted_calls: 0, native_calls: 0, intrinsic_calls: 0, frames_max: 0 },
            log: Vec::new(),
        }
    }

    fn env() -> ty::TypingEnv<'tcx> {
        ty::TypingEnv::fully_monomorphized()
    }

    fn layout(&self, ty: Ty<'tcx>) -> Outcome<TyAndLayout<'tcx>> {
        self.tcx
            .layout_of(Self::env().as_query_input(ty))
            .map_err(|error| format!("layout of {ty}: {error:?}"))
    }

    fn mono<T>(&self, instance: Instance<'tcx>, value: T) -> T
    where
        T: ty::TypeFoldable<TyCtxt<'tcx>>,
    {
        instance.instantiate_mir_and_normalize_erasing_regions(self.tcx, Self::env(), ty::EarlyBinder::bind(self.tcx, value))
    }

    fn buffer(size: u64) -> Vec<u128> {
        vec![0u128; (size as usize).div_ceil(16).max(1)]
    }

    fn read(address: u64, size: u64) -> Vec<u8> {
        if size == 0 {
            return Vec::new();
        }
        unsafe { std::slice::from_raw_parts(address as *const u8, size as usize).to_vec() }
    }

    fn write(address: u64, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        unsafe { std::ptr::copy(bytes.as_ptr(), address as *mut u8, bytes.len()) }
    }

    fn word(bytes: &[u8]) -> u64 {
        let mut word = [0u8; 8];
        let length = bytes.len().min(8);
        word[..length].copy_from_slice(&bytes[..length]);
        u64::from_le_bytes(word)
    }

    fn bits(bytes: &[u8]) -> u128 {
        let mut word = [0u8; 16];
        let length = bytes.len().min(16);
        word[..length].copy_from_slice(&bytes[..length]);
        u128::from_le_bytes(word)
    }

    fn bytes(value: u128, size: u64) -> Vec<u8> {
        value.to_le_bytes()[..size as usize].to_vec()
    }

    fn signed(value: u128, size: u64) -> i128 {
        let shift = 128 - size * 8;
        ((value << shift) as i128) >> shift
    }

    fn truncate(value: u128, size: u64) -> u128 {
        if size >= 16 { value } else { value & ((1u128 << (size * 8)) - 1) }
    }

    pub fn call(&mut self, instance: Instance<'tcx>, arguments: Vec<Vec<u8>>, result_size: u64) -> Outcome<Vec<u8>> {
        let previous = CURRENT.with(|current| current.replace(self as *mut Machine<'tcx> as usize));
        let mut result = Self::buffer(result_size);
        let destination = result.as_mut_ptr() as u64;
        let outcome = self
            .enter(instance, arguments, destination, result_size, None)
            .and_then(|()| {
                let floor = self.frames.len() - 1;
                self.execute(floor)
            });
        CURRENT.with(|current| current.set(previous));
        outcome?;
        Ok(Self::read(destination, result_size))
    }

    fn reenter(&mut self, slot: usize, words: [u64; 8]) -> Outcome<Two> {
        let instance = *self.callbacks.get(slot).ok_or("unbound trampoline")?;
        let abi = self
            .tcx
            .fn_abi_of_instance(Self::env().as_query_input((instance, ty::List::empty())))
            .map_err(|error| format!("abi {error:?}"))?;
        let mut next = 0;
        let mut arguments = Vec::new();
        for argument in abi.args.iter() {
            let size = argument.layout.size.bytes();
            let bytes = match &argument.mode {
                PassMode::Ignore => Vec::new(),
                PassMode::Direct(_) => {
                    next += 1;
                    words[next - 1].to_le_bytes()[..size as usize].to_vec()
                }
                PassMode::Pair(..) => {
                    let second = match argument.layout.backend_repr {
                        BackendRepr::ScalarPair { b_offset, .. } => b_offset.bytes(),
                        _ => 8,
                    };
                    next += 2;
                    let mut bytes = words[next - 2].to_le_bytes()[..second as usize].to_vec();
                    bytes.extend_from_slice(&words[next - 1].to_le_bytes()[..(size - second) as usize]);
                    bytes
                }
                PassMode::Indirect { .. } => {
                    next += 1;
                    Self::read(words[next - 1], size)
                }
                other => return Err(format!("callback pass mode {other:?}")),
            };
            arguments.push(bytes);
        }
        let size = abi.ret.layout.size.bytes();
        self.counters.native_calls += 0;
        self.log.push(format!("callback into interpreted {instance}"));
        let mut result = Self::buffer(size);
        let destination = result.as_mut_ptr() as u64;
        let depth = self.frames.len();
        self.enter(instance, arguments, destination, size, None)?;
        self.execute(depth)?;
        let bytes = Self::read(destination, size);
        Ok(match &abi.ret.mode {
            PassMode::Ignore => Two(0, 0),
            PassMode::Direct(_) => Two(Self::word(&bytes), 0),
            PassMode::Pair(..) => {
                let second = match abi.ret.layout.backend_repr {
                    BackendRepr::ScalarPair { b_offset, .. } => b_offset.bytes() as usize,
                    _ => 8,
                };
                Two(Self::word(&bytes[..second]), Self::word(&bytes[second..]))
            }
            other => return Err(format!("callback return mode {other:?}")),
        })
    }

    fn function_address(&mut self, instance: Instance<'tcx>) -> Outcome<u64> {
        if matches!(instance.def, InstanceKind::Item(_)) && !instance.def_id().is_local() {
            let symbol = self.tcx.symbol_name(instance).name.to_owned();
            if let Some(address) = self.natives.find(&symbol) {
                return Ok(address as u64);
            }
        }
        if let Some(slot) = self.callbacks.iter().position(|known| *known == instance) {
            return Ok(Trampolines::address(slot));
        }
        if self.callbacks.len() >= Trampolines::TABLE.len() {
            return Err(String::from("out of trampolines"));
        }
        self.callbacks.push(instance);
        Ok(Trampolines::address(self.callbacks.len() - 1))
    }

    fn vtable(&mut self, ty: Ty<'tcx>, principal: Option<ty::PolyExistentialTraitRef<'tcx>>) -> Outcome<u64> {
        if let Some(address) = self.vtables.get(&(ty, principal)) {
            return Ok(*address);
        }
        let entries = match principal {
            Some(principal) => self.tcx.vtable_entries(self.tcx.instantiate_bound_regions_with_erased(principal).with_self_ty(self.tcx, ty)),
            None => TyCtxt::COMMON_VTABLE_ENTRIES,
        };
        let layout = self.layout(ty)?;
        let mut words = Vec::with_capacity(entries.len());
        for entry in entries.iter().copied() {
            let word = match entry {
                ty::VtblEntry::MetadataDropInPlace => {
                    let glue = Instance::resolve_drop_glue(self.tcx, ty);
                    if matches!(glue.def, InstanceKind::Shim(ShimKind::DropGlue(_, None))) { 0 } else { self.function_address(glue)? }
                }
                ty::VtblEntry::MetadataSize => layout.size.bytes(),
                ty::VtblEntry::MetadataAlign => layout.align.bytes(),
                ty::VtblEntry::Vacant | ty::VtblEntry::TraitVPtr(_) => 0,
                ty::VtblEntry::Method(method) => self.function_address(method)?,
            };
            words.push(word);
        }
        let mut storage = Self::buffer(words.len() as u64 * 8);
        let address = storage.as_mut_ptr() as u64;
        for (index, word) in words.iter().enumerate() {
            Self::write(address + index as u64 * 8, &word.to_le_bytes());
        }
        self.leaked.push(storage);
        self.vtables.insert((ty, principal), address);
        Ok(address)
    }

    fn indirect(&mut self, address: u64, instance: Option<Instance<'tcx>>, arguments: Vec<(Vec<u8>, TyAndLayout<'tcx>)>, destination: Place<'tcx>, next: BasicBlock) -> Outcome<()> {
        let frame_index = self.frames.len() - 1;
        self.frames[frame_index].block = next;
        self.frames[frame_index].statement = 0;
        if address == 0 {
            return Ok(());
        }
        if let Some(slot) = Trampolines::slot(address) {
            let callee = self.callbacks[slot];
            let bytes = arguments.into_iter().map(|(bytes, _)| bytes).collect();
            return self.enter(callee, bytes, destination.address, destination.layout.size.bytes(), Some(next));
        }
        let instance = instance.ok_or("native call through a function pointer without signature")?;
        self.log.push(format!("native virtual {instance}"));
        self.native(instance, address as usize, arguments, &destination)
    }

    fn enter(&mut self, instance: Instance<'tcx>, arguments: Vec<Vec<u8>>, destination: u64, destination_size: u64, next: Option<BasicBlock>) -> Outcome<()> {
        if self.frames.len() > 2_000 {
            return Err(String::from("call depth limit"));
        }
        let body = self.tcx.instance_mir(instance.def);
        if let Ok(filter) = std::env::var("DUMP")
            && self.tcx.def_path_str(instance.def_id()).contains(&filter)
        {
            let mut text = format!("MIR of {instance}\n");
            for (local, declaration) in body.local_decls.iter_enumerated() {
                text.push_str(&format!("  let {local:?}: {}\n", self.mono(instance, declaration.ty)));
            }
            for (block, data) in body.basic_blocks.iter_enumerated() {
                text.push_str(&format!("  {block:?}:\n"));
                for statement in &data.statements {
                    text.push_str(&format!("    {statement:?}\n"));
                }
                text.push_str(&format!("    {:?}\n", data.terminator().kind));
            }
            self.log.push(text);
        }
        let mut offsets = Vec::with_capacity(body.local_decls.len());
        let mut total = 0u64;
        for declaration in body.local_decls.iter() {
            let layout = self.layout(self.mono(instance, declaration.ty))?;
            let align = layout.align.bytes().max(1);
            total = total.div_ceil(align) * align;
            offsets.push(total);
            total += layout.size.bytes();
        }
        let mut storage = Self::buffer(total);
        let base = storage.as_mut_ptr() as u64;
        let locals: Vec<u64> = offsets.iter().map(|offset| base + offset).collect();
        for (index, argument) in arguments.iter().enumerate() {
            Self::write(locals[index + 1], argument);
        }
        self.counters.interpreted_calls += 1;
        self.frames.push(Frame { instance, body, block: mir::START_BLOCK, statement: 0, storage, locals, destination, destination_size, next, location: self.pending_location });
        self.pending_location = 0;
        self.counters.frames_max = self.counters.frames_max.max(self.frames.len());
        Ok(())
    }

    fn place(&mut self, place: mir::Place<'tcx>) -> Outcome<Place<'tcx>> {
        let frame = self.frames.last().expect("frame");
        let instance = frame.instance;
        let ty = self.mono(instance, frame.body.local_decls[place.local].ty);
        let mut current = Place { address: frame.locals[place.local.as_usize()], layout: self.layout(ty)?, meta: None, variant: None };
        let locals = frame.locals.clone();
        for element in place.projection.iter() {
            current = match element {
                mir::ProjectionElem::Deref => {
                    let pointee = current
                        .layout
                        .ty
                        .builtin_deref(true)
                        .ok_or_else(|| format!("deref of {}", current.layout.ty))?;
                    let pointer = Self::word(&Self::read(current.address, 8));
                    let layout = self.layout(pointee)?;
                    let meta = (current.layout.size.bytes() == 16).then(|| Self::word(&Self::read(current.address + 8, 8)));
                    Place { address: pointer, layout, meta, variant: None }
                }
                mir::ProjectionElem::Field(field, _) => {
                    let layout = match current.variant {
                        Some(variant) => current.layout.for_variant(&self.cx, variant),
                        None => current.layout,
                    };
                    let offset = layout.fields.offset(field.as_usize()).bytes();
                    Place { address: current.address + offset, layout: layout.field(&self.cx, field.as_usize()), meta: None, variant: None }
                }
                mir::ProjectionElem::Downcast(_, variant) => Place { variant: Some(variant), ..current },
                mir::ProjectionElem::Index(local) => {
                    let index = Self::word(&Self::read(locals[local.as_usize()], 8));
                    let element = current.layout.field(&self.cx, 0);
                    Place { address: current.address + index * element.size.bytes(), layout: element, meta: None, variant: None }
                }
                mir::ProjectionElem::ConstantIndex { offset, from_end, .. } => {
                    let element = current.layout.field(&self.cx, 0);
                    let length = match current.meta {
                        Some(length) => length,
                        None => match current.layout.fields {
                            FieldsShape::Array { count, .. } => count,
                            _ => return Err(String::from("constant index without length")),
                        },
                    };
                    let index = if from_end { length - offset } else { offset };
                    Place { address: current.address + index * element.size.bytes(), layout: element, meta: None, variant: None }
                }
                mir::ProjectionElem::Subslice { from, to, from_end } => {
                    let element = current.layout.field(&self.cx, 0);
                    let address = current.address + from * element.size.bytes();
                    if from_end {
                        let length = current.meta.ok_or("subslice without length")?;
                        Place { address, layout: current.layout, meta: Some(length - from - to), variant: None }
                    } else {
                        let array = Ty::new_array(self.tcx, element.ty, to - from);
                        Place { address, layout: self.layout(array)?, meta: None, variant: None }
                    }
                }
                other => return Err(format!("projection {other:?}")),
            };
        }
        Ok(current)
    }

    fn materialize(&mut self, id: AllocId) -> Outcome<u64> {
        if let Some(address) = self.statics.get(&id) {
            return Ok(*address);
        }
        let memory = match self.tcx.global_alloc(id) {
            GlobalAlloc::Memory(memory) => memory,
            GlobalAlloc::Static(def_id) => self
                .tcx
                .eval_static_initializer(def_id)
                .map_err(|error| format!("static {error:?}"))?,
            GlobalAlloc::Function { instance } => {
                let address = self.function_address(instance)?;
                self.statics.insert(id, address);
                return Ok(address);
            }
            GlobalAlloc::VTable(ty, predicates) => {
                let address = self.vtable(ty, predicates.principal())?;
                self.statics.insert(id, address);
                return Ok(address);
            }
            other => return Err(format!("global allocation {other:?}")),
        };
        let inner = memory.inner();
        let size = inner.size().bytes();
        let mut storage = Self::buffer(size);
        let address = storage.as_mut_ptr() as u64;
        Self::write(address, inner.inspect_with_uninit_and_ptr_outside_interpreter(0..size as usize));
        self.statics.insert(id, address);
        let pointers: Vec<(Size, AllocId)> = inner.provenance().ptrs().iter().map(|(offset, provenance)| (*offset, provenance.alloc_id())).collect();
        self.leaked.push(storage);
        for (offset, target) in pointers {
            let base = self.materialize(target)?;
            let relative = Self::word(&Self::read(address + offset.bytes(), 8));
            Self::write(address + offset.bytes(), &(base + relative).to_le_bytes());
        }
        Ok(address)
    }

    fn constant(&mut self, constant: &mir::ConstOperand<'tcx>) -> Outcome<Vec<u8>> {
        let instance = self.frames.last().expect("frame").instance;
        let value = self.mono(instance, constant.const_);
        let layout = self.layout(value.ty())?;
        let evaluated = value.eval(self.tcx, Self::env(), constant.span).map_err(|error| format!("constant {error:?}"))?;
        match evaluated {
            ConstValue::ZeroSized => Ok(Vec::new()),
            ConstValue::Scalar(Scalar::Int(int)) => Ok(Self::bytes(int.to_bits_unchecked(), int.size().bytes())),
            ConstValue::Scalar(Scalar::Ptr(pointer, _)) => {
                let (provenance, offset) = pointer.prov_and_relative_offset();
                let base = self.materialize(provenance.alloc_id())?;
                Ok((base + offset.bytes()).to_le_bytes().to_vec())
            }
            ConstValue::Slice { alloc_id, meta } => {
                let base = self.materialize(alloc_id)?;
                let mut bytes = base.to_le_bytes().to_vec();
                bytes.extend_from_slice(&meta.to_le_bytes());
                Ok(bytes)
            }
            ConstValue::Indirect { alloc_id, offset } => {
                let base = self.materialize(alloc_id)?;
                Ok(Self::read(base + offset.bytes(), layout.size.bytes()))
            }
        }
    }

    fn operand(&mut self, operand: &mir::Operand<'tcx>) -> Outcome<Vec<u8>> {
        match operand {
            mir::Operand::Copy(place) | mir::Operand::Move(place) => {
                let place = self.place(*place)?;
                Ok(Self::read(place.address, place.layout.size.bytes()))
            }
            mir::Operand::Constant(constant) => self.constant(constant),
            mir::Operand::RuntimeChecks(_) => Ok(vec![0]),
        }
    }

    fn operand_ty(&self, operand: &mir::Operand<'tcx>) -> Ty<'tcx> {
        let frame = self.frames.last().expect("frame");
        self.mono(frame.instance, operand.ty(frame.body, self.tcx))
    }

    fn discriminant(&self, place: &Place<'tcx>) -> Outcome<u128> {
        let variant = match &place.layout.variants {
            Variants::Single { index } => *index,
            Variants::Empty => return Err(String::from("discriminant of an empty enum")),
            Variants::Multiple { tag, tag_encoding, tag_field, .. } => {
                let offset = place.layout.fields.offset(tag_field.as_usize()).bytes();
                let size = tag.size(&self.tcx).bytes();
                let raw = Self::bits(&Self::read(place.address + offset, size));
                match tag_encoding {
                    TagEncoding::Direct => return Ok(raw),
                    TagEncoding::Niche { untagged_variant, niche_variants, niche_start } => {
                        let relative = Self::truncate(raw.wrapping_sub(*niche_start), size);
                        let span = (niche_variants.last.as_u32() - niche_variants.start.as_u32()) as u128;
                        if relative <= span {
                            VariantIdx::from_u32(niche_variants.start.as_u32() + relative as u32)
                        } else {
                            *untagged_variant
                        }
                    }
                }
            }
        };
        match place.layout.ty.kind() {
            ty::Adt(adt, _) if adt.is_enum() => Ok(adt.discriminant_for_variant(self.tcx, variant).val),
            _ => Ok(variant.as_u32() as u128),
        }
    }

    fn set_discriminant(&self, place: &Place<'tcx>, variant: VariantIdx) -> Outcome<()> {
        if let Variants::Multiple { tag, tag_encoding, tag_field, .. } = &place.layout.variants {
            let offset = place.layout.fields.offset(tag_field.as_usize()).bytes();
            let size = tag.size(&self.tcx).bytes();
            match tag_encoding {
                TagEncoding::Direct => {
                    let ty::Adt(adt, _) = place.layout.ty.kind() else {
                        return Err(String::from("direct tag on a non-enum"));
                    };
                    let value = adt.discriminant_for_variant(self.tcx, variant).val;
                    Self::write(place.address + offset, &Self::bytes(Self::truncate(value, size), size));
                }
                TagEncoding::Niche { untagged_variant, niche_variants, niche_start } => {
                    if variant != *untagged_variant {
                        let relative = (variant.as_u32() - niche_variants.start.as_u32()) as u128;
                        let value = Self::truncate(relative.wrapping_add(*niche_start), size);
                        Self::write(place.address + offset, &Self::bytes(value, size));
                    }
                }
            }
        }
        Ok(())
    }

    fn integer(ty: Ty<'tcx>, size: u64) -> (bool, u64) {
        match ty.kind() {
            ty::Int(_) => (true, size),
            _ => (false, size),
        }
    }

    fn binary(&mut self, operator: mir::BinOp, left: &mir::Operand<'tcx>, right: &mir::Operand<'tcx>, target: &Place<'tcx>) -> Outcome<()> {
        let ty = self.operand_ty(left);
        let a = self.operand(left)?;
        let b = self.operand(right)?;
        let size = a.len() as u64;
        if operator == mir::BinOp::Offset {
            let pointee = ty.builtin_deref(true).ok_or("offset on a non-pointer")?;
            let element = self.layout(pointee)?.size.bytes();
            let count = Self::signed(Self::bits(&b), b.len() as u64);
            let address = (Self::word(&a) as i128 + count * element as i128) as u64;
            Self::write(target.address, &address.to_le_bytes());
            return Ok(());
        }
        if matches!(ty.kind(), ty::Float(_)) {
            return Err(String::from("floating point arithmetic is not part of the prototype"));
        }
        let (signed, _) = Self::integer(ty, size);
        let (x, y) = (Self::bits(&a), Self::bits(&b));
        let (sx, sy) = (Self::signed(x, size), Self::signed(y, size));
        let compare = |ordering: std::cmp::Ordering| -> Vec<u8> { vec![u8::from(ordering == std::cmp::Ordering::Equal)] };
        let _ = compare;
        let order = if signed { sx.cmp(&sy) } else { x.cmp(&y) };
        let width = size * 8;
        let result: Vec<u8> = match operator {
            mir::BinOp::Eq => vec![u8::from(x == y)],
            mir::BinOp::Ne => vec![u8::from(x != y)],
            mir::BinOp::Lt => vec![u8::from(order.is_lt())],
            mir::BinOp::Le => vec![u8::from(order.is_le())],
            mir::BinOp::Gt => vec![u8::from(order.is_gt())],
            mir::BinOp::Ge => vec![u8::from(order.is_ge())],
            mir::BinOp::Cmp => vec![order as i8 as u8],
            mir::BinOp::Add | mir::BinOp::AddUnchecked => Self::bytes(Self::truncate(x.wrapping_add(y), size), size),
            mir::BinOp::Sub | mir::BinOp::SubUnchecked => Self::bytes(Self::truncate(x.wrapping_sub(y), size), size),
            mir::BinOp::Mul | mir::BinOp::MulUnchecked => Self::bytes(Self::truncate(x.wrapping_mul(y), size), size),
            mir::BinOp::BitAnd => Self::bytes(x & y, size),
            mir::BinOp::BitOr => Self::bytes(x | y, size),
            mir::BinOp::BitXor => Self::bytes(x ^ y, size),
            mir::BinOp::Shl | mir::BinOp::ShlUnchecked => Self::bytes(Self::truncate(x << (y % width as u128), size), size),
            mir::BinOp::Shr | mir::BinOp::ShrUnchecked => {
                let amount = (y % width as u128) as u32;
                let value = if signed { (sx >> amount) as u128 } else { x >> amount };
                Self::bytes(Self::truncate(value, size), size)
            }
            mir::BinOp::Div | mir::BinOp::Rem => {
                if y == 0 {
                    return Err(String::from("division by zero"));
                }
                let value = match (operator, signed) {
                    (mir::BinOp::Div, true) => (sx / sy) as u128,
                    (mir::BinOp::Div, false) => x / y,
                    (_, true) => (sx % sy) as u128,
                    (_, false) => x % y,
                };
                Self::bytes(Self::truncate(value, size), size)
            }
            mir::BinOp::AddWithOverflow | mir::BinOp::SubWithOverflow | mir::BinOp::MulWithOverflow => {
                let (value, overflow) = match (operator, signed) {
                    (mir::BinOp::AddWithOverflow, true) => { let v = sx + sy; (v as u128, Self::signed(Self::truncate(v as u128, size), size) != v) }
                    (mir::BinOp::SubWithOverflow, true) => { let v = sx - sy; (v as u128, Self::signed(Self::truncate(v as u128, size), size) != v) }
                    (_, true) => { let v = sx * sy; (v as u128, Self::signed(Self::truncate(v as u128, size), size) != v) }
                    (mir::BinOp::AddWithOverflow, false) => { let v = x.wrapping_add(y); (v, Self::truncate(v, size) != v) }
                    (mir::BinOp::SubWithOverflow, false) => (x.wrapping_sub(y), y > x),
                    (_, false) => { let v = x.wrapping_mul(y); (v, Self::truncate(v, size) != v) }
                };
                let second = target.layout.fields.offset(1).bytes();
                Self::write(target.address, &Self::bytes(Self::truncate(value, size), size));
                Self::write(target.address + second, &[u8::from(overflow)]);
                return Ok(());
            }
            other => return Err(format!("binary operator {other:?}")),
        };
        Self::write(target.address, &result);
        Ok(())
    }

    fn rvalue(&mut self, rvalue: &mir::Rvalue<'tcx>, target: Place<'tcx>) -> Outcome<()> {
        let size = target.layout.size.bytes();
        match rvalue {
            mir::Rvalue::Use(operand, _) | mir::Rvalue::WrapUnsafeBinder(operand, _) => {
                let bytes = self.operand(operand)?;
                Self::write(target.address, &bytes);
            }
            mir::Rvalue::CopyForDeref(place) => {
                let place = self.place(*place)?;
                Self::write(target.address, &Self::read(place.address, place.layout.size.bytes()));
            }
            mir::Rvalue::Repeat(operand, _) => {
                let bytes = self.operand(operand)?;
                if !bytes.is_empty() {
                    for index in 0..size / bytes.len() as u64 {
                        Self::write(target.address + index * bytes.len() as u64, &bytes);
                    }
                }
            }
            mir::Rvalue::Ref(_, _, place) | mir::Rvalue::RawPtr(_, place) => {
                let place = self.place(*place)?;
                Self::write(target.address, &place.address.to_le_bytes());
                if let Some(meta) = place.meta {
                    Self::write(target.address + 8, &meta.to_le_bytes());
                }
            }
            mir::Rvalue::BinaryOp(operator, operands) => self.binary(*operator, &operands.0, &operands.1, &target)?,
            mir::Rvalue::UnaryOp(operator, operand) => {
                let bytes = self.operand(operand)?;
                let ty = self.operand_ty(operand);
                let result = match operator {
                    mir::UnOp::Not if ty.is_bool() => vec![u8::from(bytes[0] == 0)],
                    mir::UnOp::Not => Self::bytes(Self::truncate(!Self::bits(&bytes), bytes.len() as u64), bytes.len() as u64),
                    mir::UnOp::Neg => Self::bytes(Self::truncate(Self::bits(&bytes).wrapping_neg(), bytes.len() as u64), bytes.len() as u64),
                    mir::UnOp::PtrMetadata => {
                        if bytes.len() == 16 { bytes[8..16].to_vec() } else { Vec::new() }
                    }
                };
                Self::write(target.address, &result);
            }
            mir::Rvalue::Cast(kind, operand, _) => {
                let source_ty = self.operand_ty(operand);
                let bytes = self.operand(operand)?;
                let result = match kind {
                    mir::CastKind::IntToInt => {
                        let value = Self::bits(&bytes);
                        let extended = if matches!(source_ty.kind(), ty::Int(_)) { Self::signed(value, bytes.len() as u64) as u128 } else { value };
                        Self::bytes(Self::truncate(extended, size), size)
                    }
                    mir::CastKind::PtrToPtr | mir::CastKind::Transmute | mir::CastKind::BoxDerefTransmute | mir::CastKind::PointerExposeProvenance | mir::CastKind::PointerWithExposedProvenance => {
                        let mut result = bytes.clone();
                        result.resize(size as usize, 0);
                        result
                    }
                    mir::CastKind::PointerCoercion(rustc_middle::ty::adjustment::PointerCoercion::Unsize, _) => {
                        let pointee = source_ty.builtin_deref(true).ok_or("unsize of a non-pointer")?;
                        match pointee.kind() {
                            ty::Array(_, count) => {
                                let length = count.try_to_target_usize(self.tcx).ok_or("array length")?;
                                let mut result = bytes[..8].to_vec();
                                result.extend_from_slice(&length.to_le_bytes());
                                result
                            }
                            _ => {
                                let target_ty = target.layout.ty;
                                let target_pointee = target_ty.builtin_deref(true).ok_or("unsize target")?;
                                let ty::Dynamic(predicates, ..) = target_pointee.kind() else {
                                    return Err(format!("unsize coercion of {pointee} to {target_pointee}"));
                                };
                                let vtable = self.vtable(pointee, predicates.principal())?;
                                let mut result = bytes[..8].to_vec();
                                result.extend_from_slice(&vtable.to_le_bytes());
                                result
                            }
                        }
                    }
                    mir::CastKind::PointerCoercion(rustc_middle::ty::adjustment::PointerCoercion::ReifyFnPointer(_), _) => {
                        let ty::FnDef(def_id, bound) = *source_ty.kind() else {
                            return Err(format!("reify of {source_ty}"));
                        };
                        let generics = bound.no_bound_vars().ok_or("reify with bound variables")?;
                        let callee = Instance::try_resolve(self.tcx, Self::env(), def_id, generics)
                            .ok()
                            .flatten()
                            .ok_or("unresolved function pointer")?;
                        let address = self.function_address(callee)?;
                        self.log.push(format!("function pointer to {} {callee}", if Trampolines::slot(address).is_some() { "interpreted" } else { "native" }));
                        address.to_le_bytes().to_vec()
                    }
                    mir::CastKind::PointerCoercion(rustc_middle::ty::adjustment::PointerCoercion::ClosureFnPointer(_), _) => {
                        let ty::Closure(def_id, args) = *source_ty.kind() else {
                            return Err(format!("closure pointer of {source_ty}"));
                        };
                        let callee = Instance::resolve_closure(self.tcx, def_id, args, ty::ClosureKind::FnOnce);
                        self.function_address(callee)?.to_le_bytes().to_vec()
                    }
                    mir::CastKind::PointerCoercion(_, _) => {
                        return Err(format!("pointer coercion {kind:?} of {source_ty}"));
                    }
                    other => return Err(format!("cast {other:?}")),
                };
                Self::write(target.address, &result);
            }
            mir::Rvalue::Aggregate(kind, operands) => {
                let values: Vec<Vec<u8>> = operands.iter().map(|operand| self.operand(operand)).collect::<Outcome<_>>()?;
                match &**kind {
                    mir::AggregateKind::RawPtr(..) => {
                        Self::write(target.address, &values[0]);
                        if values.len() > 1 && !values[1].is_empty() {
                            Self::write(target.address + 8, &values[1]);
                        }
                    }
                    mir::AggregateKind::Adt(_, variant, _, _, active) => {
                        let layout = if matches!(target.layout.variants, Variants::Multiple { .. }) { target.layout.for_variant(&self.cx, *variant) } else { target.layout };
                        for (index, value) in values.iter().enumerate() {
                            let field = active.map_or(index, |field| field.as_usize());
                            let offset = if active.is_some() { 0 } else { layout.fields.offset(field).bytes() };
                            Self::write(target.address + offset, value);
                        }
                        self.set_discriminant(&target, *variant)?;
                    }
                    _ => {
                        for (index, value) in values.iter().enumerate() {
                            Self::write(target.address + target.layout.fields.offset(index).bytes(), value);
                        }
                    }
                }
            }
            mir::Rvalue::Discriminant(place) => {
                let place = self.place(*place)?;
                let value = self.discriminant(&place)?;
                Self::write(target.address, &Self::bytes(Self::truncate(value, size), size));
            }
            other => return Err(format!("rvalue {other:?}")),
        }
        Ok(())
    }

    fn statement(&mut self, statement: &mir::Statement<'tcx>) -> Outcome<()> {
        match &statement.kind {
            mir::StatementKind::Assign(assign) => {
                let target = self.place(assign.0)?;
                self.rvalue(&assign.1, target)
            }
            mir::StatementKind::SetDiscriminant { place, variant_index } => {
                let place = self.place(**place)?;
                self.set_discriminant(&place, *variant_index)
            }
            mir::StatementKind::Intrinsic(intrinsic) => match &**intrinsic {
                mir::NonDivergingIntrinsic::Assume(_) => Ok(()),
                mir::NonDivergingIntrinsic::CopyNonOverlapping(copy) => {
                    let ty = self.operand_ty(&copy.src);
                    let element = self.layout(ty.builtin_deref(true).ok_or("copy of a non-pointer")?)?.size.bytes();
                    let source = Self::word(&self.operand(&copy.src)?);
                    let destination = Self::word(&self.operand(&copy.dst)?);
                    let count = Self::word(&self.operand(&copy.count)?);
                    unsafe { std::ptr::copy_nonoverlapping(source as *const u8, destination as *mut u8, (count * element) as usize) };
                    Ok(())
                }
            },
            _ => Ok(()),
        }
    }

    fn native(&mut self, instance: Instance<'tcx>, address: usize, arguments: Vec<(Vec<u8>, TyAndLayout<'tcx>)>, destination: &Place<'tcx>) -> Outcome<()> {
        let abi = self
            .tcx
            .fn_abi_of_instance(Self::env().as_query_input((instance, ty::List::empty())))
            .map_err(|error| format!("abi {error:?}"))?;
        let mut words = Vec::new();
        let mut keep = Vec::new();
        for (argument, (bytes, layout)) in abi.args.iter().zip(arguments.iter()) {
            match &argument.mode {
                PassMode::Ignore => {}
                PassMode::Direct(_) => words.push(Self::word(bytes)),
                PassMode::Pair(..) => {
                    let second = match layout.backend_repr {
                        BackendRepr::ScalarPair { b_offset, .. } => b_offset.bytes() as usize,
                        _ => 8,
                    };
                    words.push(Self::word(&bytes[..second.min(bytes.len())]));
                    words.push(Self::word(&bytes[second..]));
                }
                PassMode::Indirect { .. } => {
                    let mut copy = Self::buffer(bytes.len() as u64);
                    Self::write(copy.as_mut_ptr() as u64, bytes);
                    words.push(copy.as_ptr() as u64);
                    keep.push(copy);
                }
                other => return Err(format!("native pass mode {other:?} of {instance}")),
            }
        }
        if words.len() > 8 {
            return Err(String::from("more than eight argument registers"));
        }
        words.resize(8, 0);
        let w = &words;
        self.counters.native_calls += 1;
        unsafe {
            match &abi.ret.mode {
                PassMode::Ignore => {
                    let f = std::mem::transmute::<usize, extern "C-unwind" fn(u64, u64, u64, u64, u64, u64, u64, u64) -> u64>(address);
                    f(w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]);
                }
                PassMode::Direct(_) => {
                    let f = std::mem::transmute::<usize, extern "C-unwind" fn(u64, u64, u64, u64, u64, u64, u64, u64) -> u64>(address);
                    let value = f(w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]);
                    Self::write(destination.address, &value.to_le_bytes()[..destination.layout.size.bytes() as usize]);
                }
                PassMode::Pair(..) => {
                    let f = std::mem::transmute::<usize, extern "C-unwind" fn(u64, u64, u64, u64, u64, u64, u64, u64) -> Two>(address);
                    let value = f(w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]);
                    let second = match destination.layout.backend_repr {
                        BackendRepr::ScalarPair { b_offset, .. } => b_offset.bytes(),
                        _ => 8,
                    };
                    let size = destination.layout.size.bytes();
                    Self::write(destination.address, &value.0.to_le_bytes()[..second as usize]);
                    Self::write(destination.address + second, &value.1.to_le_bytes()[..(size - second) as usize]);
                }
                PassMode::Indirect { .. } => {
                    let f = std::mem::transmute::<usize, extern "C-unwind" fn(u64, u64, u64, u64, u64, u64, u64, u64) -> Memory>(address);
                    let memory = f(w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]);
                    let size = destination.layout.size.bytes() as usize;
                    let bytes = std::slice::from_raw_parts(memory.0.as_ptr().cast::<u8>(), size);
                    Self::write(destination.address, bytes);
                }
                other => return Err(format!("native return mode {other:?}")),
            }
        }
        drop(keep);
        Ok(())
    }

    fn caller_location(&mut self, source_info: mir::SourceInfo) -> Outcome<u64> {
        let frame = self.frames.last().expect("frame");
        let inherited = (frame.location != 0 && frame.instance.def.requires_caller_location(self.tcx)).then_some(frame.location);
        let found: Result<rustc_span::Span, u64> = frame.body.caller_location_span(source_info, inherited.map(Err), self.tcx, Ok);
        match found {
            Err(address) => Ok(address),
            Ok(span) => match self.tcx.span_as_caller_location(span) {
                ConstValue::Scalar(Scalar::Ptr(pointer, _)) => {
                    let (provenance, offset) = pointer.prov_and_relative_offset();
                    Ok(self.materialize(provenance.alloc_id())? + offset.bytes())
                }
                other => Err(format!("caller location {other:?}")),
            },
        }
    }

    fn location_text(&self, address: u64) -> Outcome<String> {
        let pointee = self.tcx.caller_location_ty().builtin_deref(true).ok_or("location type")?;
        let layout = self.layout(pointee)?;
        let mut file = String::new();
        let mut numbers = Vec::new();
        for field in 0..layout.fields.count() {
            let offset = layout.fields.offset(field).bytes();
            let field_layout = layout.field(&self.cx, field);
            let bytes = Self::read(address + offset, field_layout.size.bytes());
            match field_layout.size.bytes() {
                16 => file = String::from_utf8_lossy(&Self::read(Self::word(&bytes[..8]), Self::word(&bytes[8..]))).into_owned(),
                8 => {
                    let text = Self::read(Self::word(&bytes), 0);
                    let _ = text;
                    file = format!("(file at {:#x})", Self::word(&bytes));
                }
                4 => numbers.push(Self::word(&bytes)),
                _ => {}
            }
        }
        Ok(format!("{file}:{}", numbers.iter().map(u64::to_string).collect::<Vec<_>>().join(":")))
    }

    fn panic_text(&self, callee: Instance<'tcx>, arguments: &[(Vec<u8>, TyAndLayout<'tcx>)]) -> String {
        let mut parts = Vec::new();
        for (bytes, layout) in arguments {
            let ty = layout.ty;
            if std::env::var("DEBUGPANIC").is_ok() {
                let principal = ty.builtin_deref(true).and_then(|inner| match inner.kind() {
                    ty::Dynamic(predicates, ..) => predicates.principal_def_id().map(|id| self.tcx.def_path_str(id)),
                    _ => None,
                });
                eprintln!("panic argument {ty} ({} bytes) principal {principal:?}", bytes.len());
            }
            if let ty::Adt(definition, _) = ty.kind()
                && self.tcx.def_path_str(definition.did()) == "std::fmt::Arguments"
                && bytes.len() == std::mem::size_of::<std::fmt::Arguments<'_>>()
            {
                let arguments = unsafe { std::ptr::read_unaligned(bytes.as_ptr().cast::<std::fmt::Arguments<'_>>()) };
                parts.push(std::fmt::format(arguments));
            } else if ty.is_ref()
                && bytes.len() == 16
                && let Some(ty::Dynamic(predicates, ..)) = ty.builtin_deref(true).map(|inner| *inner.kind())
                && predicates.principal_def_id().is_some_and(|trait_id| self.tcx.def_path_str(trait_id) == "std::fmt::Debug")
            {
                let object: &dyn std::fmt::Debug = unsafe { std::mem::transmute::<[u64; 2], &dyn std::fmt::Debug>([Self::word(&bytes[..8]), Self::word(&bytes[8..])]) };
                parts.push(format!("{object:?}"));
            } else if ty.is_ref() && ty.builtin_deref(true).is_some_and(|inner| inner.is_str()) && bytes.len() == 16 {
                parts.push(String::from_utf8_lossy(&Self::read(Self::word(&bytes[..8]), Self::word(&bytes[8..]))).into_owned());
            }
        }
        if parts.is_empty() {
            parts.push(match self.tcx.def_path_str(callee.def_id()).as_str() {
                "std::option::unwrap_failed" => String::from("called `Option::unwrap()` on a `None` value"),
                other => format!("`{other}` was called"),
            });
        }
        parts.join(": ")
    }

    fn intrinsic(&mut self, name: &str, instance: Instance<'tcx>, arguments: &[(Vec<u8>, TyAndLayout<'tcx>)], destination: &Place<'tcx>) -> Outcome<()> {
        self.counters.intrinsic_calls += 1;
        let size = destination.layout.size.bytes();
        let generic = || instance.args.types().next();
        let result: Vec<u8> = match name {
            "cold_path" | "assert_inhabited" | "assert_zero_valid" | "assert_mem_uninitialized_valid" | "assume" => Vec::new(),
            "ub_checks" | "contract_checks" | "overflow_checks" => vec![0],
            "caller_location" => {
                let location = self.frames.last().expect("frame").location;
                location.to_le_bytes().to_vec()
            }
            "size_of" => Self::bytes(self.layout(generic().ok_or("size_of")?)?.size.bytes() as u128, size),
            "align_of" | "min_align_of" => Self::bytes(self.layout(generic().ok_or("align_of")?)?.align.bytes() as u128, size),
            "needs_drop" => vec![u8::from(generic().ok_or("needs_drop")?.needs_drop(self.tcx, Self::env()))],
            "ctpop" => Self::bytes(Self::bits(&arguments[0].0).count_ones() as u128, size),
            "ctlz" | "ctlz_nonzero" => {
                let width = arguments[0].0.len() as u32 * 8;
                Self::bytes((Self::bits(&arguments[0].0).leading_zeros() - (128 - width)) as u128, size)
            }
            "cttz" | "cttz_nonzero" => {
                let width = arguments[0].0.len() as u32 * 8;
                Self::bytes(Self::bits(&arguments[0].0).trailing_zeros().min(width) as u128, size)
            }
            "copy" | "copy_nonoverlapping" => {
                let element = self.layout(generic().ok_or("copy")?)?.size.bytes();
                let source = Self::word(&arguments[0].0);
                let target = Self::word(&arguments[1].0);
                let count = Self::word(&arguments[2].0);
                unsafe { std::ptr::copy(source as *const u8, target as *mut u8, (count * element) as usize) };
                Vec::new()
            }
            "write_bytes" => {
                let element = self.layout(generic().ok_or("write_bytes")?)?.size.bytes();
                let target = Self::word(&arguments[0].0);
                let value = arguments[1].0[0];
                let count = Self::word(&arguments[2].0);
                unsafe { std::ptr::write_bytes(target as *mut u8, value, (count * element) as usize) };
                Vec::new()
            }
            "ptr_offset_from_unsigned" => {
                let element = self.layout(generic().ok_or("offset_from")?)?.size.bytes().max(1);
                Self::bytes(((Self::word(&arguments[0].0) - Self::word(&arguments[1].0)) / element) as u128, size)
            }
            "select_unpredictable" => {
                if arguments[0].0[0] != 0 { arguments[1].0.clone() } else { arguments[2].0.clone() }
            }
            "black_box" | "read_via_copy" | "likely" | "unlikely" => arguments[0].0.clone(),
            "size_of_val" | "align_of_val" => {
                let pointee = generic().ok_or("size_of_val")?;
                let pointer = &arguments[0].0;
                let value = match pointee.kind() {
                    ty::Dynamic(..) => {
                        let vtable = Self::word(&pointer[8..16]);
                        Self::word(&Self::read(vtable + if name == "size_of_val" { 8 } else { 16 }, 8))
                    }
                    ty::Slice(element) | ty::Array(element, _) if pointer.len() == 16 => {
                        let layout = self.layout(*element)?;
                        if name == "size_of_val" { layout.size.bytes() * Self::word(&pointer[8..16]) } else { layout.align.bytes() }
                    }
                    ty::Str => if name == "size_of_val" { Self::word(&pointer[8..16]) } else { 1 },
                    _ => {
                        let layout = self.layout(pointee)?;
                        if name == "size_of_val" { layout.size.bytes() } else { layout.align.bytes() }
                    }
                };
                Self::bytes(value as u128, size)
            }
            "integer_min" | "integer_max" => {
                let ty = generic().ok_or("integer_min")?;
                let width = arguments[0].0.len() as u64;
                let (x, y) = (Self::bits(&arguments[0].0), Self::bits(&arguments[1].0));
                let order = if matches!(ty.kind(), ty::Int(_)) { Self::signed(x, width).cmp(&Self::signed(y, width)) } else { x.cmp(&y) };
                let pick_first = if name == "integer_min" { order.is_le() } else { order.is_ge() };
                if pick_first { arguments[0].0.clone() } else { arguments[1].0.clone() }
            }
            "compare_bytes" => {
                let left = Self::word(&arguments[0].0);
                let right = Self::word(&arguments[1].0);
                let count = Self::word(&arguments[2].0) as usize;
                let (a, b) = (Self::read(left, count as u64), Self::read(right, count as u64));
                let ordering = a.cmp(&b) as i32;
                Self::bytes(ordering as u32 as u128, size)
            }
            "saturating_add" | "saturating_sub" | "wrapping_add" | "wrapping_sub" | "wrapping_mul" | "unchecked_add"
            | "unchecked_sub" | "unchecked_mul" | "unchecked_div" | "unchecked_rem" | "exact_div" | "unchecked_shl"
            | "unchecked_shr" | "rotate_left" | "rotate_right" => {
                let ty = generic().ok_or("integer intrinsic")?;
                let signed = matches!(ty.kind(), ty::Int(_));
                let width = arguments[0].0.len() as u64;
                let (x, y) = (Self::bits(&arguments[0].0), Self::bits(&arguments[1].0));
                let (sx, sy) = (Self::signed(x, width), Self::signed(y, width));
                let bits = width as u32 * 8;
                let max_unsigned = Self::truncate(u128::MAX, width);
                let (min_signed, max_signed) = (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1);
                let value: u128 = match (name, signed) {
                    ("saturating_add", false) => x.saturating_add(y).min(max_unsigned),
                    ("saturating_sub", false) => x.saturating_sub(y),
                    ("saturating_add", true) => (sx + sy).clamp(min_signed, max_signed) as u128,
                    ("saturating_sub", true) => (sx - sy).clamp(min_signed, max_signed) as u128,
                    ("wrapping_add" | "unchecked_add", _) => x.wrapping_add(y),
                    ("wrapping_sub" | "unchecked_sub", _) => x.wrapping_sub(y),
                    ("wrapping_mul" | "unchecked_mul", _) => x.wrapping_mul(y),
                    ("unchecked_div" | "exact_div", false) => x / y.max(1),
                    ("unchecked_div" | "exact_div", true) => (sx / if sy == 0 { 1 } else { sy }) as u128,
                    ("unchecked_rem", false) => x % y.max(1),
                    ("unchecked_rem", true) => (sx % if sy == 0 { 1 } else { sy }) as u128,
                    ("unchecked_shl", _) => x << (y as u32 % bits),
                    ("unchecked_shr", false) => x >> (y as u32 % bits),
                    ("unchecked_shr", true) => (sx >> (y as u32 % bits)) as u128,
                    ("rotate_left", _) => {
                        let amount = y as u32 % bits;
                        if amount == 0 { x } else { (x << amount) | (x >> (bits - amount)) }
                    }
                    (_, _) => {
                        let amount = y as u32 % bits;
                        if amount == 0 { x } else { (x >> amount) | (x << (bits - amount)) }
                    }
                };
                Self::bytes(Self::truncate(value, width), width)
            }
            other => return Err(format!("intrinsic {other}")),
        };
        Self::write(destination.address, &result);
        Ok(())
    }

    fn terminate(&mut self, terminator: &mir::Terminator<'tcx>) -> Outcome<bool> {
        let frame_index = self.frames.len() - 1;
        let instance = self.frames[frame_index].instance;
        match &terminator.kind {
            mir::TerminatorKind::Goto { target, .. } => self.frames[frame_index].block = *target,
            mir::TerminatorKind::SwitchInt { discr, targets } => {
                let value = Self::bits(&self.operand(discr)?);
                self.frames[frame_index].block = targets.target_for_value(value);
            }
            mir::TerminatorKind::Return => {
                let frame = self.frames.pop().expect("frame");
                let value = Self::read(frame.locals[0], frame.destination_size);
                Self::write(frame.destination, &value);
                drop(frame.storage);
                match (frame.next, self.frames.last_mut()) {
                    (Some(next), Some(caller)) => {
                        caller.block = next;
                        caller.statement = 0;
                    }
                    _ => return Ok(true),
                }
                return Ok(false);
            }
            mir::TerminatorKind::Assert { cond, expected, msg, target, .. } => {
                let value = self.operand(cond)?[0] != 0;
                if value != *expected {
                    let location = self.caller_location(terminator.source_info)?;
                    let place = self.location_text(location)?;
                    let text = match &**msg {
                        mir::AssertKind::Overflow(operator, _, _) => {
                            let verb = match operator {
                                mir::BinOp::Add => "add",
                                mir::BinOp::Sub => "subtract",
                                mir::BinOp::Mul => "multiply",
                                mir::BinOp::Div => "divide",
                                mir::BinOp::Rem => "calculate the remainder",
                                mir::BinOp::Shl => "shift left",
                                mir::BinOp::Shr => "shift right",
                                _ => "compute",
                            };
                            format!("attempt to {verb} with overflow")
                        }
                        mir::AssertKind::OverflowNeg(_) => String::from("attempt to negate with overflow"),
                        mir::AssertKind::DivisionByZero(_) => String::from("attempt to divide by zero"),
                        mir::AssertKind::RemainderByZero(_) => String::from("attempt to calculate the remainder with a divisor of zero"),
                        mir::AssertKind::BoundsCheck { len, index } => {
                            let length = Self::word(&self.operand(len)?);
                            let position = Self::word(&self.operand(index)?);
                            format!("index out of bounds: the len is {length} but the index is {position}")
                        }
                        other => format!("{other:?}"),
                    };
                    return Err(format!("panicked at {place}:\n{text}"));
                }
                self.frames[frame_index].block = *target;
            }
            mir::TerminatorKind::Drop { place, target, .. } => {
                let frame = &self.frames[frame_index];
                let ty = self.mono(instance, place.ty(frame.body, self.tcx).ty);
                if let ty::Dynamic(..) = ty.kind() {
                    let resolved = self.place(*place)?;
                    let vtable = resolved.meta.ok_or("dyn drop without vtable")?;
                    let address = Self::word(&Self::read(vtable, 8));
                    let pointer_layout = self.layout(Ty::new_mut_ptr(self.tcx, self.tcx.types.u8))?;
                    let unit = Self::buffer(0);
                    let destination = Place { address: unit.as_ptr() as u64, layout: self.layout(self.tcx.types.unit)?, meta: None, variant: None };
                    self.leaked.push(unit);
                    let glue = Instance::resolve_drop_glue(self.tcx, ty);
                    self.indirect(address, Some(glue), vec![(resolved.address.to_le_bytes().to_vec(), pointer_layout)], destination, *target)?;
                    return Ok(false);
                }
                let glue = Instance::resolve_drop_glue(self.tcx, ty);
                self.frames[frame_index].block = *target;
                if !matches!(glue.def, InstanceKind::Shim(ShimKind::DropGlue(_, None))) {
                    let resolved = self.place(*place)?;
                    let mut pointer = resolved.address.to_le_bytes().to_vec();
                    if let Some(meta) = resolved.meta {
                        pointer.extend_from_slice(&meta.to_le_bytes());
                    }
                    let unit = Self::buffer(0);
                    self.enter(glue, vec![pointer], unit.as_ptr() as u64, 0, Some(*target))?;
                    self.leaked.push(unit);
                }
            }
            mir::TerminatorKind::Call { func, args, destination, target, fn_span, .. } => {
                let call_site = mir::SourceInfo { span: *fn_span, ..terminator.source_info };
                let ty = self.mono(instance, func.ty(self.frames[frame_index].body, self.tcx));
                if let ty::FnPtr(..) = ty.kind() {
                    let address = Self::word(&self.operand(func)?);
                    let mut arguments = Vec::new();
                    for argument in args.iter() {
                        let bytes = self.operand(&argument.node)?;
                        let layout = self.layout(self.operand_ty(&argument.node))?;
                        arguments.push((bytes, layout));
                    }
                    let destination = self.place(*destination)?;
                    let next = target.ok_or("call that never returns")?;
                    self.indirect(address, None, arguments, destination, next)?;
                    return Ok(false);
                }
                let ty::FnDef(def_id, bound) = *ty.kind() else {
                    return Err(format!("indirect call through {ty}"));
                };
                let generics = bound.no_bound_vars().ok_or("call with bound variables")?;
                let callee = Instance::try_resolve(self.tcx, Self::env(), def_id, generics)
                    .ok()
                    .flatten()
                    .ok_or_else(|| format!("unresolved {}", self.tcx.def_path_str(def_id)))?;
                let mut arguments = Vec::new();
                for argument in args.iter() {
                    let bytes = self.operand(&argument.node)?;
                    let layout = self.layout(self.operand_ty(&argument.node))?;
                    arguments.push((bytes, layout));
                }
                let destination = self.place(*destination)?;
                let callee_def = callee.def_id();
                if callee.def.requires_caller_location(self.tcx) {
                    let location = self.caller_location(call_site)?;
                    let pointer_layout = self.layout(self.tcx.caller_location_ty())?;
                    arguments.push((location.to_le_bytes().to_vec(), pointer_layout));
                }
                let symbol = self.tcx.symbol_name(callee).name.to_owned();
                let native = if matches!(callee.def, InstanceKind::Item(_)) && (!callee_def.is_local()) { self.natives.find(&symbol) } else { None };
                let never = self.tcx.fn_sig(callee_def).instantiate(self.tcx, callee.args).skip_binder().output().is_never();
                if native.is_some() && never {
                    let message = self.panic_text(callee, &arguments);
                    let location = if callee.def.requires_caller_location(self.tcx) {
                        self.location_text(Self::word(&arguments.last().expect("location").0))?
                    } else {
                        let location = self.caller_location(call_site)?;
                        self.location_text(location)?
                    };
                    return Err(format!("panicked at {location}:\n{message}"));
                }
                let next = target.ok_or_else(|| format!("call to {callee} never returns"))?;
                if let InstanceKind::Virtual(_, index) = callee.def {
                    let receiver = arguments[0].0.clone();
                    let vtable = Self::word(&receiver[8..16]);
                    let address = Self::word(&Self::read(vtable + index as u64 * 8, 8));
                    let data_layout = self.layout(Ty::new_mut_ptr(self.tcx, self.tcx.types.u8))?;
                    arguments[0] = (receiver[..8].to_vec(), data_layout);
                    self.indirect(address, Some(callee), arguments, destination, next)?;
                    return Ok(false);
                }
                if let Some(intrinsic) = self.tcx.intrinsic(callee_def) {
                    self.intrinsic(intrinsic.name.as_str(), callee, &arguments, &destination)?;
                    self.frames[frame_index].block = next;
                    self.frames[frame_index].statement = 0;
                    return Ok(false);
                }
                if let Some(address) = native {
                    self.log.push(format!("native {}", self.tcx.def_path_str_with_args(callee_def, callee.args)));
                    let traced = std::env::var("TRACE").is_ok_and(|filter| self.tcx.def_path_str(callee_def).contains(&filter));
                    let shown: Vec<String> = arguments.iter().map(|(bytes, _)| format!("{bytes:02x?}")).collect();
                    self.native(callee, address, arguments, &destination)?;
                    if traced {
                        let result = Self::read(destination.address, destination.layout.size.bytes());
                        self.log.push(format!("traced native {} args {} -> {result:02x?}", self.tcx.def_path_str(callee_def), shown.join(" ")));
                    }
                    self.frames[frame_index].block = next;
                    self.frames[frame_index].statement = 0;
                    return Ok(false);
                }
                if matches!(self.tcx.def_kind(callee_def), rustc_hir::def::DefKind::Ctor(..)) {
                    return Err(format!("constructor call {callee}"));
                }
                if !self.tcx.is_mir_available(callee_def) && matches!(callee.def, InstanceKind::Item(_)) {
                    return Err(format!("gap: {}", self.tcx.def_path_str_with_args(callee_def, callee.args)));
                }
                if let Ok(filter) = std::env::var("TRACE") {
                    let path = self.tcx.def_path_str_with_args(callee_def, callee.args);
                    if path.contains(&filter) {
                        let shown: Vec<String> = arguments.iter().map(|(bytes, _)| format!("{bytes:02x?}")).collect();
                        self.log.push(format!("interpreted {path} args {}", shown.join(" ")));
                    }
                }
                let location = if callee.def.requires_caller_location(self.tcx) { arguments.pop().map_or(0, |(bytes, _)| Self::word(&bytes)) } else { 0 };
                let bytes = arguments.into_iter().map(|(bytes, _)| bytes).collect();
                self.frames[frame_index].block = next;
                self.pending_location = location;
                self.enter(callee, bytes, destination.address, destination.layout.size.bytes(), Some(next))?;
            }
            mir::TerminatorKind::Unreachable => return Err(String::from("unreachable code reached")),
            other => return Err(format!("terminator {:?}", other.name())),
        }
        self.frames[frame_index].statement = 0;
        Ok(false)
    }

    fn execute(&mut self, floor: usize) -> Outcome<()> {
        loop {
            self.counters.steps += 1;
            if self.counters.steps > 50_000_000 {
                return Err(String::from("step limit"));
            }
            let frame = self.frames.last().expect("frame");
            let data = &frame.body.basic_blocks[frame.block];
            if frame.statement < data.statements.len() {
                let statement = &data.statements[frame.statement];
                self.frames.last_mut().expect("frame").statement += 1;
                self.statement(statement)?;
                continue;
            }
            let terminator = data.terminator();
            let depth = self.frames.len();
            if self.terminate(terminator)? || self.frames.len() < depth && self.frames.len() <= floor {
                return Ok(());
            }
        }
    }

    pub fn local(body: &Body<'_>) -> Local {
        Local::from_usize(body.arg_count)
    }
}
