//! An order by its goal: gone to, used, sat in. Done over as many frames as it takes, with the keys and the mouse a hand has, so that what a player could
//! not do it does not either; what is next is asked of the world as it is each time (the ramp is up: it is used first), never of a list made before.
use std::task::Poll;

use sim::aboard::{REACH, ShipPart};
use sim::binds;
use sim::craft::{ALL, Craft};
use sim::dhd_use::Spot;
use sim::seated::flies_from;
use winit::keyboard::KeyCode;

use super::hand::Held;
use super::meets::{Meets, lie};
use super::round::named;
use crate::commands::named::seat;
use super::things::{Acts, Thing, named_thing};
use super::walk::Walk;
use super::way::{End, HIGH, Stop, way};
use super::{Drives, Input};
use crate::commands::dial::{self, Next};
use crate::flown::Flown;

/// What is asked.
#[derive(Clone, Debug, PartialEq)]
pub enum Goal {
    /// To where it can be used.
    Walk(String),
    Use(String),
    Sit(String),
    Engine(bool),
    Leave,
    /// The gate here opened to a world of its book.
    Dial(String),
    /// Into its open wormhole, and out of the gate there.
    Through,
}

/// An effect is waited for so long at the most, s: what moves (the ramp takes 3), what is done at once.
const MOVES: f64 = 10.0;
const AT_ONCE: f64 = 2.0;
/// Pressed so many times with nothing coming of it: it is said.
const PRESSES: u32 = 3;
/// A dial takes nine at the most (what was on it let go of, its symbols, the dome), some of them again.
const DIALS: u32 = 24;
/// A key let go of is heard and acted on within so long, s.
const HEARD: f64 = 0.05;
/// The ride from gate to gate, as long as the world there takes to come; gone at the gate so long at the most, from so near before it, m.
const RIDES: f64 = 240.0;
const GOES_IN: f64 = 6.0;
const BY_GATE: [f64; 3] = [1.2, 1.0, 5.0];
/// Walked so many times for one goal, a little farther each, at the most.
const WALKS: u32 = 12;
/// The view turned no faster than this, degrees a second; so near what is looked at, degrees; looked for so long, s.
pub(super) const TURNS: f64 = 260.0;
const ON_IT: f64 = 0.6;
const LOOKS: f64 = 2.5;

