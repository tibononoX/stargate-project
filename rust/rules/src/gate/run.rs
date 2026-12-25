use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use base::sums::round;

use super::{Audience, Cue, CueName, Deadline, Direction, GateEvent, GatePhase, GateState, GateWorld, IgnoreReason, IrisState, Outcome, RingMotion, StepContext, StepResult};
use super::{HOME, earliest_deadline, is_at_rest, resting_gate, ring_angle_at};
use crate::address::{ADDRESS_LENGTH, DialMode, PlanetInfo, glyph_letters, match_destinations};
use crate::glyphs::{DEGREES_PER_SLOT, GlyphId, glyph_by_id, is_on_dhd};
use crate::ring::{GateSymbols, ring_angle_of};

/// Past this, what is due is left: no gates' clocks have so many.
const MOST_TRANSITIONS: usize = 10_000;

const fn ignored(reason: IgnoreReason) -> Outcome {
    Outcome::Ignored { reason }
}

/// A step as it is made. Every gate that is edited is told as changed.
pub struct Run<'a> {
    ctx: &'a StepContext<'a>,
    gates: BTreeMap<u32, GateState>,
    changed: BTreeSet<u32>,
    cues: Vec<Cue>,
    /// When things happen: a deadline, as what is due is played; else the step's own moment.
    now: f64,
}

