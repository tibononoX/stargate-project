//! A flight that tells pops (plan, part 11): always the same, straight down from 3,000 km to standing over a place by the gate (or over the
//! place `--at` names) and back up,
//! each frame drawn once all it waits for is there, and compared with the frame before, part by part of the picture: where a part changes
//! many times more than it had been changing and than it goes on changing, something has popped (what sweeps by goes on); it has a moment, a
//! height and a place in the picture. And the second measure: down the same flight, at a few heights, the view against the same drawn with its
//! land twice as fine: what it lacks there (what goes or comes slowly, over many frames, the first does not see).
use base::jobs::Pool;
use draw::scene::Scene;
use draw::writes::Writes;
use rules::light::V3;
use world::moment::{At, Chart};
use world::pieces::Detail;

use crate::bench;
use crate::card::Card;
use crate::flown::Flown;

const BEAT: f64 = 1.0 / 60.0;
/// From so high to so low, m; over a place so far from the gate on its chart, m.
const HIGH: [f64; 2] = [3.0e6, 3.0];
const OVER: [f64; 2] = [40.0, 260.0];
/// Where a flight is flown: over a place on the gate's chart, m, east and south of it; and how high its ground is over the gate's, m (what
/// the flight's heights are over).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Over {
    pub flat: [f64; 2],
    pub ground: f64,
}
impl Over {
    /// By the gate, as the flight has always been.
    pub const GATE: Over = Over { flat: OVER, ground: 0.0 };
    /// Over the place one is at (`--at`), the way to it, as its ground is there (over the gate's, m).
    pub fn there(way: V3, ground: f64, radius: f64) -> Over {
        Over { flat: Chart::default().flat(way, radius), ground }
    }
}
/// The picture's parts, across and down.
const PARTS: [usize; 2] = [16, 9];
/// A part pops when it changes so many times more than the middle of its last frames' changes, and by so much more (of 255).
const TIMES: f64 = 3.0;
const MORE: f64 = 1.5;
const LAST: usize = 12;
/// A point has changed much past so much of 255; a part all of whose points did counts as so much.
const MUCH: u8 = 32;
const SHARP: f64 = 400.0;
/// The second measure: its land so many times as fine; frames drawn over it, all it waits for there, before its picture is taken (the edges
/// smoothed over frames settle on it); a part lacks much past so much of 255.
const FINER: f64 = 2.0;
const SETTLED: usize = 8;
const LACKS: f64 = 6.0;

