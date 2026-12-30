//! The weather on the real Earth (docs/rust-weather-plan/16): its systems and its rule run over the Earth's land, once on the Earth's own seasons of warmth and rain (what is off
//! then is the weather's own) and once on the climate the map makes of it; what it gives by latitude, at places one knows, over time and across the ground.
use std::fmt::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use base::bytemuck::Zeroable;
use base::num::V4;
use rules::solar::{earth_body, earth_environment};
use world::given::{Systems_, World_};
use world::map::climate::{MOMENTS, Winds, jet_count, tropics_of};
use world::map::ways::{CHANNELS, RAD, V3, cell_of};
use world::map::Climate;
use world::weather::systems::{Evened, Lows, Made, Over, Systems, Tracks, WarmSea, over, way};
use world::weather::{Clock, Grounds, Table};

use super::given::{Earth, lat_lon};

const KM: f64 = 6371.0;
/// Hours since the epoch it is looked at from: any would do.
const FROM: f64 = 480_000.0;
const YEAR: f64 = 8766.0;

/// The Earth's weather, made.
pub struct Whole {
    pub table: Table,
    pub made: Made,
    pub world: Box<World_>,
    /// Its grounds, 24 a year.
    grounds: Vec<Grounds>,
}
/// `own`: on the Earth's own seasons, where it has them (its land).
pub fn whole(climate: &Climate, earth: &Earth, own: bool, seed: u32) -> Whole {
    let (env, body) = (earth_environment(), earth_body());
    // (The map's own cells, as its table is made with at the last: how high, how warm, how much rain.)
    let mut cells = vec![0f32; earth.above.len() * CHANNELS];
    for (c, of) in cells.chunks_exact_mut(CHANNELS).enumerate() {
        of[..3].copy_from_slice(&[earth.above[c], climate.warmth[c], climate.rain[c]]);
    }
    let mut table = climate.table.clone().as_mapped(&cells, body.radius_km);
    if own {
        for (c, s) in earth.seasons.iter().enumerate() {
            if let Some(s) = s.filter(|_| table.land[c] > 0.5) {
                table.warmth[c] = s.warmth.map(|v| v as f32);
                table.rain[c] = s.rain.map(|v| v as f32);
            }
        }
    }
    let mut world = Box::new(World_::zeroed());
    world.R_ = (KM * 1000.0) as f32;
    table.belts.give(&mut world);
    let tropics = tropics_of(24.0, 1.0);
    let winds = Winds { tropics, jets: jet_count(tropics, 24.0, 1.0), retrograde: false, sunward: None };
    let tracks = Tracks::new(seed, &table, Clock::new(&env, seed), winds, (KM, 24.0, 1.0));
    let sea = WarmSea::of(&table, &tracks);
    let mut made = Made { tracks, sea, evened: Evened::default(), sun: None };
    let from = std::time::Instant::now();
    made.evened = Evened::of(&world, &table, &made);
    println!("made even in {:.2} s", from.elapsed().as_secs_f64());
    let grounds = (0..24).map(|k| Grounds::new(&table, f64::from(k) / 24.0)).collect();
    Whole { table, made, world, grounds }
}
/// The room a moment is worked out in.
pub struct Room {
    lows: Lows,
    pub all: Systems,
    pub told: Box<Systems_>,
    season: usize,
}
impl Room {
    pub fn new() -> Room {
        Room { lows: Lows::new(), all: Systems::new(), told: Box::new(Systems_::zeroed()), season: 0 }
    }
}
impl Whole {
    pub fn at(&self, hours: f64, room: &mut Room) {
        self.made.at(&self.table, hours, &mut room.lows, &mut room.all);
        room.all.give(&self.made, &mut room.told);
        // (Its sun: at noon over 0° at 12 h, as high as its season has it.)
        let clock = &self.made.tracks.clock;
        let s = way(clock.lean_at(hours) * clock.tilt() * RAD, -(hours.rem_euclid(24.0) - 12.0) * 15.0 * RAD);
        room.told.sun = V4::from([s[0], s[1], s[2], 1.0].map(|v| v as f32));
        room.season = (clock.phase_at(hours) * 24.0).round() as usize % 24;
    }
    pub fn over(&self, room: &Room, d: V3) -> Over {
        over(&self.world, &room.told, d, &self.grounds[room.season].at(d))
    }
    fn asked(&self, room: &Room, d: V3) -> f64 {
        let g = self.grounds[room.season].at(d);
        f64::from(g.falls[0] * g.falls[2] + g.falls[1] * g.falls[3])
    }
}
/// All of a sky its layers hide together, as the sky at an eye counts them.
pub fn hides(o: &Over) -> f64 {
    1.0 - (1.0 - f64::from(o.low)) * (1.0 - f64::from(o.middle)) * (1.0 - f64::from(o.high)) * (1.0 - f64::from(o.tower))
}

