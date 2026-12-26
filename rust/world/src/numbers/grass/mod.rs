//! A world's own kinds of grass (the plant maker's slice 1, docs/plant-maker-plan/02-grasses.md, "A world's kinds, by its places"): its grassy
//! places read as its trees' are, gathered into niches (a cover's places that ask one form: the same path, the same side of the cold line, under its
//! trees or not); a kind for each niche of over 1 % of its grassy land, drawn by its own seed within what its places allow, the most unlike those
//! taken of some drawn; a smaller niche takes its likest's, and past `MOST` the rarest kind is folded into its likest. Each grassy cover's four
//! slots (a kind, its share, the summers it grows in) and its kind under trees, as the world's block tells the card.
mod forms;

use ::forms::grass::genes::{Family, Grass, Habit, MOST, ROWS, Section, TINTED};
use ::forms::place::TreeWorld;
use ::forms::species::seed_in;
use base::stream::Stream;
use base::sums::{log, round, smooth};

use self::forms::drawn;
pub use self::forms::{FORMS, Form, Forms, NAMES, ROWS as FORM_ROWS, form_drawn};
use super::RANGES;
use super::covers::{COVERS, Cover, beside, cell_areas};
use crate::map::climate::edge_of;
use crate::map::covers::{MapCovers, QuickBiome as Q, There};
use crate::map::ways::{CHANNELS, cell_of};
use crate::map::{GlobeMap, WET};

/// How much of each cover grass takes, by its number in `COVERS` (the land's `grassOf_`, world/rules/made/turf.wgsl: held to it by a test).
pub const GRASSY: [f64; 32] = {
    let mut g = [0.0; 32];
    (g[2], g[4], g[5], g[6], g[7], g[20], g[21], g[22], g[23]) = (1.0, 1.0, 1.0, 1.0, 1.0, 0.5, 1.0, 0.5, 0.3);
    // (A tussock moor's tussocks: it was bare brown soil all over, seen once bare rock lay on it no more, 2026-12-26.)
    g[19] = 0.6;
    (g[24], g[26], g[28], g[29], g[31]) = (1.0, 0.5, 1.0, 1.0, 0.35);
    g
};
/// A niche of over this share of a world's grassy land gets a kind of its own (~).
pub const OWN: f64 = 0.01;
/// So many kinds drawn for a niche, the most unlike those taken kept; room for them among its seeds.
const AMONG: u32 = 4;
const ROOM: u32 = 8;
/// The plant maker's salt for the world's own lines of its grass, with its seed (docs/plant-maker-plan/01, "Seeds already drawn"; a kind's own: `forms`).
const WORLD: u32 = 6000;
/// Bunches over `TALL_BUNCH` m only where the rain is over `TALL_RAIN` m a year (~).
pub const TALL_RAIN: f64 = 0.6;
pub const TALL_BUNCH: f64 = 0.3;
/// Bunches that hold so much of their ground and more stand in rings, their middles dead (~).
pub const RINGS: f64 = 0.66;
/// The mean year, °C, over which a world's grass takes the warm path (C4): 12.5 ± 3, by its seed [F153]; under the lowest, never.
pub const C4_LINE: [f64; 2] = [9.5, 15.5];
/// Its cold line, a summer, °C, by its seed (today's alpine turf's 8 to 11).
const COLD_LINE: [f64; 2] = [8.0, 11.0];
/// How much of a world's grass is grazed at the most (~: no animal of the game shows it).
const GRAZED: f64 = 0.5;
/// Wet so many times past its dry edge (Köppen's), and wetter as such; very cold, so far under its cold line, °C.
const WET_FROM: f64 = 1.5;
const WETS_MOST: f64 = 4.0;
const COLDEST: f64 = 3.0;
/// The summers a cover's slots span from end to end, °C.
const ALL: f64 = 100.0;
/// A cover too narrow for the map weighs so much of the cell it lies in, as the trees' (`roles_by`).
const NARROW: f64 = 0.02;
/// Under trees, grass grows so much of the open's (`turfAt`, turf.wgsl).
const UNDER: f64 = 0.2;
/// Two kinds less unlike than so much are twins.
pub const TWINS: f64 = 0.15;

