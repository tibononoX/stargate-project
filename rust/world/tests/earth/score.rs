//! How near the map's Earth is the real one: its classes, its warmth and rain by latitude and by continent, its sea ice and snow, and the errors split
//! by what each pass answers for.

use core::f64::consts::PI;
use core::fmt::Write;

use base::sums;
use world::map::Climate;
use world::map::climate::koppen_of;
use world::map::ways::{Grid, beside, cell_of, unit};

use super::given::{Earth, Seasons, lat_lon, letter, ours_of};

/// The worst seed's main letter and full class right, %, as first measured less a point.
pub const FLOOR: (f64, f64) = (68.3, 43.1);
/// The sea under ice where its moment is under so many °C; the land under snow (docs/terrain/4.9, rule 7).
const SEA_ICE: f64 = -3.2;
const SNOW: f64 = -1.0;
/// The Earth's: its sea ice at its most and least, million km², the Arctic's then the Antarctic's (1981-2010, [S226]); its northern land's snow, the
/// year's mean (1991-2020, Rutgers Global Snow Lab [S250]).
const ICE: [[f64; 2]; 2] = [[15.6, 6.2], [18.6, 2.8]];
const SNOW_YEAR: f64 = 24.9;
const EARTH_KM: f64 = 6371.0;
const NAMES: [&str; 15] = ["Af", "Am", "Aw", "BWh", "BWk", "BSh", "BSk", "Cs", "Cw", "Cfa", "Cfb", "Db", "Dc", "ET", "EF"];
const LETTERS: [&str; 5] = ["A", "B", "C", "D", "E"];

/// A weighted mean, and its root of squares.
#[derive(Clone, Copy, Default)]
pub struct Mean {
    w: f64,
    s: f64,
    s2: f64,
}
impl Mean {
    fn add(&mut self, w: f64, v: f64) {
        (self.w, self.s, self.s2) = (self.w + w, self.s + w * v, self.s2 + w * v * v);
    }
    fn mean(&self) -> f64 {
        self.s / self.w.max(1e-12)
    }
    fn rms(&self) -> f64 {
        sums::sqrt(self.s2 / self.w.max(1e-12))
    }
}

/// A cell of land with both classes: its share of the sphere, where it is, how high, ours and the Earth's.
struct Cell {
    w: f64,
    lat: f64,
    lon: f64,
    high: f64,
    ours: Seasons,
    real: Option<Seasons>,
    class: u8,
    real_class: u8,
    /// How many cells from its ocean; whether its ocean is within three cells to the west, to the east.
    inland: u32,
    west: bool,
    east: bool,
}

/// The score: the share of land with the right main letter and the right class, %; the year's warmth's error, °C; the rain's, as |log2| of ours over
/// the Earth's; and all of it as lines.
pub struct Score {
    pub letter: f64,
    pub full: f64,
    pub t_bias: f64,
    pub t_rmse: f64,
    pub rain_log: f64,
    pub lines: String,
}

fn summer(lat: f64) -> usize {
    if lat >= 0.0 { 0 } else { 2 }
}
fn most(v: &[f64; 4]) -> f64 {
    v.iter().fold(f64::NEG_INFINITY, |a, b| a.max(*b))
}
fn least(v: &[f64; 4]) -> f64 {
    v.iter().fold(f64::INFINITY, |a, b| a.min(*b))
}
fn class_of(s: &Seasons, lat: f64) -> u8 {
    koppen_of(s.warmth, s.rain, summer(lat), None) as u8
}