/// Works `each` out for 0 to `n` on every thread, told back in their order.
fn spread<T: Send>(n: usize, each: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let (next, all) = (AtomicUsize::new(0), Mutex::new(Vec::with_capacity(n)));
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    if k >= n {
                        break;
                    }
                    let of = each(k);
                    all.lock().unwrap().push((k, of));
                }
            });
        }
    });
    let mut all = all.into_inner().unwrap();
    all.sort_by_key(|(k, _)| *k);
    all.into_iter().map(|(_, v)| v).collect()
}

/// Sums of a group of moments: how many, then each number and its square.
#[derive(Clone, Debug)]
struct Sums<const N: usize> {
    many: f64,
    sum: [f64; N],
    squares: [f64; N],
}
impl<const N: usize> Default for Sums<N> {
    fn default() -> Self {
        Sums { many: 0.0, sum: [0.0; N], squares: [0.0; N] }
    }
}
impl<const N: usize> Sums<N> {
    fn add(&mut self, v: [f64; N]) {
        self.many += 1.0;
        for k in 0..N {
            self.sum[k] += v[k];
            self.squares[k] += v[k] * v[k];
        }
    }
    fn with(&mut self, o: &Sums<N>) {
        self.many += o.many;
        for k in 0..N {
            self.sum[k] += o.sum[k];
            self.squares[k] += o.squares[k];
        }
    }
    fn mean(&self, k: usize) -> f64 {
        self.sum[k] / self.many.max(1.0)
    }
    fn spread(&self, k: usize) -> f64 {
        (self.squares[k] / self.many.max(1.0) - self.mean(k).powi(2)).max(0.0).sqrt()
    }
}

/// What a moment tells of a place, for the latitudes' table.
const ZONAL: [&str; 14] = ["cloud", "low", "mid", "high", "tower", "clear", "overc", "two+", "rain", "asked", "press", "warm", "base", "top"];
/// By latitude, over sea and over land, June to August and December to February.
pub fn by_latitude(w: &Whole, out: &mut String) {
    const ROWS: usize = 18;
    const ROUND: usize = 48;
    let moments = 1600;
    let all = spread(moments, |m| {
        let mut room = Room::new();
        let hours = FROM + m as f64 * 45.7;
        w.at(hours, &mut room);
        let phase = w.made.tracks.clock.phase_at(hours);
        // (0.25: the north's summer solstice.)
        let season = if (0.25..0.5).contains(&phase) { 0 } else if phase >= 0.75 { 1 } else { 2 };
        let mut sums = vec![Sums::<14>::default(); ROWS * 6];
        for j in 0..ROWS {
            for i in 0..ROUND {
                let d = way((-85.0 + 10.0 * j as f64) * RAD, (i as f64 + (m % 7) as f64 / 7.0) * std::f64::consts::TAU / ROUND as f64);
                let o = w.over(&room, d);
                let land = usize::from(w.table.land_at(d) > 0.5);
                let c = hides(&o);
                let layers = [o.low, o.middle, o.high].iter().filter(|v| **v > 0.3).count();
                let v = [
                    c, f64::from(o.low), f64::from(o.middle), f64::from(o.high), f64::from(o.tower), f64::from(u8::from(c < 0.125)), f64::from(u8::from(c > 0.875)),
                    f64::from(u8::from(layers > 1)), f64::from(o.rain) * 24.0, w.asked(&room, d) * 24.0, f64::from(o.press), f64::from(o.warmth), f64::from(o.heights[0]), f64::from(o.heights[1]),
                ];
                sums[j * 6 + land * 3 + season].add(v);
            }
        }
        sums
    });
    let mut sums = vec![Sums::<14>::default(); ROWS * 6];
    for a in &all {
        sums.iter_mut().zip(a).for_each(|(s, a)| s.with(a));
    }
    for land in 0..2 {
        let _ = writeln!(out, "\n{} by latitude, the year (press: its spread, June to August | December to February)", ["Sea", "Land"][land]);
        let _ = writeln!(out, "  lat {}", ZONAL.map(|n| format!("{n:>6}")).join(""));
        let mut world = Sums::<14>::default();
        let mut weight = 0.0;
        for j in (0..ROWS).rev() {
            let lat = -85.0 + 10.0 * j as f64;
            let of = &sums[(j * 6 + land * 3)..][..3];
            let mut year = Sums::<14>::default();
            of.iter().for_each(|s| year.with(s));
            if year.many < 200.0 {
                continue;
            }
            let area = (lat * RAD).cos() * year.many;
            weight += area;
            (0..14).for_each(|k| world.sum[k] += year.mean(k) * area);
            let _ = write!(out, "{lat:5.0} ");
            for k in 0..14 {
                let v = if k == 10 { year.spread(k) } else { year.mean(k) };
                let _ = write!(out, "{:6.*}", if (8..12).contains(&k) { 1 } else { 2 }, v);
            }
            let _ = writeln!(out, "  | {:4.1} {:4.1} | cloud {:4.2} {:4.2}", of[0].spread(10), of[1].spread(10), of[0].mean(0), of[1].mean(0));
        }
        let _ = writeln!(out, "  all {}", (0..14).map(|k| if k == 10 { "     -".into() } else { format!("{:6.2}", world.sum[k] / weight) }).collect::<Vec<String>>().join(""));
    }
}

