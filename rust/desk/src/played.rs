//! The world's frame, one door for the game's window and the Ascended Editor (`rust/ascended`), so that a step the game adds is the editor's
//! at once: play told what is held, the reports and the grounds told where one is, the world's beat, its parts timed, then the worlds' grounds
//! made as the map and the sky ask. The holder draws the scene after it, onto a screen or into its picture only (`Scene::draw`), and calls
//! `Flown::sent` once it is sent. A lost card is met by the holder first (it makes another card and calls `Flown::again`).
use base::jobs::Pool;
use base::profile::{Lane, Profiler};
use draw::scene::Scene;

use crate::card::Card;
use crate::controls::Held;
use crate::flown::Flown;
use crate::fly::Fly;
use crate::reports::Reports;
use crate::skyward::Skyward;

/// What a frame is drawn with: the card, the pool, the reports, the profiler.
pub struct With<'a> {
    pub card: &'a Card,
    pub pool: &'a Pool,
    pub reports: &'a Reports,
    pub profiler: &'a Profiler,
}

/// The world's beat into `encoder`, for a view `width` px across (the window's, or the editor's view): `fly`'s keys and hands, `held` as the
/// holder filled it (its pads, its mouse, the map open), `grounds` the worlds' grounds kept on the card. Whether the scene has what it needs to
/// be drawn.
pub fn beat(
    f: &mut Flown,
    scene: &mut Scene,
    (fly, held, grounds): (&Fly, &mut Held, &mut Skyward),
    w: With<'_>,
    encoder: &mut wgpu::CommandEncoder,
    width: u32,
) -> Result<bool, String> {
    let With { card, pool, reports, profiler } = w;
    let since = f.since();
    // (The keys down as play names them; the mouse as far as it moved.)
    held.keys.clear();
    held.keys.extend(fly.held.iter().filter_map(|k| crate::controls::named(*k)));
    held.keys.sort_unstable_by_key(|k| *k.code().as_bytes().first().unwrap_or(&0));
    (held.looking, held.wide) = (fly.looking, (width, f64::from(f.own_wide())));
    let beat = profiler.span(Lane::Frame, &"play's beat");
    f.held(held, &fly.hands(), f64::from(fly.speed), since);
    drop(beat);
    let told = profiler.span(Lane::Frame, &"the reports, the grounds told");
    reports.at(f);
    grounds.tell(f);
    drop(told);
    let beat = profiler.span(Lane::Frame, &"the world's beat");
    let there = f.beat(card, pool, scene, encoder, since);
    drop(beat);
    // (Its parts, timed as it went.)
    for (name, at, took) in f.parts.drain(..) {
        profiler.note(name, Lane::Frame, profiler.now().saturating_sub(at.elapsed().as_nanos() as u64), took.as_nanos() as u64);
    }
    let there = there?;
    // (The worlds' grounds: the sky's places filled as its moment told them, then what the map and the sky ask for made.)
    let _grounds = profiler.span(Lane::Frame, &"the worlds' grounds");
    grounds.map = held.map;
    grounds.beat((&card.device, &card.queue, encoder), pool, scene, f, width)?;
    Ok(there)
}
