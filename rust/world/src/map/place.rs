use core::f64::consts::PI;

use base::stream::Stream;
use base::sums;
use rules::environment::{Biome, Environment, gate_temperature};
use rules::limits::{SurvivalProblem, gate_survival, survival};
use rules::system::StarSystem;
use serde::Serialize;

use super::GlobeMap;
use super::climate::past_noon;
use super::covers::{MapCovers, QuickBiome, There, game_biome, summer_dry};
use super::crew::Crew;
use super::own::{Carved, FLAT, Over, Own, Rings};
use super::rolling::{Drawn, grows};
use super::ways::{Grid, RAD, V3, around, aside, cross, dot, face_way, laid, long};

/// Which rule places the gates and turns them: one more each time any gate may stand or face otherwise by it, so that what was kept from before is told apart
/// (`desk`'s `resume.rs`).
pub const RULE: u32 = 5;
/// The steepest its region may be for its platform to sit on it, degrees.
pub const STEEPEST: f64 = 10.0;
/// How much likelier a place is where people could live unprotected, one by water, one in the light of a sun that never moves.
pub const KIND: f64 = 4.0;
pub const BY_WATER: f64 = 2.0;
pub const LIT: f64 = 4.0;
/// How far under its horizon that sun still lights a place, degrees.
const DOWN: f64 = 6.0;
/// A river the map shows, m³/s.
pub const RIVER: f64 = 1000.0;
/// So high over its sea at least, as it is drawn there, m.
const DRY: f64 = 2.0;
/// Tries at a place drawn within its cell before its cell's middle.
const TRIES: i32 = 8;
/// Its own ground judged on its finest level: so many of its tiles made at most, so many a cell before another is drawn, so many places tried round each
/// within so many m. So many rounds at most: a tiny moon may have fewer tiles than that to draw from, and no level ground on any.
pub struct Fine {
    pub tiles: usize,
    pub rounds: usize,
    pub per_cell: usize,
    pub tries: i32,
    pub within: f64,
}
/// Level ground near a place worth standing at: looked for so far round it, m, at so many places a side, so many of the gentlest tried, so far apart at least, m;
/// how much steeper one as far as that may be told than one there, degrees, and be tried after it.
struct Near {
    within: f64,
    across: usize,
    tries: usize,
    apart: f64,
    farther: f64,
}
const NEAR: Near = Near { within: 5_000.0, across: 32, tries: 40, apart: 300.0, farther: 0.5 };
/// The same among high land, by the ground alone (`level_within`), its steepness told by rise over run there; no steeper than so by its squares.
const AMONG: Near = Near { within: 2_400.0, across: 16, tries: 24, apart: 0.0, farther: 0.02 };
const GENTLE: f64 = 0.05;
pub const FINE: Fine = Fine { tiles: 12, rounds: 240, per_cell: 3, tries: 160, within: 8000.0 };

/// What a place is to the gate: its map there, its climate, its water (`GlobeMap`'s lists), whether it can stand there, how steep its own ground and its region
/// are, degrees, whether kind, by water, lit; how mountainous and how cut.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spot {
    pub at: [f32; 4],
    pub climate: [f32; 4],
    pub wet: [f32; 4],
    pub stands: bool,
    pub flat: f64,
    pub steep: f64,
    pub livable: bool,
    pub by_water: bool,
    pub lit: bool,
    pub belts: f64,
    pub rugged: f64,
}
impl Spot {
    /// Whether the gate can stand there.
    pub fn able(&self) -> bool {
        self.stands && self.flat <= FLAT && self.steep <= STEEPEST
    }
}

/// What its sky does to whoever stands on it anywhere: its gate's dangers but those of its warmth and its air there.
pub fn dangers_of(env: &Environment, system: &StarSystem) -> Vec<SurvivalProblem> {
    let own = survival(env, system.planet.gravity, Some(gate_temperature(env, Some(system.orbit.tilt))));
    gate_survival(env, system).into_iter().filter(|p| !own.contains(p)).collect()
}

