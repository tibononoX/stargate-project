//! What a world's rules are told of it, once: the one block that all of them read, on the card and by the processor.
pub mod bamboo;
pub mod bushes;
pub mod cacti;
pub mod cacti_rows;
pub mod covers;
pub mod creeping;
pub mod family_rows;
pub mod fields;
pub mod fungi;
pub mod glows;
pub mod grass;
pub mod grounds;
pub mod herbs;
pub mod kinds;
pub mod names;
pub mod own_forms;
pub mod remains;
pub mod sown;
pub mod stones;
pub mod trees;

use std::f64::consts::PI;

use base::num::{V3, V4};
use base::stream::Stream;
use rules::environment::Environment;
use rules::system::{PlanetBody, StarSystem};

use self::covers::covers_of;
use self::grass::{WorldGrass, grass_for, rows_of};
use self::kinds::{CROWN, KINDS, NEVER_DEAD};
use self::trees::{WorldTrees, roles_by, trees_by_in, trees_of_in};
use crate::given::World_;
use crate::map::GlobeMap;
use crate::map::climate::sunward_of;
use crate::map::rolling::mid_shift;
use crate::map::ways::WARP;

/// What its makers read where nothing is saved over the code's: the code's own (`world::saved::CODE`).
pub use crate::saved::CODE as UNSAVED;
/// A world, as its numbers are worked out from it: its seed, its environment, its gate's star system, its body.
#[derive(Clone, Copy)]
pub struct Whose<'a> {
    pub seed: u32,
    pub env: &'a Environment,
    pub system: &'a StarSystem,
    pub body: &'a PlanetBody,
    /// What its makers read where the Ascended Editor saved over the code's (`world::saved::CODE` for the code's alone).
    pub saved: &'a crate::saved::Saved,
}

/// Roots a face's side has, steps a piece has, small things' cells in a tree's.
const ROOTS: f64 = 3.0;
const GRID: f64 = 32.0;
const FINE: i32 = 4;
/// A tree's cell's side at its widest, m; a block's, in cells.
const CELL: f64 = 5.6;
const BLOCK: f64 = 256.0;
/// m: the widest of its rolling land; of how cut it is.
const ROLLING: f64 = 80_000.0;
pub const CUT: f64 = 350_000.0;
/// How high its mountains' ridges stand over the valleys between them where its map says all mountains, m: about the relief of the Alps' or the Rockies' over
/// theirs some 10 to 30 km apart, 1 to 2 km. What its covers go by; over 0, its ridges are its squares' own, left between their streams, and its relief only
/// roughens them (rust-plan/18, A5: world/rules/relief.wgsl `roughened_`).
pub const RANGES: f64 = 1500.0;
/// How deep its mountains' side valleys are cut there, m (world/rules/gullies.wgsl `spursOf`: from ridge to floor 0.8 of it): the Alps' or the Rockies',
/// some 2 km apart, lie 500 to 1,000 m under the spurs between them.
pub const SPURS: f64 = 1000.0;
/// How thick its glaciers' ice stands at most over their valley's floor, m (9b, o: world/rules/glaciers.wgsl): the Alps' valley glaciers some 100 to 400 m
/// over their troughs' floors where they flow from their snow line, Aletsch some 900 at its thickest.
pub const GLACIERS: f64 = 300.0;
/// How deep its warm seas' banks' tops lie at the most under their surface, m (9b, p: world/rules/shallows.wgsl): the Bahamas' banks some 3 to 10 m.
pub const SHALLOWS: f64 = 9.0;
/// How far apart its lake districts' smallest lakes are, m: the last of the map's tiles' `DISTRICT_SCALES` (held to it: world/tests/meres.rs).
pub const MERES: f64 = 1000.0;
/// How many cells of its lake districts' smallest lattice a face's side has (9b, q: world/rules/meres.wgsl), as its map's tiles count them.
pub fn meres_of(radius: f64) -> f64 {
    base::sums::round((PI / 2.0) * radius / MERES).max(1.0)
}
/// How much water and frost have cut gullies down its slopes (rust-plan/13, N2: world/rules/gullies.wgsl): all of it where it has water; six tenths on a dry
/// world under some air, which had water once or still has frost (Mars' gullies and valley networks); none without air, whose slopes only craters shape.
pub fn gullies_of(no_water: f64, least_crater: f64) -> f64 {
    if least_crater < 1e-3 { 0.0 } else { 1.0 - 0.4 * no_water }
}
/// How far past its edge a piece's points go by its bend, of a step.
const BENT: f64 = 1.0 / 1024.0;