/// How many cells each is from its ocean.
fn inland(grid: &Grid, ocean: &[u8]) -> Vec<u32> {
    let mut far = vec![u32::MAX; grid.len()];
    let mut now: Vec<usize> = (0..grid.len()).filter(|c| ocean[*c] != 0).collect();
    now.iter().for_each(|c| far[*c] = 0);
    let mut k = 0;
    while !now.is_empty() {
        k += 1;
        let mut next = Vec::new();
        for c in now {
            for b in beside(&grid.neighbours, c) {
                if far[b] == u32::MAX {
                    far[b] = k;
                    next.push(b);
                }
            }
        }
        now = next;
    }
    far
}
/// Whether its ocean lies within three cells of it, along its latitude, one way (-1 west, 1 east).
fn sea_towards(grid: &Grid, ocean: &[u8], c: usize, way: f64) -> bool {
    let d = grid.ways[c];
    let east = unit([d[2], 0.0, -d[0]]);
    let step = (PI / 2.0) / grid.size as f64;
    (1..=3).any(|k| {
        let a = way * step * f64::from(k);
        ocean[cell_of(unit([d[0] + a * east[0], d[1] + a * east[1], d[2] + a * east[2]]), grid.size)] != 0
    })
}

fn cells(grid: &Grid, earth: &Earth, climate: &Climate, ocean: &[u8]) -> Vec<Cell> {
    let far = inland(grid, ocean);
    (0..grid.len())
        .filter(|c| ocean[*c] == 0)
        .filter_map(|c| {
            let real_class = ours_of(earth.koppen[c])?;
            let (lat, lon) = lat_lon(grid.ways[c]);
            let t = climate.seasons[c].map(f64::from);
            let ours = Seasons { warmth: t, warmest: most(&t), coldest: least(&t), rain: climate.rains[c].map(f64::from) };
            Some(Cell {
                w: grid.area(c),
                lat,
                lon,
                high: f64::from(earth.above[c]).max(0.0),
                ours,
                real: earth.seasons[c],
                class: climate.koppen[c],
                real_class,
                inland: far[c],
                west: sea_towards(grid, ocean, c, -1.0),
                east: sea_towards(grid, ocean, c, 1.0),
            })
        })
        .collect()
}

/// Which continent a place is on, by boxes of latitude and longitude.
fn continent(lat: f64, lon: f64) -> usize {
    let within = |a: f64, b: f64, v: f64| v >= a && v < b;
    match () {
        _ if lat < -60.0 => 7,
        _ if within(59.0, 84.0, lat) && (within(-60.0, -11.0, lon) || (lat > 76.0 && within(-73.0, -60.0, lon))) => 6,
        // (Arabia and the Near East: east of the Red Sea's axis.)
        _ if within(12.0, 40.0, lat) && lon < 60.0 && lon > 35.0f64.max(34.0 + (28.0 - lat) * 0.6) => 2,
        _ if within(-36.0, 37.5, lat) && within(-18.0, 51.5, lon) => 3,
        _ if within(34.0, 72.0, lat) && within(-25.0, 45.0, lon) => 1,
        _ if (lon >= 45.0 || lon < -168.0) && !(lat < -10.0 && lon > 112.0) && !(within(-11.0, 0.0, lat) && within(130.0, 160.0, lon)) => 2,
        _ if lon >= 112.0 => 5,
        _ if lat < 12.5 && within(-82.0, -34.0, lon) && !(lat > 7.0 && lon < -77.0) => 4,
        _ if lon < -50.0 => 0,
        _ => 8,
    }
}
/// Places that tell one rule each: (name, latitudes, longitudes).
const REGIONS: [(&str, [f64; 2], [f64; 2]); 18] = [
    ("Sahara", [17.0, 30.0], [-10.0, 30.0]),
    ("Sahel", [10.0, 17.0], [-15.0, 35.0]),
    ("Arabia", [16.0, 30.0], [40.0, 55.0]),
    ("Australia's middle", [-30.0, -20.0], [120.0, 145.0]),
    ("Kalahari, Namib", [-28.0, -18.0], [12.0, 26.0]),
    ("Gobi, Taklamakan", [37.0, 46.0], [80.0, 110.0]),
    ("Kazakh steppe", [42.0, 52.0], [55.0, 80.0]),
    ("SE United States", [28.0, 37.0], [-95.0, -77.0]),
    ("East China", [22.0, 35.0], [108.0, 122.0]),
    ("North India", [22.0, 30.0], [75.0, 90.0]),
    ("SE Brazil, Paraguay", [-30.0, -18.0], [-60.0, -42.0]),
    ("Amazon west", [-10.0, 2.0], [-75.0, -62.0]),
    ("Amazon east", [-8.0, 0.0], [-60.0, -48.0]),
    ("Congo", [-5.0, 5.0], [12.0, 28.0]),
    ("Siberia", [55.0, 70.0], [90.0, 130.0]),
    ("Western Europe", [43.0, 55.0], [-5.0, 15.0]),
    ("Antarctica east", [-85.0, -65.0], [0.0, 180.0]),
    ("Antarctica west", [-85.0, -65.0], [-180.0, 0.0]),
];
const CONTINENTS: [&str; 9] = ["N America", "Europe", "Asia", "Africa", "S America", "Oceania", "Greenland", "Antarctica", "islands"];

