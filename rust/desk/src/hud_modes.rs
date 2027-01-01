//! What the HUD's modes lay past its edge (rust/docs/systems/the-jumpers-hud.md): in flight its horizon (`hud_flight.rs`), in hover its
//! relief under it (`hud_relief.rs`, `hud_holo.rs`) and what stands there (`hud_stands.rs`); what they keep from frame to frame.
mod flat;
pub mod tablet;

use sim::ship::Body;
use sim::views::ways_in;
use world::moment::{At, Chart};
use world::worlds::{Ground, Placed, Squares};

use crate::arriving::{Arriving, Read, Soon};
use crate::displays::go::Near as Target;
use crate::displays::hand::Icon;
use crate::displays::{Displays, clear};
use crate::hud_dock::Glass;
use crate::hud_edge::{Edged, Flight, Laid, Mode};
use crate::hud_flight::{Seen, compass};
use crate::hud_holo::Shown;
use crate::hud_in_orbit::{By, Orbit};
use crate::hud_orbit::Path;
use crate::hud_painter::Painter;
use crate::hud_places::Here;
use crate::hud_relief::{KEPT, RADII, Relief};
use crate::hud_stands::{Near, Room, around};

/// How much of its orbit is told, 0 to 1: as its pods go in; for a ship whose wings stay out there, all of it.
fn folds(b: &sim::ship::Body) -> f64 {
    if b.craft.spec().orbits_open && !b.flies { 1.0 } else { 1.0 - b.pods.at.clamp(0.0, 1.0) }
}
/// How high the gate's middle stands over its ground, m: where it is marked.
const GATE_HIGH: f64 = 3.3;

/// Whether a world has its Stargate: a gate's own world alone, none of the bodies beside it.
pub(crate) fn has_gate(place: &Placed) -> bool {
    let which = place.mapped.facts.which;
    which == world::worlds::Which::gate(which.seed)
}

/// What its places and destinations are laid on.
fn here<'a>((from, glass, figures): (&'a crate::hud_space::From<'a>, &'a Glass<'a>, Option<[f64; 4]>), land: &Land<'_>, (pilot, flight): (&'a crate::piloting::Piloting, &Flight)) -> Here<'a> {
    // (Its Stargate, where it has one: the bodies beside a gate's world have none, ticket 118.)
    let gate = has_gate(land.place).then(|| land.place.globe.from_map(land.place.gate.place.up).map(|v| v * (land.radius + GATE_HIGH)));
    Here { from, glass, figures, space: flight.mode.out(), gate, bodies: pilot.bodies(), going: flight.going, picked: None, soon: Soon::Closing }
}
/// The land under the jumper, this frame: the world's place and its chart, its squares, its radius (m), its sea's top (m over the gate's ground).
pub struct Land<'a> {
    pub place: &'a Placed,
    pub chart: &'a Chart,
    pub squares: Option<&'a Squares>,
    pub radius: f64,
    pub sea: Option<f64>,
    /// The other ships there are.
    pub moored: &'a crate::berths::Berths,
}

