#![feature(rustc_private)]
extern crate rustc_driver;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_middle;

use rustc_driver::{Callbacks, Compilation};
use rustc_hir::def::{DefKind, Res};
use rustc_interface::interface::Compiler;
use rustc_middle::ty::TyCtxt;

struct Inspect;

impl Callbacks for Inspect {
    fn after_analysis<'tcx>(&mut self, _: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        let krate = tcx.crates(()).iter()
            .find(|id| tcx.crate_name(**id).as_str() == "strsim")
            .expect("consumer must import strsim");
        for name in ["hamming", "generic_hamming"] {
            let item = tcx.module_children(krate.as_def_id()).iter()
                .find(|item| item.ident.name.as_str() == name)
                .expect("public function");
            let Res::Def(DefKind::Fn, id) = item.res else { panic!("expected function") };
            if tcx.is_mir_available(id) {
                let body = tcx.optimized_mir(id);
                println!("strsim::{name} MIR available, {} basic blocks", body.basic_blocks.len());
            } else {
                println!("strsim::{name} MIR unavailable");
            }
        }
        Compilation::Stop
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    rustc_driver::compiler_entrypoint(&args, &mut Inspect);
}
