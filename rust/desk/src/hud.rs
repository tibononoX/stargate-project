//! The jumper's HUD (rust/docs/systems/the-jumpers-hud.md) as desk lays it each frame: from the seat it is flown from, its power up or going, out of
//! the eye the frame is drawn from (not from the chase view); the pane as that eye sees it, the flight's figures; laid by `hud_edge.rs` with
//! `hud_painter.rs`, told the scene, which draws it on the glass (`draw::hud`). Its letters made where the window or the view's width changes.
use draw::hud::Block;
use draw::scene::Scene;
use forms::jumper::hull::measures::{SUNK, face_surface};
use forms::jumper::shape::SHAPE;
use forms::jumper::windshield::{PANE, glass};
use sim::ship::{matrix_of, out_of};
use sim::views::ways_in;

use crate::card::Card;
use crate::hud_edge::{Flight, Laid, Mode, Rail, edge};
use crate::hud_modes::ByMode;
use crate::hud_painter::Painter;
use crate::hud_track::Land;

/// The second round's pictures' pixels a radian (1,584 px wide at 91.5°): a point of theirs, so much of a radian here.
pub const POINTS: f64 = 771.0;
/// The letters' sizes, points: figures; their units; what is said in the tab and under the height; small words; the smallest; a display's heading.
pub const SIZES: [f64; 6] = [17.0, 12.0, 11.5, 11.0, 10.5, 15.0];
/// How deep in the face the pane is: its plane, m off the face (`forms::jumper::windshield`); where the frame's face round it is, out of which its
/// opening's wall goes down to the pane (the windshield's `UP` over the face it is sunk in).
const DEEP: f64 = -SUNK - PANE;
const RIM: f64 = 0.03 - SUNK;
/// Under this speed, m/s, where it goes is not said.
const STILL: f64 = 1.0;

/// How the eye sees a frame: where it is on the chart, its axes there (right, up, back), its pixels a radian, the window (px).
#[derive(Clone, Copy, Debug)]
pub struct Lens {
    pub eye: [f64; 3],
    pub axes: [[f64; 3]; 3],
    pub focal: f64,
    pub size: [f64; 2],
}
impl Lens {
    /// A way (on the chart) in the eye's frame: right, up, ahead.
    pub fn turned(&self, d: [f64; 3]) -> [f64; 3] {
        let [r, u, b] = self.axes;
        [dot(r, d), dot(u, d), -dot(b, d)]
    }
    /// Where a place of the eye's frame falls on the window, px from its top left; none, behind it.
    pub fn on_window(&self, e: [f64; 3]) -> Option<[f64; 2]> {
        (e[2] > 1e-6).then(|| [0.5 * self.size[0] + self.focal * e[0] / e[2], 0.5 * self.size[1] - self.focal * e[1] / e[2]])
    }
    /// Where a way at infinity (on the chart) falls: as the view's turn alone puts it, whatever the eye's place.
    pub fn way(&self, d: [f64; 3]) -> Option<[f64; 2]> {
        self.on_window(self.turned(d))
    }
}
/// The pane's plane in the eye's frame (m): where the glass's reckoning begins, its ways across and up it.
#[derive(Clone, Copy, Debug)]
pub struct Pane {
    pub origin: [f64; 3],
    pub across: [f64; 3],
    pub up: [f64; 3],
}
impl Pane {
    /// A place of the glass's reckoning (across, up; m) in the eye's frame.
    pub fn at(&self, [x, v]: [f64; 2]) -> [f64; 3] {
        [0, 1, 2].map(|k| self.origin[k] + x * self.across[k] + v * self.up[k])
    }
}

