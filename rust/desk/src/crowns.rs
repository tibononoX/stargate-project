//! The woods' crowns seen from afar, read off their trees' own pictures (today's `canopy.ts`): what the land painted as woods is coloured by, and each
//! kind's own, for a far tree's dot. Pure: the pictures' small copies in, the numbers out.
use crate::groups::{CONIFERS, SHARES};

/// The heights of the eye the crowns' means are kept at, even in the sine of how high it is over the level; the kinds; the covers.
pub const VIEWS: usize = 4;
const KINDS: usize = 31;
const COVERS: usize = SHARES.len();
/// A bare crown's colour from afar: its branches, grey-brown.
const BARE: [f64; 3] = [0.17, 0.15, 0.13];
/// Before any picture is read, and for a sort a world has none of: as today's were read on 2026-12-12, the firs' then the broadleaves', from the level up.
const FIRST_TONES: [[f64; 4]; 8] =
    [[0.185, 0.254, 0.128, 0.74], [0.187, 0.258, 0.13, 0.74], [0.19, 0.262, 0.132, 0.75], [0.194, 0.268, 0.135, 0.78], [0.295, 0.38, 0.223, 0.66], [0.292, 0.382, 0.217, 0.7], [0.284, 0.381, 0.205, 0.76], [0.278, 0.379, 0.195, 0.81]];
const FIRST_WAYS: [[f64; 2]; 8] = [[0.17, 0.985], [0.09, 0.996], [-0.105, 0.994], [-0.21, 0.978], [0.164, 0.987], [0.13, 0.991], [0.08, 0.997], [0.04, 0.999]];

/// The crowns together from each height: the firs' first, then the broadleaves': their mean colour and the light left in them; how far their faces
/// turn up the picture and to the eye. And each kind's own from each height (colour, light), and how much of a picture it covers times its crown's
/// size (none: a kind its world does not grow).
#[derive(Clone, Debug, PartialEq)]
pub struct Crowns {
    pub tones: [[f64; 4]; 2 * VIEWS],
    pub ways: [[f64; 2]; 2 * VIEWS],
    pub kinds: Vec<[f64; 4]>,
    pub areas: [f64; KINDS],
}
/// A tree of the pool for the reading: its pictures' small copies (colours, surfaces: four bytes a point, `frames` pictures a side of `px` points),
/// its kind, its ball's radius.
pub struct Read<'a> {
    pub colours: &'a [u8],
    pub surfaces: &'a [u8],
    pub kind: usize,
    pub radius: f64,
}

