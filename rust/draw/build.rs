use std::path::Path;

use make::programs::Programs;

fn main() {
    println!("cargo::rerun-if-changed=shaders");
    println!("cargo::rerun-if-changed=../world/rules");
    let out = std::env::var("OUT_DIR").expect("cargo tells where");
    let out = Path::new(&out);
    // (As many at once as cargo was given to build with.)
    let threads = std::env::var("NUM_JOBS").ok().and_then(|n| n.parse().ok()).unwrap_or(1);
    match Programs::read(Path::new("shaders"), Path::new("../world/rules")).and_then(|p| make::bound::written(&p, out, threads)) {
        Ok(text) => std::fs::write(out.join("shaders.rs"), text).expect("written"),
        Err(e) => panic!("{e}"),
    }
}
