//! The sun's maps of what stands on the land (today's `glTrial.ts` `shade`): two squares of depths as the light sees them, one fine round where the eye
//! looks, one wider round the eye, and one wider still, seldom drawn; and one of its own for the strongest other sun, coarser. Here: where each is, how the light sees it, and when it is to be drawn again; who draws them is told (`draws`).
use core::f64::consts::PI;

use base::bytemuck;
use rules::light::V3;
use rules::vec3::dot3;

use crate::given::Frame;

/// The near one: so many points a side; so far round its middle, m (on foot: its middle so far ahead of the eye; flying, wider and round the eye), and
/// a tenth more held spare; its depths so far each way. The far one's: half as far again, no nearer than so far round the eye.
pub const NEAR_POINTS: u32 = 4096;
pub const FAR_POINTS: u32 = 2048;
const REACH: [f64; 2] = [30.0, 90.0];
const AHEAD: f64 = 14.0 * (1.0 - 0.35);
const NEAR_DEEP: f64 = 150.0;
const FAR_REACH: f64 = 170.0;
const FAR_DEEP: f64 = 420.0;
/// The far one is drawn again once the eye has gone so far, m; never at the beat the near one is, but after so many such beats.
const FAR_STEP: f64 = 9.0;
const FAR_WAITS: u32 = 5;
/// The wide one, of as many points as the far one: what stands on out to where it is small on the screen (past the far one nothing had a shadow: a lone tree or an ice pillar
/// 200 m off stood on its snow with none). So far round the eye, m; drawn again once it has gone so far, or its light's way turned so much, only at a beat none of the others
/// is, or after so many.
const WIDE_REACH: f64 = 800.0;
const WIDE_DEEP: f64 = 2400.0;
const WIDE_STEP: f64 = 50.0;
const WIDE_TURN: f64 = 4.0 * TURN;
const WIDE_WAITS: u32 = 20;
/// Which of `Suns::draws` it is.
pub const WIDE: usize = 3;
/// The other sun's (the strongest of a sky's others, where it casts a shadow of its own): so many points a side, half as far again round as the near one, its
/// light's way held three times as long. Never drawn at a beat one of the others is.
pub const BESIDE_POINTS: u32 = 2048;
const BESIDE: f64 = 1.5;
const BESIDE_TURN: f64 = 3.0 * TURN;
/// It casts one where it gives more than such a share of both suns' light.
const CASTS: f64 = 0.1;
/// The light's way is held till it has turned so much: each turn draws the near map again, the woods in it, and it turns every beat.
const TURN: f64 = 2.0 * PI / 12_000.0;
/// Under so much light nothing casts a shadow.
const SHINES: f64 = 0.004;

/// What a map was drawn for: its middle, the light's way, whether it shines, what stood (a number that changes as trees come).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Key {
    at: V3,
    from: V3,
    shines: bool,
    stood: u64,
    reach: f64,
}
/// A map to be drawn this beat: how the light sees it; its middle on the chart and how far round it what casts into it may stand; how deep.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Draws {
    pub see: [f32; 16],
    pub at: V3,
    pub reach: f64,
    pub deep: f64,
    pub shines: bool,
}
#[derive(Default)]
pub struct Suns {
    /// Its maps are not on the card yet: nothing is read as in their shadow, and they are drawn at every beat till they are. (Read all the same, the
    /// land round the eye was all in shade, black on a moon without air, where no tree's pictures ever came to have them made: ticket 1.)
    pub unmade: bool,
    /// Told by who draws what stands: on while trees are drawn; a number that changes as those near come.
    pub on: bool,
    pub stood: u64,
    /// How far round its middle the near one reaches, if it is not the eye's own: as a view of today's had it.
    pub reach: Option<f64>,
    /// Timed (`--suns-timed`): both drawn at every beat, as at their worst in play, so their times on the card can be read.
    pub every: bool,
    /// Told by who draws what stands too: so much of it that the other sun's would take too long on the card, and it has none.
    pub crowded: bool,
    from: Option<V3>,
    beside: Option<V3>,
    keys: [Option<Key>; 4],
    see: [[f32; 16]; 4],
    stale: u32,
    wide_from: Option<V3>,
    wide_stale: u32,
    /// This beat's: the near one, the far one, the other sun's, the wide one.
    pub draws: [Option<Draws>; 4],
}

