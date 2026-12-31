//! Streams by one another (rust-plan/24, RW1): none runs higher over its land than a deeper one's valley leaves it, none goes over another. A cell's streams know those they may join; those of
//! the cells beside it are laid apart, and crossed them at heights of their own: one's water stood over the other's valley.
use super::*;

/// So near its ends no stream is cut in two, of the planet's radius: some 60 m.
const ENDS: f64 = 1e-5;
/// So far past the one it runs into it begins again, of the planet's radius: some 400 m, a finest cell.
const BEGINS: f64 = 7e-5;
/// So many parts at the most are made of one.
const PARTS: usize = 6;
/// So far over the land another's valley leaves it, m, a stream runs down that valley's side; how finely it is looked for along it, m, by how many steps.
pub(super) const HANGS: f64 = 3.0;
const LOOKED: (f64, [f64; 2]) = (300.0, [8.0, 48.0]);
/// Down that side it cuts a gully alone, so wide, m; over that valley's floor, one so wide at the least, m, it falls by so much of its way, m at the most.
const GULLY: f64 = 700.0;
/// Its sides down a glacier's wall, as steep as fresh rock's: by those of the valley over it, all but level at its brink, it took the wall off for half a kilometre.
const ROCK: f64 = 0.8;
const FLOORED: [f64; 3] = [30.0, 0.002, 1.5];

/// Down into a glacier's trough it falls by its own gully, cut under a U that is hollow: a way along the U's own slopes, turning so far out of its floor, of the trough's half or of as far as it
/// came; no trough so narrow, m.
const DOWN: ([f64; 2], f64) = ([0.75, 0.25], 60.0);

