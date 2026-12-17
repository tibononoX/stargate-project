use base::sums::{self, smooth};
use rules::geology::water_layer;
use rules::history::{History, HistoryFacts, IceAges, history_of};

use super::coasts::{BRINK, REEFS, wearing};
use super::land::{Crust, Raw};
use super::making::World;
use super::stands::*;
use super::warmth::Warmths;
use super::water::Hollow;
use super::ways::{Grid, noise3};
use super::year::RAIN;

/// How far its low seas may fall, of its shelves' brink's depth; how deep its floors may be, over what its plates' own would be.
const LOW_SEA: f64 = 0.6;
const DEEPS: [f64; 2] = [0.2, 1.6];

/// Its sea against its land, once that is worn and its coasts built: its level now and the one its land was worn down to, in its plates' heights, m.
pub struct Sea {
    pub level: f64,
    pub graded: f64,
    pub standing: Standing,
    pub history: History,
    /// How high its continents' insides stand, m; its coasts; how high each cell stands over its own shore, m.
    pub stands: Vec<f32>,
    pub shelves: Vec<Shelf>,
    pub shore: Vec<f32>,
    /// From how far into its cold its last ice age's ice lay, degrees.
    pub ice_lay: Option<f64>,
}
/// How fast a world's land is worn and lifted.
struct Worn {
    /// How much its sea's rain wears it, 0 to 1; against the Earth's; how high its insides stand against the Earth's.
    wet: f64,
    wears: f64,
    lifted: f64,
}

