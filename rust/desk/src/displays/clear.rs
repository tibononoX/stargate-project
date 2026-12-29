//! REFERENCE BODY, hovering: the clear places near where the jumper may set down, one of them in hand; the way over to the one it is set down on (rust/docs/systems/
//! the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/06-the-displays.md, step 6; the mockup's `spots`, `hoverLand` and `landing`). Which are clear is looked for a few
//! places a frame, over and over, by the rule the landing itself is told by (`hud_relief.rs`), for the jumper as it faces; they are laid on the hologram of its ground
//! (`hud_holo.rs`). No frame asks for memory.
use core::fmt::Write;

use sim::craft::Craft;
use world::moment::Chart;
use world::worlds::Which;

use super::hand::P2;
use super::under::{Below, Facts, air};
use super::{Told, hand::mix};
use crate::hud_edge::Mode;
use crate::hud_holo::View;
use crate::hud_land::cover_name;
use crate::hud_painter::{AMBER, Align, GOLD, GREEN, Ink, PALE, Painter, Pen, WHITE};
use crate::hud_relief::{Landing, Relief, STEEP};
use crate::hud_signs::{Sign, way};
use crate::hud_stands::{Room, Stands};
use crate::onland::{Print, colours};

/// The places tried: so far apart, so many each way round where it is.
const CELL: f64 = 2.2;
const OUT: i64 = 9;
const SIDE: usize = 2 * OUT as usize + 1;
/// None farther than so far; so many at the most.
const NEAR: f64 = 20.0;
const MOST: usize = 5;
/// So many tried a frame; so many things standing near them kept, so far round where it is.
const TRIED: usize = 40;
const STANDS: usize = 512;
const ROUND: f64 = 34.0;
/// Over it: so near its middle, m; down: so little over the ground.
const OVER: f64 = 0.7;
const DOWN: f64 = 0.05;
/// Down so near the place it was guided to, m, it is reached; up again so high, it is guided there no more.
const REACHED: f64 = 2.0;
const UP: f64 = 3.0;
/// Its own outline on the land is where it will be in so long, s, no farther on than so far, m; drifting slower, m/s, it is where it is.
const SOON: f64 = 1.0;
const LEADS: f64 = 15.0;
const DRIFTS: f64 = 0.3;
/// A ship's outline has so many corners at the most (`Spec::outline`).
const CORNERS: usize = 16;
/// What stands in its way that its mark shows, so many at the most.
const SHOWN: usize = 4;

/// Each clear place at least so far from the last, m: a ship's length, nearly.
fn apart(craft: Craft) -> f64 {
    0.82 * craft.numbers().room[2]
}
/// What refuses its own outline on the land, where that is: what stands in its way (`Room::shows`), and where its ground does (by `Room::points`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Against {
    pub stands: [Option<[f64; 3]>; SHOWN],
    pub ill: [bool; 9],
}
impl Against {
    fn of(r: &Relief, near: &[Stands], room: &Room) -> Against {
        let mut to = Against::default();
        for (t, s) in to.stands.iter_mut().zip(near.iter().filter(|s| room.holds(s))) {
            *t = Some(room.shows(s));
        }
        to.ill = room.points().map(|q| r.wet(q) == Some(true) || r.slope(q).is_some_and(|s| s > STEEP));
        to
    }
}

type Key = [i64; 2];
fn at([i, j]: Key) -> P2 {
    [(i as f64 + 0.5) * CELL, (j as f64 + 0.5) * CELL]
}
fn slot([i, j]: Key) -> usize {
    (j.rem_euclid(SIDE as i64) * SIDE as i64 + i.rem_euclid(SIDE as i64)) as usize
}

