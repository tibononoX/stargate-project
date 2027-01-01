//! A world's own stones (the plant maker's slice 5, docs/plant-maker-plan/06-stones.md; `forms::rocks`), made on the jobs' threads with what lies among
//! its trees (`quarry.rs`): each kind's few forms at their levels, put on the card as models of their own (`draw::stones::slot`); their numbers in their
//! block; which of them one lying is drawn by, whole near, its middle level farther; their shapes, as whoever walks meets them.
use std::sync::Arc;

use base::bytemuck::Zeroable;
use base::num::V2;
use draw::bound::made::Painted;
use draw::scene::Scene;
use draw::sown::MANY;
use draw::stones::{FORMS, Kinds, Level, ROWS, slot};
use draw::strewn::{Drawn, Model, Triangles};
pub use forms::rocks::kinds::Stone;
use forms::rocks::families::Family;
use forms::rocks::shape::Shape;
use forms::rocks::whole::{Form, form_of};
use forms::things::Ball;
use sim::met::Lies;

use crate::dress::Dress;
use crate::lips::{Footing, footing};

/// Between so many pixels across, a stone's whole model gives way to its middle level (draw/shaders/stones/kinds.wgsl `stoneLess_`): over a step or two
/// of whoever walks to it, or it stood there in dots for as long as he did.
const LEVELS: [f64; 2] = [122.0, 130.0];
/// From what size on, m, a stone of the small cells throws a shadow, and one meets it.
pub const FELT: f64 = 0.45;
/// How much a stone's middle level adds to the kind it is told by.
const MIDDLE: f32 = 64.0;

/// (As many as a kind may have, each with a place on the card: fewer here, and some would be left out with no word.)
const _: () = assert!(FORMS == forms::rocks::kinds::FORMS_MOST);

/// Each of some kinds' forms made: on a job's thread.
pub fn made<'a>(kinds: impl IntoIterator<Item = &'a Stone>) -> Vec<Vec<Form>> {
    kinds.into_iter().map(|k| (0..k.forms).map(|n| form_of(k, n)).collect()).collect()
}
/// A world's own kinds, each by its thing's number.
pub fn of_world(all: Vec<Stone>) -> Vec<(usize, Stone)> {
    world::numbers::stones::KINDS.into_iter().zip(all).collect()
}

