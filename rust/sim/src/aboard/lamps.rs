//! The jumper's lamps (today's `jumperHere.ts`: `LAMPS_*`, `lampsAsked`, `lampsKept`, `cabinFor`, `lampsOn`, `lampsSoon`, `lampsLook`, `lampsDim`,
//! `flownOn`, `dimFlown`, `panelsDim`, `lampsShown`, `CABIN`, `DIMMED`, its dimmers, `HEADLAMP`): lit stage by stage as one comes in, kept a few
//! seconds once one has left, coming up and dying down, dimmed by the light outside; how much of what the eye sees is its cabin.
use super::in_view::{Gaze, NO_WAY, Shell, Way, dark_of, in_view};
use super::{V3, into};
use crate::craft::Craft;
use base::sums::{power, round, smooth};
use forms::jumper::bulkhead::PASSAGE;
use forms::jumper::cabin::{bulkhead_at, floor};
use forms::jumper::hull::on_glass;
use forms::jumper::ramp::{FOOT, LONG, REAR_SUNK, hinge, rear_surface};
use forms::jumper::shape::SHAPE;
use forms::jumper::told::{Parked, into_ship};

/// Where they are asked for, m: the aft cabin's once one's feet are within `on` of its way in (along it from the ramp's hinge), out once `off`
/// further back; within `half` of its middle, no more than `over` over its floor nor `under` under it (one on the ground outside is), no further than
/// `ahead` forward of the wall between its rooms (it lit up for who walked before its nose; the owner, 2026-12-25: "it shouldn't"); its side lamps
/// from `sides` forward of that wall.
pub struct LampsAt {
    pub on: f64,
    pub off: f64,
    pub half: f64,
    pub over: f64,
    pub under: f64,
    pub ahead: f64,
    pub sides: f64,
}
pub const LAMPS_AT: LampsAt = LampsAt { on: 0.5, off: 1.0, half: 1.2, over: 1.0, under: 0.35, ahead: 3.6, sides: 0.8 };
/// Its lamps, stage by stage: its aft cabin's overhead, its cockpit's overhead, its side lamps (both rooms'), its dashboard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lamps {
    pub aft: bool,
    pub cockpit: bool,
    pub sides: bool,
    pub dash: bool,
}
pub const LAMPS_OUT: Lamps = Lamps { aft: false, cockpit: false, sides: false, dash: false };
pub const LAMPS_ALL: Lamps = Lamps { aft: true, cockpit: true, sides: true, dash: true };
/// Those asked for, from those lit (`was`), one's feet on the chart, whether one sits in a pilot's seat: each only with those before it.
pub fn lamps_asked(was: Lamps, p: &Parked, feet: V3, seated: bool) -> Lamps {
    let [x, y, z] = into(p, feet);
    let within = x.abs() < LAMPS_AT.half && y < floor() + LAMPS_AT.over && y > floor() - LAMPS_AT.under && z < bulkhead_at() + LAMPS_AT.ahead;
    let aft = within && z > hinge()[1] - if was.aft { LAMPS_AT.off } else { LAMPS_AT.on };
    let cockpit = aft && (was.cockpit || z > bulkhead_at() - LAMPS_AT.on);
    let sides = cockpit && (was.sides || z > bulkhead_at() + LAMPS_AT.sides);
    Lamps { aft, cockpit, sides, dash: sides && seated }
}
/// They stay lit so long after one has left, s.
pub const LAMPS_AFTER: f64 = 3.0;
/// Those kept lit, and how long since one left, s.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LampsKept {
    pub lamps: Lamps,
    pub away: f64,
}
/// Kept, `dt` seconds on: while one is in, those asked for; once out, those that were, till `LAMPS_AFTER` has gone by.
pub fn lamps_kept(was: LampsKept, asked: Lamps, dt: f64) -> LampsKept {
    if asked.aft {
        return LampsKept { lamps: asked, away: 0.0 };
    }
    let away = was.away + dt;
    LampsKept { lamps: if away < LAMPS_AFTER { was.lamps } else { LAMPS_OUT }, away }
}