/// Where on a planet its gate could stand: each cell's middle and what it is there, which it can stand on, how likely each is; whether it had to make do.
pub struct Places<'a> {
    map: &'a GlobeMap,
    env: &'a Environment,
    gravity: f64,
    /// Whether its sky kills whoever stands under it.
    deadly: bool,
    drawn: Drawn,
    own: Own,
    rings: Rings,
    pub ways: Vec<V3>,
    pub spots: Vec<Spot>,
    pub able: Vec<usize>,
    pub weights: Vec<f64>,
    pub make_do: bool,
}
/// Two ways along the ground.
fn tangents(d: V3) -> [V3; 2] {
    let a = cross(d, if d[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] });
    [norm(a), norm(cross(d, a))]
}
fn norm(v: V3) -> V3 {
    let l = long(v);
    v.map(|c| c / l)
}

impl<'a> Places<'a> {
    /// `gravity`: the Earth's 1; `dangers`: `dangers_of`; `carved`: how its land is.
    pub fn new(map: &'a GlobeMap, env: &'a Environment, gravity: f64, dangers: &[SurvivalProblem], carved: Carved, crew: Crew<'_>) -> Places<'a> {
        let grid = Grid::new(map.size, crew);
        let own = Own::new(map.radius_km, carved);
        let drawn = Drawn::new(map.radius_km, &own);
        let rings = Rings::new(&own, ridges_of(map), crew);
        let (able, weights) = (Vec::new(), Vec::new());
        let mut p = Places { map, env, gravity, deadly: !dangers.is_empty(), drawn, own, rings, ways: grid.ways, spots: Vec::new(), able, weights, make_do: false };
        let last = p.ways.len().saturating_sub(1);
        let eights = crew.fill(p.ways.len().div_ceil(8), |c| p.spots_of(&core::array::from_fn(|k| p.ways[(8 * c + k).min(last)])));
        p.spots = eights.into_iter().flatten().take(p.ways.len()).collect();
        p.able = (0..p.spots.len()).filter(|c| p.spots[*c].able()).collect();
        p.make_do = p.able.is_empty();
        if p.make_do {
            p.able = vec![p.least_bad()];
        }
        let any = p.able.iter().any(|c| p.spots[*c].livable);
        let size = map.size as f64;
        let of = |k: usize| (2.0 * (k as f64 + 0.5)) / size - 1.0;
        let likely = |c: &usize| {
            let (s, a, b) = (&p.spots[*c], of(c % map.size), of(c / map.size % map.size));
            let area = 1.0 / sums::pow(1.0 + a * a + b * b, 1.5);
            area * (if any && s.livable { KIND } else { 1.0 }) * (if s.by_water { BY_WATER } else { 1.0 }) * (if s.lit { 1.0 } else { 1.0 / LIT })
        };
        p.weights = p.able.iter().map(likely).collect();
        p
    }
    /// The gentlest dry land; none dry: its highest ground.
    fn least_bad(&self) -> usize {
        let dry = (0..self.spots.len()).filter(|c| self.spots[*c].stands).reduce(|best, c| if self.spots[c].flat < self.spots[best].flat { c } else { best });
        dry.unwrap_or_else(|| (0..self.spots.len()).fold(0, |best, c| if self.spots[c].at[0] > self.spots[best].at[0] { c } else { best }))
    }
    pub fn spot(&self, up: V3) -> Spot {
        self.spots_of(&[up; 8])[0]
    }
    /// Eight places at once: the land's rule is asked by eights.
    fn spots_of(&self, ups: &[V3; 8]) -> [Spot; 8] {
        let (map, radius_km) = (self.map, self.map.radius_km);
        let read = |up: V3, cells: &[f32]| -> [f32; 4] {
            let there = around(map.size, aside(up, radius_km));
            core::array::from_fn(|k| there.mix(|c| f64::from(cells[c * 4 + k])) as f32)
        };
        let at = ups.map(|up| read(up, &map.cells));
        let climate = ups.map(|up| read(up, &map.climate));
        let belts = at.map(|at| f64::from(at[3]) * ridges_of(map));
        let formed: [[f64; 3]; 8] = core::array::from_fn(|k| [f64::from(at[k][1]), f64::from(at[k][2]), f64::from(climate[k][1])]);
        let over = self.own.drawn(&belts, &formed, &at.map(|at| f64::from(at[0])), self.drawn.mid);
        core::array::from_fn(|k| self.judged(ups[k], at[k], climate[k], belts[k], &over[k]))
    }
    fn judged(&self, up: V3, at: [f32; 4], climate: [f32; 4], belts: f64, over: &Over) -> Spot {
        let rugged = over.rugged;
        let (map, radius_km) = (self.map, self.map.radius_km);
        let there = around(map.size, aside(up, radius_km));
        let wet: [f32; 4] = core::array::from_fn(|k| there.mix(|c| f64::from(map.wet[c * 4 + k])) as f32);
        let [above, warmth, _, _] = at.map(f64::from);
        // Dry as it is drawn there (its map, its rolling land, its own hills at the gate), out of a lake's water.
        let stands = above + over.adds + over.bumps * self.drawn.fine > DRY && wet[0] <= at[0];
        // Its region's slope: its own relief, its map's and its rolling land's.
        let mut tilt = self.drawn.tilt * over.rolls;
        let (grows, e) = (grows(above, self.drawn.mid, over.relief), 5.0 / radius_km);
        for t in tangents(up) {
            let near = around(map.size, aside([up[0] + t[0] * e, up[1] + t[1] * e, up[2] + t[2] * e], radius_km));
            let high = f64::from(near.mix(|c| f64::from(map.cells[c * 4])) as f32);
            tilt += (grows * (high - above).abs()) / (e * radius_km * 1000.0) / core::f64::consts::SQRT_2;
        }
        let [flat, steep] = self.rings.steep(belts, rugged, tilt);
        // By water: its sea or a lake next to it, or a river through it.
        let flow = sums::pow(10.0, f64::from(there.mix(|c| f64::from(map.water[c * 4 + 2])) as f32)) - 1.0;
        Spot {
            at,
            climate,
            wet,
            stands,
            flat,
            steep,
            livable: !self.deadly && survival(self.env, self.gravity, Some(warmth)).is_empty(),
            by_water: wet[0] > -1000.0 || flow >= RIVER,
            lit: map.sunward.is_none_or(|s| dot(up, s) >= -sums::sin(DOWN * RAD)),
            belts,
            rugged,
        }
    }
    fn cell(&self, random: &mut Stream, (weights, total): (&[f64], f64)) -> usize {
        let mut pick = random.share() * total;
        for (c, w) in self.able.iter().zip(weights) {
            pick -= w;
            if pick < 0.0 && *w > 0.0 {
                return *c;
            }
        }
        self.able.last().copied().unwrap_or(0)
    }
    /// A place within a cell, as likely anywhere in it.
    fn within(&self, c: usize, random: &mut Stream) -> V3 {
        let size = self.map.size;
        let s = ((c % size) as f64 + random.share()) / size as f64;
        face_way(c / size / size, s, ((c / size % size) as f64 + random.share()) / size as f64)
    }

    /// The gate's place drawn among them on its seed's own stream. `cold`: whether a place is off a live volcano's lava, its ash and its hot springs. With its
    /// finest level, its own ground judged there too, places tried round one drawn till one is flat enough; the gentlest found, if none is.
    pub fn draw(&self, seed: u32, cold: impl Fn(V3) -> bool, finest: Option<&mut dyn Finest>) -> Placed {
        self.draw_by(seed, &self.weights, |_| true, cold, finest)
    }
    /// The same among the covers `of` tells alone; none: it has none of them a gate can stand in.
    pub fn draw_in(&self, seed: u32, of: &dyn Fn(QuickBiome) -> bool, cold: impl Fn(V3) -> bool, finest: Option<&mut dyn Finest>) -> Option<Placed> {
        let in_it = |c: &usize| of(self.quick(&self.spots[*c]));
        let weights: Vec<f64> = self.able.iter().zip(&self.weights).map(|(c, w)| if in_it(c) { *w } else { 0.0 }).collect();
        (!self.make_do && weights.iter().any(|w| *w > 0.0)).then(|| self.draw_by(seed, &weights, |s| of(self.quick(s)), cold, finest)).filter(|p| of(p.quick))
    }
    fn draw_by(&self, seed: u32, weights: &[f64], of: impl Fn(&Spot) -> bool, cold: impl Fn(V3) -> bool, finest: Option<&mut dyn Finest>) -> Placed {
        let mut random = Stream::new(seed, 2030);
        let likely = (weights, weights.iter().fold(0.0, |s, w| s + w));
        let cell = self.cell(&mut random, likely);
        let good = |d: V3, s: &Spot| s.able() && of(s) && cold(d);
        let (mut up, mut here) = (self.ways[cell], self.spots[cell]);
        for _ in 0..TRIES {
            let d = self.within(cell, &mut random);
            let s = self.spot(d);
            if self.make_do || good(d, &s) {
                (up, here) = (d, s);
                break;
            }
        }
        let mut flat = here.flat;
        if let Some(finest) = finest.filter(|_| !self.make_do)
            && let Some(best) = self.finer(&mut random, (cell, likely), &good, finest)
        {
            (up, here, flat) = best;
        }
        self.placed(up, &here, flat, random.share() * 2.0 * PI)
    }
    fn finer(&self, random: &mut Stream, (mut cell, likely): (usize, (&[f64], f64)), good: &dyn Fn(V3, &Spot) -> bool, finest: &mut dyn Finest) -> Option<(V3, Spot, f64)> {
        let (mut best, before): (Option<(V3, Spot, f64)>, usize) = (None, finest.made());
        let mut round = 0;
        while round < FINE.rounds && finest.made() - before < FINE.tiles && best.is_none_or(|b| b.2 > FLAT) {
            if round > 0 && round % FINE.per_cell == 0 {
                cell = self.cell(random, likely);
            }
            round += 1;
            let base = self.within(cell, random);
            self.level_round(random, (base, FINE.within), good, finest, &mut best);
        }
        best
    }
    /// The gentlest ground found so near a place, m, if it is gentler than the best till then: places tried one after another till one is flat enough.
    fn level_round(&self, random: &mut Stream, (base, within): (V3, f64), good: &dyn Fn(V3, &Spot) -> bool, finest: &mut dyn Finest, best: &mut Option<(V3, Spot, f64)>) {
        let by = within / (self.map.radius_km * 1000.0);
        // (Its tile made: the places tried round it are read off it.)
        finest.tilt_at(base);
        let [e, north] = level(base);
        for _ in 0..FINE.tries {
            let (a, b) = ((2.0 * random.share() - 1.0) * by, (2.0 * random.share() - 1.0) * by);
            let d = norm(core::array::from_fn(|k| base[k] + e[k] * a + north[k] * b));
            // (Only on a tile made already: round one place, its own.)
            if !finest.has(d) {
                continue;
            }
            let s = self.spot(d);
            let Some(fine) = good(d, &s).then(|| finest.tilt_at(d)).flatten() else { continue };
            let judged = self.rings.steep(s.belts, s.rugged, self.drawn.tilt + fine)[0];
            if best.is_some_and(|b| judged >= b.2) {
                continue;
            }
            // (As it is drawn too, facing as it will if it is this one: the next its stream draws.)
            let steep = finest.drawn_at(d, random.clone().share() * 2.0 * PI).map_or(judged, |drawn| drawn.max(judged));
            if best.is_none_or(|b| steep < b.2) {
                *best = Some((d, s, steep));
            }
            if steep <= FLAT {
                break;
            }
        }
    }
    /// Of these ways, those a gate may stand at, its land leaning so at each (rise over run; none: water): its spot, how steep its own ground is judged, degrees.
    pub(crate) fn gentle(&self, ways: &[V3], leans: &[Option<f64>], good: &dyn Fn(V3, &Spot) -> bool) -> Vec<Option<(Spot, f64)>> {
        let mut out = Vec::with_capacity(ways.len());
        for (ways, leans) in ways.chunks(8).zip(leans.chunks(8)) {
            if leans.iter().all(Option::is_none) {
                out.extend(ways.iter().map(|_| None));
                continue;
            }
            let spots = self.spots_of(&core::array::from_fn(|k| ways[k.min(ways.len() - 1)]));
            let judged = |s: &Spot, lean: f64| self.rings.steep(s.belts, s.rugged, self.drawn.tilt + lean)[0];
            out.extend(ways.iter().zip(leans).zip(spots).map(|((d, lean), s)| lean.filter(|_| good(*d, &s)).map(|lean| (s, judged(&s, lean)))));
        }
        out
    }
    /// A place of its highest and most cut land, whatever a gate can stand on: a cell's own, by how mountainous it is, by far; `great`: how much likelier each is for what it holds.
    pub(crate) fn in_mountains(&self, random: &mut Stream, great: &dyn Fn(usize) -> f64) -> Option<V3> {
        let likely = |c: usize| {
            let s = &self.spots[c];
            let rather = if s.livable { KIND } else { 1.0 } * if s.lit { 1.0 } else { 1.0 / LIT };
            if s.stands { rather * great(c) * s.belts * s.belts } else { 0.0 }
        };
        let total = (0..self.spots.len()).fold(0.0, |sum, c| sum + likely(c));
        let mut pick = random.share() * total;
        let c = (0..self.spots.len()).find(|c| {
            pick -= likely(*c);
            pick < 0.0
        });
        c.filter(|_| total > 0.0).map(|c| laid(self.ways[c], self.map.radius_km))
    }
    /// Level ground near a place in a valley or on a height, told by nothing but the ground itself as it is drawn there, facing so: the small land's worst, that
    /// `level_near` goes by, is not all there is of it.
    pub(crate) fn level_within(&self, base: V3, facing: &dyn Fn(V3) -> f64, good: &dyn Fn(V3, &Spot) -> bool, finest: &mut dyn Finest) -> Option<(V3, Spot, f64)> {
        finest.tilt_at(base);
        let ([e, north], by) = (level(base), AMONG.within / (self.map.radius_km * 1000.0));
        let of = |k: usize| (2.0 * (k as f64 + 0.5) / AMONG.across as f64 - 1.0) * by;
        let mut gentle: Vec<(V3, f64)> = (0..AMONG.across * AMONG.across)
            .map(|k| (of(k % AMONG.across), of(k / AMONG.across)))
            .filter_map(|(a, b)| {
                let d = norm(core::array::from_fn(|k| base[k] + e[k] * a + north[k] * b));
                let far = sums::sqrt(a * a + b * b) / by;
                finest.leans(d).filter(|lean| *lean <= GENTLE).map(|lean| (d, lean + AMONG.farther * far))
            })
            .collect();
        // (The first of equals.)
        gentle.sort_by(|a, b| a.1.total_cmp(&b.1));
        gentle.truncate(AMONG.tries);
        gentle.into_iter().find_map(|(d, _)| {
            finest.tilt_at(d)?;
            let s = self.spot(d);
            let steep = good(d, &s).then(|| finest.drawn_at(d, facing(d))).flatten()?;
            (steep <= FLAT).then_some((d, s, steep))
        })
    }
    /// Ground level enough for a gate near a place, facing as `facing` tells where it would stand (radians): the gentlest and the nearest its finest square tells round
    /// it first. None: none found.
    pub(crate) fn level_near(&self, base: V3, facing: &dyn Fn(V3) -> f64, good: &dyn Fn(V3, &Spot) -> bool, finest: &mut dyn Finest) -> Option<(V3, Spot, f64)> {
        finest.tilt_at(base);
        let ([e, north], by) = (level(base), NEAR.within / (self.map.radius_km * 1000.0));
        let of = |k: usize| (2.0 * (k as f64 + 0.5) / NEAR.across as f64 - 1.0) * by;
        let ways: Vec<V3> = (0..NEAR.across * NEAR.across)
            .map(|k| (of(k % NEAR.across), of(k / NEAR.across)))
            .map(|(a, b)| norm(core::array::from_fn(|k| base[k] + e[k] * a + north[k] * b)))
            .collect();
        let leans: Vec<Option<f64>> = ways.iter().map(|d| finest.leans(*d)).collect();
        let found = self.gentle(&ways, &leans, good);
        let mut gentle: Vec<(usize, Spot, f64)> = found.into_iter().enumerate().filter_map(|(k, f)| f.map(|(s, judged)| (k, s, judged))).filter(|g| g.2 <= FLAT).collect();
        let worse = |g: &(usize, Spot, f64)| g.2 + NEAR.farther * sums::sqrt(of(g.0 % NEAR.across).powi(2) + of(g.0 / NEAR.across).powi(2)) / by;
        gentle.sort_by(|a, b| worse(a).total_cmp(&worse(b)).then(a.0.cmp(&b.0)));
        let (mut tried, apart): (Vec<V3>, f64) = (Vec::with_capacity(NEAR.tries), sums::sin_cos(NEAR.apart / (self.map.radius_km * 1000.0)).1);
        for (k, s, _) in gentle {
            let d = ways[k];
            if tried.len() == NEAR.tries {
                break;
            }
            if tried.iter().any(|t| dot(*t, d) > apart) {
                continue;
            }
            tried.push(d);
            let Some(fine) = finest.tilt_at(d) else { continue };
            let judged = self.rings.steep(s.belts, s.rugged, self.drawn.tilt + fine)[0];
            let steep = if judged > FLAT { judged } else { finest.drawn_at(d, facing(d)).map_or(judged, |drawn| drawn.max(judged)) };
            if steep <= FLAT {
                return Some((d, s, steep));
            }
        }
        None
    }
    /// How likely each cell a gate can stand in is to be drawn (`able`) when it is to have something high by it: by how mountainous it and those next to it are, by far (of all
    /// the map tells, that foretells it best, told over 1,008 regions; how much higher the next cell stands, a hundred km off, tells of plateaus).
    pub(crate) fn by_mountains(&self) -> Vec<f64> {
        let size = self.map.size;
        let round = |c: usize| {
            let (face, i, j) = (c / size / size, c % size, c / size % size);
            let all = (j.saturating_sub(1)..=(j + 1).min(size - 1)).flat_map(move |j| (i.saturating_sub(1)..=(i + 1).min(size - 1)).map(move |i| (face * size + j) * size + i));
            let (sum, many) = all.fold((0.0, 0.0), |(s, n), c| (s + self.spots[c].belts, n + 1.0));
            // (A world with none: anywhere on it.)
            sum / many + 1e-3
        };
        self.able.iter().zip(&self.weights).map(|(c, w)| (round(*c), w)).map(|(r, w)| w * (r * r) * (r * r)).collect()
    }
    /// So many ways within a cell drawn by these likelinesses.
    pub(crate) fn some_in(&self, random: &mut Stream, weights: &[f64], many: usize) -> Vec<V3> {
        let c = self.cell(random, (weights, weights.iter().fold(0.0, |s, w| s + w)));
        (0..many).map(|_| self.within(c, random)).collect()
    }
    /// A gate that stands there, its own ground so flat, facing so.
    pub(crate) fn stands_at(&self, up: V3, here: &Spot, flat: f64, facing: f64) -> Placed {
        self.placed(up, here, flat, facing)
    }
    /// Whether nowhere is fit for a gate: it stands on the least bad.
    pub(crate) fn make_do(&self) -> bool {
        self.make_do
    }
    /// Whether people could live somewhere a gate can stand.
    pub(crate) fn any_livable(&self) -> bool {
        self.able.iter().any(|c| self.spots[*c].livable)
    }
    /// The cover of a place.
    pub(crate) fn quick(&self, here: &Spot) -> QuickBiome {
        let [above, warm, rain, belts] = here.at.map(f64::from);
        MapCovers::new(&self.map.kit).biome_at(&There { above: above.max(1.0), warm, rain, climate: here.climate.map(f64::from), belts })
    }
    /// A place asked for (its way on the map: where a ship comes down), told as a gate's is, facing so (radians): whatever its ground.
    pub fn place_at(&self, way: V3, facing: f64) -> Placed {
        let up = norm(way);
        let here = self.spot(up);
        self.placed(up, &here, here.flat, facing)
    }
    fn placed(&self, up: V3, here: &Spot, flat: f64, facing: f64) -> Placed {
        let [above, warmth, rain, _] = here.at.map(f64::from);
        let climate = here.climate.map(f64::from);
        let quick = self.quick(here);
        let sunward = self.map.sunward;
        let many = |of: &dyn Fn(&Spot) -> bool| if self.make_do { 0 } else { self.able.iter().filter(|c| of(&self.spots[**c])).count() };
        Placed {
            up,
            facing,
            above,
            latitude: sums::asin(up[1].min(1.0).max(-1.0)) / RAD,
            locked: sunward.map(|s| past_noon(up, s)),
            warmth,
            rain,
            quick,
            // (A world locked to its sun has no dry summers: its dry edge is its sun's.)
            biome: game_biome(quick, here.wet[2] > 0.5, sunward.is_none() && summer_dry(warmth, climate)),
            flat,
            steep: here.steep,
            livable: here.livable,
            by_water: here.by_water,
            places: many(&|_| true),
            kind: many(&|s| s.livable),
            wet: many(&|s| s.by_water),
            make_do: self.make_do,
            cells: self.spots.iter().map(|s| u8::from(s.able()) | u8::from(s.livable) << 1 | u8::from(s.by_water) << 2).collect(),
        }
    }
}
/// East and north of a place, as the tries round it go.
fn level(d: V3) -> [V3; 2] {
    let e = norm(cross(d, if d[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
    [e, norm(cross(d, e))]
}
/// How much a share of mountains raises its crests: as high as its rock bears them.
pub fn ridges_of(map: &GlobeMap) -> f64 {
    (map.land.peak / 5000.0).min(2.4)
}

/// The finest level's land, as one stands on it: its tiles made as they are asked for, kept.
pub trait Finest {
    /// How many of its tiles have been made.
    fn made(&self) -> usize;
    /// Whether the tile a way is in is made.
    fn has(&self, d: V3) -> bool;
    /// How steep the land it is in lies there, rise over run, its tile made already; none where it is not, or water lies.
    fn leans(&self, _: V3) -> Option<f64> {
        None
    }
    /// How steep it is round the way d (rise over run), its tile made if it is not; none where water lies.
    fn tilt_at(&mut self, d: V3) -> Option<f64>;
    /// How steep the gate's own ground is drawn there, facing so (radians), degrees; none where that is not asked: it is judged by its rings alone.
    fn drawn_at(&mut self, _: V3, _: f64) -> Option<f64> {
        None
    }
}

/// The gate placed: its way up, which way it faces (radians), its height over the sea, m; what it is there; of its planet's places, how many it could stand on,
/// how many of them kind, how many by water; each cell of its map: 1 where it can stand, 2 where people could live unprotected, 4 by water.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Placed {
    pub up: V3,
    pub facing: f64,
    pub above: f64,
    pub latitude: f64,
    /// On a world with one face for ever to its sun, how far east of the place under it, degrees.
    pub locked: Option<f64>,
    pub warmth: f64,
    pub rain: f64,
    pub quick: QuickBiome,
    pub biome: Biome,
    pub flat: f64,
    pub steep: f64,
    pub livable: bool,
    pub by_water: bool,
    pub places: usize,
    pub kind: usize,
    pub wet: usize,
    pub make_do: bool,
    pub cells: Vec<u8>,
}
/// Its world as the gate there has it: its latitude and its biome the place's, its sun where it stands over it for good.
pub fn placed_environment(env: &Environment, placed: &Placed) -> Environment {
    let tenth = |v: f64| sums::round(v * 10.0) / 10.0;
    let mut out = env.clone();
    (out.biome, out.variant, out.day.latitude) = (placed.biome, None, tenth(placed.latitude));
    out.day.locked = placed.locked.map(tenth).or(out.day.locked);
    out
}
