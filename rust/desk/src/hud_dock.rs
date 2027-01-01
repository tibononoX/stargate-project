//! What is seen through the jumper's glass, and the arrow to what one goes to while it is not (rust/docs/systems/the-jumpers-hud-places.md): that alone has
//! one (the owner, 2026-12-26: "Direction markers showing directions to what's not directly in front of you should be limited to your selected destination";
//! the gate, the moons and where it goes had theirs on the glass's edge till then). Whether a place is seen is asked here alone.
use crate::hud::{Lens, Pane};
use crate::hud_painter::{Align, Ink, PALE, Painter, Pen};

/// How far in from the window's edge a thing is still marked, points; the step an arrow's place is sought by.
const INSET: f64 = 34.0;
const STEP: f64 = 4.0;
/// What is seen through the glass, this frame: the eye's lens, the plane of the frame's face round the glass as it sees it, the glass's outline on
/// that plane's reckoning (across, up; m), how many of the window's pixels a point is.
pub struct Glass<'a> {
    pub lens: &'a Lens,
    pub rim: &'a Pane,
    pub outline: &'a [[f32; 2]],
    pub unit: f64,
    /// The places marked this frame, and how many: no name of the land is laid by one.
    taken: core::cell::RefCell<([[f64; 2]; TAKEN], usize)>,
    /// The boxes nothing else is laid on (left, top, right, bottom; px), and how many: the tabs, the display out, words.
    boxes: core::cell::RefCell<([[f64; 4]; TAKEN], usize)>,
    /// The box of the sill's tabs (px): nothing of the world is marked over their figures.
    tabs: core::cell::Cell<Option<[f64; 4]>>,
    /// The way up of the world it flies over, as the eye has it (`point` tells turns against it); the side what is all but behind it is told to turn to.
    pub level: core::cell::Cell<Option<[f64; 3]>>,
    pub side: core::cell::Cell<f64>,
    /// The arrow to a thing out of sight is three chevrons, on the HUD of gold and red.
    pub gilt: core::cell::Cell<bool>,
}
/// Where the arrow to a thing out of sight stands: on a round about the view's middle, so much of the window across and up.
const POINTS: [f64; 2] = [0.29, 0.29];
/// Its nearest to the middle, points; how far round it (points) must be clear.
const POINTS_LEAST: f64 = 90.0;
const POINT_ROUND: f64 = 26.0;
/// So many places and boxes are kept a frame.
const TAKEN: usize = 32;
/// How far round a thing marked on the glass its brackets and its two lines of words go, up and down (points).
const ROUND: f64 = 18.0;
/// Where what one goes to is on the window (px): where it is seen through the glass; or where its arrow is, and the way it points (a unit).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Marked {
    Seen([f64; 2]),
    Away([f64; 2], [f64; 2]),
}
impl<'a> Glass<'a> {
    pub fn new(lens: &'a Lens, rim: &'a Pane, outline: &'a [[f32; 2]], unit: f64) -> Glass<'a> {
        Glass { lens, rim, outline, unit, taken: Default::default(), boxes: Default::default(), tabs: Default::default(), level: Default::default(), side: core::cell::Cell::new(1.0), gilt: Default::default() }
    }
    /// Whether a place of the window (px) is seen through the glass: its way from the eye meets the face's plane inside the glass's outline.
    pub fn through(&self, w: [f64; 2]) -> bool {
        let way = self.lens.at(w);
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
        self.lens.in_view(w, inset * self.unit) && self.through(w)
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
    /// How far up words that take this box go (px) to be clear of the sill's tabs: they ride over them as what they name goes down beside them.
    pub fn raised(&self, b: [f64; 4]) -> f64 {
        let r = 4.0 * self.unit;
        self.tabs.get().filter(|_| self.on_tabs(b, r)).map_or(0.0, |k| b[3] + r - k[1])
    }
    /// Which way to turn to a way out of sight (a unit on the window, down +): over a world, by how far it is to one side and how far up or down against the
    /// horizon, for what is far off the view: the shortest turn to what is behind goes over one's head or under one's feet, and flips. Near the view, and with no
    /// level to tell it by, the shortest turn.
    fn turn(&self, e: [f64; 3]) -> [f64; 2] {
        let e = self.lens.at_rest(e);
        let l = dot(e, e).sqrt().max(1e-9);
        let e = e.map(|v| v / l);
        let unit = |d: [f64; 2]| {
            let n = d[0].hypot(d[1]);
            if n < 1e-6 { None } else { Some([d[0] / n, d[1] / n]) }
        };
        let short = unit([e[0], -e[1]]).unwrap_or([self.side.get(), 0.0]);
        let Some(up) = self.level.get().map(|u| self.lens.at_rest(u)) else { return short };
        // (Ahead and right along the ground, as the eye has them; how level it looks.)
        let ahead = [-up[0] * up[2], -up[1] * up[2], 1.0 - up[2] * up[2]];
        let flat = dot(ahead, ahead).sqrt();
        if flat < 0.2 {
            return short;
        }
        let ahead = ahead.map(|v| v / flat);
        let right = cross(up, ahead);
        let (rise, view) = (dot(e, up).clamp(-1.0, 1.0).asin(), up[2].clamp(-1.0, 1.0).asin());
        let mut aside = dot(e, right).atan2(dot(e, ahead));
        // (All but behind: to the side it was, not one then the other.)
        const BEHIND: f64 = 2.8;
        if aside.abs() > BEHIND && aside * self.side.get() < 0.0 {
            aside += core::f64::consts::TAU * self.side.get().signum();
        } else {
            self.side.set(if aside < 0.0 { -1.0 } else { 1.0 });
        }
        let by = |k: f64, m: f64| [k * right[0] + m * up[0], -(k * right[1] + m * up[1])];
        // (All but under one or overhead, its side counts for little: down is where it is.)
        let Some(told) = unit(by(aside * rise.cos(), rise - view)) else { return short };
        // (From the edge of what is seen on, by and by the one for the other.)
        let off = e[2].clamp(-1.0, 1.0).acos();
        let k = ((off - 0.8) / 0.8).clamp(0.0, 1.0) * ((flat - 0.2) / 0.3).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        unit([short[0] + (told[0] - short[0]) * k, short[1] + (told[1] - short[1]) * k]).unwrap_or(told)
    }
    /// Where a thing one goes to is pointed at: where it is seen; else the place of an arrow and the way it points, always out from the view's middle, so that
    /// where it stands says the same as where it points. A display out, or the sill's figures, it stops short
    /// of; where one takes all that way, over it. None while one looks at the cabin.
    pub fn point(&self, e: [f64; 3]) -> Option<Marked> {
        let (l, u) = (self.lens, self.unit);
        if let Some(w) = l.on_window(e).filter(|w| self.clear_at(*w)) {
            return Some(Marked::Seen(w));
        }
        let c = [0.5 * l.size[0], 0.5 * l.size[1]];
        if !self.through(c) {
            return None;
        }
        let dir = self.turn(e);
        let far = 1.0 / (dir[0] / (POINTS[0] * l.size[0])).hypot(dir[1] / (POINTS[1] * l.size[1]));
        let at = |k: f64| [c[0] + dir[0] * k, c[1] + dir[1] * k];
        // (On what the eye at rest sees of the glass, whichever way one looks.)
        let i = INSET * u;
        let stands = |[x, y]: [f64; 2]| x > i && y > i && x < l.size[0] - i && y < l.size[1] - i && self.through([x, y]);
        let mut k = far;
        while k > POINTS_LEAST * u {
            let [x, y] = at(k);
            if stands([x, y]) && !self.kept([x, y, x, y], POINT_ROUND * u) {
                break;
            }
            k -= 2.0 * STEP * u;
        }
        let least = at(k.max(POINTS_LEAST * u));
        let mut w = least;
        while self.kept([w[0], w[1], w[0], w[1]], POINT_ROUND * u) {
            w[1] -= STEP * u;
            if !stands(w) {
                return Some(Marked::Away(least, dir));
            }
        }
        Some(Marked::Away(w, dir))
    }
    /// A place on the window no name is to come near (a destination's).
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
}

/// The arrow to the thing one goes to (`Glass::point`), a line of light behind it along the way it points; its name and how far on the side it
/// comes from.
pub fn pointed(p: &mut Painter, g: &Glass<'_>, (at, dir): ([f64; 2], [f64; 2]), colour: [f32; 3], (name, far): (&str, &str)) {
    let u = p.unit;
    let side = [-dir[1], dir[0]];
    let to = |on: f64, off: f64| [at[0] + (dir[0] * on + side[0] * off) * u, at[1] + (dir[1] * on + side[1] * off) * u];
    let (tip, notch) = (to(22.0, 0.0), to(-1.0, 0.0));
    if g.gilt.get() {
        for (k, strong) in [1.0, 0.65, 0.35].into_iter().enumerate() {
            let on = 16.0 - 11.0 * k as f64;
            for s in [-1.0, 1.0] {
                p.line(to(on - 11.0, 13.0 * s), to(on, 0.0), &Pen::of(colour, strong, 3.4).glowing(4.0));
            }
        }
    }
    for s in [-1.0, 1.0].into_iter().filter(|_| !g.gilt.get()) {
        p.triangle([tip, to(-10.0, 15.0 * s), notch], colour, 1.0);
        p.line(to(-17.0, 13.0 * s), to(-9.0, 0.0), &Pen::of(colour, 0.7, 2.4));
        p.line(to(-25.0, 13.0 * s), to(-17.0, 0.0), &Pen::of(colour, 0.35, 2.4));
    }
    g.take(at);
    let ink = |size, colour| Ink { size, colour, alpha: 1.0, spacing: 0.0 };
    let (named, under) = (ink(2, colour), ink(3, PALE));
    let wide = p.wide(name, &named).max(p.wide(far, &under));
    // (Beside it as it points across, over or under it as it points down or up: its middle so far back that its box is clear of the arrow.)
    let (w, h) = (0.5 * wide, 16.0 * u);
    let back = 32.0 * u + (w / dir[0].abs().max(1e-6)).min(h / dir[1].abs().max(1e-6));
    let m = [at[0] - dir[0] * back, at[1] - dir[1] * back];
    g.keep([m[0] - w, m[1] - h, m[0] + w, m[1] + h]);
    g.keep([at[0] - 24.0 * u, at[1] - 24.0 * u, at[0] + 24.0 * u, at[1] + 24.0 * u]);
    // (One over, one under the way it points along: the horizon's line runs there more often than not.)
    p.word([m[0], m[1] - 7.0 * u], name, &named, Align::Middle);
    p.word([m[0], m[1] + 17.0 * u], far, &under, Align::Middle);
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

    /// The arrow to what one goes to stands where it points to, out from the view's middle, whatever it lies behind; over a world, what is behind one is to a side,
    /// never over one's head nor under one's feet, whichever way one looks and is rolled; and it is held to its side as it goes from the one to the other.
    #[test]
    fn the_arrow_to_what_is_picked_says_where_to_turn() {
        let (lens, rim, outline) = crate::hud::seated();
        for (pitch, roll) in [(0.0f64, 0.0f64), (0.3, 0.0), (-0.4, 0.5), (0.2, -1.2), (0.0, 3.0)] {
            // (The world's up as an eye pitched up and rolled right has it.)
            let up = [-roll.sin() * pitch.cos(), roll.cos() * pitch.cos(), pitch.sin()];
            let glass = Glass::new(&lens, &rim, &outline, 1.0);
            glass.level.set(Some(up));
            glass.keep([0.0, 190.0, 560.0, 420.0]);
            for e in round() {
                let Some(marked) = glass.point(e) else { panic!("{e:?} is not told") };
                let Marked::Away(at, dir) = marked else { continue };
                let off = [at[0] - 792.0, at[1] - 430.5];
                let l = off[0].hypot(off[1]);
                assert!(l > 80.0 && (off[0] / l - dir[0]).hypot(off[1] / l - dir[1]) < 1e-9, "{e:?}: at {at:?} pointing {dir:?}");
                assert!(at[0] > 560.0 || at[1] < 190.0 || at[1] > 420.0, "on the display: {at:?}");
                // (Far to a side, level or so: along the horizon as it lies, to that side.)
                let rise = dot(e, up);
                let ahead = [-up[0] * up[2], -up[1] * up[2], 1.0 - up[2] * up[2]];
                let right = cross(up, ahead);
                if rise.abs() < 0.3 && e[2] < -0.2 {
                    let side = dir[0] * right[0] - dir[1] * right[1];
                    assert!(side.abs() > 0.8, "{e:?}, pitch {pitch}, roll {roll}: {dir:?}");
                }
            }
        }
        // (Displays over all that is under the view's middle: over them, as down as it was.)
        let glass = Glass::new(&lens, &rim, &outline, 1.0);
        glass.keep([400.0, 440.0, 1180.0, 861.0]);
        let Some(Marked::Away(at, d)) = glass.point([0.0, -1.0, 0.2]) else { panic!("seen") };
        assert!(d[1] > 0.99 && at[1] < 440.0 - 25.0 && at[1] > 380.0 && (at[0] - 792.0).abs() < 1.0, "{at:?}, {d:?}");
        let glass = Glass::new(&lens, &rim, &outline, 1.0);
        glass.level.set(Some([0.0, 1.0, 0.0]));
        // (Flown over, 10 km under one and a little to a side: down, before it and past it.)
        for (z, x) in [(0.5, 0.2), (-0.5, 0.2), (-0.5, -0.2), (0.0, 0.2)] {
            let Some(Marked::Away(_, d)) = glass.point([x, -10.0, z]) else { panic!("seen") };
            assert!(d[1] > 0.95, "{x} {z}: {d:?}");
        }
        let to = |a: f64| if let Some(Marked::Away(_, d)) = glass.point([a.sin(), 0.0, a.cos()]) { d[0] } else { 0.0 };
        assert!(to(2.0) > 0.9 && to(3.1) > 0.9 && to(3.2) > 0.9 && to(3.4) > 0.9 && to(3.6) < -0.9 && to(3.2) < -0.9 && to(2.0) > 0.9);
    }

    /// From either front seat, wherever a thing is seen low on the glass, neither it nor its words are on the sill's figures: beside them its words ride
    /// over them, on them it is not marked. (A mark's name ran over the jumper's speed till 2026-12-24.)
    #[test]
    fn nothing_is_marked_over_the_sill_s_figures() {
        let outline = crate::hud::seated().2;
        let letters = || Some(ui::letters::made(&crate::hud::SIZES.map(|s| s as f32)));
        for side in [1.0, -1.0] {
            let (rail, (lens, rim)) = (Rail::of(&forms::jumper::windshield::glass(), side), crate::hud::seated_at(side));
            let mut p = Painter { letters: letters(), ..Painter::default() };
            p.begin(1.0);
            let flight = Flight { mode: Mode::Flight, throttle: 1.0, nose: [0.0, 0.0, 1.0], going: None, speed: 532.2, height: (None, 12_794.0), under: Some((crate::hud_signs::Sign::Over, 12_272.0)), engine: Engine::RUNS, read: Default::default() };
            let mut laid = Laid { lens: &lens, rim: &rim, across: 0.56 * side, rail: &rail, on: &mut Vec::new(), line: &mut Vec::new(), fades: &mut Vec::new() };
            let tabs = edge(&mut p, &mut laid, &flight).tabs.expect("its tabs");
            let mut many = [0; 3];
            let ([x0, y0, x1, y1], mut most) = (tabs, 0.0f64);
            for (x, y) in (0..=60).flat_map(|i| (0..=40).map(move |j| (mix(x0 - 200.0, x1 + 60.0, f64::from(i) / 60.0), mix(y0 - 80.0, y1 + 10.0, f64::from(j) / 40.0)))) {
                let glass = Glass::new(&lens, &rim, &outline, 1.0);
                glass.keep_tabs(tabs);
                let e = [(x - 792.0) / lens.focal, (430.5 - y) / lens.focal, 1.0];
                match lens.on_window(e).filter(|w| glass.clear_at(*w)) {
                    Some(w) => {
                        let b = [w[0] + 22.0, w[1] - 16.0, w[0] + 118.0, w[1] + 18.0];
                        let up = glass.raised(b);
                        let b = [b[0], b[1] - up, b[2], b[3] - up];
                        assert!(!glass.on_tabs(b, 0.0) && !glass.on_tabs([w[0], w[1], w[0], w[1]], 14.0), "seat {side}: at {w:?}, its words {b:?} on {tabs:?}");
                        assert!(up >= 0.0 && (up == 0.0 || glass.through([b[2], b[3]])), "seat {side}: at {w:?}, its words {b:?} raised off the glass");
                        most = most.max(up);
                        many[usize::from(up > 0.0)] += 1;
                    }
                    None => many[2] += 1,
                }
            }
            println!("seat {side}: on {tabs:?}: {many:?} with words beside it, raised by {most:.0} px at most, not marked");
            assert!(many.iter().all(|m| *m > 20) && most < 70.0, "seat {side}: {many:?}, {most}");
        }
    }
}
