use core::f64::consts::PI;

use base::sums::{self, smooth};
use rules::history::{ClimateAge, History, IceAges};

use super::coasts::*;
use super::crew::Crew;
use super::plates::{CRUST_LAND, CRUST_SEA, Ground, Round, push_of};
use super::ways::{Grid, RAD, V3, beside, noise3};

/// How high its continents stand over its sea: their insides as they are made, over where a full sea stands, m; as rain and rivers wear them down, so many
/// times more or less in swells so many km across; from where its ranges stand as high as they did; its corner's rounding; the sea that wears it wholly.
pub struct Stands {
    pub inside: f64,
    pub most: f64,
    pub spread: f64,
    pub km: f64,
    pub ranges: [f64; 2],
    pub round: f64,
    pub wet: f64,
}
pub const STANDS: Stands = Stands { inside: 300.0, most: 400.0, spread: 6.0, km: 2000.0, ranges: [1000.0, 3500.0], round: 0.1, wet: 0.15 };
/// The land `h` m over its sea, on continents whose insides would stand `inside` over it, worn down to where they stand at `to`: never raised, never under
/// its sea.
pub fn lowered(h: f64, inside: f64, to: f64) -> f64 {
    if h <= 0.0 || to >= inside {
        return h;
    }
    let r = to / inside;
    let (e, w) = (h - inside, STANDS.round * inside);
    let low = if e < 0.0 { r * h * (1.0 + (1.0 - r) * (1.0 - h / inside)) } else { to + r * r * e };
    let over = match e {
        e if e <= -w => 0.0,
        e if e >= w => e,
        e => ((e + w) * (e + w)) / (4.0 * w),
    };
    low + (1.0 - r * r) * over + (inside - to) * smooth(STANDS.ranges[0], STANDS.ranges[1], e)
}
/// How high a world's insides stand against the Earth's: where what lifts them (its inner heat) and what wears them down even out.
pub fn lifted_of(heat: f64, wears: f64, gravity: f64) -> f64 {
    sums::sqrt(heat / (wears * gravity)).max(0.5).min(2.0)
}
/// A seed's own step aside in a noise.
pub fn shifted(seed: u32, by: f64) -> f64 {
    by * f64::from(seed.cast_signed().unsigned_abs() % 997)
}
/// How high its continents' insides stand the way d, m over its sea, once worn, on a world whose land is lifted and worn as the Earth's.
pub fn stand_at(d: V3, seed: u32, radius_km: f64) -> f64 {
    let (k, o) = (radius_km / STANDS.km, shifted(seed, 7.1));
    let swells = noise3(d[0] * k + o, d[1] * k + 7.7, d[2] * k - o, 2022);
    let finer = noise3(d[0] * 2.1 * k - o, d[1] * 2.1 * k + 1.7, d[2] * 2.1 * k + o, 2023);
    STANDS.most * sums::exp(STANDS.spread * ((swells + 0.5 * finer) / 1.5 - 0.5))
}

/// How much colder its ice ages' summers were than today's, °C.
pub fn cooling(ages: IceAges) -> f64 {
    match ages {
        IceAges::None => 0.0,
        IceAges::Mild => 4.0,
        IceAges::Strong => 6.0,
    }
}
/// How much warmer its warmest season is than its year by latitude, °C, for its glaciers' snow line: some 4 at Earth's equator, 18 at its poles.
pub fn summer_over(latitude: f64, seasons: f64) -> f64 {
    seasons * (4.0 + 14.0 * sums::sin(latitude * RAD).abs())
}
/// How high glaciers let its land stand where its warmest season is `summer` °C at its sea, m over it: some 300 m over its last ice age's snow line.
pub fn ice_cap(history: &History, lapse: f64, summer: f64) -> f64 {
    if history.ice_ages == IceAges::None && history.climate != ClimateAge::Frozen {
        return f64::INFINITY;
    }
    (((summer - cooling(history.ice_ages)) / lapse) * 1000.0).max(0.0) + 300.0
}
/// Where its ice lies today at its sea: so many degrees from its equator, or past the place under a sun that never moves; as far as there is, where none.
pub fn ice_edge(summer_at: impl Fn(f64) -> f64, locked: bool) -> f64 {
    let most = if locked { 180.0 } else { 90.0 };
    let mut a = 0.0;
    while a <= most {
        if summer_at(if locked { 90.0 - a } else { a }) < -1.0 {
            return a;
        }
        a += 0.5;
    }
    most
}
/// The land worn down to that: what stands over it kept a quarter as high.
pub fn worn(over: f64, cap: f64) -> f64 {
    if over > cap { cap + 0.25 * (over - cap) } else { over }
}

