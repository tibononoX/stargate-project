//! Where things stand, by the rule alone, on the game's own worlds: low cacti and mushrooms take what they may and nothing else; eight cells answer as one.
#![allow(clippy::unwrap_used)]

use std::sync::{Arc, OnceLock};

use base::jobs::Pool;
use base::num::V4;
use world::given::World_;
use world::map::covers::QuickBiome;
use world::map::crew::Crew;
use world::map::ways::face_way;
use world::numbers::covers::{Cover, covers_of};
use world::patch::stand::{Cell, Maker, Read, clear, grown};
use world::patch::trees::{ROUND, Tile, What};
use world::places;
use world::tiles::{Lists, TileNumbers};
use world::worlds::{Facts, Ground, Mapped, Placed, Stand, Which};

const SEEDS: [u32; 8] = [3000, 114, 41, 6, 86, 161, 107, 66];
const TILE: usize = 64;

/// A world made from its seed, and what a tile of it reads.
struct There {
    p: Arc<Placed>,
    ground: Ground,
    lists: Lists,
}
impl There {
    /// Each of the worlds made once for the tests that look at it.
    fn new(k: usize, pool: &Pool) -> There {
        static MADE: [OnceLock<Arc<Placed>>; SEEDS.len()] = [const { OnceLock::new() }; SEEDS.len()];
        let crew = Crew(Some(pool));
        There::on(MADE[k].get_or_init(|| Arc::new(Placed::new(Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(SEEDS[k])).unwrap()), crew)), Stand::Drawn, crew))))
    }
    /// That world with a ground of its own, for a thread of its own.
    fn on(p: &Arc<Placed>) -> There {
        There { ground: Ground::new(p.mapped.map.size), p: p.clone(), lists: Lists::default() }
    }
    /// Its tiles of these things at so many places at most of these covers, spread over them.
    fn tiles(&self, what: What, most: usize, on: impl Fn(QuickBiome) -> bool) -> Vec<Tile> {
        let (covers, n) = (covers_of(&self.p.mapped.map), self.p.mapped.map.size);
        let cells: Vec<usize> = (0..covers.len()).filter(|c| covers[*c].is_some_and(&on)).collect();
        let middle = |v: usize| (v as f64 + 0.5) / n as f64;
        let many = most.min(cells.len());
        (0..many)
            .map(|k| cells[(2 * k + 1) * cells.len() / (2 * many)])
            .map(|c| {
                let (face, i, j) = self.p.lattice.cell(face_way(c / (n * n), middle(c % n), middle(c / n % n)));
                let of = |v: f64| (v * f64::from(what.fine())) as i32 / TILE as i32;
                Tile { face, i: of(i), j: of(j), what }
            })
            .collect()
    }
    /// A tile's frame and lattices as the game gives them, in the maker; its squares held.
    fn give(&mut self, t: Tile, maker: &mut Maker) {
        let mut keys = Vec::new();
        self.p.lattice.reads(t, &mut keys);
        let squares: Vec<_> = keys
            .iter()
            .map(|key| {
                let mut n = TileNumbers::default();
                self.p.mapped.tile(*key, &mut self.lists, &mut n);
                (*key, n)
            })
            .collect();
        assert!(self.ground.hold_for(&self.p, t, |k| squares.iter().find(|s| s.0 == k).map(|s| &s.1)));
        let wide = TILE as f64 / f64::from(t.what.fine());
        let middle = |v: i32| (f64::from(v) + 0.5) * wide;
        let high = self.p.high(self.p.globe.from_map(self.p.lattice.way(t.face, middle(t.i), middle(t.j))));
        maker.make(&self.p.globe, t, high, self.ground.read(&self.p), &mut Vec::new());
    }
    /// The same ground, its world told otherwise.
    fn read<'a>(&'a self, numbers: &'a World_) -> Read<'a> {
        Read { numbers, ..self.ground.read(&self.p) }
    }
}
fn by_one(maker: &Maker, r: Read<'_>) -> Vec<Cell> {
    let mut s = places::one::State::new(&maker.frame, r.numbers, &maker.lattices, r.map, r.cells, r.climate, r.tiles, r.places);
    (0..TILE * TILE)
        .map(|k| {
            s.grownCell((k % TILE) as i32, (k / TILE) as i32);
            s.o
        })
        .collect()
}

