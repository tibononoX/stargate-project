//! The light of what glows by night on what is near it (docs/rust-plan/22-how-plants-look/11, G4): the nearest trees one by one, small things by patches of the
//! ground, given to the small lamps' shared list (`sim::lamps`). Each fades in as one comes nearer, so that none is seen to light up.
use base::sums::smooth;
use sim::gate_light::SUN_LUX;
use sim::lamps::{Lamp, MOST};
use world::numbers::glows::FOOT;
pub use world::numbers::glows::{Glow, Glows};
pub use world::strewn::Lying;

type V3 = [f64; 3];

/// From how far on a tree's light fades, a small thing's, and past which there is none, m; a patch's side, m.
const TREES: [f64; 2] = [18.0, 30.0];
const SMALL: [f64; 2] = [11.0, 16.0];
const PATCH: f64 = 3.0;
/// How far a tree's light goes at the most, a patch's, m.
const FAR: [f64; 2] = [16.0, 7.0];
/// How big the glowing part of a trunk's foot is, m2, at a tree's size 1.
const AT_FOOT: f64 = 0.35;
/// How much more of it falls on what is near than so little light would (~: as it is, a wood of them lit its ground less than the stars do; the eye expects to see it lit).
const FALLS: f64 = 5.0;
/// How many small things a patch has where they stand scattered: past that they shade and share one another's light, or a field of flowers that glow lit its ground as day.
const SCATTERED: f64 = 4.0;
/// How many lamps are left for what else burns: the gate's chevrons.
const KEPT: usize = 10;

/// How much of its light a plant gives now: each at its own moment of the dusk, by how light it is among its kind and how high the sun stands (draw/shaders/glowed.wgsl
/// `glowNow_`, `glowChance_`).
pub fn now(light: f64, sun: f64) -> f64 {
    let chance = ((light - 0.82) / 0.34 * 7.31).rem_euclid(1.0);
    let at = -0.02 - 0.12 * chance;
    1.0 - smooth(at - 0.03, at, sun)
}
/// Whether a thing of one of its world's own kinds stands now, `season` as the card has it: not under the snow, nor out of its season (draw/shaders/sown/kinds.wgsl
/// `sownNow`, made/flora `thereNow`). How many of its kind stand the year round where there is no winter (0: all, always), and now where there is; what it follows.
pub fn stands_now(t: &Lying, season: f64, [steady, shown]: [f64; 2], follows: u8) -> bool {
    let now = t.warm[0] + t.warm[1] * if t.south { -season } else { season };
    let snow = if t.snow > 0 { f64::from(t.snow - 1) } else if t.cover == 0 { 1.0 } else { smooth(-0.3, 0.3, -1.0 - now) };
    let chance = ((t.light - 0.82) / 0.34).clamp(0.0, 0.999);
    let standing = steady + (shown - steady) * smooth(2.0, 8.0, t.warm[1].abs());
    (steady <= 0.0 || chance < standing * smooth(0.0, 3.0, now) * (1.0 - snow)) && (!matches!(follows, 14 | 15 | 16 | 21) || chance < smooth(4.0, 9.0, now)) && chance >= snow
}
/// What of a tree gives light, of its glow: its crown's (its leaves', what hangs in it), its foot's; cd by colour. `crown`: how far round it reaches, m.
pub fn of_tree(g: &Glow, crown: f64, size: f64) -> [V3; 2] {
    // (Its crown's lights on both its sides, as wide as it is seen.)
    let leaves = g.mean(0.0).map(|c| c * 2.0 * core::f64::consts::PI * crown * crown * 0.6);
    let foot = if g.parts & FOOT == 0 { 0.0 } else { AT_FOOT * size * g.cd };
    [leaves, g.hue.map(|c| c * foot)]
}

#[derive(Clone, Copy, Default)]
struct Patch {
    at: V3,
    light: V3,
    much: f64,
    wide: f64,
    many: f64,
}
/// What gives light round the eye, a beat: filled anew each time, its room kept.
#[derive(Default)]
pub struct Glowing {
    trees: Vec<Lamp>,
    patches: Vec<([i64; 2], Patch)>,
}
impl Glowing {
    pub fn clear(&mut self) {
        self.trees.clear();
        self.patches.clear();
    }
    /// How far a tree's light is still given, m.
    pub const fn reach() -> [f64; 2] {
        [TREES[1], SMALL[1]]
    }
    /// A tree's, at a place so far from the eye, `wide` how far round it its lights are.
    pub fn tree(&mut self, at: V3, light: V3, (off, wide): (f64, f64)) {
        let left = 1.0 - smooth(TREES[0], TREES[1], off);
        if left > 0.0 && light[1] > 0.0 {
            self.trees.push(Lamp { at, light: light.map(|c| c * left), far: FAR[0], soft: 0.3 * wide * wide });
        }
    }
    /// A small thing's, into its patch's.
    pub fn small(&mut self, at: V3, light: V3, (off, wide): (f64, f64)) {
        let left = 1.0 - smooth(SMALL[0], SMALL[1], off);
        let much = left * (light[0] + light[1] + light[2]);
        if much <= 0.0 {
            return;
        }
        let cell = [at[0], at[2]].map(|v| (v / PATCH).floor() as i64);
        let k = self.patches.iter().position(|p| p.0 == cell).unwrap_or_else(|| {
            self.patches.push((cell, Patch::default()));
            self.patches.len() - 1
        });
        let p = &mut self.patches[k].1;
        for c in 0..3 {
            p.at[c] += much * at[c];
            p.light[c] += left * light[c];
        }
        p.much += much;
        p.many += left;
        p.wide += much * wide;
    }
    /// All of it as lamps, the strongest first, as many as there is room for beside `others`; `open`: how a lamp's light is told, its light a cd at a metre.
    pub fn lamps(&self, open: f64, others: usize, out: &mut Vec<Lamp>) {
        let first = out.len();
        out.extend(&self.trees);
        out.extend(self.patches.iter().map(|(_, p)| {
            let wide = p.wide / p.much;
            let shared = (SCATTERED / p.many.max(SCATTERED)).powf(0.9);
            // (A patch's lights lie spread over it: as from a little over the ground, or it lit a disc of it and nothing round.)
            Lamp { at: [p.at[0] / p.much, p.at[1] / p.much + 0.35, p.at[2] / p.much], light: p.light.map(|c| c * shared), far: FAR[1], soft: 0.25 + 0.4 * wide * wide }
        }));
        let told = FALLS * open / (core::f64::consts::PI * SUN_LUX);
        out[first..].iter_mut().for_each(|l| l.light = l.light.map(|c| c * told));
        out[first..].sort_by(|a, b| b.light[1].total_cmp(&a.light[1]));
        out.truncate(MOST.saturating_sub(others.max(KEPT)).max(first));
    }
}

