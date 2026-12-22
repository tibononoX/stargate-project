//! The things of a world's own kinds (the plant maker's, docs/plant-maker-plan/08: its low cacti first, `forms::flora::cacti`), made with its rocks on
//! the jobs' threads (`quarry.rs`): each kind's model, its corners told once, put on the card as kind `draw::sown::AT` and on, drawn by their own
//! programs (`draw::sown`); their numbers in their block (each one's ball, scale, how it is turned, its look far off now) and their years in the
//! trees' list after today's plants', told again as the season goes on.
use base::bytemuck::Zeroable;
use base::num::{Pad, V2, V3, V4};
use draw::bound::made::{Painted, Tree};
use draw::scene::Scene;
use draw::sown::{AT, Kinds, MANY, Turned};
use draw::strewn::{Drawn, Triangles};
pub use forms::flora::cacti::LowCactus;
use forms::flora::cacti::LowForm;
use forms::flora::year::{Blooms, LookNow};
use forms::flora::{Plant, STRIDE};
use forms::things::Ball;

use crate::sprigs::{four, three, told_once, year_told};

/// Where the kinds shown apart begin among a world's own, the Ascended Editor's (`Sown::show`): past any world's, four at most.
pub const SHOWN: usize = 16;

/// How far a prickly pear's pads stray from facing east and west, radians, one standard deviation (~: some twist of their own on top, in its model).
const PADS_SPREAD: f64 = 0.35;

/// A kind's model for the card: its corners, each told once; which makes each corner of each triangle; its numbers in the trees' list.
pub struct Made {
    corners: Vec<f32>,
    triangles: Vec<u32>,
    numbers: Tree,
}
/// Each of a world's own kinds made, in full: on a job's thread, the four low cacti some 10 ms.
pub fn made(low: &[LowCactus]) -> Vec<Made> {
    low.iter().take(MANY).map(|k| of(&k.made())).collect()
}
/// One's model and its numbers: its skin its bark (mats 35 and 36 paint with it); its crown the whole of it, its bounds over its ground (only its
/// buds are leaves).
fn of(p: &Plant) -> Made {
    let (corners, triangles) = told_once(&p.full);
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for c in p.full.chunks_exact(STRIDE).filter(|c| c[1] >= 0.0) {
        for k in 0..3 {
            (lo[k], hi[k]) = (lo[k].min(f64::from(c[k])), hi[k].max(f64::from(c[k])));
        }
    }
    let none = [V4::new(1.0, 1.0, 1.0, 0.0); 2];
    let numbers = Tree {
        u_bark: three(p.bark),
        u_crown: three(core::array::from_fn(|k| 0.5 * (lo[k] + hi[k]))),
        u_crownSize: three(core::array::from_fn(|k| (0.5 * (hi[k] - lo[k])).max(0.03))),
        u_blooms: none,
        u_fruits: none,
        u_shares: [V4::new(1.0, 0.0, 0.0, 0.0); 2],
        u_toneAs: [Pad { v: V3::from([1.0; 3]), pad: 0.0 }; 2],
        u_toneBs: [Pad { v: V3::from([1.0; 3]), pad: 0.0 }; 2],
        ..Tree::zeroed()
    };
    Made { corners, triangles, numbers }
}