impl<'a> Run<'a> {
    pub fn new(world: &GateWorld, ctx: &'a StepContext<'a>) -> Run<'a> {
        Run { ctx, gates: world.gates.clone(), changed: BTreeSet::new(), cues: Vec::new(), now: ctx.now }
    }
    pub fn result(self, outcome: Outcome) -> StepResult {
        let Run { ctx, gates, changed, cues, .. } = self;
        let busy = |(id, g): &(u32, GateState)| ctx.planets.contains_key(id) && !is_at_rest(g, ctx.now);
        StepResult { world: GateWorld { gates: gates.into_iter().filter(busy).collect() }, cues, changed: changed.into_iter().collect(), outcome }
    }

    fn planet(&self, id: u32) -> Option<&'a PlanetInfo> {
        self.ctx.planets.get(&id)
    }
    fn earths(&self, id: u32) -> bool {
        self.planet(id).is_some_and(|p| p.dial_mode == DialMode::Earth)
    }
    fn nowhere(&self, id: u32) -> bool {
        self.planet(id).is_some_and(|p| p.leads_nowhere)
    }
    fn read(&self, id: u32) -> Option<GateState> {
        self.gates.get(&id).cloned().or_else(|| self.planet(id).map(resting_gate))
    }
    fn edit(&mut self, id: u32, f: impl FnOnce(&mut GateState)) {
        let g = match self.gates.entry(id) {
            Entry::Occupied(at) => at.into_mut(),
            Entry::Vacant(at) => match self.ctx.planets.get(&id) {
                Some(planet) => at.insert(resting_gate(planet)),
                None => return,
            },
        };
        self.changed.insert(id);
        f(g);
    }
    fn cue(&mut self, planet_id: u32, name: CueName, after: f64) {
        self.cues.push(Cue { planet_id, name, at: self.now + after, n: None, audience: Audience::Planet });
    }
    fn chevron_cue(&mut self, planet_id: u32, name: CueName, n: usize) {
        self.cues.push(Cue { planet_id, name, at: self.now, n: Some(n), audience: Audience::Planet });
    }
    fn actor_cue(&mut self, planet_id: u32, name: CueName, after: f64) {
        self.cues.push(Cue { planet_id, name, at: self.now + after, n: None, audience: Audience::Actor });
    }
    fn set_phase(&mut self, id: u32, phase: GatePhase, lasts: Option<f64>) {
        let now = self.now;
        self.edit(id, |g| (g.phase, g.since, g.until) = (phase, now, lasts.map(|ms| now + ms)));
    }

    pub fn advance(&mut self) {
        for _ in 0..MOST_TRANSITIONS {
            let all = self.gates.iter().filter_map(|(id, g)| earliest_deadline(g).map(|(at, kind)| (*id, at, kind)));
            let due = all.filter(|d| d.1 <= self.ctx.now).min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((id, at, kind)) = due else { break };
            self.now = at;
            self.fire(id, kind);
        }
        self.now = self.ctx.now;
    }
    fn fire(&mut self, id: u32, kind: Deadline) {
        match kind {
            Deadline::Lit => {
                self.edit(id, |g| g.lit_at = None);
                self.light_chevron(id);
            }
            Deadline::Iris => self.edit(id, |g| g.iris = g.iris.map(|i| IrisState { moving_until: None, ..i })),
            Deadline::Until => {
                self.edit(id, |g| g.until = None);
                self.end_of_step(id);
            }
            Deadline::Auto => {
                self.edit(id, |g| g.auto_at = None);
                self.auto_next(id);
            }
            Deadline::Timeout => {
                self.edit(id, |g| g.timeout_at = None);
                self.timed_out(id);
            }
        }
    }
    fn end_of_step(&mut self, id: u32) {
        let Some(g) = self.read(id) else { return };
        let (now, t) = (self.now, self.ctx.timings);
        let outbound = g.direction == Some(Direction::Outbound);
        match g.phase {
            GatePhase::Encoding => {
                self.set_phase(id, GatePhase::Dialing, None);
                if g.aborting {
                    self.fail(id);
                } else if g.auto && g.dialed.len() < g.queued.len() {
                    self.edit(id, |g| g.auto_at = Some(now + t.auto_dial_next));
                }
            }
            GatePhase::Locking => self.check_lock(id),
            GatePhase::Sealing => {
                self.set_phase(id, GatePhase::Locked, None);
                self.edit(id, |g| g.timeout_at = Some(now + t.locked_timeout));
                // (Earth's way opens by itself.)
                if outbound && self.earths(id) {
                    self.open_link(id);
                }
            }
            GatePhase::Opening => {
                self.set_phase(id, GatePhase::Open, None);
                if outbound {
                    let lasts = if self.nowhere(id) { t.nowhere_max } else { t.wormhole_max };
                    self.edit(id, |g| g.timeout_at = Some(now + lasts));
                }
            }
            GatePhase::Closing | GatePhase::Failing => self.start_reset(id),
            GatePhase::Resetting => self.set_phase(id, GatePhase::Idle, None),
            // (Refused, its sound over: the red button answers again.)
            _ => {}
        }
    }
    fn timed_out(&mut self, id: u32) {
        let Some(g) = self.read(id) else { return };
        match g.phase {
            GatePhase::Dialing | GatePhase::Encoding | GatePhase::Locking | GatePhase::Failed if g.direction == Some(Direction::Outbound) => self.fail(id),
            GatePhase::Locked => self.for_link(id, Run::fail),
            GatePhase::Open => self.for_link(id, Run::close),
            _ => {}
        }
    }

    pub fn apply(&mut self, event: &GateEvent) -> Outcome {
        let id = match event {
            GateEvent::Tick => return Outcome::Done,
            GateEvent::PressGlyph { planet_id, .. }
            | GateEvent::QueueGlyphs { planet_id, .. }
            | GateEvent::PressActivate { planet_id, .. }
            | GateEvent::ToggleIris { planet_id }
            | GateEvent::EnterWormhole { planet_id, .. } => *planet_id,
        };
        let (Some(current), Some(planet)) = (self.read(id), self.planet(id)) else { return ignored(IgnoreReason::UnknownPlanet) };
        match event {
            GateEvent::Tick => Outcome::Done,
            GateEvent::PressGlyph { glyph, .. } => self.press_glyph(&current, planet, *glyph),
            GateEvent::QueueGlyphs { glyphs, .. } => self.queue_glyphs(&current, planet, glyphs),
            GateEvent::PressActivate { can_close_inbound, .. } => self.press_activate(&current, *can_close_inbound),
            GateEvent::ToggleIris { .. } => self.toggle_iris(&current),
            GateEvent::EnterWormhole { vortex: true, .. } => self.caught_in_vortex(&current),
            GateEvent::EnterWormhole { behind, .. } => self.enter_wormhole(&current, *behind),
        }
    }

    fn press_glyph(&mut self, current: &GateState, planet: &PlanetInfo, glyph: GlyphId) -> Outcome {
        let Some(it) = glyph_by_id(glyph) else { return ignored(IgnoreReason::UnknownGlyph) };
        if !is_on_dhd(it, planet.poo) {
            return ignored(IgnoreReason::NotOnDhd);
        }
        if planet.dial_mode == DialMode::Earth {
            let glyphs: Vec<GlyphId> = current.queued.iter().copied().chain([glyph]).collect();
            return self.queue_glyphs(current, planet, &glyphs);
        }
        let shown = previewed(current);
        if !shown && !matches!(current.phase, GatePhase::Idle | GatePhase::Dialing) {
            return ignored(IgnoreReason::Busy);
        }
        if !shown && current.dialed.contains(&glyph) {
            return ignored(IgnoreReason::RepeatedGlyph);
        }
        if shown {
            // (Our own dialling wins over another's that has not locked.)
            self.edit(current.planet_id, |g| (g.direction, g.peer, g.chevrons) = (None, None, 0));
        }
        self.dial(current.planet_id, glyph);
        Outcome::Done
    }
    fn queue_glyphs(&mut self, current: &GateState, planet: &PlanetInfo, glyphs: &[GlyphId]) -> Outcome {
        if planet.dial_mode != DialMode::Earth {
            return ignored(IgnoreReason::NotEarth);
        }
        if !(current.phase == GatePhase::Idle || previewed(current)) || current.auto {
            return ignored(IgnoreReason::Busy);
        }
        if glyphs.len() > ADDRESS_LENGTH + 1 {
            return ignored(IgnoreReason::QueueFull);
        }
        for id in glyphs {
            match glyph_by_id(*id) {
                None => return ignored(IgnoreReason::UnknownGlyph),
                Some(g) if !is_on_dhd(g, planet.poo) => return ignored(IgnoreReason::NotOnDhd),
                _ => {}
            }
        }
        if glyphs.iter().collect::<BTreeSet<_>>().len() != glyphs.len() {
            return ignored(IgnoreReason::RepeatedGlyph);
        }
        self.edit(current.planet_id, |g| g.queued = glyphs.to_vec());
        Outcome::Done
    }
    fn start_auto(&mut self, id: u32) {
        let (now, t) = (self.now, self.ctx.timings);
        self.edit(id, |g| {
            if g.direction == Some(Direction::Inbound) {
                (g.peer, g.chevrons) = (None, 0);
            }
            (g.direction, g.auto, g.aborting) = (Some(Direction::Outbound), true, false);
            g.dialed.clear();
            (g.auto_at, g.timeout_at) = (Some(now + t.auto_dial_first), Some(now + t.idle_dial_timeout));
        });
        self.set_phase(id, GatePhase::Dialing, None);
        self.cue(id, CueName::StartAutoDial, 0.0);
    }
    fn auto_next(&mut self, id: u32) {
        let Some(g) = self.read(id) else { return };
        let next = g.queued.get(g.dialed.len()).filter(|_| g.auto && !g.aborting && g.phase == GatePhase::Dialing && g.direction == Some(Direction::Outbound));
        if let Some(next) = next {
            self.dial(id, *next);
        }
    }

    fn dial(&mut self, id: u32, glyph: GlyphId) {
        let (now, t) = (self.now, self.ctx.timings);
        let mut n = 0;
        self.edit(id, |g| {
            g.direction = Some(Direction::Outbound);
            g.dialed.push(glyph);
            g.timeout_at = Some(now + t.idle_dial_timeout);
            n = g.dialed.len();
        });
        let last = n > ADDRESS_LENGTH;
        if !self.earths(id) {
            self.chevron_cue(id, CueName::DhdInput, n);
            if last {
                return self.check_lock(id);
            }
            self.set_phase(id, GatePhase::Encoding, Some(t.dhd_encode));
            return self.edit(id, |g| g.lit_at = Some(now + t.dhd_encode));
        }
        // (Where it is on this gate's ring: its own order, by its address, today's `ringAngleOf`.)
        let at = self.planet(id).map_or(0.0, |p| ring_angle_of(GateSymbols { address: &p.address, poo: p.poo }, glyph));
        let roll = self.roll_to(id, at);
        if last {
            return self.set_phase(id, GatePhase::Locking, Some(roll));
        }
        let e = t.earth_encode;
        self.cue(id, CueName::EarthChev, 0f64.max(roll - e.sound_before_roll_end));
        self.set_phase(id, GatePhase::Encoding, Some(roll + e.done_after_roll));
        self.edit(id, |g| g.lit_at = Some(now + roll + e.lit_after_roll));
    }

    fn press_activate(&mut self, current: &GateState, can_close_inbound: bool) -> Outcome {
        let id = current.planet_id;
        if self.earths(id) && self.auto_button(current) {
            return Outcome::Done;
        }
        match current.direction {
            Some(Direction::Inbound) if current.phase == GatePhase::Open && can_close_inbound => self.for_link(id, Run::close),
            Some(Direction::Inbound) => return ignored(IgnoreReason::Inbound),
            None if current.phase == GatePhase::Idle => return ignored(IgnoreReason::NothingDialed),
            None => return ignored(IgnoreReason::Busy),
            Some(Direction::Outbound) => {
                self.edit(id, |_| {});
                match current.phase {
                    GatePhase::Dialing | GatePhase::Encoding => self.fail(id),
                    GatePhase::Failed if current.until.is_none() => self.fail(id),
                    GatePhase::Locked => self.open_link(id),
                    GatePhase::Open => self.for_link(id, Run::close),
                    _ => return ignored(IgnoreReason::Busy),
                }
            }
        }
        Outcome::Done
    }
    /// The red button where the gate dials by itself: begins it, clears too short a queue, or stops it; false: it is for something else.
    fn auto_button(&mut self, current: &GateState) -> bool {
        let id = current.planet_id;
        let free = current.phase == GatePhase::Idle || previewed(current);
        if free && !current.queued.is_empty() && !current.auto {
            if current.queued.len() > ADDRESS_LENGTH {
                self.start_auto(id);
            } else {
                self.edit(id, |g| g.queued.clear());
            }
            return true;
        }
        let dialling = matches!(current.phase, GatePhase::Dialing | GatePhase::Encoding);
        if current.direction != Some(Direction::Outbound) || !current.auto || !dialling {
            return false;
        }
        // (The glyph that is taking ends first.)
        self.edit(id, |g| (g.auto, g.auto_at, g.aborting) = (false, None, true));
        if current.phase == GatePhase::Dialing {
            self.fail(id);
        }
        true
    }
    fn toggle_iris(&mut self, current: &GateState) -> Outcome {
        let Some(iris) = current.iris else { return ignored(IgnoreReason::NoIris) };
        if iris.moving_until.is_some() {
            return ignored(IgnoreReason::IrisMoving);
        }
        let (closed, t) = (!iris.closed, self.ctx.timings);
        let (lasts, name) = if closed { (t.iris_close, CueName::IrisClose) } else { (t.iris_open, CueName::IrisOpen) };
        let until = self.now + lasts;
        self.edit(current.planet_id, |g| g.iris = Some(IrisState { closed, moving_until: Some(until) }));
        self.cue(current.planet_id, name, 0.0);
        Outcome::Done
    }
    fn enter_wormhole(&mut self, current: &GateState, behind: bool) -> Outcome {
        let (from, t) = (current.planet_id, self.ctx.timings);
        let Some(to) = current.peer.filter(|_| current.phase == GatePhase::Open) else { return ignored(IgnoreReason::NoWormhole) };
        if current.direction == Some(Direction::Inbound) || behind {
            self.actor_cue(from, CueName::Death, 0.0);
            self.cue(from, CueName::TravelWormhole, 0.0);
            return Outcome::WrongWay;
        }
        self.cue(from, CueName::TravelWormhole, 0.0);
        if self.read(to).and_then(|g| g.iris).is_some_and(|i| i.closed) {
            self.actor_cue(from, CueName::Death, t.travel_death);
            self.actor_cue(from, CueName::IrisHit, t.iris_hit);
            self.cue(to, CueName::IrisHit, t.iris_hit);
            return Outcome::IrisHit { from, to };
        }
        self.cue(to, CueName::TravelWormhole, 0.0);
        Outcome::Travel { from, to }
    }
    fn caught_in_vortex(&mut self, current: &GateState) -> Outcome {
        if current.phase != GatePhase::Opening || current.iris.is_some_and(|i| i.closed) {
            return ignored(IgnoreReason::NoWormhole);
        }
        self.actor_cue(current.planet_id, CueName::Death, 0.0);
        Outcome::WrongWay
    }

    /// Then it may be known where it leads: that gate shows our chevrons.
    fn light_chevron(&mut self, id: u32) {
        let (Some(g), Some(planet)) = (self.read(id), self.planet(id)) else { return };
        let chevrons = g.dialed.len();
        self.edit(id, |g| g.chevrons = chevrons);
        if planet.dial_mode == DialMode::Dhd {
            self.chevron_cue(id, CueName::DhdChev, chevrons);
        }
        if planet.leads_nowhere {
            return;
        }
        let matches = match_destinations(&g.dialed, self.ctx.planets.values(), id);
        if matches.len() > 1 {
            return;
        }
        let found = matches.first().map(|p| p.id);
        if let Some(peer) = g.peer.filter(|p| Some(*p) != found) {
            self.stop_preview(peer, id);
        }
        self.edit(id, |g| g.peer = found);
        let Some((to, dest)) = found.and_then(|to| Some((to, self.read(to)?))) else { return };
        let ours = previewed(&dest) && dest.peer == Some(id);
        if !ours && dest.phase != GatePhase::Idle {
            return;
        }
        if !ours {
            self.set_phase(to, GatePhase::Dialing, None);
        }
        self.edit(to, |d| (d.direction, d.peer, d.chevrons) = (Some(Direction::Inbound), Some(id), chevrons));
        self.chevron_cue(to, CueName::DhdChev, chevrons);
    }

    fn check_lock(&mut self, id: u32) {
        let (Some(g), Some(planet)) = (self.read(id), self.planet(id)) else { return };
        let t = self.ctx.timings;
        let earths = planet.dial_mode == DialMode::Earth;
        let address = glyph_letters(&g.dialed[..ADDRESS_LENGTH.min(g.dialed.len())]);
        let origin = g.dialed.get(ADDRESS_LENGTH) == Some(&planet.poo);
        let (name, after, there, lasts) = if earths { (CueName::EarthLock, 0.0, t.earth_lock_there, t.earth_lock) } else { (CueName::DhdLock, t.dhd_lock, t.dhd_lock, t.dhd_lock) };
        // (It locks on any address there is, and nothing there hears of it.)
        if planet.leads_nowhere && origin && self.ctx.planets.values().any(|p| p.id != id && p.address == address) {
            self.cue(id, name, after);
            self.set_phase(id, GatePhase::Sealing, Some(lasts));
            return self.edit(id, |g| (g.auto, g.timeout_at) = (false, None));
        }
        let mut to = g.peer.and_then(|p| self.planet(p));
        if to.is_none() && origin && address != planet.address {
            to = self.ctx.find_hidden.and_then(|find| find(&address, id)).and_then(|p| self.planet(p));
            self.edit(id, |g| g.peer = to.map(|p| p.id));
        }
        let free = to.filter(|to| to.address == address && !self.read(to.id).is_some_and(|g| linked(g.phase)));
        self.edit(id, |g| g.auto = false);
        let Some(to) = free.filter(|_| origin) else {
            // (A wrong point of origin alone leaves it known where it leads.)
            if free.is_none() {
                self.edit(id, |g| g.peer = None);
            }
            if earths {
                self.cue(id, CueName::EarthLockFail, 0.0);
            }
            return self.set_phase(id, GatePhase::Failed, earths.then_some(t.earth_lock_fail));
        };
        self.cue(id, name, after);
        self.set_phase(id, GatePhase::Sealing, Some(lasts));
        self.edit(id, |g| g.timeout_at = None);
        self.claim(to.id, id, there);
    }
    /// The other end, whatever it was at: it was no link's.
    fn claim(&mut self, to: u32, from: u32, after: f64) {
        self.edit(to, |_| {});
        let Some(d) = self.read(to) else { return };
        if let Some(peer) = d.peer.filter(|_| d.direction == Some(Direction::Outbound)) {
            self.stop_preview(peer, to);
        }
        self.hold_ring(to);
        self.set_phase(to, GatePhase::Locked, None);
        let timeout = self.now + after + self.ctx.timings.inbound_locked_timeout;
        self.edit(to, |d| {
            (d.direction, d.peer, d.chevrons) = (Some(Direction::Inbound), Some(from), ADDRESS_LENGTH);
            (d.lit_at, d.timeout_at) = (None, Some(timeout));
            undial(d);
        });
        self.cue(to, CueName::DhdLock, after);
    }

    fn open_link(&mut self, id: u32) {
        self.cue(id, CueName::DhdOpen, 0.0);
        self.for_link(id, |run, id| {
            let t = run.ctx.timings;
            run.cue(id, CueName::GateOpen, t.open_sound);
            run.set_phase(id, GatePhase::Opening, Some(t.open + t.kawoosh));
            run.edit(id, |g| g.timeout_at = None);
        });
    }
    fn fail(&mut self, id: u32) {
        self.hold_ring(id);
        self.cue(id, CueName::DialFail, 0.0);
        self.set_phase(id, GatePhase::Failing, Some(self.ctx.timings.fail));
        self.edit(id, |g| (g.auto, g.auto_at, g.lit_at, g.timeout_at) = (false, None, None, None));
    }
    fn close(&mut self, id: u32) {
        self.cue(id, CueName::GateClose, 0.0);
        self.set_phase(id, GatePhase::Closing, Some(self.ctx.timings.close));
        self.edit(id, |g| g.timeout_at = None);
    }
    fn start_reset(&mut self, id: u32) {
        let (Some(g), Some(_)) = (self.read(id), self.planet(id)) else { return };
        if let Some(peer) = g.peer.filter(|_| g.direction == Some(Direction::Outbound)) {
            self.stop_preview(peer, id);
        }
        let roll = self.roll_to(id, HOME);
        self.edit(id, |g| {
            (g.direction, g.peer, g.chevrons, g.lit_at, g.timeout_at) = (None, None, 0, None, None);
            undial(g);
        });
        self.cue(id, CueName::ChevEnd, 0f64.max(roll - self.ctx.timings.chev_end_before_roll_end));
        let rolls = roll > 0.0;
        self.set_phase(id, if rolls { GatePhase::Resetting } else { GatePhase::Idle }, rolls.then_some(roll));
    }
    /// One that shows our chevrons goes dark.
    fn stop_preview(&mut self, to: u32, from: u32) {
        if self.read(to).is_some_and(|d| previewed(&d) && d.peer == Some(from)) {
            self.edit(to, |d| (d.direction, d.peer, d.chevrons) = (None, None, 0));
            self.set_phase(to, GatePhase::Idle, None);
            self.cue(to, CueName::ChevEnd, 0.0);
        }
    }
    /// Done to a gate, then to the other end of its link, if it is one's.
    fn for_link(&mut self, id: u32, f: impl Fn(&mut Run<'a>, u32)) {
        f(self, id);
        let Some(g) = self.read(id) else { return };
        let Some((peer, other)) = g.peer.and_then(|p| Some((p, self.read(p)?))) else { return };
        if other.peer == Some(id) && other.direction.is_some() && other.direction != g.direction {
            f(self, peer);
        }
    }

    /// From where the ring is; how long it takes.
    fn roll_to(&mut self, id: u32, angle: f64) -> f64 {
        let (now, pace) = (self.now, self.ctx.timings.roll_per_slot);
        let mut duration_ms = 0.0;
        self.edit(id, |g| {
            let from = ring_angle_at(&g.ring, now);
            duration_ms = round(((angle - from).abs() / DEGREES_PER_SLOT) * pace);
            g.ring = RingMotion { from, to: angle, started_at: now, duration_ms };
        });
        duration_ms
    }
    fn hold_ring(&mut self, id: u32) {
        let now = self.now;
        self.edit(id, |g| {
            let at = ring_angle_at(&g.ring, now);
            g.ring = RingMotion { from: at, to: at, started_at: now, duration_ms: 0.0 };
        });
    }
}

/// Another dials it.
fn previewed(g: &GateState) -> bool {
    g.direction == Some(Direction::Inbound) && g.phase == GatePhase::Dialing
}
fn linked(phase: GatePhase) -> bool {
    matches!(phase, GatePhase::Sealing | GatePhase::Locked | GatePhase::Opening | GatePhase::Open | GatePhase::Closing)
}
fn undial(g: &mut GateState) {
    g.dialed.clear();
    g.queued.clear();
    (g.auto, g.auto_at, g.aborting) = (false, None, false);
}