/// What a cover's grass is like, as its kinds may take (02-grasses.md, "Covers ... Forms their kinds may take").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Meadow,
    Wood,
    Dry,
    Savanna,
    Cold,
    Wet,
    Salt,
}
/// A cover's group, by its number (`COVERS`); none for a cover without grass.
pub fn group_of(cover: usize) -> Option<Group> {
    Some(match COVERS.get(cover)? {
        Cover::Map(Q::Meadows) => Group::Meadow,
        Cover::Map(Q::Woods | Q::EvergreenForest | Q::TemperateRainforest) => Group::Wood,
        Cover::Map(Q::Steppe | Q::Mediterranean) | Cover::OldLava => Group::Dry,
        Cover::Map(Q::Savanna) => Group::Savanna,
        Cover::Map(Q::Tundra | Q::HeathAndMoor) | Cover::Bog => Group::Cold,
        Cover::Marsh | Cover::GreenRibbon => Group::Wet,
        Cover::SaltMarsh => Group::Salt,
        _ => return None,
    })
}
/// Whether a cover's trees stand as a wood, a shade grass under them.
pub fn wooded(cover: usize) -> bool {
    COVERS.get(cover).is_some_and(|c| c.wooded() >= 1.0)
}

/// A world's own lines: the mean year over which its grass takes the warm path, °C; its cold line, a summer, °C; how much of it is grazed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lines {
    pub c4: f64,
    pub cold: f64,
    pub grazed: f64,
}
impl Lines {
    pub fn of(seed: u32) -> Lines {
        let mut random = Stream::new(seed, WORLD);
        let [c4, cold] = [C4_LINE, COLD_LINE].map(|[lo, hi]| random.between(lo, hi));
        Lines { c4, cold, grazed: random.between(0.0, GRAZED) }
    }
    /// The warm path's line where the rain's season is so (Köppen's `term`, 0.14 even): lower where it rains in summer, higher where in winter.
    pub fn c4_at(&self, term: f64) -> f64 {
        let by = ((term - 0.14) / 0.14).clamp(-1.0, 1.0);
        (self.c4 - if by > 0.0 { 1.5 * by } else { 3.0 * by }).max(C4_LINE[0])
    }
}

/// A place as its grass feels it: its mean year and its summer (its warmest moment), °C; its rain, m a year; how wet, past its dry edge; its rain's
/// season (Köppen's `term`); its driest moment's share of its rain.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub mean: f64,
    pub summer: f64,
    pub rain: f64,
    pub wets: f64,
    pub term: f64,
    pub driest: f64,
}
/// A cover's places that ask one form: its cover's number (`COVERS`) and its group; its path, its side of the cold line, under trees or not; its share
/// of the world's grassy land, its places on the whole; its kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Niche {
    pub cover: usize,
    pub group: Group,
    pub c4: bool,
    pub cold: bool,
    pub shade: bool,
    pub share: f64,
    pub place: Place,
    pub kind: usize,
}
impl Niche {
    /// Its own number, which its kinds' seeds are drawn by: its cover's, then its side (cold, warm, the warm path, the shade).
    fn id(&self) -> u32 {
        4 * self.cover as u32 + if self.shade { 3 } else { u32::from(self.c4) + u32::from(!self.cold) }
    }
    pub fn dry_or_cold(&self) -> bool {
        matches!(self.group, Group::Dry | Group::Cold) || self.cold || self.place.wets < 1.0
    }
}
/// A cover's slot: its kind, its share, the summers it grows in from and to, °C.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub kind: usize,
    pub share: f64,
    pub from: f64,
    pub to: f64,
}
/// Where a kind was made: for a niche of this group, on the cold side of its line or not.
pub type Home = (Group, bool);
/// What a cover's grass is, its kinds by the share of the world's grassy land their niches hold on it (its open niches; its shaded ones where it has
/// none): their greens, their straws. What its ground's plants are made of (`sky::seasons`; docs/plant-maker-plan/14-colours.md).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoverGrass {
    pub green: [f64; 3],
    pub straw: [f64; 3],
}
/// A world's grass: its lines; its kinds, each with where it was made; its niches; each cover's slots, and its kind under trees; each cover's grass;
/// how much of its ground's colour and of straw each kind is seen as far off at three slants (measured on its pictures: [1, 0] each till they are).
#[derive(Clone, Debug)]
pub struct WorldGrass {
    pub lines: Lines,
    pub kinds: Vec<Grass>,
    pub homes: Vec<Home>,
    pub niches: Vec<Niche>,
    pub slots: [[Option<Slot>; 4]; 32],
    pub shade: [Option<usize>; 32],
    pub covers: [Option<CoverGrass>; 32],
    pub seen: Vec<[[f32; 2]; 3]>,
}

