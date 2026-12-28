//! The sheet the jumper's displays are laid on (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/06-the-displays.md, the
//! owner, 2026-12-23: "Build them in the game, and respect closely the mockups"): the mockup's own picture, 1,584 by 861 points, pinned to the glass as
//! the rail is. A point of it is where the mockup has it as the pilot sits still; as the seat's view leans, or one's head turns, it goes with the glass's
//! edge. From the co-pilot's seat the picture is turned about, right for left.
use super::light::Light;
use crate::hud::{Lens, POINTS, Pane};
use crate::hud_lens::inverse;
use crate::hud_edge::Rail;

/// The mockup's picture, points; where the rail's corner is on it.
pub const PICTURE: [f64; 2] = [1584.0, 861.0];
const CORNER: [f64; 2] = [454.0, 647.0];
/// How low the sill is in its middle there: the rail's line is five points over it.
const SILL: f64 = 681.0;
/// The pilot's eye in the jumper as he sits still, looking straight ahead (m).
const EYE: [f64; 3] = [0.56, 1.499, 1.589];

/// The glass's edge along the near pillar as that eye sees it, its corner on the mockup's, points. (The mockup's own, measured on pictures of the browser's
/// game, is up to 20 points further out: here the displays keep to the window's rim, as its lines do.)
const PILLAR: [[f64; 2]; 8] = [[88.4, 0.0], [120.4, 100.0], [158.7, 200.0], [199.5, 290.0], [263.1, 400.0], [334.7, 500.0], [399.2, 580.0], CORNER];
/// How far into the glass the list's spine is, points.
const SPINE: f64 = 64.0;

/// The pillar's x and the list's spine's at each whole y, the first up to its corner: reckoned as the game is built.
struct Curves {
    pillar: [f64; 653],
    spine: [f64; 660],
}
static CURVES: Curves = curves();
const fn curves() -> Curves {
    // (Through its points, bent evenly: Catmull and Rom's.)
    const EACH: usize = 12;
    const MANY: usize = (PILLAR.len() - 1) * EACH + 1;
    let mut line = [[0.0; 2]; MANY];
    let mut n = 0;
    while n < MANY - 1 {
        let (i, u) = (n / EACH, (n % EACH) as f64 / EACH as f64);
        let last = if i + 2 < PILLAR.len() { i + 2 } else { i + 1 };
        let [a, b, c, d] = [PILLAR[i.saturating_sub(1)], PILLAR[i], PILLAR[i + 1], PILLAR[last]];
        let mut j = 0;
        while j < 2 {
            line[n][j] = 0.5 * (2.0 * b[j] + (c[j] - a[j]) * u + (2.0 * a[j] - 5.0 * b[j] + 4.0 * c[j] - d[j]) * u * u + (3.0 * b[j] - a[j] - 3.0 * c[j] + d[j]) * u * u * u);
            j += 1;
        }
        n += 1;
    }
    line[MANY - 1] = PILLAR[PILLAR.len() - 1];
    let (mut pillar, mut y, mut k) = ([0.0; 653], 0, 0);
    while y < pillar.len() {
        while k + 2 < MANY && line[k + 1][1] < y as f64 {
            k += 1;
        }
        let (a, b) = (line[k], line[k + 1]);
        pillar[y] = a[0] + (b[0] - a[0]) * (y as f64 - a[1]) / (b[1] - a[1]);
        y += 1;
    }
    // (The spine's at a height: the place of the pillar whose way in ends nearest it.)
    let (mut spine, mut y, mut v) = ([0.0; 660], 0, 8.0);
    while y < spine.len() {
        while v < 645.0 && (off(&pillar, v + 1.0, SPINE)[1] - y as f64).abs() < (off(&pillar, v, SPINE)[1] - y as f64).abs() {
            v += 1.0;
        }
        // (From there to its very height, by its lean there: no jump of a point.)
        let (a, b) = (off(&pillar, v - 2.0, SPINE), off(&pillar, v + 2.0, SPINE));
        spine[y] = off(&pillar, v, SPINE)[0] + (y as f64 - off(&pillar, v, SPINE)[1]) * (b[0] - a[0]) / (b[1] - a[1]);
        // (Past where one is so far in, on the way it went.)
        if y > 0 && spine[y] <= spine[y - 1] {
            spine[y] = spine[y - 1] + (spine[y - 1] - spine[y.saturating_sub(9)]) / 8.0;
        }
        y += 1;
    }
    Curves { pillar, spine }
}
const fn between(v: &[f64], y: f64) -> f64 {
    let k = y.clamp(0.0, v.len() as f64 - 1.001);
    let i = k as usize;
    v[i] + (v[i + 1] - v[i]) * (k - i as f64)
}
/// So far into the glass off the pillar, square to it, points.
const fn off(pillar: &[f64], y: f64, d: f64) -> [f64; 2] {
    let dx = between(pillar, y + 4.0) - between(pillar, y - 4.0);
    // (How long that is with 8 up it: Heron's root, as good as can be after so few.)
    let (mut l, mut k) = (8.0 + 0.5 * dx.abs(), 0);
    while k < 5 {
        l = 0.5 * (l + (dx * dx + 64.0) / l);
        k += 1;
    }
    [between(pillar, y) + 8.0 / l * d, y - dx / l * d]
}
pub fn pillar_x(y: f64) -> f64 {
    between(&CURVES.pillar, y)
}
pub fn off_pillar(y: f64, d: f64) -> [f64; 2] {
    off(&CURVES.pillar, y, d)
}
/// The list's spine, 64 points into the glass off the pillar.
pub fn go_spine(y: f64) -> f64 {
    between(&CURVES.spine, y)
}
/// The jumper's, the pillar's slope turned about, up from the corner of the sill's shelf.
pub fn ship_spine(y: f64) -> f64 {
    1281.0 + (pillar_x(652.0) - pillar_x(y)) * 0.92
}