enum Step {
    Think,
    Walk(Box<Walk>),
    /// Turned to it till the use key would act on it: which of the places it is looked at by.
    Look(Thing, usize, f64),
    /// Held till then.
    Press(KeyCode, f64),
    /// Straight on into the open gate, since then.
    In(f64),
}
pub struct Going {
    goal: Goal,
    step: Step,
    /// What is waited for, since when; how often a key was pressed; what the ramp or the door is to be; walked there; the frame before's time.
    since: Option<(&'static str, f64)>,
    pressed: u32,
    /// The use key pressed on what it was to act on.
    used: bool,
    want: Option<f64>,
    walked: bool,
    walks: u32,
    /// The planet dialled, once its name is known; whether the wormhole was gone into.
    to: Option<u32>,
    rode: bool,
    /// Each jump it took to get up something, how high, m: told, for who tries the walk itself.
    jumps: Vec<f64>,
    last: f64,
}
/// What to do next: nothing more, wait (for what, how long at the most), a step.
enum Then {
    Done(String),
    Wait(&'static str, f64),
    Do(Step),
}

impl Going {
    pub fn new(goal: Goal) -> Going {
        Going { goal, step: Step::Think, since: None, pressed: 0, used: false, want: None, walked: false, walks: 0, to: None, rode: false, jumps: Vec::new(), last: f64::NAN }
    }
    pub fn beat(&mut self, p: &mut impl Drives, held: &mut Held, now: f64) -> Poll<Result<String, String>> {
        let dt = if self.last.is_nan() { 1.0 / 60.0 } else { (now - self.last).clamp(1e-3, 0.1) };
        self.last = now;
        let mut went = self.stepped(p, held, (now, dt));
        if let Poll::Ready(Ok(said)) = &mut went
            && let Some(high) = self.jumps.iter().copied().reduce(f64::max)
        {
            let tries = if self.jumps.len() > 1 { format!(", in {} jumps", self.jumps.len()) } else { String::new() };
            *said += &format!("{}he had to jump up {high:.2} m, too high to step up{tries}", if said.is_empty() { "" } else { "; " });
        }
        if matches!(went, Poll::Ready(Err(_))) {
            held.let_go(p);
        }
        went
    }
    fn stepped(&mut self, p: &mut impl Drives, held: &mut Held, (now, dt): (f64, f64)) -> Poll<Result<String, String>> {
        match &mut self.step {
            Step::Think => {
                let f = match p.world() {
                    Ok(f) => f,
                    Err(e) => return Poll::Ready(Err(e)),
                };
                match self.next(f, now) {
                    Err(e) => return Poll::Ready(Err(e)),
                    Ok(Then::Done(said)) => return Poll::Ready(Ok(said)),
                    Ok(Then::Wait(what, most)) => {
                        // (Another thing waited for: from now.)
                        let since = self.since.filter(|s| s.0 == what).map_or(now, |s| s.1);
                        self.since = Some((what, since));
                        if now - since > most {
                            return Poll::Ready(Err(format!("still {what} after {most:.0} s")));
                        }
                    }
                    Ok(Then::Do(step)) => {
                        self.since = None;
                        if let Step::Press(key, _) = &step {
                            self.pressed += 1;
                            held.hears(p, Input::Key { code: *key, down: true, text: None });
                        }
                        self.step = step;
                    }
                }
            }
            Step::Walk(w) => match w.beat(p, held, (now, dt)) {
                Poll::Pending => {}
                Poll::Ready(Err(e)) => return Poll::Ready(Err(e)),
                Poll::Ready(Ok(())) => {
                    self.jumps.append(&mut w.jumps);
                    (self.walked, self.step) = (true, Step::Think);
                }
            },
            Step::Look(thing, k, since) => {
                let (thing, since) = (*thing, *since);
                match looks(p, held, (thing, k), dt) {
                    Err(e) => return Poll::Ready(Err(e)),
                    Ok(true) => {
                        let key = match p.world().and_then(|f| code(&f.controls.own[0])) {
                            Ok(k) => k,
                            Err(e) => return Poll::Ready(Err(e)),
                        };
                        // (Asked to walk there alone, one stands before it, looking at it.)
                        if matches!(self.goal, Goal::Walk(_)) {
                            return Poll::Ready(Ok(String::new()));
                        }
                        if thing == Thing::Dhd {
                            let book = super::round::use_key(p.world()?).is_some_and(|(_, does, _)| does == "open the address book");
                            self.want = book.then_some(1.0);
                        }
                        (self.pressed, self.used) = (self.pressed + 1, true);
                        held.hears(p, Input::Key { code: key, down: true, text: None });
                        self.step = Step::Press(key, now + 0.08);
                    }
                    Ok(false) if now - since > LOOKS => return Poll::Ready(Err(format!("looked at from here, F does not act on {}", name(thing)))),
                    Ok(false) => {}
                }
            }
            Step::Press(key, till) if now >= *till => {
                if held.keys.contains(key) {
                    held.hears(p, Input::Key { code: *key, down: false, text: None });
                }
                if now >= *till + HEARD {
                    (self.step, self.since) = (Step::Think, None);
                }
            }
            Step::Press(..) => {}
            Step::In(since) => match goes_in(p, held, now - *since, dt) {
                Err(e) => return Poll::Ready(Err(e)),
                Ok(true) => (self.step, self.rode) = (Step::Think, true),
                Ok(false) => {}
            },
        }
        Poll::Pending
    }