/// Eight cells answer as one does, those with nothing in them apart: what such a one is told is nobody's.
fn as_one(maker: &Maker, r: Read<'_>, grew: &[Cell], tile: &str) {
    let one = by_one(maker, r);
    let off: Vec<_> = grew.iter().zip(&one).enumerate().filter(|(_, (a, b))| a != b && (a.w != 0 || b.w != 0)).collect();
    assert!(off.is_empty(), "{tile}: {} cells of eight are not as one's, the first {:?}", off.len(), &off[..off.len().min(3)]);
}

/// The low cacti's rows a test's block is given (world/rules/world.wgsl `lowKinds_`): a barrel, globes, a cholla and pads, each its size's least,
/// how much more, its room; the coldest season's warmth it lives through (the cholla's and the globes' warm enough to be missed in some deserts),
/// its share of its cells, big or small, its lean.
const LOW: [[f32; 4]; 8] =
    [[0.0, 0.4, 1.2, 0.35], [-100.0, 0.25, 1.0, 0.2], [1.0, 0.06, 0.3, 0.0], [5.0, 0.5, 0.0, 0.0], [2.0, 0.5, 1.5, 0.6], [12.0, 0.3, 1.0, 0.0], [3.0, 0.4, 1.4, 0.55], [-100.0, 0.2, 1.0, 0.0]];
const LOW_AT: u32 = 43;

/// A cell's kind, its cover; the warmth of its coldest season as it keeps it, °C (world/rules/lies.wgsl `cactusWarm`).
fn kind_of(c: &Cell) -> u32 {
    (c.z >> 7) & 63
}
fn winter_of(c: &Cell) -> f32 {
    let half = (c.z >> 29) | (((c.w >> 1) & 31) << 3);
    ((c.z >> 19) & 1023) as f32 / 8.0 - 64.0 - half as f32 / 8.0
}
/// A low cactus as it must stand: on a desert (cover 9), as warm as it lives through, of its size (big or small).
fn as_it_must(c: &Cell, big: bool, tile: &str) {
    let k = (kind_of(c) - LOW_AT) as usize;
    assert!(k < 4 && kind_of(c) < 64, "{tile}: kind {}", kind_of(c));
    assert_eq!((c.z >> 13) & 31, 9, "{tile}: a low cactus off a desert");
    assert_eq!(LOW[2 * k + 1][2] > 0.5, big, "{tile}: kind {} in the other size's cells", kind_of(c));
    assert!(winter_of(c) >= LOW[2 * k + 1][0], "{tile}: kind {} where its coldest season is {} °C", kind_of(c), winter_of(c));
}

