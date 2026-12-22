//! The land's own rows on THE LAND display (rust/docs/systems/the-jumpers-hud-displays.md, phase 7; the second round's `landDisplay`), from the
//! planet's making alone: what covers the ground under it, its air there (pressure, pull, haze), its rock and its climate, the ground ahead over 20 km
//! against its height, and the river nearest under it, which way it flows.
use core::fmt::Write;

use world::map::covers::QuickBiome as Q;
use world::map::ways::{cell_around, cell_of, face_way, way_face};
use world::moment::Under;
use world::numbers::covers::Cover;
use world::worlds::{Placed, Which};

use crate::hud_display::{BARS, Kind, Row, To};
use crate::hud_painter::{CYAN, PALE, WHITE};

/// The ground ahead read every so far (m), `BARS` times.
const EVERY: f64 = 1_000.0;
/// A river is said from so much flow (m³/s), looked for so many map cells round the one under it.
const RIVER: f32 = 50.0;
const ROUND: i32 = 2;
/// The earth's pull, m/s².
const G: f64 = 9.806_65;

/// What it keeps of a world: which, its rock's name.
#[derive(Default)]
pub struct Facts {
    of: Option<Which>,
    rock: &'static str,
}
impl Facts {
    /// Its world's, found anew where it has changed.
    pub fn of(&mut self, place: &Placed) {
        let which = place.mapped.facts.which;
        if self.of != Some(which) {
            self.of = Some(which);
            self.rock = rock_name(rules::environment::rock_of(&place.gate.env, place.mapped.facts.seed));
        }
    }
}

/// Where it is this frame: its world, the land under the eye; the way from the planet's middle to it (a unit), the way it goes along the ground (a
/// unit, square to the first; none: still), how high it is (m over the gate's ground); its air and its pull (m/s²).
pub struct Now<'a> {
    pub place: &'a Placed,
    pub under: &'a Under,
    pub up: [f64; 3],
    pub going: Option<[f64; 3]>,
    pub high: f64,
    pub air: Option<&'a sim::air::Air>,
    pub gravity: f64,
}

/// The land's rows, in `rows`: what covers it, its air, its rock and climate, the ground ahead, the river nearest.
pub fn rows(rows: &mut Vec<Row>, facts: &Facts, n: &Now<'_>) {
    let here = n.under.here(n.up);
    let mut head = Row::of(Kind::Head, WHITE);
    let _ = head.name.write_str(if here.sea { "Sea" } else { cover_name(here.cover) });
    rows.push(head);
    // (Its air at the ground under it: its pressure, the pull, its haze.)
    let mut air = Row::of(Kind::Said, CYAN);
    let over_sea = here.bed - n.under.sea().unwrap_or(0.0);
    let g = n.gravity / G;
    let _ = match n.air {
        Some(a) => write!(air.name, "{:.0} hPa · {g:.2} g · {}", sim::air::pressure_at(Some(a), over_sea), haze(n.place.gate.env.atmosphere.haze)),
        None => write!(air.name, "no air · {g:.2} g"),
    };
    rows.push(air);
    let mut rock = Row::of(Kind::Said, PALE);
    let _ = write!(rock.name, "{} · {:.1} m rain a year · {:.0} °C summers", facts.rock, here.rain, here.summer);
    rows.push(rock);
    if let Some(going) = n.going {
        rows.push(ahead(n, going));
    }
    if let Some(river) = river(n) {
        rows.push(river);
    }
}

/// The ground ahead over 20 km against its height: each bar its ground's share of the way from the lowest (or the sea) up to it.
fn ahead(n: &Now<'_>, going: [f64; 3]) -> Row {
    let r = n.place.globe.radius;
    let mut heights = [0.0; BARS];
    for (k, h) in heights.iter_mut().enumerate() {
        let a = (k + 1) as f64 * EVERY / r;
        let way = unit(add(scale(n.up, a.cos()), scale(going, a.sin())));
        *h = n.under.coarse(way).max(n.under.sea().unwrap_or(f64::NEG_INFINITY));
    }
    let low = heights.iter().copied().fold(f64::INFINITY, f64::min).min(n.high - 1.0);
    let mut row = Row::of(Kind::Bars, CYAN);
    for (b, h) in row.bars.iter_mut().zip(heights) {
        *b = ((h - low) / (n.high - low).max(1.0)).clamp(0.0, 1.25) as f32;
    }
    let _ = write!(row.far, "ahead · {:.0} km", BARS as f64 * EVERY / 1000.0);
    row
}

