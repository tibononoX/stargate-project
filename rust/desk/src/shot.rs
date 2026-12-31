//! A world of ours, whole, without a window: drawn once, timed, or flown over.
use std::path::Path;

use base::bytemuck;
use base::jobs::{Need, Pool, State};
use web_time::Instant;
use world::moment::Crowns;

use crate::card::Card;
use crate::flown::Flown;
use crate::reports::Reports;
use crate::told::Told;
use crate::{bench, open, tour};

/// `--warm`: the world opened as the game opens it, without a window, for what that leaves behind: its shaders compiled, by us and by the card's driver
/// (which keeps them by the program's file name), what takes its rules long kept (`stood.rs`). By the pool's own threads alone, and not all hands: one may
/// be at the computer.
pub fn warmed(t: &Told, root: &Path, reports: &Reports) -> Result<(), String> {
    let from = std::time::Instant::now();
    let (pool, card) = (Pool::for_this_computer(), Card::new(t.by)?);
    reports.card(&card);
    let which = t.world.ok_or("no world")?;
    let start = crate::start::From { cache: Some(crate::files::cache(root)), ..t.from.clone() };
    let window = (t.size.unwrap_or([1600, 900]), wgpu::TextureFormat::Bgra8Unorm);
    let (mut flown, mut scene) = Flown::new(&card, &pool, which, &start, window, open::trust(&card, t.by, &crate::files::cache(root)))?;
    flown.look_from_high(!t.old_look, &card, &scene);
    flown.settle_anew(&pool);
    pool.all_hands(false);
    while flown.loading().is_some() {
        flown.frame(&card, &pool, &mut scene, 1.0 / 60.0)?;
    }
    open::whole(&mut scene, &pool)?;
    println!("warm in {:.1} s: the next start finds its shaders and its world's slow parts made", from.elapsed().as_secs_f64());
    Ok(())
}