/// A world's grass (`grass_of`), its world to living things its own (its gravity, air and star, as its trees': `TreeWorld::of`).
pub fn grass_for(map: &GlobeMap, covers: &[Option<Q>], world: &super::Whose) -> Option<WorldGrass> {
    grass_with(map, covers, world.seed, &TreeWorld::of(world.env, world.system, world.body), &world.saved.grass)
}
/// A world's grass, from its map, its cells' covers (`covers_of`), its seed and its world as its trees see it (its gravity, g; its star's pigment
/// and light, its flares: `TreeWorld::of`); none where nothing grows.
pub fn grass_of(map: &GlobeMap, covers: &[Option<Q>], seed: u32, world: &TreeWorld) -> Option<WorldGrass> {
    grass_with(map, covers, seed, world, &FORMS)
}
/// The same from forms of its own (`Forms`: the code's with those saved laid over).
pub fn grass_with(map: &GlobeMap, covers: &[Option<Q>], seed: u32, world: &TreeWorld, forms: &Forms) -> Option<WorldGrass> {
    if map.kit.no_water > 0.5 || map.kit.no_plants > 0.5 {
        return None;
    }
    let lines = Lines::of(seed);
    let read = read(map, covers, &lines);
    let mut niches = niches_of(&read);
    if niches.is_empty() {
        return None;
    }
    let (mut kinds, mut homes) = (Vec::new(), Vec::new());
    for n in &mut niches {
        let takers: Vec<usize> = (0..kinds.len()).filter(|k| may_take(&kinds[*k], homes[*k], n)).collect();
        if n.share >= OWN || takers.is_empty() {
            n.kind = kinds.len();
            kinds.push(picked(n, (&lines, world, forms), seed, &kinds));
            homes.push((n.group, n.cold));
        } else {
            let own = drawn(n, (&lines, world, forms), seed_in(seed, ROOM * n.id()));
            n.kind = likest(&own, &takers, &kinds);
        }
    }
    fewer(&mut kinds, &mut homes, &mut niches);
    let (slots, shade) = slots_of(&niches, &read, &lines);
    let covers = covers_grass(&kinds, &niches);
    tinted(&mut kinds, &niches, &covers);
    kinds.iter_mut().for_each(|k| k.head_tone = dried(k.head_tone));
    let seen = vec![[[1.0, 0.0]; 3]; kinds.len()];
    Some(WorldGrass { lines, kinds, homes, niches, slots, shade, covers, seen })
}

/// Each cover's grass: its kinds' greens and straws by the shares their niches hold on it, its open ones' (its shaded ones' where it has none).
fn covers_grass(kinds: &[Grass], niches: &[Niche]) -> [Option<CoverGrass>; 32] {
    std::array::from_fn(|c| {
        let on = |shade: bool| niches.iter().filter(move |n| n.cover == c && n.shade == shade && n.share > 0.0);
        let side = on(false).next().is_none();
        let all: f64 = on(side).map(|n| n.share).sum();
        if all <= 0.0 {
            return None;
        }
        let mean = |of: fn(&Grass) -> [f64; 3]| -> [f64; 3] { on(side).fold([0.0; 3], |sum, n| std::array::from_fn(|i| sum[i] + n.share / all * of(&kinds[n.kind])[i])) };
        Some(CoverGrass { green: mean(|g| g.green), straw: mean(|g| g.straw) })
    })
}
/// Each kind's tint: its green over the grass of its home cover (where its niches hold most), so its blades there are its own colour.
fn tinted(kinds: &mut [Grass], niches: &[Niche], covers: &[Option<CoverGrass>; 32]) {
    for (k, g) in kinds.iter_mut().enumerate() {
        let held = |c: usize| niches.iter().filter(|n| n.kind == k && n.cover == c).map(|n| n.share).sum::<f64>();
        let home = (0..32).filter(|c| covers[*c].is_some()).max_by(|a, b| held(*a).total_cmp(&held(*b)));
        if let Some(on) = home.and_then(|c| covers[c]) {
            g.tint = std::array::from_fn(|i| (g.green[i] / on.green[i].max(0.01)).clamp(0.0, TINTED));
        }
    }
}

/// How bright a head without a hue of its own is at the most, by the eye: a third of the light given back, as dry grass gives; a gold one more. (A
/// silver one was at 0.79, 0.6 of the light, near snow's: a wood's floor was white with them, World 27, 2026-12-24.)
pub const HEAD_LIGHT: f64 = 0.6;
/// A head's colour as it is shown: one too bright duller, and a little warmer (straw, not chalk). Laid on once a world's kinds are chosen: they are told
/// apart by their heads' colours too, and a world would have had others.
fn dried(c: [f64; 3]) -> [f64; 3] {
    let over = (head_light(c) / head_most(c)).max(1.0);
    let warm = ((over - 1.0) / 0.1).min(1.0);
    std::array::from_fn(|i| c[i] / over * (1.0 - [0.0, 0.02, 0.09][i] * warm))
}
/// The brightest it may be, by how far from grey it is.
pub fn head_most(c: [f64; 3]) -> f64 {
    HEAD_LIGHT + 0.4 * (c.iter().fold(0.0, |m: f64, v| m.max(*v)) - c.iter().fold(1.0, |m: f64, v| m.min(*v)))
}
pub fn head_light(c: [f64; 3]) -> f64 {
    0.3 * c[0] + 0.55 * c[1] + 0.15 * c[2]
}

