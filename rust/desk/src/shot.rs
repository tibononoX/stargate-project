//! A world of ours, whole, without a window: drawn once, timed, or flown over.
use std::path::Path;

use base::bytemuck;
use base::jobs::Pool;
use world::moment::Crowns;

use crate::card::Card;
use crate::flown::Flown;
use crate::told::Told;
use crate::{bench, open, tour};

/// As it is told; its colours as `format` has them.
pub fn whole(t: &Told, root: &Path, format: wgpu::TextureFormat) -> Result<(), String> {
    let (pool, card) = (Pool::for_this_computer(), Card::new(t.by)?);
    println!("{}", card.name);
    let which = t.world.ok_or("no world")?;
    let window = (t.size.unwrap_or([2560, 1440]), format);
    let (mut flown, mut scene) = Flown::new(&card, &pool, which, &t.from, window, open::trust(&card, t.by, &root.join("cache")))?;
    if let Some(view) = &t.crowns {
        let data = std::fs::read(root.join("worlds").join(view).join("card/frame.bin")).map_err(|e| format!("{view}: {e}"))?;
        let f = bytemuck::try_pod_read_unaligned(&data).map_err(|_| format!("{view}: laid out for other shaders: node tools/today/cards.mjs"))?;
        flown.over.light.crowns = Some(Crowns(Box::new(f)));
    }
    flown.over.light.still = t.lights;
    flown.settled(&card, &pool, &mut scene)?;
    if let Some(n) = t.time {
        println!("{}", bench::timed(&card, &mut scene, n)?.told());
    }
    if let Some(s) = t.tour {
        println!("{}", tour::flown(&card, &pool, &mut flown, &mut scene, s, t.shot.as_deref().map(|to| (to, 8)))?);
        return Ok(());
    }
    if let Some(to) = &t.shot {
        std::fs::write(to, bench::picture(&card, &mut scene)?).map_err(|e| format!("{to}: {e}"))?;
        // (What it was told, for tools/today/told.mjs.)
        std::fs::write(format!("{to}.frame"), bytemuck::bytes_of(&*flown.moment.frame)).map_err(|e| e.to_string())?;
    }
    Ok(())
}
