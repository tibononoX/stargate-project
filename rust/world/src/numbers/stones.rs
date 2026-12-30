//! A world's stones as its rules are told of them (the plant maker's slice 5, docs/plant-maker-plan/06-stones.md, 13): the ways stones came to its grounds,
//! each with its covers and its climate there (`super::grounds`); the kinds they call for (`forms::rocks::kinds::stones`); their five rows a kind at the end
//! of its block (`stoneTop_`, `stoneKinds_`, world/rules/world.wgsl), which the rules lay them by (world/rules/stonePlaces.wgsl), and one of those too
//! small to be things (`stoneUnder_`), which its ground is painted with by the same rule (world/rules/stonesUnder.wgsl); read back from the block by
//! kind, so that the processor's things are as big as the rules made them (`super::sown`).
pub use ::forms::rocks::kinds::Stone;
use ::forms::rocks::kinds::{MOST, Way, stones_in, whose};
pub use ::forms::rocks::laws::BIG;
use ::forms::rocks::laws::{CAPS, Lot};
use ::forms::things::{STONES, stone_of};
use base::sums::{log, pow};

use super::covers::{COVERS, covers_of};
use super::grounds::{Laid, grounds_of};
use super::{Whose, four};
use crate::given::World_;
use crate::map::GlobeMap;
use crate::map::covers::QuickBiome as Q;

/// Rows a kind, and all a world's.
const EACH: usize = 5;
pub const ROWS: usize = EACH * MOST;

/// How a way's stones lie over its covers (world/rules/stonesUnder.wgsl `stoneLies_`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pattern {
    /// In stony patches, as their cover is stony.
    Patches = 0,
    /// The same, more of them on a slope.
    Bedrock = 1,
    Crater = 2,
    /// On steep slopes and under them.
    Steep = 3,
    /// On a river's gravel.
    Gravel = 4,
    /// In frost's rings.
    Rings = 5,
    /// By the sea.
    Shore = 6,
    /// Anywhere on its covers.
    Even = 7,
    /// Where ice stands (world/rules/iceStands.wgsl); round what stands there.
    Stands = 8,
    Shed = 9,
    /// Alone, where its stony ground is fairly level.
    Alone = 10,
}
const fn pattern(way: Way) -> Pattern {
    match way {
        Way::InPlace => Pattern::Bedrock,
        Way::Field | Way::OldCrater | Way::Wind => Pattern::Patches,
        Way::Fallen => Pattern::Steep,
        Way::River => Pattern::Gravel,
        Way::Shore => Pattern::Shore,
        Way::Frost => Pattern::Rings,
        Way::Crater => Pattern::Crater,
        Way::Ice | Way::Lava => Pattern::Even,
        Way::Tower | Way::Blade => Pattern::Stands,
        Way::Block => Pattern::Shed,
        Way::Arch | Way::Shelter => Pattern::Alone,
    }
}
/// Whether a way's stones gather in groups (world/rules/clusters.wgsl): not the wind's pavement, close and even; nor frost's, in rings; nor ice's, left
/// alone anywhere; nor what stands on ice, in crowds of its own; nor what is left of a wall of rock.
const fn gathers(way: Way) -> bool {
    !matches!(way, Way::Wind | Way::Frost | Way::Ice | Way::Tower | Way::Blade | Way::Block | Way::Arch | Way::Shelter)
}
/// What tells a kind that gathers from its pattern, in their one number (world/rules/stonesUnder.wgsl).
const GATHERS: u32 = 16;

/// A world's own stones.
pub fn of_map(map: &GlobeMap, world: &Whose) -> Vec<Stone> {
    stones_in(world.seed, &grounds_of(map, &covers_of(map), world).grounds, &world.saved.rocks)
}

