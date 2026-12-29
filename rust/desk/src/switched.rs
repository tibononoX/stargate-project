//! What the player sets of the ship flown, on its own screen (`displays/deck.rs`; rust/docs/systems/the-ships-own-screen.md): what was asked there done, and kept with that ship (`fleet.rs`);
//! what it shows, told. Its engine and its headlight go by their own keys (`beats.rs`), its doors by what opens them for one on foot (`boarding.rs`).
use sim::aboard::groups::{GROUPS, Held, Lit, times};

use draw::scene::Scene;
use forms::jumper::told::Look;

use crate::boarding::Boarding;
use crate::card::Card;
use crate::displays::deck::{Ask, Door, Now, map, parts};
use crate::flown::Flown;
use crate::hud_pictured::On;
use crate::piloting::Piloting;
use crate::shipped::{Shipped, number};

/// Left or right on all of its lights: so much more or less than the brightest of them.
const STEP: f64 = 0.1;

impl Flown {
    /// What was asked on its screen since the last frame; `called`, the displays' key: its power held off, that brings it back.
    pub(crate) fn switched(&mut self, called: bool) {
        let asks = self.hud.displays.deck.asks();
        let (Some(p), Some(aboard)) = (&mut self.ship, &mut self.boarding) else { return };
        let was = p.switches.set;
        if called && was.power == Held::Off {
            p.switches.set.power = Held::Auto;
        }
        let many = aboard.craft().spec().plan.groups.len();
        for a in asks.into_iter().flatten() {
            let s = &mut p.switches;
            match a {
                Ask::Power(to) => {
                    s.set.power = to;
                    if to == Held::Off {
                        p.flying.ship = p.flying.ship.running(false);
                    }
                }
                Ask::Engine => self.controls.presses |= sim::beat::ENGINE,
                Ask::Head => self.controls.presses |= sim::beat::LIGHTS,
                Ask::Dims(on) => s.set.dims = on,
                Ask::All(by) => {
                    let to = s.set.levels[..many].iter().copied().fold(0.0, f64::max) + STEP * f64::from(by);
                    (0..many).for_each(|k| s.level(k, to));
                }
                Ask::By(k, by) => s.level(k, s.set.levels[k] + STEP * f64::from(by)),
                Ask::To(k, to) => s.level(k, to),
                Ask::Turned(k) => s.turned(k),
                Ask::Door(k) => aboard.sends(k, &p.flying.ship),
            }
        }
        if p.switches.set != was {
            self.fleet.sets(p.id, p.switches.set);
        }
    }
    /// Its landing gear's key pressed so many times since the last frame.
    pub(crate) fn geared(&mut self, presses: usize) {
        if let Some(b) = self.boarding.as_mut().filter(|_| self.ship.is_some()) {
            (0..presses).for_each(|_| b.gear());
        }
    }
    /// Whether its power is held off: its HUD is dark, and the key that brings its displays brings it back.
    pub(crate) fn powered_off(&self) -> bool {
        self.pilots() && self.ship.as_ref().is_some_and(|p| p.switches.set.power == Held::Off)
    }
    /// Its inside seen from above told the scene, its picture as large as its screen has it while that is there: what of it is another is drawn first in the frame (`draw::cutaway`).
    pub(crate) fn deck_drawn(&mut self, card: &Card, scene: &mut Scene) -> Result<(), String> {
        let painter = &self.hud.painter;
        let unit = if painter.own > 0.0 { painter.own } else { painter.unit };
        let told = map::told(&self.hud.displays.deck, unit);
        scene.cutaway_sized(&card.device, told.as_ref().map(|t| t.1))?;
        self.hud.displays.deck.drawn = false;
        let (Some(p), Some((block, _))) = (&self.ship, told) else { return Ok(()) };
        let look = self.ship_look(&p.flying.ship, self.boarding.as_ref());
        if let (Some(look), Some(k)) = (look, self.shipped.iter().position(|s| s.who == Some(p.id))) {
            let deck = &mut self.hud.displays.deck;
            opened(&self.shipped[k], &look, &mut deck.opened);
            deck.drawn = scene.cutaway_told(&card.queue, k, &block, &deck.opened);
        }
        Ok(())
    }
    /// The ground under a hover told the scene, on it each ship by its own model as that is now, the one flown and those that stand by, whatever ship it is (the owner, 2026-12-29: "make sure
    /// for the ships too (make it "native" so it works for later ships too)").
    pub(crate) fn holo_drawn(&mut self, card: &Card, scene: &mut Scene) -> Result<(), String> {
        let (own, posed) = (self.ship.as_ref().map(|p| p.id), self.posed.and_then(|p| p.ship));
        let Some((pic, view)) = self.hud.modes.picturing() else { return Ok(()) };
        let here = self.ship.iter().map(|p| (p, self.boarding.as_ref())).chain(self.berths.all.iter().map(|b| (&b.pilot, b.boarding.as_ref())));
        for (p, inside) in here {
            let b = &p.flying.ship;
            let on = if Some(p.id) == own { Some(On::flown(&view)) } else { On::other(&view, b).filter(|_| b.touching) };
            let (Some(on), Some(k)) = (on, self.shipped.iter().position(|s| s.who == Some(p.id))) else { continue };
            let Some(look) = posed.or_else(|| inside.map(|g| g.look(b))) else { continue };
            outer(&self.shipped[k], &look, &mut |(mesh, at)| pic.part(&view, &on, ((k, mesh), at)));
        }
        scene.holo_sized(&card.device, pic.size)?;
        scene.holo_told((&card.device, &card.queue), &pic.block, &pic.told());
        Ok(())
    }
    /// It as its screen shows it.
    pub(crate) fn deck_now(&self, p: &Piloting) -> Now {
        let (b, plan) = (&p.flying.ship, &p.flying.ship.craft.spec().plan);
        let of = |f: &dyn Fn(&Boarding) -> [[f64; 2]; 2]| self.boarding.as_ref().map_or([[0.0; 2]; 2], f);
        let ([hatch, door], waits) = (of(&|g| g.goes()), self.boarding.as_ref().and_then(|g| g.waiting()));
        let way = |[at, to]: [f64; 2], k: usize| Door { at, to: to > 0.5, waits: waits == Some(k), empties: self.boarding.as_ref().map_or([false; _], |g| g.empties(k)) };
        let lit: Lit = self.boarding.as_ref().map_or([0.0; _], |g| times(g.lamps()[0], p.switches.levels()));
        let (seats, sat) = (b.craft.seats(), self.boarding.as_ref().and_then(|g| g.sitting.as_ref()).map_or(0, |s| s.place));
        let you = seats.get(sat).or(seats.first()).map_or([0.0; 2], |s| [s.hips[0], s.hips[2]]);
        Now {
            plan,
            set: p.switches.set,
            levels: times(plan.left(lit, self.outside(), self.ship_flown(self.boarding.as_ref())), plan.without([1.0; GROUPS], p.switches.taken()).map(f64::sqrt)),
            power: self.power.on,
            engine: b.on,
            head: self.torch.head && self.power.on,
            aloft: !b.touching,
            doors: [way(hatch, 0), way(door, 1)],
            warns: self.boarding.as_ref().and_then(|g| g.warns()),
            gear: self.boarding.as_ref().and_then(|g| g.gear_goes()),
            you,
            airs: self.boarding.as_ref().map_or_else(Default::default, |g| g.airs),
        }
    }
}
/// What of a ship as it is drawn now its inside is seen from above by (`draw::cutaway`), its parts where that look has them, put in that list; none, where none of it is on the card yet.
fn opened(of: &Shipped, look: &Look, list: &mut Vec<draw::cutaway::Drawn>) {
    list.clear();
    let Some((level, ship)) = of.on_card(false) else { return };
    parts::parts(ship, look, &mut |part, what, at| list.push(draw::cutaway::Drawn { mesh: number(level, part), what, at }));
}
/// What of it is seen from outside, by its own model as it is now: each part's mesh on the card and where it is in the ship's frame, at the least level there is; none on the card yet, none.
fn outer(of: &Shipped, look: &Look, each: &mut dyn FnMut((usize, [f32; 16]))) {
    let Some((level, ship)) = of.on_card(true) else { return };
    parts::outer(ship, look, &of.pods(look.pods), &mut |part, at| each((number(level, part), at)));
}