/// What it keeps from frame to frame: its painter and its marks; the glass's outline on its own reckoning; the pane's plane in the jumper's own frame
/// (where that reckoning begins, its ways across and up), and the frame's face's round it; the rail for a seat on either side; what the letters were
/// made for (the window's width, the view's); the rail's points on the window and a line's, kept; what its modes keep (`hud_modes.rs`); how long it
/// took this frame.
pub struct Hud {
    painter: Painter,
    outline: Vec<[f32; 2]>,
    plane: [[f64; 3]; 3],
    rim: [[f64; 3]; 3],
    rails: [Rail; 2],
    made_for: Option<(u32, u32)>,
    on: Vec<Option<[f64; 2]>>,
    line: Vec<[f64; 2]>,
    fades: Vec<f32>,
    modes: ByMode,
    took: std::time::Duration,
    /// Laid this frame: at the controls, its power up.
    up: bool,
}
impl Default for Hud {
    fn default() -> Hud {
        let outline: Vec<[f64; 2]> = glass();
        let surf = face_surface(&SHAPE);
        let plane_at = |h: f64| {
            let o = surf.at(0.0, 0.0, h);
            [o, sub(surf.at(1.0, 0.0, h), o), sub(surf.at(0.0, 1.0, h), o)]
        };
        let (plane, rim) = (plane_at(DEEP), plane_at(RIM));
        let rails = [Rail::of(&outline, 1.0), Rail::of(&outline, -1.0)];
        let most = rails.iter().map(|r| r.points.len()).max().unwrap_or(0);
        Hud {
            painter: Painter::default(),
            outline: outline.iter().map(|p| [p[0] as f32, p[1] as f32]).collect(),
            plane,
            rim,
            rails,
            made_for: None,
            on: Vec::with_capacity(most),
            line: Vec::with_capacity(most),
            fades: Vec::with_capacity(most),
            modes: ByMode::default(),
            took: std::time::Duration::ZERO,
            up: false,
        }
    }
}

