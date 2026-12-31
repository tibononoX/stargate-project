//! What a frame may have the card make of the land one comes to (ticket 258). Each kind had a most of its own and nothing held them together: coming down fast, some cards
//! drew 20 to 45 frames a second for seconds on end. What each kind takes on this very card is learned from the frames themselves (`draw::laps`); while all of it fits in a
//! frame beside what is drawn, every kind has its most, as ever: only a card that falls behind makes less of each a frame, all by the same share.
//! Nothing is told where the card tells no time, nor to a picture drawn with no window: all their most.
use draw::laps::{BAKED, PAGED, PIECES, SHADOWS, TILES};
use draw::scene::Scene;
use world::moment::Over;
use world::pieces::{afar, round, shade};

/// What a frame is to take, s, for a limit of 60 or more: nobody's land waits for the sake of a faster one.
const FRAME: f64 = 1.0 / 60.0;
/// What the land may take of a frame however long the rest of it is, ms: it comes all the same.
const LEAST: f64 = 5.0;
/// The kinds held, and the least of each a frame: pieces, pages, thousands of places baked for afar, tiles.
const KINDS: [(&str, f64); 4] = [(PIECES, 2.0), (PAGED, 1.0), (BAKED, 16.0), (TILES, 1.0)];
/// How much of a new frame's figure is taken in: a kind's cost; what the rest of a frame takes.
const LEARNS: [f64; 2] = [0.2, 0.1];
/// The shadows' part of what the land may take: drawn so far apart, in time, that they take no more of it.
const SHADES: f64 = 0.25;

/// The most of each kind in a frame, in the order of `KINDS`.
pub type Most = [f64; KINDS.len()];

#[derive(Default)]
pub struct Allowed {
    /// What one of each kind takes, ms; how many of it a frame made lately, by degrees less.
    each: Most,
    lately: Most,
    /// A drawing of the shadows, and all that is not the land's making, ms.
    shadows: f64,
    rest: f64,
    /// How many of the near ground's tiles were painted up to the last frame.
    tiles: usize,
}
impl Allowed {
    /// A frame's figures read: all that the card told it did, ms, and what of it made something, with how many (`Times::all`, `Times::made`).
    pub fn learns(&mut self, all: &[(&str, f64)], made: &[(&str, f64, f64)]) {
        let mut rest: f64 = all.iter().map(|a| a.1).sum();
        let into = |was: &mut f64, now: f64, by: f64| *was = if *was > 0.0 { *was + by * (now - *was) } else { now };
        for (k, (name, _)) in KINDS.iter().enumerate() {
            let now = made.iter().find(|m| m.0 == *name);
            let many = now.map_or(0.0, |m| m.2);
            self.lately[k] = many.max(0.9 * self.lately[k]);
            if let Some((_, ms, many)) = now {
                rest -= ms;
                into(&mut self.each[k], ms / many, LEARNS[0]);
            }
        }
        if let Some((_, ms, _)) = made.iter().find(|m| m.0 == SHADOWS) {
            rest -= ms;
            into(&mut self.shadows, *ms, LEARNS[0]);
        }
        into(&mut self.rest, rest.max(0.0), LEARNS[1]);
    }
    /// What a frame may have made, told to each that makes some; how many pieces. All their most where it `hurries`: a loading screen's takes as long as it needs.
    pub fn given(&self, o: &mut Over, scene: &mut Scene, hurries: bool) -> usize {
        let full = [draw::ground::MOST as f64, round::PAGING as f64, f64::from(afar::A_BEAT) / 1000.0, draw::rings::A_FRAME as f64];
        let [pieces, pages, far, tiles] = if hurries { full } else { self.most(full) };
        (o.land.paged_most, o.land.afar.reads) = (pages as usize, (far * 1000.0) as u32);
        o.shade.waits = self.shadow_waits(shade::WAITS[1]);
        scene.tiles_most(tiles as usize);
        if hurries { draw::ground::MOST_HURRIED } else { pieces as usize }
    }
    /// What a frame had made, `tiles` of the near ground painted so far, in the order a run's log tells it (`telemetry::land::KINDS`).
    pub fn counted(&mut self, o: &Over, tiles: usize) -> [f64; 5] {
        let painted = tiles.saturating_sub(std::mem::replace(&mut self.tiles, tiles));
        let far: u32 = o.land.afar.bakes.iter().map(|b| b.leaf.reads() / afar::SIDE * (b.rows[1] - b.rows[0])).sum();
        let shadow = [(o.shade.draws, o.shade.quarters.len()), (o.air_shade.draws, o.air_shade.quarters.len())].iter().map(|(draws, n)| if *draws { *n } else { 0 }).sum::<usize>();
        [o.land.making.len() as f64, o.land.paging.len() as f64, f64::from(far) / 1000.0, painted as f64, shadow as f64]
    }
    /// What the land's making may take of a frame, ms.
    fn room(&self) -> f64 {
        (FRAME * 1000.0 - self.rest).max(LEAST)
    }
    /// The most of each kind the next frame may make: `full`, where all of it at once fits in it; else by what was made lately, as many times that as fits.
    pub fn most(&self, full: Most) -> Most {
        let takes = |of: &Most| of.iter().zip(self.each).map(|(n, ms)| n * ms).sum::<f64>();
        if takes(&full) <= self.room() {
            return full;
        }
        let least: Most = core::array::from_fn(|k| KINDS[k].1.min(full[k]));
        let lately: Most = core::array::from_fn(|k| self.lately[k].clamp(least[k], full[k]));
        let share = self.room() / takes(&lately).max(1e-9);
        core::array::from_fn(|k| (lately[k] * share).floor().clamp(least[k], full[k]))
    }
    /// How long the land's shadow waits before it is drawn again as the eye goes on, s, `least` where the card keeps up.
    pub fn shadow_waits(&self, least: f64) -> f64 {
        if self.rest + self.shadows <= FRAME * 1000.0 { least } else { least.max(FRAME * self.shadows / (SHADES * self.room())) }
    }
}

