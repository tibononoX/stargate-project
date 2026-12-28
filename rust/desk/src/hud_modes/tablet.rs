//! What the HUD that stands in a ship's cockpit as a sheet of light is laid of, in every mode (docs/teltak-plan/hud.md): on the glass, as far off as they are, the marks of the
//! world, its orbits and its way ahead, all of them the jumper's own; then on the sheet its plates, its screens and its band (`displays/tablet.rs`). The two stand on planes of
//! their own, so that the cockpit hides of each what is before it.
use sim::ship::{matrix_of, out_of};
use sim::views::{foot_of, ways_in};

use super::{ByMode, Land};
use crate::displays::go::Near as Target;
use crate::displays::hand::P2;
use crate::displays::light::{Light, POINTS};
use crate::displays::plates::toned;
use crate::displays::sheet::Sheet;
use crate::displays::tablet::ahead::{self, Way};
use crate::displays::tablet::band::Figures;
use crate::displays::{Displays, Flown, HIDDEN};
use crate::forest::Forest;
use crate::hud::{Hud, Lens, Pane};
use crate::hud_dock::Glass;
use crate::hud_edge::{Flight, Mode};
use crate::hud_flight::compass;
use crate::hud_holo::{add, sub};
use crate::hud_in_orbit::Orbit;
use crate::hud_painter::Painter;

/// How it is seen this frame: the eye; its sheet; the window as a pane, its outline; the ship's ways as the eye has them (to its right, up, to its nose); from outside.
pub struct Seen<'a> {
    pub lens: &'a Lens,
    pub sheet: &'a Sheet<'a>,
    pub window: &'a Pane,
    pub edge: &'a [[f32; 2]],
    pub ship: [[f64; 3]; 3],
    pub outside: bool,
}
/// The hologram's front's foot over its screen's foot, and how large it is: of a screen half as high, and more as it grows.
const FOOT: f64 = 6.0;
const LARGE: f64 = 0.86;
const HALF: f64 = 125.0;