pub struct State {
    of: Option<(Which, Chart)>,
    slots: [Option<(Key, bool)>; SIDE * SIDE],
    next: usize,
    near: Vec<Stands>,
    spots: [(f64, Key); MOST],
    many: usize,
    /// The one in hand, the one it is guided to.
    hand: Option<Key>,
    guide: Option<Key>,
    /// It has set down there.
    reached: bool,
    /// Where it is, how high over the ground, m; whether it may set down there.
    room: Room,
    high: f64,
    landing: Option<Landing>,
    now: f64,
    /// The outlines it has on the land this frame (`on_land`, read by `onland.rs`): its own, a clear place's.
    pub(crate) prints: [Option<Print>; 2],
    /// What refuses the first, if anything does.
    pub(crate) against: Against,
}
impl Default for State {
    fn default() -> State {
        State {
            of: None,
            slots: [None; SIDE * SIDE],
            next: 0,
            near: Vec::new(),
            spots: [(0.0, [0; 2]); MOST],
            many: 0,
            hand: None,
            guide: None,
            reached: false,
            room: Room { at: [0.0; 2], ahead: [0.0, -1.0], ..Room::default() },
            high: 0.0,
            landing: None,
            prints: [None; 2],
            against: Against::default(),
            now: 0.0,
        }
    }
}
impl State {
    pub fn called(&mut self) {
        self.hand = None;
    }
    pub fn step(&mut self, dt: f64) {
        self.now += dt;
    }
    fn list(&self) -> &[(f64, Key)] {
        &self.spots[..self.many]
    }
    fn index(&self) -> usize {
        self.list().iter().position(|s| Some(s.1) == self.hand).unwrap_or(0)
    }
    /// Another of the clear places; none while it is guided to one.
    pub fn aside(&mut self, by: isize) {
        if self.guide.is_none() && self.many > 0 {
            let i = self.index().saturating_add_signed(by).min(self.many - 1);
            self.hand = Some(self.spots[i].1);
        }
    }
    /// Guided to the one in hand; or no more.
    pub fn done(&mut self) {
        self.guide = if self.guide.is_some() { None } else { self.list().get(self.index()).map(|s| s.1) };
    }
    pub fn does(&self) -> [Option<&'static str>; 2] {
        match (self.guide, self.many) {
            (Some(_), _) => [None, Some("No more landing there")],
            (None, 0) => [None, None],
            _ => [Some("Another clear place"), Some("Set down there")],
        }
    }
    /// A frame hovering: a few places tried by what is known of the ground and of what stands there; those near listed, the nearest first.
    pub fn beat(&mut self, r: &Relief, room: &Room, (of, high, landing): ((Which, Chart), f64, Option<Landing>)) {
        if self.of != Some(of) {
            (self.of, self.hand, self.guide, self.many) = (Some(of), None, None, 0);
            self.slots.fill(None);
        }
        (self.room, self.high, self.landing) = (*room, high.max(0.0), landing);
        self.reached = self.guide.is_some() && (self.reached || self.down());
        if self.reached && self.high > UP {
            (self.guide, self.reached) = (None, false);
        }
        self.near.clear();
        self.near.reserve(STANDS);
        self.near.extend(r.stands_round(room.at, ROUND).take(STANDS).copied());
        let middle = room.at.map(|v| (v / CELL).floor() as i64);
        let key = |k: usize| [middle[0] + (k % SIDE) as i64 - OUT, middle[1] + (k / SIDE) as i64 - OUT];
        for _ in 0..TRIED {
            let k = key(self.next);
            self.next = (self.next + 1) % (SIDE * SIDE);
            self.slots[slot(k)] = fits(r, &self.near, &Room { at: at(k), ..*room }).map(|f| (k, f));
        }
        let mut all = [(f64::INFINITY, [0; 2]); SIDE * SIDE];
        let mut n = 0;
        for k in (0..SIDE * SIDE).map(key) {
            let d = (at(k)[0] - room.at[0]).hypot(at(k)[1] - room.at[1]);
            if d < NEAR && self.slots[slot(k)] == Some((k, true)) {
                all[n] = (d, k);
                n += 1;
            }
        }
        all[..n].sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        self.many = 0;
        for s in &all[..n] {
            let (p, few) = (at(s.1), self.list());
            if few.iter().all(|f| (at(f.1)[0] - p[0]).hypot(at(f.1)[1] - p[1]) > apart(room.craft)) {
                self.spots[self.many] = *s;
                self.many += 1;
                if self.many == MOST {
                    break;
                }
            }
        }
    }
    /// How far right of it and ahead of it a place is, m.
    fn own(&self, p: P2) -> P2 {
        let (d, [fx, fz]) = ([p[0] - self.room.at[0], p[1] - self.room.at[1]], self.room.ahead);
        [-d[0] * fz + d[1] * fx, d[0] * fx + d[1] * fz]
    }
    fn guided(&self) -> Option<(P2, bool)> {
        self.guide.map(|g| {
            let o = self.own(at(g));
            (o, o[0].hypot(o[1]) < OVER)
        })
    }

