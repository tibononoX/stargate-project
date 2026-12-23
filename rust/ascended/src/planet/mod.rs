//! The Planet Viewer's planet (docs/ascended-editor-plan/05-the-planet-viewer.md; the owner, 2026-12-22: "a modernized, up to date with Rust version
//! planet viewer (to see the different layers and map generating a planet, all the steps basically)"): a world's map step by step, in the order the
//! Rust map makes it (`world::map::globe_plan`), each step painted from what it left in the map the game made for the world (`Mapped`), over its
//! longitudes and latitudes as `--at` reads them (`other_world::way_on_planet`); nearer, from the map's own finer tiles (`near`). Pure: what is drawn
//! of it is `drawn`, kept as it is viewed `viewed`, its tab `tools::planet`.
use world::map::covers::QuickBiome;
use world::map::ways::V3;

pub mod drawn;
pub mod fiery;
pub mod levels;
pub mod lit;
pub mod near;
pub mod pages;
pub mod painted;
pub mod tried;
pub mod underfoot;
pub mod viewed;

pub use painted::{When, painted, told};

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
    Volcanoes,
    Zonal,
    Sea,
    Worn,
    Shelves,
    Mountains,
    Warmth,
    Rain,
    Water,
    Valleys,
    Shapes,
    Marks,
    Ice,
    Covers,
    Added,
    Coast,
    Lit,
    Fine,
    Lies,
    Stands,
    Hidden,
}

/// What a step's colours mean: a scale from its lowest to its highest (its stops, its unit), or kinds each its colour.
pub enum Key {
    Scale(&'static [(f64, [u8; 3])], &'static str),
    Kinds(&'static [([u8; 3], &'static str)]),
}