/// What a niche's places add up to: their weight, then each of a place's numbers by it.
#[derive(Clone, Copy, Default)]
struct Sum([f64; 7]);
impl Sum {
    fn add(&mut self, w: f64, p: &Place) {
        for (sum, v) in self.0.iter_mut().zip([1.0, p.mean, p.summer, p.rain, p.wets, p.term, p.driest]) {
            *sum += w * v;
        }
    }
    fn place(&self) -> Place {
        let [w, rest @ ..] = self.0;
        let [mean, summer, rain, wets, term, driest] = rest.map(|v| v / w);
        Place { mean, summer, rain, wets, term, driest }
    }
}
/// Its grassy places, by cover and by side (cold, warm, the warm path, the shade); where each cover's warm path begins, a summer by its weight.
struct Read {
    sums: [[Sum; 4]; 32],
    split: [[f64; 2]; 32],
}
impl Read {
    /// A place of a cover, of so much land; `narrow`: of a cover narrower than the map's cells, by water, whose rain is not what waters it.
    fn add(&mut self, (cover, narrow): (usize, bool), w: f64, p: &Place, lines: &Lines) {
        let w = w * GRASSY[cover] * grows(p, narrow);
        if w <= 0.0 {
            return;
        }
        let open = if wooded(cover) { COVERS[cover].open() } else { 1.0 };
        if open < 1.0 {
            self.sums[cover][3].add(w * (1.0 - open) * UNDER, p);
        }
        let line = lines.c4_at(p.term);
        let side = if p.summer < lines.cold { 0 } else if p.mean > line { 2 } else { 1 };
        self.sums[cover][side].add(w * open, p);
        if side > 0 {
            self.split[cover][0] += w * open * (line + p.summer - p.mean);
            self.split[cover][1] += w * open;
        }
    }
}