impl crate::flown::Flown {
    /// What glows round the eye, found for this beat's lamps (`lamps_told`): nothing by day, nor on a world where nothing does.
    pub(crate) fn plants_shine(&mut self) {
        self.shine.clear();
        let (sun, season) = (f64::from(self.moment.frame.u_sunway.y), f64::from(self.moment.frame.u_season));
        if sun > 0.0 || self.bare || !self.forest.glows() || self.high() > TREES[1] {
            return;
        }
        let place = self.over.place().clone();
        let chart = &self.over.under.chart;
        let [x, z] = chart.flat(self.at.up, self.over.radius());
        self.forest.shining((&place, chart), ([x, self.at.y, z], sun, season), &mut self.shine);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plants_light_up_one_by_one_as_the_shaders_have_it() {
        let text = include_str!("../../draw/shaders/glowed.wgsl");
        assert!(text.contains("-0.02 - 0.12 * clamp(chance") && text.contains("smoothstep(at - 0.03, at, fr.u_sunway.y)") && text.contains("fract((light - 0.82) / 0.34 * 7.31)"));
        let lit = |sun: f64| (0..200).map(|k| now(0.82 + 0.34 * f64::from(k) / 200.0, sun)).sum::<f64>() / 200.0;
        assert!(lit(0.0) == 0.0 && lit(-0.2) == 1.0 && (0.3..0.7).contains(&lit(-0.095)), "{}", lit(-0.095));
    }
    #[test]
    fn a_patch_s_things_are_one_lamp_and_none_is_seen_to_light_up() {
        let mut g = Glowing::default();
        g.small([1.0, 0.0, 1.0], [0.1, 0.4, 0.2], (5.0, 0.5));
        g.small([2.0, 0.0, 2.0], [0.1, 0.4, 0.2], (5.0, 0.5));
        g.small([4.0, 0.0, 1.0], [0.1, 0.4, 0.2], (5.0, 0.5));
        g.small([15.0, 0.0, 1.0], [0.1, 0.4, 0.2], (15.999, 0.5));
        g.tree([9.0, 4.0, 0.0], [0.2, 1.0, 0.4], (9.0, 3.0));
        g.tree([30.0, 4.0, 0.0], [0.2, 1.0, 0.4], (30.0, 3.0));
        let mut out = Vec::new();
        g.lamps(1.0, 0, &mut out);
        assert_eq!(out.len(), 4);
        let told = FALLS / (core::f64::consts::PI * SUN_LUX);
        assert!((out[0].light[1] - told).abs() < 1e-12 && (out[1].light[1] - 0.8 * told).abs() < 1e-12 && (out[1].at[0] - 1.5).abs() < 1e-9);
        assert!(out[3].light[1] < 1e-3 * told, "at its reach's end, next to none");
    }
    /// A field of flowers that glow, some thirty to a patch, lights its ground little more than a few of them scattered over it.
    #[test]
    fn a_field_lights_its_ground_little_more_than_a_few_do() {
        let lit = |many: usize| {
            let (mut g, mut out) = (Glowing::default(), Vec::new());
            (0..many).for_each(|_| g.small([1.0, 0.0, 1.0], [0.1, 0.4, 0.2], (5.0, 0.5)));
            g.lamps(1.0, 0, &mut out);
            out[0].light[1]
        };
        assert!((lit(4) / lit(1) - 4.0).abs() < 1e-9 && (1.0..1.5).contains(&(lit(30) / lit(4))), "{}", lit(30) / lit(4));
    }
    #[test]
    fn there_are_never_more_than_the_card_takes() {
        let mut g = Glowing::default();
        for k in 0..400 {
            g.small([f64::from(k) * 3.0, 0.0, 0.0], [0.1, 0.4, 0.2], (3.0, 0.5));
        }
        let mut out = vec![Lamp { at: [0.0; 3], light: [1.0; 3], far: 1.0, soft: 0.0 }; 9];
        g.lamps(1.0, 30, &mut out);
        assert_eq!(out.len(), MOST - 30);
        assert!(out[..9].iter().all(|l| l.light == [1.0; 3]));
    }
}
