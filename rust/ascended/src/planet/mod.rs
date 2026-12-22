//! The Planet Viewer's planet (docs/ascended-editor-plan/05-the-planet-viewer.md; the owner, 2026-12-22: "a modernized, up to date with Rust version
//! planet viewer (to see the different layers and map generating a planet, all the steps basically)"): a world's map step by step, in the order the
//! Rust map makes it (`world::map::globe_plan`), each step painted from what it left in the map the game made for the world (`Mapped`), over its
//! longitudes and latitudes as `--at` reads them (`other_world::way_on_planet`). Pure: what is drawn of it is `drawn`, its tab `tools::planet`.
use world::map::lattices::Places;
use world::map::plates::{Finer, Meet};
use world::map::ways::{V3, cell_of};
use world::map::{WET, covers::QuickBiome};
use world::worlds::Mapped;

pub mod drawn;
pub mod viewed;

/// A step's picture: so many pixels across its longitudes, from 180° west, and down its latitudes, from its north pole.
pub const WIDE: usize = 1024;
pub const HIGH: usize = 512;

/// The steps, in the order the map is made.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Step {
    Cells,
    Plates,
    Meet,
    Continents,
    Raw,
    Sea,
    Mountains,
    Warmth,
    Rain,
    Water,
    Covers,
}

/// What a step's colours mean: a scale from its lowest to its highest (its stops, its unit), or kinds each its colour.
pub enum Key {
    Scale(&'static [(f64, [u8; 3])], &'static str),
    Kinds(&'static [([u8; 3], &'static str)]),
}

impl Step {
    pub const ALL: [Step; 11] =
        [Step::Cells, Step::Plates, Step::Meet, Step::Continents, Step::Raw, Step::Sea, Step::Mountains, Step::Warmth, Step::Rain, Step::Water, Step::Covers];
    pub fn name(self) -> &'static str {
        match self {
            Step::Cells => "1 · Its cells",
            Step::Plates => "2 · Its plates",
            Step::Meet => "3 · Where they meet",
            Step::Continents => "4 · Its continents",
            Step::Raw => "5 · Its land before its sea",
            Step::Sea => "6 · Its sea",
            Step::Mountains => "7 · Its mountains",
            Step::Warmth => "8 · Its warmth",
            Step::Rain => "9 · Its rain",
            Step::Water => "10 · Its lakes and rivers",
            Step::Covers => "11 · Its covers",
        }
    }
    /// How the map makes it, behind its "?".
    pub fn how(self) -> &'static str {
        match self {
            Step::Cells => {
                "Its sphere cut as a cube's six faces, each 96 by 96 cells, some 120 km each on a world the Earth's size: every list of its map holds four numbers a cell (`Grid`)."
            }
            Step::Plates => {
                "Its crust broken into plates where its water, its core, its mass and its inner heat allow it; else one crust. Each place belongs to its nearest plate, their edges never straight (`Ground::round`)."
            }
            Step::Meet => {
                "Along each edge two plates push together or part: two continents raise ranges, an ocean going under a continent a coast's range, under another ocean an arc of islands and a trench; parting, an ocean's ridge or a rift valley (`Ground::shape`)."
            }
            Step::Continents => {
                "Some plates carry continents, their coasts bays and peninsulas by a noise of their own: under 0.3 an ocean's floor, over 0.7 a continent's (`Ground::crust`)."
            }
            Step::Raw => {
                "Its height before any water wore it, against the level its sea is drawn to: continents up, ocean floors sinking as they cool away from their ridges, ranges where plates push (`Shape::raw`)."
            }
            Step::Sea => {
                "Its sea filled to the share of water its world has; its land worn down towards it, its history and its glaciers' work, its shelves (`Sea`): each cell's height over its sea, m, and its sea's depth."
            }
            Step::Mountains => "How mountainous each cell is, 0 to 1: where plates pushed, and what wearing left of it.",
            Step::Warmth => "Its year's warmth at each cell, °C: by its latitude and its sun, colder as it is higher, its seas' currents and its winds (`Warmths`, its climate).",
            Step::Rain => "Its rain, m a year: its belts by latitude, its winds over its seas and against its mountains, their rain shadows (its climate).",
            Step::Water => "Its water: its rain run off downhill into rivers and lakes, which reach the sea or stand in basins with none, salt where they dry (`Water`).",
            Step::Covers => "What covers each cell, from its warmth, its rain, its height and its water: ice, forest, grass, desert, moor... (`covers_of`), the game's own.",
        }
    }
    pub fn key(self) -> Key {
        match self {
            Step::Cells => Key::Kinds(&FACES_KEY),
            Step::Plates => Key::Kinds(&[([150, 110, 200], "each plate its colour"), ([210, 200, 170], "lighter: its continents")]),
            Step::Meet => Key::Kinds(&MEETS),
            Step::Continents => Key::Scale(&CRUST, "crust"),
            Step::Raw | Step::Sea => Key::Scale(&HEIGHTS, "m"),
            Step::Mountains => Key::Scale(&MOUNTAINS, "mountainous"),
            Step::Warmth => Key::Scale(&WARMTH, "°C"),
            Step::Rain => Key::Scale(&RAIN, "m a year"),
            Step::Water => Key::Kinds(&WATERS),
            Step::Covers => Key::Kinds(&[([60, 120, 50], "a colour a cover: its name under the pointer")]),
        }
    }
}

