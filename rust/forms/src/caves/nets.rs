//! Triangles from a room (docs/rust-plan/27-caves/09-the-walls-field.md, "The triangles"): a corner a cell where room meets rock, in the middle of where its edges cross
//! from one to the other; a face an edge that does. **Its cells lie as its rock does**: their rows along its beds, their columns along its two sets of cracks, each joint
//! in the middle of a row of its own, where every corner is set on it. In cells laid any other way a joint was met by one and missed by the next: teeth like a saw's.
use base::quick::QuickMap;

use super::build::Rows;
use super::field::{Column, Field, MOST, What};
use super::mesh::Corner;
use super::sheets::length_of;
use crate::grow::cross;

/// How often an edge is halved to find where it crosses.
const HALVES: usize = 5;
/// One so near a joint, m, crosses on it.
const HAIR: f64 = 0.012;
/// So near a joint, m, is one side of it.
const BESIDE: f64 = 0.004;

/// Its walls: corners, triangles turned as one sees them from the room; how many places were asked.
#[derive(Default)]
pub struct Net {
    pub corners: Vec<Corner>,
    pub faces: Vec<[u32; 3]>,
    pub asked: usize,
}
/// The rows of a cave's cells: along its first cracks' way, up through its beds, along its other cracks' way.
struct Grid {
    rows: [Rows; 3],
    many: [usize; 2],
    columns: Vec<Column>,
    /// Over each column: its first row that is asked, where its answers begin, whether there is room at each.
    low: Vec<usize>,
    start: Vec<usize>,
    room: Vec<bool>,
}
impl Grid {
    fn new(field: &Field) -> Grid {
        let reach = field.of.widest() + MOST + 1.0;
        let build = &field.build;
        // (As far as its middle line goes along each way, and its walls from there; as low and as high as its floor and its roof go.)
        let ends = |k: usize| field.of.line().at.iter().map(|[x, z]| build.told([*x, 0.0, *z])[k]).fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
        let across = [0, 2].map(|k| { let (a, b) = ends(k); build.rows(k, [a - reach, b + reach]) });
        let many = across.each_ref().map(|r| r.at.len());
        let columns: Vec<Column> = (0..many[0] * many[1]).map(|n| field.column(build.place([across[0].at[n % many[0]], 0.0, across[1].at[n / many[0]]], 0.0))).collect();
        let (floor, roof) = columns.iter().filter_map(|c| c.own.map(|h| (h.floor + c.dips(), h.roof + c.dips()))).fold((f64::MAX, f64::MIN), |(a, b), (f, r)| (a.min(f), b.max(r)));
        let [first, last] = across;
        let rows = [first, build.rows(1, [floor - 1.0, roof + MOST + 1.0]), last];
        Grid { rows, many, columns, low: Vec::new(), start: Vec::new(), room: Vec::new() }
    }
    /// Each column asked from under its floor to over its roof, and as far round it as a wall may have gone back.
    fn ask(&mut self, field: &Field) -> usize {
        let around = (MOST / Rows::LEAST / 0.86) as i32 + 1;
        let (wide, deep) = (self.many[0] as i32, self.many[1] as i32);
        let ends: Vec<[f64; 2]> = self.columns.iter().map(|c| c.own.map_or([f64::MAX, f64::MIN], |h| [h.floor, h.roof])).collect();
        let spread = |ends: &[[f64; 2]], by: [i32; 2]| -> Vec<[f64; 2]> {
            (0..deep).flat_map(|b| (0..wide).map(move |a| (a, b))).map(|(a, b)| {
                (-around..=around).map(|d| (a + d * by[0], b + d * by[1])).filter(|(a, b)| *a >= 0 && *b >= 0 && *a < wide && *b < deep)
                    .fold([f64::MAX, f64::MIN], |[lo, hi], (a, b)| { let [l, h] = ends[(b * wide + a) as usize]; [lo.min(l), hi.max(h)] })
            }).collect()
        };
        let up = &self.rows[1].at;
        for (n, [lo, hi]) in spread(&spread(&ends, [1, 0]), [0, 1]).into_iter().enumerate() {
            self.start.push(self.room.len());
            let c = &self.columns[n];
            let from = up.partition_point(|h| *h < lo + c.dips()).saturating_sub(1);
            self.low.push(from);
            if lo > hi {
                continue;
            }
            for h in up[from..].iter().take_while(|h| **h < hi + MOST + c.dips() + 0.3) {
                self.room.push(field.room(c, h - c.dips()));
            }
        }
        self.start.push(self.room.len());
        self.room.len()
    }
    fn room(&self, n: usize, r: usize) -> bool {
        r >= self.low[n] && r - self.low[n] < self.start[n + 1] - self.start[n] && self.room[self.start[n] + r - self.low[n]]
    }
    /// The columns one on along each way from one.
    fn next(&self, n: usize) -> [Option<usize>; 3] {
        let (a, b) = (n % self.many[0], n / self.many[0]);
        [(a + 1 < self.many[0]).then_some(n + 1), Some(n), (b + 1 < self.many[1]).then_some(n + self.many[0])]
    }
}