const fn four(v: [f32; 4]) -> V4<f32> {
    V4 { x: v[0], y: v[1], z: v[2], w: v[3] }
}
fn narrow<const N: usize>(v: [f64; N]) -> [f32; N] {
    v.map(|v| v as f32)
}
fn three(v: [f64; 3]) -> V3<f32> {
    let [x, y, z] = narrow(v);
    V3 { x, y, z }
}

/// How high and how wide the ground is pushed up round the gate's legs and the dialling device's, m; how ragged, in shapes so wide, how many times lower
/// against a leg's thin end, inside the ring, how much higher on one face; where its noise is read.
pub fn bulges_of(seed: u32) -> ([f64; 4], [f64; 4], f64) {
    let mut random = Stream::new(seed, 0xb01e);
    let mut pick = |lo: f64, hi: f64| random.between(lo, hi);
    let at = [pick(0.025, 0.07), pick(0.06, 0.13), pick(0.015, 0.045), pick(0.05, 0.1)];
    let look = [pick(0.3, 0.7), pick(0.1, 0.25), pick(3.0, 6.0), pick(-0.35, 0.35)];
    (at, look, (1000.0 * random.share()).floor())
}

/// How many of a tree's cells a face's side has: whole blocks, as the planet is big (m).
pub fn cells_of(radius: f64) -> f64 {
    (((PI / 2.0) * radius) / (CELL * BLOCK)).ceil() * BLOCK
}

/// Each kind's: how far its crown stands for, m, the shade it bears, whether it comes first, how much of it stands in the roof and the winter its climbers bear; and two kinds to a row, how many
/// are ancient, how many stand dead.
fn tree_rows(trees: Option<&WorldTrees>) -> ([[f32; 4]; 32], [[f32; 4]; 16]) {
    /// The widest a crown may stand for, m; how much of it does: their last shoots interlock.
    const WIDE: f64 = 11.0;
    const CROWN_OF: f64 = 0.87;
    let (mut own, mut elders) = ([[0f32; 4]; 32], [[0f32; 4]; 16]);
    for k in 0..KINDS {
        let reach = trees.map(|t| f64::from(t.reach[k])).filter(|r| *r > 0.0).map_or(CROWN[k], |r| CROWN_OF * r);
        let ways = trees.and_then(|t| t.species(k)).map_or([0.5, 0.5, 1.0], |s| [s.ways.shade, s.ways.first, s.ways.roof]);
        // (And the winter its climbers bear, two more a step: world/rules/creepPlaces.wgsl `treeCold_`.)
        let cold = trees.and_then(|t| t.whole(k)).map_or(0.0, |w| 2.0 * w.matter.climbers.map_or(0.0, |c| f64::from(c.tender(w.habit))));
        own[k] = narrow([WIDE.min(reach), ways[0], ways[1], ways[2].min(0.999) + cold]);
        let old = trees.map_or(if NEVER_DEAD.contains(&k) { [0.0, 0.0] } else { [0.007, 0.04] }, |t| [t.ancient[k], t.dead[k]]);
        elders[k / 2][2 * (k % 2)..][..2].copy_from_slice(&old);
    }
    (own, elders)
}

