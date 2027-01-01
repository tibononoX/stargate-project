//! What a world's stones wear on the card (docs/plant-maker-plan/23-rocks-painted-better.md): the pictures asked of `draw::looks`, a layer each, what grows on them first,
//! then every look its kinds wear (`forms::rocks::looks`); and what each kind's rows are told of them (`stones.rs` `block_of`).
use draw::looks::Look;
use forms::pigment::mosses;
use forms::place::TreeWorld;
use forms::rocks::looks::{PAINTED, Picture, Worn, pictures};
use world::worlds::{Facts, Mapped};

/// What grows on them, whatever their rock: their lichens' common crust, the rarer one; their moss in mats, in tufts (draw/shaders/stones/grown.wgsl reads them there).
const LIFE: [((&str, &str), i32); 4] = [(("lichen", "a"), 0), (("lichen", "a"), 1), (("moss", "a"), 0), (("moss", "a"), 1)];
/// Then its trees' and its bushes' barks, in ridges, in plates, peeling, smooth, in strings (draw/shaders/bark.wgsl reads them there).
const BARKS: [(&str, &str); 5] = [("bark", "a"), ("bark", "b"), ("bark", "c"), ("bark", "d"), ("bark", "e")];
/// Then its leaves' insides: laddered, pleated, leathery, ribbed, crinkled (draw/shaders/inside_leaf.wgsl reads them there).
const LEAVES: [(&str, &str); 5] = [("leaf", "a"), ("leaf", "b"), ("leaf", "c"), ("leaf", "d"), ("leaf", "e")];
/// Then, on a world that may have caves, their own rock: cupped, broken, in thin beds, its floor, its grain from near (draw/shaders/cave_skin.wgsl reads them there).
const CAVE: [(&str, &str); 5] = [("cave", "a"), ("cave", "b"), ("cave", "c"), ("cave", "d"), ("cave", "e")];
const LETTERS: [&str; 3] = ["a", "b", "c"];

#[derive(Default)]
pub struct Dress {
    seed: u32,
    /// Its world's two mosses, in mats and in tufts, each colour in one number (`in_one`); whether anything grows there.
    pub mosses: [f64; 2],
    grows: bool,
    /// Whether caves are in its rock; whether what grows and their pictures are painted.
    hollow: bool,
    done: bool,
    /// Their pictures as last asked, in their layers' order after what grows; those painted.
    asked: Vec<Picture>,
    there: Vec<Picture>,
    /// What grows was asked already, on a world with no stone too.
    begun: bool,
}
impl Dress {
    pub fn of(f: &Facts) -> Dress {
        let mosses = mosses(f.seed, &TreeWorld::of(&f.env, &f.system, &f.body)).map(in_one);
        Dress { seed: f.seed, mosses, grows: f.body.habitability > 0.0, ..Dress::default() }
    }
    /// The same, told whether its world's rock is hollow.
    pub fn hollow(self, m: &Mapped) -> Dress {
        Dress { hollow: world::caves::hollow(m), ..self }
    }
    /// How many layers what grows takes; then how many before its rocks' own.
    fn first(&self) -> [usize; 2] {
        let life = if self.grows { LIFE.len() + BARKS.len() + LEAVES.len() } else { 0 };
        [life, life + if self.hollow { CAVE.len() } else { 0 }]
    }
    /// The first layer of a cave's own rock, once it is painted.
    pub fn cave(&self) -> Option<f32> {
        (self.hollow && self.done).then(|| self.first()[0] as f32)
    }
    /// Its world's two mosses once their pictures are painted; under 0 where nothing grows, and till then.
    pub fn grown(&self) -> [f64; 2] {
        if self.grows && self.done { self.mosses } else { [-1.0; 2] }
    }
    /// What is to be painted for these to wear (its world's own first, so that theirs stay in their layers whatever is shown beside them); none, where all of it is asked already.
    pub fn wear(&mut self, own: impl Iterator<Item = Worn>, shown: impl Iterator<Item = Worn>) -> Option<Vec<Look>> {
        let mut all = pictures(own);
        all.extend(pictures(shown).into_iter().filter(|p| !all.contains(p)).collect::<Vec<_>>());
        if all.iter().all(|p| self.asked.contains(p)) && (self.begun || !self.grows && !self.hollow) {
            return None;
        }
        self.begun = true;
        self.asked = all;
        let life = LIFE.into_iter().chain(BARKS.into_iter().chain(LEAVES).map(|by| (by, 0))).filter(|_| self.grows).map(|(by, face)| Look { by, face, seed: self.seed });
        let rocks = self.asked.iter().map(|p| Look { by: (PAINTED[p.rock].folder, LETTERS[p.look]), face: i32::from(p.worn), seed: self.seed.wrapping_add(p.look as u32) });
        let caves = CAVE.into_iter().filter(|_| self.hollow).map(|by| Look { by, face: 0, seed: self.seed });
        Some(life.chain(caves).chain(rocks).collect())
    }
    /// All those asked are painted.
    pub fn painted(&mut self) {
        self.there.clone_from(&self.asked);
        self.done = true;
    }
    /// What a kind is told of what it wears (draw/shaders/stones/faced.wgsl `faceOf_`, `rockOf_`): its picture's layer (none yet: under 0); its other one's, and how many of
    /// its stones wear that; how it is laid on it.
    pub fn row(&self, w: &Worn) -> [f64; 4] {
        let [_, first] = self.first();
        let layer = |p: Picture| self.there.iter().position(|o| *o == p).map_or(-1.0, |k| (first + k) as f64);
        let (own, rock) = (w.own, &PAINTED[w.own.rock]);
        // (A gneiss's two looks lie in layers of two kinds.)
        let beds = if rock.beds == 4 { 4 + own.look } else { rock.beds };
        let how = usize::from(own.worn) + 2 * usize::from(rock.lumps) + 4 * usize::from(rock.rind == own.look + 1) + 8 * beds;
        [layer(own), layer(w.other.map_or(own, |o| o.0)), w.other.map_or(0.0, |o| o.1), how as f64]
    }
}
/// A colour in one number the card reads whole, 8 bits a channel, red the lowest (draw/shaders/stones/grown.wgsl `unpacked_`).
fn in_one(c: [f64; 3]) -> f64 {
    c.iter().rev().fold(0.0, |n, v| n * 256.0 + (255.0 * v.clamp(0.0, 1.0)).round())
}

