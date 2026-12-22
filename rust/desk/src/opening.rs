//! A world opened in place (the Ascended Editor's Worlds, its phase A3; docs/ascended-editor-plan/02-the-program.md §3): as the gate's trip opens
//! one (`tripping.rs`), it is made ahead unseen, its sky, its land and its scene got ready on the jobs' threads, the world one is on drawn
//! meanwhile, and once it is ready it is gone over to (`Flown::over_to`): no frame waits. The eye is then at the game's start place over it,
//! flying, the jumper parked again by its gate. The game itself never asks for one. How far it has come, step by step, then till its land, its
//! trees and its light are in round the eye (`Flown::loading`): the editor's loading screen (the owner, 2026-12-22: "make the viewport black
//! with a loading screen & progress bar until the scene is fully loaded").
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use draw::scene::Scene;
use world::moment::{At, Chart};
use world::worlds::Which;

use crate::ahead::{Making, WorldId};
use crate::card::Card;
use crate::flown::Flown;
use crate::gated::Gated;

/// The one made ahead, among those its `Making` holds.
const ID: u32 = 0;
/// Where the eye is put over the world opened: the game's own start (`From::default`), on its gate's chart, east and south, m; how high, m;
/// round and down, degrees.
pub const START: [f64; 5] = [0.0, 12.0, 60.0, 0.0, 5.0];
/// The steps of a world opened, as a loading screen says them (the owner, 2026-12-22: "more explicit like "Generating maps", "Compiling its
/// shaders""): made aside (its map, its gate's place, its sky and land, its programs), then gone over to, round the eye (its land, its trees,
/// its light read back).
pub const STEPS: [&str; 7] =
    ["Generating its maps", "Placing its gate", "Building its sky and its land", "Compiling its shaders", "Loading the land in view", "Growing its trees", "Measuring its light"];
/// The first step round the eye.
pub const ROUND: usize = 4;
/// Settled once nothing has waited for so many beats in a row; or, whatever still waits, after so long.
const QUIET: u32 = 30;
const LONGEST: Duration = Duration::from_secs(120);

/// How far a world opened has come: which world; the step it is at (`STEPS`, those before it done) and how far into it, 0 to 1, where that is
/// counted (its land's pieces), else 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loading {
    pub which: Which,
    pub step: usize,
    pub within: f64,
}
/// Gone over to a world: when, how many beats nothing waited, the most of its land's pieces that waited at once.
struct Settling {
    which: Which,
    since: Instant,
    quiet: u32,
    most: usize,
}

#[derive(Default)]
pub struct Opening {
    /// The world asked for, and it, being made; where on it, as `--at` (latitude, longitude, degrees: its gate's world only).
    asked: Option<(Which, WorldId)>,
    on: Option<[f64; 2]>,
    ahead: Making,
    /// How many worlds were opened so.
    pub opened: u32,
    settling: Option<Settling>,
}

impl Flown {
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
            let step = match () {
                _ if self.opening.ahead.get(ID).is_some() => 3,
                _ if self.made.placed(world).is_some() => 2,
                _ if self.made.mapped(world) => 1,
                _ => 0,
            };
            return Some(Loading { which, step, within: 0.0 });
        }
        let s = self.opening.settling.as_ref()?;
        let (step, within) = self.round_waits().map_or((STEPS.len() - 1, 1.0), |(k, left)| (k, if k == ROUND && s.most > 0 { 1.0 - left as f64 / s.most as f64 } else { 0.0 }));
        Some(Loading { which: s.which, step, within })
    }
    /// Its world just made (opened anew rather than in place: `Flown::new`): what round the eye waits for told as a world opened in place's.
    pub fn settle_anew(&mut self) {
        self.opening.settling = Some(Settling { which: self.which(), since: Instant::now(), quiet: 0, most: 0 });
    }
    /// What round the eye still waits, the first of its steps (`ROUND` on) and how many of its land's pieces wait; none: nothing.
    fn round_waits(&self) -> Option<(usize, usize)> {
        let land = self.over.land.waiting();
        let back = &self.over.back;
        if land > 0 || self.over.land.afar.waits() {
            Some((ROUND, land))
        } else if !self.bare && (self.forest.waits() || self.forest.waits_afield()) {
            Some((ROUND + 1, 0))
        } else if self.made.waits() || back.light.is_none() || back.read.is_none() || back.ground.is_none() {
            Some((ROUND + 2, 0))
        } else {
            None
        }
    }
    /// A beat of what round the eye is waited for: settled once nothing waited for `QUIET` beats, or after `LONGEST`.
    fn settling(&mut self) {
        let Some(waits) = self.opening.settling.as_ref().map(|_| self.round_waits()) else { return };
        let Some(s) = &mut self.opening.settling else { return };
        s.most = s.most.max(waits.map_or(0, |w| w.1));
        s.quiet = if waits.is_some() { 0 } else { s.quiet + 1 };
        if s.quiet >= QUIET || s.since.elapsed() > LONGEST {
            self.opening.settling = None;
        }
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
        self.settling();
        let Some((which, mut world)) = self.opening.asked else { return Ok(()) };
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
        self.opening.ahead.beat(card, pool, (scene.size(), self.screen), &self.trust)?;
        let Some(mut ahead) = self.opening.ahead.take(ID) else { return Ok(()) };
        // (Its land's squares asked of the world's entry, made anew if the sky let go of it while its scene was made.)
        ahead.world = self.made.ahead(which, pool).ok_or("no room for the world opened")?;
        self.opening.asked = None;
        self.gated = None;
        // (As through a gate: none of the worlds near the one left are kept.)
        self.over_to(card, pool, scene, ahead, None)?;
        self.gated = if which == Which::gate(which.seed) { Gated::of_seed(which.seed) } else { None };
        (self.seated, self.chased, self.walks) = (false, None, false);
        self.unboard();
        (self.ship, self.shipped) = (None, None);
        self.start = (START, None);
        let [x, z, high, yaw, pitch] = START;
        self.at = At::on_chart(&Chart::default(), [x, z], high, yaw.to_radians(), pitch.to_radians(), self.over.radius());
        // (At a latitude and longitude, as `--at` puts the eye: the chart laid under it there.)
        let asked = crate::start::From { on: self.opening.on.take(), ..Default::default() };
        if let Some((way, [y, yaw, pitch])) = asked.on_map(which.seed) {
            self.at = At { up: self.over.place().globe.from_map(way), y, yaw, pitch, roll: 0.0 };
            self.over.follow(&mut self.at);
        }
        self.walking.anew();
        self.opening.opened += 1;
        self.settle_anew();
        Ok(())
    }
    /// A world let go of, unless the sky holds it beside one's own (the same entry).
    fn let_go_unless_beside(&mut self, world: WorldId) {
        if !self.others.holds(world) {
            self.made.let_go(world);
        }
    }
}