/// A kind kept: its number, itself, its forms' shapes, what each covers of its ground.
pub(crate) type Kept = (usize, Stone, Vec<Arc<Shape>>, Vec<Footing>);
/// A world's own stones on the card; those shown apart (the Ascended Editor's).
pub struct Stones {
    kinds: Vec<Kept>,
    shown: Vec<Kept>,
    block: Box<Kinds>,
    /// What they wear; whether some came since it was last asked for.
    dress: Dress,
    undressed: bool,
}
impl Default for Stones {
    fn default() -> Stones {
        Stones::new(Dress::default())
    }
}
impl Stones {
    pub fn new(dress: Dress) -> Stones {
        Stones { kinds: Vec::new(), shown: Vec::new(), block: Box::new(Kinds::zeroed()), dress, undressed: false }
    }
    /// The pictures they wear that are still to be asked for (`Scene::looks_asked`); none: all are.
    pub fn to_wear(&mut self) -> Option<Vec<draw::looks::Look>> {
        if !std::mem::take(&mut self.undressed) {
            return None;
        }
        self.dress.wear(self.kinds.iter().map(|k| k.1.wears), self.shown.iter().map(|k| k.1.wears))
    }
    /// Those asked last are on the card: worn from now on.
    pub fn worn(&mut self, queue: &draw::writes::Queue, scene: &Scene) {
        self.dress.painted();
        self.tell(queue, scene);
    }
    fn get(&self, kind: usize) -> Option<&Kept> {
        self.kinds.iter().chain(&self.shown).find(|k| k.0 == kind)
    }
    /// The layers of the pictures this world's stones of two families wear; none: it has none, or it is still to be painted.
    pub(crate) fn pictured(&self, of: [Family; 2]) -> [Option<f32>; 2] {
        of.map(|of| {
            let k = self.kinds.iter().find(|k| k.1.family == of)?;
            Some(self.dress.row(&k.1.wears)[0] as f32).filter(|l| *l >= 0.0)
        })
    }
    /// The first layer of the pictures of its caves' own rock; none: it has no such caves, or they are still to be painted.
    pub(crate) fn cave(&self) -> Option<f32> {
        self.dress.cave()
    }
    /// Its world's two mosses, in mats and in tufts, each colour in one number; under 0 where nothing grows, or while they are not painted.
    pub(crate) fn mosses(&self) -> [f64; 2] {
        self.dress.grown()
    }
    /// The things' kinds they are.
    pub fn kinds(&self) -> impl Iterator<Item = usize> + Clone + '_ {
        self.kinds.iter().map(|k| k.0)
    }
    /// The things' kinds those shown apart are.
    pub fn shown_kinds(&self) -> core::ops::Range<usize> {
        crate::sown::SHOWN..crate::sown::SHOWN + self.shown.len()
    }
    /// Its world's, their models given to the scene.
    pub(crate) fn put(&mut self, queue: &draw::writes::Queue, scene: &Scene, kinds: Vec<Kept>) {
        self.kinds = kinds;
        self.undressed = true;
        self.tell(queue, scene);
    }
    /// Kinds shown apart, past the world's own (the Ascended Editor's, any rock and any way whatever its world): as kinds `sown::SHOWN` on, five at the
    /// most; those shown before let go.
    pub fn show(&mut self, card: (&wgpu::Device, &draw::writes::Queue), scene: &mut Scene, kinds: Vec<Stone>, made: Vec<Vec<Form>>) {
        let kinds: Vec<_> = (crate::sown::SHOWN..MANY).zip(kinds).collect();
        modelled(card.0, &kinds, &made).into_iter().for_each(|(at, m)| scene.things.put(at, m));
        self.shown = kept(kinds, made);
        self.undressed = true;
        self.tell(card.1, scene);
    }
    fn tell(&mut self, queue: &draw::writes::Queue, scene: &Scene) {
        *self.block = block_of(self.kinds.iter().chain(&self.shown).map(|k| (k.0, &k.1)), &self.dress);
        scene.stones_told(queue, &self.block);
    }
    /// Each one's ball into those of all the things, by its kind; none of a kind the world has not.
    pub fn balls_into(&self, balls: &mut [Ball]) {
        for (kind, ball) in balls.iter_mut().enumerate() {
            if let Some(k) = self.get(kind) {
                *ball = k.1.ball;
            } else if forms::things::stone_of(kind).is_some() {
                *ball = Ball { centre: [0.0; 3], radius: 0.0 };
            }
        }
    }
    /// The widest of a kind on the big cells, or on the small ones, m: 0 where none lies there.
    pub fn widest(&self, kind: usize, small: bool) -> f64 {
        self.get(kind).and_then(|k| k.1.lots[usize::from(!small)]).map_or(0.0, |l| l.to)
    }
    /// How many forms a kind has; none: no stone's kind.
    pub fn forms(&self, kind: usize) -> usize {
        self.get(kind).map_or(0, |k| k.2.len())
    }
    /// Which of its kind's forms one is, by a chance of its own.
    fn form(k: &Kept, chance: f64) -> usize {
        ((chance * k.2.len() as f64) as usize).min(k.2.len().saturating_sub(1))
    }
    /// The models one is drawn by, seen so many pixels across, each with what it adds to its kind as it is told: its whole model, its middle level, both
    /// while the one gives way to the other. None: no stone's kind.
    pub fn drawn(&self, kind: usize, chance: f64, px: f64) -> Option<[Option<(usize, f32)>; 2]> {
        let k = self.get(kind)?;
        let form = Stones::form(k, chance);
        // (A pixel more either way: the card works out its own.)
        Some([(px > LEVELS[0] - 1.0).then(|| (slot(kind, form, Level::Full), 0.0)), (px < LEVELS[1] + 1.0).then(|| (slot(kind, form, Level::Middle), MIDDLE))])
    }
    /// The model one throws its shadow by into a sun's map: its middle level in the near one, its few faces in the far one.
    pub fn shaded(&self, kind: usize, chance: f64, far: bool) -> Option<usize> {
        let k = self.get(kind)?;
        Some(slot(kind, Stones::form(k, chance), if far { Level::Rough } else { Level::Middle }))
    }
    /// How one is met: its form's shape, how it came to rest.
    pub fn met(&self, kind: usize, chance: f64) -> Option<(&Arc<Shape>, Lies)> {
        let k = self.get(kind)?;
        Some((k.2.get(Stones::form(k, chance))?, Lies { turned: k.1.turned, lean: k.1.lean }))
    }
    /// What one covers of its ground, how it came to rest.
    pub fn footing(&self, kind: usize, chance: f64) -> Option<(&Footing, Lies)> {
        let k = self.get(kind)?;
        Some((k.3.get(Stones::form(k, chance))?, Lies { turned: k.1.turned, lean: k.1.lean }))
    }
    /// The form a kind is painted as for its pictures (`Stone::afar`).
    pub fn afar(&self, kind: usize) -> usize {
        self.get(kind).map_or(0, |k| k.1.afar())
    }
    /// A kind's own numbers as its pictures are painted; its ball.
    pub fn painted(&self, kind: usize) -> Option<(Painted, ([f64; 3], f64))> {
        let ball = self.get(kind)?.1.ball;
        let mut n = Painted::zeroed();
        (n.which, n.u_wide, n.u_pair) = (kind as u32, (2.0 * ball.radius / f64::from(draw::specks::PX)) as f32, V2::new(2, 4));
        Some((n, (ball.centre, ball.radius)))
    }
}
/// Some kinds' forms on the card at their levels, each by the number it is given as: on any thread that has the card.
pub(crate) fn modelled(device: &wgpu::Device, kinds: &[(usize, Stone)], made: &[Vec<Form>]) -> Vec<(usize, Model)> {
    let mut out = Vec::new();
    for ((kind, _), forms) in kinds.iter().zip(made) {
        for (n, f) in forms.iter().enumerate() {
            for (level, m) in [(Level::Full, &f.full), (Level::Middle, &f.middle), (Level::Rough, &f.rough)] {
                out.push((slot(*kind, n, level), Model::of(device, &m.corners, Triangles::Narrow(&m.triangles), Drawn::Stones)));
            }
        }
    }
    out
}
/// Some kinds kept, by their forms' shapes.
pub(crate) fn kept(kinds: Vec<(usize, Stone)>, made: Vec<Vec<Form>>) -> Vec<Kept> {
    let mut out = Vec::with_capacity(kinds.len());
    for ((kind, stone), forms) in kinds.into_iter().zip(made) {
        let (mut shapes, mut footings) = (Vec::with_capacity(forms.len()), Vec::with_capacity(forms.len()));
        for f in forms {
            footings.push(footing(&f.shape, f.buried));
            shapes.push(Arc::new(f.shape));
        }
        out.push((kind, stone, shapes, footings));
    }
    out
}
/// Their block, as draw/shaders/stones/kinds.wgsl has it.
fn block_of<'a>(kinds: impl Iterator<Item = (usize, &'a Stone)>, dress: &Dress) -> Kinds {
    let mut b = Kinds::zeroed();
    let [mat, tufts] = dress.mosses;
    for (kind, k) in kinds.filter(|k| k.0 < MANY) {
        let (p, c, flag) = (&k.paint, k.ball.centre, |on: bool| f64::from(u8::from(on)));
        let rows: [[f64; 4]; ROWS] = [
            [c[0], c[1], c[2], k.ball.radius],
            [p.colour[0], p.colour[1], p.colour[2], flag(p.of_world)],
            [f64::from(k.turned as u8), k.lean, p.sheen, p.polish],
            [p.varnish, p.salt, p.streaks, p.flutes],
            [p.scratches, p.fresh, p.lichen, p.moss],
            [p.lichens[0][0], p.lichens[0][1], p.lichens[0][2], mat],
            [p.lichens[1][0], p.lichens[1][1], p.lichens[1][2], tufts],
            dress.row(&k.wears),
        ];
        for (r, row) in rows.into_iter().enumerate() {
            b.rows[kind * ROWS + r] = row.map(|v| v as f32);
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;
    use forms::rocks::kinds::{Place, Way};

    fn stones() -> Stones {
        let place = Place { mean: 10.0, half: 8.0, wets: 0.4, share: 0.2 };
        let of = |i: u32, f, w| Stone::of(3000 + i, (f, w), &place, (i == 0, true));
        let own = vec![of(0, Family::Volcanic, Way::Field), of(1, Family::Gneiss, Way::Ice)];
        let made = made(&own);
        let kept = |f: Vec<Form>| f.into_iter().map(|f| (footing(&f.shape, f.buried), Arc::new(f.shape))).unzip();
        let kinds = of_world(own).into_iter().zip(made).map(|((k, o), f)| {
            let (footings, shapes) = kept(f);
            (k, o, shapes, footings)
        });
        let kinds = kinds.collect();
        Stones { kinds, ..Default::default() }
    }
    /// One is drawn whole near, by its middle level farther, by both while the one gives way; always by the form it is met as. No other kind is a stone.
    #[test]
    fn a_stone_is_drawn_by_its_levels_and_met_as_the_form_it_is_drawn_as() {
        let s = stones();
        let kind = s.kinds().next().unwrap_or_default();
        let is = |px: f64| s.drawn(kind, 0.4, px).map(|d| d.map(|m| m.is_some()));
        assert_eq!([is(300.0), is(126.0), is(40.0)], [Some([true, false]), Some([true, true]), Some([false, true])]);
        for chance in [0.0, 0.3, 0.6, 0.999] {
            let drawn = s.drawn(kind, chance, 300.0).and_then(|d| d[0]).map(|d| d.0).unwrap_or_default();
            let form = (0..FORMS).find(|f| slot(kind, *f, Level::Full) == drawn).unwrap_or(99);
            assert!(s.met(kind, chance).is_some_and(|(m, _)| Arc::ptr_eq(m, &s.kinds[0].2[form])), "{chance}");
            assert_eq!(s.shaded(kind, chance, true), Some(slot(kind, form, Level::Rough)));
        }
        assert!(s.drawn(13, 0.5, 100.0).is_none() && s.met(43, 0.5).is_none() && s.painted(0).is_none());
        // (The card gives way where the lists do.)
        assert!(include_str!("../../draw/shaders/stones/kinds.wgsl").contains(&format!("clamp(({:.1} - px) / {:.1}, 0.0, 1.0)", LEVELS[1], LEVELS[1] - LEVELS[0])));
    }
    /// Their block: each kind's rows in its place, none of a kind the world has not; a ball none of those numbers has but the world's own.
    #[test]
    fn their_block_has_the_world_s_own_alone() {
        let s = stones();
        let b = block_of(s.kinds.iter().map(|k| (k.0, &k.1)), &s.dress);
        for kind in 0..MANY {
            let own = s.get(kind);
            assert_eq!(b.rows[kind * ROWS][3] > 0.0, own.is_some(), "{kind}");
            if let Some(k) = own {
                assert_eq!(b.rows[kind * ROWS + 1][3] > 0.5, k.1.paint.of_world);
                assert_eq!(b.rows[kind * ROWS + 2][0], k.1.turned as u8 as f32);
                assert!(b.rows[kind * ROWS + 7][0] < 0.0, "none of its pictures is painted yet");
            }
        }
        let mut balls = vec![Ball::NONE; MANY];
        balls[13].radius = 0.4;
        s.balls_into(&mut balls);
        assert!(balls[13].radius == 0.4 && balls[1].radius > 0.0 && balls[3].radius == 0.0 && balls[50].radius == 0.0);
    }
}
