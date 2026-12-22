//! The editor's main thread, where its window, the game's world and all it draws run, given 8 MB of stack as the game's is (`desk/build.rs`):
//! Windows gives a program's first thread 1 MB, which the game's release build overflowed.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/STACK:8388608");
    }
}