impl crate::flown::Flown {
    /// The HUD this frame, told the scene: none but from the seat the jumper is flown from, its power up or going down, not from the chase view.
    pub(crate) fn hud_beat(&mut self, card: &Card, scene: &mut Scene) -> Result<(), String> {
        let started = std::time::Instant::now();
        // (None on a bare world's frames, as no jumper is drawn there: the land and the sky alone, compared frame to frame.)
        let shown = !self.bare && self.seated && self.chased.is_none() && self.pilots();
        let Some(p) = self.ship.as_ref().filter(|p| shown && p.flying.ship.drive > 0.002) else {
            self.hud.painter.marks.clear();
            self.hud.up = false;
            self.hud.modes.track.marks = Default::default();
            self.hud.took = started.elapsed();
            scene.hud_told(&card.queue, &Block::default(), &[]);
            return Ok(());
        };
        let b = &p.flying.ship;
        let size = scene.size();
        let focal = f64::from(size[0]) / (2.0 * f64::from(self.wide()));
        let unit = focal / POINTS;
        let h = &mut self.hud;
        h.up = true;
        // (Its letters at their sizes on this window, made anew where it or the view's width changes; given again to a new card.)
        let wanted = (size[0], (unit * 1000.0).round() as u32);
        let remade = h.made_for != Some(wanted) || h.painter.letters.is_none();
        if remade {
            h.painter.letters = Some(ui::letters::made(&SIZES.map(|s| (s * unit) as f32)));
            h.made_for = Some(wanted);
        }
        if let Some(l) = h.painter.letters.as_ref().filter(|_| remade || !scene.hud_has()) {
            scene.hud_put((&card.device, &card.queue), &l.picture, l.size, &h.outline)?;
        }
        let [ex, ez] = self.over.under.chart.flat(self.at.up, self.over.radius());
        let lens = Lens { eye: [ex, self.at.y, ez], axes: crate::dhd_hand::view_axes(&self.at), focal, size: [f64::from(size[0]), f64::from(size[1])] };
        let turn = matrix_of(b.q);
        let seen = |[o, a, u]: [[f64; 3]; 3]| Pane {
            origin: lens.turned(sub(add(b.at, out_of(&turn, o)), lens.eye)),
            across: lens.turned(out_of(&turn, a)),
            up: lens.turned(out_of(&turn, u)),
        };
        let (pane, rim) = (seen(h.plane), seen(h.rim));
        // (The eye's place across the glass: its own frame's port way, from the jumper's middle.)
        let across = dot(sub(lens.eye, b.at), [turn[0], turn[1], turn[2]]);
        let flight = flight_of(p, self.controls.throttle(), self.over.radius(), self.over.under.sea());
        let rail = &h.rails[usize::from(across < 0.0)];
        h.painter.begin(unit);
        let mut laid = Laid { lens: &lens, rim: &rim, across, rail, on: &mut h.on, line: &mut h.line, fades: &mut h.fades };
        let edged = edge(&mut h.painter, &mut laid, &flight);
        h.modes.track.marks = Default::default();
        let under = &self.over.under;
        let land = Land {
            place: &under.place,
            chart: &under.chart,
            squares: self.made.squares(),
            radius: self.over.radius(),
            sea: under.sea(),
            sight: (!self.bare).then_some(&self.sight),
        };
        h.modes.lay(&mut h.painter, (&laid, &edged, &flight), (&land, &self.forest), (&self.at, b, p.high), (&h.outline, p, &self.over));
        // (The hologram's own picture, drawn first in the frame: its pass's.)
        if let Some(pic) = h.modes.pictured() {
            scene.holo_sized(&card.device, pic.size)?;
            scene.holo_told((&card.device, &card.queue), &pic.block, pic.used, &pic.flat, &pic.stood);
        }
        let f = |v: [f64; 3]| [v[0] as f32, v[1] as f32, v[2] as f32, 0.0];
        let block = Block {
            window: [size[0] as f32, size[1] as f32],
            per_px: (1.0 / focal) as f32,
            bright: b.drive.clamp(0.0, 1.0) as f32,
            marks: 0,
            outline: h.outline.len() as u32,
            pad: [0.0; 2],
            origin: f(pane.origin),
            across: f(pane.across),
            up: f(pane.up),
        };
        scene.hud_told(&card.queue, &block, &h.painter.marks);
        h.took = started.elapsed();
        Ok(())
    }
}
impl crate::flown::Flown {
    /// How many marks its HUD laid this frame.
    pub fn hud_marks(&self) -> usize {
        self.hud.painter.marks.len()
    }
    /// How many marks of its track on the land it found this frame (before they are chosen), at how many places of it the land's height is held, and how
    /// long its HUD took to lay.
    pub fn hud_track(&self) -> (usize, usize, std::time::Duration) {
        (self.hud.modes.track.marks.iter().flatten().count(), self.hud.modes.track.held(), self.hud.took)
    }
    /// At how many points of its relief in hover the land's height is read.
    pub fn hud_relief(&self) -> usize {
        self.hud.modes.relief.held()
    }
    /// What its hologram's picture was told this frame, if it was: how many trees by their pictures, and how many corners of flat faces.
    pub fn hud_picture(&self) -> Option<(usize, usize)> {
        self.hud.modes.pictured().map(|p| (p.stood.len(), p.flat.len()))
    }
    /// Its path in space this frame, if it is in space mode: in how many seconds it meets the ground (none: it does not, in the turn followed), its
    /// highest and lowest over the ground (m).
    pub fn hud_path(&self) -> Option<(Option<f64>, [f64; 2])> {
        self.hud.modes.path.map(|p| (p.meets.map(|m| m.after), p.apses))
    }
    /// The display key, at the controls with the HUD up: the next display out, or them put away; false where the HUD is not up (the key is then the
    /// address book's).
    pub fn hud_call(&mut self) -> bool {
        if self.hud.up {
            let d = &mut self.hud.modes.displays;
            d.call(d.mode.unwrap_or(Mode::Hover));
        }
        self.hud.up
    }
    /// For its hints, the HUD up: what the display key brings next, and whether a display is out (the cursor on the use key held).
    pub fn hud_keys(&self) -> Option<(&'static str, bool)> {
        let d = &self.hud.modes.displays;
        self.hud.up.then(|| (d.next(d.mode.unwrap_or(Mode::Hover)).map_or("Put the display away", |s| s.called()), d.out.is_some()))
    }
    /// Whether the cursor is out: the use key held at the controls, a display out.
    pub fn hud_cursor(&self) -> bool {
        self.hud.up && self.hud.modes.displays.out.is_some() && self.controls.using()
    }
    /// Where the cursor is (window px; none: not out).
    pub fn hud_pointer(&mut self, at: Option<[f64; 2]>) {
        self.hud.modes.displays.point(at);
    }
    /// The display out (its title), and how many rows it has this frame.
    pub fn hud_display(&self) -> Option<(&'static str, usize)> {
        let d = &self.hud.modes.displays;
        d.out.map(|s| (s.title(), d.rows.len()))
    }
    /// For the tests' pictures: the displays' time put ahead (s).
    pub fn hud_hurry(&mut self, s: f64) {
        self.hud.modes.displays.hurry(s);
    }
    /// How many places of the land its world has for it (`hud_places.rs`).
    pub fn hud_places(&self) -> usize {
        self.hud.modes.places.list.len()
    }
    /// How many things standing its relief keeps, and whether the jumper may set down where it is.
    pub fn hud_landing(&self) -> (usize, Option<crate::hud_relief::Landing>) {
        let r = &self.hud.modes.relief;
        (r.kept(), r.landing(&self.hud.modes.room))
    }
}

