//! Polygons cut into triangles once, by ear clipping (today's `lib/triangulate.ts`): a shape's rings each cut on their own; a hole (a ring inside
//! another, turning the other way) is joined to its outer ring by a bridge first. Rings are flat x, y lists.
use super::sign;

/// Twice the signed area of a ring of flat x, y points (positive: clockwise on the screen, y down).
pub fn ring_area(p: &[f64]) -> f64 {
    let (mut a, n) = (0.0, p.len());
    if n < 2 {
        return a;
    }
    let mut j = n - 2;
    for i in (0..n).step_by(2) {
        a += (p[j] - p[i]) * (p[i + 1] + p[j + 1]);
        j = i;
    }
    a
}

#[derive(Clone, Copy)]
struct Node {
    x: f64,
    y: f64,
    prev: usize,
    next: usize,
}
/// The rings' corners, each knowing the one before it and the one after: one that is left out keeps what it knew.
struct Rings {
    all: Vec<Node>,
    out: Vec<f64>,
}

impl Rings {
    fn cross(&self, a: usize, b: usize, c: usize) -> f64 {
        let (a, b, c) = (self.all[a], self.all[b], self.all[c]);
        (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
    }
    /// Whether p is inside the triangle abc (taken with a positive turn), edges included.
    fn inside(&self, a: usize, b: usize, c: usize, p: usize) -> bool {
        let (a, b, c, p) = (self.all[a], self.all[b], self.all[c], self.all[p]);
        (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x) >= 0.0
            && (c.x - b.x) * (p.y - b.y) - (c.y - b.y) * (p.x - b.x) >= 0.0
            && (a.x - c.x) * (p.y - c.y) - (a.y - c.y) * (p.x - c.x) >= 0.0
    }
    fn same(&self, a: usize, b: usize) -> bool {
        self.all[a].x == self.all[b].x && self.all[a].y == self.all[b].y
    }
    fn segments_cross(&self, p1: usize, q1: usize, p2: usize, q2: usize) -> bool {
        let o = |a, b, c| sign(self.cross(a, b, c));
        let (o1, o2, o3, o4) = (o(p1, q1, p2), o(p1, q1, q2), o(p2, q2, p1), o(p2, q2, q1));
        o1 != o2 && o3 != o4 && o1 != 0.0 && o2 != 0.0 && o3 != 0.0 && o4 != 0.0
    }
    fn next(&self, n: usize) -> usize {
        self.all[n].next
    }
    fn prev(&self, n: usize) -> usize {
        self.all[n].prev
    }
    fn remove(&mut self, n: usize) {
        let Node { prev, next, .. } = self.all[n];
        self.all[prev].next = next;
        self.all[next].prev = prev;
    }
    fn emit(&mut self, a: usize, b: usize, c: usize) {
        let (a, b, c) = (self.all[a], self.all[b], self.all[c]);
        self.out.extend([a.x, a.y, b.x, b.y, c.x, c.y]);
    }

    /// A ring as a linked list, turned to a positive area, with repeated and straight-through points left out.
    fn ring(&mut self, p: &[f64], positive: bool) -> Option<usize> {
        let n = p.len() / 2;
        if n < 3 {
            return None;
        }
        let forward = (ring_area(p) > 0.0) == positive;
        let (mut first, mut last): (Option<usize>, Option<usize>) = (None, None);
        for k in 0..n {
            let i = if forward { k } else { n - 1 - k };
            let (x, y) = (p[2 * i], p[2 * i + 1]);
            if last.is_some_and(|l| self.all[l].x == x && self.all[l].y == y) {
                continue;
            }
            let node = self.all.len();
            match (first, last) {
                (Some(first), Some(last)) => {
                    self.all.push(Node { x, y, prev: last, next: first });
                    self.all[last].next = node;
                    self.all[first].prev = node;
                }
                _ => {
                    self.all.push(Node { x, y, prev: node, next: node });
                    first = Some(node);
                }
            }
            last = Some(node);
        }
        let (first, last) = (first?, last?);
        if last != first && self.same(last, first) {
            self.remove(last);
        }
        self.clean(first)
    }

    /// Leaves out points that repeat their neighbour or lie straight between their neighbours.
    fn clean(&mut self, start: usize) -> Option<usize> {
        let (mut p, mut end) = (start, start);
        loop {
            let mut again = false;
            if self.next(p) == p || self.next(p) == self.prev(p) {
                return None;
            }
            if self.same(p, self.next(p)) || self.cross(self.prev(p), p, self.next(p)) == 0.0 {
                self.remove(p);
                p = self.prev(p);
                end = p;
                again = true;
            } else {
                p = self.next(p);
            }
            if !(again || p != end) {
                break;
            }
        }
        if self.next(p) == p || self.next(p) == self.prev(p) { None } else { Some(p) }
    }

    /// Where an edge crosses the one after next, the corner between them is cut off; the ring left, and whether any was.
    fn cure(&mut self, mut start: usize) -> (usize, bool) {
        let (mut p, mut cured) = (start, false);
        loop {
            let (a, b) = (self.prev(p), self.next(self.next(p)));
            if a != b && !self.same(a, b) && self.segments_cross(a, p, self.next(p), b) {
                self.emit(a, p, b);
                self.remove(self.next(p));
                self.remove(p);
                start = b;
                p = b;
                cured = true;
            }
            p = self.next(p);
            if !(p != start && self.next(p) != p) {
                break;
            }
        }
        (p, cured)
    }

    fn is_ear(&self, ear: usize) -> bool {
        let (a, b, c) = (self.prev(ear), ear, self.next(ear));
        if self.cross(a, b, c) <= 0.0 {
            return false;
        }
        let (na, nb, nc) = (self.all[a], self.all[b], self.all[c]);
        let (min_x, max_x) = (na.x.min(nb.x).min(nc.x), na.x.max(nb.x).max(nc.x));
        let (min_y, max_y) = (na.y.min(nb.y).min(nc.y), na.y.max(nb.y).max(nc.y));
        let mut p = self.next(c);
        while p != a {
            let at = self.all[p];
            let out = at.x < min_x || at.x > max_x || at.y < min_y || at.y > max_y;
            if !out && !(self.same(p, a) || self.same(p, b) || self.same(p, c)) && self.inside(a, b, c, p) && self.cross(self.prev(p), p, self.next(p)) <= 0.0 {
                return false;
            }
            p = self.next(p);
        }
        true
    }

    /// The most convex corner of a ring that has no ear, if any turns the right way.
    fn most_convex(&self, ear: usize) -> Option<usize> {
        let (mut best, mut best_turn, mut p) = (None, 0.0, ear);
        loop {
            let turn = self.cross(self.prev(p), p, self.next(p));
            if turn > best_turn {
                best_turn = turn;
                best = Some(p);
            }
            p = self.next(p);
            if p == ear {
                return best;
            }
        }
    }

    /// Cuts the ring into triangles, written to `out` as flat x, y.
    fn clip(&mut self, start: usize) {
        let (mut ear, mut stop, mut pass, mut guard) = (start, start, 0, 0u32);
        while self.prev(ear) != self.next(ear) && guard < 10_000_000 {
            guard += 1;
            let next = self.next(ear);
            if self.is_ear(ear) {
                self.emit(self.prev(ear), ear, next);
                self.remove(ear);
                ear = next;
                stop = next;
                pass = 0;
                continue;
            }
            ear = next;
            if ear != stop {
                continue;
            }
            // A whole turn without an ear: the ring crosses itself, or is a sliver.
            if pass == 0 {
                let (left, cured) = self.cure(ear);
                ear = left;
                stop = left;
                pass = if cured { 0 } else { 1 };
                continue;
            }
            // Still none: the most convex corner is cut even if another point lies in it.
            let Some(best) = self.most_convex(ear) else {
                // Nothing turns the right way at all: what is left as a fan.
                let (a, mut q) = (ear, self.next(ear));
                while self.next(q) != a {
                    self.emit(a, q, self.next(q));
                    q = self.next(q);
                }
                return;
            };
            self.emit(self.prev(best), best, self.next(best));
            self.remove(best);
            ear = self.next(best);
            stop = ear;
            pass = 0;
        }
    }

    /// The corner of the outer ring a hole's rightmost point is joined to: of the nearest edge to its right on its level, or the nearest corner.
    fn seen_from(&self, outer: usize, right: Node) -> usize {
        let (mut best, mut best_x, mut p) = (None, f64::INFINITY, outer);
        loop {
            let q = self.next(p);
            let (a, b) = (self.all[p], self.all[q]);
            if ((a.y <= right.y && b.y >= right.y) || (b.y <= right.y && a.y >= right.y)) && a.y != b.y {
                let x = a.x + ((right.y - a.y) * (b.x - a.x)) / (b.y - a.y);
                if x >= right.x && x < best_x {
                    best_x = x;
                    best = Some(if a.x > b.x { p } else { q });
                }
            }
            p = q;
            if p == outer {
                break;
            }
        }
        if let Some(best) = best {
            return best;
        }
        // No edge to the right (a hole outside its ring): the nearest point.
        let (mut best, mut d) = (outer, f64::INFINITY);
        loop {
            let at = self.all[p];
            let dd = (at.x - right.x) * (at.x - right.x) + (at.y - right.y) * (at.y - right.y);
            if dd < d {
                d = dd;
                best = p;
            }
            p = self.next(p);
            if p == outer {
                return best;
            }
        }
    }

    /// Joins a hole to its outer ring by a bridge from the hole's rightmost point to a point of the ring it can see.
    fn bridge(&mut self, outer: usize, hole: usize) {
        let (mut right, mut p) = (hole, self.next(hole));
        while p != hole {
            let (at, most) = (self.all[p], self.all[right]);
            if at.x > most.x || (at.x == most.x && at.y < most.y) {
                right = p;
            }
            p = self.next(p);
        }
        let m = self.seen_from(outer, self.all[right]);
        // outer ... m -> right (the hole, all the way round) -> right again -> m again -> ... outer
        let (m2, r2) = (self.all.len(), self.all.len() + 1);
        let (m_next, r_prev) = (self.next(m), self.prev(right));
        self.all.push(Node { prev: r2, next: m_next, ..self.all[m] });
        self.all.push(Node { prev: r_prev, next: m2, ..self.all[right] });
        self.all[m].next = right;
        self.all[right].prev = m;
        self.all[r_prev].next = r2;
        self.all[m_next].prev = m2;
    }

    fn max_x(&self, n: usize) -> f64 {
        let (mut m, mut p) = (self.all[n].x, self.next(n));
        while p != n {
            m = m.max(self.all[p].x);
            p = self.next(p);
        }
        m
    }
}

fn box_of(r: &[f64]) -> [f64; 4] {
    let mut b = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for q in r.chunks_exact(2) {
        b = [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])];
    }
    b
}