/// Its sea against its land, as its history left them: how high its continents' insides would stand over the sea they were worn down to, m; how much higher
/// and lower its sea stands now, m; how deep its ocean floors are, over what its plates' own would be under a full sea.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
pub struct Standing {
    pub inside: f64,
    pub up: f64,
    pub down: f64,
    pub scale: f64,
}
/// A place's coast, as `shelves_of` has it: how far down its crust's edge it is filled (m), where its shelf ends (m under its sea), how many times as steep
/// as that edge its front goes down, how deep its ocean's floor lies for its age (m, under a full sea).
pub type Shelf = [f32; 4];
impl Standing {
    /// A place's height over its sea as it stands now, m: `made`, as its plates made it, over the sea its land was worn down to; `rise`, its volcanoes' over
    /// that; its land worn to where it stands at `to`; its shore's plain, its floor filled.
    pub fn at(&self, made: f64, rise: f64, to: f64, shelf: [f64; 3]) -> f64 {
        let [fill, brink, steeper] = shelf;
        let h = (if made > 0.0 { lowered(made, self.inside, to) } else { made }) + rise - self.up;
        (if h < 0.0 { -drowned(-h, fill, brink, steeper, self.scale) } else { plain_at(h, fill) }) + self.down
    }
}

/// What its shelves are made from, besides its plates: its cells' plates, their floors' ages, their crust, which are land, how mountainous; how fast its land
/// wears against the Earth's.
pub struct ShelfFacts<'a> {
    pub grid: &'a Grid,
    pub ground: &'a Ground,
    pub rounds: &'a [Round],
    pub ages: &'a [f32],
    pub crusts: &'a [f32],
    pub land: &'a [bool],
    pub mountains: &'a [f32],
    pub wears: f64,
    pub crew: Crew<'a>,
}
impl ShelfFacts<'_> {
    /// How steeply a cell's crust goes down out there (a log), and how long its coast has been building, Myr.
    fn edge(&self, c: usize) -> (f32, f32) {
        let (r, d) = (&self.rounds[c], self.grid.ways[c]);
        let (plates, radius_km) = (&self.ground.plates, self.ground.radius_km);
        let mine = &plates[r.first];
        let into = if r.facing.is_none() { f64::INFINITY } else { ((r.faced - r.near) / 2.0) * radius_km * (if mine.continent { 1.0 } else { -1.0 }) };
        let push = r.facing.map_or(0.0, |k| push_of(mine, &plates[k], d));
        // (How fast its crust thins out, a km: its noise's, as the cells round it have it; its plates' edge's, narrower than a cell.)
        let (mut sum, mut all) = (0.0, 0.0f64);
        for b in beside(&self.grid.neighbours, c) {
            let q = self.grid.ways[b];
            let [x, y, z] = [q[0] - d[0], q[1] - d[1], q[2] - d[2]];
            sum += (f64::from(self.crusts[b]) - f64::from(self.crusts[c])).abs() / (sums::sqrt(x * x + y * y + z * z) * radius_km).max(1e-6);
            all += 1.0;
        }
        let (middle, wide) = edge_at(push);
        let edge = ((CRUST_LAND - CRUST_SEA) / (2.0 * wide)) * (1.0 - smooth(1.0, 1.6, (into - middle).abs() / wide));
        let age = f64::from(self.ages[c]);
        // (Every way round it alike, its mean slope is some 0.64 of its steepest.)
        let steep = ((floor_depth(age) + 300.0) * (sum / all.max(1.0) / 0.64).max(edge)) / 400.0;
        (sums::log(steep.max(1e-4)) as f32, building(age, into, push) as f32)
    }
}
/// Its coasts and its sea's floor, each by what its plates do there; `brink`: how deep its shelves end; `reefs`: how much of a reef its sea would let grow.
pub fn shelves_of(f: &ShelfFacts<'_>, brink: impl Fn(usize) -> f64 + Sync, reefs: impl Fn(usize) -> f64 + Sync) -> Vec<Shelf> {
    let n = f.grid.len();
    let sphere = 4.0 * PI * f.ground.radius_km * f.ground.radius_km;
    let per_area = sphere / f.grid.total;
    let (steep, time): (Vec<f32>, Vec<f32>) = f.crew.fill(n, |c| f.edge(c)).into_iter().unzip();
    let areas: Vec<f32> = (0..n).map(|c| (f.grid.area(c) * per_area) as f32).collect();
    let facts = MudFacts { areas: &areas, km: sums::sqrt(sphere / n as f64), land: f.land, mountains: f.mountains, neighbours: &f.grid.neighbours };
    let (mud, [steep, time]) = facts.mud([&steep, &time]);
    let of = |c: usize| {
        let slope = sums::exp(f64::from(steep[c]));
        let rock = f64::from(mud[c]) * f.wears;
        let reef = reefs(c) * (1.0 - smooth(REEFS.mud, 2.0 * REEFS.mud, rock));
        [
            filled(slope, rock * f64::from(time[c])) as f32,
            (brink(c) * (1.0 - reef) + REEFS.top * reef) as f32,
            ((SHELVES.front * (1.0 + (REEFS.front - 1.0) * reef)) / slope) as f32,
            floor_depth(f64::from(f.ages[c])) as f32,
        ]
    };
    f.crew.fill(n, of)
}