    /// What to do next, by how all is now.
    fn next(&mut self, f: &mut Flown, now: f64) -> Result<Then, String> {
        let goal = self.goal.clone();
        if self.pressed > if matches!(goal, Goal::Dial(_)) { DIALS } else { PRESSES * 3 } {
            return Err("its keys were pressed, and nothing came of it".into());
        }
        // (What one walks on in it is made by a thread as the world comes.)
        if f.ship.is_some() && f.boarding.is_none() {
            return Ok(Then::Wait("waiting for the jumper", MOVES));
        }
        match &goal {
            Goal::Engine(on) => self.engine(f, *on, now),
            Goal::Leave if f.seated => self.left(f, now),
            Goal::Leave if self.pressed == 0 => Err("not seated".into()),
            Goal::Leave => Ok(Then::Done(String::new())),
            Goal::Dial(what) => self.dials(f, what, now),
            Goal::Through => self.through(f, now),
            Goal::Walk(what) => {
                let thing = named_thing(f, what)?;
                match self.on_foot(f, now)? {
                    Some(then) => Ok(then),
                    None if self.walked && thing == Thing::Gate => Ok(Then::Done(String::new())),
                    None => self.toward(f, thing, now),
                }
            }
            Goal::Use(what) => {
                let thing = named_thing(f, what)?;
                match thing {
                    Thing::Part(craft, ShipPart::Place(k)) => self.sits(f, (craft, k), now),
                    Thing::Gate => Err("the gate is not used: dial \"Chulak\" opens it, through goes into it".into()),
                    // (Its effect: the book open, if that is what it was pressed for; a symbol, the dome: pressed.)
                    Thing::Dhd if self.used && self.want.is_some() && super::round::book(f) == Some(false) => Ok(Then::Wait("waiting for the address book", AT_ONCE)),
                    Thing::Dhd if self.used => Ok(Then::Done(String::new())),
                    Thing::Dhd | Thing::Dial(_) => match self.on_foot(f, now)? {
                        Some(then) => Ok(then),
                        None => self.toward(f, thing, now),
                    },
                    Thing::Part(craft, ShipPart::Starter) => self.starts(f, craft, now),
                    Thing::Part(..) => {
                        let is = goes(f, thing)?;
                        let want = *self.want.get_or_insert(1.0 - is[1]);
                        Ok(self.opened(f, thing, want, now)?.unwrap_or(Then::Done(String::new())))
                    }
                }
            }
            Goal::Sit(what) => match named_thing(f, what)? {
                Thing::Part(craft, ShipPart::Place(k)) => self.sits(f, (craft, k), now),
                other => Err(format!("{} is no seat", name(other))),
            },
        }
    }

    /// The gate opened to a world: walked to its DHD, each symbol of its address looked at and pressed, then the dome; done once its wormhole is calm.
    fn dials(&mut self, f: &mut Flown, what: &str, now: f64) -> Result<Then, String> {
        named_thing(f, "its DHD")?;
        if f.still {
            return Err("the clock is held (--now), and the gate with it: it takes no symbol".into());
        }
        let g = f.gated.as_ref().ok_or("no gate here")?;
        let (Some(d), Some(dhd)) = (&g.dialled, &g.dhd) else { return Ok(Then::Wait("waiting for the gate", MOVES)) };
        let to = match self.to {
            Some(to) => to,
            None => dial::named(&d.machine, d.here, what)?,
        };
        self.to = Some(to);
        match dial::next(d, &dhd.keys, to)? {
            Next::Open => Ok(Then::Done(if self.pressed == 0 { "it leads there already".into() } else { String::new() })),
            Next::Wait(what, most) => Ok(Then::Wait(what, most)),
            Next::Press(part) => match self.on_foot(f, now)? {
                Some(then) => Ok(then),
                // (Seen from behind him, the key would put the camera over the dial: through his own eyes it presses what he looks at.)
                None if f.walking.behind() => Ok(Then::Do(Step::Press(code(&f.controls.own[1])?, now + 0.08))),
                None => self.toward(f, Thing::Dial(part), now),
            },
        }
    }
    /// Into the open wormhole, on foot, and out by oneself before the gate there: done once one stands there.
    fn through(&mut self, f: &mut Flown, now: f64) -> Result<Then, String> {
        if f.trip.covers() {
            self.rode = true;
            return Ok(Then::Wait("in the wormhole", RIDES));
        }
        let d = f.gated.as_ref().and_then(|g| g.dialled.as_ref());
        if self.rode {
            let here = d.map_or(String::new(), |d| format!("out of the gate of {}", dial::name(&d.machine, d.here)));
            return Ok(if still(f) { Then::Done(here) } else { Then::Wait("stepping out of the gate", MOVES) });
        }
        let (d, at) = (d.ok_or("no gate here")?, f.by_gate().ok_or("the gate is not near")?);
        match d.leads() {
            Some(l) if l.ready => {}
            Some(_) => return Ok(Then::Wait("waiting for the wormhole to be calm", MOVES)),
            None => return Err("no wormhole leads out of the gate: dial \"Chulak\" (any world of its book) opens one".into()),
        }
        if let Some(then) = self.on_foot(f, now)? {
            return Ok(then);
        }
        if at[0].abs() < BY_GATE[0] && (BY_GATE[1]..BY_GATE[2]).contains(&at[1]) {
            return Ok(Then::Do(Step::In(now)));
        }
        self.toward(f, Thing::Gate, now)
    }

