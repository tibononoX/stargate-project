//! The far cards' pictures (today's `grassCards.ts` `cardPictures`, its rules kept): each kind of grass its own, a patch of it seen from the side
//! for each ring of cards, painted from its genes and its own seed (`stems`), its blades by the near ones' own rules, so that nothing shows where
//! the cards take over.
use base::stream::Stream;

use super::genes::{Grass, Head};
use super::seen::CUT;
use super::stems::{AWNS, HEAD_FROM, Shape, Sort, Stem, stems_of};
use crate::species::seed_in;

/// A kind of picture, one for each ring of cards, the last for all past it: how wide the patch is, m; so many rows of tufts one behind the other, so
/// many tufts a row; a blade as high as that share of the picture; how much wider its blades are than at one's feet; how much one tuft's brightness
/// is another's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kind {
    pub across: f64,
    pub rows: usize,
    pub tufts: f64,
    pub blade: f64,
    pub wider: f64,
    pub apart: f64,
}
pub const KINDS: [Kind; 4] = [
    Kind { across: 1.0, rows: 1, tufts: 4.0, blade: 1.0, wider: 2.0, apart: 0.16 },
    Kind { across: 2.0, rows: 2, tufts: 8.0, blade: 0.8, wider: 3.0, apart: 0.24 },
    Kind { across: 4.0, rows: 4, tufts: 11.0, blade: 0.55, wider: 4.5, apart: 0.32 },
    Kind { across: 8.0, rows: 8, tufts: 15.0, blade: 0.35, wider: 6.75, apart: 0.4 },
];
/// So many pictures of each kind; their size, texels; a kind of grass's pictures, the card's layer of its first its kind × `PER_KIND`.
pub const EACH: usize = 8;
pub const WIDE: usize = 128;
pub const HIGH: usize = 64;
pub const PER_KIND: usize = EACH * KINDS.len();
/// Lines a texel high, each blade's edges worked out along each (today's four: two, as many as 32 pictures in some 16 ms allow).
const LINES: usize = 2;
/// A blade's brightness at its foot and at its tip; the most a picture's texel holds of it; a picture's brightness on the whole.
const BLADE_TONE: [f64; 2] = [0.74, 1.22];
const TONE_MOST: f64 = 2.0;
const CARD_TONE: f64 = 0.94;
/// How straw a dead blade is; how much of its heads' colour a seed stem's stalk takes at its top, and a head (the near blades' own:
/// `blade_corners.wgsl`, a stem's head 0.9 its kind's heads' colour, its stalk up to 0.25). A head's brightness its colour's, as near, not a blade's
/// tip's: the channel a picture's second (`y`) holds how much of a texel is heads, so that far off a kind's heads are its own colour, as near
/// (the owner, 2026-12-22: "grass tips colored close to the camera but white afar"); till then they were straw made brighter.
const DRY: f64 = 0.7;
const STALK_HEAD: f64 = 0.25;
const HEAD: f64 = 0.9;
const HEAD_TONE: f64 = 1.0 / 1.22;
/// A seed stem's stalk, of its blade's half width; how much of a texel a head's awns cover, a plume's hairs.
const STALK: f64 = 0.35;
const HAIRS: f64 = 0.3;
const PLUME: f64 = 0.5;
/// How much of a fully awned spike's head is its awns over its ear.
const EAR_AWNS: f64 = 0.45;
/// The plant maker's salts for the grass's pictures (docs/plant-maker-plan/01): where a picture's tufts and blades stand, which its blades are;
/// its kind's own (its heads' fingers).
const SALTS: [u32; 3] = [6010, 6011, 6012];

/// The pictures from `first` to `end` of these kinds, one after another: each kind's `PER_KIND`, its rings' kinds and their `EACH`, drawn with its
/// own seed; rows from the ground up, four bytes a texel: its blades' brightness (over `TONE_MOST`), how much of it is its kind's heads' colour,
/// how much straw, each times how much of the texel is covered, and that cover (the rest of it its green: `card_pixels.wgsl`). Each as bright on
/// the whole.
pub fn card_pictures(kinds: &[Grass], first: usize, end: usize) -> Vec<u8> {
    let each = WIDE * HIGH * 4;
    let mut out = vec![0u8; (end - first) * each];
    let mut lines = vec![0f32; WIDE * HIGH * LINES * 4];
    let mut shaped: Option<(usize, Shape)> = None;
    for layer in first..end {
        let (kind, nth) = (layer / PER_KIND, layer % PER_KIND);
        let g = &kinds[kind];
        let shape = match shaped {
            Some((k, s)) if k == kind => s,
            _ => {
                let s = Shape::of(g, &mut Stream::new(g.seed, SALTS[2]));
                shaped = Some((kind, s));
                s
            }
        };
        let seed = seed_in(g.seed, nth as u32);
        let stems = stems_of(&mut Stream::new(seed, SALTS[0]), &mut Stream::new(seed, SALTS[1]), &KINDS[nth / EACH], g, &shape);
        lines.fill(0.0);
        for s in &stems {
            painted(&mut lines, s, &shape);
        }
        bytes_of(&lines, &mut out[(layer - first) * each..(layer - first + 1) * each]);
    }
    out
}

