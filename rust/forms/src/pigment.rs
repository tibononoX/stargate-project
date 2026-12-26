// A species' colours in its world: its world's pigment, by its star and how much light it gives (violet under a red dwarf to green under a Sun), its own shade
// within it, and what its place asks: wax, hairs, dark leaves; then its young leaves', its autumn's and its dead ones' (SEEDED_TREES_PLAN, part 03).
use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{cos, sin};
use rules::color::rgb;
use rules::palette::{in_pigment, plant_color};
use serde::{Deserialize, Serialize};

use crate::bark::{V3, mix, times};
use crate::place::{TreePlace, TreeWorld, clamp, within};
use crate::year::Habit;

fn bright(c: V3) -> f64 {
    0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]
}
/// A colour turned so many degrees round the wheel (to the yellow under 0 for a green, to the blue over it), as bright as it was.
fn turned(c: V3, degrees: f64) -> V3 {
    let a = (degrees * PI) / 180.0;
    let (turn, third, root) = (cos(a), (1.0 - cos(a)) / 3.0, sin(a) / 3f64.sqrt());
    let out: V3 = std::array::from_fn(|k| 0f64.max(c[k] * (turn + third) + c[(k + 1) % 3] * (third - root) + c[(k + 2) % 3] * (third + root)));
    times(out, bright(c) / 1e-4f64.max(bright(out)))
}
/// Dry grass's colour, which every pale green has some of.
const STRAW: V3 = [0.788, 0.702, 0.416];
fn plants_of(star: f64, sun: f64) -> V3 {
    let p = plant_color(star, sun);
    [p.r / 255.0, p.g / 255.0, p.b / 255.0]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// A green painted for the Sun's light, as its world's plants have it. A leaf's: each channel by as much as its plants' differ from ours. A pale one's: as much
/// pigment and as much straw as it is made of, its own world's pigment in it, or a red dwarf's pale leaves were hot pink.
pub(crate) fn in_world(green: V3, w: &TreeWorld) -> V3 {
    let (ours, theirs) = (plants_of(5778.0, 1.0), plants_of(w.star, w.sun));
    let deep = in_pigment(rgb(255.0 * green[0], 255.0 * green[1], 255.0 * green[2]), plant_color(w.star, w.sun));
    // (The pigment and the straw nearest that green, by least squares.)
    let (pp, ps, ss, gp, gs) = (dot(ours, ours), dot(ours, STRAW), dot(STRAW, STRAW), dot(green, ours), dot(green, STRAW));
    let pigment = 0f64.max((gp * ss - gs * ps) / (pp * ss - ps * ps));
    let pale: V3 = std::array::from_fn(|k| 0.02f64.max(green[k] + pigment * (theirs[k] - ours[k])));
    mix([deep.r / 255.0, deep.g / 255.0, deep.b / 255.0], pale, 0.85 * clamp((bright(green) - 0.3) / 0.18))
}
/// A green under our Sun: the Sun's plants' pigment and so much straw in it (0 a deep leaf's, 0.4 a pale one's).
pub fn green_of(straw: f64) -> V3 {
    times(mix(plants_of(5778.0, 1.0), STRAW, straw), 1.06 + 0.2 * straw)
}

/// The salt of a world's mosses, among the plant maker's for the stones (`rocks/kinds.rs`).
const MOSSES: u32 = 6087;
/// The two mosses of a world's stones, the one in mats and the one in tufts: each a green of its own by the world's `seed`, from deep to golden, in its
/// world's pigment by its star as its leaves are; the same all year, no moss turns in autumn (docs/flora/21-sources.md, F249).
pub fn mosses(seed: u32, w: &TreeWorld) -> [V3; 2] {
    let mut r = Stream::new(seed, MOSSES);
    [0.86, 0.96].map(|all| {
        let [straw, hue, light]: [f64; 3] = std::array::from_fn(|_| r.share());
        let own = held(times(turned(in_world(green_of(0.02 + 0.24 * straw), w), 30.0 * (hue - 0.5)), all * (0.85 + 0.3 * light)));
        // (Dark under a dim red star, as its leaves, never black: its shoots would not be seen.)
        times(own, 1f64.max(0.24 / own[0].max(own[1]).max(own[2]).max(1e-3)))
    })
}

/// What sets a species' leaves apart from its world's others: wax, silver hairs, another colour all year; or nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Guise {
    Plain,
    Wax,
    Silver,
    Red,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Autumn {
    Gold,
    Red,
    Brown,
}
/// Degrees round the wheel, and how much lighter.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shade {
    pub hue: f64,
    pub light: f64,
}
pub type Tones = [V3; 2];
/// Its leaves' two tones; what each is multiplied by as they open, as they turn, and dead; how many dead ones it holds all winter.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Colours {
    pub cols: Tones,
    pub guise: Guise,
    pub autumn: Autumn,
    pub shade: Shade,
    pub fresh: Tones,
    pub turns: Tones,
    pub dead: Tones,
    pub held: f64,
}
const GOLD: Tones = [[0.56, 0.47, 0.1], [0.47, 0.33, 0.09]];
const RED: Tones = [[0.5, 0.14, 0.08], [0.4, 0.09, 0.07]];
const BROWN: Tones = [[0.4, 0.31, 0.14], [0.34, 0.25, 0.12]];
/// The most a leaf gives back of any colour, as painted: a grey one, a pure one.
const MOST: [f64; 2] = [0.66, 0.44];
const DEAD: V3 = [0.36, 0.24, 0.14];
const SILVER: V3 = [0.6, 0.63, 0.57];

