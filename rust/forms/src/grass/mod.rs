//! The grass's kinds and the pictures its cards far off are painted with (today's `camera/grassCards.ts`: `GRASSES`, `CARDS`, `stemsOf`,
//! `cardPictures`): each grass its own pictures, a patch of it seen from the side, its blades by the near ones' own rules, so that nothing shows
//! where the cards take over.
pub mod genes;

use base::stream::Stream;
use base::sums::{power, round, sin_cos, sqrt};

/// A grass: how tall its blades stand, m; how thick it grows, a meadow's 1; how much of it stands in bunches; its blades' width and how far they
/// lean, a meadow's 1; a share of its blades seed stems; a share dead, straw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grass {
    pub name: &'static str,
    pub tall: f64,
    pub thick: f64,
    pub clumps: f64,
    pub wide: f64,
    pub lean: f64,
    pub heads: f64,
    pub dead: f64,
}
const fn grass(name: &'static str, [tall, thick, clumps, wide, lean, heads, dead]: [f64; 7]) -> Grass {
    Grass { name, tall, thick, clumps, wide, lean, heads, dead }
}
/// Each grassy cover's grass, in the order the shaders know them by.
pub const GRASSES: [Grass; 9] = [
    grass("meadow", [0.32, 1.0, 0.0, 1.0, 1.0, 0.08, 0.0]),
    grass("alpine", [0.09, 1.5, 0.0, 0.6, 0.7, 0.05, 0.0]),
    grass("floor", [0.22, 0.3, 0.5, 0.9, 1.8, 0.0, 0.0]),
    grass("woodland", [0.4, 0.85, 0.0, 1.4, 1.2, 0.12, 0.06]),
    grass("steppe", [0.3, 0.55, 0.8, 1.1, 1.2, 0.15, 0.15]),
    grass("savanna", [0.42, 0.9, 0.2, 2.0, 1.1, 0.12, 0.1]),
    grass("tundra", [0.12, 0.6, 0.4, 0.7, 0.7, 0.04, 0.2]),
    grass("wet", [0.42, 1.1, 0.2, 1.4, 0.9, 0.03, 0.04]),
    grass("salt", [0.36, 1.3, 0.1, 1.1, 0.45, 0.05, 0.06]),
];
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
/// So many pictures of each kind; their size, texels; blades a tuft; how much higher than a tuft's mean blade its highest is; a blade's usual
/// height, m.
pub const EACH: usize = 8;
pub const WIDE: usize = 128;
pub const HIGH: usize = 64;
const BLADES: usize = 6;
const OVER: f64 = 1.35;
const TALL: f64 = 0.24;
/// A grass's pictures, and all of them.
pub const PER_GRASS: usize = EACH * KINDS.len();
pub const LAYERS: usize = GRASSES.len() * PER_GRASS;
/// A blade's brightness at its foot and at its tip; the most a picture's texel holds of it; a picture's brightness on the whole.
const BLADE_TONE: [f64; 2] = [0.74, 1.22];
const TONE_MOST: f64 = 2.0;
const CARD_TONE: f64 = 0.94;
/// How straw a pixel is: a dead blade's, a seed stem's stalk at its top, its head; how much brighter its head is; where up a seed stem its head
/// begins.
const DRY: [f64; 3] = [0.7, 0.25, 0.95];
const HEAD_LIGHT: f64 = 1.3;
const HEAD_FROM: f64 = 0.7;

/// A blade in a picture: where it stands, how tall, how wide half of it is, how far its tip leans (shares of the picture), its brightness; whether
/// it is a seed stem, a dead one.
#[derive(Clone, Copy, Debug)]
struct Stem {
    at: f64,
    foot: f64,
    tall: f64,
    half: f64,
    lean: f64,
    shade: f64,
    stem: bool,
    dead: bool,
}
/// A picture's blades, those behind first: its rows from the farthest, the highest in it, to the nearest, along its foot; by its grass's numbers.
/// `random`: the picture's own draws; `own`: its grass's.
fn stems_of(random: &mut Stream, k: &Kind, g: &Grass, own: &mut Stream) -> Vec<Stem> {
    let bunches = [own.share(), own.share(), own.share()];
    let many = round(k.tufts * g.thick.clamp(0.5, 1.3)).max(1.0) as usize;
    let mut all = Vec::new();
    for back in 0..k.rows {
        let row = (k.rows - 1 - back) as f64;
        let mut stems = Vec::with_capacity(many * BLADES);
        for _ in 0..many {
            // (Where it happens to be, each tuft its own brightness.)
            let loose = random.share();
            let gathered = if own.share() < g.clumps {
                let bunch = bunches[(own.share() * 3.0).floor() as usize];
                bunch + (0.12 * (own.share() - 0.5)) / k.across - loose
            } else {
                0.0
            };
            let (middle, shade) = (loose + gathered, 1.0 + k.apart * (random.share() - 0.5));
            let foot = if k.rows > 1 { ((1.0 - k.blade) * (row + if row > 0.0 { 0.8 * (random.share() - 0.5) } else { 0.4 * random.share() })) / (k.rows - 1) as f64 } else { 0.0 };
            for _ in 0..BLADES {
                // (A near blade: its place in its tuft, any way round, as wide as it then looks, leaning the way it faces, its height, its brightness.)
                let turn = 2.0 * core::f64::consts::PI * random.share();
                let (stem, dead) = (own.share() < g.heads, own.share() < g.dead);
                let high = (0.65 + 0.7 * random.share()) * if stem { 1.4 } else { 1.0 };
                let bends = (0.25 + 0.5 * random.share()) * g.lean;
                let (sin, cos) = sin_cos(turn);
                let half = ((0.011 + 0.007 * random.share()) * 1.15 * k.wider * g.wide * sin.abs().max(0.2)) / k.across;
                let lean = (cos * bends.min(1.0) * high * TALL) / k.across;
                // (Never over the picture's sides or top.)
                let at = (1.0 - half - lean.max(0.0)).min((half - lean.min(0.0)).max(middle + (0.11 * sqrt(k.wider) * (random.share() - 0.5)) / k.across));
                // (A seed stem's head never cut off at the picture's top.)
                let tall = (((k.blade * high) / OVER) * (1.0 - 0.22 * power(bends.min(1.0), 2.0))).min(0.96);
                stems.push(Stem { at: at.clamp(0.0, 1.0), foot: foot.max(0.0).min(if stem { 0.96 } else { 1.0 } - tall), tall, half, lean, shade: shade * (0.94 + 0.12 * random.share()), stem, dead });
            }
        }
        stems.sort_by(|a, b| b.tall.total_cmp(&a.tall));
        all.extend(stems);
    }
    all
}

