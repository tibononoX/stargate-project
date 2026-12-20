// A surface made simpler (Garland and Heckbert's edge collapse): each corner's quadric of the planes round it, the cheapest edge folded first, never one that
// turns a triangle over. Once for both of a tree's levels: down to its full one, taken as it is then, and on from there to its middle one.
use base::sums::length;

pub(crate) struct Folder {
    at: Vec<f64>,
    faces: Vec<u32>,
    q: Vec<f64>,
    around: Vec<Vec<u32>>,
    alive: Vec<bool>,
    version: Vec<u32>,
    gone: Vec<bool>,
    /// The folds that could be, each an edge (its two corners, and how often each had moved then); a heap of them, the cheapest first.
    ends: Vec<[u32; 4]>,
    keys: Vec<f64>,
    heap: Vec<u32>,
    to: [f64; 3],
    seen: Vec<u32>,
    pub left: usize,
    /// How many times further a fold may move the surface so high (more high up, where no one stands near).
    grow: fn(f64) -> f64,
}
impl Folder {
    pub fn new(verts: Vec<f64>, tris: &[u32], grow: fn(f64) -> f64) -> Folder {
        let n = verts.len() / 3;
        let faces: Vec<u32> = tris.chunks_exact(3).filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]).flatten().copied().collect();
        let left = faces.len() / 3;
        let mut f = Folder {
            at: verts,
            q: vec![0.0; n * 10],
            around: vec![Vec::new(); n],
            alive: vec![true; left],
            version: vec![0; n],
            gone: vec![false; n],
            ends: Vec::new(),
            keys: Vec::new(),
            heap: Vec::new(),
            to: [0.0; 3],
            seen: Vec::new(),
            faces,
            left,
            grow,
        };
        for face in 0..left {
            let [a, b, c] = [0, 1, 2].map(|k| f.faces[3 * face + k] as usize * 3);
            let at = &f.at;
            let (ux, uy, uz, vx, vy, vz) = (at[b] - at[a], at[b + 1] - at[a + 1], at[b + 2] - at[a + 2], at[c] - at[a], at[c + 1] - at[a + 1], at[c + 2] - at[a + 2]);
            let (mut x, mut y, mut z) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
            let l = (x * x + y * y + z * z).sqrt();
            for k in 0..3 {
                f.around[f.faces[3 * face + k] as usize].push(face as u32);
            }
            if l < 1e-12 {
                continue;
            }
            (x, y, z) = (x / l, y / l, z / l);
            let d = -(x * at[a] + y * at[a + 1] + z * at[a + 2]);
            let plane = [x * x, x * y, x * z, x * d, y * y, y * z, y * d, z * z, z * d, d * d];
            for k in 0..3 {
                let q = f.faces[3 * face + k] as usize * 10;
                for (into, part) in f.q[q..q + 10].iter_mut().zip(plane) {
                    *into += part;
                }
            }
        }
        for v in 0..n {
            f.folds_of(v as u32, true);
        }
        f
    }
    fn cost(&self, a: u32, b: u32, [x, y, z]: [f64; 3]) -> f64 {
        let (p, q) = (&self.q[a as usize * 10..a as usize * 10 + 10], &self.q[b as usize * 10..b as usize * 10 + 10]);
        let s = |k: usize| p[k] + q[k];
        let e = s(0) * x * x
            + 2.0 * s(1) * x * y
            + 2.0 * s(2) * x * z
            + 2.0 * s(3) * x
            + s(4) * y * y
            + 2.0 * s(5) * y * z
            + 2.0 * s(6) * y
            + s(7) * z * z
            + 2.0 * s(8) * z
            + p[9]
            + q[9];
        if e > 0.0 { e } else { 0.0 }
    }
    fn place(&self, v: u32) -> [f64; 3] {
        let i = 3 * v as usize;
        [self.at[i], self.at[i + 1], self.at[i + 2]]
    }
    /// Where the fold of an edge puts its corner (its ends or its middle), in `to`; what it costs.
    fn best(&mut self, a: u32, b: u32) -> f64 {
        let (pa, pb) = (self.place(a), self.place(b));
        let mid = [(pa[0] + pb[0]) / 2.0, (pa[1] + pb[1]) / 2.0, (pa[2] + pb[2]) / 2.0];
        let (ca, cb, cm) = (self.cost(a, b, pa), self.cost(a, b, pb), self.cost(a, b, mid));
        self.to = if cm < ca && cm < cb {
            mid
        } else if cb < ca {
            pb
        } else {
            pa
        };
        ca.min(cb).min(cm)
    }
    /// The edges of a corner put on the heap (`once`: each edge from its lower end alone).
    fn folds_of(&mut self, v: u32, once: bool) {
        self.seen.clear();
        for at in 0..self.around[v as usize].len() {
            let f = self.around[v as usize][at] as usize;
            if !self.alive[f] {
                continue;
            }
            for k in 0..3 {
                let w = self.faces[3 * f + k];
                if w == v || (once && w < v) || self.seen.contains(&w) {
                    continue;
                }
                self.seen.push(w);
                let c = self.best(v, w);
                let g = (self.grow)(self.to[1]);
                let id = self.keys.len() as u32;
                self.keys.push(c / (g * g));
                self.ends.push([v, w, self.version[v as usize], self.version[w as usize]]);
                self.up(id);
            }
        }
    }
    fn up(&mut self, id: u32) {
        let key = self.keys[id as usize];
        self.heap.push(id);
        let mut i = self.heap.len() - 1;
        while i > 0 {
            let p = (i - 1) >> 1;
            if self.keys[self.heap[p] as usize] <= key {
                break;
            }
            self.heap[i] = self.heap[p];
            i = p;
        }
        self.heap[i] = id;
    }
    fn pop(&mut self) -> u32 {
        let top = self.heap[0];
        let last = self.heap.pop().unwrap_or(top);
        let n = self.heap.len();
        if n == 0 {
            return top;
        }
        let key = self.keys[last as usize];
        let of = |s: &Self, i: usize| s.keys[s.heap[i] as usize];
        let mut i = 0;
        loop {
            let mut c = 2 * i + 1;
            if c >= n {
                break;
            }
            if c + 1 < n && of(self, c + 1) < of(self, c) {
                c += 1;
            }
            if of(self, c) >= key {
                break;
            }
            self.heap[i] = self.heap[c];
            i = c;
        }
        self.heap[i] = last;
        top
    }
    /// Whether no triangle left round an edge's two ends turns over, or is squashed flat, as they become one in `to`.
    fn sound(&self, a: u32, b: u32) -> bool {
        for v in [a, b] {
            for f in &self.around[v as usize] {
                let f = *f as usize;
                if !self.alive[f] {
                    continue;
                }
                let three = [self.faces[3 * f], self.faces[3 * f + 1], self.faces[3 * f + 2]];
                if three.iter().filter(|w| **w == a || **w == b).count() > 1 {
                    continue;
                }
                let cross = |moved: bool| {
                    let [i, j, k] = three.map(|w| if moved && (w == a || w == b) { self.to } else { self.place(w) });
                    let (ux, uy, uz, vx, vy, vz) = (j[0] - i[0], j[1] - i[1], j[2] - i[2], k[0] - i[0], k[1] - i[1], k[2] - i[2]);
                    [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx]
                };
                let (p, q) = (cross(false), cross(true));
                let (d, l) = (p[0] * q[0] + p[1] * q[1] + p[2] * q[2], length(q));
                if d <= 0.0 || l < 1e-9 || d < 0.5 * length(p) * l {
                    return false;
                }
            }
        }
        true
    }
    /// Folded until any fold would move it more than `tol` (m, times `grow`), and to `most` triangles at least.
    pub fn down(&mut self, tol: f64, most: f64) {
        let (limit, end) = (tol * tol, (12.0 * tol) * (12.0 * tol));
        while !self.heap.is_empty() {
            let key = self.keys[self.heap[0] as usize];
            if key > limit && (self.left as f64 <= most || key > end) {
                break;
            }
            let id = self.pop() as usize;
            let [a, b, va, vb] = self.ends[id];
            if self.gone[a as usize] || self.gone[b as usize] || self.version[a as usize] != va || self.version[b as usize] != vb {
                continue;
            }
            self.best(a, b);
            if !self.sound(a, b) {
                continue;
            }
            let (ia, ib) = (a as usize, b as usize);
            self.at[3 * ia..3 * ia + 3].copy_from_slice(&self.to);
            for k in 0..10 {
                self.q[10 * ia + k] += self.q[10 * ib + k];
            }
            self.gone[ib] = true;
            self.version[ia] += 1;
            let mut own = std::mem::take(&mut self.around[ia]);
            for f in std::mem::take(&mut self.around[ib]) {
                let at = f as usize;
                if !self.alive[at] {
                    continue;
                }
                let face = &mut self.faces[3 * at..3 * at + 3];
                if face.contains(&a) {
                    self.alive[at] = false;
                    self.left -= 1;
                    continue;
                }
                for w in face.iter_mut().filter(|w| **w == b) {
                    *w = a;
                }
                own.push(f);
            }
            own.retain(|f| self.alive[*f as usize]);
            self.around[ia] = own;
            self.folds_of(a, false);
        }
    }
    /// As it is now: its corners' places (all of them, those gone too), the triangles left.
    pub fn now(&self) -> (&[f64], Vec<u32>) {
        let tris = (0..self.alive.len()).filter(|f| self.alive[*f]).flat_map(|f| self.faces[3 * f..3 * f + 3].iter().copied()).collect();
        (&self.at, tris)
    }
}