    /// Its engine started by hand, or stopped: the hood over what does that opened first; done once it is.
    fn starts(&mut self, f: &mut Flown, craft: Craft, now: f64) -> Result<Then, String> {
        let on = f.vessel(craft).is_some_and(|v| v.0.flying.ship.on);
        if on == (*self.want.get_or_insert(if on { 0.0 } else { 1.0 }) > 0.5) {
            return Ok(Then::Done(String::new()));
        }
        if let Some(then) = self.on_foot(f, now)? {
            return Ok(then);
        }
        if let Some(then) = self.opened(f, Thing::Part(craft, ShipPart::Hood), 1.0, now)? {
            return Ok(then);
        }
        self.toward(f, Thing::Part(craft, ShipPart::Starter), now)
    }
    /// Sat down in a place: its ramp lowered, its door opened first, if one has to go by them.
    fn sits(&mut self, f: &mut Flown, (craft, k): (Craft, usize), now: f64) -> Result<Then, String> {
        let sitting = f.boarding.as_ref().and_then(|b| b.sitting.as_ref()).map(|s| s.place);
        if f.seated && f.craft() == craft && sitting.unwrap_or_else(|| sim::seated::pilot_of(craft)) == k {
            return Ok(Then::Done(String::new()));
        }
        if sitting.is_some() && !f.seated {
            return Ok(Then::Wait("sitting down", AT_ONCE));
        }
        if let Some(then) = self.on_foot(f, now)? {
            return Ok(then);
        }
        let inside = super::round::room(f, craft);
        if inside.is_none()
            && let Some(then) = self.opened(f, Thing::Part(craft, ShipPart::Ramp), 1.0, now)?
        {
            return Ok(then);
        }
        // (The door between the jumper's rooms, where the seat is in the other.)
        let cockpit = k < 4;
        if craft == Craft::Jumper
            && (inside == Some("in its cockpit")) != cockpit
            && let Some(then) = self.opened(f, Thing::Part(craft, ShipPart::Door), 1.0, now)?
        {
            return Ok(then);
        }
        self.toward(f, Thing::Part(craft, ShipPart::Place(k)), now)
    }

    /// The ramp or the door made to be so (1: down, open), and waited for till it is still; none: it is.
    fn opened(&mut self, f: &mut Flown, thing: Thing, want: f64, now: f64) -> Result<Option<Then>, String> {
        let [at, to] = goes(f, thing)?;
        if (to - want).abs() > 0.5 {
            if let Some(then) = self.on_foot(f, now)? {
                return Ok(Some(then));
            }
            return self.toward(f, thing, now).map(Some);
        }
        // (To the last hair: till it is at rest its ramp is a plate on its way, which one walks onto nowhere.)
        Ok((at != to).then_some(Then::Wait(if matches!(thing, Thing::Part(_, ShipPart::Ramp)) { "waiting for the ramp" } else { "waiting for the door" }, MOVES)))
    }

