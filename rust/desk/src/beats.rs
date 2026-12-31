//! The beats of a world flown over: carried on by whole beats of 1/120 s however long a frame was, each told what is asked in it (`sim::beat`),
//! from the window's keys through the binds, from a test's hands, or from a file kept before: on foot, flying a free eye, or sat in the
//! jumper. The same asks from the same place end at the same place.
use sim::aboard::groups;
use sim::beat::{Asked, Beats, LIGHTS, MODE, ENGINE, VIEW};
use sim::foot::{Input, Pace, STILL};
use sim::ship::Ask;
use sim::tracks::Track;

pub use crate::chased::{Chased, Far};
use crate::controls::{Held, Seen};
use crate::flown::{Flown, Hands};

/// A beat, s.
pub const BEAT: f64 = sim::beat::BEAT;
/// The beats it goes by, and what was asked in each, while it is kept.
#[derive(Default)]
pub struct Paced {
    beats: Beats,
    /// Where all was after the last two, for the frames drawn between them.
    pub(crate) between: crate::evenly::Between,
    kept: Option<Vec<Asked>>,
    /// The next frame's edges smoothed of nothing before it (`Smooth::begins`): a picture is to be taken, alike each time.
    pub(crate) begins: bool,
}
impl Paced {
    pub(crate) fn begins(&mut self, scene: &mut draw::scene::Scene) {
        if std::mem::take(&mut self.begins) {
            scene.smoothing().begins();
        }
    }
}
impl Flown {
    /// Carried on by a test's hands: flying a free eye as fast as it is high, or on foot (up a jump, down a crouch, faster a sprint).
    pub fn go(&mut self, h: &Hands, speed: f64, s: f64) {
        for _ in 0..self.paced.beats.due(s) {
            let a = Asked { go: h.go, fast: h.fast > 1.0, speed, walks: self.walks, yaw: self.at.yaw, pitch: self.at.pitch, foot: [h.go[0], -h.go[2]], pace: if h.fast > 1.0 { 2 } else { 1 }, jump: h.go[1] > 0.0, crouch: h.go[1] < 0.0, ..Asked::default() };
            self.step(&a);
        }
    }
    /// Carried on by what the window holds, through the binds; a free eye by its own hands.
    pub fn held(&mut self, held: &mut Held, h: &Hands, speed: f64, s: f64) {
        // (Taken through the gate's water by a viewer: none of one's own.)
        let beats = self.paced.beats.due(s);
        for _ in 0..if self.wading.is_some() { 0 } else { beats } {
            let ship = self.ship.as_ref().map(|p| p.flying.ship);
            let seen = Seen { walks: self.walks, seated: self.seated, pilots: self.pilots(), on: ship.is_some_and(|b| b.on), flies: ship.is_some_and(|b| b.flies), shows: self.hud_takes(), tabs: self.hud_tabs(), zooms: self.hud_zooms(), outside: self.chased.as_ref().and_then(Chased::orbit) };
            let mouse = core::mem::take(&mut held.mouse);
            let mut a = if self.is_out() { self.turned_freely(held, mouse, seen, (h, speed)) } else { self.controls.read(held, mouse, seen, &self.at, (h, speed), BEAT) };
            self.brought(&mut a, BEAT);
            let was = self.stands();
            self.step(&a);
            self.paced.between.last = Some((was, self.stands()));
        }
        self.paced.between.share = self.paced.beats.share();
    }
    /// What is asked kept from now on, beat by beat; and what was kept, as a file's bytes.
    pub fn keep(&mut self) {
        self.paced.kept = Some(Vec::new());
    }
    pub fn kept(&self) -> Vec<u8> {
        sim::beat::written(self.paced.kept.as_deref().unwrap_or(&[]))
    }
    /// Asks kept before played again, beat by beat: the same from the same place ends at the same place, to the bit.
    pub fn play(&mut self, bytes: &[u8]) {
        for a in sim::beat::read(bytes) {
            self.step(&a);
        }
    }
    /// One beat, as it is asked.
    pub fn step(&mut self, a: &Asked) {
        if let Some(kept) = &mut self.paced.kept {
            kept.push(*a);
        }
        // (In the wormhole, to the end of its flash, nothing is taken from the player: one stands as one is put, and steps out by oneself (the owner,
        // 2026-12-23: "the player is basically locked out"). The jumper left flying keeps its throttle.)
        let still = Asked { walks: self.walks, yaw: self.at.yaw, pitch: self.at.pitch, throttle: a.throttle, ..Asked::default() };
        // (Nor as one goes on in, all of one's body through the water, nor as one comes out of it: the owner, 2026-12-25.)
        let a = if self.trip.covers() || self.is_led() { &still } else { a };
        if a.walks != self.walks {
            self.timed(&"play: on foot or flying again", Self::walk);
        }
        self.over.follow(&mut self.at);
        let (chart, r) = (self.over.under.chart, self.over.radius());
        if let Some(ship) = &mut self.ship {
            ship.rechart(&chart, r);
            self.walking.goes_with(&crate::boarding::parked_of(&ship.flying.ship), 0.0);
        }
        let held = self.clock_held();
        self.timed(&"play: the ships that stand by", |f| f.berths_beat(held, BEAT));
        self.hull_lies();
        let moves = self.boards(a);
        self.powered();
        self.seats(a);
        self.left_flying();
        let sitting = self.boarding.as_ref().and_then(|b| b.sitting.as_ref());
        let (pilots, place, eye) = (self.pilots(), sitting.map_or_else(|| sim::seated::pilot_of(self.craft()), |s| s.place), sitting.and_then(|s| s.eye));
        // (Its world turns under it by real lengths, at any pace; none while its clock is held.)
        let (opens, fine) = (self.loading().is_some(), self.precise());
        if let (Some(ship), Some(squares)) = (&mut self.ship, self.made.squares()) {
            let ask = Ask { throttle: if ship.flying.ship.flies { a.throttle } else { a.fly[0] }, strafe: a.fly[1], lift: a.fly[2], yaw: a.fly[3], pitch: a.fly[4], roll: a.fly[5] };
            // (Left in flight mode, it holds the throttle it was set.)
            let alone = Ask { throttle: if ship.flying.ship.flies { a.throttle } else { 0.0 }, ..Ask::default() };
            (ship.motion, ship.flying.fine) = (self.motion, fine);
            // (With nobody at its controls, or bringing itself in, it keeps off the ground whatever the player has; but left standing still in the air, it stays there.)
            let goes = ship.flying.ship.flight().least > 0.0 || a.throttle > 0.0;
            (self.hud.avoids.of, ship.brings) = (ship.flying.ship.craft, self.hud.modes.arriving.bringing.has());
            ship.avoids = self.hud.avoids.on() || !pilots && goes || ship.brings;
            // (Put in the air as a run starts again, it stays there till the world round it is (`beat_hidden`), asleep: behind the loading screen no key of its is heard.)
            if ship.flying.ship.on && ship.flying.ship.flies {
                ship.flying.ship.asleep = opens;
            }
            let from = web_time::Instant::now();
            // (Between two gates it stands where it was taken, then where it comes out, till the tunnel's white is gone: one sees it come out.)
            if !self.trip.going() && !(ship.carried.is_some() && self.trip.covers()) {
                let (lands, asked) = ((squares, self.forest.crests()), (if pilots { ask } else { alone }, a.throttle));
                if opens { ship.beat_hidden(&mut self.over, lands, asked, held, BEAT) } else { ship.beat(&mut self.over, lands, asked, held, BEAT) }
            }
            self.parts.push((&"play: the jumper's flight", from, from.elapsed()));
            // (Whoever is aboard it with it.)
            self.walking.goes_with(&crate::boarding::parked_of(&ship.flying.ship), BEAT);
            if self.seated {
                // (The view key: from one's eyes or from outside it, as today's seated; pressed on the way, back.)
                let turns = a.does & VIEW != 0;
                if turns {
                    let c = self.chased.get_or_insert_with(|| Chased::begun());
                    c.back = !c.back;
                    c.left = if c.back { c.left } else { a.head };
                }
                if let Some(c) = self.chased.as_mut().filter(|c| c.back) {
                    // (His head as he left it, to as he has it now, soon.)
                    c.left = sim::views::homed(c.left, if turns { [0.0; 2] } else { a.head }, BEAT).0;
                }
                let (chart, r) = (self.over.under.chart, self.over.radius());
                self.at = match &mut self.chased {
                    Some(c) => {
                        let under = core::cell::RefCell::new(&mut self.over.under);
                        c.motion = self.motion;
                        let asks = crate::chased::Asks { far: self.outside_far.0, half: f64::from(self.wide.atan()), orbit: (!c.back && !turns && a.head != [0.0; 2]).then_some(a.head) };
                        let seat = ship.eye_from(&chart, r, c.left, (place, eye));
                        c.eye(ship, (&chart, r), |x, z| under.borrow_mut().floor(chart.way([x, z], r), squares).unwrap_or(f64::NEG_INFINITY), &asks, seat, BEAT)
                    }
                    None => ship.eye_from(&chart, r, a.head, (place, eye)),
                };
                self.chased = self.chased.take().filter(|c| !c.is_in());
                return;
            }
        }
        let turn = [a.yaw - self.at.yaw, a.pitch - self.at.pitch];
        if !self.walks && self.goes_freely(a, turn) {
            return;
        }
        (self.at.yaw, self.at.pitch) = (a.yaw, a.pitch);
        if self.walks {
            if !moves {
                // (Set down into its seat, one goes on with it as it flies.)
                self.at = self.walking.carried(&self.at, (&self.over.under.chart, self.over.radius())).unwrap_or(self.at);
                return self.sits_down(a.head);
            }
            return self.timed(&"play: on foot", |f| f.afoot(a));
        }
        self.goes_tied(a);
        self.over.follow(&mut self.at);
        if let Some(squares) = self.made.squares().filter(|_| self.posed.is_none())
            && let Some(ground) = self.over.under.bottom(self.at.up, squares, self.at.y - self.lowest)
        {
            // (On foot on it; flying never in it, but through its water down to its bed, but round what a viewer shows, from under it too.)
            self.at.y = self.at.y.max(ground + self.lowest);
        }
    }
    /// A part of a beat, timed for the developer's panel.
    fn timed<T>(&mut self, name: &'static &'static str, part: impl FnOnce(&mut Self) -> T) -> T {
        let from = web_time::Instant::now();
        let done = part(self);
        self.parts.push((name, from, from.elapsed()));
        done
    }
    /// Precision mode: in space alone, off again once out of it; not while it brings itself in.
    fn precise(&mut self) -> bool {
        self.hud.precise &= self.ship.as_ref().is_some_and(|s| s.flying.space.is_some());
        self.hud.precise && !self.hud.modes.arriving.bringing.has()
    }
    /// One's way aboard and off, then what its doors ask of its pods; whether one is moved by it.
    fn boards(&mut self, a: &Asked) -> bool {
        let moves = self.board(a, BEAT);
        self.doors_first();
        moves
    }
    /// Its power as its player has it, or by itself; its lights on their way to where they are set.
    fn powered(&mut self) {
        let whites = self.whites_asked();
        let (engine, set) = self.ship.as_mut().map_or((false, groups::Held::Auto), |s| {
            s.switches.beat(BEAT);
            s.switches.whites_to(whites, BEAT);
            (s.flying.ship.on, s.switches.set.power)
        });
        self.power = self.power.beat((self.pilots(), engine), set, BEAT);
    }
    /// Asked into flight with a door open that its pods, or its wings, would strike: that shuts first, and they wait for it.
    fn doors_first(&mut self) {
        let (Some(p), Some(b)) = (&mut self.ship, &mut self.boarding) else { return };
        let ship = &mut p.flying.ship;
        ship.held = !b.clears_pods();
        if ship.held && ship.flies {
            b.shuts();
        }
    }
    /// Its engine on, or off: from its pilot's seat or by hand.
    pub(crate) fn engine_other(&mut self) {
        let Some(ship) = &mut self.ship else { return };
        let b = &mut ship.flying.ship;
        *b = b.running(!b.on);
        // (Its power held off: the ship has it again, as its engine is asked for.)
        if b.on && ship.switches.set.power == groups::Held::Off {
            ship.switches.set.power = groups::Held::Auto;
            self.fleet.sets(ship.id, ship.switches.set);
        }
    }
    /// Left in flight mode by the last who was aboard, it comes back to hover where it is: no ship flies off for good with nobody in it.
    fn left_flying(&mut self) {
        let sits = self.seated || self.boarding.as_ref().is_some_and(|b| b.sitting.is_some());
        if !self.walks || sits || self.walking.is_aboard() || self.trip.going() || self.loading().is_some() {
            return;
        }
        if let Some(ship) = self.ship.as_mut().filter(|s| s.flying.ship.on && s.flying.ship.flies && !s.brings) {
            ship.flying.other_mode(false);
        }
    }
    /// What is done at its seat: its engine, its mode, its headlight (sitting down and standing up: `aboarding.rs`); on foot, the view key;
    /// what he carries, anywhere (`sim::kit`).
    fn seats(&mut self, a: &Asked) {
        if !self.flies_free() {
            self.freed.rests();
        }
        self.kit.asked(a.does);
        if a.does & VIEW != 0 && self.walks && !self.seated {
            self.walking.next_view();
        }
        let pilots = self.pilots();
        if a.does & ENGINE != 0 && pilots {
            self.engine_other();
        }
        let Some(ship) = self.ship.as_mut().filter(|_| pilots) else { return };
        let b = &mut ship.flying.ship;
        // (Its headlight switched while it is powered, its engine on or off; out with its power, on again with it if it was.)
        self.torch.head ^= a.does & LIGHTS != 0 && self.power.on;
        if a.does & MODE != 0 && b.on {
            ship.flying.other_mode(!a.itself);
            self.controls.throttle_set(ship.goes_on());
        }
    }
    /// Sat in the nearest jumper's pilot's seat, wherever one is: for what is tried without walking to it.
    pub fn sit(&mut self) {
        if let Some(id) = self.vessel(sim::craft::ALL[0]).map(|v| v.0.id) {
            self.takes(id);
        }
        self.seated = self.ship.is_some();
    }
    /// On foot: carried on over the land as it is drawn and what lies on it (`walking.rs`).
    pub(crate) fn afoot(&mut self, a: &Asked) {
        // (Between two gates nothing of one's own moves, but one is stood before the gate there once over its world, unseen: what is made round one is made there. Out of it, straight out through its water by oneself, whichever way one looks, till right outside.)
        if self.trip.going() && !self.trip.there() {
            return;
        }
        let a = &self.led_way(BEAT).map_or(*a, |foot| Asked { foot, pace: 0, ..*a });
        let Some(squares) = self.made.squares() else { return };
        let (place, feet) = (self.over.place().clone(), self.feet_by());
        let forest = (!self.bare).then_some(&*self.forest);
        // (The gate's own where the chart is its: its event horizon a wall till its wormhole is calm.)
        let wormhole = self.gated.as_ref().and_then(|g| g.dialled.as_ref()).and_then(|d| d.moves).and_then(|m| m.wormhole);
        let gate = self.by_gate().map(|_| wormhole.is_some_and(|w| !w.ready));
        self.walking.within = self.crossing.within;
        let asked = Input { x: a.foot[0], z: a.foot[1], pace: [Pace::Walk, Pace::Run, Pace::Sprint][usize::from(a.pace.min(2))], jump: a.jump, crouch: a.crouch, ..STILL };
        let ship = self.boarding.as_mut().zip(self.ship.as_ref()).map(|(b, s)| {
            let (now, chart, r) = (crate::boarding::parked_of(&s.flying.ship), self.over.under.chart, self.over.radius());
            self.walking.boards(b.floors(), &now, &mut self.at, (&chart, r));
            let [x, z] = chart.flat(self.at.up, r);
            let (stands, by) = self.walking.meets(&now, [x, self.at.y - self.walking.eyes(), z]);
            b.ground(stands, by)
        });
        let moored = self.berths.met(feet);
        self.walking.motion = self.motion;
        self.walking.map_open(a.map);
        self.walking.soft = self.controls.looks.soft;
        self.walking.hollows.lay(self.caved.laid_near(&self.over.under.chart, self.over.radius()));
        self.at = self.walking.step((&place, squares, &mut self.over.under), (forest, (ship, moored), gate), &self.at, &asked, BEAT);
        for print in std::mem::take(&mut self.walking.prints).into_iter().flatten() {
            let print = Track { at: self.when.time / 1000.0, lasts: self.lasts_there(print.way), ..print };
            self.tracks.of(place.mapped.facts.which).leave(print, place.globe.radius);
        }
    }
    /// On foot, or flying again from there.
    pub fn walk(&mut self) {
        if !self.walks && !self.has_ground() {
            return;
        }
        self.walks_again(!self.walks);
    }
    /// On foot or flying, as one was as the game was left: a ship out in space is a ground to one in it.
    pub(crate) fn walks_again(&mut self, walks: bool) {
        self.walks = walks;
        self.trip.stands();
        self.walking.anew();
    }
}