const FACES: [[u8; 3]; 6] = [[200, 90, 80], [90, 170, 90], [80, 120, 210], [210, 180, 70], [170, 90, 190], [70, 180, 190]];
const FACES_KEY: [([u8; 3], &str); 2] = [([200, 90, 80], "a face a colour"), ([235, 225, 215], "lighter: every other cell")];
const MEETS: [([u8; 3], &str); 7] = [
    ([200, 60, 50], "continents pushed together"),
    ([230, 140, 40], "an ocean under a continent"),
    ([240, 220, 60], "an arc of islands"),
    ([130, 60, 170], "a trench"),
    ([60, 200, 220], "an ocean's ridge"),
    ([80, 190, 90], "a rift"),
    ([120, 125, 135], "no edge near"),
];
const WATERS: [([u8; 3], &str); 5] =
    [([20, 50, 100], "its sea"), ([60, 140, 220], "a lake"), ([70, 190, 180], "a salt lake"), ([30, 90, 200], "rivers, by their flow"), ([200, 190, 170], "dry land")];
const CRUST: [(f64, [u8; 3]); 4] = [(0.0, [30, 60, 120]), (0.3, [60, 100, 150]), (0.7, [170, 150, 110]), (1.0, [195, 175, 125])];
const HEIGHTS: [(f64, [u8; 3]); 9] = [
    (-6000.0, [8, 25, 70]),
    (-2000.0, [25, 70, 140]),
    (-1.0, [80, 150, 205]),
    (0.0, [70, 130, 60]),
    (400.0, [140, 165, 85]),
    (1200.0, [185, 160, 100]),
    (2500.0, [150, 110, 80]),
    (4000.0, [175, 165, 160]),
    (6000.0, [245, 245, 245]),
];
const MOUNTAINS: [(f64, [u8; 3]); 3] = [(0.0, [235, 230, 210]), (0.5, [190, 140, 90]), (1.0, [110, 70, 45])];
const WARMTH: [(f64, [u8; 3]); 6] = [(-40.0, [40, 40, 160]), (-10.0, [90, 160, 230]), (0.0, [230, 240, 250]), (15.0, [240, 200, 90]), (30.0, [210, 60, 40]), (45.0, [120, 10, 30])];
const RAIN: [(f64, [u8; 3]); 5] = [(0.0, [200, 165, 105]), (0.25, [215, 200, 120]), (0.75, [110, 170, 80]), (2.0, [40, 120, 90]), (4.0, [30, 70, 160])];

/// A colour on a scale.
pub fn scaled(stops: &[(f64, [u8; 3])], v: f64) -> [u8; 3] {
    let k = stops.iter().position(|s| v < s.0).unwrap_or(stops.len());
    if k == 0 {
        return stops[0].1;
    }
    let Some(&(b, hi)) = stops.get(k) else { return stops[stops.len() - 1].1 };
    let (a, lo) = stops[k - 1];
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    std::array::from_fn(|n| (f64::from(lo[n]) + (f64::from(hi[n]) - f64::from(lo[n])) * t).round() as u8)
}
fn mix(a: [u8; 3], b: [u8; 3], t: f64) -> [u8; 3] {
    std::array::from_fn(|n| (f64::from(a[n]) + (f64::from(b[n]) - f64::from(a[n])) * t.clamp(0.0, 1.0)).round() as u8)
}
/// A plate's colour: hues a golden angle apart.
fn hue(k: usize, light: f64) -> [u8; 3] {
    let h = (k as f64 * 0.618_034).fract() * 6.0;
    let f = |n: f64| {
        let k = (n + h) % 6.0;
        light - light * 0.55 * (k.min(4.0 - k)).clamp(0.0, 1.0)
    };
    [f(5.0), f(3.0), f(1.0)].map(|v| (v * 255.0).round() as u8)
}