/// Those means, from the living trees' pictures small; `high`: how high the eye is in a picture (the sine), by its place among them.
pub fn crowns_of(trees: &[Read<'_>], frames: usize, px: usize, high: impl Fn(usize, usize) -> f64) -> Crowns {
    let mut sums = [[0f64; 8]; 2 * VIEWS];
    let mut own = vec![[0f64; 5]; KINDS * VIEWS];
    // (The firs' crowns the spruce's, the broadleaves' by their shares; the others, where they stand, hardly count: alone where a world has none of those.)
    let often = |kind: usize| [1.0, 0.3, 0.775 - 0.3, 1.0 - 0.775].get(kind).copied().unwrap_or(1e-4);
    let mut shapes = [0usize; KINDS];
    for t in trees {
        shapes[t.kind] += 1;
        let group = if CONIFERS.contains(&t.kind) { 0 } else { VIEWS };
        let area = t.radius * t.radius / (px * px) as f64;
        let big = often(t.kind) * area;
        for j in 0..frames {
            for i in 0..frames {
                // (Between the two heights round its own.)
                let at = high(i, j).clamp(0.0, 1.0) * (VIEWS - 1) as f64;
                let low = (at.floor() as usize).min(VIEWS - 2);
                for y in j * px..(j + 1) * px {
                    for x in i * px..(i + 1) * px {
                        let k = (y * frames * px + x) * 4;
                        let (c, s) = (&t.colours[k..k + 4], &t.surfaces[k..k + 4]);
                        let cover = f64::from(c[3]) / 255.0;
                        if c[3] == 0 {
                            continue;
                        }
                        for (view, share) in [(low, 1.0 - (at - low as f64)), (low + 1, at - low as f64)] {
                            let its = &mut own[t.kind * VIEWS + view];
                            for n in 0..3 {
                                its[n] += area * share * f64::from(c[n]) / 255.0;
                            }
                            its[3] += area * share * f64::from(s[3]) / 255.0;
                            its[4] += area * share * cover;
                            let (sum, w) = (&mut sums[group + view], big * share);
                            for n in 0..3 {
                                sum[n] += w * f64::from(c[n]) / 255.0;
                            }
                            // (Its faces: along its picture's right and up, half over a half each; its shade: leaves' from a quarter up.)
                            sum[3] += w * f64::from(s[3]) / 255.0;
                            sum[4] += w * (2.0 * f64::from(s[0]) / 255.0 - cover);
                            sum[5] += w * (2.0 * f64::from(s[1]) / 255.0 - cover);
                            sum[6] += w * cover;
                        }
                    }
                }
            }
        }
    }
    let light = |v: f64| ((v - 0.25) / 0.75).clamp(0.0, 1.0);
    let mut out = Crowns { tones: FIRST_TONES, ways: FIRST_WAYS, kinds: vec![[0.0; 4]; KINDS * VIEWS], areas: [0.0; KINDS] };
    for (k, s) in own.iter().enumerate() {
        let (n, kind) = (s[4].max(1e-9), k / VIEWS);
        out.kinds[k] = [s[0] / n, s[1] / n, s[2] / n, light(s[3] / n)];
        if shapes[kind] > 0 {
            out.areas[kind] += s[4] / shapes[kind] as f64 / (frames * frames) as f64;
        }
    }
    // (A world without one sort or the other: none is ever painted of it, and the first stay.)
    for (k, s) in sums.iter().enumerate().filter(|(_, s)| s[6] >= 1e-9) {
        let n = s[6];
        out.tones[k] = [s[0] / n, s[1] / n, s[2] / n, light(s[3] / n)];
        let (x, y) = (s[4] / n, s[5] / n);
        out.ways[k] = [y, (1.0 - x * x - y * y).max(0.0).sqrt()];
    }
    out
}

/// A kind's look at a moment of its year: its leaves' mean tint, how many of them are on it, its flowers' colour and share.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    pub tint: [f64; 3],
    pub leaves: f64,
    pub bloom: [f64; 4],
}
/// Each cover's crowns now: its broadleaves' and its conifers' colour from each height, the north's then the south's (2 x covers x 2 x views, four
/// numbers); their flowers' colour and share (2 x covers); its conifers' share. From its trees' own, by how often each stands there and how much of a
/// picture it covers, each as its year has it now (`looks`: the north's, the south's), its bare boughs where its leaves are gone.
pub struct CoverCrowns {
    pub tones: Vec<[f32; 4]>,
    pub blooms: Vec<[f32; 4]>,
    pub firs: [f32; COVERS],
}
pub fn cover_crowns(crowns: &Crowns, looks: [&dyn Fn(usize) -> Now; 2]) -> CoverCrowns {
    let mut out = CoverCrowns { tones: vec![[0.0; 4]; 2 * COVERS * 2 * VIEWS], blooms: vec![[1.0, 1.0, 1.0, 0.0]; 2 * COVERS], firs: [0.0; COVERS] };
    for (ci, shares) in SHARES.iter().enumerate() {
        let w: Vec<f64> = shares.iter().map(|(kind, s)| s * crowns.areas[*kind]).collect();
        let all: f64 = w.iter().sum();
        out.firs[ci] = if all > 0.0 { (shares.iter().zip(&w).filter(|(s, _)| CONIFERS.contains(&s.0)).map(|(_, w)| w).sum::<f64>() / all) as f32 } else { 0.0 };
        for (h, of) in looks.iter().enumerate() {
            for g in 0..2 {
                for v in 0..VIEWS {
                    let mut sum = [0f64; 4];
                    for ((kind, _), w) in shares.iter().zip(&w).filter(|((kind, _), w)| CONIFERS.contains(kind) == (g == 1) && **w != 0.0) {
                        let now = of(*kind);
                        // (Their light's mean, tree by tree: their squares'.)
                        for c in 0..3 {
                            sum[c] += w * (now.leaves * crowns.kinds[kind * VIEWS + v][c] * now.tint[c] + (1.0 - now.leaves) * BARE[c]).powi(2);
                        }
                        sum[3] += w;
                    }
                    // (None of its kinds of that group: the woods' as they are, its share none.)
                    let woods = crowns.tones[if g == 1 { 0 } else { VIEWS } + v];
                    let tone: [f64; 3] = if sum[3] != 0.0 { core::array::from_fn(|c| (sum[c] / sum[3]).sqrt()) } else { [woods[0], woods[1], woods[2]] };
                    out.tones[((h * COVERS + ci) * 2 + g) * VIEWS + v] = [tone[0] as f32, tone[1] as f32, tone[2] as f32, 0.0];
                }
            }
            let mut b = [0f64; 4];
            for ((kind, _), w) in shares.iter().zip(&w) {
                let bloom = of(*kind).bloom;
                let k = w * bloom[3] / all.max(1e-9);
                b = [b[0] + k * bloom[0], b[1] + k * bloom[1], b[2] + k * bloom[2], b[3] + k];
            }
            if b[3] != 0.0 {
                out.blooms[h * COVERS + ci] = [(b[0] / b[3]) as f32, (b[1] / b[3]) as f32, (b[2] / b[3]) as f32, b[3] as f32];
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One tree's pictures all one colour, half covered: its kind's mean is that colour, and so is its sort's; the other sort keeps the first.
    #[test]
    fn a_crown_s_mean_is_its_pictures_colour() {
        let (frames, px) = (2, 2);
        let n = frames * px * frames * px;
        let colours: Vec<u8> = (0..n).flat_map(|k| if k % 2 == 0 { [51, 102, 25, 255] } else { [0, 0, 0, 0] }).collect();
        let surfaces: Vec<u8> = (0..n).flat_map(|_| [128, 255, 128, 255]).collect();
        let c = crowns_of(&[Read { colours: &colours, surfaces: &surfaces, kind: 2, radius: 5.0 }], frames, px, |_, _| 0.5);
        for v in 1..3 {
            let k = c.kinds[2 * VIEWS + v];
            assert!((k[0] - 0.2).abs() < 1e-9 && (k[1] - 0.4).abs() < 1e-9 && (k[3] - 1.0).abs() < 1e-9, "{k:?}");
            assert!((c.tones[VIEWS + v][1] - 0.4).abs() < 1e-9);
        }
        assert!(c.areas[2] > 0.0 && c.areas[0] == 0.0);
        assert_eq!(c.tones[0], FIRST_TONES[0]);
    }

    /// A cover whose trees are all in leaf, untinted: its broadleaves' colour is its kinds' own, its firs' share the firs' area's.
    #[test]
    fn a_cover_s_crowns_are_its_kinds() {
        let mut c = Crowns { tones: FIRST_TONES, ways: FIRST_WAYS, kinds: vec![[0.3, 0.5, 0.2, 1.0]; KINDS * VIEWS], areas: [0.0; KINDS] };
        (c.areas[0], c.areas[3]) = (3.0, 1.0);
        let now = |_: usize| Now { tint: [1.0; 3], leaves: 1.0, bloom: [1.0, 1.0, 1.0, 0.0] };
        let out = cover_crowns(&c, [&now, &now]);
        // (The taiga: spruce 0.87, birch 0.13.)
        assert!((f64::from(out.firs[0]) - 0.87 * 3.0 / (0.87 * 3.0 + 0.13)).abs() < 1e-6);
        assert!((out.tones[0][1] - 0.5).abs() < 1e-6 && (out.tones[VIEWS][1] - 0.5).abs() < 1e-6);
        assert_eq!(out.blooms[0], [1.0, 1.0, 1.0, 0.0]);
    }
}