/// A small turn's sine and cosine, near enough (a twisted blade's, a line at a time).
fn small_turn(a: f64) -> (f64, f64) {
    let a2 = a * a;
    (a * (1.0 - a2 / 6.0), 1.0 - a2 / 2.0 + a2 * a2 / 24.0)
}
/// A blade painted, line by line from its foot: as wide as it looks turned as it is (twisted, the more along it), narrowing over its last part, its
/// lean growing up it (the more, the more it droops); a seed stem thin, its head by its form.
fn painted(lines: &mut [f32], s: &Stem, sh: &Shape) {
    const N: f64 = (HIGH * LINES) as f64;
    let (foot, tall) = (s.foot * N, s.tall * N);
    if tall <= 0.0 {
        return;
    }
    let inv = 1.0 / tall;
    // (The first line whose middle is over its foot. `as` cuts toward 0: a floor or a ceiling is a call where the processor has no SSE4.1.)
    let low = foot - 0.5;
    let first = if low <= 0.0 { 0 } else { low as usize + usize::from((low as usize as f64) < low) };
    let (at, lean, half) = (s.at * WIDE as f64, s.lean * WIDE as f64, s.half * WIDE as f64);
    let (seed, dead) = (matches!(s.sort, Sort::Seed | Sort::DeadSeed), matches!(s.sort, Sort::Dead | Sort::DeadSeed));
    let from = if seed { HEAD_FROM[sh.head as usize] } else { 2.0 };
    let mut face = s.turn.0.abs().max(sh.edge);
    let (step, mut turned) = (small_turn(sh.twist * inv), small_turn(sh.twist * (first as f64 + 0.5 - foot) * inv));
    for l in first..HIGH * LINES {
        let t = (l as f64 + 0.5 - foot) * inv;
        if t >= 1.0 {
            break;
        }
        if sh.twist != 0.0 {
            face = (s.turn.0 * turned.1 + s.turn.1 * turned.0).abs().max(sh.edge);
            turned = (turned.0 * step.1 + turned.1 * step.0, turned.1 * step.1 - turned.0 * step.0);
        }
        let middle = at + lean * t * t * (1.0 + s.droop * (t - 1.0));
        let tone = (BLADE_TONE[0] + (BLADE_TONE[1] - BLADE_TONE[0]) * t) * s.shade;
        let row = &mut lines[l * WIDE * 4..(l + 1) * WIDE * 4];
        if !seed {
            span(row, middle, half * face * (1.0 - sh.along * t).min((1.0 - t) * sh.narrows), [tone, 0.0, if dead { DRY } else { 0.0 }], 1.0);
        } else if t < from {
            span(row, middle, half * face * STALK, [tone, STALK_HEAD * t, if dead { DRY } else { 0.0 }], 1.0);
        } else {
            head_line(row, (middle, half * face, (t - from) / (1.0 - from)), s.side, sh, [tone, t]);
        }
    }
}
/// A seed stem's line on its head (`u` from its foot to its top; `half`, its blade's there): its awns about its outline first, then the head.
fn head_line(row: &mut [f32], (middle, half, u): (f64, f64, f64), side: f64, sh: &Shape, [tone, t]: [f64; 2]) {
    let v = [tone * HEAD_TONE, HEAD, 0.0];
    let bell = 4.0 * u * (1.0 - u);
    // (Its outline there: how far aside its middle, how wide, how much of a texel it covers.)
    let (off, wide, cover) = match sh.head {
        Head::None => (0.0, STALK, 1.0),
        // (Widest at its foot: today's panicle.)
        Head::OpenPanicle => (0.0, 2.6 * (1.0 - u), 1.0),
        Head::TightPanicle => (0.0, (1.5 * bell.sqrt()).max(STALK * (1.0 - u)), 1.0),
        Head::Spike => (0.0, 1.1 * ((1.0 - u) * 5.0).min(1.0), 1.0),
        Head::SedgeSpike => (0.0, 1.3 * ((1.0 - u) * 4.0).min(1.0), 1.0),
        Head::Plume => (0.0, (2.4 * bell.sqrt()).max(STALK * (1.0 - u)), PLUME),
        Head::Cotton => (0.0, (2.6 * bell.sqrt()).max(STALK * (1.0 - u)), 1.0),
        Head::Fingers => (0.0, 1.9 * u + 0.2, 1.0),
        Head::OneSided => (0.9 * side, 1.5, 1.0),
        Head::RushCluster => (0.9 * side, if u < 0.35 { 1.8 * 4.0 * (u / 0.35) * (1.0 - u / 0.35) } else { 0.0 }, 1.0),
    };
    // (An awned spike, wheat's or barley's: a slender ear, its awns going on over it, thin, fanning a little; the owner, 2026-12-22: "Long
    // spikes like wheat".)
    if sh.head == Head::Spike && sh.awns > 0.0 {
        let ear = 1.0 - EAR_AWNS * sh.awns.min(1.0);
        if u < ear {
            span(row, middle, wide * half * ((ear - u) / ear * 6.0).clamp(0.5, 1.0), v, 1.0);
        } else {
            let a = (u - ear) / (1.0 - ear);
            span(row, middle, (0.5 + AWNS * sh.awns * a) * half, v, HAIRS * sh.awns.min(1.0) * (1.0 - 0.5 * a));
        }
        return;
    }
    if sh.awns > 0.0 && wide > 0.0 {
        span(row, middle + off * half, (wide + AWNS * sh.awns) * half, v, HAIRS * sh.awns.min(1.0));
    }
    match sh.head {
        // (Two to six spikes set off from the stalk's top, apart the more the higher.)
        Head::Fingers => {
            for i in 0..sh.fingers {
                let off = (2.0 * i as f64 / (sh.fingers - 1).max(1) as f64 - 1.0) * 1.9 * u;
                span(row, middle + off * half, 0.2 * half, v, 1.0);
            }
        }
        // (Short spikes on one side, three up it, each held out aslant from the stalk.)
        Head::OneSided => {
            span(row, middle, STALK * half, v, 1.0);
            let along = u * 3.0 - f64::from((u * 3.0) as u8);
            if along < 0.6 {
                span(row, middle + (0.4 + 1.6 * along / 0.6) * side * half, 0.5 * half, v, 1.0);
            }
        }
        // (A brown cluster on its side some way under the tip, the stem going on green above it.)
        Head::RushCluster => {
            span(row, middle, STALK * half, [tone, STALK_HEAD * t, 0.0], 1.0);
            span(row, middle + off * half, wide * half, v, 1.0);
        }
        _ => span(row, middle, wide * half, v, cover),
    }
}
/// A line's texels covered by a stretch from `middle - half` to `middle + half` (texels), each as much as it is, times `cover`: its brightness,
/// how much heads, how much straw laid over what is there.
fn span(row: &mut [f32], middle: f64, half: f64, [tone, up, dry]: [f64; 3], cover: f64) {
    let (lo, hi) = (middle - half, middle + half);
    if half <= 0.0 || hi <= 0.0 || lo >= WIDE as f64 {
        return;
    }
    let v = [tone as f32, up as f32, dry as f32, 1.0];
    let (lo, hi, cover) = (lo as f32, hi as f32, cover as f32);
    // (`as` cuts toward 0, a floor for what is over 0.)
    let (from, to) = (lo.max(0.0) as usize, (hi as usize + 1).min(WIDE));
    for (x, texel) in row[from * 4..to * 4].chunks_exact_mut(4).enumerate() {
        let x = (from + x) as f32;
        let c = (((x + 1.0).min(hi) - x.max(lo)).max(0.0)) * cover;
        for (to, v) in texel.iter_mut().zip(v) {
            *to += (v - *to) * c;
        }
    }
}
/// A picture's bytes from its lines: each texel the mean of its lines, its brightness scaled so that the picture's, where covered, is `CARD_TONE`.
fn bytes_of(lines: &[f32], out: &mut [u8]) {
    let mut means = vec![0f32; WIDE * HIGH * 4];
    let (mut tones, mut cover) = (0f64, 0f64);
    for (mean, row) in means.chunks_exact_mut(WIDE * 4).zip(lines.chunks_exact(LINES * WIDE * 4)) {
        for line in row.chunks_exact(WIDE * 4) {
            for (m, v) in mean.iter_mut().zip(line) {
                *m += v / LINES as f32;
            }
        }
        let (t, c) = mean.chunks_exact(4).fold((0f32, 0f32), |(t, c), m| (t + m[0], c + m[3]));
        (tones, cover) = (tones + f64::from(t), cover + f64::from(c));
    }
    let scale = ((CARD_TONE * cover) / (tones * TONE_MOST).max(1e-6)) as f32;
    for (to, m) in out.chunks_exact_mut(4).zip(means.chunks_exact(4)) {
        // (`as` cuts toward 0: a floor for what is over 0, without a call.)
        let byte = |v: f32| (255.0 * v.min(1.0) + 0.5) as u8;
        to.copy_from_slice(&[byte(m[0] * scale), byte(m[1]), byte(m[2]), byte(m[3])]);
    }
}

