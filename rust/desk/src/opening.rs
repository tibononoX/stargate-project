//! A world opened in place (the Ascended Editor's Worlds, its phase A3; docs/ascended-editor-plan/02-the-program.md §3): as the gate's trip opens
//! one (`tripping.rs`), it is made ahead unseen, its sky, its land and its scene got ready on the jobs' threads, the world one is on drawn
//! meanwhile, and once it is ready it is gone over to (`Flown::over_to`): no frame waits. The eye is then at the game's start place over it,
//! flying, the jumper parked again by its gate. The game itself never asks for one. How far it has come, step by step, then till its land, its
//! trees and its light are in round the eye (`Flown::loading`): the editor's loading screen (the owner, 2026-12-22: "make the viewport black
//! with a loading screen & progress bar until the scene is fully loaded").
use std::time::Duration;
use web_time::Instant;

use base::jobs::{Need, Pool};
use draw::scene::Scene;
use world::moment::{At, Chart};
use world::worlds::Which;

use crate::ahead::{Making, WorldId};
use crate::card::Card;
use crate::flown::Flown;
use crate::gated::Gated;
use crate::loading::{Forward, Haste, Loading, ROUND};

/// The one made ahead, among those its `Making` holds.
const ID: u32 = 0;
/// Where the eye is put over the world opened: the game's own start (`From::default`), on its gate's chart, east and south, m; how high, m;
/// round and down, degrees.
pub const START: [f64; 5] = [0.0, 12.0, 60.0, 0.0, 5.0];
/// What stands far off, as `Flown::waited` names it.
const FAR_TREES: &str = "its far trees' tiles";
/// Settled once nothing has waited for so many beats in a row; or, whatever still waits, after so long.
const QUIET: u32 = 30;
/// (A page's may be minutes: its shaders are compiled one after the other, its jobs done by the frame's own thread.)
const LONGEST: Duration = Duration::from_secs(if cfg!(target_arch = "wasm32") { 900 } else { 120 });

/// Gone over to a world: when, how many beats nothing waited, how far its loading screen says it has come.
struct Settling {
    which: Which,
    since: Instant,
    quiet: u32,
    shown: Forward,
    /// In a page, how far its shaders have come while they are still being made: nothing is drawn, nor made by the card, till they are in.
    shaders: Option<f64>,
    #[cfg(target_arch = "wasm32")]
    told: crate::web::Waits,
}

