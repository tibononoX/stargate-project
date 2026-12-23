//! The land drawn, cut in pieces: each face of the planet's cube three by three, each piece in four where the eye is near enough, every one the same grid of 32
//! by 32 squares.
use crate::map::ways::{V3, cross, dot, face_point, face_way, long};

/// Pieces along a face's side at the first depth; squares along a piece's side; the finest depth (its points some 2.4 m apart at a face's middle).
pub const ROOTS: u32 = 3;
pub const GRID: u32 = 32;
pub const LEAF: usize = 16;

/// A piece: its face, its depth, its place along its face's two ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Node {
    pub face: u8,
    pub depth: u8,
    pub i: u32,
    pub j: u32,
}
/// Pieces along a face's side at a depth; a piece's side at its face's middle (its widest), m, on a planet so big.
pub const fn across(depth: usize) -> u32 {
    ROOTS << depth
}
pub fn side_of(depth: usize, radius: f64) -> f64 {
    2.0 * radius / f64::from(across(depth))
}
/// How far apart a piece's points are, m, what its noises are faded by: none at the finest, which is the land walked on.
pub fn spacing_of(depth: usize, radius: f64) -> f64 {
    if depth >= LEAF { 0.0 } else { side_of(depth, radius) / f64::from(GRID) }
}

impl Node {
    /// Those a planet begins with.
    pub fn roots() -> impl Iterator<Item = Node> {
        (0..6 * ROOTS * ROOTS).map(|k| Node { face: (k / (ROOTS * ROOTS)) as u8, depth: 0, i: k % ROOTS, j: k / ROOTS % ROOTS })
    }
    pub fn child(self, quarter: u32) -> Node {
        Node { depth: self.depth + 1, i: 2 * self.i + (quarter & 1), j: 2 * self.j + (quarter >> 1), ..self }
    }
    pub fn parent(self) -> Option<Node> {
        (self.depth > 0).then(|| Node { depth: self.depth - 1, i: self.i >> 1, j: self.j >> 1, ..self })
    }
    /// Where on its face a point of its grid is, exactly: pieces side by side share theirs to the bit.
    pub fn grid(self, a: f64, b: f64) -> [f64; 2] {
        let whole = f64::from(GRID * across(self.depth.into()));
        [(f64::from(self.i * GRID) + a) / whole, (f64::from(self.j * GRID) + b) / whole]
    }
    /// The way to a point of its grid, the map's frame; the same point on the cube.
    pub fn way(self, a: f64, b: f64) -> V3 {
        let [s, t] = self.grid(a, b);
        face_way(self.face.into(), s, t)
    }
    pub fn point(self, a: f64, b: f64) -> V3 {
        let [s, t] = self.grid(a, b);
        face_point(self.face.into(), s, t)
    }
    /// Its ball on a sphere of radius `r`: its middle, how far its farthest point is from it.
    fn ball(self, r: f64) -> (V3, f64) {
        let at = |a, b| self.way(a, b).map(|v| v * r);
        let c = at(HALF, HALF);
        let off = |(a, b): (f64, f64)| long(sub(at(a, b), c));
        let most = [(0.0, 0.0), (WHOLE, 0.0), (0.0, WHOLE), (WHOLE, WHOLE), (HALF, 0.0), (0.0, HALF), (WHOLE, HALF), (HALF, WHOLE)].map(off);
        // (Its surface between them bulges out from the sphere's chords by no more than a hundredth of that.)
        (c, most.into_iter().fold(0.0, f64::max) * 1.01)
    }
    /// How near it comes to the eye, m, its land on a sphere of radius `r`: its edges are great circles, so the eye's own way if it is on it, else the nearest
    /// point of its edges.
    fn near(self, eye: V3, r: f64) -> f64 {
        let far = long(eye);
        let e = eye.map(|v| v / far);
        let corners = [self.way(0.0, 0.0), self.way(WHOLE, 0.0), self.way(WHOLE, WHOLE), self.way(0.0, WHOLE)];
        let middle = self.way(HALF, HALF);
        let (mut inside, mut best) = (dot(e, middle) > 0.0, -1.0f64);
        for k in 0..4 {
            let (p, q) = (corners[k], corners[(k + 1) % 4]);
            let n = cross(p, q);
            let side = dot(e, n);
            inside &= side == 0.0 || (side > 0.0) == (dot(middle, n) > 0.0);
            // (The eye's way laid on this edge's great circle, if it falls between its ends, else an end.)
            let by = side / dot(n, n);
            let c = core::array::from_fn(|k| e[k] - n[k] * by);
            let cl = long(c);
            let on = cl > 1e-12 && dot(cross(p, c), n) >= 0.0 && dot(cross(c, q), n) >= 0.0;
            best = best.max(if on { cl } else { dot(e, p) }).max(dot(e, q));
        }
        let cos = if inside { 1.0 } else { best.min(1.0) };
        base::sums::sqrt((far * far + r * r - 2.0 * far * r * cos).max(0.0))
    }
}
const WHOLE: f64 = GRID as f64;
const HALF: f64 = WHOLE / 2.0;
fn sub(a: V3, b: V3) -> V3 {
    core::array::from_fn(|k| a[k] - b[k])
}

/// How far the land is drawn in detail: a piece is cut in four nearer than `k` times its side; the finest ground within so far at least, m; the share of a range
/// over which a piece becomes its parent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Detail {
    pub k: f64,
    pub finest: f64,
    pub morph: f64,
    /// How many times finer from high up (`round`'s `FINER_FROM`).
    pub high: f64,
}
impl Default for Detail {
    fn default() -> Detail {
        Detail { k: 4.0, finest: 200.0, morph: 0.3, high: 3.0 }
    }
}
impl Detail {
    /// So many times finer at every distance, no finer from high up.
    pub fn finer(self, times: f64) -> Detail {
        Detail { k: self.k * times, finest: self.finest * times, high: 1.0, ..self }
    }
    /// The same, in detail less far: to a share of its distances.
    pub fn nearer(self, share: f64) -> Detail {
        Detail { k: self.k * share, finest: self.finest * share, ..self }
    }
}
/// As fine as the ground need be within `Detail::finest` of one: a piece's side, m.
const FINE_SIDE: f64 = 80.0;

