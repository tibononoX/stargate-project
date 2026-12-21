//! The game's main thread, where its window and all it draws run, given 8 MB of stack: Windows gives a program's first thread 1 MB, which a
//! release build overflowed as its window opened (2026-12-21; the build of `tools/dev.ps1`, made by parts, did not).
fn main() {
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/STACK:8388608");
    }
}
