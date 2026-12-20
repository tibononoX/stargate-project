//! A rock's shape as whoever walks meets it (today's `rocks/make.ts` `shapeOf`): each of its pieces' outline seen from above, in its own frame,
//! and its highest point; how high its top is over each place of a grid, over its ball's width.
use base::sums::round;

/// A corner's numbers in a rock's mesh.
const CORNER: usize = 9;
/// The grid's side.
pub const SIDE: usize = 32;

/// Its pieces (each one's outline, three numbers a point, going one way round; its peak); its top's height over each place of the grid, `half`
/// either way from its middle (under 0: none of it there).
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub pieces: Vec<(Vec<f32>, [f32; 3])>,
    pub heights: Vec<f32>,
    pub half: f64,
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
    Shape { pieces, heights, half }
}
