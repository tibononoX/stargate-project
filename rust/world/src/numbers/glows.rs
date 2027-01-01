//! What glows by night of what grows on a world (docs/rust-plan/22-how-plants-look/11): on which worlds, which of their kinds, which part of each, how brightly,
//! all in the world's one hue, by its seed. None on most worlds; one kind or two where some do, most of what grows on a few; always some where life is strange.
use base::stream::Stream;
use base::sums::{power, smooth};
use forms::climbers::Form as Climbing;
use forms::flora::herbs::Form as Small;
use forms::flora::remains::Form as Left;
use forms::species::Whole;

use super::covers::covers_of;
use super::kinds::Kind;
use crate::map::GlobeMap;
use crate::map::covers::QuickBiome as Q;

/// Its draws: the world's own, a kind's.
const WORLD: u32 = 6180;
const KIND: u32 = 6181;

/// The parts of a plant that may glow, a bit each (draw/shaders/glowed.wgsl, by the same numbers): lights among its leaves; its leaves' veins; its bark's cracks at
/// its foot; the ends of what hangs from it; its flowers and its fruit; a mushroom's gills and cap.
pub const LEAVES: u32 = 1;
pub const VEINS: u32 = 2;
pub const FOOT: u32 = 4;
pub const HANGS: u32 = 8;
pub const BLOOMS: u32 = 16;
pub const FLESH: u32 = 32;
/// How much of a plant's leaves each lights on the whole, as the shader has them near (`LEAVES`, `VEINS`, `HANGS`, `FLESH`): what its light on the ground goes by.
const LIT: [(u32, f64); 4] = [(LEAVES, 0.0035), (VEINS, 0.012), (HANGS, 0.01), (FLESH, 0.4)];
/// The same for its far pictures: its lights and its veins are drawn no thinner than a pixel, so that its model gives three times as much where its picture takes over
/// (draw/shaders/glowed_near.wgsl, the means its two come to). Told as `LIT` has it, far woods were that much darker past a line (ticket 237).
const AFAR: [(u32, f64); 4] = [(LEAVES, 0.012), (VEINS, 0.019), (HANGS, 0.01), (FLESH, 0.4)];

/// The hues, as light: yellow-green, green, blue-green, blue; then a strange world's alone, violet, red, amber.
const HUES: [[f64; 3]; 7] = [[0.55, 1.0, 0.1], [0.14, 1.0, 0.28], [0.06, 0.95, 0.72], [0.1, 0.42, 1.0], [0.48, 0.22, 1.0], [1.0, 0.16, 0.1], [1.0, 0.5, 0.08]];
/// The most a hue holds of one colour, once as bright as the others: what its eight bits count up to (the shader's `HUE_`).
pub const HUE: f64 = 2.7;
/// How far to one side of its world's hue a kind's is, of the way to the next.
const ASIDE: f64 = 0.3;

/// What glows of one kind: which parts, how bright the brightest points of it are, cd/m2, its light's colour (its luminance 1, or a little under where the eye sees that hue badly).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    pub parts: u32,
    pub cd: f64,
    pub hue: [f64; 3],
}
impl Glow {
    /// As the card has it (`Tree::u_shares`, its last two): the parts, how bright over the point; the hue, eight bits a colour.
    pub fn told(&self) -> [f32; 2] {
        let byte = |k: usize| ((self.hue[k] / HUE).clamp(0.0, 1.0) * 255.0).round() as u32;
        [(f64::from(self.parts) + self.cd.clamp(0.0, 0.99)) as f32, (byte(0) | byte(1) << 8 | byte(2) << 16) as f32]
    }
    /// How much of its leaves gives its light, on the whole.
    pub fn share(&self) -> f64 {
        self.of(&LIT)
    }
    fn of(&self, all: &[(u32, f64)]) -> f64 {
        all.iter().filter(|(part, _)| self.parts & part != 0).map(|l| l.1).sum()
    }
    /// How bright its leaves are of it on the whole, cd/m2 by colour, `blooms` of them its flowers and its fruit now.
    pub fn mean(&self, blooms: f64) -> [f64; 3] {
        self.bright(&LIT, blooms)
    }
    /// The same in its far pictures.
    pub fn mean_afar(&self, blooms: f64) -> [f64; 3] {
        self.bright(&AFAR, blooms)
    }
    fn bright(&self, all: &[(u32, f64)], blooms: f64) -> [f64; 3] {
        let much = self.of(all) + if self.parts & BLOOMS != 0 { 0.6 * blooms } else { 0.0 };
        self.hue.map(|c| c * self.cd * much.min(1.0))
    }
    /// As its far pictures have it (`Afar::u_glows`): its brightest points, cd/m2 by colour; how much of its leaves on the whole, one more where its foot glows.
    pub fn afar(&self) -> [f32; 4] {
        let c = self.hue.map(|c| (c * self.cd) as f32);
        [c[0], c[1], c[2], self.of(&AFAR) as f32 + if self.parts & FOOT != 0 { 1.0 } else { 0.0 }]
    }
}

