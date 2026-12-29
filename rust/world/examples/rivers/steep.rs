//! Where a world's rivers run steep (docs/rust-plan/24, RW5): how much of them is as steep as each kind of bed asks, and the widest of each kind, to look at.
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use world::map::ways::{V3, cross, face_way, unit};
use world::other_world::{lat_lon_on_planet, way_on_planet};
use world::worlds::{Placed, Runs};

use crate::walk::{Walker, moved};

/// The kinds of bed by how steep they are, m a km: where each begins.
const KINDS: [(f32, &str); 6] = [(0.0, "pools and fords"), (15.0, "plain beds"), (30.0, "steps and pools"), (65.0, "cascades"), (150.0, "steep cascades"), (400.0, "falls")];
/// How far round a place it is looked for, each way, and how far apart, m; how near one lies to be counted there, m.
const ROUND: f64 = 9000.0;
const APART: f64 = 300.0;
const NEAR: f32 = 150.0;
/// Of those counted, one in so many has the land on both its sides measured, so far off its banks, m: a stream whose lower side lies well under its water stands on a bank of its own.
const SIDED: usize = 6;
const OFF: [f64; 2] = [30.0, 60.0];

pub struct Found {
    pub at: V3,
    pub down: f64,
    runs: Runs,
    high: f64,
}
impl Found {
    /// Half as wide as it is, m.
    #[allow(dead_code, reason = "the tests have this file too, and not its troughs")]
    pub fn half(&self) -> f64 {
        f64::from(self.runs.half)
    }
}
/// Two ways along the ground at `c`: some way, and square to it.
fn ways_at(c: V3) -> [V3; 2] {
    let u = unit(cross(c, if c[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
    [u, cross(c, u)]
}
fn round_at(c: V3, turn: f64, far: f64, radius: f64) -> V3 {
    let [u, v] = ways_at(c);
    moved(c, core::array::from_fn(|i| turn.cos() * u[i] + turn.sin() * v[i]), [far, 0.0], radius)
}
/// The middle of the river nearest `c`, and which way it goes down there (degrees from north, round by east).
pub fn middle_of(w: &mut Walker, seed: u32, c: V3) -> Option<Found> {
    let mut at = c;
    let mut runs = w.runs(at)?;
    let which = runs.which;
    let mut by = f64::from(runs.off.abs());
    while by > 0.2 && runs.off.abs() > 0.1 * runs.half {
        for k in 0..12 {
            let to = round_at(at, f64::from(k) * std::f64::consts::TAU / 12.0, by, w.radius);
            if let Some(r) = w.runs(to).filter(|r| r.which == which && r.off.abs() < runs.off.abs()) {
                (at, runs) = (to, r);
            }
        }
        by *= 0.6;
    }
    let (long, radius) = (30.0, w.radius);
    let to = (0..48)
        .map(|k| round_at(at, f64::from(k) * std::f64::consts::TAU / 48.0, long, radius))
        .filter_map(|to| w.runs(to).filter(|r| r.which == which && r.far < runs.far).map(|r| (r.off.abs(), to)))
        .min_by(|a, b| a.0.total_cmp(&b.0))?
        .1;
    let [a, b] = [at, to].map(|v| lat_lon_on_planet(seed, v));
    let down = ((b[1] - a[1]) * a[0].cos()).atan2(b[0] - a[0]).to_degrees().rem_euclid(360.0);
    let high = w.top(at) - w.top(to);
    (runs.off.abs() < runs.half).then_some(Found { at, down, runs, high })
}

/// Two places so far off its middle, m, one on each side.
fn sides_of(seed: u32, f: &Found, off: f64, radius: f64) -> [V3; 2] {
    let ([lat, lon], turn) = (lat_lon_on_planet(seed, f.at), f.down.to_radians());
    [off, -off].map(|s| way_on_planet(seed, (lat - s * turn.sin() / radius).to_degrees(), (lon + s * turn.cos() / radius / lat.cos()).to_degrees()))
}

/// Rivers of so many of a world's mountain places: how many places as steep as each kind; the widest of each; the land at both sides of some of them (`OFF`): how far the lower one stands
/// over the water, m, and where; how its water leans there from bank to bank, m a m, and how much lower its middle is than both sides, by how steep it falls (m/m).
#[derive(Default)]
pub struct Counted {
    places: usize,
    counts: [usize; KINDS.len()],
    found: Vec<(usize, Found)>,
    pub lower: Vec<([f64; 2], V3)>,
    pub leans: Vec<([f64; 3], V3)>,
}
fn kind(fall: f32) -> usize {
    KINDS.iter().rposition(|k| 1000.0 * fall >= k.0).unwrap_or(0)
}
pub fn counted(p: &Placed, seed: u32, threads: usize, many: usize) -> Counted {
    let (map, size) = (&p.mapped.map, p.mapped.map.size);
    let at = |k: usize| (k as f64 + 0.5) / size as f64;
    let mut starts: Vec<V3> = (0..6 * size * size)
        .filter(|c| (20.0..4000.0).contains(&map.cells[4 * c]) && map.cells[4 * c + 3] > 0.35 && map.water[4 * c + 2] > 0.7)
        .map(|c| face_way(c / size / size, at(c % size), at(c / size % size)))
        .collect();
    starts.retain(|w| lat_lon_on_planet(seed, *w)[0].to_degrees().abs() < 40.0);
    let starts: Vec<V3> = starts.iter().step_by((starts.len() / many).max(1)).copied().collect();
    let (next, all) = (AtomicUsize::new(0), Mutex::new(Counted { places: starts.len(), ..Counted::default() }));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let mut w = Walker::of(p);
                while let Some(start) = starts.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let (mut counts, mut lower, mut leans) = ([0; KINDS.len()], Vec::new(), Vec::new());
                    let mut best: Vec<Option<(f32, V3)>> = vec![None; KINDS.len()];
                    let n = (ROUND / APART) as i32;
                    let [u, _] = ways_at(*start);
                    for (i, j) in (-n..=n).flat_map(|i| (-n..=n).map(move |j| (i, j))) {
                        let c = moved(*start, u, [f64::from(i) * APART, f64::from(j) * APART], w.radius);
                        let Some(r) = w.runs(c).filter(|r| r.off.abs() - r.half < NEAR && r.half > 0.5) else { continue };
                        let k = kind(r.fall);
                        counts[k] += 1;
                        if counts.iter().sum::<usize>() % SIDED == 0
                            && let Some(f) = middle_of(&mut w, seed, c)
                        {
                            let level = w.top(f.at);
                            let least = OFF.map(|off| {
                                let [a, b] = sides_of(seed, &f, off + 1.3 * f64::from(f.runs.half), w.radius).map(|q| w.top(q) - level);
                                a.min(b)
                            });
                            lower.push((least, f.at));
                            let in_ = 0.6 * f64::from(f.runs.half);
                            let [a, b] = sides_of(seed, &f, in_, w.radius).map(|q| w.top(q) - level);
                            leans.push(([(a - b).abs() / (2.0 * in_), (a + b) / (2.0 * in_), f64::from(f.runs.fall)], f.at));
                        }
                        if best[k].is_none_or(|b| r.half > b.0) {
                            best[k] = Some((r.half, c));
                        }
                    }
                    let found: Vec<_> = best.into_iter().enumerate().filter_map(|(k, b)| Some((k, middle_of(&mut w, seed, b?.1)?))).collect();
                    let mut all = all.lock().unwrap_or_else(|e| e.into_inner());
                    all.counts.iter_mut().zip(counts).for_each(|(a, c)| *a += c);
                    all.found.extend(found);
                    all.lower.extend(lower);
                    all.leans.extend(leans);
                }
            });
        }
    });
    all.into_inner().unwrap_or_default()
}