    /// Whether it stands where it was guided to, near enough, and may.
    fn down(&self) -> bool {
        self.high < DOWN && self.landing == Some(Landing::Clear) && self.guided().is_some_and(|(o, _)| o[0].hypot(o[1]) < REACHED)
    }

    /// What of it lies on the land itself (`onland.rs`), its going over the land (m/s, on the chart), the display so far out: its own outline, where it will be in a
    /// second, by the rule the landing is told by; the clear place the hologram has: the one it is guided to, the one in hand, the nearest where it may not set down.
    pub fn on_land(&self, r: &Relief, going: P2, out: f64) -> ([Option<Print>; 2], Against) {
        let fast = going[0].hypot(going[1]);
        let lead = if fast > DRIFTS { SOON.min(LEADS / fast) } else { 0.0 };
        let there = Room { at: [self.room.at[0] + lead * going[0], self.room.at[1] + lead * going[1]], ..self.room };
        let landing = if lead > 0.0 { judged(r, &self.near, &there) } else { self.landing };
        let refused = |l: Option<Landing>| matches!(l, Some(Landing::Refused(_)));
        let [clear, not] = colours(self.room.craft);
        let of = |at: P2, colour: [f32; 3], refused: bool, strong: f64| Print { at, ahead: self.room.ahead, colour, refused, strong };
        let own = match landing {
            Some(Landing::Clear) => of(there.at, clear, false, 1.0),
            Some(Landing::Refused(_)) => of(there.at, not, true, 1.0),
            None => of(there.at, PALE, false, 0.4),
        };
        let shown = |k: Key, colour, strong| of(at(k), colour, false, strong);
        let place = match (self.guide.zip(self.guided()), out > 0.3) {
            (Some((k, (_, ok))), _) => Some(shown(k, if ok { clear } else { WHITE }, 0.9)),
            (None, true) => self.list().get(self.index()).map(|s| shown(s.1, WHITE, 0.7)),
            (None, false) => self.list().first().filter(|_| refused(self.landing)).map(|s| shown(s.1, clear, 0.7)),
        };
        ([Some(own), place], if own.refused { Against::of(r, &self.near, &there) } else { Against::default() })
    }