    /// To where the use key acts on it, then turned to it.
    fn toward(&mut self, f: &mut Flown, thing: Thing, now: f64) -> Result<Then, String> {
        let feet = f.walking.feet().ok_or("not on foot")?;
        if Acts::of(f, thing).from(feet) {
            return Ok(Then::Do(Step::Look(thing, 0, now)));
        }
        self.walks += 1;
        if self.walks > WALKS {
            return Err(format!("walked {WALKS} times to {}, and F does not act on it from there", name(thing)));
        }
        // (Aboard, with its ramp up: said so, not what hull is in the way.)
        let of = if let Thing::Part(craft, ShipPart::Door | ShipPart::Place(_) | ShipPart::Hood | ShipPart::Starter) = thing { Some(craft) } else { None };
        let from_out = of.is_some_and(|c| super::round::room(f, c).is_none());
        let up = of.is_some_and(|c| goes(f, Thing::Part(c, ShipPart::Ramp)).is_ok_and(|r| r[0] < 0.99));
        match Walk::to(f, thing) {
            Ok(walk) => Ok(Then::Do(Step::Walk(Box::new(walk)))),
            Err(e) if from_out && up => Err(format!("{e}: the ramp is up (sit lowers it by itself, or use \"the ramp\")")),
            // (On a slope it stands on the highest ground under it, its ramp in the air.)
            Err(e) if from_out => Err(match Meets::of(f).ramp_hangs(f) {
                Some(high) if high > HIGH => format!("{e}: the ramp's foot hangs {high:.2} m over the ground, and he jumps up {HIGH:.1} m at the most"),
                _ => e,
            }),
            Err(e) => Err(e),
        }
    }

    /// On foot, standing: out of the seat, down from free flight; none: one does.
    fn on_foot(&mut self, f: &Flown, now: f64) -> Result<Option<Then>, String> {
        if f.trip.going() {
            return Ok(Some(Then::Wait("in the wormhole", 60.0)));
        }
        if f.seated {
            return self.left(f, now).map(Some);
        }
        if f.boarding.as_ref().is_some_and(|b| b.sitting.is_some()) {
            return Ok(Some(Then::Wait("sitting down", AT_ONCE)));
        }
        if !f.walks {
            return Ok(Some(Then::Do(Step::Press(KeyCode::F6, now + 0.08))));
        }
        Ok((!still(f)).then_some(Then::Wait("not standing on the ground", 30.0)))
    }

