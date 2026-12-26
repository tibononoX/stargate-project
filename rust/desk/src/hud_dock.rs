//! What the HUD marks that is not seen through the glass, docked on its edge (rust/docs/systems/the-jumpers-hud.md, phases 4 and 5; the second
//! round's `dock` in docs/jumper-plan/14-hud/edge.html): where it goes, a destination, where its path meets the ground, out of sight, an arrow at the
//! edge of what is seen through the glass, on the window, pointing its way, its name and how far beside it, inside: clear of the rail, of the sill's
//! tabs and of the display out. Whether a place is seen is asked here alone (`Glass::marked`): it is marked where it is, or docked, never neither.
use crate::hud::{Lens, Pane};
use crate::hud_painter::{Align, Ink, PALE, Painter, Pen};

/// How far in from the window's edge a dock stands, px a point; the step it is sought by, points.
const INSET: f64 = 34.0;
const STEP: f64 = 4.0;
/// How far a dock's words stay from the glass's edge, points: past the rail's lines; the step they are moved in by, so many at most.
const RAIL: f64 = 18.0;
const IN: f64 = 6.0;
const STEPS: usize = 20;

/// What is seen through the glass, this frame: the eye's lens, the plane of the frame's face round the glass as it sees it, the glass's outline on
/// that plane's reckoning (across, up; m), how many of the window's pixels a point is.
pub struct Glass<'a> {
    pub lens: &'a Lens,
    pub rim: &'a Pane,
    pub outline: &'a [[f32; 2]],
    pub unit: f64,
    /// The docks laid this frame, and how many: one is never laid on another.
    taken: core::cell::RefCell<([[f64; 2]; TAKEN], usize)>,
    /// The boxes no dock nor its words are laid on (left, top, right, bottom; px), and how many: the tabs, the display out, the docks' words.
    boxes: core::cell::RefCell<([[f64; 4]; TAKEN], usize)>,
    /// The box of the sill's tabs (px): nothing of the world is marked over their figures.
    tabs: core::cell::Cell<Option<[f64; 4]>>,
}
/// So many docks a frame are kept apart; so far apart (points).
const TAKEN: usize = 16;
const APART: f64 = 130.0;
/// How far round a thing marked on the glass its brackets and its two lines of words go, up and down (points).
const ROUND: f64 = 18.0;
/// A dock is turned about the view's middle so many times at most till it is clear: half round either way.
const TURNS: i32 = 74;
/// Where a way is marked on the window (px): where it is seen through the glass; or docked on its edge, and the way it points there (a unit).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Marked {
    Seen([f64; 2]),
    Docked([f64; 2], [f64; 2]),
}
impl<'a> Glass<'a> {
    pub fn new(lens: &'a Lens, rim: &'a Pane, outline: &'a [[f32; 2]], unit: f64) -> Glass<'a> {
        Glass { lens, rim, outline, unit, taken: Default::default(), boxes: Default::default(), tabs: Default::default() }
    }
    /// Whether a place of the window (px) is seen through the glass: its way from the eye meets the face's plane inside the glass's outline.
    pub fn through(&self, w: [f64; 2]) -> bool {
        let l = self.lens;
        let way = [(w[0] - 0.5 * l.size[0]) / l.focal, (0.5 * l.size[1] - w[1]) / l.focal, 1.0];
        let (o, a, u) = (self.rim.origin, self.rim.across, self.rim.up);
        let n = cross(a, u);
        let d = dot(n, way);
        if d.abs() < 1e-9 {
            return false;
        }
        let t = dot(n, o) / d;
        if t <= 0.0 {
            return false;
        }
        let off = [way[0] * t - o[0], way[1] * t - o[1], way[2] * t - o[2]];
        // (Its reckoning's ways may not be square to each other: across and up solved for.)
        let (aa, au, uu) = (dot(a, a), dot(a, u), dot(u, u));
        let (oa, ou) = (dot(off, a), dot(off, u));
        let det = aa * uu - au * au;
        if det.abs() < 1e-12 {
            return false;
        }
        let p = [(oa * uu - ou * au) / det, (ou * aa - oa * au) / det];
        inside(self.outline, p)
    }
    /// Whether a place (px) is on the window so far in from its edge (points), and seen through the glass.
    fn on(&self, w: [f64; 2], inset: f64) -> bool {
        let (i, size) = (inset * self.unit, self.lens.size);
        w[0] > i && w[1] > i && w[0] < size[0] - i && w[1] < size[1] - i && self.through(w)
    }
    /// Whether what is at a place of the window is marked where it is: seen through the glass, not at the window's very edge.
    pub fn seen(&self, w: [f64; 2]) -> bool {
        self.on(w, INSET)
    }
    /// Whether a box so far round (px) lies on the sill's tabs.
    pub fn on_tabs(&self, b: [f64; 4], round: f64) -> bool {
        self.tabs.get().is_some_and(|k| b[0] - round < k[2] && b[2] + round > k[0] && b[1] - round < k[3] && b[3] + round > k[1])
    }
    /// Whether a thing and its words beside it may be marked at a place of the window: seen there, clear of the sill's tabs.
    pub fn clear_at(&self, w: [f64; 2]) -> bool {
        self.seen(w) && !self.on_tabs([w[0], w[1], w[0], w[1]], ROUND * self.unit)
    }
    /// The same as `marked`, but docked too where it would lie on the sill's tabs.
    pub fn marked_clear(&self, e: [f64; 3]) -> Option<Marked> {
        match self.marked(e) {
            Some(Marked::Seen(w)) if !self.clear_at(w) => self.docked(e).map(|(at, dir)| Marked::Docked(at, dir)),
            m => m,
        }
    }
    /// How far up words that take this box go (px) to be clear of the sill's tabs: they ride over them as what they name goes down beside them.
    pub fn raised(&self, b: [f64; 4]) -> f64 {
        let r = 4.0 * self.unit;
        self.tabs.get().filter(|_| self.on_tabs(b, r)).map_or(0.0, |k| b[3] + r - k[1])
    }
    /// Where a way (as `Lens::turned` gives it: right, up, ahead) is marked: where it is, or docked. None where the view's middle is not through the
    /// glass and the way is not either: nothing is docked while one looks at the cabin.
    pub fn marked(&self, e: [f64; 3]) -> Option<Marked> {
        let w = self.lens.on_window(e);
        if let Some(w) = w.filter(|w| self.seen(*w)) {
            return Some(Marked::Seen(w));
        }
        self.docked(e).map(|(at, dir)| Marked::Docked(at, dir)).or_else(|| w.filter(|w| self.on(*w, 0.0)).map(Marked::Seen))
    }
    /// Where a way not seen is docked, and the way it points there: none where the view's middle is not through the glass.
    fn docked(&self, e: [f64; 3]) -> Option<([f64; 2], [f64; 2])> {
        let (l, unit) = (self.lens, self.unit);
        let c = [0.5 * l.size[0], 0.5 * l.size[1]];
        if !self.through(c) {
            return None;
        }
        let (x, y) = (e[0], -e[1]);
        let n = x.hypot(y);
        let dir = if n < 1e-9 { [0.0, 1.0] } else { [x / n, y / n] };
        let step = STEP * unit;
        // (Out from the middle by long steps till it leaves what is seen, then the last step halved five times: to a point.)
        let out = |dir: [f64; 2]| {
            let seen = |k: f64| self.seen([c[0] + dir[0] * k, c[1] + dir[1] * k]);
            let long = 8.0 * step;
            let mut k = 0.0;
            while seen(k + long) {
                k += long;
            }
            let mut half = long;
            for _ in 0..5 {
                half *= 0.5;
                if seen(k + half) {
                    k += half;
                }
            }
            [c[0] + dir[0] * k, c[1] + dir[1] * k]
        };
        // (Where another dock already is, or the display out, turned a little either way about the middle till it is clear.)
        let mut taken = self.taken.borrow_mut();
        let (laid, count) = &mut *taken;
        let on_kept = |at: [f64; 2]| self.kept([at[0], at[1], at[0], at[1]], 12.0 * unit);
        let free = |at: [f64; 2]| laid[..*count].iter().all(|t| (t[0] - at[0]).hypot(t[1] - at[1]) > APART * unit) && !on_kept(at);
        // (By small steps near its own way, by longer ones past them, all round; none clear: the first at least off what is kept, else its own.)
        let own = out(dir);
        let (mut at, mut off) = (own, None);
        for k in 1..TURNS {
            if free(at) {
                break;
            }
            if off.is_none() && !on_kept(at) {
                off = Some(at);
            }
            let step = f64::from((k + 1) / 2);
            let a = (0.06 * step + 0.08 * (step - 24.0).max(0.0)) * if k % 2 == 0 { -1.0 } else { 1.0 };
            let (s, co) = a.sin_cos();
            at = out([dir[0] * co - dir[1] * s, dir[0] * s + dir[1] * co]);
        }
        if !free(at) {
            at = off.unwrap_or(own);
        }
        if *count < TAKEN {
            laid[*count] = at;
            *count += 1;
        }
        Some((at, dir))
    }
    /// A place on the window no dock is to come near (a bracketed destination's words).
    pub fn take(&self, at: [f64; 2]) {
        let mut taken = self.taken.borrow_mut();
        let (laid, count) = &mut *taken;
        if *count < TAKEN {
            laid[*count] = at;
            *count += 1;
        }
    }
    /// Whether a place (px) is so near one taken.
    pub fn by_taken(&self, w: [f64; 2], r: f64) -> bool {
        let taken = self.taken.borrow();
        taken.0[..taken.1].iter().any(|q| (q[0] - w[0]).hypot(q[1] - w[1]) < r)
    }
    /// A box of the window (left, top, right, bottom; px) no dock nor its words are to be laid on.
    pub fn keep(&self, b: [f64; 4]) {
        let mut boxes = self.boxes.borrow_mut();
        let (laid, count) = &mut *boxes;
        if *count < TAKEN {
            laid[*count] = b;
            *count += 1;
        }
    }
    /// The sill's tabs kept (their box): no dock by them either.
    pub fn keep_tabs(&self, b: [f64; 4]) {
        self.keep(b);
        self.tabs.set(Some(b));
        let ([x0, y0, x1, y1], mut taken) = (b, self.taken.borrow_mut());
        let (y, n) = (0.5 * (y0 + y1), (((x1 - x0) / (100.0 * self.unit)).ceil() as usize).clamp(1, TAKEN / 2));
        for k in 0..=n {
            taken.0[k] = [x0 + (x1 - x0) * k as f64 / n as f64, y];
        }
        taken.1 = n + 1;
    }
    /// Whether a box so far round (px) lies on one kept.
    pub fn kept(&self, b: [f64; 4], round: f64) -> bool {
        let boxes = self.boxes.borrow();
        boxes.0[..boxes.1].iter().any(|k| b[0] - round < k[2] && b[2] + round > k[0] && b[1] - round < k[3] && b[3] + round > k[1])
    }
    /// Whether words that take this box (px) are clear: on the window, off the rail along the glass's edge, on nothing kept.
    fn clear(&self, b: [f64; 4]) -> bool {
        let (u, size) = (self.unit, self.lens.size);
        if b[0] < 6.0 * u || b[1] < 6.0 * u || b[2] > size[0] - 6.0 * u || b[3] > size[1] - 6.0 * u || self.kept(b, 4.0 * u) {
            return false;
        }
        let m = RAIL * u;
        let ([x0, x1], [y0, y1]) = ([b[0] - m, b[2] + m], [b[1] - m, b[3] + m]);
        let (a, c) = (x0 + (x1 - x0) / 3.0, x1 - (x1 - x0) / 3.0);
        [[x0, y0], [x0, y1], [x1, y0], [x1, y1], [a, y1], [c, y1], [a, y0], [c, y0]].iter().all(|w| self.through(*w))
    }
    /// The way into the glass from a place on its edge (a unit, px): the middle of the ways it goes on being seen in.
    fn inward(&self, at: [f64; 2]) -> [f64; 2] {
        let mut n = [0.0; 2];
        for k in 0..16 {
            let (s, c) = (core::f64::consts::TAU * f64::from(k) / 16.0).sin_cos();
            if self.seen([at[0] + 24.0 * self.unit * c, at[1] + 24.0 * self.unit * s]) {
                n = [n[0] + c, n[1] + s];
            }
        }
        let l = n[0].hypot(n[1]);
        if l < 1e-6 { [0.0, -1.0] } else { [n[0] / l, n[1] / l] }
    }
}

/// A dock: an arrow at `at` pointing `dir`, of a colour; its name and how far (none: not said) beside it, inside, moved in till they are clear of the
/// rail and of all that is kept (`Glass::keep`).
pub fn dock(p: &mut Painter, g: &Glass<'_>, (at, dir): ([f64; 2], [f64; 2]), colour: [f32; 3], (name, far): (&str, Option<&str>)) {
    let u = p.unit;
    let (dx, dy) = (dir[0], dir[1]);
    let tip = [at[0] + dx * 9.0 * u, at[1] + dy * 9.0 * u];
    let back = [at[0] - dx * 5.0 * u, at[1] - dy * 5.0 * u];
    let side = [-dy * 8.0 * u, dx * 8.0 * u];
    let notch = [at[0] - dx * 2.0 * u, at[1] - dy * 2.0 * u];
    p.triangle([tip, [back[0] + side[0], back[1] + side[1]], notch], colour, 1.0);
    p.triangle([tip, notch, [back[0] - side[0], back[1] - side[1]]], colour, 1.0);
    p.path(&[tip, [back[0] + side[0], back[1] + side[1]], notch, [back[0] - side[0], back[1] - side[1]]], &Pen::of(colour, 1.0, 0.8), true);
    // (Its words inside, away from where it points: beside it toward the middle.)
    let (align, x) = if dx > 0.3 { (Align::End, at[0] - 16.0 * u) } else { (Align::Start, at[0] + 16.0 * u) };
    let y = if dy > 0.5 {
        at[1] - 30.0 * u
    } else if dy < -0.5 {
        at[1] + 26.0 * u
    } else {
        at[1] + 5.0 * u
    };
    let (named, under) = (Ink { size: 2, colour, alpha: 1.0, spacing: 0.0 }, Ink { size: 3, colour: PALE, alpha: 1.0, spacing: 0.0 });
    let wide = p.wide(name, &named).max(far.map_or(0.0, |f| p.wide(f, &under)));
    let (left, top, high) = (if align == Align::End { x - wide } else { x }, y - p.cap(2), p.cap(2) + if far.is_some() { 20.0 * u } else { 3.0 * u });
    let n = g.inward(at);
    // (Straight in, or half way to either side: by a corner of the glass, straight in may run along the sill.)
    let ways = [n, turned(n, 1.0), turned(n, -1.0)];
    let moved = |k: usize| ways.map(|w| [w[0] * IN * u * k as f64, w[1] * IN * u * k as f64]);
    let taken = |[dx, dy]: [f64; 2]| [left + dx, top + dy, left + dx + wide, top + dy + high];
    // (None clear: as they were.)
    let by = (0..STEPS).flat_map(moved).find(|d| g.clear(taken(*d))).unwrap_or_default();
    g.keep(taken(by));
    let (x, y) = (x + by[0], y + by[1]);
    p.word([x, y], name, &named, align);
    if let Some(far) = far {
        p.word([x, y + 17.0 * u], far, &under, align);
    }
}

/// A way turned an eighth of a turn, to one side or the other.
fn turned(n: [f64; 2], side: f64) -> [f64; 2] {
    let k = core::f64::consts::FRAC_1_SQRT_2;
    [k * (n[0] - side * n[1]), k * (n[1] + side * n[0])]
}
/// Whether a place lies inside an outline.
fn inside(outline: &[[f32; 2]], p: [f64; 2]) -> bool {
    let mut inside = false;
    let n = outline.len();
    for i in 0..n {
        let (a, b) = (outline[i], outline[(i + n - 1) % n]);
        let (a, b) = ([f64::from(a[0]), f64::from(a[1])], [f64::from(b[0]), f64::from(b[1])]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    inside
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud_edge::{Engine, Flight, Laid, Mode, Rail, edge};
    use crate::hud_painter::GOLD;
    use base::sums::mix;

    /// Ways all round the eye, every few degrees.
    fn round() -> Vec<[f64; 3]> {
        let mut out = Vec::new();
        for i in 0..72 {
            for j in 1..36 {
                let ((s, c), (t, k)) = ((f64::from(i) * 5.0f64).to_radians().sin_cos(), (f64::from(j) * 5.0f64).to_radians().sin_cos());
                out.push([t * s, k, t * c]);
            }
        }
        out
    }

    /// From the pilot's seat looking ahead, a way ahead through the glass is not docked; one behind, or under the sill, is: on the window, seen
    /// through the glass, toward where it lies.
    #[test]
    fn what_is_out_of_sight_is_docked_on_the_glass_s_edge() {
        let (lens, rim, outline) = crate::hud::seated();
        let glass = Glass::new(&lens, &rim, &outline, 1.0);
        // (Ahead: along the view's own way ahead.)
        assert_eq!(glass.marked([0.0, 0.0, 1.0]), Some(Marked::Seen([792.0, 430.5])), "what is ahead is seen where it is");
        for (e, toward) in [([0.0, 0.0, -1.0], None), ([0.0, -1.0, 0.3], Some([0.0, 1.0])), ([-1.0, 0.0, 0.1], Some([-1.0, 0.0]))] {
            let Some(Marked::Docked(w, dir)) = glass.marked(e) else { panic!("{e:?} is not docked") };
            assert!(glass.through(w) && w[0] > 0.0 && w[1] > 0.0 && w[0] < 1584.0 && w[1] < 861.0, "{e:?} docked at {w:?}, off the glass");
            if let Some(t) = toward {
                assert!(dir[0] * t[0] + dir[1] * t[1] > 0.7, "{e:?} docked pointing {dir:?}");
            }
        }
    }

    /// Whichever way a place lies, it is marked on the window: where it is, or docked (a target was lost where the glass goes on past the window's
    /// edge: neither). Some lie there: the test holds something.
    #[test]
    fn a_place_is_marked_whichever_way_it_lies() {
        let (lens, rim, outline) = crate::hud::seated();
        let mut past = 0;
        for e in round() {
            let glass = Glass::new(&lens, &rim, &outline, 1.0);
            let marked = glass.marked(e).unwrap_or_else(|| panic!("{e:?} is marked nowhere"));
            let (Marked::Seen(w) | Marked::Docked(w, _)) = marked;
            assert!(w[0] > 0.0 && w[1] > 0.0 && w[0] < 1584.0 && w[1] < 861.0, "{e:?}: {marked:?} is off the window");
            let through = lens.on_window(e).is_some_and(|w| glass.through(w));
            past += usize::from(through && matches!(marked, Marked::Docked(..)));
        }
        println!("{past} ways through the glass past the window's edge, docked");
        assert!(past > 5, "{past} ways only through the glass past the window's edge");
    }

    /// From either front seat, wherever a thing is seen low on the glass, neither it nor its words are on the sill's figures: beside them its words ride
    /// over them, on them it is docked. (A mark's name ran over the jumper's speed till 2026-12-24.)
    #[test]
    fn nothing_is_marked_over_the_sill_s_figures() {
        let outline = crate::hud::seated().2;
        let letters = || Some(ui::letters::made(&crate::hud::SIZES.map(|s| s as f32)));
        for side in [1.0, -1.0] {
            let (rail, (lens, rim)) = (Rail::of(&forms::jumper::windshield::glass(), side), crate::hud::seated_at(side));
            let mut p = Painter { letters: letters(), ..Painter::default() };
            p.begin(1.0);
            let flight = Flight { mode: Mode::Flight, throttle: 1.0, nose: [0.0, 0.0, 1.0], going: None, speed: 532.2, height: (None, 12_794.0), under: Some(("R", 12_272.0)), engine: Engine::RUNS, read: Default::default() };
            let mut laid = Laid { lens: &lens, rim: &rim, across: 0.56 * side, rail: &rail, on: &mut Vec::new(), line: &mut Vec::new(), fades: &mut Vec::new() };
            let tabs = edge(&mut p, &mut laid, &flight).tabs.expect("its tabs");
            let mut many = [0; 3];
            let ([x0, y0, x1, y1], mut most) = (tabs, 0.0f64);
            for (x, y) in (0..=60).flat_map(|i| (0..=40).map(move |j| (mix(x0 - 200.0, x1 + 60.0, f64::from(i) / 60.0), mix(y0 - 80.0, y1 + 10.0, f64::from(j) / 40.0)))) {
                let glass = Glass::new(&lens, &rim, &outline, 1.0);
                glass.keep_tabs(tabs);
                let e = [(x - 792.0) / lens.focal, (430.5 - y) / lens.focal, 1.0];
                match glass.marked_clear(e) {
                    Some(Marked::Seen(w)) => {
                        let b = [w[0] + 22.0, w[1] - 16.0, w[0] + 118.0, w[1] + 18.0];
                        let up = glass.raised(b);
                        let b = [b[0], b[1] - up, b[2], b[3] - up];
                        assert!(!glass.on_tabs(b, 0.0) && !glass.on_tabs([w[0], w[1], w[0], w[1]], 14.0), "seat {side}: at {w:?}, its words {b:?} on {tabs:?}");
                        assert!(up >= 0.0 && (up == 0.0 || glass.through([b[2], b[3]])), "seat {side}: at {w:?}, its words {b:?} raised off the glass");
                        most = most.max(up);
                        many[usize::from(up > 0.0)] += 1;
                    }
                    Some(Marked::Docked(w, _)) => {
                        assert!(!glass.on_tabs([w[0], w[1], w[0], w[1]], 0.0), "seat {side}: docked at {w:?} on {tabs:?}");
                        many[2] += 1;
                    }
                    None => panic!("seat {side}: {e:?} is marked nowhere"),
                }
            }
            println!("seat {side}: on {tabs:?}: {many:?} with words beside it, raised by {most:.0} px at most, docked");
            assert!(many.iter().all(|m| *m > 20) && most < 70.0, "seat {side}: {many:?}, {most}");
        }
    }

    /// Whichever way a dock points, no line of the rail goes through its words, they are on no tab of the sill, nor under a display out; and with
    /// four others out, on none of their words.
    #[test]
    fn a_dock_s_words_are_clear() {
        let (lens, rim, outline) = crate::hud::seated();
        let rail = Rail::of(&forms::jumper::windshield::glass(), 1.0);
        let mut p = Painter { letters: Some(ui::letters::made(&crate::hud::SIZES.map(|s| s as f32))), ..Painter::default() };
        let (mut on, mut line, mut fades) = (Vec::new(), Vec::new(), Vec::new());
        let flight = Flight { mode: Mode::Space, throttle: 1.0, nose: [0.0, 0.0, 1.0], going: None, speed: 3_870.0, height: (None, 106_900.0), under: Some(("AP", 412_200.0)), engine: Engine::RUNS, read: Default::default() };
        p.begin(1.0);
        let edged = edge(&mut p, &mut Laid { lens: &lens, rim: &rim, across: 0.56, rail: &rail, on: &mut on, line: &mut line, fades: &mut fades }, &flight);
        let rails: Vec<_> = p.marks.iter().filter(|m| m[3][0] == 0.0).copied().collect();
        // (A display as it hangs on the pillar, its box; and none.)
        let display = [0.0, 190.0, 560.0, 420.0];
        let ways: Vec<_> = round().into_iter().filter(|e| !matches!(Glass::new(&lens, &rim, &outline, 1.0).marked(*e), Some(Marked::Seen(_)))).collect();
        let (mut docks, mut faults) = (0, Vec::new());
        for out in [None, Some(display)] {
            for (i, _) in ways.iter().enumerate().step_by(7) {
                let glass = Glass::new(&lens, &rim, &outline, 1.0);
                edged.tabs.into_iter().for_each(|b| glass.keep_tabs(b));
                out.into_iter().for_each(|b| glass.keep(b));
                let mut before: Vec<[f64; 4]> = edged.tabs.into_iter().chain(out).collect();
                for k in 0..5 {
                    let e = ways[(i + k * 397) % ways.len()];
                    let Some(Marked::Docked(at, dir)) = glass.marked(e) else { panic!("{e:?} is not docked") };
                    p.begin(1.0);
                    dock(&mut p, &glass, (at, dir), GOLD, ("Moon III", Some("244,155 km")));
                    let letters: Vec<[f64; 4]> =
                        p.marks.iter().filter(|m| m[3][0] == 1.0).map(|m| m[0].map(f64::from)).map(|[x, y, w, h]| [x + 3.0, y + 3.0, x + w - 3.0, y + h - 3.0]).collect();
                    assert_eq!(letters.len(), 7 + 9);
                    let b = letters.iter().fold([f64::INFINITY, f64::INFINITY, 0.0, 0.0], |b: [f64; 4], l| [b[0].min(l[0]), b[1].min(l[1]), b[2].max(l[2]), b[3].max(l[3])]);
                    for m in &rails {
                        let [ax, ay, bx, by] = m[0].map(f64::from);
                        let through = (0..=40).map(|k| f64::from(k) / 40.0).any(|t| {
                            let (x, y) = (ax + t * (bx - ax), ay + t * (by - ay));
                            x > b[0] && x < b[2] && y > b[1] && y < b[3]
                        });
                        if through {
                            faults.push(format!("docked at {at:?} pointing {dir:?}, display {out:?}: the rail goes through its words, {b:?}"));
                            break;
                        }
                    }
                    for o in &before {
                        if b[0] < o[2] && b[2] > o[0] && b[1] < o[3] && b[3] > o[1] {
                            faults.push(format!("docked at {at:?} pointing {dir:?}, display {out:?}: its words, {b:?}, on {o:?}"));
                        }
                    }
                    before.push(b);
                    docks += 1;
                }
            }
        }
        println!("{docks} docks' words, {} not clear", faults.len());
        assert!(faults.is_empty(), "{}", faults.join("\n"));
    }
}