/// A world's own kinds on the card: the kinds, their numbers in the trees' list, its flowers' colours, their block, when of its year they were told;
/// the kinds shown apart (the Ascended Editor's: `SHOWN` on), theirs.
pub struct Sown {
    kinds: Vec<LowCactus>,
    numbers: Vec<Tree>,
    shown: Vec<LowCactus>,
    shown_numbers: Vec<Tree>,
    blooms: Blooms,
    block: Box<Kinds>,
    told: Option<f64>,
}
impl Sown {
    /// Its world's flowers' colours given.
    pub fn new(blooms: Blooms) -> Sown {
        Sown { kinds: Vec::new(), numbers: Vec::new(), shown: Vec::new(), shown_numbers: Vec::new(), blooms, block: Box::new(Kinds::zeroed()), told: None }
    }
    /// The things' kinds they are.
    pub fn kinds(&self) -> core::ops::Range<usize> {
        AT..AT + self.kinds.len()
    }
    /// The things' kinds those shown apart are.
    pub fn shown_kinds(&self) -> core::ops::Range<usize> {
        AT + SHOWN..AT + SHOWN + self.shown.len()
    }
    fn get(&self, kind: usize) -> Option<&LowCactus> {
        let i = kind.checked_sub(AT)?;
        if i < SHOWN { self.kinds.get(i) } else { self.shown.get(i - SHOWN) }
    }
    /// Their models onto the card, their numbers into their block, told at once (the season's looks with the next beat).
    pub fn put(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), scene: &mut Scene, kinds: Vec<LowCactus>, made: &[Made]) {
        for (kind, m) in self.take(kinds, made).zip(made) {
            scene.things.put(device, kind, &m.corners, Triangles::Wide(&m.triangles), Drawn::Sown);
        }
        scene.sown_told(queue, &self.block);
    }
    /// The kinds kept with their numbers, their block made: the things' kinds they are put on the card as.
    fn take(&mut self, kinds: Vec<LowCactus>, made: &[Made]) -> core::ops::Range<usize> {
        self.kinds = kinds;
        self.kinds.truncate(made.len());
        self.numbers = made.iter().take(self.kinds.len()).map(|m| m.numbers).collect();
        *self.block = block_of(&self.kinds, &self.shown);
        self.told = None;
        self.kinds()
    }
    /// Kinds shown apart, past the world's own (the Ascended Editor's, any form whatever its world): their models onto the card as kinds
    /// `AT + SHOWN` on, their numbers into their block; those shown before let go.
    pub fn show(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), scene: &mut Scene, kinds: Vec<LowCactus>, made: &[Made]) {
        for (kind, m) in self.keep_shown(kinds, made).zip(made) {
            scene.things.put(device, kind, &m.corners, Triangles::Wide(&m.triangles), Drawn::Sown);
        }
        scene.sown_told(queue, &self.block);
    }
    /// Those shown apart kept with their numbers, their block made again: the things' kinds they are put on the card as.
    fn keep_shown(&mut self, kinds: Vec<LowCactus>, made: &[Made]) -> core::ops::Range<usize> {
        self.shown = kinds;
        self.shown.truncate(made.len().min(MANY - SHOWN));
        self.shown_numbers = made.iter().take(self.shown.len()).map(|m| m.numbers).collect();
        *self.block = block_of(&self.kinds, &self.shown);
        self.told = None;
        self.shown_kinds()
    }
    /// A kind's own numbers as its pictures are painted: as a plant's, in its year's look most in flower, its skin what its far pictures are tinted
    /// from (its only leaves are its buds' cards).
    pub fn painted(&self, kind: usize) -> Painted {
        let mut n = Painted::zeroed();
        n.which = kind as u32;
        let Some(k) = self.get(kind) else { return n };
        let l = k.picture_look(Some(&self.blooms));
        let bit = |b: Option<([f64; 3], f64)>| b.map_or(V4::new(1.0, 1.0, 1.0, 0.0), |(c, share)| four([c[0], c[1], c[2], share]));
        (n.u_scale, n.u_meanLeaf, n.u_pair) = (k.scale as f32, three(k.skin), V2::new(6, 6));
        (n.u_toneA, n.u_toneB, n.u_leaves) = (three(l.tone[0]), three(l.tone[1]), l.leaves as f32);
        (n.u_bloom, n.u_fruit, n.u_buds) = (bit(l.bloom), bit(l.fruit), f32::from(u8::from(l.on_buds)));
        n
    }
    /// A kind's ball, what its pictures are filled by: none of a kind its world has not.
    pub fn ball(&self, kind: usize) -> ([f64; 3], f64) {
        self.get(kind).map_or(([0.0; 3], 0.0), |k| (k.ball.centre, k.ball.radius))
    }
    /// Each one's ball by its kind from `AT`, the world's then those shown apart, none between.
    pub fn balls(&self) -> Vec<Ball> {
        let none = Ball { centre: [0.0; 3], radius: 0.0 };
        let mut b: Vec<Ball> = self.kinds.iter().map(|k| k.ball).collect();
        if !self.shown.is_empty() {
            b.resize(SHOWN, none);
            b.extend(self.shown.iter().map(|k| k.ball));
        }
        b
    }
    /// How big a kind is, m: its least, how much more at its most (`things::sized`).
    pub fn sized(&self, kind: usize) -> [f64; 2] {
        self.get(kind).map_or([0.0; 2], |k| k.sized)
    }
    /// What stops a walker of a kind, its radius at its foot for a model a metre high: a barrel's body; none of the others, walked through as plants are.
    pub fn foot(&self, kind: usize) -> Option<f64> {
        self.get(kind).filter(|k| k.form == LowForm::Barrel).map(|k| 0.5 * k.part * k.scale)
    }
    /// Each kind's look at this moment of its year, the north's and the south's `later` more: told again as the season goes on.
    pub fn looks(&mut self, queue: &wgpu::Queue, scene: &Scene, (phase, later): (f64, f64)) {
        if (self.kinds.is_empty() && self.shown.is_empty()) || self.told.is_some_and(|t| (t - phase).abs() < 1e-4) {
            return;
        }
        self.told = Some(phase);
        let world = self.kinds.iter().zip(&mut self.numbers).enumerate();
        let shown = self.shown.iter().zip(&mut self.shown_numbers).enumerate().map(|(i, kn)| (SHOWN + i, kn));
        for (i, (k, n)) in world.chain(shown) {
            for (h, at) in [phase, phase + later].into_iter().enumerate() {
                let look = k.look(at, Some(&self.blooms));
                year_told(n, h, &look);
                self.block.looks[2 * i + h] = speck(k.skin, &look);
            }
            scene.sown_year_told(queue, i, n);
        }
        scene.sown_told(queue, &self.block);
    }
}