/// Each depth's range (m: drawn at that depth or finer within it, coarser past it) and where in it its points begin to become its parent's.
#[derive(Clone, Debug, PartialEq)]
pub struct Ranges {
    pub range: [f64; LEAF + 1],
    pub start: [f64; LEAF + 1],
}
impl Ranges {
    pub fn new(radius: f64, d: Detail) -> Ranges {
        let fine = (0..LEAF).find(|d| side_of(*d, radius) <= FINE_SIDE).unwrap_or(LEAF);
        let range = core::array::from_fn(|n| match n {
            0 => f64::INFINITY,
            _ => (d.k * side_of(n, radius)).max(if n <= fine { d.finest * f64::from(1u32 << (fine - n)) } else { 0.0 }),
        });
        let start = core::array::from_fn(|n| {
            if n == LEAF || n == 0 {
                return 1.0 - d.morph;
            }
            // (Where a finer piece reaches the end of its range, its parent must still be its own self: the widest of the next depth, at its face's middle.)
            let middle = across(n + 1) / 2;
            let next = Node { face: 0, depth: n as u8 + 1, i: middle, j: middle }.ball(radius).1;
            (1.0 - d.morph).max(0.5 + 1.05 * next / range[n + 1]).min(0.98)
        });
        Ranges { range, start }
    }
}

/// What hides a piece: how high its ground goes; the lowest anywhere, under which the planet is solid; the eye's sides (a point is inside where
/// a·x + b·y + c·z + d is not under 0), all in the map's frame, m.
pub struct Hiding<'a> {
    pub heights: &'a dyn Fn(Node) -> [f64; 2],
    pub lowest: f64,
    pub sides: &'a [[f64; 4]],
}
impl Hiding<'_> {
    fn hides(&self, n: Node, eye: V3, radius: f64) -> bool {
        let [low, high] = (self.heights)(n);
        // (Its land between its lowest and its highest: a ball round its middle, halfway up, holding both.)
        let (c, r) = n.ball(radius + (low + high) / 2.0);
        let reach = long([r, (high - low) / 2.0]) * 1.01 + (high - low) * (r / radius);
        let (solid, far) = (radius + self.lowest, long(eye));
        if far > solid {
            // (Past the horizon of the solid planet, as far as its highest ground could still be seen over it.)
            let sees = base::sums::sqrt(far * far - solid * solid) + base::sums::sqrt(((radius + high) * (radius + high) - solid * solid).max(0.0));
            if long(sub(eye, c)) - reach > sees {
                return true;
            }
        }
        self.sides.iter().any(|p| p[0] * c[0] + p[1] * c[1] + p[2] * c[2] + p[3] < -reach)
    }
}

/// A piece drawn: which of its quarters (a bit each); its children draw the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drawn {
    pub node: Node,
    pub quarters: u8,
}
/// What a piece gone through is, as who holds them says: made, its children then looked at; or not, its parent standing in for it.
pub trait Held {
    fn ready(&mut self, n: Node, near: f64) -> bool;
}
/// The pieces to draw for an eye (the map's frame, m from the planet's middle), the land measured from a sphere of `radius`, its ground under the eye `ground`
/// over it.
pub struct Choice<'a> {
    pub eye: V3,
    pub radius: f64,
    pub ground: f64,
    pub ranges: &'a Ranges,
    /// None finer than this is drawn.
    pub finest: usize,
    pub hiding: Option<&'a Hiding<'a>>,
}
impl Choice<'_> {
    pub fn choose(&self, held: &mut impl Held, out: &mut Vec<Drawn>) {
        out.clear();
        for r in Node::roots() {
            self.visit(r, held, out);
        }
    }
    fn range(&self, depth: usize) -> f64 {
        if depth > self.finest { -1.0 } else { self.ranges.range[depth] }
    }
    /// False: past its range, or not made yet: what it comes from draws it.
    fn visit(&self, n: Node, held: &mut impl Held, out: &mut Vec<Drawn>) -> bool {
        let (near, depth) = (n.near(self.eye, self.radius + self.ground), usize::from(n.depth));
        if near > self.range(depth) {
            return false;
        }
        if self.hiding.is_some_and(|h| h.hides(n, self.eye, self.radius)) {
            return true;
        }
        if !held.ready(n, near) {
            return false;
        }
        let mut quarters = 15;
        if depth < LEAF && near <= self.range(depth + 1) {
            quarters = (0..4).fold(0, |q, k| q | (u8::from(!self.visit(n.child(k), held, out)) << k));
        }
        if quarters > 0 {
            out.push(Drawn { node: n, quarters });
        }
        true
    }
}

/// To what share of its distances the land is drawn in detail next, so that its pieces have room: of `room` held, `used` gone through, `waiting` not made,
/// `full` if one was for want of room. Less at once, by about as much as is wanting; more again a hundredth a beat.
pub fn share_for(share: f64, k: f64, [room, used, waiting]: [f64; 3], full: bool) -> f64 {
    if full {
        return share.min(0.9 / k).max(share * base::sums::power(room / (1.02 * room + waiting), 0.6));
    }
    if share < 1.0 && waiting == 0.0 && used < 0.8 * room { (share * 1.01).min(1.0) } else { share }
}