impl Step {
    pub const ALL: [Step; 26] = [
        Step::Cells,
        Step::Plates,
        Step::Meet,
        Step::Continents,
        Step::Raw,
        Step::Volcanoes,
        Step::Zonal,
        Step::Sea,
        Step::Worn,
        Step::Shelves,
        Step::Mountains,
        Step::Warmth,
        Step::Rain,
        Step::Water,
        Step::Valleys,
        Step::Shapes,
        Step::Marks,
        Step::Ice,
        Step::Covers,
        Step::Added,
        Step::Coast,
        Step::Lit,
        Step::Fine,
        Step::Lies,
        Step::Stands,
        Step::Hidden,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Step::Cells => "Its cells",
            Step::Plates => "Its plates",
            Step::Meet => "Where they meet",
            Step::Continents => "Its continents",
            Step::Raw => "Its land before its sea",
            Step::Volcanoes => "Its volcanoes and craters",
            Step::Zonal => "Its warmth by latitude",
            Step::Sea => "Its sea",
            Step::Worn => "Its land as its sea left it",
            Step::Shelves => "Its shelves",
            Step::Mountains => "Its mountains",
            Step::Warmth => "Its warmth",
            Step::Rain => "Its rain",
            Step::Water => "Its lakes and rivers",
            Step::Valleys => "Its valleys",
            Step::Shapes => "Its rivers' shapes",
            Step::Marks => "Its marks",
            Step::Ice => "Its last ice age",
            Step::Covers => "Its covers",
            Step::Added => "What a level adds",
            Step::Coast => "Its coast by level",
            Step::Lit => "Its relief by a low star",
            Step::Fine => "From afar: its pages",
            Step::Lies => "From afar: what lies there",
            Step::Stands => "From afar: what stands there",
            Step::Hidden => "From afar: its woods' cover",
        }
    }
    /// How the map makes it, behind its "?".
    pub fn how(self) -> &'static str {
        match self {
            Step::Cells => {
                "Its sphere cut as a cube's six faces, each 96 by 96 cells, some 120 km each on a world the Earth's size: every list of its map holds four numbers a cell (`Grid`). Nearer, its four finer levels, each cell a quarter of the last's side, made a tile of 64 by 64 at a time."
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
            Step::Volcanoes => {
                "Made with its land before its sea, which they raise: its big volcanoes over its hot spots, chains carried off along its plates' motion, the youngest over the plume; stratovolcanoes and calderas along its arcs and rifts; shields and paterae where one crust lies over its heat; none on a small moon (`big_volcanoes`). Ringed as wide as their foot, by their state: active, dormant, extinct; the live ones, which the game draws alight, filled (`fires`). Its big impact craters and basins, young or old. Tinted: the cells that may hold small volcanoes, an arc's or a rift's vents, seamounts on the deep floor (`volcanic`). They are drawn over its land before its sea too."
            }
            Step::Sea => {
                "Its sea filled to the share of water its world has; its land worn down towards it, its history and its glaciers' work (`Sea`): each cell's height over its sea, m, and its sea's depth. Nearer, its finer tiles' own."
            }
            Step::Zonal => {
                "Its warmth before its climate, as its sea and its ice ages first read it: its latitude's year at its sea, °C, by its sun, its tilt and its air, nothing yet of its land's height, its currents or its winds (`Warmths`). Under the pointer, its warmest season too."
            }
            Step::Worn => {
                "Its land as its sea left it, m over its sea then: worn towards it, its shelves filled, its history's falls and its glaciers' work done, before its climate, its rivers and its marks raised and carved it (`Sea`). Made again stage by stage, the map's own (`globe_steps`)."
            }
            Step::Shelves => {
                "Its coasts' shelves, where its continents' edges are filled with what its rivers bring: its shallow shelf to its brink, its slope, its deep floor, from what its plates do there (`shelves_of`)."
            }
            Step::Mountains => "How mountainous each cell is, 0 to 1: where plates pushed, and what wearing left of it.",
            Step::Warmth => {
                "Its warmth at each cell, °C: by its latitude and its sun, colder as it is higher, its seas' currents and its winds (`Warmths`, its climate); its year's, or at a moment of its year, the south's half a year later."
            }
            Step::Rain => {
                "Its rain, m a year: its belts by latitude, its winds over its seas and against its mountains, their rain shadows (its climate); its year's, or at a moment of its year as its rain's season has it."
            }
            Step::Water => {
                "Its water: its rain run off downhill into rivers and lakes, which reach the sea or stand in basins with none, salt where they dry (`Water`). Nearer, its finer tiles' rivers and lakes."
            }
            Step::Valleys => {
                "Where its rivers cut their valleys, how steep their sides are (their slope) and how wide their floors, and where glaciers carved them wide in its ice ages (`Valleys`)."
            }
            Step::Shapes => {
                "Its rivers' patterns, by their slope, their flow, their banks and their load: straight in rock, meandering, braided, in several channels round wooded islands; its lake districts, the ice's and the frozen ground's (`Shapes`)."
            }
            Step::Marks => {
                "What its past left on its land: terraces and raised beaches by its sea's falls, old shorelines of its dried lakes, loess blown off its ice and deserts, inselbergs, canyons, a dried sea's gorges, megafloods' scablands (`Marks`)."
            }
            Step::Ice => "Its last ice age: the land its sea left dry as it fell, and the valleys its glaciers carved, as its history has them (`History`).",
            Step::Covers => "What covers each cell, from its warmth, its rain, its height and its water: ice, forest, grass, desert, moor... (`covers_of`), the game's own.",
            Step::Added => {
                "What a level of its map adds to the one before, m: each of its cells against that level's land read smoothly between its cells. A cell is the mean of the next level's sixteen in it, so what is added comes to about nothing around each (`tiles::levels`). Its first level is its second's mean, not its map's: there it shows how far its land goes from its map's cells. Whole, its map's own cells against themselves four times coarser. Under the pointer, its height at each level whose squares are at hand."
            }
            Step::Coast => {
                "Its land, its shallows and its shelves as a level's cells have them, one by one, not smoothed: with Its level, the same view at each. Below its key, how much of the view each is at every level: its land nearly the same at all of them, since a cell is the mean of the next level's in it (`tiles::levels`); a shelf narrower than a level's cells is lost among its deeper water."
            }
            Step::Lit => {
                "Its land as light shows it: how each place faces a star set by hand (Its star), and the shade its mountains throw, looked for 80 cells towards it. The game lights and shades its land from high up by the shape drawn, up to three times finer than near the ground, its thrown shade reaching 1.4 times as far as the eye is high. Here from its map's level shown; its heights raised at the coarser ones, whose cells are too wide for its slopes, as told under the pointer."
            }
            Step::Fine => {
                "The land seen from afar is drawn from pages, each baked once from the rules its near land goes by, a point the mean of up to 64 of their readings: 128 by 128 points a page, six sizes of page, the finest where its view is near enough to show it. Its colour: the finest page made there. They are made as the world's view sees them from high up: fly there in it first, then look again (`pieces::afar`)."
            }
            Step::Lies => {
                "What its pages keep of its ground: the colour of what lies there, its snow, its sand, its sea with its bed seen through, as much of the ground as its woods let be seen; how much of it is water, under the pointer. Dark: its woods hide it all, or no page is made."
            }
            Step::Stands => {
                "What its pages keep of its woods: the colour of their crowns all together, brighter as they hide more of the ground, lit as crowns are when drawn, apart from the ground under them. How thick they stand and how many are firs, under the pointer."
            }
            Step::Hidden => "How much of the ground its woods' crowns hide from above, 0 to 1, as its pages have it: the share of each point drawn as woods.",
        }
    }
    pub fn key(self) -> Key {
        match self {
            Step::Cells => Key::Kinds(&FACES_KEY),
            Step::Plates => Key::Kinds(&[([150, 110, 200], "each plate its colour"), ([210, 200, 170], "lighter: its continents")]),
            Step::Meet => Key::Kinds(&MEETS),
            Step::Continents => Key::Scale(&CRUST, "crust"),
            Step::Raw | Step::Sea | Step::Worn => Key::Scale(&HEIGHTS, "m"),
            Step::Zonal => Key::Scale(&WARMTH, "°C"),
            Step::Volcanoes => Key::Kinds(&fiery::KEY),
            Step::Shelves => Key::Kinds(&SHELVES),
            Step::Mountains => Key::Scale(&MOUNTAINS, "mountainous"),
            Step::Warmth => Key::Scale(&WARMTH, "°C"),
            Step::Rain => Key::Scale(&RAIN, "m a year"),
            Step::Water => Key::Kinds(&WATERS),
            Step::Valleys => Key::Kinds(&VALLEYS),
            Step::Shapes => Key::Kinds(&SHAPES),
            Step::Marks => Key::Kinds(&MARKS),
            Step::Ice => Key::Kinds(&ICE),
            Step::Covers => Key::Kinds(&[([60, 120, 50], "a colour a cover: its name under the pointer")]),
            Step::Added => Key::Scale(&levels::ADDED, "m"),
            Step::Coast => Key::Kinds(&levels::COAST),
            Step::Lit => Key::Kinds(&lit::KEY),
            Step::Fine => Key::Kinds(&pages::FINE),
            Step::Lies | Step::Stands => Key::Kinds(&[([170, 150, 110], "its own colour, as shown"), (pages::NONE, "none there")]),
            Step::Hidden => Key::Scale(&pages::HIDDEN, "of the ground"),
        }
    }
    /// Whether it is shown at a moment of its year.
    pub fn seasonal(self) -> bool {
        matches!(self, Step::Warmth | Step::Rain)
    }
    /// Whether it is a stage's own, which its map's end no longer has: shown from its map made again stage by stage (`world::map::globe_steps`).
    pub fn staged(self) -> bool {
        matches!(self, Step::Zonal | Step::Worn)
    }
    /// Whether it is of its land's pages for afar, read back from the world's view (`pages`), not of its map.
    pub fn paged(self) -> bool {
        matches!(self, Step::Fine | Step::Lies | Step::Stands | Step::Hidden)
    }
    /// Whether it is of its map's levels, each cell as it is.
    pub fn levelled(self) -> bool {
        matches!(self, Step::Added | Step::Coast)
    }
    /// Whether it is drawn finer nearer: from its finer tiles (`near`), or worked out again from its plates at each pixel.
    pub fn finer(self) -> bool {
        let (plates, map) = (matches!(self, Step::Plates | Step::Meet | Step::Continents | Step::Raw), matches!(self, Step::Sea | Step::Mountains | Step::Warmth | Step::Rain | Step::Water));
        plates || map || self == Step::Lit || self.levelled() || self.paged()
    }
}