/// A pop: the frame, the seconds in, how high, m; how many parts popped, the worst of them (across, down) and by how much it changed (of 255)
/// where it had been changing so much.
pub struct Pop {
    pub frame: usize,
    pub at: f64,
    pub high: f64,
    pub parts: usize,
    pub worst: [usize; 2],
    pub by: f64,
    pub had: f64,
}
/// Where the eye is so far through the flight (0 to 1: down in its first half, up again in its second); or, `along` so high, m, level over
/// the land, looking ahead and a little down, a tenth of its height a second for so many seconds.
/// Over `o`, on a world of so many metres' radius.
fn eye(o: Over, radius: f64, through: f64, along: Option<(f64, f64)>) -> At {
    let flat = o.flat;
    if let Some((high, seconds)) = along {
        return At::on_chart(&Chart::default(), [flat[0], flat[1] - 0.1 * high * seconds * through], o.ground + high, 0.0, 0.35, radius);
    }
    let u = 1.0 - (2.0 * through - 1.0).abs();
    let high = (HIGH[0].ln() + (HIGH[1].ln() - HIGH[0].ln()) * u).exp();
    At::on_chart(&Chart::default(), flat, o.ground + high, 0.4, 1.4 - 1.25 * u * u, radius)
}
/// How much each part of a picture differs from the one before: the mean of its colours' change, of 255; and, times `SHARP`, the share of its
/// points one of whose colours changed by more than `MUCH` (a small thing that comes or goes changes few points, but much): the greater.
fn parts(now: &[u8], was: &[u8], [wide, tall]: [usize; 2]) -> Vec<f64> {
    let (w, h) = (wide / PARTS[0], tall / PARTS[1]);
    let mut out = vec![0.0; PARTS[0] * PARTS[1]];
    for (k, sum) in out.iter_mut().enumerate() {
        let (px, py) = (k % PARTS[0] * w, k / PARTS[0] * h);
        let (mut all, mut much) = (0u64, 0u64);
        for y in py..py + h {
            let row = (y * wide + px) * 4;
            for (a, b) in now[row..row + w * 4].chunks_exact(4).zip(was[row..row + w * 4].chunks_exact(4)) {
                let by = [a[0].abs_diff(b[0]), a[1].abs_diff(b[1]), a[2].abs_diff(b[2])];
                all += by.iter().map(|v| u64::from(*v)).sum::<u64>();
                much += u64::from(by.iter().any(|v| *v > MUCH));
            }
        }
        *sum = (all as f64 / (w * h * 3) as f64).max(SHARP * much as f64 / (w * h) as f64);
    }
    out
}
/// So many seconds of it down, and as many up. `seen`: where the pictures before and after its worst pops go, by their frame.
/// `along`: level so high over the gate's ground instead, for so many seconds.
/// `see`: the frames whose pictures, before and after, are written whatever they hold (a list's, flown again). `o`: over where.
pub fn flown(card: &Card, pool: &Pool, (f, o): (&mut Flown, Over), scene: &mut Scene, (seconds, along): (f64, Option<f64>), (seen, see): (Option<&str>, &[usize])) -> Result<(Vec<Pop>, String), String> {
    let frames = (if along.is_some() { 1.0 } else { 2.0 } * seconds / BEAT) as usize;
    let size = scene.size().map(|v| v as usize);
    let (mut was, mut all, mut highs): (Vec<u8>, Vec<Vec<f64>>, Vec<f64>) = (Vec::new(), Vec::new(), Vec::new());
    let (mut kept, mut unsettled): (Vec<(usize, Vec<u8>, Vec<u8>)>, usize) = (Vec::new(), 0);
    for k in 0..frames {
        f.at = eye(o, f.over.radius(), k as f64 / frames as f64, along.map(|high| (high, seconds)));
        f.over.follow(&mut f.at);
        // (Drawn once all it waits for is there: what pops then is no late piece, but one thing becoming another.)
        unsettled += usize::from(!drawn(card, pool, f, scene, (BEAT, 2, 40))?);
        let now = bench::seen(card, scene)?;
        if !was.is_empty() {
            let changed = parts(&now, &was, size);
            // (What may be one, by the frames before it alone: its pictures kept till the frames after it have said.)
            let before = |p: usize| middle(all.iter().rev().take(LAST).map(|l: &Vec<f64>| l[p]));
            let may = all.len() >= LAST && changed.iter().enumerate().any(|(p, by)| *by > TIMES * before(p) + MORE.max(6.0));
            if see.contains(&k) {
                for (name, bytes) in [(format!("{}-{k}-before.rgba", seen.unwrap_or("pop")), &was), (format!("{}-{k}-after.rgba", seen.unwrap_or("pop")), &now)] {
                    std::fs::write(&name, bytes).map_err(|e| format!("{name}: {e}"))?;
                }
            } else if may && see.is_empty() && kept.len() < 96 {
                kept.push((k, was, now.clone()));
            }
            all.push(changed);
            highs.push(f.high());
        }
        was = now;
    }
    // A part pops where it changes many times more than it had been changing, and than it goes on changing: what sweeps by goes on.
    let (mut pops, mut written) = (Vec::new(), 0usize);
    for k in LAST..all.len().saturating_sub(LAST) {
        let mut pop: Option<Pop> = None;
        for (p, by) in all[k].iter().enumerate() {
            let had = middle(all[k - LAST..k].iter().map(|l| l[p])).max(middle(all[k + 1..=k + LAST].iter().map(|l| l[p])));
            if *by > TIMES * had + MORE {
                let one = pop.get_or_insert(Pop { frame: k + 1, at: (k + 1) as f64 * BEAT, high: highs[k], parts: 0, worst: [0; 2], by: 0.0, had: 0.0 });
                one.parts += 1;
                if *by - had > one.by - one.had {
                    (one.worst, one.by, one.had) = ([p % PARTS[0], p / PARTS[0]], *by, had);
                }
            }
        }
        let Some(pop) = pop else { continue };
        if let Some((to, (_, was, now))) = seen.zip(kept.iter().find(|c| c.0 == pop.frame)).filter(|_| written < 24 && pop.by > 6.0) {
            for (name, bytes) in [(format!("{to}-{}-before.rgba", pop.frame), was), (format!("{to}-{}-after.rgba", pop.frame), now)] {
                std::fs::write(&name, bytes).map_err(|e| format!("{name}: {e}"))?;
            }
            written += 1;
        }
        pops.push(pop);
    }
    let said = format!("{frames} frames, {} by {}: {} with a pop, {} parts in all; {unsettled} drawn before all was there", size[0], size[1], pops.len(), pops.iter().map(|p| p.parts).sum::<usize>());
    let afar = &f.over.land.afar;
    let took = scene.afar_took().map_or(String::new(), |t| format!(", its bakes {:.2} ms at most a beat on the card, {:.0} ms in all over {} beats timed (the land's own work before them in those beats {:.2} ms at most, {:.0} in all)", t.most, t.all, t.beats, t.land_most, t.land_all));
    let said = format!("{said}; the land baked for afar: at most {} pages wanted at once, {} held at the end{took}", afar.most, afar.pages());
    Ok((pops, said))
}
/// Beats drawn, the first `beat` s on and the others none, till all it waits for has been there for `calm` of them, or `most` are drawn: whether it was.
pub(crate) fn drawn(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene, (beat, calm, most): (f64, usize, usize)) -> Result<bool, String> {
    let mut still = 0;
    for n in 0..most {
        let mut encoder = card.device.create_command_encoder(&Default::default());
        let there = f.beat(card, pool, scene, &mut encoder, if n == 0 { beat } else { 0.0 })?;
        if there {
            scene.draw(&card.queue, &mut encoder, None, None);
        }
        card.queue.send(encoder.finish());
        f.sent(scene);
        card.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        if there {
            crate::shown::frame(card, scene);
        }
        let waits = !there || f.made.waits() || f.over.land.waiting() > 0 || f.over.land.afar.waits() || (!f.bare && f.forest.waits_afield());
        still = if waits { 0 } else { still + 1 };
        if still >= calm {
            return Ok(true);
        }
        if waits {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
    Ok(false)
}
/// The second measure, at so many heights down the flight (as far apart each as the flight's own steps): the view as it is drawn, and again with its
/// land `FINER` times as fine (its pieces; its map's levels asked for from as many times as high), part by part. A line a height: how much it lacks
/// on the whole and in its worst part (of 255), how many of its parts lack much. `seen`: where the pictures of a height that lacks much go.
/// `o`: over where.
pub fn finer(card: &Card, pool: &Pool, (f, o): (&mut Flown, Over), scene: &mut Scene, heights: usize, seen: Option<&str>) -> Result<String, String> {
    let size = scene.size().map(|v| v as usize);
    let was = f.detail();
    let fine = Detail { k: was.k * FINER, finest: was.finest * FINER, ..was };
    let mut out = format!("the land {FINER} times as fine, {} by {}:\n", size[0], size[1]);
    let mut lacking = 0;
    for k in 0..heights {
        f.at = eye(o, f.over.radius(), 0.5 * k as f64 / heights.max(2).saturating_sub(1) as f64, None);
        f.over.follow(&mut f.at);
        let mut both = Vec::new();
        for (finer, detail) in [(1.0, was), (FINER, fine)] {
            f.finer = finer;
            f.detailed(detail);
            let settled = drawn(card, pool, f, scene, (0.0, SETTLED, 400))?;
            both.push((bench::seen(card, scene)?, settled));
        }
        f.finer = 1.0;
        f.detailed(was);
        let lacks = parts(&both[0].0, &both[1].0, size);
        let worst = (0..lacks.len()).max_by(|a, b| lacks[*a].total_cmp(&lacks[*b])).unwrap_or(0);
        let much = lacks.iter().filter(|v| **v > LACKS).count();
        let high = f.high();
        let high = if high < 1000.0 { format!("{high:.0} m") } else { format!("{:.1} km", high / 1000.0) };
        let unsettled = if both.iter().all(|b| b.1) { "" } else { ", drawn before all was there" };
        out += &format!("{high:>10}: {:5.2} in its middle part, the worst part at {},{} by {:5.1}; {much:3} parts lack much{unsettled}\n", middle(lacks.iter().copied()), worst % PARTS[0], worst / PARTS[0], lacks[worst]);
        if let Some(to) = seen.filter(|_| much > 0) {
            for (name, bytes) in [(format!("{to}-{k}-as-drawn.rgba"), &both[0].0), (format!("{to}-{k}-finer.rgba"), &both[1].0)] {
                std::fs::write(&name, bytes).map_err(|e| format!("{name}: {e}"))?;
            }
        }
        lacking += usize::from(much > 0);
    }
    Ok(out + &format!("{lacking} heights of {heights} lack much somewhere"))
}
/// The middle one of some numbers.
fn middle(of: impl Iterator<Item = f64>) -> f64 {
    let mut all: Vec<f64> = of.collect();
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or(0.0)
}
/// The pops, a line each, and how many by how high.
pub fn told(pops: &[Pop]) -> String {
    let mut out = String::new();
    for p in pops {
        let high = if p.high < 1000.0 { format!("{:.0} m", p.high) } else { format!("{:.1} km", p.high / 1000.0) };
        out += &format!("frame {:5} {:6.2} s {high:>10}: {:3} parts, the worst at {},{} by {:.1} of 255 (it had been changing by {:.2})\n", p.frame, p.at, p.parts, p.worst[0], p.worst[1], p.by, p.had);
    }
    for (name, from, to) in [("over 300 km", 3e5, f64::INFINITY), ("30 to 300 km", 3e4, 3e5), ("3 to 30 km", 3e3, 3e4), ("300 m to 3 km", 300.0, 3e3), ("under 300 m", 0.0, 300.0)] {
        let these: Vec<&Pop> = pops.iter().filter(|p| p.high >= from && p.high < to).collect();
        out += &format!("{name}: {} frames with a pop, {} parts, the worst by {:.1}\n", these.len(), these.iter().map(|p| p.parts).sum::<usize>(), these.iter().map(|p| p.by).fold(0.0, f64::max));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Over a place told, every eye of the flight is straight over it, as high over its ground as over the gate's: by the gate, as it was.
    #[test]
    fn the_flight_is_flown_over_the_place_told() {
        let r = 7.0e6;
        let way = Chart::default().way([-1.9e6, 3.1e6], r);
        let (o, gate) = (Over::there(way, 412.0, r), Over::GATE);
        for k in 0..=20 {
            let through = f64::from(k) / 20.0;
            let [a, b] = [eye(o, r, through, None), eye(gate, r, through, None)];
            assert!((0..3).all(|i| (a.up[i] - way[i]).abs() < 1e-9) && (a.y - 412.0 - b.y).abs() < 1e-6 && a.pitch == b.pitch && a.yaw == b.yaw, "{a:?} {b:?}");
            let u = 1.0 - (2.0 * through - 1.0).abs();
            let high = (HIGH[0].ln() + (HIGH[1].ln() - HIGH[0].ln()) * u).exp();
            assert_eq!(b, At::on_chart(&Chart::default(), OVER, high, 0.4, 1.4 - 1.25 * u * u, r));
        }
        let level = eye(o, r, 0.5, Some((2000.0, 30.0)));
        assert!((level.y - 2412.0).abs() < 1e-6 && (Chart::default().flat(level.up, r)[1] - (o.flat[1] - 3000.0)).abs() < 1e-3);
    }
}