impl Hud {
    /// So many points a radian, where it stands in the cockpit.
    pub(crate) const STANDING: f64 = POINTS;
    /// One that stands in the cockpit as a sheet of light, before the eye at rest in the seat, `eye` in the ship's own frame (docs/teltak-plan/hud.md).
    pub(crate) fn in_cockpit(&mut self, by: &crate::hud::Seen<'_>, eye: [f64; 3]) -> crate::hud::Planes {
        let (h, lens, b) = (self, by.lens, &by.pilot.flying.ship);
        let ship = ways(lens, b.q);
        let rests = lens.turned(sub(add(foot_of(b), out_of(&matrix_of(b.q), eye)), lens.eye));
        let light = Light::of(rests, ship, h.displays.tablet.bent());
        let sheet = if by.outside { Sheet::flat(lens, by.unit) } else { Sheet::standing(lens, light) };
        let window = h.outside.pane(lens, by.unit);
        // (Seen from back in the ship, its lines and its lights as much finer as it is smaller.)
        if h.displays.left {
            h.painter.unit *= light.nearer();
        }
        h.displays.tablet_begun(&sheet, by.told, by.asked);
        let seen = Seen { lens, sheet: &sheet, window: &window, edge: &h.outside.edge, ship, outside: by.outside };
        let split = h.modes.lay_on_sheet(&mut h.painter, &seen, (by.land, by.forest), (by.at, b, by.pilot.high), (by.pilot, by.over), (&mut h.displays, by.told, by.flight));
        let far = Pane { origin: [0.0, 0.0, ahead::FAR], across: [1.0, 0.0, 0.0], up: [0.0, 1.0, 0.0] };
        if by.outside { ([window, window], usize::MAX, 0) } else { ([far, light.plane()], split, 0) }
    }
}
impl ByMode {
    /// All of it. Which of its marks is the first that stands on the sheet.
    pub fn lay_on_sheet(
        &mut self,
        painter: &mut Painter,
        s: &Seen<'_>,
        (land, forest): (&Land<'_>, &Forest),
        (at, b, high): (&world::moment::At, &sim::ship::Body, Option<f64>),
        (pilot, over): (&crate::piloting::Piloting, &world::moment::Over),
        (shows, told, flight): (&mut Displays, &Flown<'_>, &Flight),
    ) -> usize {
        let under = &over.under;
        (self.holo.picture.laid, shows.under.clear.prints) = (false, [None; 2]);
        let glass = &Glass::new(s.lens, s.window, s.edge, painter.unit);
        glass.gilt.set(true);
        glass.level.set((!flight.mode.out()).then(|| s.lens.turned([0.0, 1.0, 0.0])));
        for b in shows.tablet.boxes(s.sheet) {
            glass.keep(b);
        }
        if s.outside {
            glass.keep(crate::hud_outside::Outside::hints(s.lens.size, painter.unit / crate::hud_outside::SMALLER));
        }
        let ahead = Sheet::ahead(s.lens, s.ship);
        let (north, east) = compass(land.place.globe.from_map([0.0, 1.0, 0.0]), land.chart.frame(at.up), at.up);
        let way = Way { lens: s.lens, ship: s.ship, nose: flight.nose, going: flight.going, north, east, mode: flight.mode, covered: shows.tablet.over() };
        // (From outside, how it lies is seen.)
        if let Some(b) = ahead::room(&ahead, &way).filter(|_| !s.outside) {
            glass.keep(b);
        }
        self.by = None;
        self.path = flight.mode.out().then(|| self.path_of(pilot, under, land.radius)).flatten();
        let from = crate::hud_space::From { at, chart: land.chart, radius: land.radius, sea: land.sea };
        let first = painter.marks.len();
        if self.orbits && flight.mode.out() {
            crate::hud_orbits::orbits(painter, glass, &from, pilot.bodies(), (&over.light.sky.system, &over.light.hour.heavens, over.light.hour.time));
        }
        if let Some(o) = (flight.mode == Mode::Orbit).then(|| Orbit::now(pilot, land.radius, land.sea)).flatten() {
            crate::hud_round::round(painter, glass, &from, &o, super::folds(b));
        }
        let mut here = super::here((&from, glass, None), land, (pilot, flight));
        self.destinations(painter, &mut here, shows, (land, over, at), (pilot, flight));
        let near = Target { here: &here, places: &self.places, which: land.place.mapped.facts.which };
        let on_land = if s.outside { s.sheet } else { &ahead };
        shows.tablet_land(painter, on_land, first, (&near, land.sea));
        if !s.outside {
            ahead::ahead(painter, &ahead, &way);
        }
        // (What its screens and its band stand before.)
        let tablet = &shows.tablet;
        painter.dimmed_by(first, &|w| if s.sheet.point(w).is_some_and(|p| tablet.covers(p)) { 1.0 - HIDDEN } else { 1.0 });
        let split = painter.marks.len();
        shows.tablet_plates(painter, s.sheet);
        if flight.mode == Mode::Hover {
            self.floor(painter, s.sheet, (land, forest), (b, high), shows);
        }
        let near = Target { here: &here, places: &self.places, which: land.place.mapped.facts.which };
        shows.go.comes(&near);
        let picked = shows.go.picked(&near).zip(shows.go.kind()).map(|((.., name), kind)| (kind, name, self.places.far));
        let below = self.below((land, over), pilot, (b, here.gate));
        shows.under.falls = self.path.as_ref().is_some_and(crate::displays::globe::falls);
        // (Over no planet, nowhere on it.)
        let place = if self.by.is_none() { crate::hud_where::at((land.place, at.up)) } else { Default::default() };
        shows.tablet_laid(painter, s.sheet, told, (&near, &below), &Figures { flight, at: place, picked });
        painter.toned(first, &toned);
        split
    }
    /// The ground right under it as it hovers, on its screen.
    fn floor(&mut self, painter: &mut Painter, sheet: &Sheet<'_>, land: (&Land<'_>, &Forest), (b, high): (&sim::ship::Body, Option<f64>), shows: &mut Displays) {
        let Some((shown, out)) = self.ground_under(land, (b, high), shows) else { return };
        let Some(([x0, y0, x1, y1], much)) = shows.tablet_floor() else { return };
        // (What stands on it with it, half as high again; one's head turned from it, none of it is drawn.)
        if !sheet.sees([x0, y0 - 0.5 * (y1 - y0), x1, y1]) {
            return;
        }
        let k = LARGE * ((y1 - y0) / HALF).sqrt();
        let foot = [0.5 * (x0 + x1), y1 - FOOT * k];
        let Some((on, unit)) = stands(sheet, foot) else { return };
        let from = painter.marks.len();
        crate::hud_holo::standing(painter, (on, unit * k, false), (&self.relief, &shown), &mut self.holo);
        if let Some(v) = &self.holo.view {
            shows.under.clear.lay(painter, v, &self.relief, out);
        }
        let there = shows.under.holo * much;
        if there < 1.0 {
            painter.dimmed(from, there as f32);
        }
    }
}
/// A place of the sheet on the window (px), its ways right and up there (units), how many px a point of it is there.
fn stands(sheet: &Sheet<'_>, [x, y]: P2) -> Option<((P2, P2, P2), f64)> {
    const BY: f64 = 20.0;
    let (at, right, up) = (sheet.on([x, y])?, sheet.on([x + BY, y])?, sheet.on([x, y - BY])?);
    let way = |p: P2| {
        let d = [p[0] - at[0], p[1] - at[1]];
        let l = d[0].hypot(d[1]).max(1e-9);
        (d.map(|v| v / l), l / BY)
    };
    let ((right, a), (up, b)) = (way(right), way(up));
    Some(((at, right, up), 0.5 * (a + b)))
}
/// The ship's ways as the eye has them: to its right, up, to its nose.
pub fn ways(lens: &Lens, q: sim::ship::Q) -> [[f64; 3]; 3] {
    let [port, up, nose] = ways_in(q).map(|w| lens.turned(w));
    [port.map(|v| -v), up, nose]
}
