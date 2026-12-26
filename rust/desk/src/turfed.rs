//! The grass near the eye: the patches of ground round it (`world::turf`) made as they come within reach, a few a beat, the nearest first, and kept;
//! each beat those in view told to the card by bands (to 11 m the blades bend; to 20 m, to 32 m, plain ones), whose tufts' numbers the card then
//! works out. Today's `camera/turf.ts` `Turf`.

use std::time::Duration;
use web_time::Instant;

use base::stream::Stream;
use draw::grass::{MANY, TUFTS, WHOLE};
use draw::scene::Scene;
use world::moment::Chart;
use world::turf::{NUMBERS, PATCH, Turf, grows};
use world::worlds::{Placed, Squares};

use crate::card::Card;
use crate::loading::Haste;
use crate::sight::Sight;

/// How far blades are drawn, m: farther, cards of painted tufts. How far each band goes; a tuft's blades.
const REACH: f64 = 32.0;
const BANDS: [f64; MANY] = [11.0, 20.0, REACH];
const BLADES: usize = 6;
/// So many of a patch's tufts worked out in a band: those that show where it begins, and those half grown past them (`grass/tuft.wgsl`).
fn each(band: usize) -> u32 {
    let from = if band == 0 { 0.0 } else { BANDS[band - 1] };
    (TUFTS as f64 * (1.12 * WHOLE / from).min(1.0)).ceil() as u32
}
/// How long its patches may take to make a beat, the nearest first: those not made yet are not drawn.
const PATCHES_TIME: Duration = Duration::from_millis(3);
/// Over so high (m), those out of the view are made after those in it, in no more time than this: flown fast over the land, every frame made those under
/// one, never seen, for as long as it may, and those ahead came late (2026-12-25).
pub(crate) const ALOFT: f64 = 40.0;
const REST: Duration = Duration::from_micros(500);
/// And not at all while the eye goes farther than this in a beat, m: they are left behind before anyone looks at them, and were still a tenth of a frame's work
/// (2026-12-26). Hovering they are: what is in the view is guessed by the ground under the eye, and a cliff's edge beside one is higher.
const SLOW: f64 = 0.5;
/// So many patches kept at the most.
const KEPT: usize = 4000;
/// From how high no blade is seen, m.
const HIGH: f64 = 750.0;

/// A patch's tufts: where each stands in it, its turn, its order among them (today's `tufts`, `seededRandom(5151, 3)`).
// (A turn as today's text has it: 6.283, not the whole of it.)
#[allow(clippy::approx_constant)]
fn table() -> Vec<f32> {
    let mut random = Stream::new(5151, 3);
    (0..TUFTS).flat_map(|t| [random.share() * PATCH, random.share() * PATCH, random.share() * 6.283, t as f64 / TUFTS as f64]).map(|v| v as f32).collect()
}
/// A tuft's blades round it: bent ones (`fine`) or plain, each its corners: where its blade stands and how it is turned; which side, how far up;
/// which blade, its chance. A bent one's last triangle's foot marked, its up + 1: a seed stem's head (today's `blades`).
#[allow(clippy::approx_constant)]
fn blades(fine: bool) -> Vec<f32> {
    let mut random = Stream::new(5152, 3);
    let mut out = Vec::new();
    for b in 0..BLADES {
        let (bx, bz, turn, chance) = (0.11 * (random.share() - 0.5), 0.11 * (random.share() - 0.5), random.share() * 6.283, random.share());
        let bent: &[(f64, f64)] = &[(-1.0, 0.0), (1.0, 0.0), (-1.0, 0.55), (1.0, 0.0), (1.0, 0.55), (-1.0, 0.55), (-1.0, 1.55), (1.0, 1.55), (0.0, 1.0)];
        let plain: &[(f64, f64)] = &[(-1.15, 0.0), (1.15, 0.0), (0.0, 1.0)];
        for (side, up) in if fine { bent } else { plain } {
            out.extend([bx, bz, turn, *side, *up, b as f64 / BLADES as f64, chance].map(|v| v as f32));
        }
    }
    out
}