/// What the modes keep from frame to frame: the relief under it and its reader of the land (made the first time it reads it, some 6 MB).
#[derive(Default)]
pub struct ByMode {
    pub relief: Relief,
    /// The jumper's room on the ground, as last laid in hover; the hologram's lists, kept.
    pub room: Room,
    holo: crate::hud_holo::Kept,
    ground: Option<Ground>,
    /// Its path in space this frame (`hud_orbit.rs`), and the way to where it last met the ground (its height there read for the next).
    pub path: Option<Path>,
    /// What that is round, where it is not the world under it as its land turns: another body, its sun, or that world from far out, as the stars see it.
    pub by: Option<By>,
    /// Whether the bodies' own orbits are laid, in space (`hud_orbits.rs`): the player's option.
    pub orbits: bool,
    meet: Option<[f64; 3]>,
    /// How much faster it must go to stay up, m/s.
    need: f64,
    /// The land's places and the destinations (`hud_places.rs`).
    pub places: crate::hud_places::Places,
    /// How long it still is to the target kept, or to what one goes at.
    pub arriving: Arriving,
}
impl ByMode {
    /// What the tabs read of its speed and its way, at that throttle, on a planet of that radius; whether nothing keeps it off the ground.
    pub fn read(&self, p: &crate::piloting::Piloting, now: (f64, f64), free: bool) -> Read {
        Read { free, ..Read::of(p, now, &self.places, &self.arriving) }
    }
    /// What the mode lays past the edge this frame (the edge laid: `laid`, `edged`; the flight it tells of), on the land under the eye `at`, of the
    /// jumper's body and its radio height: in flight the horizon, north on the chart at the eye (the planet's pole, its map's
    /// up); in hover the relief under it, as wide as its height asks, what stands on it (of the forest round: its trees, what lies among them), the
    /// gate on it, whether it may set down.
    pub fn lay(
        &mut self,
        painter: &mut Painter,
        (laid, edged, flight): (&Laid<'_>, &Edged, &Flight),
        (land, forest): (&Land<'_>, &crate::forest::Forest),
        (at, b, high): (&At, &Body, Option<f64>),
        (outline, pilot, over): (&[[f32; 2]], &crate::piloting::Piloting, &world::moment::Over),
        (shows, seen, told, marks): (&mut Displays, &crate::displays::Glass<'_>, &crate::displays::Flown<'_>, [usize; 2]),
    ) {
        let under = &over.under;
        (self.holo.picture.laid, shows.under.clear.prints) = (false, [None; 2]);
        let glass = &Glass::new(laid.lens, laid.rim, outline, painter.unit);
        // (Far out in space nothing is level; near a world, turns are told against its horizon.)
        glass.level.set((!flight.mode.out()).then(|| laid.lens.turned([0.0, 1.0, 0.0])));
        if let Some(tabs) = edged.tabs {
            glass.keep_tabs(tabs);
        }
        if laid.rail.foot {
            glass.keep(crate::hud_outside::Outside::hints(laid.lens.size, painter.unit));
        }
        // (The displays out, laid after the docks.)
        for b in shows.boxes(seen).into_iter().flatten() {
            glass.keep(b);
        }
        // (In orbit mode, its orbit; as its pods fold; its picture not under the display that tells the same.)
        let orbit = (flight.mode == Mode::Orbit).then(|| Orbit::now(pilot, land.radius, land.sea)).flatten();
        let folds = folds(b);
        let pictured = folds * (1.0 - shows.called.out[Icon::Under as usize].v);
        if let Some(b) = orbit.filter(|_| pictured > 0.01).and_then(|_| crate::hud_in_orbit::taken(laid, edged, painter.unit)) {
            glass.keep(b);
        }
        self.by = None;
        self.path = flight.mode.out().then(|| self.path_of(pilot, under, land.radius)).flatten();
        let from = crate::hud_space::From { at, chart: land.chart, radius: land.radius, sea: land.sea };
        if self.orbits && flight.mode.out() {
            crate::hud_orbits::orbits(painter, glass, &from, (pilot.bodies(), shows.go.body()), (&over.light.sky.system, &over.light.hour.heavens, over.light.hour.time));
        }
        if let Some(o) = &orbit {
            crate::hud_round::round(painter, glass, &from, o, folds);
        }
        // (Where on the planet it is; over no planet, nowhere.)
        let told_at = edged.figures.filter(|_| self.by.is_none());
        if let Some(tab) = told_at {
            crate::hud_where::kept(painter, glass, tab);
        }
        // (Its places and destinations, in every mode.)
        let mut here = here((&from, glass, edged.figures), land, (pilot, flight));
        self.destinations(painter, &mut here, shows, (land, over, at), (pilot, flight));
        self.own(painter, (laid, edged, flight, glass), (land, forest), (at, b, high), shows);
        if let Some(o) = &orbit {
            crate::hud_in_orbit::orbit(painter, laid, edged, o, pictured);
        }
        // (The displays, over all of it.)
        let near = Target { here: &here, places: &self.places, which: land.place.mapped.facts.which };
        shows.go.comes(&near);
        let below = self.below((land, over), pilot, (b, here.gate));
        shows.under.falls = self.path.as_ref().is_some_and(crate::displays::globe::falls);
        shows.lay(painter, seen, told, marks, (&near, &below));
        if let Some(tab) = told_at {
            crate::hud_where::coordinates(painter, tab, (land.place, at.up));
        }
    }
    /// Its places and destinations: what is picked first, which all else gives way to.
    fn destinations(
        &mut self,
        painter: &mut Painter,
        here: &mut Here<'_>,
        shows: &mut Displays,
        (land, over, at): (&Land<'_>, &world::moment::Over, &At),
        (pilot, flight): (&crate::piloting::Piloting, &Flight),
    ) {
        let which = land.place.mapped.facts.which;
        shows.go.of(which, &over.light.sky.system.map, &self.places);
        let aim = shows.go.aim(&Target { here, places: &self.places, which });
        here.soon = self.arriving.step((aim, shows.go.came), here, pilot, (flight.throttle, land.radius));
        let picked = shows.go.picked(&Target { here, places: &self.places, which });
        here.picked = picked.map(|q| q.0);
        if let Some((at, radius, name)) = &picked {
            self.places.target(painter, here, (*at, *radius, name.as_str()));
        }
        self.places.lay(painter, here);
        self.places.name(painter, here, at.y - over.under.coarse(at.up).max(land.sea.unwrap_or(f64::NEG_INFINITY)));
    }
    /// The world under the jumper and how it goes over it, for the displays: in space as the stars' sums have it, else on the chart.
    fn below<'a>(&'a self, (land, over): (&Land<'a>, &'a world::moment::Over), p: &crate::piloting::Piloting, (b, stands): (&Body, Option<[f64; 3]>)) -> crate::displays::under::Below<'a> {
        let unit = |v: [f64; 3]| {
            let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9);
            (v.map(|c| c / l), l)
        };
        let (up, high, going, nose) = match &p.flying.aloft {
            Some(a) => {
                let (up, l) = unit(a.p);
                (up, l - land.radius, a.v, ways_in(a.q)[2])
            }
            None => {
                let up = land.chart.way([b.at[0], b.at[2]], land.radius);
                let f = land.chart.frame(up);
                let out = |v: [f64; 3]| core::array::from_fn(|c| f[0][c] * v[0] + f[1][c] * v[1] + f[2][c] * v[2]);
                let path = sim::drive::path_of(b.q, b.lags);
                (up, b.at[1], out(core::array::from_fn(|c| b.v[c] + path[c] * p.driven())), out(ways_in(b.q)[2]))
            }
        };
        let sea = land.sea.unwrap_or(0.0);
        let find = |key| p.bodies().iter().find(|b| b.key == key);
        let body = find(self.by.map_or(sim::space::Which::Home, |b| b.key)).and_then(|b| b.id);
        // (Lit from where its sun is, as seen from the body told of.)
        let sun = self.by.zip(find(sim::space::Which::Sun)).map_or(over.light.hour.heavens.sun, |(b, s)| unit(core::array::from_fn(|k| s.at[k] - b.at[k])).0);
        crate::displays::under::Below {
            by: self.by.as_ref(),
            body,
            name: body.map_or("", |id| self.places.name_of(id)),
            place: land.place,
            land: &over.under,
            sea: land.sea,
            up,
            going,
            drive: p.drives(),
            flight: b.flight(),
            nose,
            high,
            warm: p.air().map(|_| land.place.warmth(up, high - sea)),
            path: self.path.as_ref(),
            need: self.need,
            sun,
            gate: stands.map(|g| unit(g).0),
        }
    }
    /// What the mode in hand alone lays.
    fn own(
        &mut self,
        painter: &mut Painter,
        (laid, edged, flight, glass): (&Laid<'_>, &Edged, &Flight, &Glass<'_>),
        (land, forest): (&Land<'_>, &crate::forest::Forest),
        (at, b, high): (&At, &Body, Option<f64>),
        shows: &mut Displays,
    ) {
        match flight.mode {
            Mode::Flight => {
                let (north, east) = compass(land.place.globe.from_map([0.0, 1.0, 0.0]), land.chart.frame(at.up), at.up);
                let seen = Seen { north, east, going: flight.going };
                crate::hud_flight::flight(painter, (laid, glass), edged, &seen);
                // (From outside, how it lies is seen.)
                if !laid.rail.foot {
                    crate::hud_ladder::ladder(painter, glass, flight.going);
                }
            }
            Mode::Hover => {
                let from = painter.marks.len();
                let Some((shown, out)) = self.ground_under((land, forest), (b, high), shows) else { return };
                // (From outside, the ground itself is seen under it: the hologram as its display is called, else whether it may set down, alone.)
                self.holo.bare = laid.rail.foot && out <= 0.01;
                crate::hud_holo::holo(painter, (laid, edged.sign), (&self.relief, &shown), &mut self.holo);
                if let Some(v) = &self.holo.view {
                    shows.under.clear.lay(painter, v, &self.relief, out);
                }
                let shown = shows.under.holo * if laid.rail.foot && !self.holo.bare { out } else { 1.0 };
                if shown < 1.0 {
                    painter.dimmed(from, shown as f32);
                }
            }
            Mode::Space | Mode::Orbit => {}
        }
    }
    /// The ground right under it read, what stands there, where it may set down: what its hologram shows, how far out the display of it is. None high over the ground, where it
    /// is off.
    fn ground_under(&mut self, (land, forest): (&Land<'_>, &crate::forest::Forest), (b, high): (&Body, Option<f64>), shows: &mut Displays) -> Option<(Shown, f64)> {
        let (place, squares) = (land.place, land.squares.filter(|_| shows.under.holo > 0.01)?);
        let reader = self.ground.get_or_insert_with(|| Ground::new(place.mapped.map.size));
        let (chart, radius, sea) = (land.chart, land.radius, land.sea);
        // (Its ground's height there, raised to the sea, and whether it is the sea.)
        let mut read = |c: [f64; 2]| {
            let way = chart.way(c, radius);
            reader.hold(place, way, |key| squares.get(key)).then(|| {
                let bed = reader.bed(place, way);
                sea.map_or((bed, false), |s| (bed.max(s), bed < s))
            })
        };
        let (auto, out) = (Relief::radius_for(high.unwrap_or(0.0), b.craft), shows.called.out[Icon::Under as usize].v);
        // (As wide as its height asks for; its display out, as wide as is chosen there.)
        let wide = if out > 0.01 { clear::reach(auto, shows.under.reach()) } else { auto };
        let k = Relief::grid_for(wide);
        let spot = [b.at[0], b.at[2]];
        self.relief.beat((place.mapped.facts.which, *chart, k), spot, &mut read);
        let nose = ways_in(b.q)[2];
        let level = nose[0].hypot(nose[2]);
        let ahead = if level > 1e-6 { [nose[0] / level, nose[2] / level] } else { [0.0, -1.0] };
        let (gate, gated) = (chart.flat(place.globe.from_map(place.gate.place.up), radius), has_gate(place));
        // (What stands round, a share of it this frame: as far as the block's corners, and a crown's width past them; no farther than the relief
        // keeps it.)
        let room = Room { at: spot, ahead, craft: b.craft };
        self.room = room;
        let near = Near::of(place, chart, spot, ((RADII[k] * core::f64::consts::SQRT_2).min(KEPT) + 8.0, self.relief.share()));
        self.relief.stood(&room, &mut |out| around(forest, ((gate, chart.at_gate && gated), Some(land.moored)), &near, out));
        let shown = Shown { at: spot, ahead, high: high.unwrap_or(0.0), gate: gated.then_some(gate), landing: self.relief.landing(&room), craft: b.craft, ways: ways_in(b.q) };
        let clear = &mut shows.under.clear;
        clear.beat(&self.relief, &room, ((place.mapped.facts.which, *chart), shown.high, shown.landing));
        (clear.prints, clear.against) = clear.on_land(&self.relief, [b.v[0], b.v[2]], out);
        (self.holo.wide, self.holo.word, self.holo.nearest) = (Some(wide), 1.0 - 2.0 * out, clear.nearest());
        (self.holo.view, self.holo.through) = (None, out);
        Some((shown, out))
    }
    /// In space, its path as Kepler has it: from its place and speed as the stars see it, its drive along its nose counted, round a ground as high as
    /// the land was where it last met it, or the sea; round another body that holds it, a moon, its sun, or far out, round that one's ground (`by`).
    fn path_of(&mut self, p: &crate::piloting::Piloting, under: &world::moment::Under, r: f64) -> Option<Path> {
        let f = &p.flying;
        let a = f.aloft.as_ref()?;
        let nose = ways_in(a.q)[2];
        self.by = By::now(p, r, under.sea()).filter(|b| f.far.is_some() || b.key != sim::space::Which::Home);
        if let Some(b) = &self.by {
            (self.need, self.meet) = (0.0, None);
            return crate::hud_orbit::path(b.p, [0, 1, 2].map(|k| b.v[k] + nose[k] * f.drive), b.mu, [0.0; 3], b.near[0]);
        }
        let v = [a.v[0] + nose[0] * f.drive, a.v[1] + nose[1] * f.drive, a.v[2] + nose[2] * f.drive];
        let g = self.meet.map_or(f64::NEG_INFINITY, |w| under.coarse(w)).max(under.sea().unwrap_or(f64::NEG_INFINITY));
        let g = if g.is_finite() { g } else { 0.0 };
        let mu = p.gravity() * r * r;
        let mut path = crate::hud_orbit::path(a.p, v, mu, p.spin(), r + g);
        // (How much faster it must go to stay up: what an orbit from here whose other end is where space begins asks.)
        let top = r + sim::air::space_from(p.air(), sim::air::orbit_of(p.gravity(), r), 0.0);
        let (far, w) = ((a.p[0] * a.p[0] + a.p[1] * a.p[1] + a.p[2] * a.p[2]).sqrt(), p.spin());
        let turning = [w[1] * a.p[2] - w[2] * a.p[1], w[2] * a.p[0] - w[0] * a.p[2], w[0] * a.p[1] - w[1] * a.p[0]];
        let fast = (0..3).map(|k| (v[k] + turning[k]).powi(2)).sum::<f64>().sqrt();
        self.need = (mu * (2.0 / far - 2.0 / (far + far.min(top)))).max(0.0).sqrt() - fast;
        // (Its drive lets go of it as it comes down: as in flight mode after it, or the ground was 9 s off, then 13.)
        if let Some(m) = path.as_mut().and_then(|q| q.meets.as_mut()) {
            let ([drive, from, over], own) = (p.drives(), (a.v[0] * a.v[0] + a.v[1] * a.v[1] + a.v[2] * a.v[2]).sqrt());
            m.after *= sim::drive::longer([far - r, g], [own, drive], [from, over], p.flying.ship.flight());
        }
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
    /// The same to be told the ship on it, and how it is seen.
    pub fn picturing(&mut self) -> Option<(&mut crate::hud_pictured::Pictured, crate::hud_holo::View)> {
        let view = self.holo.view.filter(|_| self.holo.picture.laid)?;
        Some((&mut self.holo.picture, view))
    }
}