/// Their block, but for their looks: each one's ball, its scale, how it is turned and by how much it strays; the world's, then those shown apart.
fn block_of(kinds: &[LowCactus], shown: &[LowCactus]) -> Kinds {
    let mut b = Kinds::zeroed();
    let shown = shown.iter().enumerate().map(|(i, k)| (SHOWN + i, k));
    for (i, k) in kinds.iter().take(SHOWN).enumerate().chain(shown).filter(|(i, _)| *i < MANY) {
        let (turned, spread) = match k.form {
            LowForm::Barrel => (Turned::ToTheSun, forms::flora::cacti::LEAN_SPREAD),
            LowForm::Pads => (Turned::EastWest, PADS_SPREAD),
            LowForm::Globes | LowForm::Cholla => (Turned::Any, 0.0),
        };
        let c = k.ball.centre;
        b.balls[i] = [c[0], c[1], c[2], k.ball.radius].map(|v| v as f32);
        b.own[i] = [k.scale as f32, f32::from(turned as u8), spread as f32, 0.0];
        b.looks[2 * i] = [k.skin[0] as f32, k.skin[1] as f32, k.skin[2] as f32, 1.0];
        b.looks[2 * i + 1] = b.looks[2 * i];
    }
    b
}
/// A kind's picture's look far off (as `forms::flora::year::speck` a plant's): its skin in its tones now, always seen.
fn speck(skin: [f64; 3], now: &LookNow) -> [f32; 4] {
    let c: [f64; 3] = core::array::from_fn(|c| skin[c] * 0.5 * (now.tone_a[c] + now.tone_b[c]) * now.leaves);
    [c[0] as f32, c[1] as f32, c[2] as f32, 1.0]
}

#[cfg(test)]
mod tests {
    use super::*;
    use forms::flora::cacti::{LOW_FORMS, LowCactus};
    use forms::place::{TreePlace, TreeWorld};

    /// A world's four low cacti, one of each form, as a hot desert's (forms/tests/cacti.rs).
    fn four_kinds() -> Vec<LowCactus> {
        let world = TreeWorld { gravity: 1.0, pressure: 1.0, mass: 29.0, oxygen: 0.21, co2: 420.0, star: 5778.0, sun: 1.0, harsh: 0.0 };
        let place = TreePlace { warmth: [32.0, 24.0, 13.0, 22.0], rain: [0.2, 0.1, 0.15, 0.05], drying: 2.2, wind: 3.0, open: 0.9 };
        LOW_FORMS.iter().enumerate().map(|(k, (_, form))| LowCactus::of(*form, 3000 + k as u32, &place, &world)).collect()
    }