/// Brooks and rivers of its warm open land (some rain, no wood), to stand a test or a picture by: their middles, which way each runs, so many of each.
pub fn open_told(p: &Placed, seed: u32, name: fn(u32, V3) -> String) {
    /// Told so many of each; what each is: half as wide, m, how steep, m a m.
    const TOLD: usize = 8;
    const ASKED: [(&str, [f32; 2], [f32; 2]); 2] = [("brooks", [2.0, 3.2], [0.018, 0.035]), ("rivers", [12.0, 25.0], [0.0, 0.008])];
    let (map, size) = (&p.mapped.map, p.mapped.map.size);
    let at = |k: usize| (k as f64 + 0.5) / size as f64;
    let open = |c: usize| (20.0..2500.0).contains(&map.cells[4 * c]) && map.cells[4 * c + 1] > 20.0 && (0.45..0.9).contains(&map.cells[4 * c + 2]) && map.water[4 * c + 2] > 0.3;
    let mut w = Walker::of(p);
    let mut found = [0; ASKED.len()];
    for c in (0..6 * size * size).filter(|c| open(*c)) {
        let start = face_way(c / size / size, at(c % size), at(c / size % size));
        let ([u, _], mut here) = (ways_at(start), [false; ASKED.len()]);
        for (i, j) in (-30..=30).flat_map(|i| (-30..=30).map(move |j| (i, j))) {
            let to = moved(start, u, [f64::from(i) * APART, f64::from(j) * APART], w.radius);
            let Some(r) = w.runs(to).filter(|r| r.off.abs() - r.half < NEAR) else { continue };
            for (k, (what, half, fall)) in ASKED.iter().enumerate() {
                // (One of each a cell of the map.)
                if here[k] || found[k] >= TOLD || !(half[0]..half[1]).contains(&r.half) || !(fall[0]..fall[1]).contains(&r.fall) {
                    continue;
                }
                let Some(f) = middle_of(&mut w, seed, to).filter(|f| (half[0]..half[1]).contains(&f.runs.half) && (fall[0]..fall[1]).contains(&f.runs.fall)) else { continue };
                (here[k], found[k]) = (true, found[k] + 1);
                println!("{what}: {}, half as wide {:.1} m, {:.0} m a km, {:.1} m a second, down it {:.0}", name(seed, f.at), f.runs.half, 1000.0 * f.runs.fall, f.runs.speed, f.down);
            }
        }
        if found.iter().all(|n| *n >= TOLD) {
            break;
        }
    }
}