/// Its lamps' light in it at full, lux; its lit panels' glow at full; the share of the day its openings let in, aft and in the cockpit; the
/// cockpit's share of what the eye takes, flown, and always for how far it opens.
pub struct Cabin {
    pub lux: f64,
    pub glow: f64,
    pub day: [f64; 2],
    pub flown: f64,
}
pub const CABIN: Cabin = Cabin { lux: 300.0, glow: 5000.0, day: [0.05, 0.15], flown: 0.2 };
/// Its dimmers' least: its cockpit's lamps, its panels and side lamps.
pub const DIMMED: [f64; 2] = [0.0, 0.05];
/// How much of its holographic panels shows, their dimmer set so (none: all).
pub fn hud_seen(set: Option<f64>) -> f64 {
    set.unwrap_or(1.0).max(0.0).min(1.0)
}
/// Their names, as the mouse over them says.
pub const DIMMER_NAMES: [&str; 3] = ["Cockpit lamps", "Desk lights", "Holo displays"];
/// How much of their light a dimmer set so lets (none: all): its square, never under `least`.
pub fn dimmer_share(set: Option<f64>, least: f64) -> f64 {
    least + (1.0 - least) * power(set.unwrap_or(1.0).max(0.0).min(1.0), 2.0)
}
/// A dimmer turned by so many notches of the wheel (up, less than none, brighter): a tenth each, to the hundredth.
pub fn dimmer_turned(set: f64, notches: f64) -> f64 {
    round((set - notches * 0.1).max(0.0).min(1.0) * 100.0) / 100.0
}
/// What the eye takes in it: how much of what it sees is its cabin, where that is brighter than outside (it closes for its lamps) and where it is darker
/// (`opens`: with the outside on screen it is used to that, little opened by the dark round it: `in_view`); the light of the lamps on what it sees of the rooms (lux), the share of the day let in
/// there; how much of its view the outside is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InCabin {
    pub share: f64,
    pub opens: f64,
    pub lux: f64,
    pub day: f64,
    pub out: f64,
}
/// None of it.
pub const OUT_OF_IT: InCabin = InCabin { share: 0.0, opens: 0.0, lux: 0.0, day: 0.0, out: 1.0 };
impl InCabin {
    /// An eye so much in its rooms (`share`), so much of its view the outside, the rest of it lit so; how much less it closes for them with that on screen.
    pub fn seen(share: f64, (out, [lux, day]): (f64, [f64; 2]), dark: f64) -> InCabin {
        let opens = dark_of(out, day).max(CABIN.flown);
        InCabin { share: share * (1.0 + dark * (opens - 1.0)), opens: share * opens, lux, day, out }
    }
}
/// Its windshield's outline, about, of one pane; its ramp's in its rear; its doorway's between its rooms (`craft::Spec::openings`).
pub fn openings() -> [[V3; 6]; 4] {
    let (rear, at, fl) = (rear_surface(&SHAPE), bulkhead_at(), floor());
    let door = |x: f64, y: f64| [x * PASSAGE.half, fl + y, at];
    let ramp = |x: f64, v: f64| rear.at(x, v, -REAR_SUNK);
    [
        [[-1.1, 1.9], [1.1, 1.9], [1.1, 2.6], [0.6, 3.55], [-0.6, 3.55], [-1.1, 2.6]].map(|[x, v]| on_glass(x, v)),
        NO_WAY.ring,
        [ramp(-0.86, FOOT), ramp(0.86, FOOT), ramp(0.86, FOOT + LONG), ramp(-0.86, FOOT + LONG), ramp(-0.86, FOOT + LONG), ramp(-0.86, FOOT + LONG)],
        [door(-1.0, 0.0), door(1.0, 0.0), door(1.0, PASSAGE.high), door(-1.0, PASSAGE.high), door(-1.0, PASSAGE.high), door(-1.0, PASSAGE.high)],
    ]
}
/// For an eye on the chart, its lamps' `power` ([cockpit, aft]), its panels lit so (none: as the cockpit's lamps), so far flown; its ramp and its door so far open.
pub fn cabin_for(p: &Parked, power: [f64; 2], eye: &Gaze, panels: Option<f64>, flown: f64, [ramp, door]: [f64; 2]) -> InCabin {
    let g = eye.told(|at| into(p, at), |way| into_ship(p, way, true));
    let [x, y, z] = g.at;
    let s = |a: f64, b: f64, v: f64| ((v - a) / (b - a)).max(0.0).min(1.0);
    let (fl, h) = (floor(), hinge()[1]);
    let share = s(1.15, 0.95, x.abs()) * s(fl + 2.3, fl + 2.0, y) * s(fl - 0.3, fl + 0.2, y) * s(h - 0.5, h + 0.1, z) * s(4.2, 3.8, z);
    if share <= 0.0 {
        return OUT_OF_IT;
    }
    let (wall, [glass, _, rear, between]) = (bulkhead_at(), *Craft::Jumper.spec().openings);
    let shell = Shell {
        holds: [[-1.05, fl, h], [1.05, fl + 2.1, 4.0]],
        wall,
        door: Way { ring: between, open: door },
        outs: [[Way { ring: glass, open: 1.0 }, NO_WAY, NO_WAY], [Way { ring: rear, open: ramp }, NO_WAY, NO_WAY]],
    };
    let glow = (panels.unwrap_or(power[0]) - power[0]).max(0.0);
    // (The day falls on what is by its windshield; the wall behind its seats is as its aft cabin.)
    let day = |z: f64| CABIN.day[0] + (CABIN.day[1] - CABIN.day[0]) * s(wall + 0.3, wall + 1.5, z);
    let lit = |room: usize, [_, _, z]: V3| if room == 0 { [CABIN.lux * power[0] + CABIN.glow * glow, day(z)] } else { [CABIN.lux * power[1], CABIN.day[0]] };
    // (With the outside on screen the same whatever its engine, its mode and its HUD do: parked or hovering by day, the land outside went white, and came back as it flew; the
    // owner, 2026-12-28.)
    InCabin::seen(share, in_view(&g, &shell, lit), flown)
}