impl crate::flown::Flown {
    /// How many of its land's pieces this frame may have made; the rest of what it may, told to each.
    pub(crate) fn land_may(&mut self, scene: &mut Scene) -> usize {
        let hurries = self.hurries();
        self.allowed.given(&mut self.over, scene, hurries)
    }
    /// What it had made of it, for the run's log; how many thousands of places it baked for afar.
    pub(crate) fn land_counted(&mut self, scene: &Scene) -> f64 {
        let made = self.allowed.counted(&self.over, scene.tiles_painted());
        self.land_made.frame(made);
        made[2]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: Most = [16.0, 4.0, 131.0, 4.0];
    /// Frames of a card that draws in `drawn` ms, where a piece takes `piece` ms and a page `page`, making all they may: the last one's length, ms, and what it made.
    fn flown(a: &mut Allowed, [drawn, piece, page]: [f64; 3], frames: usize) -> (f64, Most) {
        let mut last = (0.0, FULL);
        for _ in 0..frames {
            let most = a.most(FULL);
            let (pieces, pages) = (most[0] * piece, most[1] * page);
            a.learns(&[("colour", drawn), (PIECES, pieces), (PAGED, pages)], &[(PIECES, pieces, most[0]), (PAGED, pages, most[1])]);
            last = (drawn + pieces + pages, most);
        }
        last
    }

    #[test]
    fn a_card_that_keeps_up_makes_all_it_ever_did() {
        let mut a = Allowed::default();
        assert_eq!(a.most(FULL), FULL, "nothing is known yet");
        assert_eq!(flown(&mut a, [6.0, 0.2, 0.5], 60).1, FULL);
        assert_eq!(a.shadow_waits(0.03), 0.03);
    }
    #[test]
    fn one_that_falls_behind_makes_less_a_frame_and_never_none() {
        // (The ticket's: 10 ms of drawing in frames of 100.)
        let mut a = Allowed::default();
        let (took, most) = flown(&mut a, [10.0, 4.5, 4.5], 60);
        assert!(took < 25.0 && most[0] >= 2.0 && most[1] >= 1.0 && most[0] < 16.0, "{took} ms, {most:?}");
        // One whose drawing alone is late: the land comes all the same.
        let (took, most) = flown(&mut Allowed::default(), [22.0, 0.5, 1.0], 60);
        assert!(took < 22.0 + LEAST + 1.5 && most[0] >= 4.0, "{took} ms, {most:?}");
    }
    #[test]
    fn all_its_most_again_once_the_card_has_room() {
        let mut a = Allowed::default();
        assert_ne!(flown(&mut a, [22.0, 1.0, 1.0], 60).1, FULL);
        assert_eq!(flown(&mut a, [5.0, 0.2, 0.2], 120).1, FULL);
    }
    #[test]
    fn dear_shadows_are_drawn_less_often() {
        let mut a = Allowed::default();
        for _ in 0..40 {
            a.learns(&[("colour", 10.0), (SHADOWS, 12.0)], &[(SHADOWS, 12.0, 900.0)]);
        }
        let waits = a.shadow_waits(0.03);
        assert!((0.1..0.2).contains(&waits), "{waits}");
    }
}
