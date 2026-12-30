//! A rock's shape as whoever walks meets it (today's `rocks/make.ts` `shapeOf`): each of its pieces' outline seen from above, in its own frame,
//! and its highest point; how high its top is over each place of a grid, over its ball's width.
use base::sums::round;

/// A corner's numbers in a rock's mesh.
const CORNER: usize = 9;
/// The grid's side.
pub const SIDE: usize = 32;

/// Its pieces (each one's outline, three numbers a point, going one way round; its peak); its top's height over each place of the grid, `half`
/// either way from its middle (under 0: none of it there); what one goes in under, if it has any (`arches.rs`).
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub pieces: Vec<(Vec<f32>, [f32; 3])>,
    pub heights: Vec<f32>,
    pub half: f64,
    pub open: Option<Open>,
}
/// What of a rock one goes in under: how high its underside is over each place of the same grid (under 0: it stands on its ground there, or is not there at
/// all); the triangles of its first piece that come down to where one walks.
#[derive(Clone, Debug, PartialEq)]
pub struct Open {
    pub under: Vec<f32>,
    pub low: Vec<[[f32; 3]; 3]>,
}
/// One walks among what is under this, of its model: 2 m and more of the smallest.
const WALKED: f64 = 0.36;
/// The ragged end of what hangs is so high at the least, of its model.
const ENDS: f64 = 0.1;
impl Shape {
    /// Told what of it one goes in under: `first`, where its first piece's corners end.
    pub fn opened(&mut self, corners: &[f64], triangles: &[u16], first: Option<usize>) {
        let at = |i: u16| -> [f64; 3] { core::array::from_fn(|k| corners[usize::from(i) * CORNER + k]) };
        let its = triangles.chunks_exact(3).filter(|t| first.is_none_or(|n| usize::from(t[0]) < n)).map(|t| [at(t[0]), at(t[1]), at(t[2])]);
        // (The lowest of it over each place: its underside if it faces down, its own ground if up.)
        let mut lowest = vec![(f64::INFINITY, false); SIDE * SIDE];
        let mut low = Vec::new();
        for [a, b, c] in its {
            if a[1].max(b[1]).max(c[1]) <= 0.0 {
                continue;
            }
            if a[1].min(b[1]).min(c[1]) < WALKED {
                low.push([a, b, c].map(|p| p.map(|v| v as f32)));
            }
            let down = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]) < 0.0;
            over([a, b, c], self.half, |k, y| {
                if y < lowest[k].0 {
                    lowest[k] = (y, down);
                }
            });
        }
        // (Where it covers no cell's middle, by its corners there, as its heights are.)
        let mut ends = vec![f64::INFINITY; SIDE * SIDE];
        let n = first.unwrap_or(corners.len() / CORNER);
        for p in (0..n).map(|i| at(i as u16)).filter(|p| p[1] > 0.0) {
            let [i, j] = [p[0], p[2]].map(|v| ((v + self.half) / (2.0 * self.half) * SIDE as f64).floor());
            if i >= 0.0 && j >= 0.0 && i < SIDE as f64 && j < SIDE as f64 {
                let k = j as usize * SIDE + i as usize;
                ends[k] = ends[k].min(p[1]);
            }
        }
        let its: Vec<f32> = lowest.iter().map(|(y, down)| if *down && *y > 0.0 && y.is_finite() { *y as f32 } else { -1.0 }).collect();
        // (Of what holds it up no corner is under it: only by a place that is.)
        let by = |k: usize| {
            let near = |v: usize| v.saturating_sub(1)..(v + 2).min(SIDE);
            near(k / SIDE).any(|j| near(k % SIDE).any(|i| f64::from(its[j * SIDE + i]) > ENDS))
        };
        let under = (0..SIDE * SIDE).map(|k| if lowest[k].0 == f64::INFINITY && ends[k].is_finite() && ends[k] > ENDS && by(k) { ends[k] as f32 } else { its[k] }).collect();
        self.open = Some(Open { under, low });
    }
}
/// Each place of the grid a triangle lies over, seen from above, and how high it is there.
fn over([a, b, c]: [[f64; 3]; 3], half: f64, mut each: impl FnMut(usize, f64)) {
    let of = |v: f64| (v + half) / (2.0 * half) * SIDE as f64 - 0.5;
    let (ax, az, bx, bz, cx, cz) = (of(a[0]), of(a[2]), of(b[0]), of(b[2]), of(c[0]), of(c[2]));
    let det = (bz - cz) * (ax - cx) + (cx - bx) * (az - cz);
    if det.abs() < 1e-9 {
        return;
    }
    let ends = |p: f64, q: f64, r: f64| (p.min(q).min(r).ceil().max(0.0) as usize, p.max(q).max(r).floor().min(SIDE as f64 - 1.0));
    let ((i0, i1), (j0, j1)) = (ends(ax, bx, cx), ends(az, bz, cz));
    for j in (j0..SIDE).take_while(|j| *j as f64 <= j1) {
        for i in (i0..SIDE).take_while(|i| *i as f64 <= i1) {
            let (x, z) = (i as f64, j as f64);
            let u = ((bz - cz) * (x - cx) + (cx - bx) * (z - cz)) / det;
            let v = ((cz - az) * (x - cx) + (ax - cx) * (z - cz)) / det;
            if u >= -1e-6 && v >= -1e-6 && u + v <= 1.0 + 1e-6 {
                each(j * SIDE + i, u * a[1] + v * b[1] + (1.0 - u - v) * c[1]);
            }
        }
    }
}

