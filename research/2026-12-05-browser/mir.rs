#![feature(rustc_private)]

extern crate rustc_driver;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_middle;

use rustc_driver::{Callbacks, Compilation};
use rustc_hir::def::{DefKind, Res};
use rustc_hir::def_id::DefId;
use rustc_interface::interface::Compiler;
use rustc_middle::ty::TyCtxt;

struct Look {
    names: Vec<String>,
}

impl Look {
    const CRATE: &'static str = "compiler_builtins";
    const PATH: [&'static str; 2] = ["math", "libm_math"];
    const NAMES: &'static str = "--names";

    fn child(tcx: TyCtxt<'_>, module: DefId, name: &str, kind: DefKind) -> Option<DefId> {
        tcx.module_children(module)
            .iter()
            .find_map(|child| match child.res {
                Res::Def(found, definition)
                    if found == kind && child.ident.name.as_str() == name =>
                {
                    Some(definition)
                }
                _ => None,
            })
    }

    fn report(&self, tcx: TyCtxt<'_>) {
        let krate = tcx
            .crates(())
            .iter()
            .find(|krate| tcx.crate_name(**krate).as_str() == Self::CRATE);
        let Some(krate) = krate else {
            println!("the library has no crate {}", Self::CRATE);
            return;
        };
        let mut module = krate.as_def_id();
        for name in Self::PATH {
            match Self::child(tcx, module, name, DefKind::Mod) {
                Some(found) => module = found,
                None => {
                    println!("{} has no module {name}", tcx.def_path_str(module));
                    return;
                }
            }
        }
        let children = tcx.module_children(module).len();
        println!("{}: {children} children", tcx.def_path_str(module));
        for name in &self.names {
            match Self::child(tcx, module, name, DefKind::Fn) {
                Some(function) if tcx.is_mir_available(function) => {
                    let body = tcx.optimized_mir(function);
                    let blocks = body.basic_blocks.len();
                    println!(
                        "{name}\t{}\tMIR\t{blocks} blocks",
                        tcx.def_path_str(function)
                    );
                }
                Some(function) => println!("{name}\t{}\tno MIR", tcx.def_path_str(function)),
                None => println!("{name}\tnot found"),
            }
        }
    }

    fn run() {
        let arguments: Vec<String> = std::env::args().collect();
        let split = arguments
            .iter()
            .position(|argument| argument == Self::NAMES)
            .unwrap_or(arguments.len());
        let mut look = Look {
            names: arguments[split..].iter().skip(1).cloned().collect(),
        };
        let compiler = &arguments[..split];
        let _ = rustc_driver::catch_fatal_errors(|| {
            rustc_driver::compiler_entrypoint(compiler, &mut look)
        });
    }
}

impl Callbacks for Look {
    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        self.report(tcx);
        Compilation::Stop
    }
}

fn main() {
    Look::run();
}