impl Sea {
    /// Its land worn to its sea, its sea as its history left it, its glaciers' work: `raw` as it stands then.
    pub fn new(w: &World<'_>, grid: &Grid, crust: &Crust, raw: &mut Raw, warmths: &Warmths, (heat, level): (f64, f64)) -> Sea {
        let land = &crust.ground.land;
        let wears = wearing(warmths.mean, sums::exp(RAIN.per_degree * (warmths.mean - 15.0)) * sums::pow((land.sea / 0.5).min(1.0), 0.5));
        let wet = if crust.plated() { smooth(0.0, STANDS.wet, land.sea) } else { 0.0 };
        let worn = Worn { wet, wears, lifted: lifted_of(heat, wears, w.body.gravity) };
        let inside = if wet > 0.0 { STANDS.inside - level } else { 0.0 };
        let stands = worn.stands(w, grid, inside);
        let history = history_on(w, grid, raw, warmths, land.lapse, &|c| {
            let rose = f64::from(raw.rose[c]);
            lowered(f64::from(raw.raw[c]) - rose - level, inside, f64::from(stands[c])) + rose
        });
        let ice_line = ice_edge(|a| warmths.summer_at(a), warmths.sunward.is_some());
        let ice_lay = if history.ice_ages == IceAges::None { None } else { Some(ice_line - history.ice_reach) };
        let brink = (BRINK.waves / w.body.gravity.max(0.2)).max(history.sea_fall);
        let full = crust.plated() && land.sea > 0.0;
        let shelves = if full { worn.shelves(w, grid, crust, raw, warmths, (level, brink, ice_lay.unwrap_or(ice_line))) } else { vec![[0.0; 4]; grid.len()] };
        let standing = Standing { inside, up: history.long_sea.max(0.0), down: (-history.long_sea).max(0.0).min(LOW_SEA * brink), scale: 1.0 };
        let now = level + (standing.up - standing.down);
        let mut sea = Sea { level: now, graded: level, standing, history, stands, shelves, shore: Vec::new(), ice_lay };
        if full {
            sea.deepen(w, grid, raw);
        }
        sea.shore = sea.shores(w, grid, raw);
        sea.settle(raw);
        sea.glaciers(raw, warmths, land.lapse);
        sea
    }
    fn land<'a>(&'a self, raw: &'a Raw) -> Land<'a> {
        Land { rose: &raw.rose, stands: &self.stands, shelves: &self.shelves }
    }
    /// Its floors as deep as its water fills them: the less it has, the thinner its continents have spread, the less they stand over its floors.
    fn deepen(&mut self, w: &World<'_>, grid: &Grid, raw: &Raw) {
        let layer = water_layer(w.env, w.seed, w.body.regime, w.body.gravity);
        for _ in 0..if layer > 0.0 { 3 } else { 0 } {
            let land = self.land(raw);
            let over = |c: usize| land.now(&self.standing, c, f64::from(raw.raw[c]) - f64::from(raw.rose[c]) - self.graded);
            let held = (0..grid.len()).fold(0.0, |s, c| s + grid.area(c) * (-over(c)).max(0.0));
            self.standing.scale = ((self.standing.scale * layer * 1000.0 * grid.total) / held.max(1.0)).max(DEEPS[0]).min(DEEPS[1]);
        }
    }
    fn shores(&self, w: &World<'_>, grid: &Grid, raw: &Raw) -> Vec<f32> {
        let land = self.land(raw);
        let made: Vec<f32> = (0..grid.len()).map(|c| (f64::from(raw.raw[c]) - f64::from(raw.rose[c]) - self.graded) as f32).collect();
        let dry: Vec<bool> = w.crew.fill(grid.len(), |c| land.now(&self.standing, c, f64::from(made[c])) > 0.0);
        w.crew.fill(grid.len(), |c| land.shore(&self.standing, grid, &made, &dry, c))
    }
    /// Its sea as it stands now: its land was worn down to where it stood on the whole; it has risen since over its continents' low middles, or fallen.
    fn settle(&self, raw: &mut Raw) {
        for c in 0..raw.raw.len() {
            // (From its sea's level now, not the one it was worn down to: today's game has it so.)
            let now = self.land(raw).now(&self.standing, c, f64::from(raw.raw[c]) - f64::from(raw.rose[c]) - self.level);
            raw.raw[c] = (self.level + now) as f32;
            if now < -1000.0 && raw.crusts[c] < 0.5 {
                raw.deep(c);
            }
        }
    }
    /// Its glaciers wore its ranges down to near their snow line, and scoured its hollows there.
    fn glaciers(&self, raw: &mut Raw, warmths: &Warmths, lapse: f64) {
        for c in 0..raw.raw.len() {
            let over = f64::from(raw.raw[c]) - f64::from(raw.rose[c]) - self.level;
            if over <= 300.0 {
                continue;
            }
            let cut = over - worn(over, ice_cap(&self.history, lapse, warmths.summer(c)));
            if cut <= 0.0 {
                continue;
            }
            raw.raw[c] = (f64::from(raw.raw[c]) - cut) as f32;
            raw.mount[c] = (f64::from(raw.mount[c]) * (1.0 - 0.6 * smooth(0.0, 1500.0, cut))) as f32;
            if raw.kind[c] != Hollow::Rift {
                raw.kind[c] = Hollow::Ice;
            }
        }
    }
}
impl Worn {
    /// How high its insides stand, all but its volcanoes, built faster than that. No coast moves for it: what is over its sea stays over it.
    fn stands(&self, w: &World<'_>, grid: &Grid, inside: f64) -> Vec<f32> {
        if inside <= 0.0 {
            return vec![0.0; grid.len()];
        }
        let of = |d| {
            let to = self.lifted * stand_at(d, w.seed, w.body.radius_km);
            (to + (1.0 - self.wet) * (inside - to).max(0.0)) as f32
        };
        w.crew.fill(grid.len(), |c| of(grid.ways[c]))
    }
    fn shelves(&self, w: &World<'_>, grid: &Grid, crust: &Crust, raw: &Raw, warmths: &Warmths, (level, brink, ice): (f64, f64, f64)) -> Vec<Shelf> {
        let land: Vec<bool> = raw.raw.iter().map(|v| f64::from(*v) > level).collect();
        let facts = ShelfFacts {
            grid,
            ground: &crust.ground,
            rounds: &crust.rounds,
            ages: &crust.ages,
            crusts: &crust.crust,
            land: &land,
            mountains: &raw.mount,
            wears: self.wears,
            crew: w.crew,
        };
        let (k, o) = (w.body.radius_km / REEFS.km, shifted(w.seed, 5.3));
        let reefs = |c: usize| {
            let warm = if w.kit.plants { smooth(REEFS.from, REEFS.whole, warmths.year(c)) } else { 0.0 };
            let d = grid.ways[c];
            if warm > 0.0 { warm * smooth(0.45, 0.55, noise3(d[0] * k + o, d[1] * k + 2.9, d[2] * k - o, 2024)) } else { 0.0 }
        };
        shelves_of(&facts, |c| brink + BRINK.ice * smooth(-2.0, 4.0, warmths.cold(c) - ice), reefs)
    }
}
/// Its history: an icehouse needs land for ice to sit on, near a pole (within 30 degrees of it, or of the middle of a night that never ends), or ranges over
/// the snow line of a summer some 5 °C colder than today's. `stands`: how high a cell does over its sea, m.
fn history_on(w: &World<'_>, grid: &Grid, raw: &Raw, warmths: &Warmths, lapse: f64, stands: &dyn Fn(usize) -> f64) -> History {
    let (mut polar, mut polar_land, mut sea, mut ranges) = (0.0, 0.0, 0.0, false);
    for c in 0..raw.raw.len() {
        let (lat, over, area) = (warmths.lats[c], stands(c), grid.area(c));
        if over <= 0.0 {
            sea += area;
        }
        if if warmths.sunward.is_some() { lat <= -60.0 } else { lat.abs() >= 60.0 } {
            polar += area;
            polar_land += if over > 0.0 { area } else { 0.0 };
        }
        ranges |= over > 0.0 && over > ((warmths.summer(c) - 5.0) / lapse) * 1000.0;
    }
    let facts = HistoryFacts {
        regime: w.body.regime,
        gravity: w.body.gravity,
        cold_land: polar_land > 0.02 * polar || ranges,
        sea: sea / grid.total,
        steadied: w.orbit.steadied,
        warmth: None,
        water: None,
        ice_ages: None,
        long_sea: None,
    };
    history_of(w.env, w.seed, &facts)
}