/// Its winds 10 m up by latitude, over sea and over land: their mean, the hours of a gale (17 m/s and more), the hardest seen; and how hard its lows and its cyclones blow at their most.
pub fn winds(w: &Whole, out: &mut String) {
    const ROWS: usize = 18;
    let all = spread(800, |m| {
        let mut room = Room::new();
        w.at(FROM + m as f64 * 91.3, &mut room);
        let mut sums = vec![(Sums::<2>::default(), 0f64); ROWS * 2];
        for (j, i) in (0..ROWS).flat_map(|j| (0..48).map(move |i| (j, i))) {
            let d = way((-85.0 + 10.0 * j as f64) * RAD, (i as f64 + (m % 7) as f64 / 7.0) * std::f64::consts::TAU / 48.0);
            let v = base::sums::length(w.over(&room, d).wind.map(f64::from));
            let s = &mut sums[j * 2 + usize::from(w.table.land_at(d) > 0.5)];
            s.0.add([v, f64::from(u8::from(v > 17.2))]);
            s.1 = s.1.max(v);
        }
        // (The hardest along a line out of each, downstream and against it.)
        let most = |at: V3, down: V3, km: f64| {
            (1..60).flat_map(|k| [1.0, -1.0].map(|s| s * f64::from(k) / 30.0 * km / KM)).map(|a| {
                let d: V3 = core::array::from_fn(|k| at[k] * a.cos() + down[k] * a.sin());
                base::sums::length(w.over(&room, d).wind.map(f64::from))
            }).fold(0.0, f64::max)
        };
        let lows: Vec<f64> = room.all.lows.iter().filter(|l| (0.35..0.6).contains(&l.age)).map(|l| most(l.at, l.down, l.radius)).collect();
        let cyclones: Vec<f64> = room.all.cyclones.iter().filter(|c| c.shown > 0.95).map(|c| most(c.at, c.down, c.radius)).collect();
        (sums, lows, cyclones)
    });
    let _ = writeln!(out, "\nWinds 10 m up, m/s: mean, share of a gale, the hardest | sea | land");
    let (mut world, mut weight) = ([[0.0; 2]; 2], [0.0; 2]);
    for j in (0..ROWS).rev() {
        let lat = -85.0 + 10.0 * j as f64;
        let _ = write!(out, "{lat:5.0} ");
        for land in 0..2 {
            let (mut s, mut most) = (Sums::<2>::default(), 0f64);
            for (sums, hardest) in all.iter().map(|a| &a.0[j * 2 + land]) {
                s.with(sums);
                most = most.max(*hardest);
            }
            if s.many < 100.0 {
                let _ = write!(out, " |                   ");
                continue;
            }
            let area = (lat * RAD).cos() * s.many;
            weight[land] += area;
            (0..2).for_each(|k| world[land][k] += s.mean(k) * area);
            let _ = write!(out, " | {:5.1} {:6.3} {most:5.1}", s.mean(0), s.mean(1));
        }
        let _ = writeln!(out);
    }
    let _ = writeln!(out, "  all  sea {:.1}, a gale {:.4}; land {:.1}, {:.4}", world[0][0] / weight[0], world[0][1] / weight[0], world[1][0] / weight[1], world[1][1] / weight[1]);
    for (name, mut v) in [("lows grown", all.iter().flat_map(|a| a.1.clone()).collect::<Vec<f64>>()), ("cyclones", all.iter().flat_map(|a| a.2.clone()).collect())] {
        v.sort_by(f64::total_cmp);
        if let Some(last) = v.len().checked_sub(1) {
            let _ = writeln!(out, "  the hardest round its {name}: {:.0} in one of ten, {:.0} in the middle one, {:.0}, {:.0} the most ({} seen)", v[last / 10], v[last / 2], v[last * 9 / 10], v[last], v.len());
        }
    }
}
/// Places one knows: north, east.
const PLACES: [(&str, f64, f64); 40] = [
    ("London", 51.5, -0.3), ("Bergen", 60.4, 5.3), ("Reykjavik", 64.1, -21.9), ("Madrid", 40.4, -3.7), ("Rome", 41.9, 12.5), ("Berlin", 52.5, 13.4), ("Moscow", 55.8, 37.6),
    ("Novosibirsk", 55.0, 82.9), ("Yakutsk", 62.0, 129.7), ("Cairo", 30.0, 31.2), ("Riyadh", 24.7, 46.7), ("Nairobi", -1.3, 36.8), ("Lagos", 6.6, 3.4), ("Kinshasa", -4.3, 15.3),
    ("Cape Town", -33.9, 18.6), ("Mumbai", 19.1, 72.9), ("Delhi", 28.6, 77.2), ("Singapore", 1.4, 103.8), ("Hong Kong", 22.3, 114.2), ("Beijing", 39.9, 116.4), ("Tokyo", 35.7, 139.7),
    ("Sydney", -33.9, 151.0), ("Darwin", -12.5, 131.0), ("Perth", -31.9, 116.0), ("Alice Springs", -23.7, 133.9), ("Christchurch", -43.5, 172.4), ("Manaus", -3.1, -60.0),
    ("Lima", -12.0, -77.0), ("Buenos Aires", -34.6, -58.6), ("Mexico City", 19.4, -99.1), ("Miami", 25.8, -80.4), ("New York", 40.8, -74.2), ("Seattle", 47.6, -122.2),
    ("San Francisco", 37.7, -122.2), ("Denver", 39.7, -105.0), ("Winnipeg", 49.9, -97.2), ("Anchorage", 61.2, -149.6),
    // (Open sea: the storm track's, the trades'.)
    ("Ship 'M' 66N", 66.0, 2.0), ("Ocean 50N 30W", 50.0, -30.0), ("Trades 15N 45W", 15.0, -45.0),
];
/// Hours one after another at a place.
#[derive(Clone, Copy, Default)]
struct Hour {
    rain: f32,
    steady: f32,
    cloud: f32,
    press: f32,
    warmth: f32,
    fog: f32,
    asked: f32,
}
fn share(of: impl Iterator<Item = bool>) -> f64 {
    let (mut yes, mut all) = (0.0, 0.0f64);
    of.for_each(|v| {
        all += 1.0;
        yes += f64::from(u8::from(v));
    });
    yes / all.max(1.0)
}
/// How alike a row is to itself so many steps on.
fn alike(v: &[f64], by: usize) -> f64 {
    let mean = v.iter().sum::<f64>() / v.len() as f64;
    let var = v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / v.len() as f64;
    (v.iter().zip(&v[by..]).map(|(a, b)| (a - mean) * (b - mean)).sum::<f64>() / (v.len() - by) as f64) / var.max(1e-12)
}
pub fn at_places(w: &Whole, years: usize, out: &mut String) {
    let (span, runs) = (years * 8766, 64);
    let each = span.div_ceil(runs);
    let ways = PLACES.map(|(_, lat, lon)| way(lat * RAD, lon * RAD));
    let parts = spread(runs, |r| {
        let mut room = Room::new();
        let mut rows = Vec::with_capacity(each * PLACES.len());
        for k in (r * each)..((r + 1) * each).min(span) {
            w.at(FROM + k as f64, &mut room);
            for d in ways {
                let o = w.over(&room, d);
                rows.push(Hour { rain: o.rain, steady: o.steady, cloud: hides(&o) as f32, press: o.press, warmth: o.warmth, fog: o.fog, asked: w.asked(&room, d) as f32 });
            }
        }
        rows
    });
    let rows: Vec<Hour> = parts.concat();
    let _ = writeln!(out, "\nAt places, {years} years by the hour: rain asked and given, mm a year; days of 1 mm; mm a wet day; the 99th wet day; wet after wet, wet after dry; showers' share; hour of its most (local), how much more than the mean;");
    let _ = writeln!(out, "cloud; share of hours clear, overcast; alike 3, 12, 24 and 72 h on; the pressure's day to day spread, June to August, December to February; the day's mean warmth's; hours of fog");
    let _ = writeln!(out, "{:<15}{:>6}{:>6} |{:>5}{:>6}{:>6}{:>6}{:>6} |{:>5}{:>5}{:>5} |{:>6}{:>6}{:>6} |{:>6}{:>6}{:>6}{:>6} |{:>6}{:>6} |{:>5}{:>5} |{:>5}", "", "asked", "given", "days", "mm", "99th", "w|w", "w|d", "shwr", "hour", "more", "cloud", "clear", "overc", "3h", "12h", "24h", "72h", "JJA", "DJF", "JJA", "DJF", "fog%");
    for (p, (name, lat, lon)) in PLACES.iter().enumerate() {
        let of: Vec<Hour> = rows.iter().skip(p).step_by(PLACES.len()).copied().collect();
        let sum = |f: &dyn Fn(&Hour) -> f32| of.iter().map(|h| f64::from(f(h))).sum::<f64>();
        // (Its days by its own sun.)
        let late = (lon / 15.0).round() as i64;
        let days: Vec<&[Hour]> = of[(-late).rem_euclid(24) as usize..].chunks_exact(24).collect();
        let mm: Vec<f64> = days.iter().map(|d| d.iter().map(|h| f64::from(h.rain)).sum()).collect();
        let wet: Vec<bool> = mm.iter().map(|v| *v >= 1.0).collect();
        let mut hard: Vec<f64> = mm.iter().copied().filter(|v| *v >= 1.0).collect();
        hard.sort_by(f64::total_cmp);
        let by_hour: Vec<f64> = (0..24).map(|h| days.iter().map(|d| f64::from(d[h].rain)).sum::<f64>()).collect();
        let most = (0..24).fold(0, |m, h| if by_hour[h] > by_hour[m] { h } else { m });
        let cloud: Vec<f64> = of.iter().map(|h| f64::from(h.cloud)).collect();
        // (The spread of the daily means about their month's, by season.)
        let spreads = |f: &dyn Fn(&Hour) -> f32, when: Option<usize>| {
            let (mut sum, mut many) = (0.0, 0.0f64);
            for (k, month) in days.chunks_exact(30).enumerate() {
                let v: Vec<f64> = month.iter().map(|d| d.iter().map(|h| f64::from(f(h))).sum::<f64>() / 24.0).collect();
                let at = w.made.tracks.clock.phase_at(FROM + (k as f64 * 30.0 + 15.0) * 24.0);
                let season = if (0.25..0.5).contains(&at) { 0 } else if at >= 0.75 { 1 } else { 2 };
                if when.is_some_and(|w| w != season) {
                    continue;
                }
                let mean = v.iter().sum::<f64>() / v.len() as f64;
                sum += v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / v.len() as f64;
                many += 1.0;
            }
            (sum / many.max(1.0)).sqrt()
        };
        let given = sum(&|h| h.rain) / years as f64;
        let _ = writeln!(
            out,
            "{name:<15}{:6.0}{given:6.0} |{:5.0}{:6.1}{:6.0}{:6.2}{:6.2} |{:5.2}{most:5}{:5.2} |{:6.2}{:6.2}{:6.2} |{:6.2}{:6.2}{:6.2}{:6.2} |{:6.1}{:6.1} |{:5.1}{:5.1} |{:5.1}  {lat:.0}",
            sum(&|h| h.asked) / years as f64,
            wet.iter().filter(|v| **v).count() as f64 / days.len() as f64 * 365.25,
            hard.iter().sum::<f64>() / hard.len().max(1) as f64,
            hard.get(hard.len() * 99 / 100).copied().unwrap_or(0.0),
            share(wet.windows(2).filter(|p| p[0]).map(|p| p[1])),
            share(wet.windows(2).filter(|p| !p[0]).map(|p| p[1])),
            1.0 - sum(&|h| h.steady) / sum(&|h| h.rain).max(1e-9),
            by_hour[most] * 24.0 / by_hour.iter().sum::<f64>().max(1e-9),
            cloud.iter().sum::<f64>() / cloud.len() as f64,
            share(cloud.iter().map(|c| *c < 0.125)),
            share(cloud.iter().map(|c| *c > 0.875)),
            alike(&cloud, 3),
            alike(&cloud, 12),
            alike(&cloud, 24),
            alike(&cloud, 72),
            spreads(&|h| h.press, Some(0)),
            spreads(&|h| h.press, Some(1)),
            spreads(&|h| h.warmth, Some(0)),
            spreads(&|h| h.warmth, Some(1)),
            100.0 * share(of.iter().map(|h| h.fog > 0.5)),
        );
    }
}