    /// Up from the seat: its key held; the jumper stands on the ground, or one would step out of it in the air.
    fn left(&mut self, f: &Flown, now: f64) -> Result<Then, String> {
        let b = f.ship.as_ref().map(|s| s.flying.ship).ok_or("no jumper here")?;
        if b.on && !b.touching && !matches!(self.goal, Goal::Leave) {
            return Err("the jumper is in the air: land it first (or \"leave\", and stand aboard as it hangs there)".into());
        }
        self.key(f, binds::LEAVE, now + binds::LEAVE_HOLD + 0.15)
    }
    fn engine(&mut self, f: &Flown, on: bool, now: f64) -> Result<Then, String> {
        let b = f.ship.as_ref().map(|s| s.flying.ship).ok_or("no jumper here")?;
        if b.on == on {
            return Ok(Then::Done(if self.pressed == 0 { format!("the engine is {} already", if on { "on" } else { "off" }) } else { String::new() }));
        }
        if !f.pilots() {
            let k = f.boarding.as_ref().and_then(|b| b.sitting.as_ref()).map(|s| s.place);
            return Err(match k.filter(|k| f.seated && !flies_from(f.craft(), *k)) {
                Some(k) => format!("not from {}: sit \"the pilot's seat\"", seat(f.craft(), k)),
                None => "from the pilot's or the co-pilot's seat alone: sit \"the pilot's seat\" first".into(),
            });
        }
        if self.pressed >= PRESSES {
            return Err("its key was pressed, and the engine stays as it is".into());
        }
        self.key(f, binds::ENGINE, now + 0.08)
    }
    /// A key of the jumper's pressed till then, as the player has it.
    fn key(&self, f: &Flown, which: usize, till: f64) -> Result<Then, String> {
        let of = f.controls.binds.buttons.get(which).and_then(|all| all.iter().find_map(|p| if let binds::Press::Key(k) = p { Some(k) } else { None }));
        code(of.ok_or("no key does that: the player's settings give it none")?).map(|k| Then::Do(Step::Press(k, till)))
    }
}

/// A key as the window library names it.
pub(super) fn code(k: &binds::Key) -> Result<KeyCode, String> {
    super::orders::key(k.code()).ok_or(format!("the key {} is not one an order presses", k.code()))
}
pub fn name(t: Thing) -> String {
    match t {
        Thing::Part(craft, p) => named(craft, p),
        Thing::Dhd => "its DHD".into(),
        Thing::Dial(Spot::Dome) => "the DHD's dome".into(),
        Thing::Dial(Spot::Key(_)) => "a symbol of the DHD".into(),
        Thing::Gate => "the gate".into(),
    }
}
/// How far the ramp or a door is on its way, and where it goes.
fn goes(f: &Flown, thing: Thing) -> Result<[f64; 2], String> {
    let Thing::Part(craft, part) = thing else { return Err("it neither opens nor shuts".into()) };
    let inside = f.vessel(craft).and_then(|v| v.1).ok_or(format!("{} is not here, or not yet", craft.spec().name))?;
    let [ramp, door] = inside.goes();
    Ok(match part {
        ShipPart::Ramp => ramp,
        ShipPart::Hood => inside.hood_goes(),
        _ => door,
    })
}

/// The view turned a frame's worth to what is looked at: whether the use key acts on it now. (`k`: which of its places is tried; another once this one
/// is in the middle of the view and something else is met there.)
fn looks(p: &mut impl Drives, held: &mut Held, (thing, k): (Thing, &mut usize), dt: f64) -> Result<bool, String> {
    let facing = p.facing()?;
    let f = p.world()?;
    // (The DHD's are pressed by the eye the frame is drawn from, as he breathes and leans.)
    let from = if matches!(thing, Thing::Dial(_) | Thing::Dhd) { f.eye_on_foot().unwrap_or(f.at) } else { f.at };
    let (eye, _) = crate::aboarding::looks(&from, &f.over.under.chart, f.over.radius());
    let all: Vec<[f64; 3]> = Acts::of(f, thing).aims(eye).collect();
    // (None from just here, as he comes to rest: where it is, till one is.)
    let Some(at) = all.get(*k % all.len().max(1)) else { return Ok(false) };
    // (As he is reckoned, aboard: the mouse turns him in it.)
    let d = f.walking.own_way([at[0] - eye[0], at[1] - eye[1], at[2] - eye[2]]);
    let to = [super::by_gate::aside([0.0; 2], f.at.yaw, [d[0], d[2]]).1, d[1].atan2(d[0].hypot(d[2])).to_degrees() - facing.way[1]];
    if to[0].hypot(to[1]) < ON_IT {
        let acts = acts_now(f, thing);
        // (Looked at meanwhile, pressed once the symbol before it is taken: the gate hears none till then.)
        if acts && !takes(f, thing) {
            return Ok(true);
        }
        if !acts {
            *k += 1;
        }
    }
    held.hears(p, Input::Mouse(eased(to, facing.each, dt)));
    Ok(false)
}
/// So much of the mouse, this frame, for the view to go on to `to` (degrees right and up): the nearer the slower, as one does.
pub(super) fn eased(to: [f64; 2], each: [f64; 2], dt: f64) -> [f64; 2] {
    let k = 1.0 - (-9.0 * dt).exp();
    let by = to.map(|a| a * k + a.signum() * (0.05f64).min(a.abs()));
    let most = TURNS * dt;
    let long = by[0].hypot(by[1]);
    let less = if long > most { most / long } else { 1.0 };
    [0, 1].map(|i| by[i] * less / each[i])
}
/// Whether the use key would act on that very thing now.
fn acts_now(f: &Flown, thing: Thing) -> bool {
    match thing {
        Thing::Part(craft, part) => f.craft() == craft && super::round::looked(f).is_some_and(|(p, off)| p == part && off <= REACH),
        Thing::Dhd => super::round::use_key(f).is_some_and(|(_, does, _)| ["open the address book", "press the DHD's dome", "use the DHD"].contains(&does.as_str())),
        Thing::Dial(part) => f.dhd_aimed() == Some(Some(part)),
        Thing::Gate => true,
    }
}
/// Whether the gate still takes the symbol pressed before this one.
fn takes(f: &Flown, thing: Thing) -> bool {
    let encodes = |d: &crate::dialled::Dialled| d.machine.gate(d.here).is_some_and(|g| g.phase == rules::gate::GatePhase::Encoding);
    matches!(thing, Thing::Dial(Spot::Key(_))) && f.gated.as_ref().and_then(|g| g.dialled.as_ref()).is_some_and(encodes)
}
/// A frame of going straight on into the open gate, `gone` s after the first: whether the wormhole has him.
fn goes_in(p: &mut impl Drives, held: &mut Held, gone: f64, dt: f64) -> Result<bool, String> {
    let f = p.world()?;
    let forward = code(&f.controls.binds.foot.forward)?;
    if f.trip.covers() {
        super::walk::press(p, held, forward, false);
        return Ok(true);
    }
    let [x, z] = f.by_gate().ok_or("the gate is not near")?;
    if !f.gated.as_ref().and_then(|g| g.dialled.as_ref()).and_then(|d| d.leads()).is_some_and(|l| l.ready) {
        return Err("the wormhole shut before he was in it".into());
    }
    if gone > GOES_IN {
        return Err(format!("gone at the gate for {GOES_IN:.0} s, and it did not take him: {z:.1} m before it"));
    }
    let right = super::by_gate::aside([x, z], f.at.yaw, [0.5 * x, -3.0]).1;
    let facing = p.facing()?;
    held.hears(p, Input::Mouse(eased([right, -facing.way[1]], facing.each, dt)));
    super::walk::press(p, held, forward, right.abs() < 10.0);
    Ok(false)
}

/// Standing on the ground, going nowhere.
pub(super) fn still(f: &Flown) -> bool {
    f.walking.goes().is_some_and(|v| v < 0.05)
}

/// One stops this near the place he goes to, m.
const SURE: f64 = 0.15;
/// The way to where a thing is used, as all is now, and what stands round it.
pub(super) fn found(f: &mut Flown, thing: Thing) -> Result<(Vec<Stop>, End, Meets), String> {
    let feet = f.walking.feet().ok_or("not on foot")?;
    // (Where F acts from is asked apart from the world, whose ground is asked meanwhile.)
    let acts = Acts::of(f, thing);
    let to = acts.place().ok_or(format!("{} is not here", name(thing)))?;
    let (meets, lie) = (Meets::of(f), lie(f, thing));
    // (From a little all round it too, for one never stops to the hair; only else where it is from that very place.)
    let mut sure = |[x, y, z]: [f64; 3]| [[0.0, 0.0], [SURE, 0.0], [-SURE, 0.0], [0.0, SURE], [0.0, -SURE]].iter().all(|d| acts.from([x + d[0], y, z + d[1]]));
    let laid = meets.stands(f, |stands| match way(&lie, feet, to, stands, &mut sure) {
        (_, End::Nearest(..)) => way(&lie, feet, to, stands, &mut |at| acts.from(at)),
        laid => laid,
    });
    let (stops, end) = laid.ok_or("the ground here is not known yet: wait settled")?;
    Ok((stops, end, meets))
}
/// How far one has to walk to the ramp and to the DHD, in a line, on foot near them; none: neither is near, or one is aboard.
pub fn to_walk(f: &mut Flown) -> Option<String> {
    if !f.walks || f.seated || f.trip.going() || ALL.into_iter().any(|c| super::round::room(f, c).is_some()) || f.boarding.as_ref().is_some_and(|b| b.sitting.is_some()) {
        return None;
    }
    let feet = f.walking.feet()?;
    let one = |thing: Thing| {
        let (stops, end, _) = found(f, thing).ok()?;
        let far = stops.iter().fold((0.0, [feet[0], feet[2]]), |(l, a), s| (l + (s.at[0] - a[0]).hypot(s.at[1] - a[1]), s.at)).0;
        match end {
            End::There => Some(format!("{} {far:.1} m", name(thing))),
            End::Nearest(..) => Some(format!("no way to {}", name(thing))),
            End::Edge => None,
        }
    };
    let all: Vec<String> = ALL.map(|c| Thing::Part(c, ShipPart::Ramp)).into_iter().chain([Thing::Dhd]).filter_map(one).collect();
    (!all.is_empty()).then(|| format!("to walk: {}", all.join(", ")))
}
