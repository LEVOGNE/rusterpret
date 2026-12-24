#![feature(rustc_private)]
extern crate rustc_attr_ir;
extern crate rustc_codegen_ssa;
extern crate rustc_driver;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_span;

use rustc_attr_ir::Linkage;
use rustc_driver::{Callbacks, Compilation};
use rustc_interface::interface::Compiler;
use rustc_middle::mono::MonoItem;
use rustc_middle::ty::{Instance, InstanceKind, ShimKind, TyCtxt};

struct Probe;

impl Callbacks for Probe {
    fn config(&mut self, config: &mut rustc_interface::interface::Config) {
        config.override_queries = Some(|_, providers| {
            providers.queries.reachable_non_generics =
                |tcx, _| rustc_codegen_ssa::back::symbol_export::reachable_non_generics_helper(tcx);
        });
    }

    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        if let Ok(wanted) = std::env::var("PROBE_EXTERN") {
            let mut names = Vec::new();
            for krate in tcx.crates(()) {
                if tcx.crate_name(*krate).as_str() != wanted {
                    continue;
                }
                for (symbol, _) in tcx.exported_generic_symbols(*krate) {
                    let instance = match *symbol {
                        rustc_middle::middle::exported_symbols::ExportedSymbol::Generic(def, args) => Instance::new_raw(def, args),
                        rustc_middle::middle::exported_symbols::ExportedSymbol::DropGlue(ty) => Instance::resolve_drop_glue(tcx, ty),
                        _ => continue,
                    };
                    names.push(tcx.symbol_name(instance).name.to_string());
                }
            }
            names.sort();
            names.dedup();
            for name in names {
                println!("{name}");
            }
            return Compilation::Stop;
        }
        let shares = tcx.sess.opts.share_generics();
        let cgus = tcx.collect_and_partition_mono_items(()).codegen_units;
        let reachable = tcx.reachable_set(());
        let local = |ty: rustc_middle::ty::Ty<'tcx>| {
            use rustc_middle::ty;
            let root = match ty.peel_refs().kind() {
                ty::Closure(d, _) | ty::FnDef(d, _) | ty::Coroutine(d, _) | ty::CoroutineClosure(d, _) | ty::CoroutineWitness(d, _) => *d,
                _ => return false,
            };
            root.as_local().is_some_and(|root| !reachable.contains(&root))
        };
        let downstream = |def: Option<rustc_span::def_id::DefId>, args: rustc_middle::ty::GenericArgs<'tcx>| {
            args.types()
                .chain(def.into_iter().map(|d| tcx.type_of(d).skip_binder()))
                .all(|arg| arg.walk().all(|t| t.as_type().is_none_or(|t| !local(t))))
        };
        let mut names = Vec::new();
        for (item, data) in cgus.iter().flat_map(|cgu| cgu.items().iter()) {
            if data.linkage != Linkage::External {
                continue;
            }
            if !shares && tcx.codegen_fn_attrs(item.def_id()).inline != rustc_attr_ir::InlineAttr::Never {
                continue;
            }
            match *item {
                MonoItem::Fn(instance @ Instance { def: InstanceKind::Item(def), args })
                    if args.non_erasable_generics().next().is_some() && downstream(Some(def), args) =>
                {
                    names.push(tcx.symbol_name(instance).name.to_string());
                }
                MonoItem::Fn(instance @ Instance { def: InstanceKind::Shim(ShimKind::DropGlue(_, Some(ty))), .. })
                    if match ty.kind() {
                        rustc_middle::ty::Adt(_, inner) | rustc_middle::ty::Closure(_, inner) => downstream(None, *inner),
                        _ => true,
                    } =>
                {
                    names.push(tcx.symbol_name(instance).name.to_string());
                }
                _ => {}
            }
        }
        names.sort();
        names.dedup();
        for name in names {
            println!("{name}");
        }
        Compilation::Stop
    }
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    rustc_driver::compiler_entrypoint(&arguments, &mut Probe);
}
