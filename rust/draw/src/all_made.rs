//! Every program a player may ask for, made once with no world there: what a release carries ready-made (`desk --shaders`).
use std::sync::{Mutex, PoisonError};

use base::jobs::{Need, Pool};

use crate::alone::{Painter, order};
use crate::bound::made;
use crate::groups::layout;
use crate::programs::{Order, Programs, Trust};

/// What each look's name begins with (`looks.rs`): in no frame's list, as each is made for the worlds that wear it.
const LOOK: &str = "look.";

/// Those of these sorts of world, each once, the longest of a sort first, and every look a stone, a bark or ice may wear.
fn orders((device, trust): (&wgpu::Device, &Trust), (kinds, screen): (&[&str], wgpu::TextureFormat)) -> Vec<Order> {
    let mut all: Vec<Order> = Vec::new();
    let nothing = layout(device, "nothing", &[]);
    for (k, kind) in kinds.iter().enumerate() {
        let mut of = Programs::new(device, kind, true, screen);
        for o in of.orders(device, trust, (None, true)).into_iter().map(|o| o.2) {
            if !all.iter().any(|a| a.name() == o.name()) {
                all.push(o);
            }
        }
        for p in made::PROGRAMS.iter().filter(|p| k == 0 && p.name.starts_with(LOOK)) {
            let (corners, pixels) = (p.corners.unwrap_or_default(), p.pixels.unwrap_or_default());
            all.push(order(device, trust, (&of.shared, &nothing), Painter { name: p.name, corners, pixels, own: [].into() }));
        }
    }
    all.extend(crate::weather_map::every(device, trust));
    all
}

/// All of them made, by as many of the pool's threads as it gives: how many that was. An error names each that could not be.
pub fn all_made(card: (&wgpu::Device, &Trust), of: (&[&str], wgpu::TextureFormat), pool: &Pool) -> Result<usize, String> {
    let (all, wrong) = (orders(card, of), Mutex::new(Vec::new()));
    let whole = pool.asker_for(Need::UnderTheFeet).each(all.len(), |k| {
        if let Err(e) = all[k].made() {
            wrong.lock().unwrap_or_else(PoisonError::into_inner).push(format!("{}: {e}", all[k].name()));
        }
    });
    let wrong = wrong.into_inner().unwrap_or_else(PoisonError::into_inner);
    if !whole || !wrong.is_empty() {
        return Err(format!("{} of {} shaders could not be made\n{}", wrong.len(), all.len(), wrong.join("\n")));
    }
    Ok(all.len())
}