/// How alike two skies are so far apart, and how much of what differs lies at each size; then its cyclones by sea, its deepest lows.
pub fn across(w: &Whole, out: &mut String) {
    const APART: [f64; 9] = [10.0, 25.0, 50.0, 100.0, 200.0, 400.0, 800.0, 1600.0, 3000.0];
    let _ = writeln!(out, "\nHow alike two skies are so many km apart (all its cloud; low; middle; high; towers)");
    let _ = writeln!(out, "{:<22}{}", "", APART.map(|a| format!("{a:6.0}")).join(""));
    for (name, from, to) in [("55 to 40 N", 40.0, 55.0), ("30 to 15 N", 15.0, 30.0), ("10 S to 10 N", -10.0, 10.0), ("45 to 60 S", -60.0, -45.0)] {
        let pairs = spread(300, |m| {
            let mut room = Room::new();
            w.at(FROM + m as f64 * 271.3, &mut room);
            let mut own = base::stream::Stream::new(m as u32, 77);
            let mut all = Vec::new();
            for _ in 0..40 {
                let (lat, lon) = (from + (to - from) * own.share(), 360.0 * own.share());
                let see = |lat: f64, lon: f64| {
                    let o = w.over(&room, way(lat * RAD, lon * RAD));
                    [hides(&o), f64::from(o.low), f64::from(o.middle), f64::from(o.high), f64::from(o.tower)]
                };
                let a = see(lat, lon);
                let b = APART.map(|km| see(lat, lon + km / (KM * (lat * RAD).cos()) / RAD));
                all.push((a, b));
            }
            all
        });
        let pairs: Vec<_> = pairs.concat();
        for (c, layer) in ["all", "low", "middle", "high", "towers"].iter().enumerate() {
            let n = pairs.len() as f64;
            let mean = pairs.iter().map(|p| p.0[c]).sum::<f64>() / n;
            let var = pairs.iter().map(|p| (p.0[c] - mean).powi(2)).sum::<f64>() / n;
            let row = (0..9).map(|k| pairs.iter().map(|p| (p.0[c] - mean) * (p.1[k][c] - mean)).sum::<f64>() / n / var.max(1e-9));
            let _ = writeln!(out, "{name:<14}{layer:<8}{}", row.map(|v| format!("{v:6.2}")).collect::<Vec<_>>().concat());
        }
    }
    // (Its cyclones by the sea they are born in, over so many years.)
    const YEARS: usize = 40;
    let born = spread(YEARS, |y| {
        let mut room = Room::new();
        let (mut met, mut deep) = (std::collections::BTreeMap::new(), Vec::new());
        for k in 0..(YEAR / 12.0) as usize {
            let t = FROM + y as f64 * YEAR + 12.0 * k as f64;
            w.made.at(&w.table, t, &mut room.lows, &mut room.all);
            for c in &room.all.cyclones {
                met.entry(c.id).or_insert((lat_lon(c.at), w.made.tracks.clock.phase_at(t), 0.0f64)).2 = c.deep;
            }
            deep.push((room.all.lows.len(), room.all.lows.iter().filter(|l| l.at[1] > 0.0).map(|l| l.deep).fold(0.0, f64::max), w.made.tracks.clock.phase_at(t)));
        }
        (met.into_values().collect::<Vec<_>>(), deep)
    });
    let sea = |(lat, lon): (f64, f64)| match (lat > 0.0, lon) {
        (true, l) if l > 100.0 => 0,
        (true, l) if l > 40.0 => 1,
        (true, l) if l < -100.0 || (l < -80.0 && lat < 9.0 + (-80.0 - l) * 0.45) => 2,
        (true, _) => 3,
        (false, l) if (20.0..135.0).contains(&l) => 4,
        (false, l) if !(-70.0..=20.0).contains(&l) => 5,
        _ => 6,
    };
    let names = ["NW Pacific", "N Indian", "NE Pacific", "N Atlantic", "S Indian", "S Pacific", "S Atlantic"];
    let warm = (0..8).map(|k| w.made.sea.rate(f64::from(k) / 8.0) * YEAR).sum::<f64>() / 8.0;
    let _ = writeln!(out, "\nCyclones its warm seas should bear a year: {warm:.0}");
    let _ = writeln!(out, "\nCyclones a year by sea, and how many in each two months from January:");
    for (s, name) in names.iter().enumerate() {
        let of: Vec<f64> = born.iter().flat_map(|b| &b.0).filter(|c| sea(c.0) == s).map(|c| c.1).collect();
        let by: Vec<String> = (0..6).map(|k| format!("{:4.0}", 100.0 * share(of.iter().map(|p| ((p + 0.22).rem_euclid(1.0) * 6.0) as usize == k)))).collect();
        let _ = writeln!(out, "  {name:<12}{:6.1}  %{}", of.len() as f64 / YEARS as f64, by.concat());
    }
    let deep: Vec<_> = born.iter().flat_map(|b| &b.1).collect();
    let of = |winter: bool| {
        let mut v: Vec<f64> = deep.iter().filter(|d| (d.2 >= 0.75) == winter).map(|d| d.1).collect();
        v.sort_by(f64::total_cmp);
        [v[v.len() / 2], v[v.len() * 99 / 100]]
    };
    let _ = writeln!(out, "Lows alive {:.1}; the north's deepest at a moment, hPa under its belt's: in winter {:.0?} (the middle one, one in a hundred), else {:.0?}", deep.iter().map(|d| d.0 as f64).sum::<f64>() / deep.len() as f64, of(true), of(false));
}