/// Every number, scored.
pub fn score(grid: &Grid, earth: &Earth, climate: &Climate, ocean: &[u8], lapse: f64) -> Score {
    let all = cells(grid, earth, climate, ocean);
    let mut out = String::new();
    let land = |f: &dyn Fn(usize) -> bool| (0..grid.len()).filter(|c| f(*c)).map(|c| grid.area(c)).sum::<f64>() / grid.total;
    let ours = land(&|c| ocean[c] == 0);
    let real = land(&|c| ours_of(earth.koppen[c]).is_some());
    let both = all.iter().map(|x| x.w).sum::<f64>() / grid.total;
    let _ = writeln!(out, "Land: ours {:.1} % of the sphere, the Earth's (with a class) {:.1} %, both {:.1} %: those scored\n", 100.0 * ours, 100.0 * real, 100.0 * both);
    let (letter_right, full_right) = classes(&all, &mut out);
    let (t_bias, t_rmse, rain_log) = by_place(&all, &mut out);
    causes(&all, &mut out, lapse);
    ice_and_snow(grid, climate, ocean, &all, &mut out, lapse);
    Score { letter: letter_right, full: full_right, t_bias, t_rmse, rain_log, lines: out }
}

/// The classes: how many right, which taken for which; and how far the four moments alone, our warmth alone, our rain alone, carry it.
fn classes(all: &[Cell], out: &mut String) -> (f64, f64) {
    let total: f64 = all.iter().map(|x| x.w).sum();
    let right = |f: &dyn Fn(&Cell) -> Option<u8>| -> (f64, f64) {
        let (mut l, mut c, mut w) = (0.0, 0.0, 0.0);
        for x in all {
            if let Some(k) = f(x) {
                w += x.w;
                l += if letter(k) == letter(x.real_class) { x.w } else { 0.0 };
                c += if k == x.real_class { x.w } else { 0.0 };
            }
        }
        (100.0 * l / w.max(1e-12), 100.0 * c / w.max(1e-12))
    };
    let ours = right(&|x| Some(x.class));
    let _ = writeln!(out, "## Köppen classes\n");
    let _ = writeln!(out, "Main letter right: {:.1} %; full class right (the map's 15): {:.1} %", ours.0, ours.1);
    let with = |name: &str, f: &dyn Fn(&Cell) -> Option<u8>, out: &mut String| {
        let (l, c) = right(f);
        let _ = writeln!(out, "  {name}: {l:.1} % / {c:.1} %");
    };
    let _ = writeln!(out, "Of the cells with the Earth's seasons, the classes `koppen_of` gives (letter / class):");
    with("the Earth's own four seasons (the rule's ceiling)", &|x| x.real.map(|r| class_of(&r, x.lat)), out);
    with("our warmth, the Earth's rain", &|x| x.real.map(|r| class_of(&Seasons { warmth: x.ours.warmth, ..r }, x.lat)), out);
    with("the Earth's warmth, our rain", &|x| x.real.map(|r| class_of(&Seasons { rain: x.ours.rain, ..r }, x.lat)), out);
    with("ours", &|x| x.real.map(|_| x.class), out);
    let mut shares = [[0.0; 2]; 5];
    let mut table = [[0.0; 15]; 15];
    for x in all {
        shares[letter(x.real_class)][0] += x.w / total;
        shares[letter(x.class)][1] += x.w / total;
        table[usize::from(x.real_class)][usize::from(x.class)] += 100.0 * x.w / total;
    }
    let _ = writeln!(out, "\nLand by main letter, the Earth's / ours, %:");
    for (k, s) in shares.iter().enumerate() {
        let _ = writeln!(out, "  {}: {:5.1} / {:5.1}", LETTERS[k], 100.0 * s[0], 100.0 * s[1]);
    }
    let _ = writeln!(out, "\nWhich class for which, % of the land scored (rows the Earth's, columns ours):");
    let _ = writeln!(out, "      {}", NAMES.map(|n| format!("{n:>5}")).join(""));
    for (k, row) in table.iter().enumerate() {
        let _ = writeln!(out, "{:>5} {}", NAMES[k], row.map(|v| if v < 0.05 { "    .".to_string() } else { format!("{v:5.1}") }).join(""));
    }
    (ours.0, ours.1)
}

