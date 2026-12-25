//! What the jumper's HUD lays on the land itself (rust/docs/systems/marks-on-the-land.md; docs/rust-plan/16-flying-better/07-on-the-land.md): hovering low, its
//! own outline on the ground, where it will be in a second, and the clear place its display shows (`displays/clear.rs`); as the eye lacks light, the ridges;
//! as what is under it is called, a sweep. Told the scene in the frame's own eye, from its seats and from outside it alike; the card lays it by the depth
//! the view was drawn with (`draw::onland`). All of it, the outline alone, or none, as the player has it.
use base::sums::smooth;
use draw::onland::{Block, Print as Told};
use draw::scene::Scene;
use sim::ship::{matrix_of, out_of};
use ui::settings::OnLand as Much;
use world::worlds::Which;

use crate::card::Card;
use crate::hud_edge::Mode;
use crate::hud_lens::Lens;

type V = [f64; 3];
/// Its outline is whole under so high over the ground, m, gone at the second; standing on its legs, gone too.
const OUTLINED: [f64; 2] = [50.0, 60.0];
const STANDS: [f64; 2] = [0.05, 0.5];
/// How bright a white sheet on the land is to the eye as it is open now (1: by day): under the first it lacks light wholly, over the second it has enough.
const DARK: [f64; 2] = [0.04, 0.25];
/// The dark's ridges: whole from so high over the ground, m, gone at the first; gone again so high.
const LOW: [f64; 2] = [20.0, 60.0];
const HIGH: [f64; 2] = [12_000.0, 25_000.0];
/// The sweep's light goes out in so long, s (`pass/onland.wgsl`); none sent from higher over the ground, m.
const SWEEPS: f64 = 3.6;
const SENT_UNDER: f64 = 3_000.0;
/// How far round the ground is read for how an outline lies on it, m; the jumper's middle over its feet, half of its room across, up and along, m: across as
/// it flies, its pods out, and as it hovers.
const LEANS: f64 = 3.0;
const MIDDLE: f64 = 1.6;
const HALF: V = [2.4, 1.55, 5.4];
const PODS: f64 = 4.6;
/// The gate's middle over its ground, and how far round it reaches, m.
const GATE: [f64; 2] = [3.3, 4.6];

/// An outline on the ground: its place on the chart and its heading there (a level unit way), its colour, whether the ground refuses it, how strong.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Print {
    pub at: [f64; 2],
    pub ahead: [f64; 2],
    pub colour: [f32; 3],
    pub refused: bool,
    pub strong: f64,
}

/// What is kept from frame to frame: how much of it the player has; the sweep last sent: when, on which world, from
/// where on it (the way out from its middle, and how high over the gate's ground, m): not on a chart, which is laid anew as it flies on.
#[derive(Default)]
pub struct OnLand {
    pub much: Much,
    pub(crate) turned: core::cell::Cell<bool>,
    /// Whether there is any of it to lay where the jumper is, the player having it or not; how many of the dark's ridges and the sweep were laid last.
    any: bool,
    laid: u8,
    sent: Option<(f64, Which, (V, f64))>,
}
impl OnLand {
    /// Its key: all of it, the outline alone, none, and round again.
    pub fn next(&mut self) {
        self.much = match self.much {
            Much::All => Much::Outline,
            Much::Outline => Much::Off,
            Much::Off => Much::All,
        };
        self.turned.set(true);
    }
    /// Where there is any of it to lay, how much of it the player has: for its key's hint.
    pub fn told(&self) -> Option<Much> {
        self.any.then_some(self.much)
    }
    /// Whether the names of rivers and ranges are laid too: never more than two of its marks at once.
    pub fn names(&self) -> bool {
        self.much == Much::All && self.laid < 2
    }
    /// The sweep now: for how long it has gone and from where; none sent, or gone.
    fn sweep(&mut self, now: f64, which: Which) -> Option<(f64, (V, f64))> {
        self.sent = self.sent.filter(|(t, w, _)| (0.0..SWEEPS).contains(&(now - t)) && *w == which);
        self.sent.map(|(t, _, from)| (now - t, from))
    }
}
/// How much the eye lacks light, by how bright a white sheet on the land is to it.
fn lacks(light: [f32; 3]) -> f64 {
    let [r, g, b] = light.map(f64::from);
    1.0 - smooth(DARK[0], DARK[1], 0.2126 * r + 0.7152 * g + 0.0722 * b)
}
/// How much of the dark's ridges is laid, so high over the ground: it fades as the jumper comes down (NASA's cure against staring at the marks), and far up.
fn ridges(high: f64) -> f64 {
    smooth(LOW[0], LOW[1], high) * (1.0 - smooth(HIGH[0], HIGH[1], high))
}
/// How much of its outline is laid, so high over the ground.
fn outlined(high: f64) -> f64 {
    smooth(STANDS[0], STANDS[1], high) * (1.0 - smooth(OUTLINED[0], OUTLINED[1], high))
}
fn four(v: V, w: f64) -> [f32; 4] {
    [v[0] as f32, v[1] as f32, v[2] as f32, w as f32]
}

