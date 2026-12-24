//! Rattle's marks that a script needs, which mean nothing in Rust.

use proc_macro::TokenStream;

/// Of a function that may not end, in a crate whose others do.
#[proc_macro_attribute]
pub fn partial(_: TokenStream, function: TokenStream) -> TokenStream {
    function
}