/// What a face is of: one block's own side (its bed, its cracks), the side of a joint (which way it faces, which one), its floor.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Of {
    Block([i32; 3]),
    Joint(usize, i32),
    Floor,
}
/// An edge that goes from room to rock: from which place of the grid, along which way, whether that first end is the one in the room; where it crosses, by the grid's
/// own three ways; what its face is of.
struct Crossing {
    at: [usize; 3],
    way: usize,
    here: bool,
    on: [f64; 3],
    of: Of,
}
fn crossings(field: &Field, g: &Grid, asked: &mut usize) -> Vec<Crossing> {
    let mut all = Vec::new();
    // (A wall stands: the edges over one another are halved at the same places.)
    const PARTS: usize = 1 << HALVES;
    let mut halved: [Vec<Option<Column>>; 3] = Default::default();
    for n in 0..g.columns.len() {
        let next = g.next(n);
        halved.iter_mut().for_each(|h| { h.clear(); h.resize_with(PARTS + 1, || None); });
        let tall = |n: usize| (g.low[n], g.low[n] + g.start[n + 1] - g.start[n]);
        let (low, high) = next.iter().flatten().map(|n| tall(*n)).filter(|(a, b)| a < b).fold((usize::MAX, 0), |(l, h), (a, b)| (l.min(a), h.max(b)));
        for r in low..high.max(low) {
            let here = g.room(n, r);
            for (way, next) in next.iter().enumerate() {
                let Some(next) = next else { continue };
                if g.room(*next, r + usize::from(way == 1)) == here || r + 1 >= g.rows[1].at.len() {
                    continue;
                }
                let at = [n % g.many[0], r, n / g.many[0]];
                let [from, to] = [at[way], at[way] + 1].map(|k| g.rows[way].at[k]);
                let place = |on: f64| {
                    let mut p: [f64; 3] = core::array::from_fn(|k| g.rows[k].at[at[k]]);
                    p[way] = on;
                    p
                };
                // (So many parts of the edge from its first end, and there.)
                let (mut within, mut past) = if here { ((0, from), (PARTS, to)) } else { ((PARTS, to), (0, from)) };
                let mut over = |(k, on): (usize, f64), ask: &dyn Fn(&Column, f64) -> What| {
                    if way == 1 {
                        return ask(&g.columns[n], on - g.columns[n].dips());
                    }
                    let c = halved[way][k].get_or_insert_with(|| field.column_by(&g.columns[n], field.build.place(place(on), 0.0)));
                    ask(c, g.rows[1].at[r] - c.dips())
                };
                for _ in 0..HALVES {
                    let mid = ((within.0 + past.0) / 2, (within.1 + past.1) / 2.0);
                    let there = over(mid, &|c, y| if field.room(c, y) { What::Room } else { What::Rock }) == What::Room;
                    *asked += 1;
                    *if there { &mut within } else { &mut past } = mid;
                }
                // (A trench's sides are its floor's too.)
                let floored = over(past, &|c, y| field.what(c, y)) == What::Floor;
                let on = (within.1 + past.1) / 2.0;
                // (A joint's own side lies on it; a wall that runs along one only goes by it.)
                let joint = g.rows[way].joints[at[way]];
                let by = usize::from(joint.is_some_and(|(_, end)| on > end));
                let of = match joint {
                    _ if floored => Of::Floor,
                    Some((k, end)) if (on - end).abs() < HAIR => Of::Joint(way, k),
                    _ => Of::Block(core::array::from_fn(|k| g.rows[k].of[at[k] + if k == way { by } else { 0 }])),
                };
                all.push(Crossing { at, way, here, on: place(on), of });
            }
        }
    }
    all
}
fn less(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    core::array::from_fn(|k| a[k] - b[k])
}

