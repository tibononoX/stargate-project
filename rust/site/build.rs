//! The page's own thread given 8 MB of stack, as the game's window has on a computer (`desk/build.rs`): a page's is 1 MB unless told.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        println!("cargo:rustc-link-arg-cdylib=-zstack-size=8388608");
    }
}