/// What a group's errors are: its share of the land, its warmth's bias and root of squares (its year, warmest and coldest seasons, its warmest month
/// against our warmest moment, its swing), its rain against the Earth's.
#[derive(Clone, Copy, Default)]
struct Errors {
    year: Mean,
    warm: Mean,
    cold: Mean,
    month: Mean,
    swing: Mean,
    rain_real: Mean,
    rain_ours: Mean,
    rain_log: Mean,
    share_real: Mean,
    share_ours: Mean,
}
impl Errors {
    fn add(&mut self, x: &Cell) {
        let Some(r) = x.real else { return };
        let (o, w) = (&x.ours, x.w);
        self.year.add(w, o.year() - r.year());
        self.warm.add(w, o.warmest - most(&r.warmth));
        self.cold.add(w, o.coldest - least(&r.warmth));
        self.month.add(w, o.warmest - r.warmest);
        self.swing.add(w, (o.warmest - o.coldest) - (most(&r.warmth) - least(&r.warmth)));
        self.rain_real.add(w, 1000.0 * r.rain());
        self.rain_ours.add(w, 1000.0 * o.rain());
        self.rain_log.add(w, sums::log2((o.rain().max(0.01)) / r.rain().max(0.01)).abs());
        let share = |s: &Seasons| if s.rain() > 0.0 { s.rain[summer(x.lat)] / (4.0 * s.rain()) } else { 0.25 };
        self.share_real.add(w, share(&r));
        self.share_ours.add(w, share(o));
    }
    fn line(&self, name: &str, total: f64) -> String {
        let bias = 100.0 * (self.rain_ours.mean() / self.rain_real.mean().max(1e-9) - 1.0);
        format!(
            "{name:<16}{:5.1}{:6.1}{:6.1}{:6.1}{:6.1}{:6.1}{:6.1} |{:6.0}{:6.0}{:6.0}{:6.2} |{:5.2}{:5.2}",
            100.0 * self.year.w / total,
            self.year.mean(),
            self.year.rms(),
            self.warm.mean(),
            self.cold.mean(),
            self.month.mean(),
            self.swing.mean(),
            self.rain_real.mean(),
            self.rain_ours.mean(),
            bias,
            self.rain_log.mean(),
            self.share_real.mean(),
            self.share_ours.mean(),
        )
    }
}
const HEAD: &str = "                land  bias  RMSE  warm  cold month swing |  real  ours  bias  log2 |summer share";

fn table(out: &mut String, title: &str, groups: &[(String, Errors)]) {
    let total: f64 = groups.iter().map(|g| g.1.year.w).sum();
    let _ = writeln!(out, "\n## {title}\n\n{:<22}the year's warmth, °C (ours less the Earth's)          | rain, mm a year, %    | in the summer", "");
    let _ = writeln!(out, "{HEAD}");
    for (name, e) in groups.iter().filter(|g| g.1.year.w > 0.0) {
        let _ = writeln!(out, "{}", e.line(name, total));
    }
}