/// As it is told; its colours as `format` has them. Seen in a window meanwhile, if the owner asks for it (`shown.rs`).
pub fn whole(t: &Told, root: &Path, format: wgpu::TextureFormat, reports: &Reports, began: Instant) -> Result<(), String> {
    let card = Card::new(t.by)?;
    let done = drawn(&card, t, root, format, (reports, began));
    crate::shown::ends(&card);
    done
}
fn drawn(card: &Card, t: &Told, root: &Path, format: wgpu::TextureFormat, (reports, began): (&Reports, Instant)) -> Result<(), String> {
    let pool = Pool::for_this_computer();
    println!("{}", card.name);
    reports.card(card);
    crate::shown::begins(card);
    let which = t.world.ok_or("no world")?;
    let window = (t.size.unwrap_or([2560, 1440]), format);
    let start = crate::start::From { cache: Some(crate::files::cache(root)), ..t.from.clone() };
    let (mut flown, mut scene) = Flown::new(card, &pool, which, &start, window, open::trust(card, t.by, &crate::files::cache(root)))?;
    flown.load.before("its card", began);
    if let Some(name) = &t.weigh { return crate::weigh::weighed(card, &pool, &mut scene, name) }
    if let Some(view) = &t.crowns {
        let data = std::fs::read(root.join("worlds").join(view).join("card/frame.bin")).map_err(|e| format!("{view}: {e}"))?;
        let f = bytemuck::try_pod_read_unaligned(&data).map_err(|_| format!("{view}: laid out for other shaders: node tools/today/cards.mjs"))?;
        flown.over.light.crowns = Some(Crowns(Box::new(f)));
        flown.crowns_told = true;
    }
    (flown.bare, flown.kit, flown.before_air, flown.creepers) = (t.bare, crate::torch::in_hand(t.torch), t.before_air, t.creepers);
    flown.look_from_high(!t.old_look, card, &scene);
    flown.tint_levels(t.levels);
    (flown.over.suns.reach, flown.over.light.still) = (t.sunmap, t.lights);
    t.quality.iter().for_each(|l| crate::screened::drawn_at(&mut flown, *l));
    if t.drawn.is_some() {
        flown.drawn_at(t.drawn);
    }
    scene.smoothing().edges = t.edges.unwrap_or_default();
    scene.much_told(t.glow, t.squeeze);
    reports.watch(&mut scene);
    flown.settled(card, &pool, &mut scene)?;
    if let Some(file) = &t.play {
        flown.play(&std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?);
        flown.settled(card, &pool, &mut scene)?;
    }
    reports.at(&flown);
    reports.black.say(format_args!("its world drawn, {:.0} m up", flown.high()));
    match t.fault.as_deref() {
        Some("main") => panic!("a fault made on purpose"),
        Some("pool") => {
            let mut job = pool.ask(Need::Ahead, |_| panic!("a fault made on purpose, in a job"));
            while matches!(job.take(), State::<()>::Waiting) {
                std::thread::yield_now();
            }
        }
        Some("card") => {
            card.lose();
            return Err("the card was lost and did not come back".into());
        }
        _ => {}
    }
    #[cfg(feature = "watch")]
    if let Some(folder) = t.tries.as_ref().filter(|_| t.views.is_none()) {
        return crate::tries::gone_through(card, &pool, (&mut flown, &mut scene), Path::new(folder), (t.time, t.shot.as_deref(), None));
    }
    if let Some(n) = t.time.filter(|_| t.views.is_none()) {
        println!("{}\n{}", bench::timed(card, &mut scene, n)?.told(), flown.over.land.told());
    }
    if let Some(level) = t.level {
        print!("{}", tour::level(card, &pool, &mut flown, &mut scene, level)?);
        return Ok(());
    }
    if let Some(s) = t.tour {
        println!("{}", tour::flown(card, &pool, &mut flown, &mut scene, s, t.shot.as_deref().map(|to| (to, 8)))?);
        return Ok(());
    }
    // (The flights over the place `--at` names, its ground as it was read standing there; else by the gate.)
    let over = if t.from.on.is_some() { crate::pops::Over::there(flown.at.up, flown.over.under.high, flown.over.radius()) } else { crate::pops::Over::GATE };
    if t.from.on.is_some() && (t.pops.is_some() || t.pops_finer.is_some() || t.scales.is_some() || t.reference.is_some()) {
        println!("flown over {:?}, its ground {:.0} m over the gate's", t.from.on.unwrap_or_default(), over.ground);
    }
    if let Some(heights) = &t.scales {
        println!("{}", crate::scales::measured(card, &pool, (&mut flown, over), &mut scene, heights, t.shot.as_deref())?);
        return Ok(());
    }
    if let Some(list) = &t.views {
        let text = std::fs::read_to_string(list).map_err(|e| format!("{list}: {e}"))?;
        let to = t.shot.as_deref().ok_or("--views: with --shot, what its pictures are named")?;
        return crate::views::seen(card, &pool, &mut flown, &mut scene, &crate::views::listed(&text)?, &crate::views::Asks { to, time: t.time, alike: t.alike, tries: t.tries.as_deref().map(Path::new) });
    }
    if let Some(heights) = &t.reference {
        println!("{}", crate::reference::measured(card, &pool, (&mut flown, over), &mut scene, heights, (t.shot.as_deref(), t.again))?);
        return Ok(());
    }
    if let Some(n) = t.pops_finer {
        println!("{}", crate::pops::finer(card, &pool, (&mut flown, over), &mut scene, n, t.shot.as_deref())?);
        return Ok(());
    }
    if let Some(s) = t.pops {
        let (pops, said) = crate::pops::flown(card, &pool, (&mut flown, over), &mut scene, s, (t.shot.as_deref(), &t.pops_see))?;
        println!("{}{said}", crate::pops::told(&pops));
        return Ok(());
    }
    if let Some(to) = &t.rings {
        for ring in 0..draw::rings::RINGS as u32 {
            std::fs::write(format!("{to}-{ring}.rgba"), scene.kept_ground(&card.device, &card.queue, ring, 0)?).map_err(|e| format!("{to}: {e}"))?;
        }
    }
    if let Some(to) = &t.shot {
        std::fs::write(to, bench::picture(card, &mut scene)?).map_err(|e| format!("{to}: {e}"))?;
        // (What it was told, for tools/today/told.mjs.)
        std::fs::write(format!("{to}.frame"), bytemuck::bytes_of(&*flown.moment.frame)).map_err(|e| e.to_string())?;
    }
    Ok(())
}