pub fn told(p: &Placed, seed: u32, threads: usize, many: usize, name: fn(u32, V3) -> String) {
    let Counted { places, counts, mut found, lower, mut leans } = counted(p, seed, threads, many);
    for (k, off) in OFF.iter().enumerate() {
        let under = |by: f64| 100.0 * lower.iter().filter(|l| l.0[k] < -by).count() as f64 / lower.len().max(1) as f64;
        println!(
            "the lower side {off} m off, {} places: under the water by over 1 m {:.1} %, 5 m {:.1} %, 20 m {:.1} %, 50 m {:.1} %",
            lower.len(),
            under(1.0),
            under(5.0),
            under(20.0),
            under(50.0)
        );
    }
    let mut worst: Vec<_> = lower.iter().collect();
    worst.sort_by(|a, b| a.0[1].total_cmp(&b.0[1]));
    for (l, at) in worst.iter().take(8) {
        println!("  {:.0} and {:.0} m under it at {}", -l[0], -l[1], name(seed, *at));
    }
    leans.retain(|l| l.0[2] > 0.02);
    for (k, what) in ["leans from bank to bank", "is hollow in its middle"].iter().enumerate() {
        leans.sort_by(|a, b| b.0[k].total_cmp(&a.0[k]));
        let at = |q: f64| leans.get((q * leans.len() as f64) as usize).map_or(f64::NAN, |l| l.0[k]);
        println!("the water of {} steep ones {what} by {:.3} m a m, {:.3} for one in ten, {:.3} for one in a hundred; the most:", leans.len(), at(0.5), at(0.1), at(0.01));
        for (l, at) in leans.iter().take(6) {
            println!("  {:.2} at {}, falling {:.0} m a km", l[k], name(seed, *at), 1000.0 * l[2]);
        }
    }
    let whole = counts.iter().sum::<usize>().max(1);
    found.sort_by(|a, b| b.1.runs.half.total_cmp(&a.1.runs.half));
    println!("{places} mountain places, rivers by how steep they are:");
    for (k, (from, what)) in KINDS.iter().enumerate() {
        println!("  from {from:3.0} m a km, {what}: {:.1} %", 100.0 * counts[k] as f64 / whole as f64);
        for (_, f) in found.iter().filter(|f| f.0 == k && kind(f.1.runs.fall) == k).take(6) {
            println!(
                "      {}  down it {:3.0}: half as wide {:4.1} m, {:4.0} m a km, {:.1} m a second; its water {:.1} m lower 30 m on",
                name(seed, f.at),
                f.down,
                f.runs.half,
                1000.0 * f.runs.fall,
                f.runs.speed,
                f.high
            );
        }
    }
}

/// The land across a river and along it, from the place on it nearest `c`: how high its top is at each, m over the river's there.
pub fn across(p: &Placed, seed: u32, c: V3) -> Option<()> {
    let mut w = Walker::of(p);
    let f = middle_of(&mut w, seed, c)?;
    let (turn, radius) = (f.down.to_radians(), w.radius);
    let [lat, lon] = lat_lon_on_planet(seed, f.at);
    let to = |east: f64, north: f64| way_on_planet(seed, (lat + north / radius).to_degrees(), (lon + east / radius / lat.cos()).to_degrees());
    let level = w.top(f.at);
    println!("at {lat:.7}, {lon:.7}: {level:.1} m up, {:.0} m a km, half as wide {:.1} m, down it {:.0}", 1000.0 * f.runs.fall, f.runs.half, f.down);
    for along in [-400.0, -200.0, -100.0, -50.0, 0.0, 50.0, 100.0, 200.0, 400.0] {
        let line: Vec<String> = [-1000.0, -500.0, -300.0, -200.0, -100.0, -60.0, -40.0, -25.0, -15.0, 0.0, 15.0, 25.0, 40.0, 60.0, 100.0, 200.0, 300.0, 500.0, 1000.0]
            .iter()
            .map(|side: &f64| format!("{:5.0}", w.top(to(along * turn.sin() + side * turn.cos(), along * turn.cos() - side * turn.sin())) - level))
            .collect();
        println!("  {along:5.0} m down: {}", line.join(" "));
    }
    Some(())
}