/// How high these rivers' valleys leave the land at a place, m over its sea: up from each one's floor as steep as it is told, as far as the rule cuts them whole (`rules/tileRivers.wgsl`
/// `valleys`).
pub(super) fn left_by<'a>(p: V3, radius_m: f64, rivers: impl Iterator<Item = &'a Chord>) -> f64 {
    rivers.fold(f64::INFINITY, |least, r| {
        let (ab, ad) = (sub(r.b, r.a), sub(p, r.a));
        let len2 = dot(ab, ab);
        let t = if len2 > 0.0 { (dot(ad, ab) / len2).clamp(0.0, 1.0) } else { 0.0 };
        let to: V3 = core::array::from_fn(|i| ad[i] - t * ab[i]);
        // (Plainly out of its reach, as most are.)
        if dot(to, to) * radius_m * radius_m > 0.65 * r.reach * r.reach {
            return least;
        }
        let off = radius_m * long(to);
        if off < 0.8 * r.reach { least.min(r.bed_a + (r.bed_b - r.bed_a) * t + r.over(off)) } else { least }
    })
}
/// Where a stream runs into another it crosses, or down into one whose valley it hangs over.
#[derive(Clone, Copy, Debug)]
pub struct Cut {
    /// How far along it, 0 to 1, and where; how far along it begins again (1: nowhere).
    t: f64,
    at: V3,
    again: f64,
    /// Where it hangs over that one's valley: how high it leaves its own line there, m; and the way down that side to its floor, how high, if it is a wide one or a trough.
    hangs: Option<f64>,
    down: [Option<(V3, f64)>; 2],
    /// Whether that side is a glacier's wall.
    wall: bool,
    /// The other's cell, how far along that one, its bed there, m, its number as it was laid; whether it comes to it from its left.
    on: Spot,
    u: f64,
    bed: f64,
    stem: u16,
    left: bool,
}
/// A stream's cuts (`Twigs::cuts`), and what it ends in, the next one of its own river or another: its cell, how far along that one, its number as it was laid.
#[derive(Clone, Debug)]
pub struct Parted {
    cuts: Range<usize>,
    end: Option<(Spot, f64, u16)>,
}
fn bed(c: &Chord, t: f64) -> f64 {
    c.bed_a + (c.bed_b - c.bed_a) * t
}
fn on(c: &Chord, t: f64) -> V3 {
    unit(core::array::from_fn(|i| c.a[i] + t * (c.b[i] - c.a[i])))
}
/// How far along a stream it is nearest a place.
pub(super) fn nearest(c: &Chord, p: V3) -> f64 {
    let ab = sub(c.b, c.a);
    let len2 = dot(ab, ab);
    if len2 > 0.0 { (dot(sub(p, c.a), ab) / len2).clamp(0.0, 1.0) } else { 0.0 }
}
/// Whether another's valley lies too far off a stream, or too high, to leave the land well under it anywhere along it: told at once, by how near the two ways
/// come and how low that valley can be there; said only of those `hung_over` would find nothing of, step by step.
fn clear_of(own: &Chord, o: &Chord, radius_m: f64) -> bool {
    let ab = sub(o.b, o.a);
    let len2 = dot(ab, ab);
    if len2 <= 0.0 {
        return false;
    }
    // (Its two ends by the other's line: how far along it, and off it which way. All between them lie straight between those.)
    let [(s, p), (t, q)] = [own.a, own.b].map(|e| {
        let ad = sub(e, o.a);
        let t = dot(ad, ab) / len2;
        (t, core::array::from_fn::<f64, 3, _>(|i| ad[i] - t * ab[i]))
    });
    let pq = sub(q, p);
    let turn = dot(pq, pq);
    let nearest = if turn > 0.0 { (-dot(p, pq) / turn).clamp(0.0, 1.0) } else { 0.0 };
    let aside: V3 = core::array::from_fn(|i| p[i] + nearest * pq[i]);
    let past = (s.min(t) - 1.0).max(-s.max(t)).max(0.0);
    // (Its places are on the ground, not on the straight way through it: so far over that at the most.)
    let lift = [own.a, own.b].iter().fold(0.0, |m: f64, e| m.max((1.0 - long(*e)).abs())) + 0.25 * dot(sub(own.b, own.a), sub(own.b, own.a));
    let off = radius_m * ((dot(aside, aside) + past * past * len2).sqrt() - lift) - 0.1;
    off >= 0.8 * o.reach || own.bed_a.max(own.bed_b) - (o.bed_a.min(o.bed_b) + o.over(off.max(0.0))) < HANGS - 0.01
}
/// From where to where along a stream another's valley leaves the land well under it: its first such stretch.
fn hung_over(own: &Chord, o: &Chord, radius_m: f64) -> Option<[f64; 2]> {
    let long_m = length(own) * radius_m;
    let apart = radius_m * long(sub(unit(core::array::from_fn(|i| own.a[i] + own.b[i])), unit(core::array::from_fn(|i| o.a[i] + o.b[i]))));
    if o.bed_a.min(o.bed_b) + HANGS > own.bed_a.max(own.bed_b) || apart > 0.5 * (long_m + length(o) * radius_m) + 0.8 * o.reach || clear_of(own, o, radius_m) {
        return None;
    }
    let hangs = |t: f64| bed(own, t) - left_by(on(own, t), radius_m, core::iter::once(o)) > HANGS;
    let n = (long_m / LOOKED.0).ceil().clamp(LOOKED.1[0], LOOKED.1[1]);
    let first = (0..=n as u32).map(|i| f64::from(i) / n).find(|t| hangs(*t))?;
    // (Its two ends, by halves.)
    let end = |mut is: f64, mut no: f64| {
        for _ in 0..6 {
            let half = 0.5 * (is + no);
            *(if hangs(half) { &mut is } else { &mut no }) = half;
        }
        is
    };
    let from = if first > 0.0 { end(first, first - 1.0 / n) } else { 0.0 };
    let mut last = first;
    while last < 1.0 && hangs((last + 1.0 / n).min(1.0)) {
        last = (last + 1.0 / n).min(1.0);
    }
    Some([from, if last < 1.0 { end(last, (last + 1.0 / n).min(1.0)) } else { 1.0 }])
}
/// The way down another's valley's side to that one's floor, from so far off it (`from`), to it (`at`, its bed there): straight to its floor's edge; into a trough by two turns, each where two of
/// the U's own slopes meet, so that no water stands over its ground; nor over the straight way from where it falls, so high (`high`), so that none climbs.
fn way_down(o: &Chord, (at, low): (V3, f64), (from, off, high): (V3, f64, f64)) -> [Option<(V3, f64)>; 2] {
    let on = |out: f64, over: f64| Some((unit(core::array::from_fn(|i| at[i] + (out / off) * (from[i] - at[i]))), low + if o.trough > 0.0 { over.min((high - low).max(0.0) * out / off) } else { over }));
    let level = |out: f64| (FLOORED[1] * out).min(FLOORED[2]);
    let came = (off - o.floor).min(o.trough);
    if came > DOWN.1 {
        let [upper, lower] = DOWN.0.map(|share| o.floor + share * came);
        return [on(upper, (o.side * came * came / (4.0 * o.trough)).max(2.0 * FLOORED[2])), on(lower, level(lower))];
    }
    [if o.floor > FLOORED[0] && off > o.floor + 5.0 { on(o.floor, level(o.floor)) } else { None }, None]
}
/// Which of these a stream (its number) falls to from so high (m) at a glacier's brink, the `n`th's: the first its straight way there meets, or it went over that one in the air; how far along it.
fn falls_to(others: &[Other], mut n: usize, stem: u16, (from, high): (V3, f64)) -> (usize, f64) {
    for _ in 0..if others[n].1.trough > 0.0 { 4 } else { 0 } {
        let at = on(&others[n].1, nearest(&others[n].1, from));
        let meets = |(m, (_, o, _)): (usize, &Other)| {
            let (s, u) = crossing(from, at, o.a, o.b).filter(|_| m != n && o.stem != stem)?;
            (s > 1e-3 && s < 0.999 && bed(o, u).max(bed(o, nearest(o, from))) < high).then_some((s, m))
        };
        let Some((_, m)) = others.iter().enumerate().filter_map(meets).min_by(|a, b| a.0.total_cmp(&b.0)) else { break };
        n = m;
    }
    (n, nearest(&others[n].1, from))
}
/// Another by a stream: its cell, itself or a piece of it, from where along its whole line and how much of that.
type Other = (Spot, Chord, [f64; 2]);
/// Where another hangs over a glacier's trough it is there down to that one's brink, and again beyond it: between them its own line is up in the air (it falls from there, `Twigs::part`). The first
/// `greater` told, then as many as they are so.
fn as_they_fall(others: &[Other], greater: usize, radius_m: f64) -> (Vec<Other>, usize) {
    let troughs: Vec<&Chord> = others.iter().map(|o| &o.1).filter(|o| o.trough > 0.0).collect();
    let (mut out, mut first) = (Vec::with_capacity(others.len() + 8), 0);
    for (n, (p, o, whole)) in others.iter().enumerate() {
        let falls = troughs.iter().filter(|r| r.stem != o.stem).filter_map(|r| hung_over(o, r, radius_m));
        match falls.min_by(|a, b| a[0].total_cmp(&b[0])) {
            Some([from, to]) => {
                // (One in the air from where it begins: a stub of it, for the one above it to find.)
                let from = from.max(0.02);
                out.push((*p, Chord { b: on(o, from), bed_b: bed(o, from), last: false, ..*o }, [0.0, from]));
                let again = to + BEGINS / length(o);
                if again < 0.98 {
                    out.push((*p, Chord { a: on(o, again), bed_a: bed(o, again), ..*o }, [again, 1.0 - again]));
                }
            }
            None => out.push((*p, *o, *whole)),
        }
        if n < greater {
            first = out.len();
        }
    }
    (out, first)
}
/// Where others cross a stream, those of its own level lower down than it runs, the `greater` ones (the first so many) however they run; and where it hangs over the valley of one, crossed or
/// not. None by one that is not told there (`told`: a square's cell knows those of the cells round it), nor by its own ends or the other's, where they only touch.
fn cuts_of(own: &Chord, (greater, others): (usize, &[Other]), radius_m: f64, told: impl Fn(Spot, V3) -> bool, out: &mut Vec<Cut>) {
    let near = ENDS / length(own);
    let within = |v: f64, near: f64| v > near && v < 1.0 - near;
    let met = others.iter().enumerate().filter(|(_, (_, o, _))| o.stem != own.stem).filter_map(|(n, (p, o, whole))| {
        let left = |at: V3, from: V3| left_of_bend(o.a, at, o.b, from);
        if let Some([t, last]) = hung_over(own, o, radius_m) {
            let from = on(own, t);
            let high = bed(own, t).min(left_by(from, radius_m, core::iter::once(o)));
            let (n, u) = falls_to(others, n, own.stem, (from, high));
            let (p, o, whole) = &others[n];
            let (at, wall) = (on(o, u), o.trough > 0.0);
            let left = |at: V3, from: V3| left_of_bend(o.a, at, o.b, from);
            let off = radius_m * long(sub(from, at));
            let down = way_down(o, (at, bed(o, u)), (from, off, high));
            let cut = || Cut { t, at, again: last + BEGINS / length(own), hangs: Some(high), down, wall, on: *p, u: whole[0] + u * whole[1], bed: bed(o, u), stem: o.stem, left: left(at, from) };
            return told(*p, at).then(cut);
        }
        let (t, u) = crossing(own.a, own.b, o.a, o.b).filter(|x| within(x.0, near) && within(x.1, 1e-4))?;
        let (at, low) = (on(own, t), bed(o, u));
        let cut = || Cut { t, at, again: t + (BEGINS / length(own)).min(0.5 * (1.0 - t)), hangs: None, down: [None; 2], wall: false, on: *p, u: whole[0] + u * whole[1], bed: low, stem: o.stem, left: left(at, own.a) };
        ((n < greater || low < bed(own, t)) && told(*p, at)).then(cut)
    });
    let mut met: Vec<Cut> = met.collect();
    met.sort_by(|a, b| a.t.total_cmp(&b.t).then(a.bed.total_cmp(&b.bed)));
    let first = out.len();
    for m in met {
        let from = out[first..].last().map_or(-1.0, |x| x.again);
        if m.t > from + near {
            if out.len() < first + PARTS {
                out.push(m);
            }
        } else if let Some(x) = out[first..].last_mut() {
            // (Two valleys side by side: beyond both.)
            x.again = x.again.max(m.again);
        }
    }
    for x in &mut out[first..] {
        x.again = if x.again < 1.0 - near { x.again } else { 1.0 };
    }
}
impl Twigs {
    /// A finer cell's own stream as it was laid.
    fn one(&mut self, cut: &Cutter<'_>, p: Spot) -> Option<Chord> {
        let mark = self.told.len();
        self.fed(cut, p);
        let own = self.told.get(mark).map(|k| k.0);
        self.told.truncate(mark);
        own
    }
    /// Where it is cut, and what it ends in: each cell's worked out once.
    fn cut_by(&mut self, cut: &Cutter<'_>, p: Spot, own: &Chord) -> Parted {
        let (mark, size) = (self.told.len(), cut.map.size);
        if let Some(c) = self.parted.get(&p.key(size)) {
            return c.clone();
        }
        let (mut others, mut greater) = (Vec::new(), 0);
        for level in 0..=p.level {
            greater = others.len();
            let by = SUB.pow(p.level - level);
            // (Those of the cells round it and round where it ends.)
            let (from, to) = (Spot { level, face: p.face, i: p.i / by, j: p.j / by }, Spot::of(size, level, own.b));
            let mut all = [from.round(size), to.round(size)].concat();
            if to == from {
                all.truncate(9);
            }
            for n in (0..all.len()).filter(|n| all[*n] != p && !all[..*n].contains(&all[*n])) {
                self.fed(cut, all[n]);
                others.extend(self.told.drain(mark..).map(|k| (all[n], k.0, [0.0, 1.0])).filter(|k| k.1.wide >= NARROWEST));
            }
        }
        let (others, greater) = as_they_fall(&others, greater, cut.radius_m);
        let first = self.cuts.len();
        cuts_of(own, (greater, &others), cut.radius_m, |o, at| o.round(size).contains(&Spot::of(size, o.level, at)), &mut self.cuts);
        let end = if own.last {
            let far = |o: &Chord| {
                let (ab, ad) = (sub(o.b, o.a), sub(own.b, o.a));
                let u = (dot(ad, ab) / dot(ab, ab).max(1e-30)).clamp(0.0, 1.0);
                (long(core::array::from_fn::<f64, 3, _>(|i| ad[i] - u * ab[i])), u)
            };
            let into = others.iter().filter(|(_, o, _)| own.into != 0 && o.stem == own.into).map(|(s, o, whole)| (*s, far(o), o.stem, whole));
            into.min_by(|a, b| a.1.0.total_cmp(&b.1.0)).map(|(s, (_, u), stem, whole)| (s, whole[0] + u * whole[1], stem))
        } else {
            others.iter().find(|(_, o, _)| o.stem == own.stem && o.a == own.b).map(|(s, o, _)| (*s, 0.0, o.stem))
        };
        let c = Parted { cuts: first..self.cuts.len(), end };
        self.parted.insert(p.key(size), c.clone());
        c
    }
    /// The number of a cell's stream so far along it, laid with the number `stem`: each part's that ends in another it crosses its own; its last part's that of the next one of its river, where
    /// it runs into that.
    fn number_at(&mut self, cut: &Cutter<'_>, (p, t, stem): (Spot, f64, u16)) -> u16 {
        if p.level == 0 {
            return stem;
        }
        let Some(own) = self.one(cut, p) else { return stem };
        let c = self.cut_by(cut, p, &own);
        match (self.cuts[c.cuts].iter().position(|x| t < x.t), c.end) {
            (Some(n), _) => p.number(1 + n as u32),
            (None, Some(next)) if !own.last => self.number_at(cut, next),
            _ => own.stem,
        }
    }
    /// A finer cell's own stream, told since `from`, in its parts: into the first it crosses, there an end; past it it begins again (most join those they meet, `Children::meet`: as they are
    /// before their own sources are known). Each with its number, and that of the very part it runs into.
    pub fn part(&mut self, cut: &Cutter<'_>, p: Spot, from: usize) {
        let Some((own, known)) = self.told.get(from).copied().filter(|k| p.level > 0 && k.0.wide >= NARROWEST) else { return };
        self.told.truncate(from);
        let (c, mut left) = (self.cut_by(cut, p, &own), own);
        for (n, k) in c.cuts.clone().enumerate() {
            let x = self.cuts[k];
            let into = self.number_at(cut, (x.on, x.u, x.stem));
            let mut upper = Chord { bed_a: left.bed_a.max(x.bed), stem: p.number(1 + n as u32), into, left: x.left, last: true, turns: [left.turns[0], 0], goes: None, ..left };
            // (How far it has still to go, counted from where it begins: that of its uncut self.)
            let mut far = left.far + length(&left) * cut.radius_m;
            let mut goes = |a: V3, b: V3| {
                far -= long(sub(b, a)) * cut.radius_m;
                far
            };
            if let Some(high) = x.hangs {
                // (Along its own line to that valley's brink, then down its side.)
                let brink = on(&own, x.t);
                if long(sub(brink, left.a)) > ENDS {
                    let far = goes(upper.a, brink);
                    self.told.push((Chord { b: brink, bed_b: high, far, into: 0, left: true, last: false, ..upper }, None));
                    (upper.head, upper.fed, upper.turns) = (false, 0.0, [0; 2]);
                } else {
                    upper.head = true;
                }
                (upper.a, upper.bed_a, upper.reach) = (brink, high, left.reach.min(GULLY));
                (upper.trough, upper.side) = (0.0, if x.wall { upper.side.max(ROCK) } else { upper.side });
                for (foot, low) in x.down.into_iter().flatten() {
                    let far = goes(upper.a, foot);
                    self.told.push((Chord { b: foot, bed_b: low, far, into: 0, left: true, last: false, ..upper }, None));
                    (upper.a, upper.bed_a, upper.head, upper.fed) = (foot, low, false, 0.0);
                    upper.turns = [0; 2];
                }
            }
            let far = goes(upper.a, x.at);
            self.told.push((Chord { b: x.at, bed_b: x.bed, far, ..upper }, None));
            if x.again >= 1.0 {
                return;
            }
            // (A cell further on, or halfway: begun on the other's bed, its line, higher, lifted that one's water there.)
            left = Chord { a: on(&own, x.again), bed_a: bed(&own, x.again), head: true, fed: 0.0, turns: [0, left.turns[1]], ..left };
        }
        left.stem = self.number_at(cut, (p, 1.0, own.stem));
        left.into = c.end.filter(|_| own.last).map_or(own.into, |end| self.number_at(cut, end));
        self.told.push((left, known.filter(|_| c.cuts.is_empty())));
    }
}

