//! What a kind of grass is seen as from far off, where its cards melt into its ground's colour: how much of that colour and of straw, at three
//! slants of the eye (the world's block, `Grass::rows`). Measured on its own pictures by the cards' own colour rule, in place of today's nine
//! read on screen (`grassSeen.ts`, 2026-12-16).
use base::sums::{exp, smooth, sqrt};

use super::genes::Grass;
use super::paint::{EACH, HIGH, WIDE};

/// How steeply it is looked down on, the sine (`seenBy_`'s slants).
pub const SLANTS: [f64; 3] = [0.19, 0.6, 1.0];
/// The ring the far colour stands for (its cards melt into it from 375 m on, rings 3 and 4, both painted with ring 3's kind of picture): its
/// cards a m², their width and depth at their fullest, m (`world::turf::ring`, `desk/src/meadowed.rs` `DEEP`); under how much cover a pixel of
/// one is left out (`CUT`).
const RING: usize = 3;
const CARDS: f64 = 168.0 / 4096.0;
const CARD_WIDE: f64 = 8.0;
const CARD_DEEP: f64 = 7.0;
pub(super) const CUT: f64 = 0.45;
/// Fitted to today's nine as the game showed them (grassSeen.ts), their own pictures within 0.028 of it at every slant: how many more cards a
/// ray meets on screen than their mean crossings say; how strongly the tops of a sward as deep as a meadow's hide the rest.
const MORE: [f64; 3] = [1.725, 2.225, 1.725];
const TOPS: [f64; 3] = [2.6, 2.6, 2.0];
/// Heights up a blade its texels are sorted by; chances a card is drawn at.
const UPS: usize = 32;
const DRAWS: usize = 64;

/// A kind's seen shares at the three `SLANTS` (of its ground's colour, of straw), `its` its `PER_KIND` pictures (`card_pictures`).
///
/// Why so: from afar a pixel is a card's texel or the ground between. So many cards cross a ray as stand there, as wide and as deep as they are
/// drawn (`crossings`), and each is met where its picture covers past the cut, as often as it does; met, a texel is the colour the card gives it
/// (`pass_cards.wgsl`: its brightness, as much straw as its share), its blades' tops the more, the more slanting the eye and the deeper the
/// sward (aslant, the tops hide the rest: what was seen on screen, twice the straw of the pictures' plain mean).
pub fn seen_of(g: &Grass, its: &[u8]) -> [[f32; 2]; 3] {
    let each = WIDE * HIGH * 4;
    let ring = &its[RING * EACH * each..(RING + 1) * EACH * each];
    // (Its texels past the cut, by how far up its picture (its rows from the bottom; its blades' tops the sward's): how many, their brightness not
    // straw nor heads, and straw and heads, which far off are seen as straw.)
    let mut by = [[0f64; 3]; UPS];
    for (i, t) in ring.chunks_exact(4).enumerate() {
        if f64::from(t[3]) < CUT * 255.0 {
            continue;
        }
        let of = |c: u8| f64::from(c) / f64::from(t[3]);
        let (b, d) = (2.0 * of(t[0]), (of(t[1]) + of(t[2])).min(1.0));
        let up = (i % (WIDE * HIGH) / WIDE) as f64 / HIGH as f64;
        let at = &mut by[((up * UPS as f64) as usize).min(UPS - 1)];
        at[0] += 1.0;
        at[1] += (1.0 - d) * b;
        at[2] += d * b;
    }
    let pass = by.iter().map(|b| b[0]).sum::<f64>() / (ring.len() / 4) as f64;
    // (How deep its sward is, as its height times its thickness, a meadow's 1: its root, as fitted.)
    let deep = sqrt((g.tall * g.thick / 0.32).max(0.0));
    let mut seen = [[1f32, 0f32]; 3];
    for (k, s) in seen.iter_mut().enumerate() {
        let cover = 1.0 - exp(-MORE[k] * crossings(g, SLANTS[k]) * pass);
        let [mut w, mut own, mut straw] = [0f64; 3];
        for (i, b) in by.iter().enumerate() {
            let weight = exp(TOPS[k] * deep * (i as f64 + 0.5) / UPS as f64);
            w += weight * b[0];
            own += weight * b[1];
            straw += weight * b[2];
        }
        if w > 0.0 {
            *s = [(cover * own / w + 1.0 - cover) as f32, (cover * straw / w) as f32];
        }
    }
    seen
}

/// How many of a kind's cards a ray meets on the mean, so steeply (`slant`, the sine): as many as stand a m², times each one's width, times the
/// stretch of ground over which the ray crosses one (its depth, and the run of the ray over its height). Each card as the tufts' pass makes it
/// (`pass_tufts_corners.wgsl`, `shown`): as thick as its kind grows, by its chance; half of them out of its bunches' field, as many fewer as it
/// bunches; where grass grows fully and as tall as it can.
fn crossings(g: &Grass, slant: f64) -> f64 {
    let run = sqrt(1.0 - slant * slant) / slant;
    let mut sum = 0.0;
    for i in 0..DRAWS {
        let shown = smooth(0.0, 0.25, 1.2 * g.thick - 0.12 - 0.85 * (i as f64 + 0.5) / DRAWS as f64);
        for shown in [shown, shown * (1.0 - g.clumps)] {
            let tall = 0.34 * g.tall / 0.32 * shown * 1.35;
            let deep = CARD_DEEP * shown + 0.7 * slant * tall;
            sum += CARD_WIDE * (2.0 * shown).min(1.0) * (deep + tall * run);
        }
    }
    CARDS * sum / (2 * DRAWS) as f64
}