/// Every so many of the map's cells (as the trees' `roles_by`), each by its area: its covers at its own height, on its ridges and in its valleys,
/// and the narrow ones beside it; a cover of the map met in none of those, all its cells; old lava by its live volcanoes.
fn read(map: &GlobeMap, covers: &[Option<Q>], lines: &Lines) -> Read {
    let areas = cell_areas(map.size);
    let area = |c: usize| f64::from(areas[c % areas.len()]);
    let every = 1f64.max(round(covers.len() as f64 / 9000.0)) as usize;
    let by = MapCovers::new(&map.kit);
    let mut r = Read { sums: [[Sum::default(); 4]; 32], split: [[0.0; 2]; 32] };
    for (c, on) in covers.iter().enumerate().step_by(every) {
        let Some(on) = *on else { continue };
        for (q, p, w) in heights(map, c, on, &by) {
            if let Some(k) = number(Cover::Map(q)) {
                r.add((k, false), w * area(c), &p, lines);
            }
        }
        let p = place_at(map, c, 0.0);
        for k in narrow(map, c, on, &p) {
            r.add((k, true), NARROW * area(c), &p, lines);
        }
    }
    let unmet: Vec<usize> = (0..COVERS.len()).filter(|k| GRASSY[*k] > 0.0 && r.sums[*k].iter().all(|s| s.0[0] == 0.0)).collect();
    for (c, on) in covers.iter().enumerate() {
        if let Some(k) = (*on).and_then(|q| number(Cover::Map(q))).filter(|k| unmet.contains(k)) {
            // (Met where grass hardly grows alone, as a cold moor may be: its kinds are its least place's that has any.)
            let p = place_at(map, c, 0.0);
            r.add((k, false), area(c), &Place { summer: p.summer.max(3.5), wets: p.wets.max(0.5), ..p }, lines);
        }
    }
    if let Some(lava) = number(Cover::OldLava) {
        for fire in &map.fires {
            let c = cell_of(fire.at, map.size);
            if covers.get(c).is_some_and(Option::is_some) {
                r.add((lava, false), NARROW * area(c), &place_at(map, c, 0.0), lines);
            }
        }
    }
    r
}
/// How much grass grows in a place, 0 to 1: none with no summer to grow in, thin where it is dry (today's `grassyHere`); by water, as much as the
/// summer lets.
fn grows(p: &Place, narrow: bool) -> f64 {
    smooth(3.0, 7.0, p.summer) * if narrow { 1.0 } else { smooth(0.35, 1.3, p.wets) }
}
fn number(cover: Cover) -> Option<usize> {
    COVERS.iter().position(|c| *c == cover)
}
/// A cell's place, so many m over its own height: its warmth by how fast its air cools.
fn place_at(map: &GlobeMap, c: usize, up: f64) -> Place {
    let at = |list: &[f32], k: usize| f64::from(list[CHANNELS * c + k]);
    let mean = at(&map.cells, 1) - map.land.lapse * up / 1000.0;
    let (rain, half, term, driest) = (at(&map.cells, 2), at(&map.climate, 0), at(&map.climate, 1), at(&map.climate, 2));
    Place { mean, summer: mean + half, rain, wets: (rain / edge_of(mean, term)).min(WETS_MOST), term, driest }
}
/// A cell's covers: its own at its height, and where it is mountainous (its ranges some `RANGES` m high where all mountains) those on its ridges and
/// in its valleys by the land's own rule; each with its place and its share of the cell.
fn heights(map: &GlobeMap, c: usize, on: Q, by: &MapCovers) -> [(Q, Place, f64); 3] {
    let at = |k: usize| f64::from(map.cells[CHANNELS * c + k]);
    let (high, belts) = (at(0), at(3).clamp(0.0, 1.0));
    let own = place_at(map, c, 0.0);
    if belts < 0.05 {
        return [(on, own, 1.0), (on, own, 0.0), (on, own, 0.0)];
    }
    let other = |by_m: f64| {
        // (Never under its sea.)
        let up = (high + by_m).max(2.0) - high;
        let p = place_at(map, c, up);
        let climate = [p.summer - p.mean, p.term, p.driest, 0.0];
        (by.cover_at(&There { above: high + up, warm: p.mean, rain: p.rain, climate, belts }), p, 0.25)
    };
    let d = 0.5 * RANGES * belts;
    [(on, own, 0.5), other(-d), other(d)]
}
/// The narrow covers (on no map) by a map's cell of cover `on`: its marsh, its bog, its green ribbons where they lie beside it (`beside`), its salt marsh
/// on its coast, where the winter is too cold for mangroves (cover.wgsl).
fn narrow(map: &GlobeMap, c: usize, on: Q, p: &Place) -> impl Iterator<Item = usize> {
    let coast = map.wet.get(WET * c) == Some(&0.0);
    let by = |cover: Cover| beside(cover).contains(&on);
    let winter = 2.0 * p.mean - p.summer;
    let here = [
        (Cover::Marsh, by(Cover::Marsh) && p.mean >= 3.0),
        (Cover::Bog, by(Cover::Bog)),
        (Cover::GreenRibbon, by(Cover::GreenRibbon)),
        (Cover::SaltMarsh, coast && winter < 18.0 && p.wets > 0.5),
    ];
    here.into_iter().filter(|(_, is)| *is).filter_map(|(cover, _)| number(cover))
}
/// Its niches, the largest first.
fn niches_of(r: &Read) -> Vec<Niche> {
    let all = r.sums.iter().flatten().fold(0.0, |sum, s| sum + s.0[0]);
    let mut out = Vec::new();
    for (cover, sides) in r.sums.iter().enumerate() {
        let Some(group) = group_of(cover) else { continue };
        for (side, s) in sides.iter().enumerate().filter(|(_, s)| s.0[0] > 0.0) {
            let share = s.0[0] / all;
            out.push(Niche { cover, group, c4: side == 2, cold: side == 0, shade: side == 3, share, place: s.place(), kind: 0 });
        }
    }
    out.sort_by(|a, b| b.share.total_cmp(&a.share).then(a.id().cmp(&b.id())));
    out
}