pub(crate) const FACES: [[u8; 3]; 6] = [[200, 90, 80], [90, 170, 90], [80, 120, 210], [210, 180, 70], [170, 90, 190], [70, 180, 190]];
const FACES_KEY: [([u8; 3], &str); 2] = [([200, 90, 80], "a face a colour"), ([235, 225, 215], "lighter: every other cell")];
pub(crate) const MEETS: [([u8; 3], &str); 7] = [
    ([200, 60, 50], "continents pushed together"),
    ([230, 140, 40], "an ocean under a continent"),
    ([240, 220, 60], "an arc of islands"),
    ([130, 60, 170], "a trench"),
    ([60, 200, 220], "an ocean's ridge"),
    ([80, 190, 90], "a rift"),
    ([120, 125, 135], "no edge near"),
];
pub(crate) const WATERS: [([u8; 3], &str); 5] =
    [([20, 50, 100], "its sea"), ([60, 140, 220], "a lake"), ([70, 190, 180], "a salt lake"), ([30, 90, 200], "rivers, by their flow"), ([200, 190, 170], "dry land")];
pub(crate) const SHELVES: [([u8; 3], &str); 4] =
    [([90, 190, 200], "its shelf"), ([40, 110, 170], "its slope, to its floor"), ([15, 35, 80], "its deep floor"), ([120, 115, 100], "land")];
