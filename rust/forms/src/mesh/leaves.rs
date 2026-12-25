// A crown's leaves, in flat sprays on its last shoots, lit a mass at a time; a spire's needles, a spray on each side twig, lit a bough at a time; their bare
// twigs, seen in winter and through the gaps.
use std::collections::HashMap;
use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{atan2, cos, length, power, round, sin};

use super::lay::{TwigCard, coarse_at};
use super::{Level, Mesh, card, mat};
use crate::grow::aged::whole;
use crate::grow::{Joint, Skeleton, V3, add, cross, dot, mul, sub, unit};
use crate::leaf::Spray;
use crate::species::Matter;

/// Its twig cards' share of its limit, at most.
const TWIG_SHARE: f64 = 0.16;
/// A crown's masses of leaves: every bough bearing at least so much of its last shoots is one, lit as one round heap (some 12 to 30 a tree).
const MASS: f64 = 1.0 / 16.0;
const GOLDEN: f64 = 2.39996;
/// A crown's sprays at its far level: so many of the full one's, so many times as long, so much of it behind their shoot: as many leaves as the middle one
/// shows, out to where its own end, or a crown would swell as it changed level.
const FAR: (f64, f64, f64) = (0.14, 2.4, 0.41);

/// How long a card is, m: by its shoots' own reach and its leaves.
pub(crate) fn card_for(t: &Skeleton, o: &Matter) -> f64 {
    let step = t.joints.get(1).map_or(0.5, |j| length(sub(j.p, t.joints[0].p)));
    1f64.min(0.36f64.max(0.85 * step + 0.9 * o.leaf.long + 0.2))
}
/// Its spray: each leaf up to twice as long as in life, the smallest more (a crown of real ones would be all gaps, or cost too much).
pub(crate) fn spray_of(t: &Skeleton, o: &Matter) -> Spray {
    o.leaf.spray((2.0 * o.leaf.long).max(0.085), card_for(t, o))
}
/// All its twig cards others leave from; of the rest as many as its share has room for, evenly.
fn twigs_drawn(all: &[TwigCard], limit: f64, none_bare: bool) -> Vec<TwigCard> {
    let mut twigs: Vec<TwigCard> = all.iter().filter(|c| c.bears).copied().collect();
    let bare: Vec<&TwigCard> = all.iter().filter(|c| !c.bears).collect();
    let room = if none_bare { 0.0 } else { 0f64.max(((limit * TWIG_SHARE) / 2.0).floor() - twigs.len() as f64) };
    let every = 1f64.max(bare.len() as f64 / 1f64.max(room));
    if room != 0.0 {
        twigs.extend(bare.iter().enumerate().filter(|(k, _)| (*k as f64 / every).floor() != ((*k as f64 - 1.0) / every).floor()).map(|(_, c)| **c));
    }
    twigs
}
/// Its twigs, last of all: each as thick as its wood, whatever its card's length.
fn twigs_on(m: &mut Mesh, twigs: &[TwigCard], o: &Matter, crown: V3, salt: usize, mid: bool) {
    let mut s = Stream::new(salt as u32, 43);
    for TwigCard { a, b, r: thick, .. } in twigs {
        let (a, b) = (*a, *b);
        let long = length(sub(b, a));
        let long = if long == 0.0 { 0.1 } else { long };
        let up = unit(cross(sub(b, a), std::array::from_fn(|_| s.share() - 0.5)));
        // (Round and thin, they are lit from every side: mostly from above, their own side of the crown a little.)
        let look = unit(add(mul(unit(sub(b, crown)), 0.45), [0.0, 0.8, 0.0]));
        let k = 0.99f64.min(0.12f64.max((1.5 * thick) / (0.014 * long)));
        card(m, [a, b], long * if mid { 0.46 } else { 0.4 }, up, o.twig_col, mat::TWIG + 0.449 * k, |_| look);
    }
}