/// Whether (x, y) is inside the ring (even-odd crossing test).
pub fn point_in_ring(r: &[f64], x: f64, y: f64) -> bool {
    let (mut c, n) = (false, r.len());
    if n < 2 {
        return c;
    }
    let mut j = n - 2;
    for i in (0..n).step_by(2) {
        let (xi, yi, xj, yj) = (r[i], r[i + 1], r[j], r[j + 1]);
        if (yi > y) != (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi {
            c = !c;
        }
        j = i;
    }
    c
}

struct Outer<'a> {
    ring: &'a [f64],
    bounds: [f64; 4],
    holes: Vec<&'a [f64]>,
}
/// The rings that are filled, each with the holes in it: a hole goes in the smallest outer ring holding its first point; one in none is filled as a
/// ring of its own.
fn sorted<'a>(kept: &[&'a [f64]]) -> Vec<Outer<'a>> {
    // The shape's main way: the larger total area's.
    let areas: Vec<f64> = kept.iter().map(|r| ring_area(r)).collect();
    let way = if areas.iter().fold(0.0, |a, b| a + b) >= 0.0 { 1.0 } else { -1.0 };
    let (mut outers, mut holes) = (Vec::new(), Vec::new());
    for (r, area) in kept.iter().zip(&areas) {
        if sign(*area) == way || kept.len() == 1 {
            outers.push(Outer { ring: r, bounds: box_of(r), holes: Vec::new() });
        } else {
            holes.push(*r);
        }
    }
    for h in holes {
        let (x, y) = (h[0], h[1]);
        let (mut owner, mut owner_area) = (None, f64::INFINITY);
        for (k, o) in outers.iter().enumerate() {
            if x < o.bounds[0] || x > o.bounds[2] || y < o.bounds[1] || y > o.bounds[3] || !point_in_ring(o.ring, x, y) {
                continue;
            }
            let a = ring_area(o.ring).abs();
            if a < owner_area {
                owner_area = a;
                owner = Some(k);
            }
        }
        match owner {
            Some(k) => outers[k].holes.push(h),
            None => outers.push(Outer { ring: h, bounds: box_of(h), holes: Vec::new() }),
        }
    }
    outers
}

/// Triangles (flat x, y) filling the rings of one shape: rings turning the shape's main way are filled, a ring turning the other way inside one of
/// them is a hole in it.
pub fn triangulate(rings: &[Vec<f64>]) -> Vec<f64> {
    let kept: Vec<&[f64]> = rings.iter().filter(|r| r.len() >= 6).map(Vec::as_slice).collect();
    let mut all = Rings { all: Vec::new(), out: Vec::new() };
    if kept.is_empty() {
        return all.out;
    }
    for o in sorted(&kept) {
        let Some(start) = all.ring(o.ring, true) else { continue };
        // Holes from the rightmost first, each turned the other way.
        let mut inner: Vec<(usize, f64)> = o.holes.iter().filter_map(|h| all.ring(h, false)).map(|h| (h, 0.0)).collect();
        for h in &mut inner {
            h.1 = all.max_x(h.0);
        }
        inner.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (h, _) in inner {
            all.bridge(start, h);
        }
        all.clip(start);
    }
    all.out
}