/// (Never neon, whatever its star: the purer its colour the less of it, its hue kept.)
fn held(c: V3) -> V3 {
    let most = c[0].max(c[1]).max(c[2]);
    let pure = 1.0 - c[0].min(c[1]).min(c[2]) / most;
    times(c, 1f64.min((MOST[0] + (MOST[1] - MOST[0]) * pure) / most))
}
/// What creeps over a world's ground and its gate: its two tones, from its climbers' own (`cols`), and its young shoots'. Greens from deep to fresh for the most;
/// golden or silvery now and then; the shoots bronze, pale or a bright green, as those of the Earth's creepers. None red all year: that is a garden's; in the
/// wild they redden in autumn (`crept_year`), and looked on the ground like fallen leaves (the owner, 2026-12-26).
pub fn crept(cols: Tones, r: &mut Stream) -> (Tones, V3) {
    let [which, hue, light, young]: [f64; 4] = std::array::from_fn(|_| r.share());
    let own = cols.map(|c| {
        let t = times(turned(c, 34.0 * (hue - 0.5)), 0.78 + 0.5 * light);
        held(match which {
            w if w < 0.12 => mix(t, times(SILVER, 0.6), 0.3),
            w if w < 0.26 => std::array::from_fn(|k| t[k] * [1.5, 1.2, 0.95][k]),
            _ => t,
        })
    });
    let shoot = match young {
        y if y < 0.35 => mix(own[0], [0.44, 0.2, 0.15], 0.62),
        y if y < 0.6 => std::array::from_fn(|k| own[0][k] * [1.75, 1.6, 1.55][k]),
        _ => std::array::from_fn(|k| own[0][k] * [1.4, 1.45, 0.95][k]),
    };
    (own, held(shoot))
}
/// Its year where its leaves fall, as its host's do (`host`): where it is for the cold an ivy's crimson (`red`), another's gold; brown for the dry.
pub fn crept_year(cols: &Tones, host: &Colours, habit: Habit, red: bool) -> Colours {
    let autumn = match habit {
        Habit::Cold if red => Autumn::Red,
        Habit::Cold => Autumn::Gold,
        _ => Autumn::Brown,
    };
    let turns = match autumn {
        Autumn::Red => RED,
        Autumn::Gold => GOLD,
        Autumn::Brown => BROWN,
    };
    Colours { cols: *cols, guise: Guise::Plain, autumn, turns: to(cols, turns, 0.12), dead: to(cols, [DEAD, times(DEAD, 0.85)], 0.0), held: 0.0, ..*host }
}
/// What its leaves' own colours are multiplied by to come to another, a little of its own left in it.
fn to(cols: &Tones, want: Tones, left: f64) -> Tones {
    std::array::from_fn(|k| std::array::from_fn(|j| within((want[k][j] * (1.0 - left) + cols[k][j] * left) / 0.02f64.max(cols[k][j]), 0.0, 12.0)))
}
impl Colours {
    /// `base`: its two tones under the Sun; `r` its own draws.
    pub fn of(base: Tones, w: &TreeWorld, p: &TreePlace, habit: Habit, r: &mut Stream) -> Colours {
        let [hue, light, guised, _, red, gold, young, holds]: [f64; 8] = std::array::from_fn(|_| r.share());
        let (mean, moist, sun) = (p.mean(), p.moist(), w.light());
        let (dry, hot, dim) = (clamp((0.8 - moist) / 0.5), clamp((mean - 18.0) / 8.0), clamp(1.0 - sun));
        // How many of a place's species wear each: wax in dry, sunny or flared lands, silver hairs in hot dry bright ones, a red beech's red anywhere.
        let wax = 0.3 * dry.max(w.harsh).max(clamp(sun - 1.0)) * (1.0 - 0.5 * dim);
        let hairs = 0.2 * (dry * hot).max(0.7 * w.harsh) * clamp(1.5 * sun);
        let reds = 0.015 + 0.12 * w.harsh;
        let guise = match guised {
            g if g < wax => Guise::Wax,
            g if g < wax + hairs => Guise::Silver,
            g if g < wax + hairs + reds => Guise::Red,
            _ => Guise::Plain,
        };
        let shade = Shade { hue: 24.0 * (hue - 0.5), light: 0.3 * (light - 0.5) - 0.12 * clamp(moist - 1.2) * (1.0 - p.open) };
        let own = |c: V3| {
            let t = times(turned(in_world(c, w), shade.hue), 1.0 + shade.light);
            match guise {
                Guise::Wax => mix(t, times([0.86, 1.0, 1.02], 0.42 * (0.45 + 0.55 * 1f64.min(sun))), 0.45),
                Guise::Silver => mix(t, times(SILVER, 0.6 + 0.4 * 1f64.min(sun)), 0.68),
                Guise::Red => times([1.45, 0.62, 0.74], 0.82 * bright(t)),
                Guise::Plain => t,
            }
        };
        let cols: Tones = [held(own(base[0])), held(own(base[1]))];
        // Red autumns: one to three species in ten, more where winters are cold and its autumn bright.
        let cold = p.warmth[2] < 5.0;
        let autumn = if habit == Habit::Dry || !cold {
            Autumn::Brown
        } else if red < 0.1 + 0.2 * clamp(sun) * clamp((8.0 - p.warmth[2]) / 12.0) || guise == Guise::Red {
            Autumn::Red
        } else {
            Autumn::Gold
        };
        let golds: Tones = [mix(GOLD[0], GOLD[1], 0.8 * gold), mix(GOLD[1], BROWN[1], 0.6 * gold)];
        let flush = mean > 20.0 && moist > 1.1;
        let fresh = if flush && young < 0.33 {
            to(&cols, [[0.5, 0.2, 0.14], [0.42, 0.17, 0.13]], 0.25)
        } else if flush && young < 0.66 {
            [[1.9, 1.75, 1.7], [1.7, 1.6, 1.6]]
        } else {
            [[1.4, 1.45, 0.95], [1.25, 1.35, 0.95]]
        };
        let turns = match autumn {
            Autumn::Red => RED,
            Autumn::Gold => golds,
            Autumn::Brown => BROWN,
        };
        Colours {
            cols,
            guise,
            autumn,
            shade,
            fresh,
            turns: to(&cols, turns, 0.12),
            dead: to(&cols, [DEAD, times(DEAD, 0.85)], 0.0),
            // (One in five holds some dead brown leaves all winter, as young oaks and beeches do.)
            held: if habit == Habit::Cold && holds < 0.2 { 0.05 + 0.5 * holds } else { 0.0 },
        }
    }
}