/// Pictures half as wide and half as high (one texel at the least each way): each texel the mean of those it stands for, layer by layer.
pub fn smaller(of: &[u8], wide: usize, high: usize) -> Vec<u8> {
    let (w, h, layers) = ((wide / 2).max(1), (high / 2).max(1), of.len() / (wide * high * 4));
    let mut out = vec![0u8; w * h * layers * 4];
    for layer in 0..layers {
        let from = &of[layer * wide * high * 4..];
        for y in 0..h {
            for x in 0..w {
                for c in 0..4 {
                    let at = |dx: usize, dy: usize| u32::from(from[(((2 * y + dy).min(high - 1)) * wide + (2 * x + dx).min(wide - 1)) * 4 + c]);
                    out[((layer * h + y) * w + x) * 4 + c] = ((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8;
                }
            }
        }
    }
    out
}
/// How much of a picture is past the cut, 0 to 1: what a card shows of it.
fn past_cut(layer: &[u8]) -> f64 {
    layer.chunks_exact(4).filter(|t| f64::from(t[3]) >= CUT * 255.0).count() as f64 / (layer.len() / 4) as f64
}
/// Smaller pictures (`each` bytes a layer) with as much past the cut as their full ones (`shares`): a blade thinner than a texel, averaged with the gap beside it,
/// fell under it, and a sward went bare where its cards are small to the eye (docs/rust-plan/22-how-plants-look, PL4). A texel's numbers all by the same, so its
/// colour, each over its cover, stays.
fn kept(sizes: &[u8], each: usize, shares: &[f64]) -> Vec<u8> {
    let mut out = sizes.to_vec();
    for (layer, share) in out.chunks_exact_mut(each).zip(shares) {
        let mut many = [0usize; 256];
        layer.chunks_exact(4).for_each(|t| many[t[3] as usize] += 1);
        // (The cover that as many texels have, as were past the cut.)
        let (want, mut over, mut at) = ((share * (each / 4) as f64 + 0.5) as usize, 0, 255);
        while at > 1 && over + many[at] <= want {
            over += many[at];
            at -= 1;
        }
        let by = (CUT * 255.0 / (at as f64 + 1.0)).clamp(BROUGHT[0], BROUGHT[1]);
        for t in layer.chunks_exact_mut(4) {
            let by = by.min(255.0 / f64::from(t[3]).max(1.0));
            t.iter_mut().for_each(|c| *c = (f64::from(*c) * by + 0.5) as u8);
        }
    }
    out
}
/// How much a smaller picture's cover is brought back at the most, each way; to how few texels across it is.
const BROUGHT: [f64; 2] = [0.6, 4.0];
const KEPT_TO: usize = 8;
/// These kinds' pictures with their smaller ones, down to one texel: what the card is given, kind k's at layers k × `PER_KIND` on.
pub fn card_sizes(kinds: &[Grass]) -> Vec<Vec<u8>> {
    let mut sizes = vec![card_pictures(kinds, 0, kinds.len() * PER_KIND)];
    let shares: Vec<f64> = sizes[0].chunks_exact(WIDE * HIGH * 4).map(past_cut).collect();
    let (mut w, mut h) = (WIDE, HIGH);
    let mut plain = sizes[0].clone();
    while w > 1 || h > 1 {
        plain = smaller(&plain, w, h);
        (w, h) = ((w / 2).max(1), (h / 2).max(1));
        sizes.push(if w >= KEPT_TO { kept(&plain, w * h * 4, &shares) } else { plain.clone() });
    }
    sizes
}