/// From a rock's corners, its triangles and where each piece's corners begin.
pub fn shape_of(corners: &[f64], triangles: &[u16], starts: &[usize], half: f64) -> Shape {
    let n = corners.len() / CORNER;
    let at = |i: usize| [corners[i * CORNER], corners[i * CORNER + 1], corners[i * CORNER + 2]];
    let pieces = starts
        .iter()
        .enumerate()
        .map(|(k, first)| {
            let all: Vec<usize> = (*first..starts.get(k + 1).copied().unwrap_or(n)).filter(|i| at(*i)[1] > -0.005).collect();
            // (Its hull seen from above: Andrew's monotone chain.)
            let mut sorted = all.clone();
            // (As numbers compare: a nought with a minus sign is a nought.)
            let by = |a: f64, b: f64| a.partial_cmp(&b).unwrap_or(core::cmp::Ordering::Equal);
            sorted.sort_by(|a, b| by(at(*a)[0], at(*b)[0]).then(by(at(*a)[2], at(*b)[2])));
            let turn = |o: usize, a: usize, b: usize| (at(a)[0] - at(o)[0]) * (at(b)[2] - at(o)[2]) - (at(a)[2] - at(o)[2]) * (at(b)[0] - at(o)[0]);
            let chain = |list: &mut dyn Iterator<Item = usize>| {
                let mut out: Vec<usize> = Vec::new();
                for p in list {
                    while out.len() >= 2 && turn(out[out.len() - 2], out[out.len() - 1], p) <= 0.0 {
                        out.pop();
                    }
                    out.push(p);
                }
                out.pop();
                out
            };
            let mut hull = chain(&mut sorted.iter().copied());
            hull.extend(chain(&mut sorted.iter().rev().copied()));
            let peak = all.iter().fold(all.first().copied().unwrap_or(0), |best, i| if at(*i)[1] > at(best)[1] { *i } else { best });
            (hull.iter().flat_map(|i| at(*i)).map(|v| v as f32).collect(), at(peak).map(|v| v as f32))
        })
        .collect();
    // (How high its top is over each place: each triangle laid on the grid seen from above, the highest kept; each corner too, for those that cover
    // no cell's middle.)
    let mut heights = vec![-1f32; SIDE * SIDE];
    let cell = (2.0 * half) / SIDE as f64;
    let of = |v: f64| (v + half) / cell - 0.5;
    let mut keep = |i: f64, j: f64, y: f64| {
        if i >= 0.0 && j >= 0.0 && i < SIDE as f64 && j < SIDE as f64 && y > f64::from(heights[j as usize * SIDE + i as usize]) {
            heights[j as usize * SIDE + i as usize] = y as f32;
        }
    };
    for i in 0..n {
        if at(i)[1] > 0.0 {
            keep(round(of(at(i)[0])), round(of(at(i)[2])), at(i)[1]);
        }
    }
    for t in triangles.chunks_exact(3) {
        let [a, b, c] = [at(usize::from(t[0])), at(usize::from(t[1])), at(usize::from(t[2]))];
        if a[1].max(b[1]).max(c[1]) <= 0.0 {
            continue;
        }
        let (ax, az, bx, bz, cx, cz) = (of(a[0]), of(a[2]), of(b[0]), of(b[2]), of(c[0]), of(c[2]));
        let det = (bz - cz) * (ax - cx) + (cx - bx) * (az - cz);
        if det.abs() < 1e-9 {
            continue;
        }
        let mut j = az.min(bz).min(cz).ceil();
        while j <= az.max(bz).max(cz).floor() {
            let mut i = ax.min(bx).min(cx).ceil();
            while i <= ax.max(bx).max(cx).floor() {
                let u = ((bz - cz) * (i - cx) + (cx - bx) * (j - cz)) / det;
                let v = ((cz - az) * (i - cx) + (ax - cx) * (j - cz)) / det;
                if u >= -1e-6 && v >= -1e-6 && u + v <= 1.0 + 1e-6 {
                    keep(i, j, u * a[1] + v * b[1] + (1.0 - u - v) * c[1]);
                }
                i += 1.0;
            }
            j += 1.0;
        }
    }
    Shape { pieces, heights, half, open: None }
}