/// The block of a world, its planet's map made: its cells' covers read once, for its trees and its grass.
pub fn of(world: &Whose, map: &GlobeMap) -> World_ {
    let covers = covers_of(map);
    let forms = trees::forms_on(map, own_forms::forms_of(world.seed), &covers);
    let trees = trees_by_in(&roles_by(map, forms, &covers), (map, forms), world.seed, (world.env, world.system, world.body), world.saved);
    let grass = grass_for(map, &covers, world);
    let mut w = with(world, map, trees.as_ref(), grass.as_ref());
    fungi::laid(&mut w, &fungi::fungi_of(map, &covers, world));
    stones::laid(&mut w, map, &covers, world);
    bushes::laid(&mut w, &bushes::bushes_of(map, &covers, world));
    herbs::laid(&mut w, &herbs::herbs_of(map, &covers, world, grass.as_ref()));
    creeping::laid(&mut w, world.seed, trees.as_ref());
    fields::laid(&mut w, world.seed);
    w
}
/// A block's grass laid anew from a world's grass (none: none grows): how many kinds, their rows, each cover's slots, the kinds under trees. A
/// Saved read again by a running copy (`desk::meadowed`).
pub fn grass_laid(w: &mut World_, grass: Option<&WorldGrass>) {
    let (many, kinds, slots, shade) = rows_of(grass);
    w.grassMany_ = many;
    (w.grassKinds_, w.grassSlots_, w.grassShade_) = (kinds.map(four), slots.map(four), shade.map(four));
}
/// The same, its trees and its grass known, its mushrooms, its stones, its bushes and its small plants not told yet (each one's `laid`).
pub fn with(world: &Whose, map: &GlobeMap, trees: Option<&WorldTrees>, grass: Option<&WorldGrass>) -> World_ {
    let (own, elders) = tree_rows(trees);
    let (many, kinds, slots, shade) = rows_of(grass);
    let (low_many, low_kinds) = cacti::rows_of(trees.map_or(&[][..], |t| &t.low));
    // (Its map's sphere: a small moon's at its lowest place, `map::rock`; any other world's its own.)
    let radius = map.radius_km * 1000.0;
    let cells = cells_of(radius);
    let angle = PI / 2.0 / cells;
    let locked = world.env.day.locked.is_some();
    let (bulge, look, shift) = bulges_of(world.seed);
    let (kit, c) = (&map.kit, &map.craters);
    let forms = trees.map_or_else(|| own_forms::forms_of(world.seed), |t| t.forms);
    World_ {
        R_: radius as f32,
        twiceR_: (2.0 * radius) as f32,
        warpK_: (radius / WARP.size) as f32,
        midK_: (radius / ROLLING) as f32,
        midAt_: three(mid_shift(radius)),
        cutK_: (radius / CUT) as f32,
        sunward_: three(if locked { sunward_of(world.seed) } else { [0.0, 1.0, 0.0] }),
        locked_: if locked { 1.0 } else { 0.0 },
        globeUnder_: (-100.0 / radius) as f32,
        bentBy_: (BENT * (((2.0 * radius) / ROOTS) / GRID)) as f32,
        spacing_: ((2.0 * radius) / ROOTS / GRID) as f32,
        cellAngle_: angle as f32,
        perAngle_: (1.0 / angle) as f32,
        cells_: cells as i32,
        fineCells_: cells as i32 * FINE,
        pad0: [0; 1],
        kit_: four(narrow([kit.no_water, kit.no_plants, kit.caps, kit.high])),
        rust_: kit.rust as f32,
        oldSea_: kit.old_sea as f32,
        forms_: forms,
        tall_: own_forms::tall_of(world.body.gravity) as f32,
        bulge_: four(narrow(bulge)),
        bulgeLook_: four(narrow(look)),
        bulgeShift_: shift as f32,
        pad1: [0; 3],
        craterAges_: four(narrow([c.old, c.plains, c.parts, c.sea_floor])),
        craterRule_: four(narrow([c.rate, c.cut, c.wear, c.ice])),
        craterComplex_: c.complex as f32,
        craterSalt_: c.salt,
        craterFill_: c.fill as f32,
        top_: map.cells.iter().step_by(crate::map::ways::CHANNELS).fold(1f32, |a, &h| a.max(h)),
        treeOwn_: own.map(four),
        treeElders_: elders.map(four),
        ranges_: RANGES as f32,
        glaciers_: GLACIERS as f32,
        shallows_: SHALLOWS as f32,
        meres_: meres_of(radius) as f32,
        gullies_: gullies_of(kit.no_water, c.cut) as f32,
        spurs_: SPURS as f32,
        grassMany_: many,
        pad2: [0; 1],
        grassKinds_: kinds.map(four),
        grassSlots_: slots.map(four),
        grassShade_: shade.map(four),
        lowMany_: low_many,
        pad3: [0; 3],
        lowKinds_: low_kinds.map(four),
        fungiMany_: 0.0,
        pad4: [0; 3],
        fungiKinds_: [four([0.0; 4]); fungi::ROWS],
        stoneMany_: 0.0,
        pad5: [0; 3],
        stoneTop_: [four([0.0; 4]); 2],
        stoneKinds_: [four([0.0; 4]); stones::ROWS],
        bushMany_: 0.0,
        pad6: [0; 3],
        bushKinds_: [four([0.0; 4]); bushes::ROWS],
        herbMany_: 0.0,
        pad7: [0; 3],
        herbKinds_: [four([0.0; 4]); herbs::ROWS],
        herbHere_: [four([0.0; 4]); herbs::HERE],
        stoneUnder_: [four([0.0; 4]); stones::KINDS.len()],
        stoneIce_: four([0.0; 4]),
        creepers_: four([0.0; 4]),
        windBelts_: four([0.0; 4]),
        windSun_: four([0.0; 4]),
        ownForms_: if kit.no_water > 0.0 { 0.0 } else { 1.0 },
        pad8: [0; 3],
        fields_: four([0.0; 4]),
    }
}
/// A world's own trees (none where nothing grows), which its block tells of by `tree_rows`.
pub fn trees(world: &Whose, map: &GlobeMap) -> Option<WorldTrees> {
    trees_of_in(map, own_forms::forms_of(world.seed), world.seed, (world.env, world.system, world.body), world.saved)
}
/// A world's own grass (none where nothing grows), which its block tells of by `WorldGrass::rows`.
pub fn grass(world: &Whose, map: &GlobeMap) -> Option<WorldGrass> {
    grass_for(map, &covers_of(map), world)
}
