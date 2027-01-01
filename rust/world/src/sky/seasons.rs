//! Its covers' colours through its year, each half of the planet in its own season.
use base::stream::Stream;
use base::sums::{cos, smooth};
use rules::calendar::{LAG, season_at, year_phase};
use rules::environment::{Biome, Environment, Variant, rock_of};
use rules::geology::has_water;
use rules::light::{V3, lum, reflects, written};
use rules::palette::{land_cover, rock_colors};
use std::f64::consts::PI;

use super::colors::of;
use super::light::north_of;
use crate::map::covers::QuickBiome as Q;
use crate::map::kit::{GroundKind, ground_kind, rust_of};
use crate::numbers::covers::{COVERS, Cover};
use crate::numbers::grass::{CoverGrass, GRASSY, WorldGrass};
use crate::worlds::{Here, Placed};

const N: usize = COVERS.len();
/// Three a cover: its open ground's plants, its woods' canopy, its soil; the north's covers, then the south's.
pub type Now = [[f32; 3]; 2 * N * 3];
/// Those whose plants change with the season as seen from afar; whether it is their canopy that does.
const CHANGING: [(Q, bool); 4] = [(Q::Woods, true), (Q::Taiga, true), (Q::Tundra, false), (Q::Savanna, false)];
/// What a savanna is painted in from afar.
const SAVANNA: V3 = [0.6, 0.53, 0.3];
/// The woods trees stand in by their leaves, and what their models were painted for.
const GROVES: [Q; 6] = [Q::Taiga, Q::Woods, Q::Savanna, Q::Jungle, Q::EvergreenForest, Q::Mediterranean];
const LEAF_OF_WOODS: V3 = [0.228, 0.353, 0.173];
const LEAF_OF_TAIGA: V3 = [0.197, 0.305, 0.15];
/// What the woods' trees have of their leaves in summer, autumn, winter and spring; their bare branches from afar.
const WOODS_LEAVES: [f64; 4] = [1.0, 0.9, 0.03, 1.0];
const BARE_BRANCHES: V3 = [0.36, 0.32, 0.28];
const STRAW: u32 = 0x00c9_b36a;
const ALIKE: V3 = [1.0; 3];