/// A mass of leaves: its middle (under its shoots' own), how many shoots, how wide, its own tone.
struct Heap {
    at: V3,
    n: f64,
    wide: f64,
    tone: f64,
}
/// Its last shoots, each in its mass; its crown's box.
struct Shoots {
    young: Vec<usize>,
    on: Vec<usize>,
    heaps: Vec<Heap>,
    lo: V3,
    hi: V3,
}
/// Which mass each shoot is in: its bough's, from where that bears enough of them, never its stem's.
fn shoots(joints: &[Joint], young: Vec<usize>) -> Shoots {
    let mut bears = vec![0.0; joints.len()];
    for i in &young {
        bears[*i] = 1.0;
    }
    for i in (1..joints.len()).rev() {
        bears[joints[i].parent as usize] += bears[i];
    }
    let enough = young.len() as f64 * MASS;
    let (mut heaps, mut of): (Vec<Heap>, HashMap<usize, usize>) = (Vec::new(), HashMap::new());
    let (mut lo, mut hi): (V3, V3) = ([1e9; 3], [-1e9; 3]);
    let on: Vec<usize> = young
        .iter()
        .map(|i| {
            let mut k = *i;
            while bears[k] < enough && joints[k].parent > 0 && (joints[joints[k].parent as usize].order > 0 || joints[k].order == 0) {
                k = joints[k].parent as usize;
            }
            let p = joints[*i].p;
            let c = *of.entry(k).or_insert(heaps.len());
            if c == heaps.len() {
                heaps.push(Heap { at: [0.0; 3], n: 0.0, wide: 0.0, tone: 0.0 });
            }
            heaps[c].at = add(heaps[c].at, p);
            heaps[c].n += 1.0;
            for q in 0..3 {
                (lo[q], hi[q]) = (lo[q].min(p[q]), hi[q].max(p[q]));
            }
            c
        })
        .collect();
    let mut tones = Stream::new(young.len() as u32, 44);
    for c in &mut heaps {
        c.at = mul(c.at, 1.0 / c.n);
        c.tone = tones.share();
    }
    for (k, i) in young.iter().enumerate() {
        let c = &mut heaps[on[k]];
        c.wide = c.wide.max(length(sub(joints[*i].p, c.at)));
    }
    for c in &mut heaps {
        c.wide = c.wide.max(0.5);
        c.at[1] -= 0.45 * c.wide;
    }
    Shoots { young, on, heaps, lo, hi }
}