/// Whether a kind made for a niche (`home`) may grow in another: of the same group or an akin one, or both on the cold side of the line in open
/// land; in the shade or not as it is; its form fitting its places.
pub fn may_take(kind: &Grass, (home, made_cold): Home, n: &Niche) -> bool {
    use Group::{Cold, Dry, Meadow, Savanna, Wet, Wood};
    let pair = (home, n.group);
    let akin = home == n.group || matches!(pair, (Meadow, Wood) | (Wood, Meadow) | (Dry, Savanna) | (Savanna, Dry) | (Cold, Wet) | (Wet, Cold));
    let open = |g: Group| matches!(g, Meadow | Wood | Cold | Dry);
    let cold = made_cold && n.cold && open(home) && open(n.group);
    (akin || cold) && kind.shade == n.shade && fits(kind, n)
}
/// Whether a kind's form fits a niche's places (part 02, "Tested"): the warm path only where the mean year is over `C4_LINE`'s lowest; sedges and
/// rushes only on wet or cold covers; rolled leaves and bunches in rings only where dry or cold; tall bunches only where the rain is over
/// `TALL_RAIN`; on a salt marsh one level.
pub fn fits(kind: &Grass, n: &Niche) -> bool {
    (!kind.c4 || n.place.mean > C4_LINE[0])
        && (kind.family == Family::Grass || matches!(n.group, Group::Cold | Group::Wet))
        && (!dry_form(kind) || n.dry_or_cold())
        && (!tall_bunch(kind) || n.place.rain > TALL_RAIN)
        && (n.group != Group::Salt || one_level(kind))
        && (!kind.shade || n.shade)
}
/// Leaves rolled into bristles or rolling much when dry, or bunches in rings.
pub fn dry_form(g: &Grass) -> bool {
    g.section == Section::Rolled || g.rolls > 0.5 || g.clumps >= RINGS
}
pub fn tall_bunch(g: &Grass) -> bool {
    g.habit == Habit::Bunch && g.tall > TALL_BUNCH
}
/// A sward of one level: a sod, hardly in bunches, its blades stiff.
pub fn one_level(g: &Grass) -> bool {
    g.habit == Habit::Sod && g.clumps <= 0.1 && g.lean <= 0.6
}
/// How unlike two kinds are: their sizes by their ratios (three times, 1), their shares, their forms, their colours.
pub fn unlike(a: &Grass, b: &Grass) -> f64 {
    let ratio = |x: f64, y: f64| log(x / y).abs() / log(3.0);
    let far = |x: [f64; 3], y: [f64; 3]| x.iter().zip(&y).fold(0.0, |sum, (p, q)| sum + (p - q).abs());
    let other = |same: bool, w: f64| if same { 0.0 } else { w };
    let sizes = ratio(a.tall, b.tall) + ratio(a.thick, b.thick) + ratio(a.wide, b.wide) + (a.clumps - b.clumps).abs() / 0.9 + (a.lean - b.lean).abs() / 1.35;
    let shares = 2.5 * ((a.heads - b.heads).abs() + (a.dead - b.dead).abs()) + 0.5 * (a.rolls - b.rolls).abs() + 0.3 * (a.awns - b.awns).abs();
    let forms = other(a.family == b.family, 1.0) + other(a.habit == b.habit, 0.5) + other(a.section == b.section, 0.5) + other(a.head == b.head, 0.3);
    sizes + shares + forms + other(a.c4 == b.c4, 0.3) + 2.0 * far(a.green, b.green) + far(a.straw, b.straw) + 0.5 * far(a.head_tone, b.head_tone)
}
/// Of some drawn for a niche, the most unlike those taken (the first where none is).
fn picked(n: &Niche, world: (&Lines, &TreeWorld, &Forms), seed: u32, kinds: &[Grass]) -> Grass {
    let nearest = |g: &Grass| kinds.iter().fold(f64::INFINITY, |least, k| least.min(unlike(g, k)));
    let first = drawn(n, world, seed_in(seed, ROOM * n.id()));
    (1..AMONG).map(|k| drawn(n, world, seed_in(seed, ROOM * n.id() + k))).fold(first, |best, g| if nearest(&g) > nearest(&best) { g } else { best })
}
fn likest(own: &Grass, takers: &[usize], kinds: &[Grass]) -> usize {
    takers.iter().copied().min_by(|a, b| unlike(own, &kinds[*a]).total_cmp(&unlike(own, &kinds[*b]))).unwrap_or(0)
}
/// Past `MOST`, the rarest kind whose niches another may all take is folded into the likest such (none may: the rarest into its likest of its shade).
fn fewer(kinds: &mut Vec<Grass>, homes: &mut Vec<Home>, niches: &mut [Niche]) {
    while kinds.len() > MOST {
        let weight = |k: usize| niches.iter().filter(|n| n.kind == k).fold(0.0, |sum, n| sum + n.share);
        let mut rarest: Vec<usize> = (0..kinds.len()).collect();
        rarest.sort_by(|a, b| weight(*a).total_cmp(&weight(*b)));
        let takers = |k: usize, all: bool| -> Vec<usize> {
            let ok = |j: usize| j != k && (if all { niches.iter().filter(|n| n.kind == k).all(|n| may_take(&kinds[j], homes[j], n)) } else { kinds[j].shade == kinds[k].shade });
            (0..kinds.len()).filter(|j| ok(*j)).collect()
        };
        let fold = rarest.iter().find_map(|&k| Some(k).zip(Some(takers(k, true)).filter(|t| !t.is_empty())));
        let (k, into) = fold.unwrap_or_else(|| (rarest[0], takers(rarest[0], false)));
        let into = if into.is_empty() { (0..kinds.len()).filter(|j| *j != k).collect() } else { into };
        let j = likest(&kinds[k], &into, kinds);
        for n in niches.iter_mut() {
            n.kind = if n.kind == k { j } else { n.kind };
            n.kind -= usize::from(n.kind > k);
        }
        kinds.remove(k);
        homes.remove(k);
    }
}
/// Each cover's slots, by its open niches from the coldest summers to the warmest, each spanning its own, the first from the coldest and the last to
/// the warmest; and its kind under trees. A grassy cover met in none of its places takes those of the most of an akin one's (a wooded one's
/// shade kind too), so that no grass is lost where its ground says some.
fn slots_of(niches: &[Niche], r: &Read, lines: &Lines) -> ([[Option<Slot>; 4]; 32], [Option<usize>; 32]) {
    let (mut slots, mut shade): ([[Option<Slot>; 4]; 32], [Option<usize>; 32]) = ([[None; 4]; 32], [None; 32]);
    for (cover, (slot, under)) in slots.iter_mut().zip(&mut shade).enumerate() {
        let mut open: Vec<&Niche> = niches.iter().filter(|n| n.cover == cover && !n.shade).collect();
        open.sort_by_key(|n| n.id());
        let [sum, w] = r.split[cover];
        let split = if w > 0.0 { (sum / w).max(lines.cold) } else { lines.cold };
        let (mut from, mut k) = (-ALL, 0usize);
        for (i, n) in open.iter().enumerate() {
            let to = match open.get(i + 1) {
                None => ALL,
                Some(next) if next.c4 && !n.cold => split,
                Some(_) => lines.cold,
            };
            match k.checked_sub(1).and_then(|last| slot[last].as_mut()) {
                // (None where its line leaves it no summers: its places' warm path begins where its cold line is.)
                _ if to <= from => continue,
                Some(last) if last.kind == n.kind => last.to = to,
                _ => {
                    slot[k] = Some(Slot { kind: n.kind, share: 1.0, from, to });
                    k += 1;
                }
            }
            from = to;
        }
        *under = niches.iter().find(|n| n.cover == cover && n.shade).map(|n| n.kind);
    }
    let share = |cover: usize| niches.iter().filter(|n| n.cover == cover).fold(0.0, |sum, n| sum + n.share);
    for cover in (0..COVERS.len()).filter(|k| GRASSY[*k] > 0.0) {
        let Some(group) = group_of(cover) else { continue };
        let akin = |o: &usize| group_of(*o).is_some_and(|g| g == group || matches!((g, group), (Group::Meadow | Group::Wood, Group::Meadow | Group::Wood)));
        let most = |of: &dyn Fn(usize) -> bool| (0..COVERS.len()).filter(|o| of(*o)).max_by(|a, b| share(*a).total_cmp(&share(*b)));
        let (open, under) = (most(&|o| akin(&o) && slots[o][0].is_some()), most(&|o| shade[o].is_some()));
        if slots[cover][0].is_none()
            && let Some(o) = open
        {
            slots[cover] = slots[o];
        }
        if wooded(cover)
            && shade[cover].is_none()
            && let Some(o) = under
        {
            shade[cover] = shade[o];
        }
    }
    (slots, shade)
}