/// How often the rarest skies of the two layers it rains from come over open sea, of how often they should: 1 where the cut by the climate is right; how high their fields reach there.
pub fn rarest(w: &Whole, out: &mut String) {
    const SHARES: [f64; 6] = [0.2, 0.1, 0.05, 0.02, 0.01, 0.004];
    let _ = writeln!(out, "\nThe rarest skies (of the hours 20, 10, 5, 2, 1 and 0.4 % should have): how often they come, 1 as they should; the field's own at those shares");
    for lat in [55.0, 45.0, 35.0, 25.0, 15.0, 5.0, -15.0, -35.0] {
        let all = spread(1200, |m| {
            let mut room = Room::new();
            w.at(FROM + m as f64 * 61.3, &mut room);
            let mut s = world::weatherRule::one::State::new(&w.world, &room.told);
            (0..24)
                .map(|k| way(lat * RAD, (k as f64 * 15.0 + m as f64 * 7.3) * RAD))
                .filter(|d| w.table.land_at(*d) < 0.5)
                .map(|d| {
                    let f = s.weatherFields(base::num::V3::from(d.map(|c| c as f32)), 0.0);
                    [[s.even_(f.y, 1), f.y], [s.even_(f.w, 3), f.w]]
                })
                .collect::<Vec<_>>()
        })
        .concat();
        for (layer, name) in ["middle", "towers"].iter().enumerate() {
            let mut fields: Vec<f32> = all.iter().map(|v| v[layer][1]).collect();
            fields.sort_by(f32::total_cmp);
            let come = SHARES.map(|q| format!("{:5.2}", share(all.iter().map(|v| f64::from(v[layer][0]) > 1.0 - q)) / q));
            let at = SHARES.map(|q| format!("{:6.3}", fields[((1.0 - q) * fields.len() as f64) as usize]));
            let _ = writeln!(out, "{lat:5.0} {name}{} |{}", come.concat(), at.concat());
        }
    }
}