/// The way at a pixel's middle of a step's picture.
pub fn way_at(seed: u32, [x, y]: [usize; 2]) -> V3 {
    let lon = -180.0 + 360.0 * (x as f64 + 0.5) / WIDE as f64;
    let lat = 90.0 - 180.0 * (y as f64 + 0.5) / HIGH as f64;
    world::other_world::way_on_planet(seed, lat, lon)
}

/// A step's picture of a world's map: four bytes a pixel, rows from its north pole.
pub fn painted(step: Step, mapped: &Mapped) -> Vec<u8> {
    let (map, plan) = (&mapped.map, &mapped.plan);
    let seed = mapped.facts.seed;
    let covers = (step == Step::Covers).then(|| world::numbers::covers::covers_of(map));
    let flows = if step == Step::Water { map.water.chunks_exact(4).map(|w| w[2]).fold(0.0_f32, f32::max) } else { 1.0 };
    let mut out = vec![255u8; WIDE * HIGH * 4];
    for (p, px) in out.chunks_exact_mut(4).enumerate() {
        let d = way_at(seed, [p % WIDE, p / WIDE]);
        let c = cell_of(d, map.size);
        let cell = |k: usize| f64::from(map.cells[c * 4 + k]);
        let sea = cell(0) <= 0.0 && map.wet[c * WET] >= -0.5;
        let dim = |v: [u8; 3]| if sea { mix(v, [10, 20, 40], 0.65) } else { v };
        let rgb = match step {
            Step::Cells => {
                let (face, j, i) = (c / (map.size * map.size), (c / map.size) % map.size, c % map.size);
                mix(FACES[face], [255, 255, 255], if (i + j) % 2 == 0 { 0.0 } else { 0.35 })
            }
            Step::Plates | Step::Meet | Step::Continents | Step::Raw => plated(step, plan, d),
            Step::Sea => scaled(&HEIGHTS, if sea { cell(0).min(-1.0) } else { cell(0).max(0.0) }),
            Step::Mountains => dim(scaled(&MOUNTAINS, cell(3))),
            Step::Warmth => dim(scaled(&WARMTH, cell(1))),
            Step::Rain => dim(scaled(&RAIN, cell(2))),
            Step::Water => watered(map, c, sea, flows),
            Step::Covers => covers.as_ref().and_then(|v| v.get(c).copied().flatten()).map_or([20, 50, 100], covered),
        };
        px[..3].copy_from_slice(&rgb);
    }
    out
}

/// What its plates make at a place: whose plate, where they meet, its crust, its land before its sea.
fn plated(step: Step, plan: &world::map::MapPlan, d: V3) -> [u8; 3] {
    let g = &plan.ground;
    let round = (!g.plates.is_empty()).then(|| g.round(g.swerved(d, 0)));
    let facts = plan.place_at(d);
    match step {
        Step::Plates => round.map_or([150, 150, 150], |r| hue(r.first, if facts.crust > 0.5 { 0.9 } else { 0.65 })),
        Step::Meet => {
            let ground = scaled(&CRUST, facts.crust);
            let near = (1.0 - facts.edge / 300.0).clamp(0.0, 1.0);
            let colour = match facts.meet {
                m if m == Meet::Range as u8 => MEETS[0].0,
                m if m == Meet::Coast as u8 => MEETS[1].0,
                m if m == Meet::Arc as u8 => MEETS[2].0,
                m if m == Meet::Trench as u8 => MEETS[3].0,
                m if m == Meet::Ridge as u8 => MEETS[4].0,
                m if m == Meet::Rift as u8 => MEETS[5].0,
                _ => return mix(ground, MEETS[6].0, 0.5),
            };
            mix(mix(ground, MEETS[6].0, 0.5), colour, near)
        }
        Step::Continents => scaled(&CRUST, facts.crust),
        _ => {
            let deep = f64::from(world::map::ways::map_at(&plan.shelves, world::map::side_of(plan.shelves.len() / 4), d)[3]);
            let shape = g.shape(d, round.as_ref(), deep, &Finer::default());
            scaled(&HEIGHTS, shape.raw - plan.level)
        }
    }
}

/// Its water at a cell: its sea, its lakes, fresh or salt, its rivers by their flow, against its greatest.
fn watered(map: &world::map::GlobeMap, c: usize, sea: bool, most: f32) -> [u8; 3] {
    let w = &map.water[c * 4..c * 4 + 4];
    if sea {
        return WATERS[0].0;
    }
    if w[0] > 0.0 {
        return if w[1] > 0.5 { WATERS[2].0 } else { WATERS[1].0 };
    }
    let flow = (f64::from(w[2]).max(0.0).ln_1p() / f64::from(most.max(1.0)).ln_1p()).sqrt();
    mix(WATERS[4].0, WATERS[3].0, flow)
}

