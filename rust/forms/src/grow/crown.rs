// A crown grown bud by bud: year after year its buds reach for the free room in their crown's outline, the vigour of the whole shared out among them from its
// foot (Borchert and Honda), boughs left without light dropped; Palubicki's way (2009), as today's game has it.
use std::collections::HashMap;
use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{atan2, cos, length, power, round, sin};

use super::{At, Node, ROUND, Skeleton, V3, add, aside, cross, dot, finished, joint, mul, or_one, outline_at, rot, sub, unit};
use crate::species::Genes;

pub mod shrub;

const GOLDEN: f64 = 2.39996;
/// The most a shoot turns from one joint to the next, radians: a bough bends, it doesn't loop.
const TURN: f64 = 0.42;
/// The most room looked at; the most joints a tree may have: past that it stops growing, whatever its numbers ask.
const MOST_ROOM: f64 = 26000.0;
const MOST_JOINTS: usize = 3600;

/// A cell's key spread over the table: the keys are small whole numbers in rows, and the usual way of hashing them was most of a tree's time.
#[derive(Default, Clone, Copy)]
struct Spread(u64);
impl std::hash::Hasher for Spread {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, _: &[u8]) {
        unreachable!("keys are whole numbers")
    }
    fn write_i64(&mut self, k: i64) {
        let h = k.cast_unsigned().wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.0 = h ^ (h >> 29);
    }
}
type Cells<T> = HashMap<i64, T, std::hash::BuildHasherDefault<Spread>>;
fn key(x: f64, y: f64, z: f64) -> i64 {
    (x as i64 + 512) * 1_048_576 + (y as i64 + 512) * 1024 + (z as i64 + 512)
}
/// The free room: points in its outline, in cells. A cell's points leave it as they are taken.
struct Room {
    cell: f64,
    cells: Cells<Vec<u32>>,
    at: Vec<V3>,
    taken: usize,
}
impl Room {
    /// Each free point within `far` of p: which, how far it is each way and in all (squared); taken where `f` says so.
    fn near(&mut self, p: V3, far: f64, mut f: impl FnMut(usize, V3, f64) -> bool) {
        let cell = self.cell;
        let (lo, hi): (V3, V3) = (std::array::from_fn(|k| ((p[k] - far) / cell).floor()), std::array::from_fn(|k| ((p[k] + far) / cell).floor()));
        let far2 = far * far;
        let (mut cx, mut taken) = (lo[0], 0);
        while cx <= hi[0] {
            let mut cy = lo[1];
            while cy <= hi[1] {
                let mut cz = lo[2];
                while cz <= hi[2] {
                    if let Some(c) = self.cells.get_mut(&key(cx, cy, cz)) {
                        for i in (0..c.len()).rev() {
                            let m = c[i] as usize;
                            let d = sub(self.at[m], p);
                            let l2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
                            if l2 > far2 || !f(m, d, l2) {
                                continue;
                            }
                            c.swap_remove(i);
                            taken += 1;
                        }
                    }
                    cz += 1.0;
                }
                cy += 1.0;
            }
            cx += 1.0;
        }
        self.taken += taken;
    }
}
/// What may grow: a joint's end (`side` -1) or one of its buds; what it sees of the free room, and whether it sees any.
struct Bud {
    i: usize,
    way: V3,
    side: At,
    toward: V3,
    q: f64,
}
struct Crown<'a> {
    g: &'a Genes,
    r: Stream,
    step: f64,
    high: f64,
    half: f64,
    y0: f64,
    led: bool,
    stems: u32,
    turn: f64,
    /// No shoot goes lower, m.
    floor: f64,
    /// The most joints a bud grows in a year.
    spurt: f64,
    n: Vec<Node>,
    room: Room,
}