/// Its whole map, 1440 by 720: all its cloud as the eye would have it from over it; `mean`: over years, or at one moment.
pub fn pictures(w: &Whole, png: impl Fn(&str, (usize, usize), &[u8])) {
    const W: usize = 1200;
    let ground = |d: V3| {
        let c = cell_of(d, w.table.size);
        let rain = w.table.rain[c].iter().sum::<f32>() / MOMENTS as f32;
        if w.table.land[c] < 0.5 { [18.0, 40.0, 78.0] } else { [130.0 - 70.0 * f64::from(rain.min(1.0)), 110.0 - 25.0 * f64::from(rain.min(1.0)), 74.0 - 26.0 * f64::from(rain.min(1.0))] }
    };
    for (name, days) in [("now-july", 0.0), ("now-july-2", 2.0), ("now-january", 183.0), ("now-january-2", 185.0)] {
        // (From the first July on.)
        let clock = &w.made.tracks.clock;
        let first = FROM + (0.29 - clock.phase_at(FROM)).rem_euclid(1.0) * YEAR;
        let rows = spread(W / 2, |y| {
            let mut room = Room::new();
            w.at(first + days * 24.0 + 12.0, &mut room);
            (0..W)
                .flat_map(|x| {
                    let d = way((90.0 - (y as f64 + 0.5) * 360.0 / W as f64) * RAD, ((x as f64 + 0.5) * 360.0 / W as f64 - 180.0) * RAD);
                    let o = w.over(&room, d);
                    let mut c = ground(d);
                    let mut lay = |how: f32, white: [f64; 3], much: f64| c.iter_mut().zip(white).for_each(|(c, w)| *c += (w - *c) * f64::from(how) * much);
                    lay(o.low, [214.0, 220.0, 228.0], 0.85);
                    lay(o.middle, [228.0, 232.0, 238.0], 0.95);
                    lay(o.high, [236.0, 240.0, 246.0], 0.55);
                    lay(o.tower, [252.0; 3], 1.0);
                    c.map(|v| v as u8)
                })
                .collect::<Vec<u8>>()
        });
        png(name, (W, W / 2), &rows.concat());
    }
    // (Its cloud's mean over years: a ramp from dark to white, 0 to 1.)
    const M: usize = 360;
    let sums = spread(300, |m| {
        let mut room = Room::new();
        w.at(FROM + m as f64 * 233.7, &mut room);
        (0..M * M / 2)
            .map(|k| hides(&w.over(&room, way((90.0 - ((k / M) as f64 + 0.5) * 360.0 / M as f64) * RAD, (((k % M) as f64 + 0.5) * 360.0 / M as f64 - 180.0) * RAD))))
            .collect::<Vec<f64>>()
    });
    let mean: Vec<u8> = (0..M * M / 2)
        .flat_map(|k| {
            let v = sums.iter().map(|s| s[k]).sum::<f64>() / sums.len() as f64;
            let land = w.table.land_at(way((90.0 - ((k / M) as f64 + 0.5) * 360.0 / M as f64) * RAD, (((k % M) as f64 + 0.5) * 360.0 / M as f64 - 180.0) * RAD));
            let c = 255.0 * v;
            [c, c - if land > 0.5 { 25.0 } else { 0.0 }, c].map(|c| c.clamp(0.0, 255.0) as u8)
        })
        .collect();
    png("cloud-mean", (M, M / 2), &mean);
}