pub(crate) struct Leafing<'a> {
    pub t: &'a Skeleton,
    pub o: &'a Matter,
    pub level: &'a mut Level,
    pub limit: f64,
}
impl Leafing<'_> {
    /// Its leaves.
    pub fn leaves(&mut self, m: &mut Mesh, all: &[TwigCard], seed: f64) {
        let (joints, leaf, mid, o) = (&self.t.joints, &self.o.leaf, self.level.mid, self.o);
        let mut r = Stream::new(whole(seed), 42);
        let young: Vec<usize> = (0..joints.len()).filter(|i| joints[*i].far <= 2 && joints[*i].parent >= 0 && !joints[*i].bare).collect();
        if young.is_empty() {
            let middle = mul(joints.iter().fold([0.0; 3], |s, j| add(s, j.p)), 1.0 / joints.len() as f64);
            return twigs_on(m, all, o, middle, all.len(), mid);
        }
        let s = shoots(joints, young);
        let (lo, hi, many) = (s.lo, s.hi, s.young.len() as f64);
        let crown = mul(add(lo, hi), 0.5);
        // (A quarter of its crown's skin: a round one's shadow at noon; a column's leaves are up its sides.)
        let span = (hi[0] - lo[0] + hi[2] - lo[2]) / 2.0 + 1.0;
        let covers = (PI / 4.0) * (0.3 * span * span + 0.7 * span * (hi[1] - lo[1] + 1.0));
        let (size, spray) = (card_for(self.t, o), spray_of(self.t, o));
        // So many that they lie as deep as its leaves over its ground, six at most, as many wherever they are: bigger and fewer the higher.
        // (A third more than in life: its sprays lie over each other, and a crown one sees through is a drawing of twigs.)
        let layers = 6f64.min(1.35 * leaf.area);
        let twigs = twigs_drawn(all, self.limit, o.kept);
        // (Never so few that a shoot is seen through: a narrow crown's are soon counted.)
        let want = (20.0 * many * 1f64.min(layers / 5.0)).max((layers * covers) / (leaf.on(&spray) * size * size));
        let share: Vec<f64> = s.young.iter().map(|i| power(coarse_at(joints[*i].p[1]), -2.0)).collect();
        let all_shares = share.iter().fold(0.0, |s, k| s + k);
        let (share_of, larger, behind) = if self.level.far { FAR } else { (if mid { 0.36 } else { 1.0 }, if mid { 1.5 } else { 1.0 }, 0.06) };
        let asked = (all_shares / many) * want * share_of;
        let cards = ((self.limit - m.triangles() - 2.0 * twigs.len() as f64 - 2.0) / 2.0).min(asked).floor();
        // (Far off, where it has room for few, larger still: its crown thick, its leaves too small to be told apart.)
        let bigger = larger * if self.level.far { 1.8f64 } else { 1.35 }.min((asked / cards).sqrt());
        let way_of = |i: usize| unit(sub(joints[i].p, joints[joints[i].parent as usize].p));
        // (How far its short side twigs, too thin to draw, hold its sprays out: half way to the next shoot.)
        let held = 1.25 * length(sub(joints[1].p, joints[0].p));
        let (mut pick, mut till, mut nth) = (0, share[0], 0u32);
        let mut n = 0.0;
        while n < cards {
            // (In turn over all its shoots, evenly along their shares: none bare, none heaped.)
            let along = ((n + r.share()) * all_shares) / cards;
            n += 1.0;
            while pick < s.young.len() - 1 && till < along {
                pick += 1;
                till += share[pick];
                nth = 0;
            }
            let (i, heap, k) = (s.young[pick], &s.heaps[s.on[pick]], nth);
            nth += 1;
            let j = &joints[i];
            let (back, aside, lean, lift, tall, shade) = (r.share(), r.share() - 0.5, r.share() - 0.5, r.share() - 0.5, r.share(), r.share());
            let long = size * (0.82 + 0.36 * tall) * bigger * coarse_at(j.p[1]);
            // The plane its leaves lie in: near level low down and inside, steeper on top and outside, leaning out; its spray turned about it.
            let from = sub(j.p, crown);
            let far = length([from[0], from[2]]);
            let high = 1f64.min(0f64.max(0.5 * ((j.p[1] - lo[1]) / (hi[1] - lo[1] + 0.1)) + (0.5 * far) / (0.5 * span)));
            let round_it = atan2(from[2], from[0]) + aside * 1.2;
            let hung = k % 3 == 2;
            let tilt = if hung { 1.25 } else { ((18.0 + (leaf.tilt - 18.0) * high) * PI) / 180.0 + lean * 0.35 };
            let out = [cos(round_it), 0.0, sin(round_it)];
            let normal = unit(add(mul(out, sin(tilt)), [0.0, cos(tilt), 0.0]));
            let flat = |v: V3| unit(sub(v, mul(normal, dot(v, normal))));
            let w = flat(add(way_of(i), mul(out, 0.45)));
            let side = cross(normal, w);
            // (Straight on at its end, then to one side and the other, fanned; one in three hangs, out and down.)
            let turn = if k == 0 { aside * 0.3 } else { (if k % 2 == 1 { 1.0 } else { -1.0 }) * (0.4 + 0.75 * back) };
            let spread = add(mul(w, cos(turn)), mul(side, sin(turn)));
            let to = unit(add(if hung { flat(add(mul(out, 0.5), [0.0, -1.0, 0.0])) } else { spread }, [0.0, -(0.06 + 0.7 * leaf.hang), 0.0]));
            // (Three sprays to a side twig, the twigs round the shoot by the golden angle, the first on its own end.)
            let twig = f64::from(k / 3);
            let (a1, way) = (twig * GOLDEN + i as f64, way_of(i));
            let u = unit(cross(way, if way[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
            let reach = if twig == 0.0 { 0.0 } else { held * (0.55 + 0.45 * ((twig * 0.618) % 1.0)) };
            // (Out and up from the shoot: the leaves in front, the wood behind them, as a crown is seen; inside and under it as they come.)
            let lies = 0.22 * long * high;
            let off = add(mul(add(add(mul(u, cos(a1)), mul(cross(way, u), sin(a1))), mul(out, 0.35)), reach), [out[0] * lies, 0.75 * lies, out[2] * lies]);
            let foot = add(add(add(j.p, off), mul(sub(joints[j.parent as usize].p, j.p), if k == 0 { 0.1 } else { back })), mul(normal, lift * 0.4 * long));
            let a = add(foot, mul(to, -behind * long));
            let tip = add(a, mul(to, long));
            // Its colour mostly its mass's, darker under it.
            let under = 1f64.min(0f64.max((sub(mul(add(a, tip), 0.5), heap.at)[1] / heap.wide + 0.35) / 1.1));
            let tone = 0.65 * heap.tone + 0.35 * shade;
            let col = mul(add(mul(o.cols[0], tone), mul(o.cols[1], 1.0 - tone)), 0.66 + 0.4 * under);
            let look = |p: V3| unit(add(add(mul(unit(sub(p, heap.at)), 0.8), mul(unit(sub(p, crown)), 0.3)), mul(normal, 0.14)));
            card(m, [a, tip], spray.half * long, normal, col, self.level.own_leaf(mat::SPRAY), look);
        }
        twigs_on(m, &twigs, o, crown, all.len(), mid);
    }
}

/// Where a spire's spray goes: from where to where, the way it faces, its bough, whether it is the bough's own stalk.
struct Spot {
    a: V3,
    b: V3,
    n: V3,
    bough: usize,
    stalk: bool,
}
fn spots(joints: &[Joint], r: &mut Stream) -> (Vec<Spot>, V3) {
    let mut spots = Vec::new();
    let mut of: Vec<usize> = (0..joints.len()).collect();
    let way_to = |i: usize| unit(sub(joints[i].p, joints[joints[i].parent as usize].p));
    for (i, j) in joints.iter().enumerate() {
        if j.parent >= 0 && joints[j.parent as usize].order > 0 {
            of[i] = of[j.parent as usize];
        }
        if j.bare || j.order == 0 || j.parent < 0 {
            continue;
        }
        let (from, way) = (joints[j.parent as usize].p, way_to(i));
        // (The stalk's own: flat along it; a twig's: in the plane it makes with its bough.)
        let stalk = j.order == 1;
        let along = if stalk { [0.0, 1.0, 0.0] } else { cross(way, way_to(j.parent as usize)) };
        let up = if stalk { cross(unit(cross(way, along)), way) } else { along };
        let n = unit(if up[1] < 0.0 { mul(up, -1.0) } else { up });
        // (Its inner third bare of them where the next joint has no twigs: the light is gone there.)
        if stalk && j.main >= 0 && j.sides.is_empty() {
            continue;
        }
        let past = if !stalk {
            0.14
        } else if j.main < 0 {
            0.3
        } else {
            0.12
        };
        spots.push(Spot { a: if stalk { from } else { add(from, mul(sub(j.p, from), 0.05)) }, b: add(j.p, mul(way, past + 0.1 * r.share())), n, bough: of[i], stalk });
    }
    let top = joints.iter().fold([0.0, -1.0, 0.0], |s, j| if j.p[1] > s[1] && j.order == 0 { j.p } else { s });
    if !joints.iter().any(|j| j.order == 0 && j.bare && j.main < 0) {
        // (A few round its top.)
        for k in 0..5 {
            let (k, a) = (f64::from(k), f64::from(k) * 2.4);
            spots.push(Spot {
                a: sub(top, [0.0, 0.5 - 0.09 * k, 0.0]),
                b: add(top, [0.22 * cos(a), 0.05 + 0.06 * k, 0.22 * sin(a)]),
                n: [sin(a), 0.2, -cos(a)],
                bough: 0,
                stalk: true,
            });
        }
    }
    (spots, top)
}
impl Leafing<'_> {
    /// A spire's needles: where its share has no room for all, every so many of them, each bigger; where it has more, a second one across the first.
    pub fn boughs(&mut self, m: &mut Mesh, all: &[TwigCard], seed: f64) {
        let (joints, o, mid) = (&self.t.joints, self.o, self.level.mid);
        let mut r = Stream::new(whole(seed), 42);
        let spray = spray_of(self.t, o);
        let (spots, top) = spots(joints, &mut r);
        let crown = joints.iter().fold(0.5f64, |s, j| s.max(if j.order > 0 { length([j.p[0], j.p[2]]) } else { 0.0 }));
        let twigs = twigs_drawn(all, self.limit, false);
        let cards = 0f64.max(((self.limit - m.triangles() - 2.0 * twigs.len() as f64 - 2.0) / 2.0).floor());
        let each = cards / 1f64.max(spots.len() as f64);
        let bigger = if self.level.far { 2.3f64 } else { 1.9 }.min(1f64.max(if each < 1.0 { 1.0 / each.sqrt() } else { 1.0 }));
        let mut tones = Stream::new(spots.len() as u32, 44);
        let mut tone: HashMap<usize, f64> = HashMap::new();
        let mut put = |m: &mut Mesh, s: &Spot, roll: f64, r: &mut Stream, level: &mut Level| {
            let way = unit(sub(s.b, s.a));
            let long = length(sub(s.b, s.a)) * (0.94 + 0.12 * r.share()) * if s.stalk { 1.0 } else { 0.5 + 0.5 * bigger };
            let n = unit(add(mul(s.n, cos(roll)), mul(cross(way, s.n), sin(roll))));
            let b = add(s.a, mul(way, long));
            let its = *tone.entry(s.bough).or_insert_with(|| tones.share());
            let middle = mul(add(s.a, b), 0.5);
            let out = unit([middle[0], 0.001, middle[2]]);
            let far = 1f64.min(length([middle[0], middle[2]]) / crown);
            // (Darker within, and under: a hanging twig by how far it hangs.)
            let (light, dark) = (0.6 * its + 0.4 * r.share(), 1.0 - 0.6 * its - 0.4 * r.share());
            let col = mul(add(mul(o.cols[0], light), mul(o.cols[1], dark)), 0.62 + 0.28 * far + 0.16 * 0f64.max(n[1]) - 0.14 * 0f64.max(-way[1]));
            let look = unit(add(add(mul(out, 0.62), [0.0, 0.5 + 0.25 * n[1], 0.0]), mul(n, 0.2)));
            let wide = 0.62f64.min(spray.half * 1.06) * long * if s.stalk { 1.0 } else { 0.6 + 0.4 * bigger } * power(bigger, 0.5);
            card(m, [s.a, b], wide, n, col, level.own_leaf(mat::SPRAY), |_| look);
        };
        let mut done = 0.0;
        let part = 1f64.min(each);
        for (k, s) in spots.iter().enumerate() {
            if ((k as f64 + 1.0) * part).floor() == (k as f64 * part).floor() {
                continue;
            }
            let roll = 0.5 * (r.share() - 0.5);
            put(m, s, roll, &mut r, self.level);
            done += 1.0;
        }
        // (As many again as there is room for, each turned round its twig: brushes, not plates.)
        let more = (cards - done).min(round(2.4 * spots.len() as f64));
        let mut k = 0.0;
        while k < more {
            let s = &spots[(((k * 0.618) % 1.0) * spots.len() as f64) as usize];
            let roll = if k % 2.0 == 1.0 { 1.0 } else { -1.0 } * (0.75 + 0.5 * r.share());
            put(m, s, roll, &mut r, self.level);
            k += 1.0;
        }
        twigs_on(m, &twigs, o, [0.0, 0.6 * top[1], 0.0], all.len(), mid);
    }
}