impl WorldGrass {
    /// The form kind `k` was drawn from (its place in `FORMS`), the world's `seed` given: its own niche found by its seed among `picked`'s draws.
    /// None past its kinds. What the Ascended Editor's Grass tab lists a world's kinds by; nothing made reads it.
    pub fn form_of_kind(&self, k: usize, seed: u32) -> Option<usize> {
        let g = self.kinds.get(k)?;
        let own = |n: &&Niche| (0..AMONG).any(|j| seed_in(seed, ROOM * n.id() + j) == g.seed);
        self.niches.iter().filter(|n| n.kind == k).find(own).map(|n| form_drawn(n, &self.lines, g.seed))
    }
    /// What the world's block holds of it: how many kinds; each kind's eight rows; each cover's four slots (its kind and 1, its share, its summers
    /// from and to, °C); each cover's kind under trees and 1, four covers a row (`world/rules/world.wgsl`, `grassMany_` to `grassShade_`).
    pub fn rows(&self) -> (f32, [[f32; 4]; MOST * ROWS], [[f32; 4]; 128], [[f32; 4]; 8]) {
        let mut kinds = [[0.0; 4]; MOST * ROWS];
        for (k, (g, seen)) in self.kinds.iter().zip(&self.seen).enumerate().take(MOST) {
            kinds[ROWS * k..][..ROWS].copy_from_slice(&g.rows(*seen));
        }
        let mut slots = [[0.0; 4]; 128];
        for (c, cover) in self.slots.iter().enumerate() {
            for (s, slot) in cover.iter().enumerate() {
                slots[4 * c + s] = slot.map_or([0.0; 4], |s| [(s.kind + 1) as f32, s.share as f32, s.from as f32, s.to as f32]);
            }
        }
        let mut shade = [[0.0; 4]; 8];
        for (c, kind) in self.shade.iter().enumerate() {
            shade[c / 4][c % 4] = kind.map_or(0.0, |k| (k + 1) as f32);
        }
        (self.kinds.len().min(MOST) as f32, kinds, slots, shade)
    }
}
/// How far apart, radians, the places `where_grows` gives are at the least.
const SPREAD: f64 = 0.05;

