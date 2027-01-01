//! The game begun again (the pause menu's Respawn; the owner, 2026-12-28: "Make sure the respawn button resets the whole game properly, including ships, your
//! current planet, all states etc"): the world a run begins on, whichever one is on, opened in place if it is another (`opening.rs`); on foot by its gate;
//! every ship back by its own, shut, off; the gates shut, nothing dialled; the HUD, the hands, the lamps and the clock as they begin; what crossed the ground
//! gone. The player's own stays: the settings, the bindings, the marks they made on the jumper's displays.
use base::jobs::Pool;
use draw::scene::Scene;
use world::worlds::Which;

use crate::card::Card;
use crate::flown::Flown;
use crate::start::From;
use crate::told::Told;

/// Where a run begins, whatever it was resumed at.
pub struct Home {
    which: Which,
    from: From,
    /// Asked for, and not gone to yet.
    asked: bool,
}
impl Home {
    pub(crate) fn new(which: Which, from: &From) -> Home {
        Home { which, from: from.clone(), asked: false }
    }
    /// That world cannot be made: no longer asked for.
    pub(crate) fn given_up(&mut self) {
        self.asked = false;
    }
    /// The world it is on, while one is still to go there.
    pub(crate) fn waits(&self) -> Option<Which> {
        self.asked.then_some(self.which)
    }
}

impl Flown {
    /// The game begun again, from the next frame on.
    pub fn respawn(&mut self) {
        self.home.asked = true;
    }
    /// The world and the moment the command line told, where another run's were taken in their place (`resume.rs`).
    pub fn home_as(&mut self, told: &Told) {
        self.opening.far_after = cfg!(feature = "watch") && told.drive.is_none();
        if let Some((which, from)) = &told.home {
            self.home = Home::new(*which, from);
        }
    }
    /// A beat of it, once asked for: all as it begins; then on the world a run begins on at once, or as soon as it is opened.
    pub(crate) fn begins_again(&mut self, pool: &Pool, scene: &mut Scene) {
        let home = self.home.which;
        if !self.home.asked || self.opening() == Some(home) {
            return;
        }
        self.forgets(scene);
        // (By this world's gate meanwhile, unseen: none of the worlds near a ship out in space is held from there, so that there is room for that one.)
        self.stands_at_start();
        if self.which() == home {
            self.begun(pool, scene);
        } else if self.made.ahead(home, pool).is_some() {
            self.walks = false;
            self.open(home, None, pool);
        }
    }
    /// On the world a run begins on: one stands there, all of it as it was then.
    pub(crate) fn begun(&mut self, pool: &Pool, scene: &mut Scene) {
        self.home.asked = false;
        // (Again: the ships by the gate of the world left were put there while this one was made.)
        self.forgets(scene);
        self.stands_at_start();
        self.settle_anew(pool);
    }
    /// Begun again at once on the world it is over, as `Flown::new` begins there told `from`; that world's trees and its land are kept, some 20 s to make: for the tests,
    /// which go from place to place on one world (`desk/tests/common/shared.rs`).
    pub fn begun_as(&mut self, from: &From, card: &Card, scene: &mut Scene) {
        self.home = Home::new(self.which(), from);
        // (Its gate dialled so long ago, as it is first seen again.)
        self.dialled = from.dialled;
        self.forgets(scene);
        self.walking.anew_as(from.who);
        // (By its gate first, its chart the gate's, as a run finds it.)
        self.stands_at_start();
        self.over.follow(&mut self.at);
        (self.start, self.walks, self.before_air, self.bare) = ((from.place, None), false, false, false);
        (self.at, self.landing) = crate::flown::first_eye(&mut self.over, from);
        self.look_from_high(true, card, scene);
    }
    /// All that one did, forgotten.
    fn forgets(&mut self, scene: &mut Scene) {
        // The ships: each by its own gate again, as they are first parked.
        (self.ship, self.boarding, self.seated, self.chased) = (None, None, false, None);
        self.berths.anew();
        self.fleet.forgets();
        self.power = Default::default();
        // The gates: no trip, nothing dialled.
        self.no_trip(scene);
        self.crossing = Default::default();
        if let Some(g) = &mut self.gated {
            g.anew();
        }
        // One's hands (nothing held, set nor turned on, the player's own bindings and speeds kept), lamps and HUD.
        let (was, c) = (std::mem::take(&mut self.controls), &mut self.controls);
        (c.binds, c.own, c.speed, c.looks, c.by_pad) = (was.binds, was.own, was.speed, was.looks, was.by_pad);
        self.hud.anew();
        (self.kit, self.torch.head, self.uses) = (Default::default(), false, false);
        self.outside_far = Default::default();
        // What was left on the ground.
        self.trail = Default::default();
        self.freed.rests();
        self.tracks.forgets();
        (self.shown, self.fade, self.marks) = (None, 0.0, Default::default());
        scene.ground_anew();
        // The clock and the weather.
        let from = &self.home.from;
        (self.when, self.pace) = crate::clocked::starts(from, &self.over.place().gate.env.day);
        crate::clocked::at_hour(&mut self.over, &mut self.when, from.hour);
        self.still = from.now.is_some();
        self.clouded.on = from.weather && !from.clear;
    }
}