#[derive(Default)]
pub struct Opening {
    /// The world asked for, and it, being made; where on it, as `--at` (latitude, longitude, degrees: its gate's world only).
    asked: Option<(Which, WorldId)>,
    on: Option<[f64; 2]>,
    pub(crate) ahead: Making,
    /// How many worlds were opened so.
    pub opened: u32,
    settling: Option<Settling>,
    /// So many beats more that nobody watches (`Flown::hurry`).
    hurried: u8,
    /// Opened with none of its far trees waited for, those in the view neither: the copy one tries the game in by hand (the owner, 2027-01-01), not a
    /// player's, nor a driven one, whose pictures would lack them.
    pub(crate) far_after: bool,
}
/// What a loading screen and the wormhole are held by, of all that is waited for.
pub(crate) fn held<const N: usize>(mut waited: [(bool, &'static str, usize); N], far_after: bool) -> [(bool, &'static str, usize); N] {
    waited.iter_mut().filter(|w| far_after && w.1 == FAR_TREES).for_each(|w| w.0 = false);
    waited
}

impl Flown {
    /// The next beats are watched by nobody, a wait for all round the eye asked by an order: made as behind a loading screen, as much as is ready, all hands at work. Said again each frame.
    pub fn hurry(&mut self) {
        self.opening.hurried = 2;
    }
    /// Whether this beat is one of those.
    pub(crate) fn unwatched(&self) -> bool {
        self.opening.hurried > 0
    }
    /// Whether this beat makes what it lacks as fast as it can: one of those, or behind the loading screen.
    pub(crate) fn hurries(&self) -> bool {
        self.settles() || self.unwatched()
    }
    /// How far a world being made has come (`Flown::new`), told to the window a hidden run is seen in.
    pub(crate) fn making_told(card: &Card, which: Which, step: usize, within: f64) {
        crate::shown::loads(card, || crate::loading::shown_whole(Loading { which, step, within }));
    }
    /// A world asked to be opened in place, from the next beats on (the one asked before let go of); the eye at its start, or at `on` (latitude,
    /// longitude, degrees, as `--at`; its gate's world only). False: there is no room for it (the worlds held ahead, as a ship nears them, are
    /// as many as there may be: "busy"), or no such world to stand on.
    pub fn open(&mut self, which: Which, on: Option<[f64; 2]>, pool: &Pool) -> bool {
        if let Some((_, world)) = self.opening.asked.take() {
            self.let_go_unless_beside(world);
            self.opening.ahead.let_go(ID);
        }
        let Some(world) = self.made.ahead(which, pool) else {
            println!("{which:?}: no room to open it, or no ground");
            return false;
        };
        println!("opening {which:?} in place");
        self.made.waits_anew(pool);
        (self.opening.asked, self.opening.on) = (Some((which, world)), on.filter(|_| which == Which::gate(which.seed)));
        true
    }
    /// The world being opened, while it is.
    pub fn opening(&self) -> Option<Which> {
        self.opening.asked.map(|a| a.0)
    }
    /// How far a world opened has come: being made aside, then till what round the eye waits for has all been in for a moment (`QUIET`
    /// beats) or `LONGEST` has gone by. None: nothing is being opened.
    pub fn loading(&self) -> Option<Loading> {
        if let Some((which, world)) = self.opening.asked {
            let (step, within) = match self.opening.ahead.get(ID) {
                Some(a) => (3, a.scene.programs.come()),
                _ if self.made.placed(world).is_some() => (2, 0.0),
                _ => (usize::from(self.made.mapped(world)), 0.0),
            };
            return Some(Loading { which, step, within });
        }
        if let Some(which) = self.home.waits() {
            return Some(Loading { which, step: 0, within: 0.0 });
        }
        let s = self.opening.settling.as_ref()?;
        if let Some(within) = s.shaders {
            return Some(Loading { which: s.which, step: ROUND - 1, within });
        }
        Some(Loading { which: s.which, step: s.shown.step, within: s.shown.within })
    }
    /// Its world just made (opened anew rather than in place: `Flown::new`): what round the eye waits for told as a world opened in place's.
    pub fn settle_anew(&mut self, pool: &Pool) {
        pool.all_hands(true);
        self.opening.settling = Some(Settling {
            which: self.which(),
            since: Instant::now(),
            quiet: 0,
            shown: Forward::default(),
            shaders: None,
            #[cfg(target_arch = "wasm32")]
            told: Default::default(),
        });
    }
    /// How much of a step round the eye is made and how much of it waits: its land's pieces and pages, its trees and their tiles; its light, by what waits.
    fn come(&self, step: usize) -> (usize, usize) {
        match step {
            ROUND => self.over.land.come(),
            _ if step == ROUND + 1 => self.forest.come(),
            _ => (0, 1),
        }
    }
    /// How far a wait for all of it (`settled`) has come, told to the window a hidden run is seen in: its trees, then its land and what stands on it, then its light.
    pub(crate) fn waits_told(&self, card: &Card, come: &mut Forward) {
        crate::shown::loads(card, || {
            let growing = !self.whole;
            let left = self.waited().into_iter().filter(|w| w.0).map(|w| w.2).min();
            let first = if growing { Some(ROUND) } else { left.map(|k| if k > ROUND + 1 { k } else { ROUND + 1 }) };
            come.beat(first, |k| self.come([ROUND + 1, ROUND, ROUND + 2][k - ROUND]));
            crate::loading::shown_whole(Loading { which: self.which(), step: come.step, within: come.within })
        });
    }
    /// The same of a world opened in place there (`loading`).
    pub(crate) fn opening_told(&self, card: &Card) {
        if let Some(l) = self.loading() {
            crate::shown::loads(card, || crate::loading::shown(l));
        }
    }
    /// All that a world is waited for round the eye before it is ready, whoever waits (the loading screen, a picture, a trip): whether it is
    /// waited for now, what it is, which of the loading screen's steps (`STEPS`) it is of. The one rule of it.
    pub fn waited(&self) -> [(bool, &'static str, usize); 16] {
        let back = &self.over.back;
        [
            (!self.drawn, "its frame, not drawn", ROUND),
            (self.over.land.waiting() > 0, "its land's pieces", ROUND),
            (self.ringed.waits(), "its near ground, being made", ROUND),
            (self.over.land.afar.waits(), "its land baked for afar", ROUND),
            (self.over.shade.owes || self.over.air_shade.owes, "its land's shadow", ROUND),
            (!self.bare && self.forest.waits(), "its trees, growing", ROUND + 1),
            (!self.bare && self.creepers_wait(), "what creeps up its gate", ROUND + 1),
            (!self.bare && self.forest.waits_near(), "its near trees' and things' tiles", ROUND + 1),
            (!self.bare && self.forest.waits_afield(), FAR_TREES, ROUND + 1),
            (!self.bare && self.forest.waits_grass(), "its grass", ROUND + 1),
            (!self.bare && self.caved.waits(self.at.up), "its caves", ROUND + 1),
            (!self.bare && self.ships_unseen(), "its ships", ROUND + 1),
            (self.made.waits(), "its stars", ROUND + 2),
            (back.light.is_none(), "its light, read back", ROUND + 2),
            (back.read.is_none(), "what is seen, read back", ROUND + 2),
            (back.ground.is_none(), "its ground, read back", ROUND + 2),
        ]
    }
    /// A beat of what round the eye is waited for: settled once nothing waited for `QUIET` beats, or after `LONGEST`.
    fn settling(&mut self, pool: &Pool, scene: &Scene) {
        if !self.settles() {
            return;
        }
        if let Some(s) = &mut self.opening.settling {
            s.shaders = (cfg!(target_arch = "wasm32") && !self.drawn && scene.programs.waiting()).then(|| scene.programs.come());
            // (A page's shaders are compiled on the computer's threads too: one left to each, or it would have no room left, `Pool::in_a_page`.)
            if cfg!(target_arch = "wasm32") {
                pool.hands_but(scene.programs.making());
            }
        }
        let waits = held(self.waited(), self.opening.far_after);
        for (_, name, _) in waits.into_iter().filter(|w| w.0) {
            self.load.waits(name);
        }
        let first = waits.into_iter().filter(|w| w.0).map(|w| w.2).min();
        let come = [ROUND, ROUND + 1, ROUND + 2].map(|k| self.come(k));
        let after = self.forest.afield.later();
        let Some(s) = &mut self.opening.settling else { return };
        #[cfg(target_arch = "wasm32")]
        s.told.beat(&waits, &come);
        s.shown.beat(first, |k| come[k - ROUND]);
        s.quiet = if first.is_some() { 0 } else { s.quiet + 1 };
        if s.quiet >= QUIET || s.since.elapsed() > LONGEST {
            let still = if s.quiet >= QUIET { "" } else { ", some of it still waiting" };
            println!("{:?}: all of it in round the eye in {:.1} s{still}{after}", s.which, s.since.elapsed().as_secs_f64());
            println!("{}", self.load.told());
            self.load.over();
            #[cfg(target_arch = "wasm32")]
            crate::web::logged(&format!("all of it in round the eye in {:.1} s{still}\n{}", s.since.elapsed().as_secs_f64(), self.load.told()));
            self.opening.settling = None;
            pool.all_hands(false);
        }
    }
    /// Whether the view one has is waited for, behind a loading screen, under the wormhole on the world there or by an order: what stands far off that it
    /// cannot hold comes after (the owner, 2027-01-01: "let trees the player will see load, but the ones he can't see can load after loading").
    pub(crate) fn one_view(&self) -> bool {
        !self.whole && (self.hurries() || self.trip.there())
    }
    /// How its beats make what they lack: as much as is ready while a loading screen hides them.
    pub(crate) fn haste(&self) -> Haste {
        match (self.whole, self.hurries()) {
            (true, _) => Haste::Whole,
            (_, true) if !self.settles() => Haste::OneView,
            (_, true) => Haste::Hidden,
            _ => Haste::Played,
        }
    }
    /// Whether what is round the eye is still waited for.
    pub(crate) fn settles(&self) -> bool {
        self.opening.settling.is_some()
    }
    /// The world it is over now.
    pub fn which(&self) -> Which {
        self.over.place().mapped.facts.which
    }
    /// How many times it went over to another world, by ship, through the gate or opened in place: its scene is another one from each.
    pub fn switches(&self) -> u32 {
        self.others.gone
    }

    /// A beat of it: the world asked for got ready, then gone over to; the eye at its start, flying.
    pub(crate) fn opened(&mut self, card: &Card, pool: &Pool, scene: &mut Scene) -> Result<(), String> {
        self.settling(pool, scene);
        if self.unwatched() {
            self.opening.hurried -= 1;
            if !self.settles() {
                pool.all_hands(self.opening.hurried > 0);
            }
        }
        self.begins_again(pool, scene);
        let Some((which, mut world)) = self.opening.asked else { return Ok(()) };
        if self.made.never(world, pool) {
            self.not_opened(which, world);
            return Ok(());
        }
        // (Asked again each beat: a world of this system the sky holds beside is the same one, which it may let go of meanwhile.)
        if !self.opening.ahead.has(ID) {
            let Some(again) = self.made.ahead(which, pool) else { return Ok(()) };
            world = again;
            self.opening.asked = Some((which, world));
        }
        if let Some(place) = self.made.placed(world) {
            let detail = self.detail();
            self.opening.ahead.ask((ID, world), place, (detail, Need::UnderTheFeet), pool);
        }
        self.opening.ahead.beat(card, pool, (scene.size(), self.screen), &scene.trust, scene)?;
        let Some(mut ahead) = self.opening.ahead.take(ID) else { return Ok(()) };
        // (Its land's squares asked of the world's entry, made anew if the sky let go of it while its scene was made.)
        ahead.world = self.made.ahead(which, pool).ok_or("no room for the world opened")?;
        self.opening.asked = None;
        self.gated = None;
        // (One left in the air by nobody's flying is back by its gate; those that stand stay where they are.)
        self.ship = self.ship.take().filter(|p| p.flying.aloft.is_none() && p.flying.ship.touching);
        self.boarding = self.boarding.take().filter(|_| self.ship.is_some());
        self.boarding.iter_mut().for_each(|b| b.sitting = None);
        // (As through a gate: none of the worlds near the one left are kept.)
        self.over_to(card, pool, scene, ahead, None)?;
        self.gated = if which == Which::gate(which.seed) { Gated::of_seed(which.seed) } else { None };
        (self.seated, self.chased, self.walks) = (false, None, false);
        self.shipped.iter_mut().for_each(|s| s.free());
        self.stand(START);
        // (At a latitude and longitude, as `--at` puts the eye: the chart laid under it there.)
        let asked = crate::start::From { on: self.opening.on.take(), ..Default::default() };
        if let Some((way, [y, yaw, pitch])) = asked.on_map(which.seed) {
            self.at = At { up: self.over.place().globe.from_map(way), y, yaw, pitch, roll: 0.0 };
            self.over.follow(&mut self.at);
        }
        self.walking.anew();
        self.opening.opened += 1;
        if self.home.waits() == Some(which) {
            self.begun(pool, scene);
        } else {
            self.settle_anew(pool);
        }
        Ok(())
    }
    /// The world asked for cannot be made, its jobs fall: one stays on the world one is on, no loading screen left waiting for the other.
    fn not_opened(&mut self, which: Which, world: WorldId) {
        println!("{which:?} cannot be made: not opened");
        (self.opening.asked, self.opening.on) = (None, None);
        self.home.given_up();
        self.opening.ahead.let_go(ID);
        self.let_go_unless_beside(world);
    }
    /// A world let go of, unless the sky holds it beside one's own (the same entry).
    fn let_go_unless_beside(&mut self, world: WorldId) {
        if !self.others.holds(world) {
            self.made.let_go(world);
        }
    }
    /// The eye put on the gate's own chart: how far right of it and before it, how high, m; round and down, degrees.
    pub fn stand(&mut self, [x, z, high, yaw, pitch]: [f64; 5]) {
        self.at = At::on_chart(&Chart::default(), [x, z], high, yaw.to_radians(), pitch.to_radians(), self.over.radius());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A player's loading screen is held by the far trees its view may hold; the copy one tries the game in by hand, by all but them.
    #[test]
    fn a_copy_tried_by_hand_opens_without_its_far_trees_and_a_player_s_does_not() {
        let waits = [(true, FAR_TREES, ROUND + 1), (true, "its grass", ROUND + 1), (false, "its stars", ROUND + 2)];
        assert_eq!(held(waits, false), waits);
        assert_eq!(held(waits, true).map(|w| w.0), [false, true, false]);
    }
}