/// How the light (from `back`) sees a square `reach` round `at`, of so many points, its depths `deep` each way: held to its points, so that its
/// edges stay where they are as one goes.
fn seen_by(back: V3, at: V3, reach: f64, points: u32, deep: f64) -> [f32; 16] {
    let flat = (back[0] * back[0] + back[2] * back[2]).sqrt();
    let right = if flat > 1e-3 { [back[2] / flat, 0.0, -back[0] / flat] } else { [1.0, 0.0, 0.0] };
    let top = [back[1] * right[2], back[2] * right[0] - back[0] * right[2], -back[1] * right[0]];
    let point = 2.0 * reach / f64::from(points);
    let held = |a: V3| (dot3(a, at) / point).round() * point;
    let mut m = [0f32; 16];
    for i in 0..3 {
        (m[4 * i], m[4 * i + 1], m[4 * i + 2]) = ((right[i] / reach) as f32, (top[i] / reach) as f32, (-back[i] / deep) as f32);
    }
    (m[12], m[13], m[14], m[15]) = ((-held(right) / reach) as f32, (-held(top) / reach) as f32, (dot3(back, at) / deep) as f32, 1.0);
    m
}
fn turned(a: V3, b: V3) -> f64 {
    dot3(a, b).clamp(-1.0, 1.0).acos()
}
fn off(a: V3, b: V3) -> f64 {
    (0..3).map(|k| (a[k] - b[k]) * (a[k] - b[k])).sum::<f64>().sqrt()
}