/// How far each of its lamps is on its way, 0 out, 1 lit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LampsWay {
    pub aft: f64,
    pub cockpit: f64,
    pub sides: f64,
    pub dash: f64,
}
pub const LAMPS_DARK: LampsWay = LampsWay { aft: 0.0, cockpit: 0.0, sides: 0.0, dash: 0.0 };
/// How long each group takes to come up (as its sound swells), and all to die down, s.
pub const LAMPS_UP: LampsWay = LampsWay { aft: 0.6, cockpit: 0.6, sides: 0.65, dash: 0.6 };
pub const LAMPS_DOWN: f64 = 0.1;
/// How far its lamps are on their way to what is asked, `dt` seconds on.
pub fn lamps_on(way: LampsWay, asked: Lamps, dt: f64) -> LampsWay {
    let go = |at: f64, on: bool, up: f64| if on { (at + dt / up).min(1.0) } else { (at - dt / LAMPS_DOWN).max(0.0) };
    LampsWay {
        aft: go(way.aft, asked.aft, LAMPS_UP.aft),
        cockpit: go(way.cockpit, asked.cockpit, LAMPS_UP.cockpit),
        sides: go(way.sides, asked.sides, LAMPS_UP.sides),
        dash: go(way.dash, asked.dash, LAMPS_UP.dash),
    }
}
/// Its lamps as they are asked to be, at the end of their way.
pub fn lamps_soon(asked: Lamps) -> LampsWay {
    let k = |on: bool| if on { 1.0 } else { 0.0 };
    LampsWay { aft: k(asked.aft), cockpit: k(asked.cockpit), sides: k(asked.sides), dash: k(asked.dash) }
}
/// Its look's lamps (`told::Look`): those overhead as its power ([cockpit, aft]), the side lamps and dashboard as its panels ([sides, dash]).
pub fn lamps_look(way: LampsWay) -> ([f64; 2], [f64; 2]) {
    ([way.cockpit, way.aft], [way.sides, way.dash])
}
/// How they are dimmed by the light outside: full from `full` lux on level ground outside, down as its `power`, at night no less than `least`;
/// flown, the cockpit's lamps as the light outside, no less than `flying`; its panels flown no less than `panels`.
pub struct LampsDim {
    pub full: f64,
    pub power: f64,
    pub least: f64,
    pub flying: f64,
    pub panels: f64,
}
pub const LAMPS_DIM: LampsDim = LampsDim { full: 1000.0, power: 0.65, least: 0.03, flying: 0.0, panels: 0.001 };
pub fn lamps_dim(outside: f64, flying: bool) -> f64 {
    let o = outside.max(0.0) / LAMPS_DIM.full;
    if flying { LAMPS_DIM.flying.max(o).min(1.0) } else { LAMPS_DIM.least.max(power(o, LAMPS_DIM.power)).min(1.0) }
}
/// How long its cockpit takes to become flown, and back, s; how far it is on its way, `dt` seconds on.
pub const FLOWN_TIME: f64 = 1.5;
pub fn flown_on(way: f64, asked: bool, dt: f64) -> f64 {
    if asked { (way + dt / FLOWN_TIME).min(1.0) } else { (way - dt / FLOWN_TIME).max(0.0) }
}
/// What its light goes from, parked, to, flown, so far on its way.
pub fn dim_flown(parked: f64, flown: f64, way: f64) -> f64 {
    flown + (parked - flown) * power(1.0 - way, 2.0)
}
/// Flown, its cockpit's lit panels and strips: by that power of the light outside, at night as low as `LAMPS_DIM.panels`.
pub fn panels_dim(outside: f64) -> f64 {
    LAMPS_DIM.panels.max(power(outside.max(0.0) / LAMPS_DIM.full, LAMPS_DIM.power)).min(1.0)
}
/// The light outside, lux on level ground, from the land's light as told for an eye open so that one cd/m² is `cd` of it: the star's on a face
/// turned to it, `up` its height's sine, and the sky's (today's glTrial.ts `outside`, from `starLit(view, 1)`). An eye not open yet: none known,
/// the lamps left full.
pub fn outside_lux(direct: V3, ambient: V3, up: f64, cd: f64) -> f64 {
    let lux = |c: V3| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    if cd > 0.0 { core::f64::consts::PI * (lux(direct) * up.max(0.0) + lux(ambient)) / cd } else { f64::INFINITY }
}
/// How lit its panels are for an eye open as by day.
const SEEN_BY_DAY: f64 = 0.3;
/// The light outside its lamps go by, lux, for an eye open so far (1: as by day): no less than would have its panels seen by it, wherever it is closed
/// by what is in view up there, not by the light on the jumper. (In its planet's shadow a sunlit moon in view closed the eye two hundred times further
/// than night does, while the panels were dimmed for the night: black, ticket 97.) `high`: how high it is, m, from where the eye is metered by that.
pub fn outside_seen(outside: f64, open: f64, high: f64) -> f64 {
    let by_eye = LAMPS_DIM.full * power((SEEN_BY_DAY / open.max(1e-9)).min(1.0), 1.0 / LAMPS_DIM.power);
    outside.max(by_eye * smooth(500.0, 30_000.0, high))
}
/// The light on it out of its world's air (today's glTrial.ts `spaceLit`): the sun's own from wherever it is, whatever hour the land under it
/// has, none of a sky's; from below, what the land under it sends up, as much as the planet fills its view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceLit {
    pub direct: V3,
    pub ground: V3,
}
/// `star`: its light's colour; `sun`: how strong it is there, beside its light at the planet, and how much of it comes there, by colour (`Sky::sun_out_there`); `open`: how
/// open the eye is; `ground`: what the land sends up; `radius`, `high`: the planet's, and how high over it, m.
pub fn space_lit(star: V3, sun: (f64, V3), open: f64, ground: V3, [radius, high]: [f64; 2]) -> SpaceLit {
    let (k, fill) = ((open / core::f64::consts::PI) * sun.0, power(radius / (radius + high.max(0.0)), 2.0));
    SpaceLit { direct: core::array::from_fn(|c| star[c] * k * sun.1[c]), ground: ground.map(|c| c * fill) }
}
/// Its look's lamps as they are drawn: dimmed by the light outside (lux), by its dimmers (none: full) and as far as it is flown (today's
/// glTrial.ts `dimmed`): those overhead ([cockpit, aft]) and its panels ([sides, dash]; none: as its cockpit's lamps).
pub fn lamps_dimmed(power: [f64; 2], panels: Option<[f64; 2]>, dials: Option<[f64; 3]>, outside: f64, flown: f64) -> ([f64; 2], [f64; 2]) {
    let dim = lamps_dim(outside, false);
    let cockpit = dim_flown(dim, lamps_dim(outside, true), flown);
    let desk = dim_flown(dim, panels_dim(outside), flown) * dimmer_share(dials.map(|d| d[1]), DIMMED[1]);
    let [sides, dash] = panels.unwrap_or([power[0]; 2]);
    ([power[0] * cockpit * dimmer_share(dials.map(|d| d[0]), DIMMED[0]), power[1] * dim], [sides * desk, dash * desk])
}
/// How lit they are, so far on their way: eased in and out.
pub fn lamps_shown(way: LampsWay) -> LampsWay {
    let ease = |t: f64| t * t * (3.0 - 2.0 * t);
    LampsWay { aft: ease(way.aft), cockpit: ease(way.cockpit), sides: ease(way.sides), dash: ease(way.dash) }
}
/// A lamp's beam (today's `torch.ts` `Lamp`): candela in its middle, its colour, its hot middle's and its spill's widths (degrees), the spill's
/// share, how far it reaches (m), how soft.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beam {
    pub candela: f64,
    pub color: V3,
    pub hot: [f64; 2],
    pub spill: [f64; 2],
    pub spill_share: f64,
    pub reach: f64,
    pub soft: f64,
}
/// Its headlight's.
pub const HEADLAMP: Beam = Beam { candela: 150_000.0, color: [1.0, 0.95, 0.86], hot: [8.0, 3.0], spill: [30.0, 12.0], spill_share: 0.25, reach: 600.0, soft: 2.0 };