pub struct Turfed {
    /// None drawn whatever the place (the Ascended Editor's Nature Viewer, its grass's box unticked).
    pub off: bool,
    turf: Turf,
    patches: base::quick::QuickMap<(i32, i32), [f32; NUMBERS]>,
    chart: Option<Chart>,
    /// Where the eye was a beat ago; whether some out of the view were left unmade, it going fast.
    was: Option<[f64; 3]>,
    left: bool,
    /// Those to be made: whether after the others (out of the view), how far they are; each band's patches in view; all of them, band after band, as the card is told.
    wanted: Vec<(bool, f64, i32, i32)>,
    lists: [Vec<f32>; MANY],
    told: Vec<f32>,
}
impl Turfed {
    pub fn new(p: &Placed) -> Turfed {
        let room = || Vec::with_capacity(512 * NUMBERS);
        Turfed { off: false, turf: Turf::new(p.mapped.map.size), patches: base::quick::QuickMap::with_capacity_and_hasher(KEPT + 4, Default::default()), chart: None, was: None, left: false, wanted: Vec::with_capacity(1024), lists: [room(), room(), room()], told: Vec::with_capacity(1536 * NUMBERS) }
    }
    /// A beat: `chart`, the grass's own, its patches laid on it, and `by`, how far they are moved onto the chart now (world::moment `Under::grass`);
    /// `eye`, where it is on the chart now (x, its height, z); `high`, how high it is over its ground, m; `sight`: whether the eye sees a ball of the
    /// chart now; `haste`: how long it may be at its patches.
    pub fn beat(&mut self, (card, scene): (&Card, &mut Scene), (p, squares): (&Placed, &Squares), ((chart, by), eye, high): ((&Chart, [f64; 2]), [f64; 3], f64), sight: &Sight, haste: Haste) {
        let eye = [eye[0] - by[0], eye[1], eye[2] - by[1]];
        if !scene.grass.given() {
            scene.grass_given(&card.device, &card.queue, [&blades(true), &blades(false)], &table());
        }
        if self.chart != Some(*chart) {
            (self.chart, _) = (Some(*chart), self.patches.clear());
        }
        let slow = self.was.is_none_or(|w| base::sums::length::<3>(core::array::from_fn(|k| eye[k] - w[k])) < SLOW);
        (self.was, self.left) = (Some(eye), false);
        self.wanted.clear();
        for l in &mut self.lists {
            l.clear();
        }
        // (None on a world where no plant grows, nor from so high.)
        if !self.off && high < HIGH && p.numbers.kit_.y <= 0.5 {
            let to = |v: f64| (v / PATCH).floor() as i32;
            for i in to(eye[0] - REACH)..=to(eye[0] + REACH) {
                for j in to(eye[2] - REACH)..=to(eye[2] + REACH) {
                    let middle = [(f64::from(i) + 0.5) * PATCH, (f64::from(j) + 0.5) * PATCH];
                    let off = ((middle[0] - eye[0]).powi(2) + (middle[1] - eye[2]).powi(2)).sqrt();
                    if off > REACH {
                        continue;
                    }
                    match self.patches.get(&(i, j)) {
                        Some(patch) => show(&mut self.lists, patch, (middle, by), off, sight),
                        None => {
                            let first = high < ALOFT || sight.may_see([middle[0] + by[0], middle[1] + by[1]], eye[1] - high, off, PATCH);
                            if first || slow {
                                self.wanted.push((!first, off, i, j));
                            } else {
                                self.left = true;
                            }
                        }
                    }
                }
            }
        }
        self.wanted.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let (began, may, rest) = (Instant::now(), haste.may_take(PATCHES_TIME), haste.may_take(REST));
        for (after, off, i, j) in self.wanted.iter().copied() {
            if after && began.elapsed() > rest {
                break;
            }
            let Some(patch) = self.turf.patch(p, chart, squares, (i, j)) else { continue };
            if self.patches.len() >= KEPT {
                self.patches.clear();
            }
            self.patches.insert((i, j), patch);
            show(&mut self.lists, &patch, ([(f64::from(i) + 0.5) * PATCH, (f64::from(j) + 0.5) * PATCH], by), off, sight);
            if began.elapsed() > may {
                break;
            }
        }
        self.told.clear();
        for l in &self.lists {
            self.told.extend_from_slice(l);
        }
        let bands = [0, 1, 2].map(|k| ((self.lists[k].len() / NUMBERS) as u32, each(k)));
        scene.grass_told(&card.queue, &self.told, bands);
    }
    /// Whether some patches within reach are still to be made.
    pub fn waits(&self) -> bool {
        self.left || self.wanted.iter().any(|w| !self.patches.contains_key(&(w.2, w.3)))
    }
}
/// A patch in view on which grass grows, into its band's list: by how far its middle is. Its middle, and its corner as the card is told it, moved onto the chart now by `by`.
fn show(lists: &mut [Vec<f32>; MANY], patch: &[f32; NUMBERS], (middle, by): ([f64; 2], [f64; 2]), off: f64, sight: &Sight) {
    if !grows(patch) || !sight.shows([middle[0] + by[0], f64::from(patch[3]), middle[1] + by[1]], 4.2) {
        return;
    }
    if let Some(band) = (0..MANY).find(|b| off - 0.7 * PATCH <= BANDS[*b]) {
        let at = lists[band].len();
        lists[band].extend_from_slice(patch);
        lists[band][at] = (f64::from(patch[0]) + by[0]) as f32;
        lists[band][at + 1] = (f64::from(patch[1]) + by[1]) as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use draw::grass::ROOM;

    #[test]
    fn every_tuft_shown_is_worked_out_and_all_round_the_eye_there_is_room_for_them() {
        let text = include_str!("../../draw/shaders/grass/tuft.wgsl");
        assert!(text.contains(&format!("let share_: f32 = clamp({WHOLE:.1} / off, ")), "the shader thins them from another distance");
        assert!(text.contains("smoothstep(0.0, 0.12, 1.12 - order / share_)"), "and by another rule");
        assert_eq!(each(0), TUFTS as u32);
        // (A patch is in the band its nearest corner is in: every patch that touches it, all round.)
        let wide = |r: f64| std::f64::consts::PI * (r + 0.7 * PATCH).powi(2) / PATCH.powi(2);
        let all: f64 = (0..MANY).map(|k| (wide(BANDS[k]) - if k == 0 { 0.0 } else { wide(BANDS[k - 1]) }) * f64::from(each(k))).sum();
        assert!(all < 0.95 * ROOM as f64, "{all:.0} tufts of {ROOM}");
    }
}