impl Suns {
    /// Its maps drawn again at the next beat, from where the eye is then.
    pub(super) fn again(&mut self) {
        (self.from, self.beside, self.wide_from, self.keys) = (None, None, None, [None; 4]);
    }
    /// A beat: the way to the light and how bright it is; the eye on the chart, its turn, whether it is on foot.
    pub fn beat(&mut self, back: V3, bright: f64, eye: V3, yaw: f64, walks: bool) {
        self.draws = [None; 4];
        if !self.on {
            // (Drawn anew once they are on again.)
            self.keys = [None; 4];
            return;
        }
        if self.unmade {
            self.keys = [None; 4];
        }
        let from = *self.from.get_or_insert(back);
        let from = if turned(from, back) > TURN { back } else { from };
        self.from = Some(from);
        let shines = bright > SHINES;
        let reach = self.reach.unwrap_or(REACH[usize::from(!walks)]);
        let (spare, ahead) = (0.1 * reach, if walks { AHEAD } else { 0.0 });
        let near = [eye[0] - ahead * yaw.sin(), eye[1], eye[2] - ahead * yaw.cos()];
        let old = |key: &Option<Key>, at: V3, by: f64, reach: f64| key.is_none_or(|k| off(k.at, at) > by || k.from != from || k.shines != shines || k.stood != self.stood || k.reach != reach);
        let drawn = self.every || old(&self.keys[0], near, spare, reach);
        if drawn {
            self.keys[0] = Some(Key { at: near, from, shines, stood: self.stood, reach });
            self.see[0] = seen_by(from, near, reach + spare, NEAR_POINTS, NEAR_DEEP);
            self.draws[0] = Some(Draws { see: self.see[0], at: near, reach: reach + spare, deep: NEAR_DEEP, shines });
        }
        // (Never both at one beat, but at first, and now and then where the near one is drawn again at every beat.)
        let far = FAR_REACH.max(1.5 * reach);
        let stale = old(&self.keys[1], eye, FAR_STEP, far);
        self.stale = if stale && drawn { self.stale + 1 } else { 0 };
        if self.every || self.keys[1].is_none() || (stale && (!drawn || self.stale >= FAR_WAITS)) {
            self.stale = 0;
            self.keys[1] = Some(Key { at: eye, from, shines, stood: self.stood, reach: far });
            self.see[1] = seen_by(from, eye, far, FAR_POINTS, FAR_DEEP);
            self.draws[1] = Some(Draws { see: self.see[1], at: eye, reach: far, deep: FAR_DEEP, shines });
        }
        // (The wide one: its light's way held longer, for a point of it is four and a half times as wide as the far one's.)
        let held = *self.wide_from.get_or_insert(back);
        let from = if turned(held, back) > WIDE_TURN { back } else { held };
        self.wide_from = Some(from);
        let alone = !self.draws.iter().any(Option::is_some);
        let stale = self.keys[WIDE].is_none_or(|k| off(k.at, eye) > WIDE_STEP || k.from != from || k.shines != shines || k.stood != self.stood);
        self.wide_stale = if stale && !alone { self.wide_stale + 1 } else { 0 };
        if self.every || self.keys[WIDE].is_none() || (stale && (alone || self.wide_stale >= WIDE_WAITS)) {
            self.wide_stale = 0;
            self.keys[WIDE] = Some(Key { at: eye, from, shines, stood: self.stood, reach: WIDE_REACH });
            self.see[WIDE] = seen_by(from, eye, WIDE_REACH, FAR_POINTS, WIDE_DEEP);
            self.draws[WIDE] = Some(Draws { see: self.see[WIDE], at: eye, reach: WIDE_REACH, deep: WIDE_DEEP, shines });
        }
    }
    /// The same beat, after: the strongest other sun (`LandLight::beside`: its way, its light), beside what the first gives (`bright`, as in `beat`).
    pub fn beat_beside(&mut self, [back, light]: [V3; 2], bright: f64, eye: V3, walks: bool) {
        let its = light.into_iter().fold(0.0, f64::max);
        if !self.on || self.unmade || self.crowded || back[1] <= 0.0 || its <= SHINES || its < CASTS * (its + bright) {
            (self.beside, self.keys[2]) = (None, None);
            return;
        }
        let from = *self.beside.get_or_insert(back);
        let from = if turned(from, back) > BESIDE_TURN { back } else { from };
        self.beside = Some(from);
        let reach = BESIDE * self.reach.unwrap_or(REACH[usize::from(!walks)]);
        let spare = 0.1 * reach;
        if self.keys[2].is_none_or(|k| off(k.at, eye) > spare || k.from != from || k.stood != self.stood || k.reach != reach) && !self.draws.iter().any(Option::is_some) {
            self.keys[2] = Some(Key { at: eye, from, shines: true, stood: self.stood, reach });
            self.see[2] = seen_by(from, eye, reach + spare, BESIDE_POINTS, NEAR_DEEP);
            self.draws[2] = Some(Draws { see: self.see[2], at: eye, reach: reach + spare, deep: NEAR_DEEP, shines: true });
        }
    }
    /// This beat's map of what stands near, if one is drawn and its sun shines: the near one or the other sun's, never both (its place in `draws`; how it sees).
    pub fn cast(&self) -> Option<(usize, [f32; 16])> {
        [0, 2].into_iter().find_map(|k| self.draws[k].as_ref().filter(|d| d.shines).map(|d| (k, d.see)))
    }
    /// Whether the other sun's is there to be read.
    pub fn beside_there(&self) -> bool {
        self.keys[2].is_some()
    }
    /// The chart laid anew, what was on the last one moved so far (x, z, m) on it: the maps moved with it, not drawn again for it.
    pub fn moved(&mut self, [x, z]: [f64; 2]) {
        for (key, see) in self.keys.iter_mut().zip(&mut self.see) {
            if let Some(k) = key {
                (k.at[0], k.at[2]) = (k.at[0] + x, k.at[2] + z);
            }
            for r in 0..4 {
                see[12 + r] -= (f64::from(see[r]) * x + f64::from(see[8 + r]) * z) as f32;
            }
        }
    }
    /// What the shaders are told: how each map sees. Off, none read: turned off in a run (the Ascended Editor's), they are gone, not frozen.
    /// `wide`: the light's body, half of it, as a length at 1 m (`LandLight::wide`), told with it (`u_shaded` 1 more): the shadows' edges are as soft.
    pub fn give(&self, f: &mut Frame, wide: f64) {
        if !self.on || self.unmade || self.keys[0].is_none() {
            f.u_shaded = 0.0;
            return;
        }
        (f.u_sunsee, f.u_sunsee2, f.u_sunsee3) = (bytemuck::cast(self.see[0]), bytemuck::cast(self.see[1]), bytemuck::cast(self.see[2]));
        f.u_sunseeWide = bytemuck::cast(self.see[WIDE]);
        f.u_shaded = (1.0 + wide) as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A map's middle is its picture's middle, a point toward the light nearer it; a step of the eye under a point's width moves nothing.
    #[test]
    fn the_light_sees_its_square() {
        let back = [0.3, 0.8, 0.52];
        let l = (0.3f64 * 0.3 + 0.8 * 0.8 + 0.52 * 0.52).sqrt();
        let back: V3 = back.map(|c: f64| c / l);
        let at = [10.0, 3.0, -20.0];
        let m = seen_by(back, at, 33.0, 4096, 150.0);
        let seen = |p: V3| [0, 1, 2].map(|r| f64::from(m[r]) * p[0] + f64::from(m[4 + r]) * p[1] + f64::from(m[8 + r]) * p[2] + f64::from(m[12 + r]));
        let middle = seen(at);
        assert!(middle[0].abs() < 2.0 / 4096.0 && middle[1].abs() < 2.0 / 4096.0 && middle[2].abs() < 1e-6, "{middle:?}");
        let nearer = seen([at[0] + 15.0 * back[0], at[1] + 15.0 * back[1], at[2] + 15.0 * back[2]]);
        assert!((nearer[2] + 0.1).abs() < 1e-6 && (nearer[0] - middle[0]).abs() < 1e-6);
        let stepped = seen_by(back, [at[0] + 0.001, at[1], at[2]], 33.0, 4096, 150.0);
        assert_eq!(m[..14], stepped[..14], "across, it is held to its points");
    }

    /// The near map is drawn again once the eye has gone past its spare, the far one never at the same beat but at the first.
    #[test]
    fn maps_are_drawn_when_they_are_old() {
        let mut s = Suns { on: true, ..Suns::default() };
        let back = [0.0, 1.0, 0.0];
        s.beat(back, 1.0, [0.0; 3], 0.0, true);
        assert!(s.draws[0].is_some() && s.draws[1].is_some());
        s.beat(back, 1.0, [1.0, 0.0, 0.0], 0.0, true);
        assert_eq!(s.draws, [None; 4]);
        s.beat(back, 1.0, [4.0, 0.0, 0.0], 0.0, true);
        assert!(s.draws[0].is_some() && s.draws[1].is_none());
        s.beat(back, 1.0, [10.0, 0.0, 0.0], 0.0, true);
        assert!(s.draws[0].is_some() && s.draws[1].is_none(), "not both at once");
        s.beat(back, 1.0, [10.5, 0.0, 0.0], 0.0, true);
        assert!(s.draws[0].is_none() && s.draws[1].is_some());
    }

    /// Not on the card yet, they are drawn at every beat and shade nothing; once there, they do, drawn as they were the beat before.
    #[test]
    fn maps_that_are_not_there_shade_nothing() {
        let mut s = Suns { on: true, unmade: true, ..Suns::default() };
        let mut f: Box<Frame> = Box::new(bytemuck::Zeroable::zeroed());
        for _ in 0..2 {
            s.beat([0.0, 1.0, 0.0], 1.0, [0.0; 3], 0.0, true);
            s.give(&mut f, 0.0);
            assert!(s.draws[0].is_some() && s.draws[1].is_some() && f.u_shaded == 0.0);
        }
        s.unmade = false;
        s.beat([0.0, 1.0, 0.0], 1.0, [0.0; 3], 0.0, true);
        s.give(&mut f, 0.0);
        assert!(s.draws == [None; 4] && f.u_shaded == 1.0);
        s.give(&mut f, 0.00465);
        assert!((f.u_shaded - 1.004_65).abs() < 1e-6, "how wide the light is, told with it");
    }

    /// The other sun's picture is drawn on its own, when neither of the first's is, and kept till one has gone past its spare; a faint one has none, nor
    /// where too much stands; gone, it is no more read.
    #[test]
    fn the_other_suns_is_drawn_apart() {
        let mut s = Suns { on: true, ..Suns::default() };
        let (up, side) = ([0.0, 1.0, 0.0], [0.6, 0.8, 0.0]);
        let beat = |s: &mut Suns, x: f64, light: f64| {
            s.beat(up, 1.0, [x, 0.0, 0.0], 0.0, true);
            s.beat_beside([side, [light; 3]], 1.0, [x, 0.0, 0.0], true);
            [0, 1, 2].map(|k| s.draws[k].is_some())
        };
        assert_eq!(beat(&mut s, 0.0, 0.5), [true, true, false]);
        assert!(!s.beside_there());
        assert_eq!(beat(&mut s, 0.0, 0.5), [false, false, true]);
        assert_eq!(beat(&mut s, 1.0, 0.5), [false; 3]);
        assert!(s.beside_there());
        assert_eq!(beat(&mut s, 1.0, 0.05), [false; 3]);
        assert!(!s.beside_there(), "too faint for a shadow");
        assert_eq!(beat(&mut s, 1.0, 0.5), [false, false, true]);
        s.crowded = true;
        assert_eq!(beat(&mut s, 1.0, 0.5), [false; 3]);
        assert!(!s.beside_there(), "too much stands there");
    }

    /// The wide one is drawn once the eye has gone far, at a beat none of the others is; it holds what stands past the far one.
    #[test]
    fn the_wide_one_is_drawn_seldom_and_apart() {
        let mut s = Suns { on: true, ..Suns::default() };
        let up = [0.0, 1.0, 0.0];
        s.beat(up, 1.0, [0.0; 3], 0.0, true);
        assert!(s.draws[WIDE].is_some_and(|d| d.reach > 4.0 * s.draws[1].map_or(0.0, |f| f.reach)), "at first, all of them");
        let mut drawn = [0; 2];
        for k in 1..=200 {
            s.beat(up, 1.0, [f64::from(k), 0.0, 0.0], 0.0, true);
            let [near, far, _, wide] = s.draws.map(|d| d.is_some());
            assert!(!(wide && (near || far)), "never with another, {k} m on");
            drawn = [drawn[0] + u32::from(far), drawn[1] + u32::from(wide)];
        }
        assert!((3..=4).contains(&drawn[1]) && drawn[0] > 4 * drawn[1], "{drawn:?}");
    }

    /// Timed, both are drawn at every beat, the eye still.
    #[test]
    fn timed_both_maps_are_drawn_every_beat() {
        let mut s = Suns { on: true, every: true, ..Suns::default() };
        for _ in 0..3 {
            s.beat([0.0, 1.0, 0.0], 1.0, [0.0; 3], 0.0, true);
            assert!(s.draws[0].is_some() && s.draws[1].is_some());
        }
    }
}