/// The cells' land while its sea finds its place: what its volcanoes raise it, how high its insides stand, its shelves.
pub struct Land<'a> {
    pub rose: &'a [f32],
    pub stands: &'a [f32],
    pub shelves: &'a [Shelf],
}
impl Land<'_> {
    /// A cell's height over its sea now, m, made `made` m over the sea its land was worn down to.
    pub fn now(&self, s: &Standing, c: usize, made: f64) -> f64 {
        let [fill, brink, steeper, _] = self.shelves[c].map(f64::from);
        s.at(made, f64::from(self.rose[c]), f64::from(self.stands[c]), [fill, brink, steeper])
    }
    /// How high a cell stands over its own shore, m, in its plates' heights: where its coasts lie between its cells. Only beside its coasts; elsewhere, whether
    /// it is land. `land`: which cells are, now.
    pub fn shore(&self, s: &Standing, grid: &Grid, made: &[f32], land: &[bool], c: usize) -> f32 {
        let own = f64::from(made[c]);
        if s.up == 0.0 && s.down == 0.0 {
            return (own + f64::from(self.rose[c])) as f32;
        }
        if !beside(&grid.neighbours, c).any(|b| land[b] != land[c]) {
            return if land[c] { 1000.0 } else { -1000.0 };
        }
        let (mut lo, mut hi) = (-6000.0, 6000.0);
        for _ in 0..16 {
            let at = (lo + hi) / 2.0;
            if self.now(s, c, at) > 0.0 { hi = at } else { lo = at }
        }
        let over = own - (lo + hi) / 2.0;
        (if land[c] { over.max(0.1) } else { over.min(-0.1) }) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn land_is_worn_never_raised_nor_drowned() {
        let mut was = 0.0;
        for k in 0..600 {
            let h = f64::from(k) * 10.0;
            let now = lowered(h, 1500.0, 400.0);
            assert!(now >= was && now <= h, "{h} m to {now}");
            was = now;
        }
    }
}