pub(crate) fn grow(seed: u32, g: &Genes) -> Skeleton {
    let step = g.step();
    // (Its shoots end some way past the last room they reached, its leaves past them.)
    let (high, half, y0) = (g.tall - step, (step * 1.5).max(g.wide / 2.0 - 1.6 * step), g.tall * g.base);
    let room = Room { cell: 4.0 * step, cells: Cells::default(), at: Vec::new(), taken: 0 };
    let mut c = Crown { g, r: Stream::new(seed, 7), step, high, half, y0, led: g.lead > 0.52, stems: 1, turn: 0.0, floor: 0.6f64.min(high * 0.1), spurt: if g.lead > 0.52 { 2.0 } else { 5.0 }, n: Vec::new(), room };
    c.fill();
    c.stem();
    // (Several trunks share what one would have: some years more, to reach as high.)
    let years = g.years + 3.0 * (f64::from(c.stems) - 1.0);
    let mut year = 0;
    while f64::from(year) < years {
        if !c.year(year) {
            break;
        }
        year += 1;
    }
    c.thinned();
    finished(&c.n, g, c.room.taken as f64 / or_one(c.room.at.len() as f64))
}

impl Crown<'_> {
    fn wild(&mut self, k: f64) -> V3 {
        std::array::from_fn(|_| (self.r.share() - 0.5) * k)
    }
    /// Its room: lopsided its own way.
    fn fill(&mut self) {
        let (g, step, half) = (self.g, self.step, self.half);
        let lop = [self.r.share() * ROUND, 0.25 * g.lop, self.r.share() * ROUND, 0.15 * g.lop];
        let want = MOST_ROOM.min(round(((PI * half * half * (self.high - self.y0) * 0.5) / power(step, 3.0)) * 1.6));
        let mut tries = 0.0;
        while (self.room.at.len() as f64) < want && tries < want * 8.0 {
            tries += 1.0;
            let (x, z, t) = ((self.r.share() * 2.0 - 1.0) * half * 1.4, (self.r.share() * 2.0 - 1.0) * half * 1.4, self.r.share());
            let a = atan2(z, x);
            if length([x, z]) > half * outline_at(g, t) * (1.0 + lop[1] * cos(a - lop[0]) + lop[3] * cos(2.0 * (a - lop[2]) + 5.0 * t)) {
                continue;
            }
            let y = self.y0 + t * (self.high - self.y0);
            let cell = self.room.cell;
            self.room.cells.entry(key((x / cell).floor(), (y / cell).floor(), (z / cell).floor())).or_default().push(self.room.at.len() as u32);
            self.room.at.push([x, y, z]);
        }
    }
    fn bud(&mut self, i: usize) {
        self.turn += GOLDEN * (0.9 + 0.2 * self.r.share());
        let way = self.n[i].way;
        let s0 = aside(way, 0.95);
        let open = self.g.angle * (0.8 + 0.4 * self.r.share());
        let bud = unit(rot(way, rot(unit(cross(way, s0)), way, self.turn), open));
        self.n[i].buds.push(Some(bud));
    }
    /// Its bare stem first, up to its crown, bent its own way. Several trunks: each leans out of the one foot its own way round, and up again.
    fn stem(&mut self) {
        let (g, step) = (self.g, self.step);
        self.turn = self.r.share() * ROUND;
        let root = joint(&mut self.n, [0.0; 3], [0.0, 1.0, 0.0], -1, 0, 0);
        self.stems = round(f64::from(g.stems)).clamp(1.0, 4.0) as u32;
        let stems = f64::from(self.stems);
        let bent = self.r.share() * ROUND;
        let bare = round(self.y0 / step).max(if self.stems > 1 { 3.0 } else { 1.0 }) as usize;
        for s in 0..self.stems {
            let mut at = root;
            let a = bent + (ROUND * (f64::from(s) + if s > 0 { 0.5 * (self.r.share() - 0.5) } else { 0.0 })) / stems;
            let lean = if self.stems > 1 { 0.62f64.min((0.5 * self.half) / (2.0 * step).max(self.y0)) * if s > 0 { 0.75 + 0.5 * self.r.share() } else { 1.0 } } else { 0.0 };
            if lean != 0.0 {
                self.n[root].way = unit([cos(a) * lean, 1.0, sin(a) * lean]);
            }
            for k in 0..bare {
                let b = g.crook * cos((3.1 * k as f64) / bare as f64) + 0.35 * lean;
                let w = self.wild(g.wander * 0.6);
                let way = unit(add(self.n[at].way, [w[0] + cos(a) * b, 0.35, w[2] + sin(a) * b]));
                let p = add(self.n[at].p, mul(way, step));
                let i = joint(&mut self.n, p, way, at as At, 0, 0);
                if at == root && s > 0 {
                    self.n[root].sides.push(i as At);
                } else {
                    self.n[at].main = i as At;
                }
                self.n[at].tip = false;
                at = i;
                if k + 2 >= bare {
                    self.bud(i);
                }
            }
        }
    }
    /// What each bud sees of the room left, each point given to the nearest bud that sees it.
    fn seen(&mut self, year: i32) -> Vec<Bud> {
        let (step, n) = (self.step, &self.n);
        // The room taken by what grew last year.
        for node in n.iter().filter(|node| !node.dead && node.born == year) {
            self.room.near(node.p, 2.0 * step, |_, _, _| true);
        }
        let mut buds: Vec<Bud> = Vec::new();
        for (i, node) in n.iter().enumerate().filter(|(_, node)| !node.dead) {
            if node.tip {
                buds.push(Bud { i, way: node.way, side: -1, toward: [0.0; 3], q: 0.0 });
            }
            buds.extend(node.buds.iter().enumerate().filter_map(|(side, way)| way.map(|way| Bud { i, way, side: side as At, toward: [0.0; 3], q: 0.0 })));
        }
        let wide_open = cos(1.15);
        let mut best = vec![(f64::INFINITY, 0usize); self.room.at.len()];
        for (k, b) in buds.iter().enumerate() {
            self.room.near(n[b.i].p, 4.0 * step, |m, d, l2| {
                let ahead = dot(d, b.way);
                if l2 < best[m].0 && ahead > 0.0 && ahead * ahead >= wide_open * wide_open * l2 {
                    best[m] = (l2, k);
                }
                false
            });
        }
        for (m, (far, k)) in best.iter().enumerate().filter(|(_, b)| b.0 != f64::INFINITY) {
            let b = &mut buds[*k];
            let (p, l) = (n[b.i].p, or_one(far.sqrt()));
            b.q = 1.0;
            for (axis, toward) in b.toward.iter_mut().enumerate() {
                *toward += (self.room.at[m][axis] - p[axis]) / l;
            }
        }
        buds
    }
    /// How much room there is for all that stands on each joint, down to the foot; then the vigour back up, more to the leader: which buds grow, by how
    /// many joints.
    fn shared(&mut self, buds: &[Bud]) -> Vec<(usize, u32)> {
        let (g, led, most) = (self.g, self.led, self.spurt);
        let n = &mut self.n;
        let mut own: Vec<Vec<usize>> = vec![Vec::new(); n.len()];
        for node in n.iter_mut() {
            node.q = 0.0;
        }
        for (k, b) in buds.iter().enumerate() {
            own[b.i].push(k);
            n[b.i].q += b.q;
        }
        for i in (1..n.len()).rev() {
            if !n[i].dead {
                let (parent, q) = (n[i].parent as usize, n[i].q);
                n[parent].q += q;
            }
        }
        let mut v = vec![0.0; n.len()];
        v[0] = g.vigour * n[0].q;
        let mut grown = Vec::new();
        for i in 0..n.len() {
            let node = &n[i];
            if node.dead || v[i] == 0.0 {
                continue;
            }
            if i == 0 && self.stems > 1 {
                // (Several trunks: each has its own roots. By its room alone, the one ahead took all and left the others bare sticks at its foot.)
                let trunks: Vec<usize> = std::iter::once(node.main).chain(node.sides.iter().copied()).map(|c| c as usize).filter(|c| n[*c].q != 0.0).collect();
                for c in &trunks {
                    v[*c] = v[i] * (0.7 / trunks.len() as f64 + (0.3 * n[*c].q) / node.q);
                }
                continue;
            }
            let lead = if node.order == 0 || !led { g.lead } else { 0.5 };
            let of = |side: bool| own[i].iter().map(|k| &buds[*k]).filter(|b| (b.side >= 0) == side).fold(0.0, |s, b| s + b.q);
            let main = if node.main >= 0 { n[node.main as usize].q } else { of(false) };
            let side = node.sides.iter().fold(0.0, |s, c| s + n[*c as usize].q) + of(true);
            let all = lead * main + (1.0 - lead) * side;
            if all == 0.0 {
                continue;
            }
            let v_main = (v[i] * lead * main) / all;
            let v_side = v[i] - v_main;
            if node.main >= 0 {
                v[node.main as usize] = v_main;
            }
            for c in &node.sides {
                v[*c as usize] = if side == 0.0 { 0.0 } else { (v_side * n[*c as usize].q) / side };
            }
            for k in &own[i] {
                let b = &buds[*k];
                if b.q == 0.0 {
                    continue;
                }
                let by_room = if b.side < 0 {
                    v_main
                } else if side == 0.0 {
                    0.0
                } else {
                    (v_side * b.q) / side
                };
                let got = by_room.max(if led && (node.order == 0 || b.side < 0) { 1.0 } else { 0.0 });
                if got >= 1.0 {
                    grown.push((*k, most.min(got.floor()) as u32));
                }
            }
        }
        grown
    }
    /// A bud grown by so many joints, turning to its free room and up.
    fn shoot(&mut self, b: &Bud, long: u32, year: i32) {
        let (g, step) = (self.g, self.step);
        let order = self.n[b.i].order + u32::from(b.side >= 0);
        let to = unit(b.toward);
        let (mut on, mut way) = (b.i, b.way);
        for s in 0..long {
            let was = way;
            let rise = [0.0, if order > 0 { g.rise_side } else { g.rise }, 0.0];
            way = unit(add(add(add(way, mul(to, g.space)), rise), self.wild(g.wander)));
            // (Never round in a loop: so much a joint at most, and a bough never back towards its stem.)
            let c = dot(way, was);
            if (s > 0 || b.side < 0) && c < cos(TURN) {
                way = unit(add(mul(was, cos(TURN)), mul(unit(sub(way, mul(was, c))), sin(TURN))));
            }
            let p = add(self.n[on].p, mul(way, step));
            if p[1] < self.floor {
                break;
            }
            let i = joint(&mut self.n, p, way, on as At, order, year + 1);
            if s == 0 && b.side >= 0 {
                self.n[on].sides.push(i as At);
            } else {
                self.n[on].main = i as At;
                self.n[on].tip = false;
            }
            on = i;
            self.bud(i);
        }
        if b.side >= 0 {
            self.n[b.i].buds[b.side as usize] = None;
        }
    }
    /// Its shade: each shoot's end darkens a widening pyramid of cells under it; boughs whose ends are left in the dark fall.
    fn shaded(&mut self, year: i32) {
        let cell = 1.6 * self.step;
        let cell_of = |p: V3| -> V3 { std::array::from_fn(|k| (p[k] / cell).floor()) };
        let mut shade: Cells<f64> = Cells::default();
        let n = &mut self.n;
        for node in n.iter().filter(|node| !(node.dead || node.main >= 0 || node.order == 0)) {
            let [x, y, z] = cell_of(node.p);
            for d in 1..=5i32 {
                let dark = 0.2 * power(1.7, -f64::from(d));
                for a in -d..=d {
                    for b in -d..=d {
                        *shade.entry(key(x + f64::from(a), y - f64::from(d), z + f64::from(b))).or_insert(0.0) += dark;
                    }
                }
            }
        }
        for node in n.iter_mut() {
            (node.lit, node.ends) = (0.0, 0.0);
        }
        for i in (1..n.len()).rev() {
            if n[i].dead {
                continue;
            }
            if n[i].main < 0 {
                let [x, y, z] = cell_of(n[i].p);
                n[i].ends += 1.0;
                n[i].lit += 0f64.max(1.0 - shade.get(&key(x, y, z)).copied().unwrap_or(0.0));
            }
            let (parent, lit, ends) = (n[i].parent as usize, n[i].lit, n[i].ends);
            n[parent].lit += lit;
            n[parent].ends += ends;
        }
        for i in 1..n.len() {
            let node = &n[i];
            if !node.dead && node.order > n[node.parent as usize].order && year - node.born > 2 && node.lit / or_one(node.ends) < self.g.shed {
                fell(n, i);
            }
        }
    }
    /// One year. False: nothing grew, or it has all the joints a tree may have.
    fn year(&mut self, year: i32) -> bool {
        let buds = self.seen(year);
        let grown = self.shared(&buds);
        if grown.is_empty() || self.n.len() > MOST_JOINTS {
            return false;
        }
        for (k, long) in grown {
            self.shoot(&buds[k], long, year);
        }
        self.shaded(year);
        true
    }
    /// What hangs on alone low on its trunk once it is grown, and long boughs all but bare: gone, as in any wood. Of several trunks, one that came to
    /// nothing: gone too.
    fn thinned(&mut self) {
        let (g, n) = (self.g, &mut self.n);
        let borne = |n: &[Node]| {
            let mut bears = vec![1.0; n.len()];
            for i in (1..n.len()).rev() {
                if !n[i].dead {
                    bears[n[i].parent as usize] += bears[i];
                }
            }
            bears
        };
        let bears = borne(n);
        // (Against what this tree's boughs bear on the whole: an umbrella's are long and bare.)
        let all = or_one(n[0].ends);
        let usual = bears[0] / all;
        for i in 1..n.len() {
            let node = &n[i];
            if node.dead || node.order == n[node.parent as usize].order {
                continue;
            }
            let alone = node.order == 1 && node.p[1] < self.y0 + 0.14 * (self.high - self.y0) && node.ends < 0.045 * all;
            if alone || (bears[i] > 8.0 && bears[i] > if g.flat > 0.3 { 1.7 } else { 1.35 } * usual * node.ends) {
                fell(n, i);
            }
        }
        if n[0].sides.is_empty() {
            return;
        }
        let mut left: Vec<f64> = n.iter().map(|node| if node.dead { 0.0 } else { 1.0 }).collect();
        for i in (1..n.len()).rev() {
            if !n[i].dead {
                left[n[i].parent as usize] += left[i];
            }
        }
        // (The first of them too: the one that bears most is its main line.)
        let mut trunks: Vec<At> = std::iter::once(n[0].main).chain(n[0].sides.iter().copied()).filter(|i| *i >= 0).collect();
        trunks.sort_by(|a, b| left[*b as usize].total_cmp(&left[*a as usize]));
        n[0].main = trunks[0];
        n[0].sides = trunks[1..].to_vec();
        for i in &trunks[1..] {
            if left[*i as usize] < (0.3 / f64::from(self.stems)) * left[0] {
                fell(n, *i as usize);
            }
        }
    }
}

/// A bough and all it bears, off its tree.
fn fell(n: &mut [Node], i: usize) {
    let on = n[i].parent as usize;
    n[on].sides.retain(|c| *c != i as At);
    let mut left = vec![i];
    while let Some(j) = left.pop() {
        n[j].dead = true;
        if n[j].main >= 0 {
            left.push(n[j].main as usize);
        }
        left.extend(n[j].sides.iter().map(|s| *s as usize));
    }
}