/// The walls of a field.
pub fn net(field: &Field) -> Net {
    let mut g = Grid::new(field);
    let mut net = Net { asked: g.ask(field), ..Net::default() };
    let crossed = crossings(field, &g, &mut net.asked);
    joined(&crossed, &g, field, net)
}
/// Of a ledge's two walls in one cell, so far apart at the least, m, each has a corner of its own.
const LEDGE: f64 = 0.05;
/// Where a cell's corner is; or, `by` a joint along that way, its two: that of what lies on this side of it, and on that.
struct Place {
    by: Option<usize>,
    at: [[f64; 3]; 2],
}
/// A cell's corner, being told: which cell, the crossings of its edges added up, how many; whether any is of its floor.
struct Told {
    cell: [usize; 3],
    sum: [f64; 3],
    many: f64,
    floor: bool,
    /// How many of them are a wall's that goes by a joint along each way.
    by: [f64; 3],
    /// Along which ways a joint's own side is there.
    sides: [bool; 3],
    /// On which sides of a joint they are.
    about: [[bool; 2]; 3],
    /// Which way along each its rock lies.
    rock: [f64; 3],
    /// By a joint along one way, whether a wall is crossed along another on this side of it, and on that.
    walls: [[[bool; 2]; 3]; 3],
}
impl Told {
    /// In the middle of them, and on the joints its rows are of; there, where a wall comes to them, on that wall too: the corners of an edge all lie on it, however it
    /// runs through its cells. Its floor is as its sheet has it, whatever its beds.
    fn corner(&self, field: &Field, g: &Grid, asked: &mut usize) -> Place {
        let mean: [f64; 3] = self.sum.map(|s| s / self.many);
        // (Not on one its wall only goes by, but where that wall comes to the joint's own side within the cell.)
        // (On both sides of it they are its own hollow's.)
        let by = &g.columns[self.cell[2] * g.many[0] + self.cell[0]];
        let goes_by = |k: usize| 2.0 * self.by[k] > self.many && !(self.about[k][0] && self.about[k][1]);
        let on = |all: bool| -> [Option<f64>; 3] {
            core::array::from_fn(|k| g.rows[k].joints[self.cell[k]].and_then(|(_, end)| (!self.floor && (!goes_by(k) || all && self.sides[k])).then_some(end)))
        };
        let (most, ends) = (on(true), on(false));
        // (Asked of all its sides, then of a ledge's two apart: the same ways again, each walked once.)
        let mut walks: Vec<(Walk, Option<f64>)> = Vec::new();
        let mut met = |only: Option<(usize, usize)>| {
            let mut walk = |to: Walk, step: f64| {
                walks.iter().find(|w| w.0 == to).map(|w| w.1).unwrap_or_else(|| {
                    let end = walked((field, by), to.0, (to.1, step, to.2), asked);
                    walks.push((to, end));
                    end
                })
            };
            let at = if most != ends { self.met(g, (most, mean, only), 1, &mut walk) } else { None };
            at.or_else(|| self.met(g, (ends, mean, only), 4, &mut walk))
        };
        let one = met(None).unwrap_or(core::array::from_fn(|k| ends[k].unwrap_or(mean[k])));
        // (A ledge no deeper than its cell is wide has both its walls in there.)
        let mut two: Option<(usize, [[f64; 3]; 2], f64)> = None;
        for k in (0..3).filter(|k| ends[*k].is_some()) {
            let crossed = |side: usize| self.about[k][side] || (0..3).any(|way| way != k && self.walls[k][way][side]);
            let (true, true, Some(a), Some(b)) = (crossed(0), crossed(1), met(Some((k, 0))), met(Some((k, 1)))) else { continue };
            let far = length_of(less(a, b));
            if far > two.map_or(LEDGE, |t| t.2) {
                two = Some((k, [a, b], far));
            }
        }
        let place = |p: [f64; 3]| field.build.place(p, 1.0);
        two.map_or(Place { by: None, at: [place(one); 2] }, |(k, at, _)| Place { by: Some(k), at: at.map(place) })
    }
    /// Where its wall comes to the joints it is on (`ends`): sought along one of the ways left from the middle of its crossings,
    /// into its rock from room and back from rock, so many half cells at the most. `only`: of such a joint, on that side alone.
    fn met(&self, g: &Grid, (ends, mean, only): ([Option<f64>; 3], [f64; 3], Option<(usize, usize)>), far: usize, walk: &mut dyn FnMut(Walk, f64) -> Option<f64>) -> Option<[f64; 3]> {
        if ends.iter().all(Option::is_none) || self.by.iter().all(|b| *b == 0.0) {
            return None;
        }
        let mut at: [f64; 3] = core::array::from_fn(|k| ends[k].unwrap_or(mean[k]));
        let mut ways: Vec<usize> = (0..3).filter(|k| ends[*k].is_none()).collect();
        ways.sort_by(|a, b| self.by[*b].total_cmp(&self.by[*a]));
        for way in ways {
            let [from, to] = [0, 1].map(|n| g.rows[way].at[self.cell[way] + n]);
            // **Of a ledge's two walls, the one that is in this cell** (one that leans may cross it from top to bottom alone): its edge and the foot of the wall behind lie a
            // cell or two apart, and the nearer was now one, now the other, teeth again.
            let there = |k: usize, side: usize| {
                let w = if self.walls[k][way] == [false; 2] { self.about[k] } else { self.walls[k][way] };
                match only {
                    Some((of, on)) if of == k => side == on,
                    _ if ends[k].is_none() => side == 0,
                    _ => w[0] == w[1] || w[side],
                }
            };
            let found: Vec<f64> = (0..8_usize).filter(|sides| (0..3).all(|k| there(k, sides >> k & 1))).filter_map(|sides| {
                let beside = core::array::from_fn(|k| if ends[k].is_some() { at[k] + if sides >> k & 1 == 0 { -BESIDE } else { BESIDE } } else { at[k] });
                walk((beside, way, far), (to - from) / 2.0 * if self.rock[way] < 0.0 { -1.0 } else { 1.0 })
            }).collect();
            // (Of a step's two walls the one it crossed; the bottom of a hollow is as deep on either side.)
            if let Some(near) = found.iter().copied().min_by(|a, b| (a - mean[way]).abs().total_cmp(&(b - mean[way]).abs())) {
                let same = found.iter().filter(|f| (*f - near).abs() < 0.1);
                at[way] = same.clone().sum::<f64>() / same.count() as f64;
                return Some(at);
            }
        }
        None
    }
}
/// From where one walks, along which way, how many steps at the most.
type Walk = ([f64; 3], usize, usize);
/// Where room turns to rock along a way from a place of the grid, `step` leading to its rock: the first such place, so many steps off at the most.
fn walked((field, by): (&Field, &Column), mut at: [f64; 3], (way, step, far): (usize, f64, usize), asked: &mut usize) -> Option<f64> {
    let upright = (way == 1).then(|| field.column_by(by, field.build.place(at, 0.0)));
    let from = at[way];
    let mut room = |on: f64| {
        *asked += 1;
        at[way] = on;
        match &upright {
            Some(c) => field.room(c, on - c.dips()),
            None => { let c = field.column_by(by, field.build.place(at, 0.0)); field.room(&c, at[1] - c.dips()) }
        }
    };
    let first = room(from);
    let step = if first { step } else { -step };
    let end = (1..=far).map(|k| from + step * k as f64).find(|on| room(*on) != first)?;
    let (mut a, mut b) = (end - step, end);
    for _ in 0..HALVES {
        let mid = (a + b) / 2.0;
        *if room(mid) == first { &mut a } else { &mut b } = mid;
    }
    Some((a + b) / 2.0)
}
/// Such an edge's four cells in turn, each so far before it along the other two ways.
const ROUND: [[usize; 2]; 4] = [[0, 0], [1, 0], [1, 1], [0, 1]];
/// The crossings by their edges.
type ByEdge = QuickMap<([usize; 3], usize), usize>;
/// Of the side two cells of a crossing's four share (`turn`: the first of them): which other crossing of that side its face runs on into.
fn next(by: &ByEdge, c: &Crossing, turn: usize) -> Option<usize> {
    let ([a, b], w) = ([(c.way + 1) % 3, (c.way + 2) % 3], c.way);
    // (That side runs along the edge and along `j`, and the edge is its first along that or its last.)
    let (j, last) = [(b, false), (a, true), (b, true), (a, false)][turn];
    let mut first = c.at;
    first[j] = first[j].saturating_sub(usize::from(last));
    let on = |k: usize, by: usize| { let mut at = first; at[k] += by; at };
    let [beside, low, high] = [(on(j, usize::from(!last)), w), (first, j), (on(w, 1), j)].map(|e| by.get(&e).copied());
    // (Four of them: this one's to that one's. Whatever is taken, it is taken from both.)
    match (low, high) {
        (Some(low), Some(high)) if beside.is_some() => Some(if last { high } else { low }),
        (low, high) => low.or(high).or(beside),
    }
}
/// Each cell the crossings touch, told by them; each crossing's four.
fn cells(crossed: &[Crossing], g: &Grid) -> (Vec<Told>, Vec<[usize; 4]>) {
    let mut cells: QuickMap<[usize; 3], usize> = QuickMap::with_capacity_and_hasher(crossed.len(), Default::default());
    let mut told: Vec<Told> = Vec::new();
    let fours = crossed.iter().map(|c| {
        let (a, b) = ((c.way + 1) % 3, (c.way + 2) % 3);
        ROUND.map(|[da, db]| {
            let mut cell = c.at;
            // (Its rows go on past what is asked on every side: there is always one before.)
            cell[a] = cell[a].saturating_sub(da);
            cell[b] = cell[b].saturating_sub(db);
            let n = *cells.entry(cell).or_insert_with(|| {
                told.push(Told { cell, sum: [0.0; 3], many: 0.0, floor: false, by: [0.0; 3], sides: [false; 3], about: [[false; 2]; 3], rock: [0.0; 3], walls: [[[false; 2]; 3]; 3] });
                told.len() - 1
            });
            (0..3).for_each(|k| told[n].sum[k] += c.on[k]);
            told[n].many += 1.0;
            told[n].floor |= c.of == Of::Floor;
            told[n].walls[a][c.way][da] = true;
            told[n].walls[b][c.way][db] = true;
            told[n].by[c.way] += f64::from(u8::from(matches!(c.of, Of::Block(_))));
            if let (Of::Block(_), Some((_, end))) = (c.of, g.rows[c.way].joints[c.at[c.way]]) {
                told[n].about[c.way][usize::from(c.on[c.way] > end)] = true;
            }
            told[n].rock[c.way] += if c.here { 1.0 } else { -1.0 };
            told[n].sides[c.way] |= matches!(c.of, Of::Joint(..));
            n
        })
    }).collect();
    (told, fours)
}
/// The four cells round each such edge joined: a face each, and one more along a joint wherever two that meet there have not the same corners.
fn joined(crossed: &[Crossing], g: &Grid, field: &Field, mut net: Net) -> Net {
    let (told, fours) = cells(crossed, g);
    let places: Vec<Place> = told.iter().map(|t| t.corner(field, g, &mut net.asked)).collect();
    let by: ByEdge = crossed.iter().enumerate().map(|(n, c)| ((c.at, c.way), n)).collect();
    // (A corner's own number: its cell's, twice, and on which side of the joint that parts it.)
    let corner = |c: &Crossing, next: &Crossing, n: usize| {
        2 * n + places[n].by.map_or(0, |k| {
            let of = if c.way == k { next } else { c };
            if of.way == k { 0 } else { usize::from(of.at[k] > told[n].cell[k]) }
        })
    };
    let turned = field.build.turned();
    let mut skin = Skin { places: &places, told: &told, sides: vec![Vec::new(); 2 * places.len()], net };
    for (n, (c, four)) in crossed.iter().zip(&fours).enumerate() {
        // (Seen from the room, against the clock.)
        let back = c.here != turned;
        let mut round: Vec<usize> = Vec::with_capacity(8);
        for turn in 0..4 {
            let (x, y) = (four[turn], four[(turn + 1) % 4]);
            let to = next(&by, c, turn).unwrap_or(n);
            let ends = [corner(c, &crossed[to], x), corner(c, &crossed[to], y)];
            round.extend(ends);
            if n < to {
                let on = [corner(&crossed[to], c, x), corner(&crossed[to], c, y)];
                let Some(k) = [(0, x), (1, y)].into_iter().find(|(e, _)| ends[*e] != on[*e]).and_then(|(_, x)| places[x].by.map(|k| (k, told[x].cell[k]))) else { continue };
                let of = g.rows[k.0].joints[k.1].map_or(c.of, |(joint, _)| Of::Joint(k.0, joint));
                let mut strip = vec![ends[1], ends[0], on[0], on[1]];
                if back { strip.reverse(); }
                skin.face(strip, of);
            }
        }
        if back { round.reverse(); }
        skin.face(round, c.of);
    }
    skin.told()
}
/// Its triangles being laid.
struct Skin<'a> {
    places: &'a [Place],
    told: &'a [Told],
    /// Each corner once for all that is of one block, or of one joint's side: an edge is where its rock has one, whatever the turn there.
    sides: Vec<Vec<(Of, [f64; 3], u32)>>,
    net: Net,
}
impl Skin<'_> {
    fn at(&self, n: usize) -> [f64; 3] {
        self.places[n / 2].at[n % 2]
    }
    /// A face by its corners in turn, cut into triangles, its shortest cuts first.
    fn face(&mut self, mut round: Vec<usize>, of: Of) {
        // (Of two corners in one place nothing is left, its other two sides lie on each other.)
        let spot = |s: &Self, n: usize| s.at(n).map(|c| c as f32);
        round.dedup_by(|a, b| spot(self, *a) == spot(self, *b));
        while round.len() > 1 && spot(self, round[0]) == spot(self, round[round.len() - 1]) {
            round.pop();
        }
        while round.len() > 2 {
            let many = round.len();
            let ear = |n: usize| [round[(n + many - 1) % many], round[n], round[(n + 1) % many]];
            let out = |[a, b, c]: [usize; 3]| cross(less(self.at(b), self.at(a)), less(self.at(c), self.at(a)));
            let whole = (1..many - 1).map(|n| out([round[0], round[n], round[n + 1]])).fold([0.0; 3], |a, v| core::array::from_fn(|k| a[k] + v[k]));
            // (Not one that turns the other way, if there is another.)
            let cost = |n: usize| {
                let [a, b, c] = ear(n);
                let v = out([a, b, c]);
                let over = many > 4 && v[0] * whole[0] + v[1] * whole[1] + v[2] * whole[2] < 0.0;
                length_of(less(self.at(a), self.at(c))) + if over { 1e3 } else { 0.0 }
            };
            let n = (0..if many == 3 { 1 } else { many }).min_by(|a, b| cost(*a).total_cmp(&cost(*b))).unwrap_or(0);
            let one = ear(n);
            round.remove(n);
            self.triangle(one, of);
        }
    }
    fn triangle(&mut self, f: [usize; 3], of: Of) {
        let [a, b, c] = f.map(|n| self.at(n));
        let near = |a: [f64; 3], b: [f64; 3]| a.map(|c| c as f32) == b.map(|c| c as f32);
        if near(a, b) || near(b, c) || near(c, a) {
            return;
        }
        let v = cross(less(b, a), less(c, a));
        let face = f.map(|n| {
            // (Its floor runs on into its walls.)
            let of = if self.told[n / 2].floor { Of::Floor } else { of };
            if let Some(one) = self.sides[n].iter_mut().find(|o| o.0 == of) {
                (0..3).for_each(|k| one.1[k] += v[k]);
                return one.2;
            }
            let new = self.net.corners.len() as u32;
            self.net.corners.push(Corner { at: self.at(n).map(|c| c as f32), out: [0.0; 3] });
            self.sides[n].push((of, v, new));
            new
        });
        self.net.faces.push(face);
    }
    fn told(mut self) -> Net {
        for (_, v, n) in self.sides.into_iter().flatten() {
            let l = length_of(v).max(1e-12);
            self.net.corners[n as usize].out = v.map(|c| (c / l) as f32);
        }
        self.net
    }
}