impl Print {
    /// It as the card is told it, in the eye's frame, so much of it: on the ground as `floor` has it (m over the gate's ground), leaning as it does under it;
    /// none where that is not read yet.
    fn told(&self, lens: &Lens, much: f64, floor: &mut dyn FnMut([f64; 2]) -> Option<f64>) -> Option<Told> {
        let [fx, fz] = self.ahead;
        let right = [-fz, fx];
        let mut at = |a: f64, b: f64| floor([self.at[0] + a * right[0] + b * fx, self.at[1] + a * right[1] + b * fz]);
        let (middle, e) = (at(0.0, 0.0)?, LEANS);
        let rises = [(at(e, 0.0)? - at(-e, 0.0)?) / (2.0 * e), (at(0.0, e)? - at(0.0, -e)?) / (2.0 * e)];
        let place = lens.turned([self.at[0] - lens.eye[0], middle - lens.eye[1], self.at[1] - lens.eye[2]]);
        let [r, g, b] = self.colour;
        let rows = [four(place, self.strong * much), four(lens.turned([right[0], 0.0, right[1]]), rises[0]), four(lens.turned([fx, 0.0, fz]), rises[1])];
        Some([rows[0], rows[1], rows[2], [r, g, b, f32::from(u8::from(self.refused))]])
    }
}