/// The glass as the mockup's eye saw it, for a seat on one side of the jumper: back from its ways to the plane the rail is on, how far the mockup's
/// points are from where that eye has the rail's corner.
#[derive(Clone, Copy, Debug)]
pub struct Rest {
    back: [[f64; 3]; 3],
    off: [f64; 2],
    side: f64,
    /// How far in from `PILLAR` the glass's edge is by that seat, points, at each `ROW` down it: its two sides are not each other's mirror.
    bend: Bend,
    /// How far under where the mockup has it the sill's middle is by that seat, points: from the co-pilot's it is higher.
    sill: f64,
}
type Bend = [f64; 19];
const ROW: f64 = 38.0;
/// How far a point is moved for that: as far as the edge by it, less and less past the list, none on the glass's far side.
fn bent(bend: &Bend, [x, y]: [f64; 2]) -> f64 {
    let t = ((x - 560.0) / 440.0).clamp(0.0, 1.0);
    between(bend, y / ROW) * (1.0 - t * t * (3.0 - 2.0 * t))
}
impl Rest {
    /// Of the plane the rail is on (the jumper's own frame: where it begins, across it, up it) and the rail for a seat on that side.
    pub fn of([o, a, u]: [[f64; 3]; 3], rail: &Rail) -> Rest {
        let side = rail.side;
        let eye = [EYE[0] * side, EYE[1], EYE[2]];
        let at = world::moment::At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: core::f64::consts::PI, pitch: 0.0, roll: 0.0 };
        let lens = Lens::of(eye, &at, POINTS, PICTURE);
        let pane = Pane { origin: lens.turned([o[0] - eye[0], o[1] - eye[1], o[2] - eye[2]]), across: lens.turned(a), up: lens.turned(u) };
        let corner = lens.on_window(pane.at(rail.points[rail.corner])).unwrap_or(CORNER);
        let there = [if side > 0.0 { CORNER[0] } else { PICTURE[0] - CORNER[0] }, CORNER[1]];
        let off = [corner[0] - there[0], corner[1] - there[1]];
        let edge = |k: usize| {
            let [x, y] = lens.on_window(pane.at(rail.points[k])).unwrap_or([f64::NAN; 2]);
            [if side > 0.0 { x - off[0] } else { PICTURE[0] - x + off[0] }, y - off[1]]
        };
        let bend = core::array::from_fn(|r| {
            let y = r as f64 * ROW;
            // (Its corner is where the picture is held.)
            if y > CORNER[1] - 2.0 {
                return 0.0;
            }
            // (Down it, the first of its pieces that goes past that row; over its top and under its corner, as there.)
            let k = (1..rail.corner).find(|k| edge(*k)[1] >= y).unwrap_or(rail.corner);
            let (a, b) = (edge(k - 1), edge(k));
            let t = ((y - a[1]) / (b[1] - a[1])).clamp(0.0, 1.0);
            let far = a[0] + (b[0] - a[0]) * t - pillar_x(a[1] + (b[1] - a[1]) * t);
            if far.is_finite() { far } else { 0.0 }
        });
        let middle = 0.5 * PICTURE[0];
        let sill = (rail.corner + 1..rail.points.len()).map(|k| [edge(k - 1), edge(k)]).find(|[a, b]| (a[0] - middle) * (b[0] - middle) <= 0.0);
        let sill = sill.map_or(0.0, |[a, b]| a[1] + (b[1] - a[1]) * (middle - a[0]) / (b[0] - a[0]).max(1e-9) - SILL);
        Rest { back: inverse([pane.origin, pane.across, pane.up]), off, side, bend, sill }
    }
}
/// The sheet as a frame sees it.
#[derive(Clone, Copy, Debug)]
pub struct Sheet<'a> {
    lens: &'a Lens,
    /// From the mockup's eye's ways to this one's: columns.
    to: [[f64; 3]; 3],
    off: [f64; 2],
    /// 1 from the pilot's seat; -1 from the co-pilot's, where it is turned about.
    pub side: f64,
    bend: Bend,
    /// How far under where the mockup has it the sill's middle is: what leaves the rail there goes with it.
    pub sill: f64,
    /// On the window itself, the jumper seen from outside.
    pub flat: bool,
    /// It is no glass, but a sheet of light that stands in the cockpit.
    light: Option<Light>,
}
/// Where a ship's nose is on the sheet laid about it (`Sheet::ahead`).
pub const AHEAD: [f64; 2] = [792.0, 430.0];
impl<'a> Sheet<'a> {
    /// On the window itself, a point so many of its pixels: over the middle of its foot.
    pub fn flat(lens: &'a Lens, unit: f64) -> Sheet<'a> {
        let k = unit * POINTS / lens.focal;
        let off = [0.0, 0.5 * (lens.size[1] / unit - PICTURE[1])];
        Sheet { lens, to: [[k, 0.0, 0.0], [0.0, k, 0.0], [0.0, 0.0, 1.0]], off, side: 1.0, bend: [0.0; 19], sill: 0.0, flat: true, light: None }
    }
    /// A sheet of light in the cockpit.
    pub fn standing(lens: &'a Lens, light: Light) -> Sheet<'a> {
        Sheet { light: Some(light), flat: false, ..Sheet::flat(lens, 1.0) }
    }
    /// All about a ship's nose, as far off as the sky: its ways to its right, up and to its nose as the eye has them; as many points a radian as a sheet of light has.
    pub fn ahead(lens: &'a Lens, [right, up, nose]: [[f64; 3]; 3]) -> Sheet<'a> {
        let k = POINTS / super::light::POINTS;
        let off = [0.5 * PICTURE[0] - AHEAD[0], 0.5 * PICTURE[1] - AHEAD[1]];
        Sheet { to: [right.map(|c| c * k), up.map(|c| c * k), nose], off, flat: false, ..Sheet::flat(lens, 1.0) }
    }
    /// Whether it stands in the cockpit: what is laid on it leans with it, its words too.
    pub fn stands(&self) -> bool {
        self.light.is_some()
    }
    /// How far a display is moved there, points.
    pub fn moves(&self, k: super::hand::Icon) -> [f64; 2] {
        if self.flat { crate::hud_outside::moved(k) } else { [0.0; 2] }
    }
    pub fn of(rest: &Rest, lens: &'a Lens, rim: &Pane) -> Sheet<'a> {
        let now = [rim.origin, rim.across, rim.up];
        let to = [0, 1, 2].map(|c| [0, 1, 2].map(|r| (0..3).map(|k| now[k][r] * rest.back[c][k]).sum()));
        Sheet { lens, to, off: rest.off, side: rest.side, bend: rest.bend, sill: rest.sill, flat: false, light: None }
    }
    /// The window, px.
    pub fn size(&self) -> [f64; 2] {
        self.lens.size
    }
    /// Which point of the picture the cursor is on, at that place of the window as it is seen (px).
    pub fn under(&self, w: [f64; 2]) -> Option<[f64; 2]> {
        self.lens.from_window(w).and_then(|w| self.point(w))
    }
    /// Where a point of the mockup's picture is on the window, px; none, behind the eye.
    pub fn on(&self, [x, y]: [f64; 2]) -> Option<[f64; 2]> {
        if let Some(l) = &self.light {
            return l.on(self.lens, [x, y]);
        }
        let x = x + bent(&self.bend, [x, y]);
        let x = if self.side > 0.0 { x } else { PICTURE[0] - x };
        let d = [(x + self.off[0] - 0.5 * PICTURE[0]) / POINTS, (0.5 * PICTURE[1] - y - self.off[1]) / POINTS, 1.0];
        self.lens.on_window([0, 1, 2].map(|r| (0..3).map(|c| self.to[c][r] * d[c]).sum()))
    }
    /// Whether any of a box of the picture (left, top, right, bottom) is in the window: none, one's head turned from it.
    pub fn sees(&self, [x0, y0, x1, y1]: [f64; 4]) -> bool {
        let mut all = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        for p in [[x0, y0], [x1, y0], [x1, y1], [x0, y1]] {
            let Some([x, y]) = self.on(p) else { return false };
            all = [all[0].min(x), all[1].min(y), all[2].max(x), all[3].max(y)];
        }
        all[2] > 0.0 && all[3] > 0.0 && all[0] < self.lens.size[0] && all[1] < self.lens.size[1]
    }
    /// And back: which point of the picture is at a place of the window (px); none, not on it.
    pub fn point(&self, w: [f64; 2]) -> Option<[f64; 2]> {
        if let Some(l) = &self.light {
            return l.point(self.lens, w);
        }
        let d = self.lens.at(w);
        let back = inverse(self.to);
        let e: [f64; 3] = [0, 1, 2].map(|r| (0..3).map(|c| back[c][r] * d[c]).sum());
        (e[2] > 1e-6).then(|| {
            let [x, y] = [0.5 * PICTURE[0] + POINTS * e[0] / e[2] - self.off[0], 0.5 * PICTURE[1] - POINTS * e[1] / e[2] - self.off[1]];
            let to = if self.side > 0.0 { x } else { PICTURE[0] - x };
            // (Back from where it was bent to: nearer each time, a seventh of the way off at the most left.)
            let x = (0..12).fold(to, |x, _| to - bent(&self.bend, [x, y]));
            [x, y]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::{plane_of_the_rail, seated_at};

    /// From either front seat, sat still, the mockup's points are where it has them (its rail's corner on the game's, its pillar along the game's), the
    /// right way round from the pilot's and turned about from the co-pilot's; and from any way one looks they stay on the glass's edge.
    #[test]
    fn the_mockup_s_points_lie_where_it_has_them_on_the_glass() {
        let glass = forms::jumper::windshield::glass();
        for side in [1.0, -1.0] {
            let rail = Rail::of(&glass, side);
            let rest = Rest::of(plane_of_the_rail(), &rail);
            // (Sat still, looking straight ahead.)
            let (tilted, _) = seated_at(side);
            let ahead = world::moment::At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: core::f64::consts::PI, pitch: 0.0, roll: 0.0 };
            let lens = Lens { axes: crate::dhd_hand::view_axes(&ahead), ..tilted };
            let o = plane_of_the_rail();
            let rim = Pane { origin: lens.turned([0, 1, 2].map(|k| o[0][k] - lens.eye[k])), across: lens.turned(o[1]), up: lens.turned(o[2]) };
            let s = Sheet::of(&rest, &lens, &rim);
            let far = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
            let corner = lens.on_window(rim.at(rail.points[rail.corner])).expect("its corner");
            assert!(far(s.on(CORNER).expect("on it"), corner) < 0.01, "side {side}");
            // (Its middle within some points of the window's: where the mockup has the way ahead.)
            assert!(far(s.on([792.0, 430.5]).expect("on it"), [792.0, 430.5]) < 40.0, "{:?}", s.on([792.0, 430.5]));
            // (The rail as the game has it, against the pillar the displays follow.)
            let mut most: f64 = 0.0;
            for k in 0..rail.corner {
                let Some(w) = lens.on_window(rim.at(rail.points[k])) else { continue };
                let p = s.point(w).expect("back on it");
                assert!(far(s.on(p).expect("there again"), w) < 1e-6);
                if (60.0..640.0).contains(&p[1]) {
                    most = most.max((p[0] - pillar_x(p[1])).abs());
                }
            }
            println!("side {side}: the pillar is within {most:.1} points of the glass's edge");
            assert!(most < 4.0, "side {side}: {most}");
            // (Under its middle, the sill is where what leaves it there is laid.)
            let middle = s.on([792.0, SILL + s.sill]).expect("on it");
            let at = rail.points[rail.corner..].iter().filter_map(|q| lens.on_window(rim.at(*q))).map(|w| far(w, middle)).fold(f64::INFINITY, f64::min);
            println!("side {side}: its sill {:.1} points under the mockup's, {at:.1} px off", s.sill);
            assert!(at < 12.0 && s.sill.abs() < if side > 0.0 { 5.0 } else { 40.0 }, "side {side}: {at}, {}", s.sill);
            // (One's head turned: with the glass.)
            let turned = world::moment::At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: core::f64::consts::PI + 0.3, pitch: 0.3, roll: 0.1 };
            let aside = Lens { axes: crate::dhd_hand::view_axes(&turned), ..lens };
            let pane = Pane { origin: aside.turned([0, 1, 2].map(|k| o[0][k] - aside.eye[k])), across: aside.turned(o[1]), up: aside.turned(o[2]) };
            let on = Sheet::of(&rest, &aside, &pane).on(CORNER).expect("still seen");
            assert!(far(on, aside.on_window(pane.at(rail.points[rail.corner])).expect("its corner")) < 0.01);
        }
    }

    /// The list's spine keeps 64 points into the glass off the pillar and comes in all the way down; the jumper's leans the other way.
    #[test]
    fn the_spines_follow_the_pillar() {
        for y in 176..470 {
            let y = f64::from(y);
            let step = go_spine(y + 1.0) - go_spine(y);
            assert!((0.3..1.1).contains(&step) && ship_spine(y + 1.0) < ship_spine(y), "at {y}: {step}");
            assert!((55.0..95.0).contains(&(go_spine(y) - pillar_x(y))), "at {y}: {}", go_spine(y) - pillar_x(y));
        }
        assert!((ship_spine(652.0) - 1281.0).abs() < 1e-9);
    }
}