#[cfg(test)]
mod tests {
    use super::*;
    use forms::rocks::families::Family;
    use forms::rocks::kinds::{Place, Stone, Way};
    use world::worlds::Which;

    fn worn(seed: u32, f: Family, w: Way) -> Worn {
        Stone::of(seed, (f, w), &Place { mean: 10.0, half: 8.0, wets: 0.6, share: 0.2 }, (true, true)).wears
    }
    /// Each picture is painted once, what grows on them first; a kind is told its own only once they are; its world's stay where they are as others are shown.
    #[test]
    fn each_kind_is_told_its_pictures_once_they_are_painted() {
        let mut d = Dress { seed: 7, grows: true, ..Dress::default() };
        let own = [worn(7, Family::Foliated, Way::Fallen), worn(7, Family::Volcanic, Way::Field), worn(7, Family::Foliated, Way::Frost)];
        let looks = d.wear(own.iter().copied(), core::iter::empty()).expect("to be painted");
        assert_eq!(looks.len(), 14 + 3, "a slate's two, once, and a basalt's: {looks:?}");
        assert!(d.row(&own[0])[0] < 0.0 && d.wear(own.iter().copied(), core::iter::empty()).is_none());
        assert!(d.cave().is_none());
        d.painted();
        let before: Vec<[f64; 4]> = own.iter().map(|w| d.row(w)).collect();
        for (w, r) in own.iter().zip(&before) {
            let by = |layer: f64| (looks[layer as usize].by.0, looks[layer as usize].face);
            assert!(r[0] >= 14.0 && by(r[0]) == (PAINTED[w.own.rock].folder, i32::from(w.own.worn)));
            assert_eq!(r[2] > 0.0, w.other.is_some());
        }
        assert!(before[0][3] as usize == 8 * 3 && before[1][3] as usize & 4 == 4, "a slate in leaves, a weathered basalt with its rind: {before:?}");
        let more = d.wear(own.iter().copied(), [worn(7, Family::Gneiss, Way::River)].into_iter()).expect("one more");
        assert_eq!(more.len(), looks.len() + 1);
        assert!(d.wear(own.iter().copied(), core::iter::empty()).is_none(), "those no longer shown leave theirs");
        d.painted();
        assert_eq!(own.iter().map(|w| d.row(w)).collect::<Vec<_>>(), before);
    }
    /// A world's two mosses are its own, by its seed and its star, never neon nor black, a red star's less green than a yellow one's; each comes whole through one number.
    #[test]
    fn a_worlds_mosses_are_its_own() {
        let (mut all, mut red, mut yellow) = (Vec::new(), Vec::new(), Vec::new());
        for f in (1..240).chain([3000]).filter_map(|s| Facts::new(Which::gate(s))) {
            let told = Dress::of(&f).mosses;
            let c = told.map(|m| [m as i32 & 255, (m as i32 >> 8) & 255, m as i32 >> 16]);
            assert!(told.iter().all(|m| f64::from(*m as f32) == *m));
            let star = f.env.star.temperature;
            for m in c {
                assert!(m.iter().max().is_some_and(|v| (60..=170).contains(v)), "{} {m:?}", f.seed);
                let green = f64::from(m[1]) / f64::from(m.iter().sum::<i32>());
                if star < 3600.0 {
                    red.push(green);
                } else if star > 5000.0 {
                    yellow.push(green);
                }
            }
            all.push(c);
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
        assert!(red.len() > 20 && yellow.len() > 20 && mean(&red) < mean(&yellow) - 0.04, "{} {}, {} {}", red.len(), mean(&red), yellow.len(), mean(&yellow));
        let many = all.len();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), many, "two worlds with the same mosses");
    }
}