#[cfg(test)]
mod tests {
    use base::jobs::Pool;

    use super::*;
    use crate::map::crew::Crew;
    use crate::map::globe_plan;
    use crate::tiles::Planes;

    /// All of a world's rivers and streams in some of its cells and those round them, as its squares' lists have them.
    fn streams(cut: &Cutter<'_>, middle: usize) -> Vec<(Spot, Chord)> {
        let (size, mut twigs, mut out) = (cut.map.size, Twigs::default(), Vec::new());
        twigs.clear(TRIBUTARIES);
        let c = middle as u32;
        for level in 0..=TRIBUTARIES {
            let (n, by) = (size as u32, SUB.pow(level));
            for k in 0..by * by {
                let p = Spot { level, face: c / n / n, i: (c % n) * by + k % by, j: (c / n % n) * by + k / by };
                twigs.fed(cut, p);
                twigs.part(cut, p, 0);
                out.extend(twigs.told(0).map(|k| (p, *k)));
                twigs.forget(0);
            }
        }
        out
    }
    /// All that is told where a stream ends: of each level, those of the cells round it.
    fn told_by(cut: &Cutter<'_>, twigs: &mut Twigs, end: V3) -> Vec<Chord> {
        let mut out = Vec::new();
        for level in 0..=TRIBUTARIES {
            let all = Spot::of(cut.map.size, level, end).round(cut.map.size);
            for p in (0..all.len()).filter(|n| !all[..*n].contains(&all[*n])).map(|n| all[n]) {
                twigs.fed(cut, p);
                twigs.part(cut, p, 0);
                out.extend(twigs.told(0));
                twigs.forget(0);
            }
        }
        out
    }
    /// How far a place is from a stream, of the planet's radius.
    fn off(o: &Chord, p: V3) -> f64 {
        let t = nearest(o, p);
        long(core::array::from_fn::<f64, 3, _>(|i| p[i] - o.a[i] - t * (o.b[i] - o.a[i])))
    }
    /// How far a stream runs over the land another's valley leaves it, m, at the most.
    fn hangs(k: &Chord, streams: &[(Spot, Chord)], radius_m: f64) -> f64 {
        let others = || streams.iter().map(|o| &o.1).filter(|o| o.stem != k.stem && o.wide >= NARROWEST);
        (1..20).map(|i| f64::from(i) / 20.0).map(|t| bed(k, t) - left_by(on(k, t), radius_m, others())).fold(0.0, f64::max)
    }
    /// How many of these run over another, no end of either there, and the most between them, m.
    fn over(streams: &[(Spot, Chord)]) -> (usize, f64) {
        let mut over = (0, 0.0_f64);
        for (n, (_, a)) in streams.iter().enumerate().filter(|(_, a)| a.1.wide >= NARROWEST) {
            for (_, b) in streams[..n].iter().filter(|b| b.1.wide >= NARROWEST && b.1.stem != a.stem) {
                if let Some((t, u)) = crossing(a.a, a.b, b.a, b.b).filter(|x| [x.0, x.1].iter().all(|v| (0.01..0.99).contains(v))) {
                    over = (over.0 + 1, over.1.max((bed(a, t) - bed(b, u)).abs()));
                }
            }
        }
        over
    }
    /// None runs over another, nor hangs over another's valley; each goes on in one of its number, or ends in one of the number it names, where the squares tell of it yet.
    /// (Its own cell's alone: those of two cells of the map cross at a cell's edge now and then.)
    #[test]
    fn no_stream_goes_over_another() {
        let pool = Pool::for_this_computer();
        let (env, seed) = (rules::environment::seeded_planet(3000), 3000);
        let s = rules::system::star_system(&env, seed);
        let (map, plan) = globe_plan(&env, seed, &s.planet, s.star.age, 96, &crate::map::gate_orbit(&env, seed), Some(&pool));
        let planes = Planes::new(&map, &plan, Crew(Some(&pool)));
        let cut = Cutter::of(&plan, &map, &planes, 400.0, true);
        let cells: Vec<usize> = (0..plan.water.down.len()).filter(|c| plan.valleys.runs(*c)).step_by(97).collect();
        let (mut all, mut many, mut most, mut near) = (0, 0, 0.0_f64, Twigs::default());
        let (mut ends, mut lost, mut far, mut dry, mut climb, mut hung) = (0, 0, 0, 0, 0, [0; 3]);
        for c in &cells {
            near.clear(TRIBUTARIES);
            let streams = streams(&cut, *c);
            let crossed = over(&streams);
            climb += streams.iter().filter(|(p, k)| p.level > 0 && k.wide >= NARROWEST && k.bed_b > k.bed_a + 1.0).count();
            dry += streams.iter().filter(|(p, k)| p.level > 0 && k.wide <= 0.0).count();
            (all, many, most) = (all + streams.len(), many + crossed.0, most.max(crossed.1));
            for (p, k) in streams.iter().filter(|(p, k)| p.level > 0 && k.wide >= NARROWEST) {
                let hangs = hangs(k, &streams, cut.radius_m);
                [3.0, 10.0, 30.0].iter().zip(&mut hung).for_each(|(by, n)| *n += usize::from(hangs > *by));
                if (k.last && k.into == 0) || Spot::of(map.size, 0, k.b).cell(map.size) != *c {
                    continue;
                }
                let goes = |o: &Chord| if k.last { o.stem == k.into && off(o, k.b) < 2.4e-5 } else { o.stem == k.stem && o.a == k.b };
                ends += 1;
                far += usize::from(k.last && !p.round(map.size).contains(&Spot::of(map.size, p.level, k.b)));
                lost += usize::from(!streams.iter().any(|o| goes(&o.1)) && !told_by(&cut, &mut near, k.b).iter().any(goes));
            }
        }
        println!("{} cells, {all} pieces of rivers: {many} go over another, by {most:.1} m at the most; of {ends} ends {lost} are in none, {far} where none is told", cells.len());
        println!("{dry} are dry, their land too far under what they run into; {climb} climb by over 1 m");
        println!("over the land another's valley leaves by over 3, 10, 30 m: {hung:?}");
        assert!(many * 1000 < all, "{many} of {all} go over another");
        assert!(lost * 100 < ends && far * 500 < ends, "of {ends} ends {lost} in none, {far} where none is told");
        assert!(hung[1] * 200 < all, "{} of {all} hang over another's valley by over 10 m", hung[1]);
    }
}