/// The pictures from `first` to `end`, one after another: each grass's kinds and their `EACH`; rows from the ground up, four bytes a texel: its
/// blades' brightness (over `TONE_MOST`), how far up its blade it is, how straw, each times how much of the texel is covered, and that cover. Each
/// blade's edges worked out along each of four lines a texel high. Each as bright on the whole.
pub fn card_pictures(first: usize, end: usize) -> Vec<u8> {
    const LINES: usize = 4;
    let mut out = vec![0u8; (end - first) * WIDE * HIGH * 4];
    let mut lines = vec![0f32; WIDE * HIGH * LINES * 4];
    for layer in first..end {
        lines.fill(0.0);
        let (grass, kind, variant) = (layer / PER_GRASS, layer / EACH % KINDS.len(), layer % EACH);
        // (A meadow's pictures from the draws they had.)
        let salt = if grass > 0 { 1000 * grass + kind * EACH + variant } else { kind * EACH + variant };
        let stems = stems_of(&mut Stream::new(5153, salt as u32), &KINDS[kind], &GRASSES[grass], &mut Stream::new(5154, layer as u32));
        for s in &stems {
            let mut l = (s.foot * (HIGH * LINES) as f64 - 0.5).ceil().max(0.0) as usize;
            while l < HIGH * LINES {
                let t = ((l as f64 + 0.5) / (HIGH * LINES) as f64 - s.foot) / s.tall;
                if t >= 1.0 {
                    break;
                }
                let middle = (s.at + s.lean * t * t) * WIDE as f64;
                // (A seed stem thin, its head a panicle widest at its foot, on its last 30 %.)
                let head = s.stem && t >= HEAD_FROM;
                let half = s.half * if s.stem { if head { 2.6 * (1.0 - (t - HEAD_FROM) / (1.0 - HEAD_FROM)) } else { 0.35 } } else { 1.0 - t } * WIDE as f64;
                let tone = (BLADE_TONE[0] + (BLADE_TONE[1] - BLADE_TONE[0]) * t) * s.shade * if head { HEAD_LIGHT } else { 1.0 };
                let dry = if head { DRY[2] } else if s.dead { DRY[0] } else if s.stem { DRY[1] * t } else { 0.0 };
                let (from, to) = ((middle - half).floor().max(0.0), (middle + half).floor().min((WIDE - 1) as f64));
                let mut x = from;
                while x <= to {
                    let cover = ((x + 1.0).min(middle + half) - x.max(middle - half)).max(0.0);
                    let at = (l * WIDE + x as usize) * 4;
                    for (k, v) in [tone, t, dry, 1.0].into_iter().enumerate() {
                        lines[at + k] = (f64::from(lines[at + k]) * (1.0 - cover) + v * cover) as f32;
                    }
                    x += 1.0;
                }
                l += 1;
            }
        }
        let (mut tones, mut cover) = (0f64, 0f64);
        for texel in lines.chunks_exact(4) {
            tones += f64::from(texel[0]);
            cover += f64::from(texel[3]);
        }
        let scales = [(CARD_TONE * cover) / (tones * TONE_MOST).max(1e-6), 1.0, 1.0, 1.0];
        for row in 0..HIGH {
            for x in 0..WIDE {
                for (to, scale) in scales.iter().enumerate() {
                    let sum: f64 = (0..LINES).map(|l| f64::from(lines[((row * LINES + l) * WIDE + x) * 4 + to])).sum();
                    out[(((layer - first) * HIGH + row) * WIDE + x) * 4 + to] = round(255.0 * ((sum / LINES as f64) * scale).min(1.0)) as u8;
                }
            }
        }
    }
    out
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
/// All of them with their smaller ones, down to one texel: what the card is given.
pub fn card_sizes() -> Vec<Vec<u8>> {
    let mut sizes = vec![card_pictures(0, LAYERS)];
    let (mut w, mut h) = (WIDE, HIGH);
    while w > 1 || h > 1 {
        sizes.push(smaller(&sizes[sizes.len() - 1], w, h));
        (w, h) = ((w / 2).max(1), (h / 2).max(1));
    }
    sizes
}