/// Which sort of plant glows whatever the others do, on a world where some glow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Trees,
    Creeping,
    Small,
    Bushes,
    Mushrooms,
}
/// A world where something glows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glows {
    seed: u32,
    /// Where among the hues its own is; how much of what grows glows, 0 a kind or two, 1 most of it.
    pub at: f64,
    pub how: f64,
    pub first: Sort,
}

/// How wet and closed over a world's living land is, 0 to 1.
fn closed(on: &[Option<Q>]) -> f64 {
    let of = |q: Q| match q {
        Q::Jungle | Q::TemperateRainforest => Some(1.0),
        Q::EvergreenForest => Some(0.7),
        Q::Woods => Some(0.35),
        Q::Taiga => Some(0.25),
        Q::Tundra | Q::Meadows | Q::Steppe | Q::Savanna | Q::TussockMoor | Q::Mediterranean | Q::HeathAndMoor => Some(0.0),
        _ => None,
    };
    let (sum, many) = on.iter().flatten().filter_map(|q| of(*q)).fold((0.0, 0u32), |(s, n), v| (s + v, n + 1));
    if many == 0 { 0.0 } else { sum / f64::from(many) }
}

impl Glows {
    /// A world's, `minutes` its day's length, `locked` whether one side of it never sees its sun, `strange` whether its life is: none where nothing glows.
    pub fn of(map: &GlobeMap, seed: u32, (minutes, locked, strange): (f64, bool, bool)) -> Option<Glows> {
        if map.kit.no_plants > 0.5 {
            return None;
        }
        Glows::drawn(seed, closed(&covers_of(map)), smooth(35.0, 60.0, minutes).max(f64::from(u8::from(locked))), strange)
    }
    /// The same, how closed over its woods are, how long its nights and whether its life is strange known.
    pub fn drawn(seed: u32, closed: f64, night: f64, strange: bool) -> Option<Glows> {
        let mut r = Stream::new(seed, WORLD);
        let (does, how, hue, first) = (r.share(), r.share(), r.share(), r.share());
        if !strange && does >= 0.1 + 0.4 * closed + 0.15 * night {
            return None;
        }
        // (Greens the most often, blue seldom.)
        let at = if strange { 6.0 * hue } else { 0.3 + 2.7 * power(hue, 1.6) };
        let first = [(0.3, Sort::Trees), (0.6, Sort::Creeping), (0.78, Sort::Small), (0.9, Sort::Mushrooms)].iter().find(|s| first < s.0).map_or(Sort::Bushes, |s| s.1);
        Some(Glows { seed, at, how: if strange { 0.5 + 0.5 * how } else { power(how, 4.0) }, first })
    }
    /// One kind's, by its sort and its number in it: `likely` against the others, `sure` where its sort's first; `parts` by a draw of its own, `most` how bright it may be, cd/m2.
    fn kind(&self, (sort, nth): (Sort, u32), (likely, sure): (f64, bool), parts: impl Fn(f64) -> u32, most: f64) -> Option<Glow> {
        let mut r = Stream::new(self.seed ^ (sort as u32 * 64 + nth).wrapping_mul(0x9e37_79b1), KIND);
        let (does, which, bright, aside) = (r.share(), r.share(), r.share(), r.share());
        if !(sure && sort == self.first) && does >= (0.03 + 0.77 * self.how) * likely {
            return None;
        }
        let at = (self.at + ASIDE * (2.0 * aside - 1.0)).clamp(0.0, (HUES.len() - 1) as f64);
        let (k, t) = ((at as usize).min(HUES.len() - 2), at - at.floor().min((HUES.len() - 2) as f64));
        let c: [f64; 3] = core::array::from_fn(|i| HUES[k][i] + (HUES[k + 1][i] - HUES[k][i]) * t);
        // (As bright one as the other: a blue's or a red's luminance alone would have them far stronger than a green's.)
        let light = (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]).max(0.38);
        Some(Glow { parts: parts(which), cd: most * (0.5 + 0.5 * bright), hue: c.map(|c| c / light) })
    }
    /// A tree's, `main` whether its kind is the one its world has the most of: lights among its leaves, or its foot, or both; what hangs from it, where something does.
    pub fn tree(&self, kind: Kind, whole: &Whole, main: bool) -> Option<Glow> {
        let hung = whole.matter.climbers.iter().flat_map(|c| c.all.into_iter().flatten()).any(|c| matches!(c.form, Climbing::Beard | Climbing::Moss | Climbing::Cords));
        // (A dead one rots: its wood glows the likeliest of all; a cactus's flowers alone.)
        let (likely, only) = match kind {
            Kind::Snag => (1.5, Some(FOOT)),
            Kind::ColumnCactus => (0.5, Some(BLOOMS)),
            _ => (0.8, None),
        };
        let parts = |which: f64| only.unwrap_or(if which < 0.45 { LEAVES } else if which < 0.7 { FOOT } else { LEAVES | FOOT }) | if hung { HANGS } else { 0 };
        self.kind((Sort::Trees, kind as u32), (likely, main), parts, 0.85)
    }
    /// What creeps in its woods, up its gate and over its ground.
    pub fn creeping(&self) -> Option<Glow> {
        self.kind((Sort::Creeping, 0), (1.2, true), |_| VEINS, 0.85)
    }
    /// A small plant's, by its things' kind and its form: a flower's petals, a moss's tips, a fern's ribs.
    pub fn small(&self, kind: usize, form: Small) -> Option<Glow> {
        use Small::*;
        let parts = match form {
            Cup | Daisy | Globe | Thistle | Umbel | Spire | Bell | Cotton | Candles | Lily | Tulip | Coneflower | Marigold | Orchid | Wand | Froth | Torch => BLOOMS | VEINS,
            Lichen | Cushion | Moss | Hummock | Mops => LEAVES,
            Knees => FOOT,
            _ => VEINS,
        };
        self.kind((Sort::Small, kind as u32), (if matches!(form, Moss | Vase | Shuttlecock | Tongue | OakFern) { 1.2 } else { 0.7 }, form == Moss || form == Vase), |_| parts, 0.55)
    }
    /// A bush's: lights among its leaves, its flowers and its berries in their time.
    pub fn bush(&self, nth: usize) -> Option<Glow> {
        self.kind((Sort::Bushes, nth as u32), (0.7, nth == 0), |_| LEAVES | BLOOMS, 0.7)
    }
    /// A mushroom's.
    pub fn mushroom(&self, nth: usize) -> Option<Glow> {
        self.kind((Sort::Mushrooms, nth as u32), (1.4, true), |_| FLESH, 0.45)
    }
    /// What lies rotting: a stump, never a trunk the sea washed bare, nor earth.
    pub fn left(&self, form: Left) -> Option<Glow> {
        self.kind((Sort::Mushrooms, 32), (if form == Left::Stump { 1.3 } else { 0.0 }, form == Left::Stump), |_| FOOT, 0.45)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_worlds_have_no_plant_that_glows_and_wet_closed_ones_the_most() {
        let many = |closed, night| (0..4000).filter(|s| Glows::drawn(*s, closed, night, false).is_some()).count();
        let (dry, woods, jungle) = (many(0.0, 0.0), many(0.35, 0.2), many(1.0, 1.0));
        assert!((300..500).contains(&dry) && (900..1200).contains(&woods) && (2400..2800).contains(&jungle), "{dry} {woods} {jungle}");
        assert!((0..500).all(|s| Glows::drawn(s, 0.0, 0.0, true).is_some()));
    }
    #[test]
    fn a_world_where_some_glow_has_one_that_does_and_few_have_most() {
        let all: Vec<Glows> = (0..4000).filter_map(|s| Glows::drawn(s, 0.5, 0.5, false)).collect();
        let many = |g: &Glows| (0..8).filter(|n| g.bush(*n).is_some()).count() + (0..4).filter(|n| g.mushroom(*n).is_some()).count() + usize::from(g.creeping().is_some());
        let few = all.iter().filter(|g| many(g) <= 4).count();
        assert!(few * 2 > all.len() && all.iter().any(|g| many(g) >= 9), "{few} of {}", all.len());
        assert!(all.iter().filter(|g| g.first == Sort::Creeping).all(|g| g.creeping().is_some()));
    }
    #[test]
    fn a_plant_s_glow_is_told_whole_and_its_world_s_hue_kept() {
        for g in (0..400).filter_map(|s| Glows::drawn(s, 1.0, 1.0, s % 5 == 0)) {
            for of in [g.creeping(), g.mushroom(1), g.bush(0)].into_iter().flatten() {
                let [parts, hue] = of.told();
                assert_eq!(parts as u32, of.parts);
                assert!((f64::from(parts.fract()) - of.cd).abs() < 1e-4 && (0.1..0.9).contains(&of.cd));
                let c: [f64; 3] = core::array::from_fn(|k| f64::from((hue as u32 >> (8 * k)) & 255) / 255.0 * HUE);
                assert!(c.iter().zip(of.hue).all(|(a, b)| (a - b).abs() < 0.006), "{c:?} {:?}", of.hue);
                assert!(of.mean(1.0).iter().all(|m| *m < 0.8 * HUE));
                assert!((0..3).all(|k| of.mean_afar(0.2)[k] >= of.mean(0.2)[k]), "no darker afar");
            }
        }
    }
}