/// What the edge shows of a flight: its mode; its throttle's setting; its nose; where it goes and how fast as the land sees it (in space mode its drive
/// along its nose with it: the chart's speed across stretched to its height, as today's `seenOf`); its height over the sea, over what is under it, and in
/// space how high its orbit takes it.
fn flight_of(p: &crate::piloting::Piloting, throttle: f64, radius: f64, sea: Option<f64>) -> Flight {
    let (f, b) = (&p.flying, &p.flying.ship);
    let mode = if !b.flies {
        Mode::Hover
    } else if f.space.is_some() {
        Mode::Space
    } else {
        Mode::Flight
    };
    let nose = ways_in(b.q)[2];
    let drive = if f.space.is_some() { f.drive } else { 0.0 };
    let k = (radius + b.at[1]) / radius;
    let seen = [b.v[0] * k + nose[0] * drive, b.v[1] + nose[1] * drive, b.v[2] * k + nose[2] * drive];
    let speed = match &f.aloft {
        Some(a) => length(add(a.v, scale(ways_in(a.q)[2], drive))),
        None => length(seen),
    };
    let going = (speed > STILL).then_some(seen);
    let high = b.at[1] - sea.unwrap_or(0.0);
    let (height, under) = match mode {
        Mode::Hover => (p.high.map_or((None, high), |r| (Some("R"), r)), Some(("alt", high))),
        Mode::Flight => ((None, high), p.high.map(|r| ("R", r))),
        Mode::Space => ((None, high), f.aloft.as_ref().map(|a| ("AP", apoapsis(p, a, drive, radius) - sea.unwrap_or(0.0)))),
    };
    Flight { mode, throttle: if b.flies { throttle } else { 0.0 }, nose, going, speed, height, under }
}
/// How high its orbit takes it over the planet's radius, m (endless: falling off for good): as the stars see it go, the planet's turning added.
fn apoapsis(p: &crate::piloting::Piloting, a: &sim::aloft::Aloft, drive: f64, radius: f64) -> f64 {
    let w = p.spin();
    let turning = [w[1] * a.p[2] - w[2] * a.p[1], w[2] * a.p[0] - w[0] * a.p[2], w[0] * a.p[1] - w[1] * a.p[0]];
    let v = add(add(a.v, turning), scale(ways_in(a.q)[2], drive));
    sim::aloft::apses_of(a.p, v, p.gravity(), radius)[0]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn length(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

/// For tests: the pilot's seat's lens and the glass's rim, looking ahead (pitched down a little), and the glass's outline on the window.
#[cfg(test)]
pub(crate) fn seated() -> (Lens, Pane, Vec<[f32; 2]>) {
    let (lens, rim) = seated_at(1.0);
    (lens, rim, Hud::default().outline)
}
/// The same from the seat on that side (1 the pilot's, -1 the co-pilot's), the outline left out.
#[cfg(test)]
pub(crate) fn seated_at(side: f64) -> (Lens, Pane) {
    let hud = Hud::default();
    let turn = matrix_of([1.0, 0.0, 0.0, 0.0]);
    let eye = [0.56 * side, 1.499, 1.589];
    let at = world::moment::At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: core::f64::consts::PI, pitch: 0.15, roll: 0.0 };
    let lens = Lens { eye, axes: crate::dhd_hand::view_axes(&at), focal: 771.0, size: [1584.0, 861.0] };
    let rim = Pane { origin: lens.turned(sub(out_of(&turn, hud.rim[0]), eye)), across: lens.turned(out_of(&turn, hud.rim[1])), up: lens.turned(out_of(&turn, hud.rim[2])) };
    (lens, rim)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud_edge::Flight;
    use world::moment::At;

    /// A way at infinity falls where the frame's own matrix (`packet::eye::see`) puts it, however the eye is turned: what marks the world stays on it.
    #[test]
    fn a_way_at_infinity_falls_where_the_frame_puts_it() {
        let (w, h, wide) = (1584.0f64, 861.0f64, 1.02f32);
        for (yaw, pitch, roll) in [(0.0, 0.0, 0.0), (2.5, -0.3, 0.2), (-1.0, 0.6, -0.4)] {
            let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw, pitch, roll };
            let lens = Lens { eye: [120.0, 30.0, -4000.0], axes: crate::dhd_hand::view_axes(&at), focal: w / (2.0 * f64::from(wide)), size: [w, h] };
            let see = packet::eye::see(&packet::Eye { yaw: yaw as f32, pitch: pitch as f32, roll: roll as f32, at: [0.0; 3], wide }, (h / w) as f32);
            for d in [[0.2, -0.1, -1.0], [-0.5, 0.3, -0.8], [0.9, 0.05, -0.4], [0.0, 0.0, 1.0]] {
                let c = [0, 1, 3].map(|r| (0..3).map(|k| f64::from(see[4 * k + r]) * d[k]).sum::<f64>());
                match lens.way(d) {
                    Some(p) => {
                        let q = [0.5 * w * (1.0 + c[0] / c[2]), 0.5 * h * (1.0 - c[1] / c[2])];
                        assert!((p[0] - q[0]).abs() < 0.05 && (p[1] - q[1]).abs() < 0.05, "{d:?} turned {yaw} {pitch} {roll}: {p:?}, the frame's {q:?}");
                    }
                    None => assert!(c[2] <= 1e-6, "{d:?} is ahead"),
                }
            }
        }
    }

    /// From the pilot's seat (and the co-pilot's) of a jumper, looking ahead, down at the sill and round, every line of its edge lies on the glass:
    /// where its way from the eye meets the pane, inside the glass's outline, never off it nor over the frame.
    #[test]
    fn the_edge_lies_on_the_glass() {
        let mut hud = Hud::default();
        let glass: Vec<[f64; 2]> = glass();
        let inside = |p: [f64; 2]| {
            let mut inside = false;
            for i in 0..glass.len() {
                let (a, b) = (glass[i], glass[(i + glass.len() - 1) % glass.len()]);
                if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
                    inside = !inside;
                }
            }
            inside
        };
        let (w, h) = (1584.0, 861.0);
        let turn = matrix_of([1.0, 0.0, 0.0, 0.0]);
        let mut lines = 0;
        for side in [1.0, -1.0] {
            for (yaw, pitch) in [(0.0, 0.15), (0.3, 0.3), (-0.25, 0.0), (0.0, 0.45)] {
                let eye = [0.56 * side, 1.499, 1.589];
                let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: core::f64::consts::PI + yaw, pitch, roll: 0.0 };
                let lens = Lens { eye, axes: crate::dhd_hand::view_axes(&at), focal: 771.0, size: [w, h] };
                let seen =
                    |[o, a, u]: [[f64; 3]; 3]| Pane { origin: lens.turned(sub(out_of(&turn, o), eye)), across: lens.turned(out_of(&turn, a)), up: lens.turned(out_of(&turn, u)) };
                let (pane, rim) = (seen(hud.plane), seen(hud.rim));
                // (No nose nor where it goes on the window: the rail's lines alone.)
                let flight = Flight { mode: Mode::Flight, throttle: 0.5, nose: [0.0, 0.0, -1.0], going: None, speed: 0.0, height: (None, 0.0), under: None };
                hud.painter.begin(1.0);
                let rail = &hud.rails[usize::from(side < 0.0)];
                edge(&mut hud.painter, &mut Laid { lens: &lens, rim: &rim, across: eye[0], rail, on: &mut hud.on, line: &mut hud.line, fades: &mut hud.fades }, &flight);
                assert!(hud.painter.marks.len() > 40, "{side} {yaw} {pitch}: {} marks", hud.painter.marks.len());
                let n = cross(pane.across, pane.up);
                for m in &hud.painter.marks {
                    for end in [[m[0][0], m[0][1]], [m[0][2], m[0][3]]] {
                        let way = [(f64::from(end[0]) - 0.5 * w) / 771.0, (0.5 * h - f64::from(end[1])) / 771.0, 1.0];
                        let off = sub(scale(way, dot(n, pane.origin) / dot(n, way)), pane.origin);
                        let on = [dot(off, pane.across), dot(off, pane.up)];
                        assert!(inside(on), "seat {side}, looking {yaw} {pitch}: {end:?} meets the pane at {on:?}, off the glass");
                        lines += 1;
                    }
                }
            }
        }
        println!("{lines} ends of lines, all on the glass");
    }

    /// From either pilot's seat looking ahead, the jumper banked any way up to upside down (the seat's eye with it, so the glass stays where it is on the
    /// window), the horizon is drawn from where it crosses the rail into the glass: the part of it drawn holds the view's middle, and runs on into the
    /// glass from where it crosses the rail.
    #[test]
    fn the_horizon_runs_into_the_glass_at_any_bank() {
        let mut hud = Hud::default();
        for side in [1.0, -1.0] {
            let mut corner: Option<[f64; 2]> = None;
            for pitch in [0.0, 0.1] {
                for roll in [0.0, 0.6, -0.6, 1.2, -1.2, 1.7, -1.7, 2.6, -2.6, core::f64::consts::PI] {
                    // (Banked about its nose, right wing down for a roll to the right; its seat's eye with it.)
                    let turn = matrix_of([(0.5 * roll).cos(), 0.0, 0.0, (0.5 * roll).sin()]);
                    let eye = out_of(&turn, [0.56 * side, 1.499, 1.589]);
                    let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: core::f64::consts::PI, pitch, roll };
                    let lens = Lens { eye, axes: crate::dhd_hand::view_axes(&at), focal: 771.0, size: [1584.0, 861.0] };
                    let seen = |[o, a, u]: [[f64; 3]; 3]| Pane {
                        origin: lens.turned(sub(out_of(&turn, o), eye)),
                        across: lens.turned(out_of(&turn, a)),
                        up: lens.turned(out_of(&turn, u)),
                    };
                    let rim = seen(hud.rim);
                    let flight = Flight { mode: Mode::Flight, throttle: 0.5, nose: [0.0, 0.0, 1.0], going: None, speed: 0.0, height: (None, 0.0), under: None };
                    hud.painter.begin(1.0);
                    let rail = &hud.rails[usize::from(side < 0.0)];
                    let mut laid = Laid { lens: &lens, rim: &rim, across: 0.56 * side, rail, on: &mut hud.on, line: &mut hud.line, fades: &mut hud.fades };
                    let edged = edge(&mut hud.painter, &mut laid, &flight);
                    // (The glass where it is on the window whatever the bank: the eye banks with it.)
                    let c = laid.on[rail.corner].expect("its corner on the window");
                    let first = *corner.get_or_insert(c);
                    assert!(pitch > 0.0 || (c[0] - first[0]).hypot(c[1] - first[1]) < 1e-6, "seat {side}, roll {roll}: the glass's corner moved to {c:?} from {first:?}");
                    let h = crate::hud_flight::horizon(&lens, rail.side).expect("a horizon");
                    let (h, cross) = crate::hud_flight::oriented(&laid, edged.sign, h);
                    let from = cross.map_or(h.from, |(c, _)| h.from.max(h.along_to(c) + 20.0));
                    assert!(from < 0.0 && h.to > 0.0, "seat {side}, pitch {pitch}, roll {roll}: drawn from {from} to {}, crossing {cross:?}", h.to);
                    if let Some((c, n)) = cross {
                        assert!(n[0] * h.along[0] + n[1] * h.along[1] > 0.0 && h.along_to(c) < 0.0, "seat {side}, roll {roll}: it runs out of the glass at {c:?}");
                    }
                }
            }
        }
    }

    fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    }
}
