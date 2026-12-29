//! Whether worlds' land is graded to its rivers, measured on their maps (docs/rust-plan/25-erosion/03-the-steps.md, ER0). No game, no card; nothing written.
//!   graded <threads> <seed>...      (WHERE=1: and where to look)
//! For each world, then for the middle one of all of them: how far its rivers' beds lie under their land, by what they drain; how high its land stands by
//! how far it is from the sea and from a great river; its rock's accounts and its deltas beside what their rivers bring; its glaciers' valleys and how much
//! of them lies under the snow line of its ice age; its canyons.
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::error::Error;
use std::sync::Arc;

use base::jobs::Pool;
use world::map::crew::Crew;
use world::map::shapes::{COVERS, LAID, MouthKind};
use world::map::stands::ice_cap;
use world::map::valleys::{SEA_ROSE, fall_of, relief_of};
use world::map::ways::Grid;
use world::other_world::lat_lon_on_planet;
use world::worlds::{Facts, Mapped, Which};

/// What a river drains, km²: a class ends at each, the last goes on.
const DRAINS: [f64; 3] = [1e3, 1e4, 1e5];
/// How far, km: the same.
const FAR: [f64; 5] = [100.0, 200.0, 300.0, 500.0, 1000.0];
/// Land no more mountainous than this is quiet.
const QUIET: f32 = 0.15;
/// How mountainous hills, low ranges and high ones are at the least.
const RANGES: [f64; 3] = [0.15, 0.4, 0.7];

fn class(of: f64, ends: &[f64]) -> usize {
    ends.iter().position(|e| of < *e).unwrap_or(ends.len())
}
/// The value so far up a list, 0 to 1; none: not a number.
fn at(of: &mut [f64], share: f64) -> f64 {
    of.sort_by(f64::total_cmp);
    if of.is_empty() { f64::NAN } else { of[((of.len() - 1) as f64 * share).round() as usize] }
}

/// A world's figures, each under its name, in the order they are told.
type Told = Vec<(String, f64)>;

