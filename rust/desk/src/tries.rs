//! One view with several versions of its shaders, from one start of the game: what a change costs and what it changes, without a build and a world's loading
//! for each. A version is a folder of `--tries`' one, with `draw/shaders` and `world/rules` whole in it (`tools/today/tries.mjs` lays them out); they are gone
//! through in the order of their names, the shaders built in first and last, so that a card grown warm or slowed is told from a change.
//! The ground's textures and the near ground's rings are painted again for each; the pages baked for afar and the trees' pictures stay as they were painted.
use std::path::Path;

use base::jobs::Pool;
use draw::bound::made;
use draw::programs::Texts;
use draw::scene::Scene;
use make::programs::Programs;

use crate::card::Card;
use crate::flown::Flown;
use crate::{bench, open};

pub fn gone_through(card: &Card, pool: &Pool, of: (&mut Flown, &mut Scene), folder: &Path, (frames, shot, slides): (Option<usize>, Option<&str>, Option<[f64; 2]>)) -> Result<(), String> {
    each(card, pool, of, folder, &mut |flown, scene, name| {
        if let Some(n) = frames {
            println!("{name}: {}", bench::timed(card, scene, n)?.told());
        }
        if let (Some(to), Some(by)) = (shot, slides) {
            // (And the frame after it, stopped there: what of it was only passing.)
            let from = flown.at;
            crate::views::slid(card, pool, flown, scene, by)?;
            for (end, seen) in [("", bench::seen(card, scene)?), (".next", bench::next(card, scene)?)] {
                let to = format!("{to}-{name}{end}.rgba");
                std::fs::write(&to, seen).map_err(|e| format!("{to}: {e}"))?;
            }
            flown.at = from;
            return flown.settled(card, pool, scene);
        }
        if let Some(to) = shot {
            let to = format!("{to}-{name}.rgba");
            std::fs::write(&to, bench::picture(card, scene)?).map_err(|e| format!("{to}: {e}"))?;
        }
        Ok(())
    })
}

/// `one` with each version of the shaders in `folder`, by its name; with those built in first and last.
pub fn each(card: &Card, pool: &Pool, (flown, scene): (&mut Flown, &mut Scene), folder: &Path, one: &mut dyn FnMut(&mut Flown, &mut Scene, &str) -> Result<(), String>) -> Result<(), String> {
    let wrong = |e: std::io::Error| format!("{}: {e}", folder.display());
    let mut all: Vec<_> = std::fs::read_dir(folder).map_err(wrong)?.filter_map(|e| Some(e.ok()?.path())).filter(|p| p.is_dir()).collect();
    all.sort();
    // (The rings after the textures: they are painted from them. Without the second they were the first version's in every picture, 128 m round the eye.)
    let painted = |flown: &mut Flown, scene: &mut Scene| -> Result<(), String> {
        scene.textures_anew();
        flown.over.back.ground = None;
        flown.settled(card, pool, scene)?;
        scene.ground_anew();
        flown.settled(card, pool, scene)
    };
    let built = |name: &str| {
        let of = made::PROGRAMS.iter().find(|p| p.name == name)?;
        Some(Texts { corners: of.corners.map(Into::into), pixels: of.pixels.map(Into::into), run: of.run.map(Into::into) })
    };
    one(flown, scene, "built")?;
    for path in &all {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let p = Programs::read(&path.join("draw/shaders"), &path.join("world/rules")).map_err(|e| format!("{name}: {e}"))?;
        if make::bound::sum(&make::bound::shared(&p)?) != made::SUM || p.library.tables.bytes != made::TABLES {
            return Err(format!("{name}: what its shaders bind is another, or its tables: that one is to be built"));
        }
        let n = scene.programs.ask(&card.device, pool, &scene.trust, Some(&|name: &str| crate::watch::texts(&p, name)));
        open::waited(scene, pool).map_err(|e| format!("{name}: {e}"))?;
        println!("{name}: {n} programs of its own");
        painted(flown, scene)?;
        one(flown, scene, &name)?;
    }
    scene.programs.ask(&card.device, pool, &scene.trust, Some(&built));
    open::waited(scene, pool)?;
    painted(flown, scene)?;
    one(flown, scene, "built-again")
}
