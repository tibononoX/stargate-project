//! The woods round an eye, as its wet ground mirrors them (`crowns.wgsl` `woodsMirrored_`): near, the ground is read from its rings, which do not keep whose trees stand there.
use base::num::{V2, V4};

use crate::given::Frame;
use crate::map::covers::QuickBiome as Q;
use crate::numbers::covers::Cover;
use crate::sky::light::north_of;
use crate::worlds::Here;

/// The covers with crowns of their own, in the order of their tables (`crowns.wgsl` `crownShare`): the others' are the broad woods'.
const CROWNED: [Cover; 10] = [
    Cover::Map(Q::Taiga),
    Cover::Map(Q::Woods),
    Cover::Map(Q::Savanna),
    Cover::Map(Q::Jungle),
    Cover::Map(Q::EvergreenForest),
    Cover::Map(Q::Mediterranean),
    Cover::Map(Q::HeathAndMoor),
    Cover::Map(Q::TemperateRainforest),
    Cover::SwampForest,
    Cover::GreenRibbon,
];
/// The `k`th of them from beside, its broad leaves, its firs and its flowers together, as `crownsHere` has them from over: their light's mean.
fn crowns_beside(k: usize, north: f32, f: &Frame) -> [f32; 4] {
    // (The south's, then the north's: so much of the north's.)
    let mean = |a: V4<f32>, b: V4<f32>| [a.x + (b.x - a.x) * north, a.y + (b.y - a.y) * north, a.z + (b.z - a.z) * north, a.w + (b.w - a.w) * north];
    let of = |g: usize| mean(f.u_coverCrowns[(k * 2 + g) * 4 + 80], f.u_coverCrowns[(k * 2 + g) * 4]);
    let (leaves, firs, bloom) = (of(0), of(1), mean(f.u_coverBlooms[k + 10], f.u_coverBlooms[k]));
    let share = f.u_coverFirs[k].x;
    let light = |i: usize| (1.0 - share) * leaves[i] * leaves[i] + share * firs[i] * firs[i];
    let c = |i: usize| (light(i) + (bloom[i] * bloom[i] - light(i)) * bloom[3]).max(0.0).sqrt();
    [c(0), c(1), c(2), share]
}

/// How closed the crowns of a cover are over its ground, 0 to 1: a jungle's nearly all, none where no wood stands.
pub(super) fn closed(cover: Cover) -> f32 {
    (cover.wooded() * (1.0 - cover.open())) as f32
}

/// The crowns of the wood the eye is in, or was in last, seen from beside: their colour and how many are firs (`u_beside`); then how closed that
/// wood is where the eye is now, 0 in the open (`u_wooded`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Woods(Option<[f32; 4]>, f32);
impl Woods {
    /// From `here`'s cover and what each cover's crowns are now (`f`'s own, by its season); from one wood to the next by and by, in some seconds (`since`: s
    /// since the last). `high`: the ground there, over the gate's, m.
    pub fn give(&mut self, (here, high): (&Here, f64), since: f64, f: &mut Frame) {
        let by = (1.0 - (-since / 2.0).exp()) as f32;
        let closed = closed(here.cover);
        // (At once in its first frame, nothing having been told yet.)
        self.1 = if self.0.is_none() { closed } else { self.1 + (closed - self.1) * by };
        f.u_wooded = V2::new(self.1, high as f32);
        if here.cover.wooded() > 0.0 || self.0.is_none() {
            let k = CROWNED.iter().position(|c| *c == here.cover).unwrap_or(1);
            let to = crowns_beside(k, north_of(here.north) as f32, f);
            self.0 = Some(self.0.map_or(to, |was| core::array::from_fn(|i| was[i] + (to[i] - was[i]) * by)));
        }
        f.u_beside = self.0.unwrap_or_default().into();
    }
}

#[cfg(test)]
mod tests {
    use super::{CROWNED, Cover, Q, closed, crowns_beside};
    use crate::numbers::covers::COVERS;

    /// What shines sees trees round it in a wood alone, more of them the closer it is (`mirrored.wgsl` `woodsAbout_`).
    #[test]
    fn a_wood_is_closed_round_what_stands_in_it_and_open_land_is_not() {
        assert_eq!([Cover::Map(Q::Desert), Cover::Map(Q::Meadows), Cover::Map(Q::Ice)].map(closed), [0.0; 3]);
        assert!(closed(Cover::Map(Q::Jungle)) > closed(Cover::Map(Q::Woods)) && closed(Cover::Map(Q::Woods)) > closed(Cover::Map(Q::Savanna)));
    }

    /// The covers whose crowns wet ground mirrors, in the order the card has them in; a wood of firs is as dark as its firs, and the south has its own season.
    #[test]
    fn the_woods_beside_are_those_the_card_has() {
        let text = include_str!("../../rules/made/crowns.wgsl");
        for (k, cover) in CROWNED.iter().enumerate() {
            let at = COVERS.iter().position(|c| c == cover).expect("a cover");
            assert!(text.contains(&format!("case {k}: {{ return cw{at}_; }}")), "{cover:?}");
            assert!(cover.wooded() > 0.0, "{cover:?} has trees");
        }
        let mut f: Box<crate::given::Frame> = Box::new(base::bytemuck::Zeroable::zeroed());
        crate::sky::given::give_first_crowns(&mut f);
        let leaves = crowns_beside(0, 1.0, &f);
        f.u_coverFirs[0].x = 1.0;
        let firs = crowns_beside(0, 1.0, &f);
        assert!((0..3).all(|c| firs[c] < leaves[c]) && (leaves[3], firs[3]) == (0.0, 1.0), "{leaves:?}, {firs:?}");
        f.u_coverCrowns[84].x = 1.0;
        assert!(crowns_beside(0, 0.0, &f)[0] > 0.99 && crowns_beside(0, 1.0, &f) == firs, "the south's own");
    }
}