/// A cover's colour.
pub fn covered(q: QuickBiome) -> [u8; 3] {
    use QuickBiome as Q;
    match q {
        Q::Sea => [20, 50, 100],
        Q::SeaIce => [200, 215, 230],
        Q::Ice => [240, 245, 250],
        Q::BareRock => [130, 125, 120],
        Q::Tundra => [150, 160, 130],
        Q::Taiga => [50, 95, 70],
        Q::Woods => [60, 120, 50],
        Q::Meadows => [130, 175, 80],
        Q::Steppe => [185, 180, 110],
        Q::Savanna => [195, 170, 90],
        Q::Jungle => [25, 100, 40],
        Q::Desert => [225, 195, 135],
        Q::Badlands => [180, 110, 80],
        Q::HighGround => [160, 145, 120],
        Q::LavaPlain => [60, 50, 50],
        Q::FrostBrokenStone => [175, 175, 180],
        Q::DriedSeaBed => [215, 210, 190],
        Q::SandSea => [235, 205, 140],
        Q::Beach => [240, 225, 170],
        Q::PolarDesert => [215, 215, 220],
        Q::ColdDesert => [190, 180, 160],
        Q::TussockMoor => [150, 140, 90],
        Q::EvergreenForest => [40, 110, 60],
        Q::Mediterranean => [150, 150, 80],
        Q::HeathAndMoor => [140, 110, 110],
        Q::TemperateRainforest => [30, 110, 75],
    }
}

/// What is told of a place: its latitude and longitude, its cell, and what each step left there; the step's own first (`covers`: its map's,
/// `covers_of`, made once).
pub fn told(step: Step, mapped: &Mapped, covers: &[Option<QuickBiome>], d: V3) -> Vec<(String, String)> {
    let (map, plan) = (&mapped.map, &mapped.plan);
    let [lat, lon] = world::other_world::lat_lon_on_planet(mapped.facts.seed, d).map(f64::to_degrees);
    let c = cell_of(d, map.size);
    let cell = |k: usize| f64::from(map.cells[c * 4 + k]);
    let facts = plan.place_at(d);
    let g = &plan.ground;
    let plate = (!g.plates.is_empty()).then(|| g.round(g.swerved(d, 0)).first);
    let mut lines =
        vec![("Place".to_string(), format!("{lat:.2}, {lon:.2}")), ("Cell".to_string(), format!("{} of face {}", c % (map.size * map.size), c / (map.size * map.size) + 1))];
    let mut own: Vec<(Step, String, String)> = vec![
        (Step::Plates, "Plate".into(), plate.map_or_else(|| "one crust".to_string(), |p| format!("{}", p + 1))),
        (Step::Meet, "Its plates there".into(), format!("{} · {:.0} km from their edge", meeting(facts.meet), facts.edge)),
        (Step::Continents, "Crust".into(), format!("{:.2}", facts.crust)),
        (Step::Sea, "Height".into(), format!("{:.0} m over its sea", cell(0))),
        (Step::Mountains, "Mountainous".into(), format!("{:.2}", cell(3))),
        (Step::Warmth, "Warmth".into(), format!("{:.1} °C", cell(1))),
        (Step::Rain, "Rain".into(), format!("{:.2} m a year", cell(2))),
        (Step::Water, "Water".into(), format!("{:.1} m deep · flow {:.1}", map.water[c * 4], map.water[c * 4 + 2])),
    ];
    if let Some(q) = covers.get(c).copied().flatten() {
        own.push((Step::Covers, "Cover".into(), crate::families::rows::words(&format!("{q:?}"))));
    }
    own.sort_by_key(|(s, ..)| *s != step);
    lines.extend(own.into_iter().map(|(_, a, b)| (a, b)));
    lines
}
fn meeting(meet: u8) -> &'static str {
    match meet {
        m if m == Meet::Range as u8 => "continents pushed together",
        m if m == Meet::Coast as u8 => "an ocean under a continent",
        m if m == Meet::Arc as u8 => "an arc of islands",
        m if m == Meet::Trench as u8 => "a trench",
        m if m == Meet::Ridge as u8 => "an ocean's ridge",
        m if m == Meet::Rift as u8 => "a rift",
        _ => "no edge",
    }
}