    /// On the hologram of its ground (`v`), the display so far out: the clear places, the one in hand white; or the one it is guided to, the way over to it.
    pub fn lay(&self, p: &mut Painter, v: &View, r: &Relief, out: f64) {
        let edge = |o: P2| {
            let l = o[0].hypot(o[1]).max(1e-6);
            v.edge([o[0] / l, o[1] / l])
        };
        let inside = |o: P2| o[0].hypot(o[1]) < edge(o) - 2.0;
        let on = |o: P2, up: f64| v.seen(v.at(o, r.height(v.chart(o)).map_or(0.0, |g| g - v.under) + up)).map(|w| w.0);
        let print = |p: &mut Painter, o: P2, pen: &Pen| {
            let (mut points, outline) = ([[0.0; 2]; CORNERS], self.room.craft.spec().outline);
            for (q, f) in points.iter_mut().zip(outline) {
                let Some(w) = on([o[0] + f[0], o[1] + f[1]], 0.05) else { return };
                *q = w;
            }
            p.path(&points[..outline.len()], pen, true);
        };
        if let Some((o, ok)) = self.guided() {
            let ok = ok || self.down();
            let colour = if ok { GREEN } else { WHITE };
            if inside(o) {
                print(p, o, &Pen { colour, alpha: 1.0, width: 1.8, edge: 1.0, glow: 8.0 });
            }
            if !ok {
                // (Dashes that run from under it to the place, as far as the hologram goes.)
                let reach = edge(o) / o[0].hypot(o[1]).max(1e-6);
                let end = o.map(|c| c * reach.min(1.0));
                let long = end[0].hypot(end[1]);
                let each = 0.09 * v.radius;
                let mut s = -each + (self.now * 0.27 * v.radius).rem_euclid(each);
                while s < long {
                    let place = |s: f64| on([0, 1].map(|k| end[k] * (s / long).clamp(0.0, 1.0)), 0.1);
                    if let (Some(a), Some(b)) = (place(s), place(s + 0.5 * each)) {
                        p.line(a, b, &Pen { colour: WHITE, alpha: 1.0, width: 1.4, edge: 1.0, glow: 2.0 });
                    }
                    s += each;
                }
            }
            if let (Some(a), Some(b)) = (v.seen(v.at([0.0; 2], self.high)), on([0.0; 2], 0.0)) {
                p.line(a.0, b, &Pen { colour: if ok { GREEN } else { GOLD }, alpha: 0.8, width: 1.0, edge: 1.0, glow: 1.0 });
            }
            return;
        }
        let told = out > 0.3;
        if !told && self.landing == Some(Landing::Clear) {
            return;
        }
        let hand = self.index();
        // (The one in hand first: from high up they are so near one another on the hologram that only some of their numbers can be read.)
        let (mut said, mut many) = ([[0.0; 2]; MOST], 0);
        let order = core::iter::once(hand).chain((0..self.many).filter(|i| *i != hand)).filter(|i| *i < self.many);
        for i in order {
            let o = self.own(at(self.spots[i].1));
            if !inside(o) || (!told && i > 0) {
                continue;
            }
            let by = told && i == hand;
            let colour = if by { WHITE } else { GREEN };
            print(p, o, &Pen { colour, alpha: if by { 1.0 } else { 0.6 }, width: if by { 1.7 } else { 1.0 }, edge: 1.0, glow: if by { 6.0 } else { 1.0 } });
            if told
                && self.many > 1
                && let Some([x, y]) = on(o, 0.05)
                && said[..many].iter().all(|q: &P2| (q[0] - x).hypot(q[1] - y) > 13.0 * p.unit)
            {
                said[many] = [x, y];
                many += 1;
                let mut w = crate::hud_painter::Words::default();
                let _ = write!(w, "{}", i + 1);
                let size = if by { 12.0 } else { 10.5 };
                p.grown([x, y + 4.0 * p.unit], w.as_str(), size, &Ink { size: 0, colour, alpha: 1.0, spacing: 0.0 }, Align::Middle);
            }
        }
    }
    /// What is said of them; `cover`, what covers the ground under it.
    pub fn facts(&self, b: &Below<'_>, t: &Told<'_>) -> Facts {
        debug_assert_eq!(t.mode, Mode::Hover);
        let mut f = Facts::new(WHITE);
        if let Some((o, ok)) = self.guided() {
            if self.down() {
                (f.colour, f.signs) = (GREEN, [Some(Sign::Clear), Some(Sign::Ramp), None]);
                return f;
            }
            if ok && self.high >= DOWN {
                (f.colour, f.signs[0]) = (GREEN, Some(Sign::Down));
                let _ = write!(f.name, "{:.1} m", self.high);
                return f;
            }
            // (How far ahead or back, to the right or the left, it still is; how high.)
            f.signs = [Some(if o[1] > 0.0 { Sign::Up } else { Sign::Down }), Some(if o[0] > 0.0 { Sign::Right } else { Sign::Left }), Some(Sign::Over)];
            let _ = write!(f.name, "{:.1} m", o[1].abs());
            let _ = write!(f.lines[0].0, "{:.1} m", o[0].abs());
            let _ = write!(f.lines[1].0, "{:.1} m", self.high.max(0.0));
            f.lines[0].1 = WHITE;
            return f;
        }
        let i = self.index();
        let Some(s) = self.list().get(i) else {
            (f.colour, f.signs[0]) = (AMBER, Some(Sign::Refused));
            let _ = write!(f.name, "{NEAR:.0} m");
            return f;
        };
        (f.colour, f.signs[0]) = (GREEN, Some(Sign::Clear));
        let _ = write!(f.name, "{} / {}", i + 1, self.many);
        f.signs[1] = Some(if s.0 < 1.2 { Sign::Down } else { way(self.own(at(s.1))) });
        if s.0 >= 1.2 {
            let _ = write!(f.lines[0].0, "{:.0} m", s.0);
        }
        let here = b.land.here(b.up);
        f.lines[1].0 = super::point::small(if here.sea { "Sea" } else { cover_name(here.cover) });
        if t.air.is_some() {
            let _ = write!(f.lines[1].0, " · ");
            air(&mut f.lines[1].0, t, b);
        }
        f
    }
    /// Whether it may set down where it is; none: not known yet.
    pub fn landing(&self) -> Option<Landing> {
        self.landing
    }
    /// The nearest clear place, where it may not set down where it is: how far and which way.
    pub fn nearest(&self) -> Option<(f64, Sign)> {
        let s = self.list().first().filter(|_| matches!(self.landing, Some(Landing::Refused(_))))?;
        Some((s.0, way(self.own(at(s.1)))))
    }
}
/// Whether it may set down there: nothing stands in its room, its ground dry and level enough; none, not all of its ground known.
fn fits(r: &Relief, near: &[Stands], room: &Room) -> Option<bool> {
    judged(r, near, room).map(|l| l == Landing::Clear)
}
/// The same, and what refuses it (`Relief::landing`'s words).
fn judged(r: &Relief, near: &[Stands], room: &Room) -> Option<Landing> {
    if let Some(s) = near.iter().find(|s| room.holds(s)) {
        return Some(Landing::Refused(s.what));
    }
    for q in room.points() {
        if r.wet(q)? {
            return Some(Landing::Refused("WATER"));
        }
        if r.slope(q)? > STEEP {
            return Some(Landing::Refused("TOO STEEP"));
        }
    }
    Some(Landing::Clear)
}
/// How large the hologram's block is at each of the three reaches, m: about what its height asks for (`auto`, a place among the relief's radii); and which of the relief's radii
/// is read for it.
pub fn reach(auto: usize, at: f64) -> (f64, usize) {
    use crate::hud_relief::RADII;
    let r = RADII[auto];
    let k = at.clamp(0.0, 2.0);
    let far = if k < 1.0 { mix(0.56, 1.0, k) } else { k } * r;
    (far, if k > 1.02 { (auto + 1).min(RADII.len() - 1) } else { auto })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud_relief::RADII;
    use crate::hud_stands::{Form, SHARES};

    fn tree(at: P2) -> Stands {
        Stands { at, foot: 0.0, form: Form::Crown { low: 4.0, high: 8.0, wide: 2.0, trunk: 0.4 }, what: "TREES", drawn: true, tree: None }
    }
    /// Over level ground with these trees, at `spot`, facing -z: the state after enough frames.
    fn over(trees: &[P2], spot: P2) -> State {
        seen(trees, spot).1
    }
    fn seen(trees: &[P2], spot: P2) -> (Relief, State) {
        let of = (Which::gate(3000), Chart::default());
        let (mut r, mut s) = (Relief::default(), State::default());
        while r.beat((of.0, of.1, 0), spot, &mut |_| Some((0.0, false))) > 0 {}
        let room = Room { at: spot, ahead: [0.0, -1.0], ..Room::default() };
        // (Each tree told in one share alone, as the game tells them.)
        for k in 0..SHARES {
            r.stood(&room, &mut |out| trees.iter().filter(|_| k == 0).for_each(|t| out(tree(*t))));
        }
        let landing = r.landing(&room);
        for _ in 0..=SIDE * SIDE / TRIED {
            s.beat(&r, &room, (of, 3.0, landing));
        }
        (r, s)
    }

    /// Its outline on the land says what the hologram does: refused over a trunk, the nearest clear place beside it green; clear where it drifts to in a second,
    /// out of the trees; the one in hand as the display is out, the one it is guided to till it is let go.
    #[test]
    fn the_outline_on_the_land_is_judged_as_the_hologram_s() {
        let (r, mut s) = seen(&[[3.0, -7.0], [1.0, -4.0]], [3.0, -7.0]);
        let [clear, not] = colours(Craft::Jumper);
        let told = |s: &State, going: P2, out: f64| s.on_land(&r, going, out).0.map(|q| q.expect("both"));
        let [own, place] = told(&s, [0.0; 2], 0.0);
        assert!(s.landing.is_some_and(|l| l != Landing::Clear) && own.refused && own.colour == not && own.at == [3.0, -7.0]);
        assert!(!place.refused && place.colour == clear && place.at == at(s.spots[0].1));
        let [own, _] = told(&s, [9.0, 0.0], 0.0);
        assert!(!own.refused && own.colour == clear && own.at == [12.0, -7.0]);
        // (What is in the way is shown where it is: a trunk right under it, one two metres to its left and three behind. Over the clear place, nothing.)
        let against = s.on_land(&r, [0.0; 2], 0.0).1;
        assert_eq!(against.stands.iter().flatten().map(|a| [a[0], a[1]]).collect::<Vec<_>>(), [[0.0, 0.0], [-2.0, -3.0]]);
        assert!(against.ill == [false; 9] && s.on_land(&r, [9.0, 0.0], 0.0).1 == Against::default());
        s.aside(1);
        assert_eq!(told(&s, [0.0; 2], 1.0)[1].at, at(s.spots[s.index()].1));
        s.done();
        assert_eq!(told(&s, [0.0; 2], 0.0)[1].colour, WHITE);
        // (In the open it is clear, and no other place is shown for it.)
        let (r, s) = seen(&[], [3.0, -7.0]);
        let [own, place] = s.on_land(&r, [0.0; 2], 0.0).0;
        assert!(own.is_some_and(|q| !q.refused) && place.is_none());
    }

    /// In the open the nearest is right under it, none within a jumper's length of another, five at the most; every one is where it may set down.
    #[test]
    fn the_clear_places_are_the_nearest_and_apart() {
        let s = over(&[], [3.0, -7.0]);
        assert_eq!(s.many, MOST);
        assert!(s.spots[0].0 < CELL && s.list().windows(2).all(|w| w[0].0 <= w[1].0));
        for (i, a) in s.list().iter().enumerate() {
            for b in &s.list()[i + 1..] {
                assert!((at(a.1)[0] - at(b.1)[0]).hypot(at(a.1)[1] - at(b.1)[1]) > apart(Craft::Jumper));
            }
        }
        // (A trunk under it: it may not set down there, the nearest is told, and which way.)
        let trees = [[3.0, -7.0], [1.0, -4.0]];
        let s = over(&trees, [3.0, -7.0]);
        let (d, _) = s.nearest().expect("one near");
        assert!(d > 1.0 && d < 12.0, "{d}");
        for k in s.list() {
            assert!(trees.iter().all(|t| !Room { at: at(k.1), ahead: [0.0, -1.0], ..Room::default() }.holds(&tree(*t))));
        }
    }
    /// The next is taken in hand and kept as it moves; guided to it, it is the same until it is let go.
    #[test]
    fn one_is_guided_to_until_let_go() {
        let mut s = over(&[], [0.0; 2]);
        s.aside(1);
        s.aside(1);
        assert_eq!(s.index(), 2);
        let to = s.spots[2].1;
        s.done();
        s.aside(1);
        assert_eq!((s.guide, s.does()), (Some(to), [None, Some("No more landing there")]));
        s.done();
        assert_eq!((s.guide, s.does()[1]), (None, Some("Set down there")));
    }
    /// Set down a little beside the place it was guided to, it is down; gone up again, it is guided there no more; on the ground elsewhere, it still is.
    #[test]
    fn once_down_the_landing_is_over() {
        let of = (Which::gate(3000), Chart::default());
        let r = Relief::default();
        let mut s = over(&[], [0.0; 2]);
        s.done();
        let to = at(s.guide.expect("one near"));
        let beat = |s: &mut State, beside: f64, high: f64| s.beat(&r, &Room { at: [to[0] + beside, to[1]], ahead: [0.0, -1.0], ..Room::default() }, (of, high, Some(Landing::Clear)));
        beat(&mut s, 9.0, -0.02);
        beat(&mut s, 9.0, 5.0);
        assert!(s.guide.is_some() && !s.down(), "it was not there");
        beat(&mut s, 1.0, 2.0);
        assert!(!s.down());
        beat(&mut s, 1.0, -0.02);
        assert!(s.down() && s.high == 0.0);
        beat(&mut s, 1.0, 1.0);
        assert!(s.guide.is_some());
        beat(&mut s, 1.0, UP + 0.1);
        assert_eq!((s.guide, s.reached), (None, false));
    }
    /// Which way a place is: ahead is the way its nose goes.
    #[test]
    fn a_place_is_told_by_its_side() {
        let s = State { room: Room { at: [10.0, 20.0], ahead: [0.0, -1.0], ..Room::default() }, ..State::default() };
        assert_eq!(s.own([10.0, 12.0]), [0.0, 8.0]);
        assert_eq!([s.own([10.0, 12.0]), s.own([15.0, 20.0]), s.own([10.0, 25.0]), s.own([5.0, 19.0])].map(way), [Sign::Up, Sign::Right, Sign::Down, Sign::Left]);
    }
    /// The middle reach is the one its height asks for; wider, the next of the relief's radii is read, which holds it.
    #[test]
    fn its_reaches_are_about_its_height_s() {
        assert_eq!(reach(0, 1.0), (RADII[0], 0));
        assert!((reach(0, 0.0).0 - 14.0).abs() < 1e-9);
        assert_eq!(reach(0, 2.0), (RADII[1], 1));
        for k in 0..RADII.len() - 1 {
            let (far, of) = reach(k, 2.0);
            assert!(far <= RADII[of]);
        }
    }
}