/// Warmth and rain by latitude and by continent; and the share of the land within 2 °C, within 10 and 25 % of rain.
fn by_place(all: &[Cell], out: &mut String) -> (f64, f64, f64) {
    let mut bands = vec![(String::new(), Errors::default()); 12];
    let mut lands = vec![(String::new(), Errors::default()); CONTINENTS.len()];
    let mut whole = Errors::default();
    let (mut near, mut wet10, mut wet25, mut w) = (0.0, 0.0, 0.0, 0.0);
    for (k, b) in bands.iter_mut().enumerate() {
        b.0 = format!("{:>4} to {:>3}°", 90 - 15 * k as i32 - 15, 90 - 15 * k as i32);
    }
    for (k, l) in lands.iter_mut().enumerate() {
        l.0 = CONTINENTS[k].to_string();
    }
    for x in all {
        bands[((90.0 - x.lat) / 15.0).min(11.0) as usize].1.add(x);
        lands[continent(x.lat, x.lon)].1.add(x);
        whole.add(x);
        if let Some(r) = x.real {
            w += x.w;
            near += if (x.ours.year() - r.year()).abs() <= 2.0 { x.w } else { 0.0 };
            let ratio = x.ours.rain() / r.rain().max(1e-6);
            wet10 += if (ratio - 1.0).abs() <= 0.1 { x.w } else { 0.0 };
            wet25 += if (ratio - 1.0).abs() <= 0.25 { x.w } else { 0.0 };
        }
    }
    bands.push(("all".into(), whole));
    lands.push(("all".into(), whole));
    let _ = writeln!(
        out,
        "\nLand within 2 °C of the Earth's year: {:.1} %; its rain within 10 %: {:.1} %, within 25 %: {:.1} %",
        100.0 * near / w,
        100.0 * wet10 / w,
        100.0 * wet25 / w
    );
    table(out, "By latitude", &bands);
    table(out, "By continent", &lands);
    let mut regions: Vec<(String, Errors)> = REGIONS.iter().map(|r| (r.0.to_string(), Errors::default())).collect();
    for x in all {
        let within = |r: &[f64; 2], v: f64| v >= r[0] && v < r[1];
        for (k, (_, lat, lon)) in REGIONS.iter().enumerate() {
            if within(lat, x.lat) && within(lon, x.lon) {
                regions[k].1.add(x);
            }
        }
    }
    table(out, "By region", &regions);
    (whole.year.mean(), whole.year.rms(), whole.rain_log.mean())
}

/// The errors split by what each pass answers for: latitude (passes 1 and 3), height (the lapse), how far inland (pass 3's swing, pass 6's carrying),
/// which coast (pass 5's currents), the rain's belts (pass 6).
fn causes(all: &[Cell], out: &mut String, lapse: f64) {
    let mut band = [Mean::default(); 12];
    for x in all.iter().filter(|x| x.real.is_some()) {
        band[((90.0 - x.lat) / 15.0).min(11.0) as usize].add(x.w, x.ours.year() - x.real.map_or(0.0, |r| r.year()));
    }
    let (mut zonal, mut whole) = (0.0, 0.0);
    for x in all {
        if let Some(r) = x.real {
            let b = band[((90.0 - x.lat) / 15.0).min(11.0) as usize].mean();
            zonal += x.w * b * b;
            whole += x.w * sums::pow(x.ours.year() - r.year(), 2.0);
        }
    }
    let _ = writeln!(out, "\nOf the year's warmth's squared error, {:.0} % is each latitude band's mean (the lapse: {lapse:.2} °C a km)", 100.0 * zonal / whole);
    let group = |name: &str, f: &dyn Fn(&Cell) -> Option<usize>, labels: &[&str], out: &mut String| {
        let mut g: Vec<(String, Errors)> = labels.iter().map(|l| ((*l).to_string(), Errors::default())).collect();
        all.iter().for_each(|x| {
            if let Some(k) = f(x) {
                g[k].1.add(x);
            }
        });
        table(out, name, &g);
    };
    let by = |v: f64, edges: &[f64]| edges.iter().position(|e| v < *e).unwrap_or(edges.len());
    group("By height (the lapse)", &|x| Some(by(x.high, &[500.0, 1500.0, 3000.0])), &["under 500 m", "500 to 1500", "1500 to 3000", "over 3000"], out);
    let far = |x: &Cell| by(f64::from(x.inland), &[2.0, 6.0, 16.0]);
    group("By cells from the ocean (pass 3's swing, pass 6's carrying)", &|x| Some(far(x)), &["coast (0-1)", "2 to 5", "6 to 15", "16 and more"], out);
    let side = |x: &Cell| match (x.west, x.east) {
        (true, false) => Some(0),
        (false, true) => Some(1),
        (false, false) if x.inland >= 6 => Some(2),
        _ => None,
    };
    let mid = |x: &Cell| (30.0..60.0).contains(&x.lat.abs());
    group("30 to 60°, by coast (pass 5's currents, westerlies)", &|x| side(x).filter(|_| mid(x)), &["west coasts", "east coasts", "inland"], out);
    let sub = |x: &Cell| (12.0..35.0).contains(&x.lat.abs());
    group("12 to 35°, by coast (pass 5's cold currents, fog deserts)", &|x| side(x).filter(|_| sub(x)), &["west coasts", "east coasts", "inland"], out);
}

