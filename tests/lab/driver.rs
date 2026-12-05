#[path = "../a_array.rs"]
mod a_array;
#[path = "../b_pointer.rs"]
mod b_pointer;
#[path = "../c_dyn.rs"]
mod c_dyn;
#[path = "../d_closure.rs"]
mod d_closure;
#[path = "../e_const.rs"]
mod e_const;
#[path = "../f_static.rs"]
mod f_static;
#[path = "../g_local.rs"]
mod g_local;
#[path = "../h_track.rs"]
mod h_track;
#[path = "../i_drop.rs"]
mod i_drop;
#[path = "../j_clone.rs"]
mod j_clone;
#[path = "../k_crate.rs"]
mod k_crate;
#[path = "../l_enum.rs"]
mod l_enum;

fn main() {
    let pages: Vec<(&str, fn() -> String)> = vec![
        ("index", probe_page::run),
        ("a_array", a_array::run),
        ("b_pointer", b_pointer::run),
        ("c_dyn", c_dyn::run),
        ("d_closure", d_closure::run),
        ("e_const", e_const::run),
        ("f_static", f_static::run),
        ("g_local", g_local::run),
        ("h_track", h_track::run),
        ("i_drop", i_drop::run),
        ("j_clone", j_clone::run),
        ("k_crate", k_crate::run),
        ("l_enum", l_enum::run),
    ];
    for (name, page) in pages {
        let shown = match std::panic::catch_unwind(page) {
            Ok(text) => text,
            Err(_) => String::from("PANIC"),
        };
        println!("{name}={shown}");
    }
}