/// The river nearest under it on the map (the most flow within two cells, where it flows on), which way it flows, how much: to pick.
fn river(n: &Now<'_>) -> Option<Row> {
    let (map, water) = (&n.place.mapped.map, &n.place.mapped.plan.water);
    let size = map.size;
    let on_map = n.place.globe.to_map(n.up);
    let (face, s, t) = way_face(on_map);
    let (i, j) = ((s * size as f64) as i32, (t * size as f64) as i32);
    let mut best: Option<(f32, usize)> = None;
    for dj in -ROUND..=ROUND {
        for di in -ROUND..=ROUND {
            let c = cell_around(face, i + di, j + dj, size);
            let flow = water.flow.get(c).copied().unwrap_or(0.0);
            if flow >= RIVER && !water.is_ocean(c) && water.next(c).is_some() && best.is_none_or(|b| flow > b.0) {
                best = Some((flow, c));
            }
        }
    }
    let (flow, c) = best?;
    let way_of = |c: usize| {
        let (f, j, i) = (c / (size * size), (c / size) % size, c % size);
        n.place.globe.from_map(face_way(f, (i as f64 + 0.5) / size as f64, (j as f64 + 0.5) / size as f64))
    };
    let at = way_of(c);
    let mut row = Row::of(Kind::Pick, CYAN);
    let _ = write!(row.name, "River");
    if let Some(next) = water.next(c) {
        let _ = write!(row.name, " · flows {}", bearing(at, sub(way_of(next), at), n.place.globe.from_map([0.0, 1.0, 0.0])));
    }
    let mut fact = crate::hud_painter::Words::default();
    fact.grouped(f64::from(flow));
    let _ = write!(fact, " m³/s");
    row.fact = fact;
    // (How far: said by the rows, `hud_rows::land`.)
    row.to = Some(To::At(scale(at, n.place.globe.radius + n.under.coarse(at))));
    debug_assert_eq!(cell_of(n.place.globe.to_map(at), size), c);
    Some(row)
}

/// Which way, of eight, a way along the ground at a place goes, the pole north.
fn bearing(at: [f64; 3], way: [f64; 3], pole: [f64; 3]) -> &'static str {
    let k = dot(pole, at);
    let north = unit(sub(pole, scale(at, k)));
    let east = cross(north, at);
    let deg = dot(way, east).atan2(dot(way, north)).to_degrees().rem_euclid(360.0);
    ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][((deg + 22.5) / 45.0) as usize % 8]
}
/// Its haze, said.
fn haze(h: f64) -> &'static str {
    if h < 0.05 {
        "clear"
    } else if h < 0.15 {
        "light haze"
    } else {
        "thick haze"
    }
}
fn rock_name(r: rules::environment::Rock) -> &'static str {
    use rules::environment::Rock as R;
    match r {
        R::Granite => "granite",
        R::Basalt => "basalt",
        R::Sandstone => "sandstone",
        R::Limestone => "limestone",
        R::Slate => "slate",
        R::Quartz => "quartz",
    }
}
/// What covers the ground, said as a name.
pub fn cover_name(c: Cover) -> &'static str {
    match c {
        Cover::Map(q) => match q {
            Q::Sea => "Sea",
            Q::SeaIce => "Sea ice",
            Q::Ice => "Ice",
            Q::BareRock => "Bare rock",
            Q::Tundra => "Tundra",
            Q::Taiga => "Taiga",
            Q::Woods => "Woods",
            Q::Meadows => "Meadows",
            Q::Steppe => "Steppe",
            Q::Savanna => "Savanna",
            Q::Jungle => "Jungle",
            Q::Desert => "Desert",
            Q::Badlands => "Badlands",
            Q::HighGround => "High ground",
            Q::LavaPlain => "Lava plain",
            Q::FrostBrokenStone => "Frost-broken stone",
            Q::DriedSeaBed => "Dried sea bed",
            Q::SandSea => "Sand sea",
            Q::Beach => "Beach",
            Q::PolarDesert => "Polar desert",
            Q::ColdDesert => "Cold desert",
            Q::TussockMoor => "Tussock moor",
            Q::EvergreenForest => "Evergreen forest",
            Q::Mediterranean => "Mediterranean scrub",
            Q::HeathAndMoor => "Heath and moor",
            Q::TemperateRainforest => "Temperate rainforest",
        },
        Cover::Marsh => "Marsh",
        Cover::SwampForest => "Swamp forest",
        Cover::Bog => "Bog",
        Cover::Mangrove => "Mangrove",
        Cover::SaltMarsh => "Salt marsh",
        Cover::GreenRibbon => "Green ribbon",
        Cover::FreshLava => "Fresh lava",
        Cover::OldLava => "Old lava",
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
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
fn unit(a: [f64; 3]) -> [f64; 3] {
    scale(a, 1.0 / length(a).max(1e-12))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Which way a river flows, of eight: on a ball whose pole is up the y axis, at a place on its equator; east as the chart's compass has it, to
    /// the right of one facing north (north × up, `hud_flight::compass`).
    #[test]
    fn a_river_s_way_is_said_by_the_compass() {
        let (at, pole) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let east = cross(pole, at);
        assert_eq!(bearing(at, pole, pole), "N");
        assert_eq!(bearing(at, east, pole), "E");
        assert_eq!(bearing(at, add(pole, east), pole), "NE");
        assert_eq!(bearing(at, scale(pole, -1.0), pole), "S");
    }
}
