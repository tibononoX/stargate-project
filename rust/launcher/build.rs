//! The program's icon put in it (`icon.ico`, drawn by the launcher itself: `--icon=<file>`), as Windows wants it: a compiled resource file, which the linker takes.
use std::path::Path;

/// A resource: its kind, its number, what it holds.
fn resource(out: &mut Vec<u8>, kind: u16, number: u16, data: &[u8]) {
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes());
    for id in [kind, number] {
        out.extend([0xff, 0xff]);
        out.extend(id.to_le_bytes());
    }
    // (Its version, how it lies in memory, its language: none; its version again, its characteristics.)
    out.extend([0; 4]);
    out.extend(0x1030u16.to_le_bytes());
    out.extend([0; 10]);
    out.extend(data);
    out.resize(out.len().next_multiple_of(4), 0);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=icon.ico");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return Ok(());
    }
    let ico = std::fs::read("icon.ico")?;
    let whole = |at: usize| u32::from_le_bytes([ico[at], ico[at + 1], ico[at + 2], ico[at + 3]]) as usize;
    let many = usize::from(ico[4]);
    let mut out = Vec::new();
    resource(&mut out, 0, 0, &[]);
    let mut group = ico[..6].to_vec();
    for k in 0..many {
        let entry = 6 + 16 * k;
        resource(&mut out, 3, k as u16 + 1, &ico[whole(entry + 12)..][..whole(entry + 8)]);
        // (As in the file, but for its number in the place of where it lies.)
        group.extend(&ico[entry..entry + 12]);
        group.extend((k as u16 + 1).to_le_bytes());
    }
    resource(&mut out, 14, 1, &group);
    let to = Path::new(&std::env::var("OUT_DIR")?).join("icon.res");
    std::fs::write(&to, out)?;
    println!("cargo:rustc-link-arg-bins={}", to.display());
    Ok(())
}