    /// A world with low cacti puts them on the card as kinds 43 on, after today's 43, which keep theirs (the things' word has six bits for it):
    /// each its model in full, its numbers in its block (its ball, its scale, how it is turned), none for a kind it has not.
    #[test]
    fn a_world_s_low_cacti_are_its_kinds_after_today_s() {
        assert_eq!((AT, forms::things::MANY, crate::quarry::LAYERS), (43, 43, AT + forms::flora::cacti::MOST));
        let kinds = four_kinds();
        let made = made(&kinds);
        let mut s = Sown::new(forms::flora::year::BLOOMS.map(|b| b[0]));
        assert_eq!(s.take(kinds.clone(), &made), 43..47);
        for (i, (k, m)) in kinds.iter().zip(&made).enumerate() {
            let kind = AT + i;
            let full = k.made().full;
            assert_eq!(m.triangles.len(), full.len() / STRIDE, "{}: every corner of its full model", k.name());
            assert!(m.corners.len() < full.len() && m.corners.len() % STRIDE == 0, "{}: its corners told once", k.name());
            assert_eq!(m.numbers.u_bark, three(k.skin), "{}: its skin its bark", k.name());
            assert_eq!(s.ball(kind), (k.ball.centre, k.ball.radius));
            assert_eq!(s.sized(kind), k.sized);
            let p = s.painted(kind);
            assert_eq!((p.which, p.u_scale, p.u_meanLeaf), (kind as u32, k.scale as f32, three(k.skin)));
            let b = &s.block;
            assert_eq!(b.balls[i], [k.ball.centre[0] as f32, k.ball.centre[1] as f32, k.ball.centre[2] as f32, k.ball.radius as f32]);
            let turned = match k.form {
                LowForm::Barrel => Turned::ToTheSun,
                LowForm::Pads => Turned::EastWest,
                _ => Turned::Any,
            };
            assert_eq!(b.own[i][..2], [k.scale as f32, f32::from(turned as u8)], "{}", k.name());
            assert_eq!(s.foot(kind).is_some(), k.form == LowForm::Barrel, "{}: only a barrel stops a walker", k.name());
        }
        assert!(s.block.balls[4..].iter().all(|b| *b == [0.0; 4]) && s.ball(47).1 == 0.0 && s.ball(42).1 == 0.0, "none of a kind it has not");
        // (A world with none: no kind, its block empty.)
        assert_eq!(s.take(Vec::new(), &[]), 43..43);
        assert_eq!(*s.block, Kinds::zeroed());
    }

    /// Kinds shown apart (the Ascended Editor's) lie past the world's own, from `AT + SHOWN`, whatever the world has: each its ball and its numbers
    /// in its block's slot; the world's own kept as they were, and kept when the world's are put again.
    #[test]
    fn kinds_shown_apart_lie_past_the_world_s_own() {
        let kinds = four_kinds();
        let made = made(&kinds);
        let mut s = Sown::new(forms::flora::year::BLOOMS.map(|b| b[0]));
        s.take(kinds[..2].to_vec(), &made[..2]);
        assert_eq!(s.keep_shown(kinds.clone(), &made), AT + SHOWN..AT + SHOWN + 4);
        const { assert!(SHOWN >= forms::flora::cacti::MOST && AT + SHOWN + 4 <= AT + MANY, "past any world's own, within the things' six bits") };
        for (i, k) in kinds.iter().enumerate() {
            assert_eq!(s.ball(AT + SHOWN + i), (k.ball.centre, k.ball.radius), "{}", k.name());
            assert_eq!(s.block.own[SHOWN + i][0], k.scale as f32, "{}", k.name());
        }
        let balls = s.balls();
        assert_eq!(balls.len(), SHOWN + 4);
        assert!(balls[2..SHOWN].iter().all(|b| b.radius == 0.0) && balls[0] == kinds[0].ball && balls[SHOWN + 3] == kinds[3].ball);
        // (The world's own put again: those shown apart kept.)
        s.take(kinds[..1].to_vec(), &made[..1]);
        assert_eq!((s.kinds(), s.shown_kinds()), (AT..AT + 1, AT + SHOWN..AT + SHOWN + 4));
        assert_eq!(s.block.balls[SHOWN + 1][3], kinds[1].ball.radius as f32);
        assert_eq!(s.ball(AT + 1).1, 0.0, "none of a kind neither has");
    }

    /// Far off a kind is its skin in its tones now, always seen.
    #[test]
    fn a_kind_far_off_is_its_skin() {
        let k = &four_kinds()[0];
        for phase in [0.0, 0.3, 0.6, 0.9] {
            let l = k.look(phase, None);
            let s = speck(k.skin, &l);
            assert!(s[3] == 1.0 && (0..3).all(|c| (f64::from(s[c]) - k.skin[c]).abs() < 1e-3), "{phase}: {s:?}");
        }
    }
}
