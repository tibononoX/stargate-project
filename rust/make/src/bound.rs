use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::atomic::{AtomicUsize, Ordering};

use naga::{AddressSpace, ImageClass, ImageDimension, StorageAccess, TypeInner};

use crate::programs::{Program, Programs};
use crate::wgsl::{Parsed, parsed};

/// What is bound at each place of each group, as Rust's own list has it (`draw::bound::Bind`).
fn binds(p: &Parsed, groups: std::ops::Range<u32>, into: &mut BTreeMap<(u32, u32), String>) -> Result<(), String> {
    for (_, g) in p.module.global_variables.iter() {
        let (Some(b), Some(name)) = (&g.binding, &g.name) else { continue };
        if !groups.contains(&b.group) {
            continue;
        }
        let what = match &p.module.types[g.ty].inner {
            TypeInner::Image { dim, arrayed, class } => {
                let shape = match (dim, arrayed) {
                    (ImageDimension::Cube, false) => "Cube",
                    (ImageDimension::Cube, true) => "CubeArray",
                    (ImageDimension::D2, true) => "D2Array",
                    (ImageDimension::D2, false) => "D2",
                    (ImageDimension::D3, false) => "D3",
                    _ => return Err(format!("{name}: a picture of {dim:?}")),
                };
                let of = match class {
                    ImageClass::Depth { multi: true } => "Samples",
                    ImageClass::Depth { .. } => "Depth",
                    ImageClass::Sampled { kind: naga::ScalarKind::Uint, .. } => "Whole",
                    ImageClass::Sampled { .. } => "Broken",
                    _ => return Err(format!("{name}: a picture written into")),
                };
                format!("What::Picture(Shape::{shape}, Of::{of})")
            }
            TypeInner::Sampler { comparison } => format!("What::Sampler({comparison})"),
            _ => match g.space {
                AddressSpace::Uniform if name == "dr" => "What::Draw".into(),
                AddressSpace::Uniform => "What::Numbers".into(),
                AddressSpace::Storage { access } => format!("What::List({})", access.contains(StorageAccess::STORE)),
                other => return Err(format!("{name}: in {other:?}")),
            },
        };
        into.insert((b.group, b.binding), format!("Bind {{ at: {}, name: {name:?}, what: {what} }}", b.binding));
    }
    Ok(())
}

/// The blocks' structs and what the shared groups bind: a running program can take new texts only while this is what it was built with.
pub fn shared(p: &Programs) -> Result<String, String> {
    let modules = ["made/blocks", "bound", "world", "lattice", "suns_told"].iter().flat_map(|m| p.library.modules.get(*m));
    let items = modules.flat_map(|m| &m.items).filter(|i| !i.text.starts_with("const") && !i.text.contains("fn "));
    let all: String = items.map(|i| i.text.clone() + "\n").collect();
    let whole = parsed("bound.wgsl", &(all + &p.library.tables.block()))?;
    let mut of = BTreeMap::new();
    binds(&whole, 0..3, &mut of)?;
    let mut s = crate::structs::written(&whole, &["Frame", "SunFace", "SunFaces", "Gate_", "Torch_", "Mounds_", "Draw", "Tree", "Bake", "Afar", "Dots", "Painted", "Specks", "Gate", "Dhd", "Horizon", "Sheet", "Foam", "Smear", "Puffs", "Trip", "Person", "Ship"])?;
    for g in 0..3 {
        let list: Vec<&str> = of.iter().filter(|((n, _), _)| *n == g).map(|(_, b)| b.as_str()).collect();
        writeln!(s, "const SHARED{g}: &[Bind] = &[{}];", list.join(", ")).ok();
    }
    Ok(s)
}

pub fn sum(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

/// What a program binds of its own, at which place.
type Own = BTreeMap<(u32, u32), String>;

/// Each program's texts checked, what it binds of its own told, side by side on so many threads: some 400 of them, one after the other, were 19 s of each build
/// after a change to any shader (2026-12-25). Several wrong: the first in the list is told, as if they had been looked at in turn.
fn checked(list: &[Program], threads: usize) -> Result<Vec<Own>, String> {
    let next = AtomicUsize::new(0);
    let one = |program: &Program| {
        let mut own = Own::new();
        program.checked()?.iter().try_for_each(|t| binds(t, 3..4, &mut own))?;
        Ok(own)
    };
    let takes = || std::iter::from_fn(|| Some(next.fetch_add(1, Ordering::Relaxed)).filter(|k| *k < list.len())).map(|k| (k, one(&list[k]))).collect::<Vec<(usize, Result<Own, String>)>>();
    let mut all: Vec<_> = std::thread::scope(|s| {
        let working: Vec<_> = (0..threads.max(1)).map(|_| s.spawn(takes)).collect();
        working.into_iter().flat_map(|w| w.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    });
    all.sort_unstable_by_key(|(k, _)| *k);
    all.into_iter().map(|(_, own)| own).collect()
}

/// The programs as Rust has them: their texts, what each binds, the blocks' structs, the tables. Checked on so many threads.
pub fn written(p: &Programs, out: &std::path::Path, threads: usize) -> Result<String, String> {
    let mut s = shared(p)?;
    let sum = sum(&s);
    writeln!(s, "pub const SUM: u64 = {sum};").ok();
    writeln!(s, "pub const SHARED: [&[Bind]; 3] = [SHARED0, SHARED1, SHARED2];\npub static TABLES: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/tables.bin\"));\npub static PROGRAMS: &[Program] = &[").ok();
    std::fs::write(out.join("tables.bin"), &p.library.tables.bytes).map_err(|e| e.to_string())?;
    for (program, own) in p.list.iter().zip(checked(&p.list, threads)?) {
        for (stage, j) in program.texts() {
            std::fs::write(out.join(format!("{}.{stage}.wgsl", program.name)), &j.text).map_err(|e| e.to_string())?;
        }
        let text = |stage: &str, there: bool| if there { format!("Some(include_str!(concat!(env!(\"OUT_DIR\"), \"/{}.{stage}.wgsl\")))", program.name) } else { "None".into() };
        writeln!(
            s,
            "Program {{ name: {:?}, corners: {}, pixels: {}, run: {}, entry: {:?}, own: &[{}] }},",
            program.name,
            text("corners", program.corners.is_some()),
            text("pixels", program.pixels.is_some()),
            text("run", program.run.is_some()),
            program.entry,
            own.into_values().collect::<Vec<_>>().join(", ")
        )
        .ok();
    }
    Ok(s + "];\n")
}
