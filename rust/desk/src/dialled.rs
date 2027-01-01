//! The gate here as its machine has it, each frame: the machine's clock taken on, what the gate shows of its state (its ring's turn, its
//! chevrons, its wormhole) and what its DHD shows, handed to what draws them.
use forms::dhd::layout::DhdKey;
use forms::dhd::look::{Look, look_into};
use forms::gate::told::Called;
use forms::gate::told::called::LONG;
use rules::address::DialMode;
use rules::gate::GatePhase;
use rules::timings::TIMINGS;
use sim::gate_light::seen::{CALM, Seen, seen};
use sim::gating::{Gating, Moves};

use crate::dialling::{Dialling, HERE};
use crate::gated::Doing;

/// A dialling over: the gate open, or at rest again (today's `dialEnded`).
fn dial_ended(before: GatePhase, after: GatePhase) -> bool {
    let open = |p: GatePhase| matches!(p, GatePhase::Opening | GatePhase::Open);
    before != after && (after == GatePhase::Idle || (open(after) && !open(before)))
}

/// A key every so long, ms, where a whole address is dialled at once (`--dialled`).
pub const EVERY: f64 = 1500.0;

/// A gate shuts behind whoever came through it, so long after he stepped out of it, ms, or as soon after as nobody is close to its event horizon (the owner,
/// 2026-12-25: "if the person stays close it stays open, and as soon as he leaves, if the timer to close it is finished the gate can close without waiting more").
pub const SHUTS_BEHIND: f64 = 5000.0;

/// How many times brighter than it is a thing lit by the chevrons alone is taken for by the eye's night sight, which greys what is dim: their orange came out maroon
/// (a lamp's colours are kept, docs/LOOK_RULES.md, "The gate's light").
const KEPT: f64 = 10.0;

/// An address lit (`seq`: its letters, its point of origin the last), how many of its symbols the gate has of it, one after another; none: none is.
fn called(seq: &str, gate: Option<&rules::gate::GateState>) -> Option<Called> {
    let mut letters = [' '; LONG];
    if seq.chars().count() != LONG {
        return None;
    }
    letters.iter_mut().zip(seq.chars()).for_each(|(to, l)| *to = l);
    let has: &[u32] = match gate {
        Some(g) if !g.queued.is_empty() || g.auto => &g.queued,
        Some(g) if g.direction == Some(rules::gate::Direction::Outbound) => &g.dialed,
        _ => &[],
    };
    let done = letters.iter().zip(has).take_while(|(l, id)| rules::glyphs::glyph_by_id(**id).is_some_and(|g| g.letter == **l)).count();
    Some(Called { letters, done })
}