pub(crate) const VALLEYS: [([u8; 3], &str); 4] = [
    ([215, 200, 160], "a river's valley, its sides gentle"),
    ([90, 50, 25], "its sides steep: a slope of 0.15 and more"),
    ([180, 230, 245], "carved by glaciers"),
    ([120, 115, 100], "no valley"),
];
pub(crate) const SHAPES: [([u8; 3], &str); 7] = [
    ([200, 60, 60], "straight, in rock"),
    ([240, 180, 50], "meandering"),
    ([150, 90, 200], "braided"),
    ([60, 170, 90], "in several channels"),
    ([110, 200, 240], "a lake district, the ice's"),
    ([170, 140, 210], "a lake district, the frozen ground's"),
    ([120, 115, 100], "no river"),
];
pub(crate) const MARKS: [([u8; 3], &str); 9] = [
    ([120, 115, 100], "none"),
    ([90, 170, 90], "terraces"),
    ([240, 220, 150], "raised beaches"),
    ([90, 200, 210], "old shorelines"),
    ([210, 180, 110], "loess"),
    ([180, 90, 60], "inselbergs"),
    ([200, 60, 40], "a canyon"),
    ([150, 60, 160], "a dried sea's gorge"),
    ([60, 110, 220], "a megaflood's scabland"),
];
pub(crate) const ICE: [([u8; 3], &str); 4] =
    [([215, 200, 150], "dry at its sea's fall"), ([200, 235, 250], "carved by its glaciers"), ([20, 50, 100], "its sea then"), ([120, 115, 100], "land")];
pub(crate) const CRUST: [(f64, [u8; 3]); 4] = [(0.0, [30, 60, 120]), (0.3, [60, 100, 150]), (0.7, [170, 150, 110]), (1.0, [195, 175, 125])];
pub(crate) const HEIGHTS: [(f64, [u8; 3]); 9] = [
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
pub(crate) const MOUNTAINS: [(f64, [u8; 3]); 3] = [(0.0, [235, 230, 210]), (0.5, [190, 140, 90]), (1.0, [110, 70, 45])];
pub(crate) const WARMTH: [(f64, [u8; 3]); 6] =
    [(-40.0, [40, 40, 160]), (-10.0, [90, 160, 230]), (0.0, [230, 240, 250]), (15.0, [240, 200, 90]), (30.0, [210, 60, 40]), (45.0, [120, 10, 30])];
pub(crate) const RAIN: [(f64, [u8; 3]); 5] = [(0.0, [200, 165, 105]), (0.25, [215, 200, 120]), (0.75, [110, 170, 80]), (2.0, [40, 120, 90]), (4.0, [30, 70, 160])];

/// What a step colours by at a place: its height over its sea (m), its warmth (°C), its rain (m a year), how mountainous; whether its sea is
/// there; standing water's depth (m) and whether salt; how much of it a river covers, or its river's flow against its greatest (0 to 1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Here {
    pub high: f64,
    pub warmth: f64,
    pub rain: f64,
    pub mountains: f64,
    pub sea: bool,
    pub standing: f64,
    pub salt: bool,
    pub river: f64,
}

/// A colour by what is there, for the steps that are the map's numbers (else none).
pub fn coloured(step: Step, h: &Here) -> Option<[u8; 3]> {
    let dim = |v: [u8; 3]| if h.sea { mix(v, [10, 20, 40], 0.65) } else { v };
    Some(match step {
        Step::Sea => scaled(&HEIGHTS, if h.sea { h.high.min(-1.0) } else { h.high.max(0.0) }),
        Step::Mountains => dim(scaled(&MOUNTAINS, h.mountains)),
        Step::Warmth => dim(scaled(&WARMTH, h.warmth)),
        Step::Rain => dim(scaled(&RAIN, h.rain)),
        Step::Water if h.sea => WATERS[0].0,
        Step::Water if h.standing > 0.0 => WATERS[if h.salt { 2 } else { 1 }].0,
        Step::Water => mix(WATERS[4].0, WATERS[3].0, h.river.clamp(0.0, 1.0).sqrt()),
        _ => return None,
    })
}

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
pub(crate) fn mix(a: [u8; 3], b: [u8; 3], t: f64) -> [u8; 3] {
    std::array::from_fn(|n| (f64::from(a[n]) + (f64::from(b[n]) - f64::from(a[n])) * t.clamp(0.0, 1.0)).round() as u8)
}
/// A plate's colour: hues a golden angle apart.
pub(crate) fn hue(k: usize, light: f64) -> [u8; 3] {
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