fn mix(a: V3, b: V3, t: f64) -> V3 {
    core::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn hex(of: u32) -> V3 {
    [16, 8, 0].map(|by| f64::from((of >> by) & 255) / 255.0)
}
/// Reflecting so much of the light at least, its hue kept.
fn at_least(tone: V3, albedo: f64) -> V3 {
    let l = tone.map(reflects);
    let bright = lum(l);
    if bright >= albedo || bright <= 0.0 { tone } else { l.map(|c| written(((c * albedo) / bright).min(1.0))) }
}
/// Without oxygen, no red.
fn unrusted(c: V3, rust: f64, airless: bool) -> V3 {
    let l = (c[0] + c[1] + c[2]) / 3.0;
    mix(c, if airless { [l; 3] } else { [l * 0.96, l * 1.02, l * 0.95] }, 0.65 * (1.0 - rust))
}

/// What a bare ground is painted after: its own world's rock, weathered.
#[derive(Clone, Copy, PartialEq)]
enum Paint {
    Clay,
    Stone,
    Polar,
    Seabed,
    Dust,
    Basalt,
    Reg,
    Shore,
}
fn paint_of(c: Cover) -> Option<Paint> {
    Some(match c {
        Cover::Map(Q::Desert | Q::ColdDesert) => Paint::Reg,
        Cover::Map(Q::Badlands) => Paint::Clay,
        Cover::Map(Q::HighGround) => Paint::Dust,
        Cover::Map(Q::LavaPlain) | Cover::FreshLava => Paint::Basalt,
        Cover::Map(Q::FrostBrokenStone) => Paint::Stone,
        Cover::Map(Q::PolarDesert) => Paint::Polar,
        Cover::Map(Q::DriedSeaBed) => Paint::Seabed,
        Cover::Map(Q::Beach) => Paint::Shore,
        _ => return None,
    })
}
fn sand_albedo(c: Cover) -> f64 {
    match c {
        Cover::Map(Q::Desert | Q::Beach) => 0.35,
        Cover::Map(Q::SandSea | Q::DriedSeaBed) => 0.4,
        _ => 0.0,
    }
}
/// How much of the light a mangrove's mud reflects at the least, dry: a dark world's was still black once wet (world 60).
const MUD: f64 = 0.1;
/// The biome its colours are taken after, and its looks in summer, autumn, winter and spring.
fn after(c: Cover) -> (Biome, Option<[Variant; 4]>) {
    use Variant as V;
    match c {
        Cover::Map(Q::Ice) => (Biome::Ice, None),
        Cover::Map(Q::Tundra) => (Biome::Tundra, Some([V::Summer, V::Fall, V::Lakes, V::Lakes])),
        Cover::Map(Q::Taiga) => (Biome::Taiga, Some([V::Spruce, V::Larch, V::Thaw, V::Thaw])),
        Cover::Map(Q::Woods) => (Biome::Forest, Some([V::Mixed, V::Autumn, V::Winter, V::Spring])),
        Cover::Map(Q::Savanna) => (Biome::Savanna, Some([V::Green, V::Dry, V::Dry, V::Green])),
        Cover::Map(Q::Jungle) => (Biome::Jungle, None),
        Cover::Map(Q::SandSea) => (Biome::Desert, None),
        Cover::Map(Q::TussockMoor) => (Biome::Heath, None),
        Cover::Map(Q::EvergreenForest | Q::TemperateRainforest) => (Biome::Forest, Some([V::Mixed; 4])),
        Cover::Map(Q::Mediterranean) => (Biome::Mediterranean, Some([V::Maquis; 4])),
        Cover::Map(Q::HeathAndMoor) => (Biome::Heath, Some([V::Moor; 4])),
        Cover::SwampForest => (Biome::Swamp, Some([V::Cypress; 4])),
        Cover::Bog => (Biome::Heath, Some([V::Bog; 4])),
        Cover::Mangrove => (Biome::Swamp, Some([V::Mangrove; 4])),
        Cover::Map(Q::Meadows | Q::Steppe) | Cover::Marsh | Cover::SaltMarsh | Cover::GreenRibbon | Cover::OldLava => (Biome::Plains, None),
        _ => (Biome::Rocky, None),
    }
}
/// Its plants', its canopy's and its soil's, each times these.
fn tint_of(c: Cover) -> Option<[V3; 3]> {
    Some(match c {
        Cover::Map(Q::EvergreenForest) => [[0.92, 0.96, 0.92], [0.74, 0.84, 0.8], [0.9, 0.88, 0.86]],
        Cover::Map(Q::Mediterranean) => [ALIKE, [0.88, 0.97, 0.9], ALIKE],
        Cover::Map(Q::TemperateRainforest) => [[0.82, 0.98, 0.84], [0.7, 0.82, 0.86], [0.8, 0.8, 0.78]],
        Cover::Marsh => [[0.86, 0.98, 0.74], ALIKE, [0.56, 0.5, 0.44]],
        Cover::SwampForest => [ALIKE, ALIKE, [0.8, 0.76, 0.7]],
        Cover::Bog => [ALIKE, ALIKE, [0.5, 0.42, 0.36]],
        // (Its mud dry: bare to the tide, it is painted wet over this, as mud, as soaked ground and by its water's edge. Its shade was the most of what made it black, not this:
        // crowns.wgsl `tideOpen_`, ticket 229.)
        Cover::Mangrove => [ALIKE, ALIKE, [1.3, 1.3, 1.33]],
        Cover::SaltMarsh => [[1.0, 0.98, 1.02], ALIKE, [0.6, 0.58, 0.56]],
        Cover::GreenRibbon => [[0.9, 1.0, 0.78], ALIKE, [0.6, 0.6, 0.48]],
        Cover::OldLava => [[0.86, 0.94, 0.8], [0.95, 1.0, 0.9], [0.36, 0.34, 0.36]],
        _ => return None,
    })
}
/// How much of its plants are straw in each season.
fn straw_of(c: Cover) -> Option<[f64; 4]> {
    Some(match c {
        Cover::Map(Q::Mediterranean) => [0.85, 0.35, 0.0, 0.1],
        // (A tussock keeps its dead leaves about its green ones.)
        Cover::Map(Q::TussockMoor) => [0.45, 0.7, 0.9, 0.6],
        Cover::Marsh => [0.05, 0.4, 0.85, 0.35],
        // (A meadow stays half green under its winter; a steppe is green in spring, straw from late summer on.)
        Cover::Map(Q::Meadows) => [0.0, 0.25, 0.55, 0.12],
        Cover::Map(Q::Steppe) => [0.3, 0.7, 0.85, 0.1],
        Cover::SaltMarsh => [0.12, 0.2, 0.75, 0.3],
        _ => return None,
    })
}
/// How far each season has dried a cover's plants as the land paints them (`plants`, its four seasons'): how far each has gone from its first towards
/// straw, the least of them none.
fn dried(plants: [V3; 4]) -> [f64; 4] {
    let (to, from) = (hex(STRAW), plants[0]);
    let way: V3 = core::array::from_fn(|i| to[i] - from[i]);
    let long = way.iter().map(|v| v * v).sum::<f64>().max(1e-6);
    let gone = plants.map(|p| (0..3).map(|i| (p[i] - from[i]) * way[i]).sum::<f64>() / long);
    let least = gone.iter().fold(f64::INFINITY, |a, b| a.min(*b));
    gone.map(|g| (g - least).clamp(0.0, 1.0))
}
/// Its plants made from what grows on it (docs/plant-maker-plan/14-colours.md): its grass, dried towards its kinds' own straw as far as each season
/// dries its plants (its own straw by season where it has one), its season's looks laid on; mixed with the land's by how much of it grass takes
/// (`GRASSY`: a meadow's all, a heath's half, its heather kept).
fn grown(four: &mut [[V3; 3]; 4], cover: Cover, grass: CoverGrass, grassy: f64) {
    if grassy <= 0.0 {
        return;
    }
    let dry = straw_of(cover).unwrap_or_else(|| {
        // (What autumn turned to straw stays so until spring: the land's winter paint is paler, not greener.)
        let d = dried(four.map(|s| s[0]));
        [d[0], d[1], d[2].max(d[1]), d[3]]
    });
    let year = year_of_plants(cover);
    for (k, season) in four.iter_mut().enumerate() {
        let own = mix(grass.green, grass.straw, dry[k]);
        let own: V3 = core::array::from_fn(|i| own[i] * year.map_or(1.0, |y| y[k][i]));
        season[0] = mix(season[0], own, grassy);
    }
}
/// Its plants in each season, times these.
fn year_of_plants(c: Cover) -> Option<[V3; 4]> {
    Some(match c {
        Cover::Map(Q::HeathAndMoor) => [ALIKE, [1.22, 0.86, 1.22], [1.06, 0.86, 0.74], [0.94, 1.08, 0.88]],
        Cover::Map(Q::TussockMoor) => [ALIKE, [1.12, 0.9, 0.78], [1.04, 0.95, 0.88], ALIKE],
        Cover::Bog => [[1.0, 1.02, 0.9], [1.22, 0.82, 0.72], [1.05, 0.92, 0.8], [1.0, 1.0, 0.9]],
        Cover::SaltMarsh => [ALIKE, [1.28, 0.8, 0.82], ALIKE, ALIKE],
        _ => return None,
    })
}

const EARTH_RUST: V3 = [0.45, 0.3, 0.2];
const DUST_RUST: V3 = [0.76, 0.48, 0.3];
const BASALT_RUST: V3 = [0.36, 0.25, 0.19];
fn bare_tone(env: &Environment, seed: u32, paint: Paint) -> V3 {
    let (kind, rust) = (ground_kind(env), rust_of(env));
    let airless = kind == Some(GroundKind::Airless);
    let rock = of(rock_colors(rock_of(env, seed)).rgb(), 1.0);
    let worn = |pale: V3, by: f64, red: V3, of: f64| mix(mix(rock, pale, by), red, of * rust);
    let tone = match paint {
        Paint::Clay if env.biome == Biome::Crystal => return of(land_cover(env, seed).soil, 1.0),
        Paint::Clay => worn([0.42, 0.4, 0.37], 0.45, EARTH_RUST, 0.3).map(|v| v * 0.88),
        Paint::Stone => mix(rock, [0.62, 0.62, 0.6], 0.3).map(|v| (v * 1.05).min(1.0)),
        // (Dark with lichens and crusts of moss where there is life: on a pale rock it was as white as snow, 2026-12-26.)
        Paint::Polar => mix(mix(rock, [0.62, 0.62, 0.6], 0.3), [0.37, 0.35, 0.285], 0.85 * rust),
        Paint::Shore => worn([0.88, 0.83, 0.72], 0.6, DUST_RUST, 0.15),
        Paint::Reg => worn([0.52, 0.45, 0.36], 0.45, EARTH_RUST, 0.35).map(|v| v * 0.92),
        Paint::Seabed => worn([0.86, 0.83, 0.77], 0.65, DUST_RUST, 0.25),
        Paint::Dust if kind == Some(GroundKind::Titan) => return [0.5, 0.46, 0.4],
        Paint::Basalt if kind == Some(GroundKind::Titan) => return [0.22, 0.18, 0.14],
        Paint::Dust => {
            let pale = if airless { mix(hex(0x00bd_bab3), rock, 0.2).map(|v| v * 0.86) } else { mix(rock, [0.8, 0.76, 0.7], 0.35) };
            mix(pale, DUST_RUST, (if kind == Some(GroundKind::Mars) { 0.75 } else { 0.35 }) * rust)
        }
        Paint::Basalt => mix(mix(of(rock_colors(rules::environment::Rock::Basalt).rgb(), 1.0), rock, 0.2), BASALT_RUST, 0.3 * rust),
    };
    unrusted(tone, rust, airless)
}
/// Its woods' autumn, between a world's yellowest and its reddest.
fn autumn_of(seed: u32) -> V3 {
    let mut random = Stream::new(seed, 4219);
    for _ in 0..6 {
        random.share();
    }
    mix([0.96, 1.05, 0.98], [1.06, 0.92, 0.98], random.share())
}

/// A world's covers' tones in summer, autumn, winter and spring. `env`: where its gate stands; `grass`: what grows on its covers, which their
/// plants are made of (none: the land's own, as a world without grass has them).
pub struct Tones {
    of: Vec<[[V3; 3]; 4]>,
    /// How much later in its year its south is: half of it, or nothing where there are no seasons.
    later: f64,
    still: bool,
    summer: Box<Now>,
}
impl Tones {
    pub fn new(env: &Environment, seed: u32, grass: Option<&WorldGrass>) -> Tones {
        let autumn = autumn_of(seed);
        let still = season_at(env, seed, 0.0).is_none();
        let of = COVERS
            .iter()
            .enumerate()
            .map(|(c, cover)| {
                let mut four = seasons_of(env, seed, *cover, autumn);
                if let Some(g) = grass.and_then(|g| g.covers.get(c).copied().flatten()) {
                    grown(&mut four, *cover, g, GRASSY[c]);
                }
                four
            })
            .collect();
        let mut out = Tones { of, later: if still { 0.0 } else { 0.5 }, still, summer: Box::new([[0.0; 3]; 2 * N * 3]) };
        let mut summer = Box::new([[0.0; 3]; 2 * N * 3]);
        out.now(0.0, &mut summer);
        out.summer = summer;
        out
    }
    /// How much later its south's year is than its north's: half a year, or none where it has no seasons.
    pub fn later(&self) -> f64 {
        self.later
    }
    /// Where its north's year is, from the middle of its summer: a quarter its autumn's, a half its winter's.
    pub fn season(&self, env: &Environment, seed: u32, time: f64) -> f64 {
        (if self.still { 0.25 + LAG } else { year_phase(env, seed, time) }) - 0.25 - LAG
    }
    pub fn now(&self, season: f64, out: &mut Now) {
        for h in 0..2 {
            let s = (((season + h as f64 * self.later) % 1.0 + 1.0) % 1.0) * 4.0;
            let (a, u) = (s.floor() as usize % 4, s - s.floor());
            for (c, of) in self.of.iter().enumerate() {
                for k in 0..3 {
                    out[(h * N + c) * 3 + k] = core::array::from_fn(|i| (of[a][k][i] * (1.0 - u) + of[(a + 1) % 4][k][i] * u) as f32);
                }
            }
        }
    }
    /// How the planet from afar, painted in its summer, differs now: each that changes, its north then its south; and that half's season, 1 its summer's middle.
    pub fn turned(&self, now: &Now, season: f64) -> [[f32; 4]; 8] {
        let half = cos(2.0 * PI * season);
        core::array::from_fn(|k| {
            let (cover, canopy) = CHANGING[k / 2];
            let tone = place(Cover::Map(cover)) * 3 + usize::from(canopy);
            let (own, was) = (now[k % 2 * N * 3 + tone], self.summer[tone]);
            let by = |c: usize| (f64::from(own[c]) - if cover == Q::Savanna { SAVANNA[c] } else { f64::from(was[c]) }) as f32;
            [by(0), by(1), by(2), (if k % 2 == 1 { -half } else { half }) as f32]
        })
    }
    /// Every wood's leaves now, times what its trees are painted in: the north's, the south's; then a fir's.
    pub fn leaves(&self, now: &Now) -> [[f32; 3]; 13] {
        let canopy = |of: &Now, h: usize, c: Q| of[(h * N + place(Cover::Map(c))) * 3 + 1].map(f64::from);
        core::array::from_fn(|k| {
            let (tone, by) = if k == 12 { (canopy(&self.summer, 0, Q::Taiga), LEAF_OF_TAIGA) } else { (canopy(now, k / 6, GROVES[k % 6]), LEAF_OF_WOODS) };
            core::array::from_fn(|c| (tone[c] / by[c]) as f32)
        })
    }
}
fn place(c: Cover) -> usize {
    COVERS.iter().position(|o| *o == c).unwrap_or(0)
}
fn seasons_of(env: &Environment, seed: u32, cover: Cover, autumn: V3) -> [[V3; 3]; 4] {
    if let Some(paint) = paint_of(cover) {
        return [[at_least(bare_tone(env, seed, paint), sand_albedo(cover)); 3]; 4];
    }
    let (biome, seasons) = after(cover);
    let (kind, woods) = (ground_kind(env), cover == Cover::Map(Q::Woods));
    let (tint, straw, year) = (tint_of(cover), straw_of(cover), year_of_plants(cover));
    core::array::from_fn(|k| {
        let mut its = env.clone();
        its.biome = biome;
        if let Some(looks) = seasons {
            its.variant = Some(looks[k]);
        }
        let lc = land_cover(&its, seed);
        let (grass, bare) = (of(lc.grass, 1.0), of(lc.soil, 1.0));
        // (A steppe: the plains' grass dried towards its soil.)
        let grass = if cover == Cover::Map(Q::Steppe) { core::array::from_fn(|i| grass[i] * 0.6 + bare[i] * 0.4) } else { grass };
        let rust = if kind == Some(GroundKind::Titan) { 1.0 } else { rust_of(env) };
        let soil = at_least(unrusted(bare, rust, kind == Some(GroundKind::Airless)), sand_albedo(cover));
        let leaves = if woods { WOODS_LEAVES[k] } else { 1.0 };
        let turns = if woods && k == 1 { autumn } else { ALIKE };
        let forest = of(lc.forest, 1.3);
        let canopy: V3 = core::array::from_fn(|i| forest[i] * turns[i] * leaves + (soil[i] * 0.5 + BARE_BRANCHES[i] * 0.5) * (1.0 - leaves));
        let plants = straw.map_or(grass, |s| mix(grass, hex(STRAW), s[k]));
        let plants = core::array::from_fn(|i| plants[i] * year.map_or(1.0, |y| y[k][i]));
        let own = [plants, canopy, soil];
        let [plants, canopy, soil] = tint.map_or(own, |t| core::array::from_fn(|n| core::array::from_fn(|i| own[n][i] * t[n][i])));
        [plants, canopy, if cover == Cover::Mangrove { at_least(soil, MUD) } else { soil }]
    })
}

/// °C now under which snow lies, as the land is drawn (cover.ts `SNOW`); from none to all of it, so many degrees to either side (`made/ground.wgsl` `snowNow_`).
pub const SNOWS: f64 = -1.0;
const SNOWS_OVER: f64 = 0.3;

/// The world's year: its north's season, 1 in the middle of its summer, -1 of its winter (the frame's `u_season`); whether snow falls there at all.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Year {
    pub season: f64,
    pub snows: bool,
}
impl Year {
    /// A world's, at its north's season. (A Mars's frost is not told as snow.)
    pub fn of(p: &Placed, season: f64) -> Year {
        Year { season, snows: has_water(&p.gate.env) }
    }
    /// A world's, so many years from the middle of its north's summer, as the moment's light keeps it (`Hour::season`): that told to `of` was taken for how much
    /// of a summer it was, and snow was sought, and prints kept, by the wrong half of the year (ticket 302).
    pub fn now(p: &Placed, years: f64) -> Year {
        Year::at(years, has_water(&p.gate.env))
    }
    /// So many years from the middle of its north's summer (`Hour::season`).
    pub fn at(years: f64, snows: bool) -> Year {
        Year { season: cos(2.0 * PI * years), snows }
    }
}
/// How warm a place is now, °C: its year's mean and its half of the planet's season, as its colours are drawn by.
pub fn warmth(h: &Here, year: Year) -> f64 {
    let (summer, half) = (f64::from(h.summer), f64::from(h.half));
    summer - half + half * (2.0 * north_of(h.north) - 1.0) * year.season
}
/// Whether snow lies there now. (Not told: a flow still hot, a spring's warm ground, on which none is drawn.)
pub fn snowed(h: &Here, year: Year) -> bool {
    year.snows && warmth(h, year) < SNOWS
}
/// How much of the ground its snow whitens now, 0 to 1.
pub fn snow_on(h: &Here, year: Year) -> f64 {
    if year.snows { 1.0 - smooth(SNOWS - SNOWS_OVER, SNOWS + SNOWS_OVER, warmth(h, year)) } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cover's plants are its grass: its green in its greenest season, dried towards its kinds' straw as far as the land's seasons dry it, no greener in
    /// winter than in autumn; a meadow's and a steppe's by their own year; a cover grass takes half of, half its own; its trees' and its soil's tones its own.
    #[test]
    fn a_cover_s_plants_are_its_grass() {
        let grass = CoverGrass { green: [0.3, 0.4, 0.2], straw: [0.7, 0.6, 0.4] };
        let to = hex(STRAW);
        let land: [V3; 4] = [[0.2, 0.5, 0.1], mix([0.2, 0.5, 0.1], to, 0.5), mix([0.2, 0.5, 0.1], to, 0.3), [0.2, 0.5, 0.1]];
        let four = || land.map(|p| [p, [0.1; 3], [0.3; 3]]);
        let near = |a: V3, b: V3| (0..3).all(|i| (a[i] - b[i]).abs() < 1e-9);
        let straw = |by: f64| mix(grass.green, grass.straw, by);
        for (cover, dry) in [(Cover::GreenRibbon, [0.0, 0.5, 0.5, 0.0]), (Cover::Map(Q::Meadows), [0.0, 0.25, 0.55, 0.12])] {
            let mut all = four();
            grown(&mut all, cover, grass, 1.0);
            assert!((0..4).all(|k| near(all[k][0], straw(dry[k]))), "{all:?}");
            assert!(all.iter().all(|s| s[1] == [0.1; 3] && s[2] == [0.3; 3]));
        }
        let mut half = four();
        grown(&mut half, Cover::Map(Q::Steppe), grass, 0.5);
        assert!(near(half[0][0], mix(land[0], straw(0.3), 0.5)));
        let mut none = four();
        grown(&mut none, Cover::Map(Q::Jungle), grass, 0.0);
        assert_eq!(none, four());
    }

    /// A mangrove's mud is told dry, for the ground's rules wet it: at a twentieth of the light it came out black (ticket 229).
    #[test]
    fn a_mangrove_s_mud_is_told_dry() {
        for seed in 1..=200 {
            let soil = seasons_of(&rules::environment::seeded_planet(seed), seed, Cover::Mangrove, ALIKE)[0][2];
            assert!((MUD - 1e-9..0.25).contains(&lum(soil.map(reflects))), "world {seed}: {soil:?}");
        }
    }
}