/// Where a kind of a world's grass grows (its slot's summers holding a cell's, or under the trees of a wooded cover), as the Nature Viewer goes
/// there: its cells' middles, latitude and longitude in degrees east as `--at` takes them (`seed` the world's own), each some 290 km from the
/// others at least; first those whose eight neighbours are of its cover too, then where its summer is the middle of its slot's; at most `most`.
pub fn where_grows(map: &GlobeMap, covers: &[Option<Q>], grass: &WorldGrass, seed: u32, kind: usize, most: usize) -> Vec<[f64; 2]> {
    use crate::map::ways::{cell_around, face_way};
    let n = map.size;
    let mut found: Vec<(bool, f64, usize, [f64; 3])> = Vec::new();
    for c in 0..covers.len() {
        let Some(q) = covers[c] else { continue };
        let Some(cover) = number(Cover::Map(q)) else { continue };
        let p = place_at(map, c, 0.0);
        let slot = grass.slots[cover].iter().flatten().find(|s| (s.from..s.to).contains(&p.summer));
        let shade = wooded(cover) && grass.shade[cover] == Some(kind);
        if !(shade || slot.is_some_and(|s| s.kind == kind)) || grows(&p, false) < 0.25 {
            continue;
        }
        let (face, j, i) = (c / (n * n), (c / n) % n, c % n);
        let (i, j) = (i as i32, j as i32);
        let whole = (-1..=1).all(|a| (-1..=1).all(|b| covers.get(cell_around(face, i + a, j + b, n)).copied().flatten() == Some(q)));
        // (Its slot's summers held to a hundred degrees each side: the middle of those it has.)
        let off = slot.map_or(0.0, |s| (p.summer - (s.from.max(p.summer - 10.0) + s.to.min(p.summer + 10.0)) / 2.0).abs());
        let way = face_way(face, (f64::from(i) + 0.5) / n as f64, (f64::from(j) + 0.5) / n as f64);
        found.push((whole, off, c, way));
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut kept: Vec<[f64; 3]> = Vec::new();
    for (_, _, _, way) in found {
        if kept.len() == most {
            break;
        }
        if kept.iter().all(|k| crate::map::ways::angle(*k, way) >= SPREAD) {
            kept.push(way);
        }
    }
    kept.into_iter().map(|w| crate::other_world::lat_lon_on_planet(seed, w).map(f64::to_degrees)).collect()
}
/// The block's grass of a world that may have none: none, all 0.
pub fn rows_of(grass: Option<&WorldGrass>) -> (f32, [[f32; 4]; MOST * ROWS], [[f32; 4]; 128], [[f32; 4]; 8]) {
    grass.map_or((0.0, [[0.0; 4]; MOST * ROWS], [[0.0; 4]; 128], [[0.0; 4]; 8]), WorldGrass::rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Past sixteen kinds, the rarest are folded into their likest, every niche still with a kind; the commonest keep their own.
    #[test]
    fn past_sixteen_the_rarest_is_folded_into_its_likest() {
        let lines = Lines::of(7);
        let place = Place { mean: 8.0, summer: 16.0, rain: 0.8, wets: 2.0, term: 0.14, driest: 0.5 };
        let niche = |k: usize| Niche { cover: 5, group: Group::Meadow, c4: false, cold: false, shade: false, share: 0.2 - 0.005 * k as f64, place, kind: k };
        let mut niches: Vec<Niche> = (0..MOST + 4).map(niche).collect();
        // (An Earth's: its gravity, air and Sun.)
        let earth = TreeWorld { gravity: 1.0, pressure: 1.0, mass: 29.0, oxygen: 0.21, co2: 420.0, star: 5778.0, sun: 1.0, harsh: 0.0 };
        let mut kinds: Vec<Grass> = niches.iter().map(|n| drawn(n, (&lines, &earth, &FORMS), seed_in(7, n.kind as u32))).collect();
        let mut homes = vec![(Group::Meadow, false); kinds.len()];
        fewer(&mut kinds, &mut homes, &mut niches);
        assert_eq!((kinds.len(), homes.len()), (MOST, MOST));
        assert!(niches[..MOST].iter().enumerate().all(|(k, n)| n.kind == k));
        assert!(niches[MOST..].iter().all(|n| n.kind < MOST));
    }
}