/// Where a wormhole leads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leads {
    pub from: u32,
    pub planet: u32,
    pub seed: u32,
    pub ready: bool,
}
#[derive(Clone)]
pub struct Dialled {
    pub machine: Dialling,
    /// Which planet of its book one is on.
    pub here: u32,
    gating: Gating,
    /// A whole address to dial at the first frame: so long ago, ms, its first key was pressed.
    ago: Option<f64>,
    /// What the gate showed at the last frame: its wormhole among it.
    pub moves: Option<Moves>,
    /// The planet one came from through the wormhole that stands here, while it does: he may shut it from here (today's `arrivedFrom`).
    came: Option<u32>,
    /// When he had stepped out of it, by the clock, ms.
    out: Option<f64>,
    /// The planet one goes to (`crate::placed::destined`): its address is lit on the DHD key after key, but while the gate is open, or a symbol off it was pressed for this dialling.
    lit: Option<u32>,
    hushed: bool,
    /// The gate's phase at the last frame.
    phase: Option<GatePhase>,
    /// What is lit (`sequence`), refilled each frame.
    seq: String,
    /// The same, symbol by symbol, and how many of them are dialled: what glows on the ring, and is ticked off in the corner.
    pub called: Option<Called>,
}
impl Dialled {
    /// It again, kept some time ago: what its rules had cued by then is not heard twice.
    pub(crate) fn again(&self) -> Dialled {
        let mut d = self.clone();
        d.machine.cues.clear();
        d
    }
    /// The machine of the world of this seed, with the book's other worlds. `ago`: the first of them dialled so long ago, ms.
    pub fn new(seed: u32, ago: Option<f64>) -> Dialled {
        Dialled::of(Dialling::new(seed), ago)
    }
    pub fn of(machine: Dialling, ago: Option<f64>) -> Dialled {
        Dialled { machine, here: HERE, gating: Gating::default(), ago, moves: None, came: None, out: None, lit: None, hushed: false, phase: None, seq: String::new(), called: None }
    }
    /// A frame at `now`, the clock's ms: what the gate does, and what its DHD of these keys shows (`look`, refilled).
    pub fn beat(&mut self, keys: &[DhdKey], now: f64, look: &mut Look) -> Doing {
        if let Some(ago) = self.ago.take() {
            self.machine.dial(self.here, HERE + 1, now - ago, EVERY);
        }
        self.machine.tick(now);
        let gate = self.machine.gate(self.here);
        // (A dialling over, the gate open or back at rest, failed or shut: another address dialled by hand meanwhile is done with.)
        let phase = gate.as_ref().map_or(GatePhase::Idle, |g| g.phase);
        if self.phase.is_some_and(|was| dial_ended(was, phase)) {
            self.hushed = false;
        }
        self.phase = Some(phase);
        if phase == GatePhase::Idle {
            (self.came, self.out) = (None, None);
        }
        let moves = self.gating.step(gate.as_ref(), DialMode::Dhd, &TIMINGS, now, now);
        let pose = self.gating.pose(now);
        let doing = Doing { ring: pose.ring, lock_top: pose.lock_top, lock_bottom: pose.lock_bottom, lit: moves.lit as i32, lock_lit: moves.lock_lit };
        self.moves = Some(moves);
        let mut seq = std::mem::take(&mut self.seq);
        self.sequence_into(&mut seq);
        look_into(keys, gate.as_ref(), &seq, look);
        self.called = called(&seq, gate.as_ref());
        self.seq = seq;
        doing
    }
    /// Where its open wormhole leads, going out: the planet there in its book, its world's seed, whether it takes one yet.
    pub fn leads(&self) -> Option<Leads> {
        let gate = self.machine.gate(self.here)?;
        let planet = gate.peer.filter(|_| gate.direction == Some(rules::gate::Direction::Outbound))?;
        let wormhole = self.moves.and_then(|m| m.wormhole)?;
        Some(Leads { from: self.here, planet, seed: self.machine.seed_of(planet)?, ready: wormhole.ready })
    }
    /// The same machine, for one who went through to that planet of its book: its gate there, as it is.
    pub fn there(self, planet: u32) -> Dialled {
        Dialled { came: Some(self.here), out: None, machine: self.machine, here: planet, gating: Gating::default(), ago: None, moves: None, lit: None, hushed: false, phase: None, seq: String::new(), called: None }
    }
    /// Whether the wormhole coming in is the one he came by, open still: the dome shuts it, as today's (`canCloseInbound`).
    pub fn may_shut(&self) -> bool {
        let came_by = |g: &rules::gate::GateState| g.direction == Some(rules::gate::Direction::Inbound) && g.peer == self.came;
        self.came.is_some() && self.machine.gate(self.here).as_ref().is_some_and(came_by)
    }
    /// A frame of one who came through and has stepped out: the wormhole he came by shuts by itself `SHUTS_BEHIND` on, once nobody is `close` to it. One that
    /// another opened stays. Where the gate leads nowhere it shuts at once, whoever is close.
    pub fn shuts_behind(&mut self, close: bool, now: f64) {
        if !self.may_shut() || self.phase != Some(GatePhase::Open) {
            return;
        }
        let out = now - *self.out.get_or_insert(now);
        if self.machine.nowhere(self.here) || (out >= SHUTS_BEHIND && !close) {
            self.machine.act(&rules::gate::GateEvent::PressActivate { planet_id: self.here, can_close_inbound: true }, now);
        }
    }
    /// The light the gate gives what is round it, as its block holds it (`Gate_`): today's, dimmed (`sim::gate_light::DIMMED`), as strong and of the colour it is seen (`gate_light::seen`), told for
    /// an eye used to it (`Light::used_to`); `glow`: its surface's own light.
    pub fn light(&self, doing: &Doing, glow: Option<sim::gate_light::glow::Glow>, (now, clock): (f64, f64), eye: &world::moment::Light) -> sim::gate_light::Block {
        let wormhole = self.moves.and_then(|m| m.wormhole);
        let lit = sim::gate_light::Lit { lit: doing.lit, lock: doing.lock_lit, horizon: wormhole.is_some(), vortex: wormhole.and_then(|w| w.vortex), ms: now, footing: forms::gate::told::Footing::Buried, glow };
        let told = |open: f64, seen: &Seen| sim::gate_light::block(&lit, open, &[]).dimmed(&sim::gate_light::DIMMED).as_seen(seen, clock);
        // (An eye used to its calm water, whatever it does now: used to each moment's light, the ground told next to nothing of a disc five times as bright. The
        // chevrons by their own light: by the horizon's, what they alone light, the ring itself, went dark as the gate opened.)
        let [horizon, chevrons] = told(sim::gate_light::POOL_OPEN, &CALM).on_the_ground().map(|light| eye.used_to(light));
        let now = wormhole.map_or(CALM, |w| seen(&w.passage, now));
        let block = told(horizon.open, &now);
        let mut block = block.brighter(horizon.cd.max(chevrons.cd * (KEPT + (1.0 - KEPT) * f64::from(block.gate_lamps[0][3]))));
        block.gate_chevrons = told(chevrons.open, &now).gate_chevrons;
        // (What is molten is no lamp of the gate's: told as open as the eye is.)
        block.lava_on[1] = eye.open()[1] as f32;
        block
    }
    /// The planet whose address is lit on the DHD now.
    pub fn lit_planet(&self) -> Option<u32> {
        self.lit.filter(|_| !self.hushed && !matches!(self.phase, Some(GatePhase::Opening | GatePhase::Open)))
    }
    /// The planet one goes to, whether its address is lit at this moment or not.
    pub fn goes(&self) -> Option<u32> {
        self.lit
    }
    /// The planet one goes to by this gate, or none.
    pub fn lights(&mut self, planet: Option<u32>) {
        if self.lit != planet {
            (self.lit, self.hushed) = (planet, false);
        }
    }
    /// What is lit: its address and the point of origin here, as letters ("": none).
    fn sequence(&self) -> String {
        let mut seq = String::new();
        self.sequence_into(&mut seq);
        seq
    }
    /// `sequence` written into `seq`.
    fn sequence_into(&self, seq: &mut String) {
        seq.clear();
        let poo = self.machine.planet(self.here).and_then(|p| rules::glyphs::glyph_by_id(p.poo)).map(|g| g.letter);
        if let Some(p) = self.lit_planet().and_then(|l| self.machine.planet(l)) {
            seq.extend(p.address.chars().chain(poo));
        }
    }
    /// A part of its DHD pressed by hand.
    pub fn press_part(&mut self, part: sim::dhd_use::Spot, keys: &[DhdKey], now: f64) {
        if let Some(event) = sim::dhd_use::pressed(part, keys, self.here, self.may_shut()) {
            self.pressed(&event, now);
        }
    }
    /// A key or the dome pressed: a symbol off the address lit puts it out for this dialling.
    fn pressed(&mut self, event: &rules::gate::GateEvent, now: f64) {
        let off = if let rules::gate::GateEvent::PressGlyph { glyph, .. } = event {
            let before = self.machine.gate(self.here).filter(|g| g.direction == Some(rules::gate::Direction::Outbound)).map_or(0, |g| g.dialed.len());
            let letter = rules::glyphs::glyph_by_id(*glyph).map(|g| g.letter);
            self.sequence().chars().nth(before) != letter
        } else {
            false
        };
        // (One the gate does not take, pressed twice or too soon, is no other address.)
        if self.machine.act(event, now) == rules::gate::Outcome::Done && off {
            self.hushed = true;
        }
    }
    /// The use key pressed by one on foot whose eye is there, looking that way (the DHD's land's frame; `high`: its ground): the key or the
    /// dome in the middle of his view pressed, if he is within its reach (today's `atDhd`, his feet told from his eye).
    pub fn press(&mut self, keys: &[DhdKey], high: f64, eye: [f64; 3], ahead: [f64; 3], now: f64) {
        let place = forms::dhd::told::place_at(high);
        if !forms::dhd::place::at_dhd(&place, [eye[0], eye[1] - sim::foot::TALL - high, eye[2]]) {
            return;
        }
        if let Some(event) = sim::dhd_use::part_on(eye, ahead, &place, keys).and_then(|part| sim::dhd_use::pressed(part, keys, self.here, self.may_shut())) {
            self.pressed(&event, now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gate_dialled_long_ago_shows_its_chevrons_and_its_wormhole() {
        let mut d = Dialled::new(3000, Some(30_000.0));
        let keys = forms::dhd::layout::dhd_keys(&forms::dhd::layout::dhd_glyphs(d.machine.planet(HERE).expect("here is in its book").poo, None));
        let mut look = forms::dhd::look::look_of(&keys, None, "");
        let mut doing = d.beat(&keys, 1.0e9, &mut look);
        for k in 1..200 {
            doing = d.beat(&keys, 1.0e9 + f64::from(k) * 16.0, &mut look);
        }
        assert!(doing.lit >= 6, "its chevrons are lit: {doing:?}");
        assert!(d.moves.is_some_and(|m| m.wormhole.is_some()), "its wormhole is open");
        assert_eq!(look.dome, forms::dhd::look::DomeLight::Lit, "its dome is lit");
    }

    /// An address dialled lights its chevrons one after another, none twice and none gone out; at the end its wormhole.
    #[test]
    fn a_dialling_lights_its_chevrons_one_by_one() {
        use sim::dhd_use::Spot;
        let mut d = Dialled::new(3000, None);
        let keys = forms::dhd::layout::dhd_keys(&forms::dhd::layout::dhd_glyphs(d.machine.planet(HERE).expect("here is in its book").poo, None));
        let mut look = forms::dhd::look::look_of(&keys, None, "");
        // (Its keys pressed one after another, then its dome.)
        d.lights(Some(HERE + 1));
        let glyphs: Vec<_> = d.sequence().chars().filter_map(|c| keys.iter().position(|k| rules::glyphs::glyph_by_id(k.glyph.id).is_some_and(|g| g.letter == c))).collect();
        assert_eq!(glyphs.len(), 7, "an address and the point of origin here");
        let mut parts = glyphs.into_iter().map(Spot::Key).chain([Spot::Dome]);
        let mut lit = vec![0];
        let mut ticked = Vec::new();
        for k in 0..6000 {
            let now = 1.0e9 + f64::from(k) * 16.0;
            if k % 100 == 1
                && let Some(part) = parts.next()
            {
                d.press_part(part, &keys, now);
            }
            let doing = d.beat(&keys, now, &mut look);
            if let Some(c) = d.called {
                ticked.push(c.done);
            }
            if doing.lit != lit[lit.len() - 1] {
                lit.push(doing.lit);
            }
            if d.moves.is_some_and(|m| m.wormhole.is_some()) {
                break;
            }
        }
        assert!(d.moves.is_some_and(|m| m.wormhole.is_some()), "its wormhole is open");
        ticked.dedup();
        assert_eq!(ticked, (0..=7).collect::<Vec<_>>(), "its symbols ticked off one by one");
        assert!(d.called.is_none(), "the gate open, none glows");
        assert!(lit.len() >= 7 && lit.windows(2).all(|w| w[1] == w[0] + 1), "lit one after another: {lit:?}");
    }

    /// He who came through is out: the gate shuts behind him by itself some seconds on, at both ends, not before, nor while he is on his way or stays close to it; the time
    /// up, it shuts as he leaves. One opened by another stays.
    #[test]
    fn the_gate_shuts_by_itself_behind_whoever_came_through() {
        let mut d = Dialled::new(3000, Some(30_000.0));
        let keys = forms::dhd::layout::dhd_keys(&forms::dhd::layout::dhd_glyphs(d.machine.planet(HERE).expect("here is in its book").poo, None));
        let mut look = forms::dhd::look::look_of(&keys, None, "");
        let mut now = 1.0e9;
        let mut beats = |d: &mut Dialled, ms: f64, close: Option<bool>| {
            let to = now + ms;
            while now < to {
                now += 20.0;
                d.beat(&keys, now, &mut look);
                if let Some(close) = close {
                    d.shuts_behind(close, now);
                }
            }
            d.machine.gate(d.here).map_or(GatePhase::Idle, |g| g.phase)
        };
        assert_eq!(beats(&mut d, 1000.0, Some(false)), GatePhase::Open, "nobody came by it: it is not shut from where it was dialled");
        assert_eq!(beats(&mut d, 2.0 * SHUTS_BEHIND, Some(false)), GatePhase::Open);
        let mut there = d.there(HERE + 1);
        assert_eq!(beats(&mut there, 2.0 * SHUTS_BEHIND, None), GatePhase::Open, "still on his way");
        assert_eq!(beats(&mut there, SHUTS_BEHIND - 200.0, Some(false)), GatePhase::Open, "just out of it");
        assert_eq!(beats(&mut there, 3.0 * SHUTS_BEHIND, Some(true)), GatePhase::Open, "he stays close to it");
        assert_ne!(beats(&mut there, 40.0, Some(false)), GatePhase::Open, "he leaves, the time long up: it shuts at once");
        assert_eq!(beats(&mut there, 20_000.0, Some(false)), GatePhase::Idle);
        assert!(there.machine.gate(HERE).is_none_or(|g| g.phase == GatePhase::Idle), "the other end with it");
    }

    /// P3W-451, as the show has it (A Matter of Time; the owner, 2026-12-25): its gate shuts at once behind whoever came; dialled back it opens, 0.2 s, and leads nowhere:
    /// the gate dialled never hears of it. One is stranded there.
    #[test]
    fn the_black_hole_s_world_strands_whoever_comes() {
        let mut d = Dialled::new(3000, None);
        let there = (1..=d.machine.count()).find(|id| d.machine.world(*id).is_some_and(|w| w.name == "P3W-451")).expect("in the book");
        let keys = forms::dhd::layout::dhd_keys(&forms::dhd::layout::dhd_glyphs(d.machine.planet(there).expect("its gate").poo, None));
        let mut look = forms::dhd::look::look_of(&keys, None, "");
        let mut now = d.machine.dial(HERE, there, 1.0e9, EVERY).expect("it can be dialled");
        while d.leads().is_none_or(|l| !l.ready) {
            now += 20.0;
            d.beat(&keys, now, &mut look);
            assert!(now < 1.1e9, "one may go there");
        }
        let mut d = d.there(there);
        d.beat(&keys, now, &mut look);
        d.shuts_behind(true, now);
        assert_eq!(d.machine.gate(there).map(|g| g.phase), Some(GatePhase::Closing), "shut at once, close as he stands");
        while d.machine.gate(there).is_some_and(|g| g.phase != GatePhase::Idle) {
            now += 20.0;
            d.beat(&keys, now, &mut look);
        }
        // (Back where he came from, or anywhere: the same.)
        for to in [HERE, 2] {
            now = d.machine.dial(there, to, now + 1000.0, EVERY).expect("its address is known");
            let (mut open, mut from) = (0.0, now);
            while d.machine.gate(there).is_some_and(|g| g.phase != GatePhase::Idle) {
                now += 20.0;
                d.beat(&keys, now, &mut look);
                assert!(d.leads().is_none(), "it leads nowhere");
                assert!(d.machine.gate(to).is_none_or(|g| g.phase == GatePhase::Idle), "the gate there never stirs");
                if d.machine.gate(there).is_some_and(|g| g.phase == GatePhase::Open) {
                    open += 20.0;
                    let goes = d.machine.act(&rules::gate::GateEvent::EnterWormhole { planet_id: there, behind: false, vortex: false }, now);
                    assert!(matches!(goes, rules::gate::Outcome::Ignored { .. }), "nobody is taken: {goes:?}");
                    from = now;
                }
            }
            assert!((160.0..260.0).contains(&open), "open for {open} ms, till {from}");
        }
    }

    #[test]
    fn a_key_looked_down_at_from_beside_it_is_pressed_and_none_from_afar() {
        let mut d = Dialled::new(3000, None);
        let keys = forms::dhd::layout::dhd_keys(&forms::dhd::layout::dhd_glyphs(d.machine.planet(HERE).expect("here is in its book").poo, None));
        let [x, z, _] = forms::dhd::told::SPOT;
        let dialled = |d: &Dialled| d.machine.gate(HERE).map_or(0, |g| g.dialed.len());
        d.press(&keys, 0.0, [x + 30.0, 1.7, z], [0.0, -1.0, 0.0], 1000.0);
        assert_eq!(dialled(&d), 0, "out of reach");
        let pressed = (1..12).any(|k| {
            d.press(&keys, 0.0, [x + f64::from(k) * 0.04, 1.7, z], [0.0, -1.0, 0.0], 1000.0);
            dialled(&d) == 1
        });
        assert!(pressed, "a key under the eye");
    }

    #[test]
    fn an_address_picked_in_the_book_lights_its_first_symbol_and_picked_again_clears() {
        let mut d = Dialled::new(3000, None);
        let keys = forms::dhd::layout::dhd_keys(&forms::dhd::layout::dhd_glyphs(d.machine.planet(HERE).expect("here is in its book").poo, None));
        let mut look = forms::dhd::look::look_of(&keys, None, "");
        let next = |look: &Look| look.keys.iter().zip(&keys).filter(|(b, _)| **b == forms::dhd::look::DhdButton::Next).map(|(_, k)| k.glyph.letter).collect::<Vec<_>>();
        let book = crate::booked::book_of(&d, false);
        assert!(!book.others.is_empty() && book.lit.is_none());
        let planet = crate::booked::picked(&d, book.others[0].id).expect("one to pick");
        d.lights(Some(planet));
        d.beat(&keys, 1000.0, &mut look);
        let first = d.machine.planet(planet).and_then(|p| p.address.chars().next());
        assert_eq!(next(&look), first.into_iter().collect::<Vec<_>>(), "its first symbol is the next to press");
        assert_eq!(crate::booked::book_of(&d, false).lit, Some(book.others[0].id), "the book shows it lit");
        d.lights(None);
        d.beat(&keys, 1016.0, &mut look);
        assert!(next(&look).is_empty(), "cleared");
        // (Its first symbol pressed twice, which the gate does not take: still lit.)
        d.lights(Some(planet));
        let right = keys.iter().position(|k| Some(k.glyph.letter) == first).expect("its key");
        for t in [1032.0, 1040.0] {
            d.press_part(sim::dhd_use::Spot::Key(right), &keys, t);
        }
        assert_eq!(d.lit_planet(), Some(planet), "the right one twice");
        let mut d = Dialled::new(3000, None);
        // (A symbol off it pressed: put out, still gone to; the dial failing and the gate back at rest: lit again.)
        d.lights(Some(planet));
        let wrong = keys.iter().position(|k| Some(k.glyph.letter) != first).expect("another key");
        d.press_part(sim::dhd_use::Spot::Key(wrong), &keys, 2000.0);
        assert_eq!((d.lit_planet(), d.goes()), (None, Some(planet)), "a symbol off its address");
        d.press_part(sim::dhd_use::Spot::Dome, &keys, 3000.0);
        let mut t = 3000.0;
        while t < 60_000.0 && d.machine.gate(HERE).is_some_and(|g| g.phase != GatePhase::Idle) {
            d.beat(&keys, t, &mut look);
            t += 100.0;
        }
        d.beat(&keys, t, &mut look);
        assert_eq!(d.lit_planet(), Some(planet), "the dial over, the gate at rest");
    }
}