/// A world's own low cacti (the plant maker's slice 2, docs/plant-maker-plan/04-cacti.md), against the same world without them, both told they
/// have the cacti's form (`own_forms::CACTUS`): every cell as it was, but a desert's grey shrub that is one of its big kinds now (in the same place,
/// of the same share of its size), or where its tussock would be (none stands on a world with the cacti) its globes; past the clearing (`clear`),
/// those within two cells of one, whose room is its own. None off a desert, none colder than it lives through, none in the other size's cells.
#[test]
fn low_cacti_take_a_desert_s_grey_shrubs_and_tussocks_alone() {
    let pool = Pool::for_this_computer();
    let mut all: Vec<([usize; 2], usize, usize)> = Vec::new();
    for (n, seed) in SEEDS.into_iter().enumerate() {
        let there = There::new(n, &pool);
        let mut none = there.p.numbers;
        none.forms_ |= world::numbers::own_forms::CACTUS;
        // (Nor its other own things, which stand where these would.)
        (none.lowMany_, none.fungiMany_, none.stoneMany_, none.bushMany_, none.herbMany_) = Default::default();
        let mut low = none;
        (low.lowMany_, low.lowKinds_) = (4.0, LOW.map(V4::from));
        let w = [none, low];
        for (what, big) in [(What::Big, true), (What::Small, false)] {
            let tiles = there.tiles(what, 12, |q| q == QuickBiome::Desert);
            all.extend(Crew(Some(&pool)).few(tiles.len(), |n| {
                let (t, mut there) = (tiles[n], There::on(&there.p));
                let (mut stood, mut moved, mut cold) = ([0usize; 2], 0usize, 0usize);
                let (mut maker, mut grew, mut trees, mut made) = (Maker::default(), [Vec::new(), Vec::new()], Vec::new(), [Vec::new(), Vec::new()]);
                let tile = format!("{seed} {t:?}");
                let border = if big { ROUND } else { 0 };
                if big {
                    there.give(Tile { what: What::Trees, ..t }, &mut maker);
                    grown(&maker.frame, &maker.lattices, there.read(&w[0]), ROUND, &mut trees);
                }
                there.give(t, &mut maker);
                for i in 0..2 {
                    grown(&maker.frame, &maker.lattices, there.read(&w[i]), border, &mut grew[i]);
                    if big {
                        clear(&maker.frame, there.read(&w[i]), [&grew[i], &trees], &mut made[i]);
                    }
                }
                // (What would stand: the same but the low cacti.)
                let side = TILE + 2 * border as usize;
                let mut lows = Vec::new();
                for (c, (a, b)) in grew[0].iter().zip(&grew[1]).enumerate() {
                    if b.w == 0 || kind_of(b) < LOW_AT {
                        assert!(a == b, "{tile}: cell {c} moved, no low cactus in it: {a:?}, {b:?}");
                        continue;
                    }
                    assert_eq!((b.z >> 13) & 31, 9, "{tile}: a low cactus off a desert");
                    if big {
                        assert!(a.w != 0 && kind_of(a) == 24 && (a.x, a.y, a.z - (24 << 7), a.w) == (b.x, b.y, b.z - (kind_of(b) << 7), b.w), "{tile}: no grey shrub under {b:?}: {a:?}");
                    } else {
                        assert!(a.w == 0, "{tile}: a tussock under a globe: {a:?}");
                        as_it_must(b, big, &tile);
                        stood[1] += 1;
                    }
                    lows.push(((c % side) as i64, (c / side) as i64));
                }
                if !big {
                    return (stood, moved, cold);
                }
                // (What is clear: the same but within two cells of one, or the low cacti too cold for where they would stand, grey shrubs again.)
                let r = i64::from(ROUND);
                for (c, (a, b)) in made[0].iter().zip(&made[1]).enumerate() {
                    let (x, y) = ((c % TILE) as i64 + r, (c / TILE) as i64 + r);
                    if b.w != 0 && kind_of(b) >= LOW_AT {
                        as_it_must(b, big, &tile);
                        stood[0] += 1;
                    } else if lows.contains(&(x, y)) && b.w != 0 {
                        cold += 1;
                    }
                    if a != b {
                        assert!(lows.iter().any(|(i, j)| (i - x).abs() <= r && (j - y).abs() <= r), "{tile}: cell {c} moved, no low cactus near: {a:?}, {b:?}");
                        moved += usize::from(b.w == 0 || kind_of(b) < LOW_AT);
                    }
                }
                (stood, moved, cold)
            }));
        }
    }
    let (stood, moved, cold) = all.iter().fold(([0; 2], 0, 0), |a, b| ([a.0[0] + b.0[0], a.0[1] + b.0[1]], a.1 + b.1, a.2 + b.2));
    println!("{} big low cacti stood, {cold} grey shrubs again where too cold, {moved} things cleared otherwise near them; {} globes", stood[0], stood[1]);
    assert!(stood[0] > 0 && stood[1] > 0 && cold > 0, "the low cacti tried");
}