impl crate::flown::Flown {
    /// What lies on the land this frame, from the frame's own eye (its HUD laid already: `asked.rs`), told the scene.
    pub(crate) fn onland_laid(&mut self, card: &Card, scene: &mut Scene) -> Result<(), String> {
        let block = self.onland_now(scene.size());
        // (Its place on the card made as one sits down, never in flight.)
        if (self.seated || block.any()) && !scene.onland_has() {
            scene.onland_put(&card.device)?;
        }
        scene.onland_told(&card.queue, &block);
        Ok(())
    }
    /// All of it as the card is told it; nothing in it with no HUD up, or none of it wanted.
    fn onland_now(&mut self, size: [u32; 2]) -> Block {
        let none = Block { sweep: [0.0, 0.0, 0.0, -1.0], ..Block::default() };
        let (called, fewer) = (core::mem::take(&mut self.hud.displays.swept), core::mem::take(&mut self.hud.displays.fewer));
        if fewer {
            self.hud.onland.next();
        }
        (self.hud.onland.any, self.hud.onland.laid) = (false, 0);
        let lens = self.lens(size);
        let much = self.hud.onland.much;
        let Some(p) = self.ship.as_ref().filter(|_| self.hud.up && !self.hud.hid) else { return none };
        let (b, mode, high) = (&p.flying.ship, p.mode(), p.high.unwrap_or(f64::INFINITY));
        let strong = if mode == Mode::Hover { outlined(high) } else { 0.0 };
        // (A white sheet's: what fog gives back is all that falls.)
        let g = self.moment.frame.u_mistFog;
        let dark = if mode == Mode::Space { 0.0 } else { lacks([g.x, g.y, g.z]) * ridges(high) };
        self.hud.onland.any = strong > 0.0 || dark > 0.05;
        if much == Much::Off {
            return none;
        }
        let (outside, seen) = self.chased.as_ref().map_or((false, 1.0), |c| c.hud());
        let (chart, r, now) = (self.over.under.chart, self.over.radius(), self.when.played / 1000.0);
        let (turn, which) = (matrix_of(b.q), self.over.under.place.mapped.facts.which);
        let own = |v: V| lens.turned(out_of(&turn, v));
        let from_eye = |c: V| lens.turned([c[0] - lens.eye[0], c[1] - lens.eye[1], c[2] - lens.eye[2]]);
        let half = if mode == Mode::Hover { HALF[0] } else { PODS };
        let under = own([0.0, MIDDLE, 0.0]);
        let feet = from_eye(b.at);
        let mut told = Block {
            window: size.map(|s| s as f32),
            per_px: (1.0 / lens.focal) as f32,
            bright: (self.power.up * seen) as f32,
            up: four(lens.turned([0.0, 1.0, 0.0]), 0.0),
            middle: four([0, 1, 2].map(|k| feet[k] + under[k]), f64::from(u8::from(!outside))),
            port: four(own([1.0, 0.0, 0.0]), half),
            top: four(own([0.0, 1.0, 0.0]), HALF[1]),
            nose: four(own([0.0, 0.0, 1.0]), HALF[2]),
            ..none
        };
        let Some(squares) = self.made.squares() else { return none };
        let land = &mut self.over.under;
        let mut floor = |c: [f64; 2]| land.floor(chart.way(c, r), squares);
        // (Its outline, where it may set down.)
        for (t, print) in told.prints.iter_mut().zip(self.hud.displays.under.clear.prints).filter(|_| strong > 0.0) {
            if let Some(rows) = print.and_then(|q| q.told(&lens, strong, &mut floor)) {
                *t = rows;
            }
        }
        if much == Much::Outline || mode == Mode::Space {
            return told;
        }
        // (The ridges, as the eye lacks light.)
        told.up[3] = dark as f32;
        // (The sweep, from the ground under it as it was called.)
        if called && high < SENT_UNDER {
            self.hud.onland.sent = Some((now, which, (chart.way([b.at[0], b.at[2]], r), b.at[1] - high)));
        }
        if let Some((since, (way, ground))) = self.hud.onland.sweep(now, which) {
            let from = chart.flat(way, r);
            told.sweep = four(from_eye([from[0], ground, from[1]]), since);
            let place = &self.over.under.place;
            let gate = chart.flat(place.globe.from_map(place.gate.place.up), r);
            told.gate = four(from_eye([gate[0], GATE[0], gate[1]]), GATE[1]);
        }
        self.hud.onland.laid = u8::from(told.up[3] > 0.0) + u8::from(told.sweep[3] >= 0.0);
        told
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// By day none of the ridges; under a dark sky all; they fade in the last 60 m and far up, where the outline is whole low and gone at 60 m.
    #[test]
    fn it_is_laid_only_where_the_eye_lacks_light_and_low() {
        assert_eq!([lacks([0.8; 3]), lacks([0.3; 3]), lacks([0.01; 3])], [0.0, 0.0, 1.0]);
        assert!(lacks([0.12; 3]) > 0.2 && lacks([0.12; 3]) < 0.8, "dusk: some");
        assert_eq!([ridges(10.0), ridges(200.0), ridges(30_000.0)], [0.0, 1.0, 0.0]);
        assert_eq!([outlined(0.0), outlined(30.0), outlined(61.0), outlined(f64::INFINITY)], [0.0, 1.0, 0.0, 0.0]);
    }

    /// An outline lies on the ground under it, leaning as it does: a corner of its feet put back from what the card is told is on the slope, to the centimetre.
    #[test]
    fn an_outline_lies_on_the_slope_under_it() {
        // (Looking down and aside: right, up, back.)
        let axes = [[0.6, 0.0, 0.8], [0.48, 0.8, -0.36], [-0.64, 0.6, 0.48]];
        let lens = Lens { eye: [3.0, 22.0, -8.0], axes, focal: 771.0, size: [1584.0, 861.0] };
        let ground = |c: [f64; 2]| 4.0 + 0.2 * c[0] - 0.1 * c[1];
        let print = Print { at: [12.0, -30.0], ahead: [0.6, -0.8], colour: [0.3, 0.9, 0.6], refused: true, strong: 0.5 };
        let told = print.told(&lens, 0.8, &mut |c| Some(ground(c))).expect("its ground is read");
        assert!((told[0][3] - 0.4).abs() < 1e-6 && told[3] == [0.3, 0.9, 0.6, 1.0]);
        let v = |r: usize| [0, 1, 2].map(|k| f64::from(told[r][k]));
        let up = lens.turned([0.0, 1.0, 0.0]);
        for (a, b) in [(1.9, -4.7), (0.0, 4.7), (-1.9, 2.8)] {
            // (Its right of the heading: ahead turned a quarter to the right on the chart.)
            let c = [12.0 + a * 0.8 + b * 0.6, -30.0 + a * 0.6 - b * 0.8];
            let truly = lens.turned([c[0] - lens.eye[0], ground(c) - lens.eye[1], c[1] - lens.eye[2]]);
            let lies = a * f64::from(told[1][3]) + b * f64::from(told[2][3]);
            for k in 0..3 {
                let q = v(0)[k] + a * v(1)[k] + b * v(2)[k] + lies * up[k];
                assert!((q - truly[k]).abs() < 0.01, "{a} {b}: {q} for {}", truly[k]);
            }
        }
        assert!(print.told(&lens, 1.0, &mut |_| None).is_none(), "its ground not read yet");
    }

    /// Its key goes round the three; a sweep is gone once its light is, or on another world.
    #[test]
    fn a_sweep_is_seen_once_and_gone() {
        let mut o = OnLand::default();
        assert_eq!(core::array::from_fn(|_| (o.next(), o.much).1), [Much::Outline, Much::Off, Much::All]);
        let (here, from) = (Which::gate(3000), ([0.0, 1.0, 0.0], 12.0));
        assert!(o.sweep(5.0, here).is_none());
        o.sent = Some((5.0, here, from));
        assert_eq!(o.sweep(6.5, here), Some((1.5, from)));
        assert!(o.sweep(5.1 + SWEEPS, here).is_none() && o.sweep(6.0, here).is_none(), "gone for good");
        o.sent = Some((5.0, here, from));
        assert!(o.sweep(5.5, Which::gate(114)).is_none());
    }
}
