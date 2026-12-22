//! What the HUD's modes lay past its edge (rust/docs/systems/the-jumpers-hud.md): in flight its horizon and its track on the land (`hud_flight.rs`,
//! `hud_track.rs`), in hover its relief under it (`hud_relief.rs`, `hud_holo.rs`) and what stands there (`hud_stands.rs`); what they keep from frame
//! to frame, and their one reader of the land.
use sim::ship::{Body, matrix_of, out_of};
use sim::views::ways_in;
use world::moment::At;
use world::worlds::Ground;

use crate::hud_display::{Displays, To};
use crate::hud_dock::Glass;
use crate::hud_edge::{Edged, Flight, Laid, Mode};
use crate::hud_flight::{Seen, compass};
use crate::hud_holo::Shown;
use crate::hud_orbit::{POINTS, Path};
use crate::hud_painter::Painter;
use crate::hud_relief::{KEPT, RADII, Relief};
use crate::hud_stands::{Near, Room, around};
use crate::hud_track::{Land, Track};

/// How high the gate's middle stands over its ground, m: where it is marked.
const GATE_HIGH: f64 = 3.3;

/// What the modes keep from frame to frame: the track on the land, the relief under it, and one reader of the land for both (made the first time
/// either reads it, some 6 MB).
#[derive(Default)]
pub struct ByMode {
    pub track: Track,
    pub relief: Relief,
    /// The jumper's room on the ground, as last laid in hover; the hologram's lists, kept.
    pub room: Room,
    holo: crate::hud_holo::Kept,
    ground: Option<Ground>,
    /// A line's points on the window, kept.
    line: Vec<[f64; 2]>,
    /// Its path in space this frame (`hud_orbit.rs`), and the way to where it last met the ground (its height there read for the next).
    pub path: Option<Path>,
    meet: Option<[f64; 3]>,
    /// The land's places and the destinations (`hud_places.rs`).
    pub places: crate::hud_places::Places,
    /// The displays called out of the pillar (`hud_display.rs`), and what THE LAND's keeps of its world (`hud_land.rs`).
    pub displays: Displays,
    facts: crate::hud_land::Facts,
}
impl ByMode {
    /// What the mode lays past the edge this frame (the edge laid: `laid`, `edged`; the flight it tells of), on the land under the eye `at`, of the
    /// jumper's body and its radio height: in flight the horizon and the track on the land, north on the chart at the eye (the planet's pole, its map's
    /// up); in hover the relief under it, as wide as its height asks, what stands on it (of the forest round: its trees, what lies among them), the
    /// gate on it, whether it may set down.
    pub fn lay(
        &mut self,
        painter: &mut Painter,
        (laid, edged, flight): (&Laid<'_>, &Edged, &Flight),
        (land, forest): (&Land<'_>, &crate::forest::Forest),
        (at, b, high): (&At, &Body, Option<f64>),
        (outline, pilot, over): (&[[f32; 2]], &crate::piloting::Piloting, &world::moment::Over),
    ) {
        let under = &over.under;
        self.holo.picture.laid = false;
        if self.line.capacity() < POINTS {
            self.line.reserve(POINTS);
        }
        let glass = &Glass { lens: laid.lens, rim: laid.rim, outline, taken: Default::default() };
        keep_clear(glass, edged.tabs, painter.unit);
        // (Where it goes, out of sight: in flight and in space, not while it hovers.)
        if flight.mode != Mode::Hover {
            crate::hud_space::going(painter, glass, flight.going);
        }
        self.path = (flight.mode == Mode::Space).then(|| self.path_of(pilot, under, land.radius)).flatten();
        let from = crate::hud_space::From { at, chart: land.chart, radius: land.radius, sea: land.sea };
        // (Its places and destinations, in every mode.)
        self.places.of(land.place, under, &over.light.sky.system.map);
        let gate = land.place.globe.from_map(land.place.gate.place.up);
        let here = crate::hud_places::Here {
            from: &from,
            glass,
            figures: edged.figures,
            space: flight.mode == Mode::Space,
            gate: [0, 1, 2].map(|k| gate[k] * (land.radius + GATE_HIGH)),
            bodies: pilot.bodies(),
            going: flight.going,
            kept: self.displays.kept.and_then(|k| if let To::Body(id) = k.to { Some(id) } else { None }),
        };
        self.places.lay(painter, &here);
        // (Where it is, for THE LAND's own rows: the way to it, the way it goes along the ground, how high it is.)
        let now = (self.displays.out == Some(crate::hud_display::Shown::Land)).then(|| {
            self.facts.of(land.place);
            let up = land.chart.way([b.at[0], b.at[2]], land.radius);
            let frame = land.chart.frame(at.up);
            let going = flight.going.and_then(|g| {
                let w = [0, 1, 2].map(|k| g[0] * frame[0][k] + g[1] * frame[1][k] + g[2] * frame[2][k]);
                let k = w[0] * up[0] + w[1] * up[1] + w[2] * up[2];
                let t = [w[0] - k * up[0], w[1] - k * up[1], w[2] - k * up[2]];
                let l = (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt();
                (l > 1e-3).then(|| t.map(|c| c / l))
            });
            crate::hud_land::Now { place: land.place, under, up, going, high: b.at[1], air: pilot.air(), gravity: pilot.gravity() }
        });
        self.displays(painter, (laid, edged), (&here, flight.mode), now.as_ref());
        if flight.mode == Mode::Space {
            if let Some(path) = self.path.as_ref() {
                crate::hud_space::space(painter, glass, &from, path, &mut self.line);
            }
            return;
        }
        let Some(squares) = land.squares else { return };
        let place = land.place;
        let reader = self.ground.get_or_insert_with(|| Ground::new(place.mapped.map.size));
        match flight.mode {
            Mode::Flight => {
                let (north, east) = compass(place.globe.from_map([0.0, 1.0, 0.0]), land.chart.frame(at.up), at.up);
                self.track.beat((land, reader), at, (b.at, b.v, out_of(&matrix_of(b.q), b.w)[1]));
                let seen = Seen { north, east, going: flight.going, track: &self.track.marks, figures: edged.figures };
                crate::hud_flight::flight(painter, laid, edged.sign, &seen);
            }
            Mode::Hover => {
                let (chart, radius, sea) = (land.chart, land.radius, land.sea);
                // (Its ground's height there, raised to the sea, and whether it is the sea.)
                let mut read = |c: [f64; 2]| {
                    let way = chart.way(c, radius);
                    reader.hold(place, way, |key| squares.get(key)).then(|| {
                        let bed = reader.bed(place, way);
                        sea.map_or((bed, false), |s| (bed.max(s), bed < s))
                    })
                };
                let k = Relief::radius_for(high.unwrap_or(0.0));
                let spot = [b.at[0], b.at[2]];
                self.relief.beat((place.mapped.facts.which, *chart, k), spot, &mut read);
                let nose = ways_in(b.q)[2];
                let level = nose[0].hypot(nose[2]);
                let ahead = if level > 1e-6 { [nose[0] / level, nose[2] / level] } else { [0.0, -1.0] };
                let gate = chart.flat(place.globe.from_map(place.gate.place.up), radius);
                // (What stands round, a share of it this frame: as far as the block's corners, and a crown's width past them; no farther than the relief
                // keeps it.)
                let room = Room { at: spot, ahead };
                self.room = room;
                let near = Near::of(place, chart, spot, ((RADII[k] * core::f64::consts::SQRT_2).min(KEPT) + 8.0, self.relief.share()));
                self.relief.stood(&room, &mut |out| around(forest, (gate, chart.at_gate), &near, out));
                let shown = Shown { at: spot, ahead, high: high.unwrap_or(0.0), gate, landing: self.relief.landing(&room) };
                crate::hud_holo::holo(painter, (laid, edged.sign), (&self.relief, &shown), &mut self.holo);
            }
            Mode::Space => {}
        }
    }
    /// The displays this frame: the orbit's out by itself where the path meets the ground soon; the one out, its rows; the place kept as the target.
    fn displays(&mut self, painter: &mut Painter, (laid, edged): (&Laid<'_>, &Edged), (here, mode): (&crate::hud_places::Here<'_>, Mode), now: Option<&crate::hud_land::Now<'_>>) {
        let d = &mut self.displays;
        d.by_itself(mode, self.path.as_ref().and_then(|p| p.meets).map(|m| m.after));
        if let Some(shown) = d.out {
            let told = crate::hud_rows::Told { path: self.path.as_ref(), places: &self.places, bodies: here.bodies, from: here.from, land: now.map(|n| (&self.facts, n)) };
            crate::hud_rows::rows(&mut d.rows, shown, &told);
        }
        let (lens, glass, from) = (here.glass.lens, here.glass, here.from);
        let place_on = |to: To| {
            let e = match to {
                To::At(at) => from.seen(at)?,
                To::Body(id) => from.way(here.bodies.iter().find(|b| b.id == Some(id))?.at),
            };
            lens.on_window(lens.turned(e)).filter(|w| glass.through(*w))
        };
        d.lay(painter, (laid, edged.sign, edged.figures), &place_on);
        if let Some(k) = d.kept
            && let To::At(at) = k.to
        {
            crate::hud_places::destination(painter, here, at, (k.name.as_str(), 0.0));
        }
    }
    /// In space, its path as Kepler has it: from its place and speed as the stars see it, its drive along its nose counted, round a ground as high as
    /// the land was where it last met it, or the sea; none far out or where a moon carries it.
    fn path_of(&mut self, p: &crate::piloting::Piloting, under: &world::moment::Under, r: f64) -> Option<Path> {
        let f = &p.flying;
        let a = f.aloft.as_ref().filter(|_| f.far.is_none() && f.carry.as_ref().is_none_or(|c| c.share < 0.5))?;
        let nose = ways_in(a.q)[2];
        let v = [a.v[0] + nose[0] * f.drive, a.v[1] + nose[1] * f.drive, a.v[2] + nose[2] * f.drive];
        let g = self.meet.map_or(f64::NEG_INFINITY, |w| under.coarse(w)).max(under.sea().unwrap_or(f64::NEG_INFINITY));
        let g = if g.is_finite() { g } else { 0.0 };
        let path = crate::hud_orbit::path(a.p, v, p.gravity() * r * r, p.spin(), r + g);
        self.meet = path.and_then(|q| q.meets).map(|m| {
            let l = (m.at[0] * m.at[0] + m.at[1] * m.at[1] + m.at[2] * m.at[2]).sqrt();
            [m.at[0] / l, m.at[1] / l, m.at[2] / l]
        });
        path
    }
    /// What the hologram's picture is told this frame, if it was laid.
    pub fn pictured(&self) -> Option<&crate::hud_pictured::Pictured> {
        self.holo.picture.laid.then_some(&self.holo.picture)
    }
}

/// The sill's tabs taken on the glass (their box, px): no dock on them.
fn keep_clear(glass: &Glass<'_>, tabs: Option<[f64; 4]>, unit: f64) {
    let Some([x0, y0, x1, y1]) = tabs else { return };
    let mut taken = glass.taken.borrow_mut();
    let (y, n) = (0.5 * (y0 + y1), (((x1 - x0) / (100.0 * unit)).ceil() as usize).clamp(1, crate::hud_dock::TAKEN / 2));
    for k in 0..=n {
        taken.0[k] = [x0 + (x1 - x0) * k as f64 / n as f64, y];
    }
    taken.1 = n + 1;
}