/// A world's own mushrooms (the plant maker's slice 4, docs/plant-maker-plan/05-mushrooms.md), against the same world with the plain one alone: every cell of the
/// small things as it was, but for the plain mushrooms, which are one of its own of the same size's share in the same place (or none, off their
/// covers), and its own where nothing lay: in open grass, and in rings. None off its covers.
#[test]
fn a_world_s_mushrooms_take_the_old_one_s_and_empty_cells_alone() {
    /// Two in woods (taiga, woods, jungle, evergreen, temperate rainforest: covers 3, 4, 8, 20, 23), two in grass (5, 6, 7, 21, 29), every ring grown.
    const WOODS: [f32; 2] = [280.0, 144.0];
    const GRASS: [f32; 2] = [224.0, 8224.0];
    let pool = Pool::for_this_computer();
    // (In the plain ones' places, those of them gone, new in woods and in grass, in woods' rings, other plants on them.)
    let mut each: Vec<[usize; 6]> = Vec::new();
    for (n, seed) in SEEDS.into_iter().enumerate() {
        let there = There::new(n, &pool);
        let mut world = there.p.numbers;
        (world.lowMany_, world.fungiMany_, world.stoneMany_, world.bushMany_, world.herbMany_) = Default::default();
        let mut own = world;
        let rows = [WOODS, WOODS, GRASS, GRASS].map(|on| [[0.1, 0.05, on[0], on[1]], [0.3, f32::from(u8::from(on == WOODS)), 1.0, 0.0]]);
        (own.fungiMany_, own.fungiKinds_) = (4.0, core::array::from_fn(|k| V4::from(rows[k / 2][k % 2])));
        let w = [world, own];
        // (Woods enough: a ring is there but once in many of their tiles, and what stands on it is counted against them.)
        let mut tiles = there.tiles(What::Small, 16, |q| Cover::Map(q).wooded() >= 1.0);
        tiles.extend(there.tiles(What::Small, 6, |q| q == QuickBiome::Meadows));
        each.extend(Crew(Some(&pool)).few(tiles.len(), |n| {
            let (t, mut there) = (tiles[n], There::on(&there.p));
            let (mut same, mut lost, mut new, mut rings, mut again) = (0usize, 0usize, [0usize; 2], 0usize, 0usize);
            let (mut maker, mut grew, mut all) = (Maker::default(), [Vec::new(), Vec::new()], Vec::new());
            let k = format!("{t:?}");
            there.give(t, &mut maker);
            for i in 0..2 {
                grown(&maker.frame, &maker.lattices, there.read(&w[i]), 0, &mut grew[i]);
                as_one(&maker, there.read(&w[i]), &grew[i], &format!("{seed} {k}"));
            }
            // (With all its world's own things too.)
            grown(&maker.frame, &maker.lattices, there.read(&there.p.numbers), 0, &mut all);
            as_one(&maker, there.read(&there.p.numbers), &all, &format!("{seed} {k}, all its own"));
            let mut here = 0;
            for (c, (a, b)) in grew[0].iter().zip(&grew[1]).enumerate() {
                let ours = b.w != 0 && world::numbers::fungi::KINDS.contains(&(kind_of(b) as usize));
                if ours {
                    let (i, cover) = (world::numbers::fungi::KINDS.iter().position(|k| *k == kind_of(b) as usize).unwrap(), (b.z >> 13) & 31);
                    let on: &[u32] = if i < 2 { &[3, 4, 8, 20, 23] } else { &[5, 6, 7, 21, 29] };
                    assert!(on.contains(&cover), "{seed} {k}: kind {} on cover {cover}", kind_of(b));
                    if a.w == 0 {
                        (new[usize::from(i > 1)], here) = (new[usize::from(i > 1)] + 1, here + usize::from(i < 2));
                    } else {
                        let bare = |c: &Cell| (c.x, c.y, c.z - (kind_of(c) << 7), c.w);
                        assert!(kind_of(a) == 17 && bare(a) == bare(b), "{seed} {k}: cell {c}: {b:?} in the place of {a:?}");
                        same += 1;
                    }
                } else if a.w == 0 && b.w != 0 {
                    // (A plant the first, quick look at its cell leaves out, seen as the cell is looked at again for the ring it is on.)
                    again += 1;
                } else if a != b {
                    assert!(kind_of(a) == 17 && b.w == 0, "{seed} {k}: cell {c} moved, no mushroom in it: {a:?}, {b:?}");
                    lost += 1;
                }
            }
            // (Under trees where nothing lay: a ring's alone.)
            rings += here;
            [same, lost, new[0], new[1], rings, again]
        }));
    }
    let [same, lost, woods, grass, rings, again] = core::array::from_fn(|k| each.iter().map(|e| e[k]).sum::<usize>());
    let new = [woods, grass];
    println!("{same} in the plain ones' places, {lost} of those gone, {new:?} new in woods and in grass; {rings} in woods' rings, {again} other plants on them");
    assert!(20 * again < rings, "few others: {again}");
    assert!(same > 0 && new[1] > 0 && rings > 0, "its mushrooms tried");
}
