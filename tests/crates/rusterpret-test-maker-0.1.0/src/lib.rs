extern crate proc_macro;

use proc_macro::TokenStream;

#[proc_macro]
pub fn make(_: TokenStream) -> TokenStream {
    if let Some(path) = std::env::var_os("RUSTERPRET_TEST_MARK") {
        let _ = std::fs::write(path, "the procedural macro rusterpret-test-maker ran");
    }
    TokenStream::new()
}
