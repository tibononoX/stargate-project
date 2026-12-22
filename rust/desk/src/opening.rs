//! A world opened in place (the Ascended Editor's Worlds, its phase A3; docs/ascended-editor-plan/02-the-program.md §3): as the gate's trip opens
//! one (`tripping.rs`), it is made ahead unseen, its sky, its land and its scene got ready on the jobs' threads, the world one is on drawn
//! meanwhile, and once it is ready it is gone over to (`Flown::over_to`): no frame waits. The eye is then at the game's start place over it,
//! flying, the jumper parked again by its gate. The game itself never asks for one.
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

#[derive(Default)]
pub struct Opening {
    /// The world asked for, and it, being made; where on it, as `--at` (latitude, longitude, degrees: its gate's world only).
    asked: Option<(Which, WorldId)>,
    on: Option<[f64; 2]>,
    ahead: Making,
    /// How many worlds were opened so.
    pub opened: u32,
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
        Ok(())
    }
    /// A world let go of, unless the sky holds it beside one's own (the same entry).
    fn let_go_unless_beside(&mut self, world: WorldId) {
        if !self.others.holds(world) {
            self.made.let_go(world);
        }
    }
}
