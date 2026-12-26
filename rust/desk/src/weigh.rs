use std::sync::Arc;

use base::jobs::Pool;
use draw::programs::{Texts, Trust};
use draw::scene::Scene;

use crate::card::Card;

/// What each function of a program costs its compiler: the program made again with that one emptied, ms less. All of them, or those told after its name
/// (`colour.living.7:groundAt,iceSeen_`): the longest program is half a minute each time.
pub fn weighed(card: &Card, pool: &Pool, scene: &mut Scene, told: &str) -> Result<(), String> {
    let (name, only) = told.split_once(':').map_or((told, None), |(n, o)| (n, Some(o.split(',').collect::<Vec<_>>())));
    let slot = scene.programs.slots.iter().find(|s| s.program.name == name).ok_or(format!("no program {name}"))?;
    let (corners, text) = (slot.program.corners.map(Arc::from), slot.program.pixels.ok_or("no pixels")?);
    let mut salt = 1;
    let mut made = |text: String| -> Result<f64, String> {
        salt += 1;
        // (Another text each time, or the card's driver gives back what it kept: its entry's own answer alone, other functions' `o` are of other kinds.)
        let (rules, entry) = text.split_at(text.find("@fragment").unwrap_or(0));
        let text = rules.to_owned() + &entry.replace("  return o;\n}", &format!("  return o + {:.9};\n}}", f64::from(std::process::id() % 9973 + salt) * 1e-9));
        let texts = Texts { corners: corners.clone(), pixels: Some(text.into()), run: None };
        scene.programs.ask(&card.device, pool, &Trust::default(), Some(&|n| (n == name).then(|| texts.clone())));
        crate::open::waited(scene, pool)?;
        Ok(scene.programs.slots.iter().find(|s| s.program.name == name).map_or(0.0, |s| s.took as f64 / 1e6))
    };
    let whole = made(text.into())?.min(made(text.into())?);
    println!("{name}: {whole:.0} ms");
    let mut all: Vec<(f64, &str)> = Vec::new();
    for (from, _) in text.match_indices("\nfn ") {
        let item = &text[from + 1..];
        let (Some(open), Some(close)) = (item.find('{'), item.find("\n}\n")) else { continue };
        let head = &item[..open];
        let called = head[3..].split('(').next().unwrap_or("");
        if close < open || called == "main_" || only.as_ref().is_some_and(|o| !o.contains(&called)) {
            continue;
        }
        let empty = head.rsplit_once("-> ").map_or(String::new(), |(_, t)| format!("var none: {t}; return none;"));
        let other = format!("{}{head}{{ {empty} }}{}", &text[..from + 1], &item[close + 2..]);
        if let Ok(ms) = made(other) {
            all.push((whole - ms, called));
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (ms, called) in all.iter().take(30) {
        println!("  {ms:>6.0} ms  {called}");
    }
    Ok(())
}