/// Sea ice at its most and least each half, its share all year; the northern land's snow over the year; the summer's freezing height by latitude.
fn ice_and_snow(grid: &Grid, climate: &Climate, ocean: &[u8], all: &[Cell], out: &mut String, lapse: f64) {
    let km2 = |c: usize| (grid.area(c) / grid.total) * 4.0 * PI * EARTH_KM * EARTH_KM / 1e6;
    let mut ice = [[0.0; 4]; 2];
    let mut snow = [0.0; 4];
    for (c, sea) in ocean.iter().map(|o| *o != 0).enumerate() {
        let north = grid.ways[c][1] >= 0.0;
        for k in 0..4 {
            let t = f64::from(climate.seasons[c][k]);
            if sea && t < SEA_ICE {
                ice[usize::from(!north)][k] += km2(c);
            }
            if !sea && north && t < SNOW {
                snow[k] += km2(c);
            }
        }
    }
    let _ = writeln!(out, "\n## Sea ice and snow, million km² (the Earth's in brackets)\n");
    for (h, name) in ["Arctic", "Antarctic"].iter().enumerate() {
        let (m, l) = (most(&ice[h]), least(&ice[h]));
        let _ = writeln!(
            out,
            "{name:<10} most {m:5.1} ({:4.1}), least {l:5.1} ({:4.1}); by moment (Jun, Sep, Dec, Mar) {:?}",
            ICE[h][0],
            ICE[h][1],
            ice[h].map(|v| sums::round(v * 10.0) / 10.0)
        );
    }
    let _ =
        writeln!(out, "Northern land under snow: the year's mean {:.1} ({SNOW_YEAR}); by moment {:?}", snow.iter().sum::<f64>() / 4.0, snow.map(|v| sums::round(v * 10.0) / 10.0));
    let _ = writeln!(out, "\nWhere the warmest season's mean is 0 °C (the snow line's rough height), m, by latitude, the Earth's / ours, over land above 500 m:");
    let mut rows = [[Mean::default(); 2]; 18];
    for x in all.iter().filter(|x| x.high > 500.0) {
        let Some(r) = x.real else { continue };
        let row = ((90.0 - x.lat) / 10.0).min(17.0) as usize;
        rows[row][0].add(x.w, x.high + 1000.0 * most(&r.warmth) / lapse);
        rows[row][1].add(x.w, x.high + 1000.0 * x.ours.warmest / lapse);
    }
    for (k, r) in rows.iter().enumerate().filter(|(_, r)| r[0].w > 0.0) {
        let _ = writeln!(out, "  {:>4} to {:>3}°: {:6.0} / {:6.0}", 80 - 10 * k as i32, 90 - 10 * k as i32, r[0].mean(), r[1].mean());
    }
}

pub fn report(seed: u32, s: &Score) -> String {
    format!("# The climate map's Earth against the real one (seed {seed})\n\n{}", s.lines)
}