/// How much of its way's stones a kind is: all of them; where two rocks came the same way, the first two of three.
fn part(all: &[Stone], i: usize) -> f64 {
    let same: Vec<usize> = (0..all.len()).filter(|j| all[*j].way == all[i].way && all[*j].of == all[i].of).collect();
    if same.len() < 2 { 1.0 } else if same[0] == i { 0.65 } else { 0.35 }
}
/// How many of each kind a square metre of its way's ground holds, on the small cells and on the big ones: its law's. Where the ways of one cover have
/// more between them than a cell may hold (`CAPS`), each of them less, as much.
fn many(all: &[Stone], covers: &[u32]) -> Vec<[f64; 2]> {
    let own: Vec<[f64; 2]> = (0..all.len()).map(|i| all[i].lots.map(|l| l.map_or(0.0, |l| part(all, i) * l.many / 1e4))).collect();
    (0..all.len())
        .map(|i| {
            core::array::from_fn(|s| {
                let on = |bit: usize, k: usize| covers[k] >> bit & 1 == 1;
                // (Those that may lie together, a slope's with them: a crater's, a shore's and gravel's lie apart.)
                let even = |k: &usize| !matches!(pattern(all[*k].way), Pattern::Crater | Pattern::Shore | Pattern::Gravel);
                let most = (0..COVERS.len()).filter(|b| on(*b, i)).map(|b| (0..all.len()).filter(|k| on(b, *k)).filter(even).map(|k| own[k][s]).sum::<f64>()).fold(0.0, f64::max);
                let less = if even(&i) { (CAPS[s] / 1e4 / most.max(1e-9)).min(1.0) } else { 1.0 };
                own[i][s] * less
            })
        })
        .collect()
}
/// The covers each kind lies on, a bit each: those of its ways' grounds.
fn covers_on(all: &[Stone], laid: &Laid) -> Vec<u32> {
    let mut on = vec![0u32; all.len()];
    for (of, bits) in laid.on.iter().enumerate() {
        for k in whose(all, &laid.grounds, of) {
            on[k] |= bits;
        }
    }
    on
}
/// A block told of a world's stones.
pub fn laid(w: &mut World_, map: &GlobeMap, on: &[Option<Q>], world: &Whose) {
    let its = grounds_of(map, on, world);
    let all = stones_in(world.seed, &its.grounds, &world.saved.rocks);
    let covers = covers_on(&all, &its);
    let many = many(&all, &covers);
    let mut rows = [[0f32; 4]; ROWS];
    // (The most a cell holds: over every cover, the sum of its kinds' of each pattern.)
    let mut top = [[0f64; 5]; 2];
    for bit in 0..COVERS.len() {
        let mut here = [[0f64; 5]; 2];
        for (i, k) in all.iter().enumerate().filter(|(i, _)| covers[*i] >> bit & 1 == 1) {
            let col = match pattern(k.way) {
                Pattern::Patches | Pattern::Bedrock | Pattern::Shore | Pattern::Alone => 0,
                Pattern::Crater => 2,
                Pattern::Gravel => 3,
                Pattern::Steep | Pattern::Rings | Pattern::Even => 1,
                Pattern::Stands | Pattern::Shed => 4,
            };
            for (sum, m) in here.iter_mut().zip(many[i]) {
                sum[col] += m;
            }
        }
        for (t, h) in top.iter_mut().zip(here) {
            *t = core::array::from_fn(|k| t[k].max(h[k]));
        }
    }
    for (i, k) in all.iter().enumerate() {
        let [least, most] = k.sized;
        let by = log(most / least);
        let share = |size: f64| (log(size / least) / by).clamp(0.0, 1.0) as f32;
        let knots = |l: Option<Lot>| l.map_or([0.0; 4], |l| l.at.map(share));
        let ends = |l: Option<Lot>| l.map_or([0.0; 2], |l| [share(l.from), share(l.to)]);
        let ([small, big], [s, b]) = (many[i], k.lots);
        rows[EACH * i] = [least as f32, (most / least) as f32, small as f32, big as f32];
        rows[EACH * i + 1] = knots(s);
        rows[EACH * i + 2] = knots(b);
        rows[EACH * i + 3] = [ends(s)[0], ends(s)[1], ends(b)[0], ends(b)[1]];
        rows[EACH * i + 4] = [(covers[i] & 0xffff) as f32, (covers[i] >> 16) as f32, (pattern(k.way) as u32 + GATHERS * u32::from(gathers(k.way))) as f32, k.room() as f32];
    }
    (w.stoneMany_, w.stoneTop_, w.stoneKinds_) = (all.len() as f32, top.map(|t| four([0, 1, 2, 3].map(|k| t[k] as f32))), rows.map(four));
    w.stoneIce_ = four([top[0][4] as f32, top[1][4] as f32, f32::from(u8::from(all.iter().any(|k| k.way == Way::Blade))), 0.0]);
    w.stoneUnder_ = core::array::from_fn(|i| {
        let Some(k) = all.get(i) else { return four([0.0; 4]) };
        let [large, middle, small] = k.under.map(|v| (part(&all, i) * v) as f32);
        four([large, middle, small, k.round as f32])
    });
}
/// Which of a world's stones a kind of thing is, if one.
pub fn which(block: &World_, kind: usize) -> Option<usize> {
    stone_of(kind).filter(|i| (*i as f32) < block.stoneMany_)
}
/// How big one is, m, from the seven bits its rule writes.
pub fn size_of(block: &World_, kind: usize, written: u32) -> Option<f64> {
    let row = block.stoneKinds_[EACH * which(block, kind)?];
    Some(f64::from(row.x) * pow(f64::from(row.y), f64::from(written & 127) / 127.0))
}
/// The kinds' numbers, in their order.
pub const KINDS: [usize; MOST] = STONES;
