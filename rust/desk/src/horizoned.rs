//! The event horizon of the gate one stands at, each frame: its picture drawn as today's renderer would (`sim::horizon::told`), then its sheet
//! told to the scene, while a wormhole is there.
use base::bytemuck;
use draw::bound::made;
use draw::scene::Scene;
use forms::gate::told::Footing;
use sim::horizon::HORIZON_DEFAULTS;
use sim::horizon::told::picture::{Step, Target};
use draw::horizon::Step as Drawn;
use sim::horizon::told::{HORIZON_RADIUS, Now, Room, Start, Way, clear_of, disc, prepare, sheet};
use sim::gate_light::glow::{DEFAULT_GLOW_COLOR, Glow};
use sim::vortex::behind::Vortex;
use sim::vortex::disc::{disc_at, glow_of};
use sim::vortex::{Passage, VORTEX_DEFAULTS};

use crate::card::Card;
use crate::gated::Seen;

/// The light its surface gives changes colour over so long, s: the rules tell its white in a few steps.
const TURNS: f64 = 0.2;

pub struct Horizoned {
    room: Room,
    /// The light its surface gives now: dark at first, white as it is, then its blue.
    glow: Option<Glow>,
    picture: Box<made::Horizon>,
    foam: Box<made::Foam>,
    smear: Box<made::Smear>,
    sheet: Box<made::Sheet>,
    /// The frames' own clock, ms: what its picture fades in and its water runs by, whatever the world's clock does (a picture's stands still).
    clock: f64,
    /// The ripples of what touched it.
    ripples: Vec<sim::horizon::Wave>,
    /// How its sheet was last bent (flat before any).
    pub bent: [f64; 3],
}
impl Default for Horizoned {
    fn default() -> Horizoned {
        // (Its water's clock begins at 0, where today's begins at a chance's moment; its light is not measured yet.)
        Horizoned { room: Room::new(Start { clock: 0.0, still: false, measure: false }), glow: None, picture: Box::new(bytemuck::Zeroable::zeroed()), foam: Box::new(bytemuck::Zeroable::zeroed()), smear: Box::new(bytemuck::Zeroable::zeroed()), sheet: Box::new(bytemuck::Zeroable::zeroed()), clock: 0.0, ripples: Vec::with_capacity(sim::horizon::MAX_WAVES + 1), bent: [0.0, 0.0, 1.0] }
    }
}
impl Horizoned {
    /// How high its middle is over the gate's ground, m.
    pub fn centre(&self) -> f64 {
        forms::gate::told::centre_for(Footing::Buried)
    }
    /// Touched there (its own frame: from its middle, in radii) at `now`, the world's clock's ms: a ripple, the oldest giving way.
    pub fn touch(&mut self, x: f64, y: f64, now: f64) {
        self.ripples.retain(|w| now - w.at < sim::horizon::WAVE_SECONDS * 1000.0);
        if self.ripples.len() >= sim::horizon::MAX_WAVES {
            self.ripples.remove(0);
        }
        self.ripples.push(sim::horizon::Wave { x, y, at: now, strong: None });
    }
    /// No ripple left on it; its last one begun so long ago, ms (a viewer's: `wading.rs`).
    pub(crate) fn calmed(&mut self) {
        self.ripples.clear();
    }
    pub(crate) fn touched_ago(&mut self, ms: f64) {
        self.ripples.iter_mut().last().into_iter().for_each(|w| w.at -= ms);
    }
    /// The light its surface gives, as far as it shows: its calm blue is the default look's, not measured as today's is (nor its flicker).
    pub fn glow(&self) -> Option<Glow> {
        self.glow.filter(|_| self.room.shown()).map(|g| Glow { level: g.level * self.room.alpha(), ..g })
    }
    /// Its light so long into its passage, `since` seconds after the last: of its own colour then, as strong as it is then.
    fn glows(&mut self, passage: Option<Passage>, beat: f64, since: f64) {
        self.glow = passage.map(|p| {
            let (to, level) = glow_of(&disc_at(p.kind, beat - p.at, &VORTEX_DEFAULTS), DEFAULT_GLOW_COLOR);
            let (from, k) = self.glow.map_or((to, 1.0), |g| (g.color, 1.0 - (-since / TURNS).exp()));
            Glow { color: core::array::from_fn(|c| from[c] + (to[c] - from[c]) * k), level }
        });
    }
    /// A frame at `beat`, the world's clock's ms, `since` seconds after the last: `wormhole`, the gate's passage and what shows of its opening (none: shut); `seen`: how the gate is
    /// seen, none out of the view. Not drawn of today's: the small copy its light is measured on.
    pub fn beat(&mut self, card: &Card, scene: &mut Scene, wormhole: Option<(Passage, Option<Vortex>)>, (beat, since): (f64, f64), seen: Option<&Seen>) {
        self.clock += since * 1000.0;
        let clock = self.clock;
        self.glows(wormhole.map(|w| w.0), beat, since);
        let now = Now { ms: beat, horizon: &HORIZON_DEFAULTS, look: &VORTEX_DEFAULTS, passage: wormhole.map(|w| w.0), vortex: wormhole.and_then(|w| w.1), ripples: &self.ripples, sea: false, footing: Footing::Buried, sheen: [0.0; 2] };
        let centre = now.centre();
        let across = seen.map_or(0.0, |s| 2.0 * HORIZON_RADIUS * s.px / f64::hypot(f64::hypot(s.eye[0], s.eye[1] - centre), s.eye[2]).max(0.1));
        let by = (&card.device, &card.queue);
        if now.drawn().is_some() && !scene.horizon_has() {
            let (corners, triangles) = sheet();
            if let Err(e) = scene.horizon_put(by, &corners, &triangles, 256) {
                println!("the event horizon: {e}");
                return;
            }
        }
        let (picture, foam, smear) = (&mut *self.picture, &mut *self.foam, &mut *self.smear);
        let surface = prepare(&mut self.room, &now, clock, across, &mut |laid, told| {
            if laid.target == Target::Meter || laid.target == Target::Phases || scene.horizon_sized(by, laid.size as u32).is_err() {
                return;
            }
            let step = match laid.step {
                Step::Surface => {
                    told.iter().for_each(|(name, v)| draw::horizon::put(picture, name, v));
                    Drawn::Surface(picture)
                }
                Step::Foam => {
                    told.iter().for_each(|(name, v)| draw::horizon::put_foam(foam, name, v));
                    Drawn::Foam(foam)
                }
                Step::Blur => {
                    told.iter().for_each(|(name, v)| draw::horizon::put_smear(smear, name, v));
                    Drawn::Smear(smear)
                }
                Step::Phase | Step::Meter => return,
            };
            scene.horizon_pictured(by, &step, (laid.target == Target::Aside, laid.cleared));
        });
        self.bent = surface.as_ref().map_or([0.0, 0.0, 1.0], |s| s.bent);
        let Some((surface, s)) = surface.zip(seen) else { return scene.horizon_told(&card.queue, None, false) };
        let (block, mut solid) = (&mut *self.sheet, false);
        disc(&mut self.room, &surface, (clear_of(&now, s.eye, centre), centre), Way::Whole, &mut |state, told| {
            solid |= state.colour == Some(false);
            for (name, v) in told {
                draw::horizon::put_sheet(block, name, v);
            }
        });
        scene.horizon_told(&card.queue, Some(block), solid);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::horizon::told::surface;
    use sim::vortex::Kind;

    #[test]
    fn all_it_is_told_has_its_place_in_its_blocks() {
        let mut room = Room::new(Start { clock: 0.0, still: false, measure: false });
        let passage = Passage { kind: Kind::Opening, at: 0.0 };
        let now = Now { ms: 60_000.0, horizon: &HORIZON_DEFAULTS, look: &VORTEX_DEFAULTS, passage: Some(passage), vortex: None, ripples: &[], sea: false, footing: Footing::Buried, sheen: [0.0; 2] };
        let (mut surfaces, mut lost) = (0, Vec::new());
        for frame in 0..3 {
            prepare(&mut room, &now, f64::from(frame) * 600.0, 300.0, &mut |laid, told| {
                if laid.step == Step::Surface {
                    surfaces += 1;
                    lost.extend(told.iter().map(|t| t.0).filter(|n| !made::Horizon::PARTS.iter().any(|p| p.name == *n)));
                }
            });
        }
        assert!(surfaces >= 3 && room.alpha() > 0.99, "a picture a frame, shown whole after a second: {surfaces}, {}", room.alpha());
        let s = surface(&room, &now, 1200.0).expect("its sheet, open");
        let mut draws = 0;
        disc(&mut room, &s, (0.0, now.centre()), Way::Whole, &mut |_, told| {
            draws += 1;
            lost.extend(told.iter().map(|t| t.0).filter(|n| !made::Sheet::PARTS.iter().any(|p| p.name == *n)));
        });
        assert!(draws >= 1, "its sheet is drawn");
        // (And through an opening: its foam over the surface, the picture smeared as it grows.)
        let (mut room, mut seen) = (Room::new(Start { clock: 0.0, still: false, measure: false }), [0; 2]);
        for frame in 0..80 {
            let ms = f64::from(frame) * 50.0;
            let now = Now { ms, ..now };
            prepare(&mut room, &now, ms, 300.0, &mut |laid, told| {
                let parts = match laid.step {
                    Step::Foam => made::Foam::PARTS,
                    Step::Blur => made::Smear::PARTS,
                    _ => return,
                };
                seen[usize::from(laid.step == Step::Blur)] += 1;
                lost.extend(told.iter().map(|t| t.0).filter(|n| !parts.iter().any(|p| p.name == *n)));
            });
        }
        // (No smear with the numbers the game runs by: its haze and its motion are too little to show.)
        assert!(seen[0] > 0, "its foam is drawn as it opens: {seen:?}");
        assert!(lost.is_empty(), "told, with no place in a block: {lost:?}");
    }

    /// What it lights is lit as it is itself: not before its water is there, whitest as it is all white, then its blue; no step in it that shows.
    #[test]
    fn its_light_is_of_its_colour_as_it_opens_and_shuts() {
        let blue = |g: Glow| g.color[2] / g.color[0];
        for (kind, long) in [(Kind::Opening, 9000.0), (Kind::Closing, 2900.0)] {
            let (mut h, mut was, mut most) = (Horizoned::default(), None::<Glow>, [f64::INFINITY, 0.0f64]);
            for k in 0..(long / 16.0) as u32 {
                h.glows(Some(Passage { kind, at: 0.0 }), f64::from(k) * 16.0, 0.016);
                let g = h.glow.expect("its light");
                if let Some(was) = was {
                    let step = (0..3).map(|c| (g.color[c] - was.color[c]).abs()).fold((g.level - was.level).abs(), f64::max);
                    assert!(step < 0.09, "{kind:?}, {k}: {was:?}, then {g:?}");
                }
                if k == 0 && kind == Kind::Opening {
                    assert!(g.level < 0.01, "no light before its water: {g:?}");
                }
                most = [most[0].min(blue(g)), most[1].max(g.level)];
                was = Some(g);
            }
            assert!(most[0] < 1.5 && most[1] > 1.3, "white, and at its brightest: {most:?}");
            let last = was.expect("its last");
            match kind {
                Kind::Opening => assert!(blue(last) > 2.7 && last.level == 1.0, "calm, its blue: {last:?}"),
                Kind::Closing => assert!(last.level < 0.1, "gone: {last:?}"),
            }
        }
    }

    #[test]
    fn its_ripples_are_four_at_most_and_last_three_seconds() {
        let mut h = Horizoned::default();
        (0..6).for_each(|k| h.touch(0.1 * f64::from(k), 0.0, 100.0 * f64::from(k)));
        assert_eq!((h.ripples.len(), h.ripples[0].x), (sim::horizon::MAX_WAVES, 0.2), "the oldest gave way");
        h.touch(0.0, 0.0, 3450.0);
        assert_eq!(h.ripples.iter().map(|w| w.at).collect::<Vec<_>>(), [500.0, 3450.0], "those of three seconds ago are gone");
    }
}
