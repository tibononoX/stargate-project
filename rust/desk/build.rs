//! The game's main thread, where its window and all it draws run, given 8 MB of stack: Windows gives a program's first thread 1 MB, which a
//! release build overflowed as its window opened (2026-12-21; the build of `tools/dev.ps1`, made by parts, did not).
//! And what the Ascended Editor saved, `rust/saved/<family>/<thing>.json` (docs/ascended-editor-plan/03-tabs.md §4), built in: each file's family,
//! name and text listed in `saved.rs` (`desk::saved`), read again whenever a file there changes.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/STACK:8388608");
    }
    saved();
    println!("cargo:rustc-env=RULES_SUM={:016x}", rules_sum());
}

/// The sum of every text that says what stands where on a world: the rules', and those of the crates they are run by. What is kept on disk of what
/// stands (`src/stood.rs`) is kept by it: any change of them, and none of the old ones is read.
fn rules_sum() -> u64 {
    let root = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join("..");
    let mut files = vec![root.join("Cargo.lock"), root.join("Cargo.toml")];
    for of in ["base", "forms", "land_given", "land_ground", "land_places", "land_rest", "make", "packet", "rules", "world"] {
        files.extend(["Cargo.toml", "build.rs"].map(|f| root.join(of).join(f)).into_iter().filter(|f| f.exists()));
        listed(&root.join(of).join("src"), &mut files);
    }
    listed(&root.join("world/rules"), &mut files);
    files.sort();
    let mut sum = 0xcbf2_9ce4_8422_2325u64;
    for file in files {
        println!("cargo:rerun-if-changed={}", file.display());
        let name = file.strip_prefix(&root).unwrap_or(&file).display().to_string().replace('\\', "/");
        // (Lines ended as git's are, whatever the checkout's.)
        let text = std::fs::read(&file).unwrap_or_default();
        for b in name.bytes().chain(text.into_iter().filter(|b| *b != b'\r')) {
            sum = (sum ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
        }
    }
    sum
}
/// Every file under a folder; the folder itself watched, for those added.
fn listed(folder: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
    println!("cargo:rerun-if-changed={}", folder.display());
    for e in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        if e.path().is_dir() { listed(&e.path(), files) } else { files.push(e.path()) }
    }
}

/// `FILES`: each saved file's family, its name (the file's, without `.json`) and its text, by `include_str!`, the families and files in order.
fn saved() {
    let root = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join("../saved");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut files = Vec::new();
    for family in std::fs::read_dir(&root).into_iter().flatten().flatten().filter(|e| e.path().is_dir()) {
        println!("cargo:rerun-if-changed={}", family.path().display());
        for file in std::fs::read_dir(family.path()).into_iter().flatten().flatten() {
            let path = file.path();
            if path.extension().is_some_and(|e| e == "json") {
                let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                files.push((family.file_name().to_string_lossy().into_owned(), name, path.canonicalize().unwrap_or(path)));
            }
        }
    }
    files.sort();
    let mut out = String::from("/// What the Ascended Editor saved: each file's family, name and text.\npub const FILES: &[(&str, &str, &str)] = &[\n");
    for (family, name, path) in &files {
        out += &format!("    ({family:?}, {name:?}, include_str!({:?})),\n", path.display().to_string());
    }
    out += "];\n";
    let to = std::path::Path::new(&std::env::var("OUT_DIR").unwrap_or_default()).join("saved.rs");
    if std::fs::read_to_string(&to).ok().as_deref() != Some(out.as_str()) {
        let _ = std::fs::write(to, out);
    }
}