struct World {
    m: Mapped,
    grid: Grid,
}
impl World {
    fn km(&self, a: usize, b: usize) -> f64 {
        self.grid.angle(a, b) * self.m.map.radius_km
    }
    fn land(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.grid.len()).filter(|c| !self.m.plan.water.is_ocean(*c))
    }
    fn mountains(&self, c: usize) -> f32 {
        self.m.map.cells[4 * c + 3]
    }
    /// How far each cell is from the nearest of some, km, from cell to cell.
    fn away(&self, from: impl Fn(usize) -> bool) -> Vec<f64> {
        let mut far = vec![f64::INFINITY; self.grid.len()];
        let mut next = BinaryHeap::new();
        for c in (0..far.len()).filter(|c| from(*c)) {
            far[c] = 0.0;
            next.push(Reverse((0_u64, c)));
        }
        let around = self.grid.neighbours.len() / far.len();
        while let Some(Reverse((metres, c))) = next.pop() {
            if metres as f64 > far[c] * 1000.0 + 1.0 {
                continue;
            }
            for d in self.grid.neighbours[c * around..(c + 1) * around].iter().filter_map(|d| usize::try_from(*d).ok()) {
                let to = far[c] + self.km(c, d);
                if to < far[d] {
                    far[d] = to;
                    next.push(Reverse(((to * 1000.0) as u64, d)));
                }
            }
        }
        far
    }

    /// (a) How far beds lie under their land, m, and how many as far as they are let.
    fn beds(&self, told: &mut Told) {
        let (w, v, marks, settled) = (&self.m.plan.water, &self.m.plan.valleys, &self.m.plan.marks, &self.m.plan.settled);
        let mut under = vec![Vec::new(); DRAINS.len() + 1];
        let mut most = vec![0.0; DRAINS.len() + 1];
        // (How far a bed stands over its river's falling line from its mouth up, `fall_of`: what makes its valley a trench across land that never came down.)
        let mut line = vec![0.0; self.grid.len()];
        let mut over = Vec::new();
        for c in w.order.iter().map(|c| *c as usize).filter(|c| !w.is_ocean(*c)) {
            let drains = f64::from(w.drains[c]).max(1.0) * 1e6;
            let long = w.next(c).map_or(0.0, |d| 1000.0 * self.km(c, d));
            let base = w.next(c).map_or(0.0, |d| line[d]);
            line[c] = w.lake_of(c).map_or(base + fall_of(f64::from(self.mountains(c)), self.m.plan.ground.land.young, drains) * long, |l| l.level);
            if v.runs(c) && marks.canyon[c] == 0 && w.lake_of(c).is_none() && drains > DRAINS[2] * 1e6 {
                over.push(f64::from(v.bed[c]) - line[c]);
            }
        }
        for (share, name) in [(0.5, "the middle one"), (0.75, "one in four more than"), (0.9, "one in ten more than")] {
            told.push((format!("(a) over: bed over its river's line, {name}, m"), at(&mut over, share)));
        }
        // (Not a canyon's, let down farther; nor across a lake's plain, laid level with it.)
        for c in self.land().filter(|c| v.runs(*c) && marks.canyon[*c] == 0 && w.lake_of(*c).is_none_or(|l| l.frozen)) {
            let k = class(f64::from(w.drains[c]), &DRAINS);
            let down = f64::from(settled[c]) - f64::from(v.bed[c]);
            under[k].push(down);
            most[k] += f64::from(u8::from(down > 0.99 * relief_of(f64::from(self.mountains(c))) / 2.0));
        }
        for (k, name) in ["under 1,000 km²", "to 10,000", "to 100,000", "over"].into_iter().enumerate() {
            let many = under[k].len() as f64;
            told.push((format!("(a) rivers draining {name}: cells"), many));
            told.push((format!("(a) {name}: bed under its land, the middle one, m"), at(&mut under[k], 0.5)));
            told.push((format!("(a) {name}: one in ten more than, m"), at(&mut under[k], 0.9)));
            told.push((format!("(a) {name}: as deep as let, %"), 100.0 * most[k] / many));
        }
    }
    /// (b) How high the land stands, m, by how far it is.
    fn heights(&self, told: &mut Told) {
        let (w, settled) = (&self.m.plan.water, &self.m.plan.settled);
        let sea = self.away(|c| w.is_ocean(c));
        let great = self.away(|c| !w.is_ocean(c) && self.m.plan.valleys.runs(c) && f64::from(w.drains[c]) > DRAINS[2]);
        for (from, name) in [(&sea, "the sea"), (&great, "a great river")] {
            for quiet in [false, true] {
                let mut high = vec![Vec::new(); FAR.len() + 1];
                for c in self.land().filter(|c| from[*c].is_finite() && (!quiet || self.mountains(*c) < QUIET)) {
                    high[class(from[c], &FAR)].push(f64::from(settled[c]));
                }
                for (k, of) in high.iter_mut().enumerate() {
                    let to = FAR.get(k).map_or("on".to_string(), |f| format!("{f}"));
                    told.push((format!("(b) {}land, {} to {to} km from {name}: m", if quiet { "quiet " } else { "" }, if k == 0 { 0.0 } else { FAR[k - 1] }), at(of, 0.5)));
                }
            }
        }
    }
    /// (b) How high its mountainous land stands, m, the middle one and one in ten more than, and how far of that it came down.
    fn ranges(&self, told: &mut Told) {
        let p = &self.m.plan;
        for (k, name) in ["quiet land", "hills", "low ranges", "high ranges"].into_iter().enumerate() {
            let of = |c: &usize| class(f64::from(self.mountains(*c)), &RANGES) == k;
            let mut high: Vec<f64> = self.land().filter(of).map(|c| f64::from(p.settled[c])).collect();
            let mut was: Vec<f64> = self.land().filter(of).map(|c| f64::from(p.settled[c] + p.lowered[c])).collect();
            told.push((format!("(b) {name}: m"), at(&mut high, 0.5)));
            told.push((format!("(b) {name}, before it came down: m"), at(&mut was, 0.5)));
            told.push((format!("(b) {name}, one in ten more than: m"), at(&mut high, 0.9)));
            told.push((format!("(b) {name}, before, one in ten more than: m"), at(&mut was, 0.9)));
        }
    }
    /// (c) The rock, km³ a year; the deltas beside what their rivers bring.
    fn rock(&self, told: &mut Told) {
        let w = &self.m.plan.water;
        let silt = |c: usize| f64::from(w.silt[c]);
        let mut own: Vec<f64> = (0..self.grid.len()).map(silt).collect();
        for c in self.land() {
            if let Some(d) = w.next(c) {
                own[d] -= silt(c);
            }
        }
        let sums = |keep: fn(f64) -> f64| self.land().fold(0.0, |s, c| s + keep(own[c]));
        told.push(("(c) rock worn, km³ a year".into(), sums(|v| v.max(0.0))));
        told.push(("(c) kept by lakes on the way".into(), sums(|v| (-v).max(0.0))));
        told.push(("(c) brought to the sea".into(), self.land().filter(|c| w.next(*c).is_none() && w.into[*c] >= 0).fold(0.0, |s, c| s + silt(c))));
        let mouths = &self.m.plan.shapes.mouths;
        let mut beside: Vec<f64> = mouths
            .iter()
            .filter_map(|m| {
                let round = match m.kind {
                    MouthKind::Wave => COVERS[0],
                    MouthKind::River => COVERS[1],
                    _ => return None,
                };
                let built = (silt(m.cell as usize) * SEA_ROSE / LAID / round).sqrt() * 1000.0;
                (built > 0.0).then_some(m.radius / built)
            })
            .collect();
        told.push(("(c) deltas".into(), beside.len() as f64));
        for (share, name) in [(0.1, "one in ten under"), (0.5, "the middle one"), (0.9, "one in ten over")] {
            told.push((format!("(c) a delta's reach against what its load would build, {name}"), at(&mut beside, share)));
        }
    }
    /// (c) How far its deltas reach, km, its fans too, and how fast their basins wear, mm a year.
    fn laid(&self, told: &mut Told) {
        let (w, s) = (&self.m.plan.water, &self.m.plan.shapes);
        let mut deltas: Vec<f64> = s.mouths.iter().filter(|m| matches!(m.kind, MouthKind::Wave | MouthKind::River)).map(|m| m.radius / 1000.0).collect();
        let mut fans: Vec<f64> = s.fans.iter().map(|f| f.radius / 1000.0).collect();
        let mut wears: Vec<f64> = s.fans.iter().map(|f| 1e6 * f64::from(w.silt[f.cell as usize]) / f64::from(w.drains[f.cell as usize]).max(1.0)).collect();
        told.push(("(c) mouths of every kind".into(), s.mouths.len() as f64));
        told.push(("(c) fans".into(), s.fans.len() as f64));
        for (of, name) in [(&mut deltas, "a delta's reach, km"), (&mut fans, "a fan's reach, km"), (&mut wears, "a fan's basin wears, mm a year")] {
            for (share, which) in [(0.1, "one in ten under"), (0.5, "the middle one"), (0.9, "one in ten over")] {
                told.push((format!("(c) {name}, {which}"), at(of, share)));
            }
        }
    }
    /// (d) Its glaciers' valleys, km, and how many of those lie under its ice age's snow line.
    fn ice(&self, told: &mut Told) {
        let (plan, v) = (&self.m.plan, &self.m.plan.valleys);
        let (mut all, mut under, mut below, mut wide) = (0.0, 0.0, 0.0, Vec::new());
        for c in self.land().filter(|c| v.glacial[*c] == 1 && v.runs(*c)) {
            let long = plan.water.next(c).map_or(0.0, |d| self.km(c, d));
            let latitude = self.grid.ways[c][1].clamp(-1.0, 1.0).asin().to_degrees();
            let summer = f64::from(plan.summers[((latitude + 90.0) * 10.0).round() as usize]);
            // (`ice_cap` stands 300 m over that line.)
            let line = ice_cap(&plan.history, plan.ground.land.lapse, summer) - 300.0;
            all += long;
            under += if f64::from(v.bed[c]) < line { long } else { 0.0 };
            below += if v.bed[c].max(0.0) < v.ice[c][1] { long } else { 0.0 };
            wide.push(2.0 * f64::from(v.trough[c]));
        }
        told.push(("(d) glaciers' valleys, km".into(), all));
        told.push(("(d) of them, their bed under the ice age's snow line, %".into(), 100.0 * under / all));
        told.push(("(d) of them, lower than its tongues came, %".into(), 100.0 * below / all));
        for (share, name) in [(0.1, "one in ten under"), (0.5, "the middle one"), (0.9, "one in ten over")] {
            told.push((format!("(d) a trough from wall to wall, m, {name}"), at(&mut wide, share)));
        }
    }
    /// (f) Its canyons.
    fn canyons(&self, told: &mut Told) {
        let (v, marks, settled) = (&self.m.plan.valleys, &self.m.plan.marks, &self.m.plan.settled);
        let mut deep: Vec<f64> = self.land().filter(|c| marks.canyon[*c] != 0 && v.runs(*c)).map(|c| f64::from(settled[c]) - f64::from(v.bed[c])).collect();
        told.push(("(f) canyons".into(), f64::from(marks.canyons)));
        told.push(("(f) their cells".into(), deep.len() as f64));
        for (share, name) in [(0.0, "the least deep"), (0.5, "the middle one"), (1.0, "the deepest")] {
            told.push((format!("(f) {name}, m"), at(&mut deep, share)));
        }
    }
    /// Where its great rivers' land came down the most, and where most of what came down lies: to be looked at (`WHERE=1`).
    fn sites(&self, seed: u32) {
        let (w, p) = (&self.m.plan.water, &self.m.plan);
        let at = |d: [f64; 3]| lat_lon_on_planet(seed, d).map(f64::to_degrees);
        let great = |c: &usize| p.valleys.runs(*c) && f64::from(w.drains[*c]) > DRAINS[2] && w.lake_of(*c).is_none() && w.flow[*c] > 800.0;
        let mut all: Vec<usize> = self.land().filter(great).collect();
        all.sort_by(|a, b| p.lowered[*b].total_cmp(&p.lowered[*a]));
        for c in all.into_iter().take(12) {
            let ([lat, lon], bed) = (at(self.grid.ways[c]), p.valleys.bed[c]);
            eprintln!("{seed} river {lat:.4} {lon:.4} down {} m, land {} m, bed {bed:.0} m, flow {:.0}, mountains {:.2}, runoff {:.2}", p.lowered[c], w.ground[c], w.flow[c], self.mountains(c), w.runoff[c]);
        }
        let mut sum = [0.0; 3];
        self.land().for_each(|c| (0..3).for_each(|k| sum[k] += self.grid.ways[c][k] * f64::from(p.lowered[c])));
        let long = sum.iter().map(|v| v * v).sum::<f64>().sqrt();
        let [lat, lon] = at(sum.map(|v| v / long));
        eprintln!("{seed} most {lat:.4} {lon:.4}");
        // (Its widest troughs in high mountains; and mountains' rivers under where its ice came to, whose valleys are their own.)
        let ice = &p.valleys.ice;
        let bed = |c: usize| p.valleys.bed[c];
        let high = |c: &usize| p.valleys.runs(*c) && self.mountains(*c) > 0.5 && w.lake_of(*c).is_none();
        let mut iced: Vec<usize> = self.land().filter(|c| high(c) && p.valleys.trough[*c] > 0.0).collect();
        iced.sort_by(|a, b| (p.valleys.trough[*b] * self.mountains(*b)).total_cmp(&(p.valleys.trough[*a] * self.mountains(*a))));
        let mut bare: Vec<usize> = self.land().filter(|c| high(c) && ice[*c][0] < 1e5 && w.ground[*c] > ice[*c][0] && bed(*c) + 100.0 < ice[*c][1]).collect();
        bare.sort_by(|a, b| self.mountains(*b).total_cmp(&self.mountains(*a)));
        for (kind, c) in iced.into_iter().take(8).map(|c| ("trough", c)).chain(bare.into_iter().take(8).map(|c| ("no trough", c))) {
            let ([lat, lon], v) = (at(self.grid.ways[c]), &p.valleys);
            eprintln!("{seed} {kind} {lat:.4} {lon:.4} half {:.0} m, bed {:.0} m, land {} m, ice over {:.0} and down to {:.0} m, mountains {:.2}, flow {:.0}", v.trough[c], bed(c), w.ground[c], ice[c][0], ice[c][1], self.mountains(c), w.flow[c]);
        }
        for m in &p.shapes.mouths {
            let ([lat, lon], load) = (at(self.grid.ways[m.cell as usize]), w.silt[m.cell as usize]);
            eprintln!("{seed} mouth {:?} {lat:.4} {lon:.4} reaches {:.0} km, flow {:.0}, brings {load:.4} km³ a year", m.kind, m.radius / 1000.0, m.flow);
        }
    }
    fn told(&self) -> Told {
        let mut told = Told::new();
        self.beds(&mut told);
        self.heights(&mut told);
        self.ranges(&mut told);
        self.rock(&mut told);
        self.laid(&mut told);
        self.ice(&mut told);
        self.canyons(&mut told);
        told
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let [threads, seeds @ ..] = &all[..] else { return Err("how many threads, then worlds: see the top of rust/world/examples/graded.rs".into()) };
    let pool = Pool::new(threads.parse()?);
    let mut each = Vec::new();
    for seed in seeds {
        let facts = Facts::new(Which::gate(seed.parse()?)).ok_or_else(|| format!("no world {seed}"))?;
        let m = Mapped::new(Arc::new(facts), Crew(Some(&pool)));
        let grid = Grid::new(m.map.size, Crew(Some(&pool)));
        let w = World { m, grid };
        if std::env::var_os("WHERE").is_some() {
            w.sites(seed.parse()?);
        }
        each.push(w.told());
    }
    println!("what\tthe middle world\tleast\tmost\t{}", seeds.join("\t"));
    for k in 0..each.first().map_or(0, Vec::len) {
        let row: Vec<f64> = each.iter().map(|t| t[k].1).collect();
        let mut known: Vec<f64> = row.iter().copied().filter(|v| v.is_finite()).collect();
        let tell = |v: f64| if !v.is_finite() { "-".to_string() } else if v.abs() < 20.0 { format!("{v:.2}") } else { format!("{v:.0}") };
        let among = [0.5, 0.0, 1.0].map(|s| tell(at(&mut known, s)));
        println!("{}\t{}\t{}", each[0][k].0, among.join("\t"), row.iter().map(|v| tell(*v)).collect::<Vec<_>>().join("\t"));
    }
    Ok(())
}
