//! What is heard, on the game's side: each sound's way to the ear worked out, the loudest at the ear keeping their voices (the rest counted, not
//! played), the wide sounds placed from the land, the living things calling as their hour and warmth say; all sent to the mixer as orders.
mod near;
mod nights;

use std::collections::VecDeque;
use std::sync::Arc;

use base::glam::Vec3;
use base::stream::Stream;
use rules::environment::{Biome, Variant};

use crate::beds::{self, Heard, Land, Ring, Spread};
use crate::blown::Through;
use crate::calls::Chorus;
use crate::clips::Clips;
use crate::echoes::Room;
use crate::covers::CROWDS;
use crate::ears::Ears;
use crate::frame::{Frame, KEPT};
use crate::layers::{Layer, Layers, Place, Told, Voice};
use crate::life::{self, Active, Moment, Singer};
use crate::living::{HUMS, Living};
use crate::loudness::{Ear, NOMINAL, Range, sum};
use crate::made::{ClipPlay, Drive, DroneKind, Gen, Wind as WindGen};
use crate::mixer::{BEDS, LATEST, Order, POINTS, Placing, STREAMS, Sides};
use crate::own::{Own, WIDE, place_of};
use crate::place::{Air, Around, EARTH, UNHEARD, Way, room, way};
use crate::ride::{self, Riding};
use crate::table::{Family, Row, TABLE, row};
use crate::wind::{Spot, Wind, crown, gust_at, wind};

/// Where the ear is: on the planet (m), where the head looks and its top, the air there, how high over the ground (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listener {
    pub at: [f64; 3],
    pub ahead: [f64; 3],
    pub top: [f64; 3],
    /// The planet's up there.
    pub up: [f64; 3],
    pub air: Air,
}
/// A world as heard: its biome, its kind, its life.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct World {
    pub biome: Biome,
    pub variant: Option<Variant>,
    pub lives: rules::system::Life,
    pub habitability: f32,
    pub seed: u32,
}
impl World {
    /// How rich its life is where it has any, 0 to 1.
    pub fn richness(&self) -> f32 {
        life::richness_of(self.habitability)
    }
}
/// A sound once started: to move it, drive it, stop it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ticket(pub u32);
#[derive(Clone, Copy, Debug)]
struct Slot {
    ticket: u32,
    row: &'static Row,
    /// Where the row is in the table: its figures' place (`own`).
    k: usize,
    /// In the frame; none: at the ear (one's own, or in the body).
    at: Option<Vec3>,
    /// dB over the row's level (a softer step, a quieter call).
    db: f32,
    way: Way,
    heard: f32,
    playing: Option<usize>,
    ends: f64,
    how: How,
}
/// How a sound plays: over and over; the interface's, straight to the ears, as loud whatever the place; its layer, what of the living calls.
#[derive(Clone, Copy, Debug)]
struct How {
    looped: bool,
    screen: bool,
    /// Where one is, whatever the air: `at` is the way to it, its row's level the ear's; the highs it keeps, Hz.
    with: Option<f32>,
    layer: Layer,
    voice: Voice,
}
impl How {
    fn of(row: &Row, looped: bool) -> How {
        How { looped, screen: false, with: None, layer: Layer::of(row), voice: Voice::None }
    }
}
/// The wide sounds' places among the mixer's beds.
const WIND: usize = 0;
const LEAVES: usize = 1;
const SURF: usize = 2;
const SEA: usize = 3;
const RIVER: usize = 4;
const CHORUSES: usize = 5;
const DRONES: usize = CHORUSES + CROWDS;
/// s between the place's works.
const ROOM_EVERY: f64 = 1.0;
const RING_EVERY: f64 = 0.5;
/// How far round the ear a gust is told, for the wind itself, m.
const WIND_FAR: f32 = 6.0;
/// The interface's sounds: dBFS, and always a voice.
const SCREEN_DBFS: f32 = -24.0;
const SCREEN_HEARD: f32 = 200.0;
/// m: how far off a sound beside one is taken to be, for how wide it is.
const WITHIN: f32 = 1.5;
/// What lasts in one's own ship is got used to as if it were so much quieter, dB: got used to whole, it sank to the level of a still room, and the owner wants it
/// heard all the time it flies. The same of one beside one, by less.
const ONE_S_SHIP: f32 = 18.0;
const A_SHIP: f32 = 16.0;
/// Shut in a cabin, what is outside is so much quieter, dB, and keeps its highs to so many Hz.
const SHUT_OUT: f32 = 20.0;
const THROUGH: f32 = 700.0;
/// So many sounds counted at once (those without a voice wait for one).
const COUNTED: usize = 64;
/// Orders kept for a mixer that took none yet.
const OWED: usize = 1024;

/// The player's volumes: all of it, then each kind (the gate, the planet's own, the jumper, steps, the screens), 0 to 1 each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Levels {
    pub whole: f32,
    pub kinds: [f32; 5],
}
impl Default for Levels {
    fn default() -> Levels {
        Levels { whole: 1.0, kinds: [1.0; 5] }
    }
}
impl Levels {
    /// What a sound of `family` is multiplied by.
    pub fn of(&self, family: Family) -> f32 {
        let k = match family {
            Family::Gate => 0,
            Family::Wind | Family::Water | Family::Life | Family::Weather => 1,
            Family::Jumper => 2,
            Family::Steps => 3,
            Family::Screens => 4,
        };
        self.whole * self.kinds[k]
    }
}

pub struct Hearing {
    tx: rtrb::Producer<Order>,
    /// Said once, and not taken yet by a mixer that is behind.
    owed: VecDeque<Order>,
    /// Whether a mixer ever took any; how much room its ring had as the last was told.
    mixed: bool,
    room: usize,
    /// The player's volumes, applied at each sound's next placing.
    pub levels: Levels,
    /// The layers heard: all of them, but in a tool. One silenced is worked out as ever, and the ear used to it.
    pub layers: Layers,
    /// What it is heard by over the table's and the code's: what was saved; what a tool tries (`heard_by`).
    own: Own,
    /// The voice of the wind that plays now on each side, where there are such; the wind it plays by: the crowns' own, where trees shelter the ear.
    through: [Option<Through>; STREAMS],
    /// When each was last changed.
    turned: [f64; STREAMS],
    crowns: f32,
    /// The waters' banks near, the things that stand there, the night's callers: where they have voices of their own (`near`, `nights`).
    banks: near::Waters,
    stands: near::Stands,
    nights: nights::Near,
    pub ear: Ear,
    pub ears: Ears,
    clips: Arc<Clips>,
    frame: Option<Frame>,
    here: Vec3,
    air: Air,
    slots: Vec<Slot>,
    voices: [Option<u32>; POINTS],
    beds_on: [bool; BEDS],
    /// Each wide sound's level at the ear (dB SPL), as the mixer's beds.
    pub bed_db: [f32; BEDS],
    wide_now: [Heard; BEDS],
    /// What lasts at the ear, all of it together, dB SPL.
    pub lasting: f32,
    /// All of it silenced (`silent`): what the mixer was last told.
    silent: bool,
    living: Living,
    /// How shut in one is, 0 to 1 (`shut_in`).
    shut: f32,
    /// Those who call this beat.
    due: Vec<(Singer, Vec3)>,
    ring: Option<Ring>,
    /// How many beats it had.
    beats: usize,
    pub wind: Wind,
    now: f64,
    room_at: f64,
    ring_at: f64,
    tickets: u32,
    stream: Stream,
    /// The wide sounds' own: one begun again leaves the singers' as it was, so that two hearings of one place stay in step.
    wides: Stream,
    /// The same for what is near alone: the banks' places, the night's callers.
    nears: Stream,
    /// Sounds that had no voice, these last seconds.
    pub unplayed: u32,
}
fn named(name: &str) -> &'static Row {
    row(name).unwrap_or(&TABLE[0])
}
impl Hearing {
    pub fn new(tx: rtrb::Producer<Order>, ears: Ears, range: Range, clips: Arc<Clips>) -> Hearing {
        Hearing {
            tx,
            owed: VecDeque::new(),
            mixed: false,
            room: usize::MAX,
            levels: Levels::default(),
            layers: Layers::ALL,
            own: Own::default(),
            through: [None; STREAMS],
            turned: [f64::NEG_INFINITY; STREAMS],
            crowns: 0.0,
            banks: near::Waters::default(),
            stands: near::Stands::default(),
            nights: nights::Near::default(),
            ear: Ear::new(range),
            ears,
            clips,
            frame: None,
            here: Vec3::ZERO,
            air: EARTH,
            slots: Vec::with_capacity(COUNTED),
            voices: [None; POINTS],
            beds_on: [false; BEDS],
            bed_db: [UNHEARD; BEDS],
            wide_now: [beds::NONE; BEDS],
            lasting: UNHEARD,
            silent: false,
            living: Living::default(),
            shut: 0.0,
            due: Vec::new(),
            ring: None,
            beats: 0,
            wind: Wind { speed: 0.0, from: Vec3::ZERO },
            now: 0.0,
            room_at: -1.0,
            ring_at: -1.0,
            tickets: 0,
            stream: Stream::new(7, 3),
            wides: Stream::new(7, 4),
            nears: Stream::new(7, 5),
            unplayed: 0,
        }
    }
    /// To the mixer. What is said again next beat is dropped where the mixer is behind, a part of the ring kept free of it for what is said once; that waits its turn.
    fn send(&mut self, o: Order) {
        if self.tx.is_abandoned() {
            return;
        }
        // (More room than there was: something takes them.)
        self.mixed |= self.tx.slots() > self.room;
        self.told_to(o);
        self.room = self.tx.slots();
    }
    fn told_to(&mut self, o: Order) {
        let again = matches!(o, Order::Place(..) | Order::Drive(..) | Order::BedSides(..) | Order::BedDrive(..) | Order::Head(_) | Order::Room(_) | Order::Ride(ride::Told::Goes(_)));
        if again {
            if !self.behind() {
                let _ = self.tx.push(o);
            }
            return;
        }
        if self.mixed || self.owed.len() < OWED {
            self.owed.push_back(o);
        }
        self.pay();
    }
    /// What was said once and did not reach the mixer yet, in its order.
    fn pay(&mut self) {
        while let Some(o) = self.owed.pop_front() {
            if let Err(rtrb::PushError::Full(o)) = self.tx.push(o) {
                self.owed.push_front(o);
                return;
            }
        }
    }
    /// The mixer takes nothing just now (its device stands still a while). (One that never took any is none: a tool's, that asks only what would be heard.)
    fn behind(&self) -> bool {
        !self.tx.is_abandoned() && self.mixed && (!self.owed.is_empty() || self.tx.slots() < self.tx.buffer().capacity() / 4)
    }
    pub fn clips(&self) -> &Clips {
        &self.clips
    }
    pub fn frame(&self) -> Option<Frame> {
        self.frame
    }
    /// The ear's place in its frame.
    pub fn here(&self) -> Vec3 {
        self.here
    }
    /// Another device (the last one lost): its mixer begun anew, all that played gone with the old one; what lasts is asked for again by the game.
    pub fn anew(&mut self, tx: rtrb::Producer<Order>, ears: Ears) {
        self.tx = tx;
        self.owed.clear();
        (self.mixed, self.room) = (false, usize::MAX);
        self.ears = ears;
        self.slots.clear();
        self.voices = [None; POINTS];
        self.beds_on = [false; BEDS];
        self.banks = near::Waters::default();
        self.room_at = -1.0;
        self.silent = false;
    }
    /// All of it silenced where it is, or going on from there: for what is heard while its world waits, which would else sound on as it was last told.
    pub fn silence(&mut self, on: bool) {
        if self.silent != on && self.tx.push(Order::Out(if on { 0.0 } else { 1.0 })).is_ok() {
            self.silent = on;
        }
    }
    /// Speakers or headphones changed.
    pub fn set_ears(&mut self, ears: Ears) {
        self.ears = ears;
        self.send(Order::Ears(ears));
    }
    pub fn own(&self) -> &Own {
        &self.own
    }
    /// Heard by other figures, voices or recordings from the next beat on: a wide sound made otherwise begins again.
    pub fn heard_by(&mut self, own: &Own) {
        let was = std::mem::replace(&mut self.own, *own);
        for b in 0..WIDE.len() {
            let other = was.recorded[b] != own.recorded[b] || (b == LEAVES && was.voices != own.voices);
            if other && self.beds_on[b] {
                self.beds_on[b] = false;
                self.send(Order::BedStop(b));
            }
        }
    }
    /// A new world: its life, its wide sounds begun again.
    pub fn world(&mut self, w: &World) {
        self.living.world(w);
        for b in 0..BEDS {
            if self.beds_on[b] {
                self.send(Order::BedStop(b));
                self.beds_on[b] = false;
            }
        }
        self.off_banks();
        self.none_near();
        (self.stream, self.wides, self.nears) = (Stream::new(w.seed, 9), Stream::new(w.seed, 10), Stream::new(w.seed, 11));
        self.ring = None;
    }
    /// A sound of the table started at a place on the planet (none: at the ear), `db` over its row's level. Never more than `COUNTED` at once.
    pub fn play(&mut self, name: &str, at: Option<[f64; 3]>, db: f32, source: Gen, looped: bool) -> Ticket {
        let row = named(name);
        let at = at.and_then(|p| self.frame.map(|f| f.local(p)));
        self.start(row, at, db, source, How::of(row, looped))
    }
    /// A sound of the interface (the chat's note, the auto dial's): not of the place, heard as it is.
    pub fn screen(&mut self, name: &str, source: Gen) -> Ticket {
        let row = named(name);
        self.start(row, None, 0.0, source, How { screen: true, ..How::of(row, false) })
    }
    /// A sound that is where one is, in one's own ship or beside it, none of the place's air between: `way` to it (the planet's axes), its row's level and `db` over
    /// it at the ear, its highs kept to `cut` Hz.
    pub fn with_one(&mut self, name: &str, way: [f64; 3], (db, cut): (f32, f32), source: Gen, looped: bool) -> Ticket {
        let row = named(name);
        let at = self.frame.map(|f| f.turn(way));
        self.start(row, at, db, source, How { with: Some(cut), ..How::of(row, looped) })
    }
    /// The way to one of those now.
    pub fn turned(&mut self, t: Ticket, way: [f64; 3]) {
        let at = self.frame.map(|f| f.turn(way));
        if let Some(s) = self.slots.iter_mut().find(|s| s.ticket == t.0) {
            s.at = at;
        }
    }
    /// Shut in a cabin, 0 (in the open) to 1: what is outside is kept out, but what is one's own or with one (`with_one`).
    pub fn shut_in(&mut self, by: f32) {
        self.shut = by.clamp(0.0, 1.0);
    }
    /// How much quieter what is outside is by it, dB; the highs it lets in, Hz.
    fn kept_out(&self) -> (f32, f32) {
        (SHUT_OUT * self.shut, if self.shut > 0.0 { 20_000.0 * (THROUGH / 20_000.0).powf(self.shut) } else { 20_000.0 })
    }
    /// The ear's place on the planet, as it was last told.
    pub fn ear_at(&self) -> [f64; 3] {
        self.frame.map_or([0.0; 3], |f| f.planet(self.here))
    }
    fn start(&mut self, row: &'static Row, at: Option<Vec3>, db: f32, source: Gen, how: How) -> Ticket {
        self.tickets = self.tickets.wrapping_add(1);
        let ticket = self.tickets;
        let long = match &source {
            Gen::Clip(c) => f64::from(self.clips.seconds(c.clip) / c.pitch.max(0.1)),
            Gen::Phrase(p) => f64::from(p.length()),
            Gen::Bird(b) => f64::from(b.length()),
            Gen::Great(g) => f64::from(g.length()),
            Gen::Hit(_) => 2.0,
            Gen::Take(t) => f64::from(t.length()),
            Gen::Breath(b) => f64::from(b.length()),
            _ => f64::INFINITY,
        };
        // (Its voice is free a little after it is over, by how late it may have been begun: a recording's end is told less nearly.)
        let long = long + if matches!(source, Gen::Take(_) | Gen::Breath(_)) { 0.05 } else { 0.25 };
        // (Nor what is heard once, where the mixer takes nothing: it would be heard long after.)
        if self.slots.len() >= COUNTED || (!how.looped && self.behind()) {
            self.unplayed += 1;
            return Ticket(ticket);
        }
        let mut s = Slot { ticket, row, k: place_of(row), at, db, way: Way { spl: UNHEARD, dir: Vec3::Z, cut: 20_000.0, late: 0.0, hidden: 0.0 }, heard: UNHEARD, playing: None, ends: self.now + long, how };
        self.place_one(&mut s, &crate::place::Nothing);
        let Some(v) = self.voice_for(s.heard, how.looped) else {
            self.unplayed += 1;
            if how.looped {
                self.slots.push(s);
            }
            return Ticket(ticket);
        };
        s.playing = Some(v);
        self.voices[v] = Some(ticket);
        let at = self.placing(&s);
        self.slots.push(s);
        self.send(Order::Start(v, source, at));
        Ticket(ticket)
    }
    /// How many voices nothing has.
    pub fn free(&self) -> usize {
        self.voices.iter().filter(|v| v.is_none()).count()
    }
    /// A voice for a sound heard at `heard`: a free one, or the quietest's if it is quieter: of those heard once, as what lasts would not come back (one that lasts
    /// itself may take it from one of its kind).
    fn voice_for(&mut self, heard: f32, lasts: bool) -> Option<usize> {
        // (Not the one last let go, where there is another: what it played is still dying away in it.)
        if let Some(v) = (0..POINTS).map(|k| (k + self.tickets as usize) % POINTS).find(|v| self.voices[*v].is_none()) {
            return Some(v);
        }
        let (v, quiet) = self.voices.iter().enumerate().filter_map(|(v, t)| t.and_then(|t| self.slots.iter().find(|s| s.ticket == t && (lasts || !s.how.looped))).map(|s| (v, s.heard))).min_by(|a, b| a.1.total_cmp(&b.1))?;
        if quiet >= heard {
            return None;
        }
        if let Some(t) = self.voices[v].take()
            && let Some(s) = self.slots.iter_mut().find(|s| s.ticket == t)
        {
            s.playing = None;
        }
        self.send(Order::Stop(v));
        Some(v)
    }
    pub fn moved(&mut self, t: Ticket, at: [f64; 3]) {
        let at = self.frame.map(|f| f.local(at));
        if let Some(s) = self.slots.iter_mut().find(|s| s.ticket == t.0) {
            s.at = at;
        }
    }
    pub fn drive(&mut self, t: Ticket, d: Drive) {
        if let Some(v) = self.slots.iter().find(|s| s.ticket == t.0).and_then(|s| s.playing) {
            self.send(Order::Drive(v, d));
        }
    }
    pub fn louder(&mut self, t: Ticket, db: f32) {
        if let Some(s) = self.slots.iter_mut().find(|s| s.ticket == t.0) {
            s.way.spl += db - s.db;
            s.heard += db - s.db;
            s.db = db;
        }
    }
    pub fn stop(&mut self, t: Ticket) {
        if let Some(i) = self.slots.iter().position(|s| s.ticket == t.0) {
            let s = self.slots.swap_remove(i);
            if let Some(v) = s.playing {
                self.voices[v] = None;
                self.send(Order::Stop(v));
            }
        }
    }
    pub fn playing(&self, t: Ticket) -> bool {
        self.slots.iter().any(|s| s.ticket == t.0)
    }
    /// The ride through the wormhole, as the player lets the gate's sounds be heard: the world's are hushed while it lasts.
    pub fn ride(&mut self, told: ride::Told) {
        let told = match told {
            ride::Told::Goes(now) => ride::Told::Goes(Riding { loud: now.loud * self.levels.of(Family::Gate) * self.let_out(Layer::Gate), ..now }),
            other => other,
        };
        self.send(Order::Ride(told));
    }
    /// What is heard now: the ear moved and turned, each sound's way, the place's echoes, the wide sounds, the living things.
    pub fn beat(&mut self, now: f64, l: &Listener, around: &dyn Around, land: &dyn Land, moment: &Moment, spot: &Spot) {
        let dt = (now - self.now).clamp(0.0, 0.5) as f32;
        self.now = now;
        self.pay();
        self.air = l.air;
        let moved_far = self.frame.is_none_or(|f| f.local(l.at).length() > KEPT as f32);
        if moved_far {
            // (What was placed in the old frame is placed again in the new one.)
            let new = Frame::at(l.at, l.up);
            if let Some(old) = self.frame {
                for s in self.slots.iter_mut().filter(|s| s.how.with.is_none()) {
                    s.at = s.at.map(|p| new.local(old.planet(p)));
                }
                self.living.moved(|p| new.local(old.planet(p)));
                for b in self.banks.places.iter_mut().flatten() {
                    b.to = new.local(old.planet(b.to));
                }
                self.stands = near::Stands::default();
                self.nights.moved(|p| new.local(old.planet(p)));
            }
            self.frame = Some(new);
        }
        let Some(frame) = self.frame else { return };
        self.here = frame.local(l.at);
        self.send(Order::Head(frame.head(l.ahead, l.top)));
        self.wind = wind(spot, now);
        self.crowns = wind(&Spot { high: spot.high.max(crown(spot.rough)), ..*spot }, now).speed;
        if now - self.room_at >= ROOM_EVERY || moved_far {
            self.room_at = now;
            let r: Room = room(&self.air, around);
            self.send(Order::Room(r));
        }
        if now - self.ring_at >= RING_EVERY || self.ring.is_none() {
            self.ring_at = now;
            let ring = beds::ring(land);
            self.living.round(&ring, self.here, &mut self.stream);
            self.ring = Some(ring);
            self.along_banks(around, spot);
            self.look_round(around);
            self.call_near(around, moment, spot.high);
        }
        self.follow_banks(dt);
        self.ended();
        // (A tenth of the sounds a beat asks what hides them.)
        let n = self.slots.len();
        self.beats = self.beats.wrapping_add(1);
        let first = self.beats % 6;
        for i in 0..n {
            let mut s = self.slots[i];
            if i % 6 == first {
                self.place_one(&mut s, around);
            } else {
                self.redirect(&mut s);
            }
            self.slots[i] = s;
            if let Some(v) = s.playing {
                let at = self.placing(&s);
                self.send(Order::Place(v, at));
            }
        }
        self.wide(moment, spot.high, dt);
        self.life_calls(moment, dt);
        // (The ear gets used to what lasts, its loops and the wide sounds: not to a bang, nor to the interface.)
        let lasting = self.slots.iter().filter(|s| s.how.looped && !s.how.screen).map(|s| match s.row.family {
            Family::Jumper => s.heard - if s.how.with.is_some() { ONE_S_SHIP } else { A_SHIP },
            _ => s.heard,
        });
        self.lasting = sum(lasting.chain(self.bed_db.iter().copied()));
        self.ear.hear(self.lasting, dt);
    }
    /// Those whose time is over let go.
    fn ended(&mut self) {
        let now = self.now;
        let mut i = 0;
        while i < self.slots.len() {
            let s = self.slots[i];
            if !s.how.looped && now > s.ends + f64::from(s.way.late) {
                if let Some(v) = s.playing {
                    self.voices[v] = None;
                }
                self.slots.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }
    fn place_one(&self, s: &mut Slot, around: &dyn Around) {
        if s.how.screen {
            s.heard = SCREEN_HEARD;
            return;
        }
        let f = self.own.row(s.k);
        let spl = f.spl + s.db;
        if let Some(cut) = s.how.with {
            s.way = Way { spl, dir: s.at.unwrap_or(Vec3::Z).normalize_or(Vec3::Z), cut, late: 0.0, hidden: 0.0 };
            s.heard = spl;
            return;
        }
        s.way = match s.at {
            Some(at) => {
                let (less, cut) = self.kept_out();
                let w = self.veiled(at - self.here, way(at - self.here, spl, f.width, &self.air, around));
                Way { spl: w.spl - less, cut: w.cut.min(cut), ..w }
            }
            None => Way { spl: if self.air.carries() { spl - 6.0 } else { UNHEARD }, dir: Vec3::Z, cut: 20_000.0, late: 0.0, hidden: 0.0 },
        };
        s.heard = s.way.spl.max(if f.body > 0.0 { spl - 12.0 } else { UNHEARD });
    }
    /// The way kept, its direction and loudness by where it is now (as one walks between two looks at what hides it).
    fn redirect(&self, s: &mut Slot) {
        let Some(at) = s.at else { return };
        if s.how.with.is_some() {
            s.way.dir = at.normalize_or(Vec3::Z);
            return;
        }
        let to = at - self.here;
        let d = to.length().max(0.05);
        let old = s.way.late * self.air.speed();
        if s.way.hidden < 1.0 {
            s.way.dir = to / d;
        }
        s.way.spl += 20.0 * (old.max(0.3) / d.max(0.3)).log10();
        s.way.late = d / self.air.speed();
        let f = self.own.row(s.k);
        s.heard = s.way.spl.max(if f.body > 0.0 { f.spl + s.db - 12.0 } else { UNHEARD });
    }
    fn placing(&self, s: &Slot) -> Placing {
        let p = self.placed(s);
        let l = self.levels.of(s.row.family) * self.let_out(s.how.layer);
        Placing { gain: p.gain * l, body: p.body * l, send: p.send * l, bloom: p.bloom * l, lfe: p.lfe * l, ..p }
    }
    fn placed(&self, s: &Slot) -> Placing {
        if s.how.screen {
            return Placing { dir: Vec3::Z, gain: crate::dsp::gain(SCREEN_DBFS - NOMINAL), own: true, ..crate::mixer::HERE };
        }
        let f = self.own.row(s.k);
        let ear = if s.row.family == Family::Gate && !s.how.looped { self.ear.minding() } else { self.ear };
        if s.how.with.is_some() {
            let gain = ear.gain(s.way.spl);
            let body = if f.body > 0.0 { ear.gain(s.way.spl - 12.0) * f.body } else { 0.0 };
            let wide = (0.5 * f.width / WITHIN).atan();
            return Placing { dir: s.way.dir, gain, body, cut: s.way.cut, late: 0.0, wide, send: 0.0, bloom: gain * f.bloom, lfe: gain * f.low, own: true };
        }
        let gain = if f.air > 0.0 { ear.gain(s.way.spl) * f.air } else { 0.0 };
        let body = if f.body > 0.0 { ear.gain(f.spl + s.db - 12.0) * f.body } else { 0.0 };
        let echo = if f.air > 0.0 && self.air.carries() { ear.gain(s.way.spl + 6.0 * s.way.hidden) * f.echo * 0.5 } else { 0.0 };
        // (How wide it looks from here, by where it is: at one's hand a thing of a metre is as wide as a gate from ten.)
        let wide = if f.width > 0.0 { (0.5 * f.width / (s.way.late * self.air.speed()).max(0.3)).atan().min(1.2) } else { 0.0 };
        let bloom = if f.bloom > 0.0 && f.air > 0.0 && self.air.carries() { ear.gain(s.way.spl) * f.bloom } else { 0.0 };
        Placing { dir: s.way.dir, gain, body, cut: s.way.cut, late: s.way.late.min(LATEST), wide, send: echo, bloom, lfe: gain * f.low, own: f.air <= 0.0 }
    }
    /// What a sound of a layer is multiplied by: whether it is heard at all, and how it is brought to another way's loudness.
    fn let_out(&self, l: Layer) -> f32 {
        self.layers.gain(l) * self.own.brought.filter(|b| b.0.has(l)).map_or(1.0, |b| crate::dsp::gain(b.1))
    }
    fn spl(&self, name: &str) -> f32 {
        self.own.named(name).spl
    }
    /// The wide sounds from the land round the ear, their levels and sides.
    fn wide(&mut self, m: &Moment, high: f32, dt: f32) {
        let Some(r) = self.ring else { return };
        let aloft = 1.0 / (1.0 + (high.max(0.0) / 30.0).powf(1.3));
        let ground = 20.0 * aloft.max(1e-6).log10();
        let v = self.wind.speed;
        let air = self.air.impedance_db();
        let mut wind_h = beds::heard(&r, Spread::Area(beds::anywhere, 1e9, 0.0));
        let up = self.wind.from;
        for s in &mut wind_h.sides {
            s.1 *= (1.0 + 0.6 * s.0.dot(up)).powi(2) / 1.18;
        }
        wind_h.db = 18.0 + self.spl("wind") + 40.0 * v.max(0.5).log10();
        let drives = std::array::from_fn(|s| Drive { a: v, b: gust_at(self.now, &self.wind, wind_h.sides[s].0 * WIND_FAR), ..Drive::default() });
        self.bed(WIND, wind_h, air, |_, seed| Gen::Wind(WindGen::new(seed, v)), drives);
        self.leaves(&r, air + ground, m.season);
        self.waters(&r, air + ground, v);
        self.choruses(&r, m, air + ground, dt);
    }
    fn choruses(&mut self, r: &Ring, m: &Moment, base: f32, dt: f32) {
        let rich = 0.5 + 0.5 * self.living.richness;
        for i in 0..CROWDS {
            let Some(c) = self.living.crowd(i) else {
                self.bed(CHORUSES + i, beds::NONE, 0.0, |_, _| Gen::Silent, [Drive::default(); STREAMS]);
                continue;
            };
            let on = life::activity(c.class, c.active, m) * rich;
            let (hush, over) = if c.class == life::Class::Frog { (120.0, 0.0) } else { (150.0, 0.4) };
            let h = beds::over_area(r, |p| self.living.crowded(i, p), hush, over);
            let db = base + self.spl("chorus") + 20.0 * (c.level / 0.07).log10() + 10.0 * on.max(1e-6).log10() - self.beside(i, dt);
            let pace = life::pace(c.warmth, m.celsius);
            let (call, many) = (c.call, c.many as usize);
            self.bed(CHORUSES + i, if on > 0.01 { h } else { beds::NONE }, db, |_, seed| Gen::Chorus(Chorus::new(call, many.div_ceil(STREAMS).max(1), seed ^ c.seed, crate::RATE)), [Drive { a: pace, ..Drive::default() }; STREAMS]);
        }
        for i in 0..HUMS {
            let Some(d) = self.living.drone(i) else {
                self.bed(DRONES + i, beds::NONE, 0.0, |_, _| Gen::Silent, [Drive::default(); STREAMS]);
                continue;
            };
            let (kind, (hush, over), on) = match d {
                life::DroneOf::Bees(hz) => (DroneKind::Bees(hz), (30.0, 0.5), life::activity(life::Class::Insect, Active::Day, m)),
                life::DroneOf::Bladders(p) => (DroneKind::Bladders(p), (150.0, 0.5), 1.0),
                life::DroneOf::Pipes(p, q) => (DroneKind::Pipes(p, q), (250.0, 0.0), 1.0),
            };
            let h = beds::over_area(r, |p| self.living.hums(i, p), hush, over);
            let db = base + self.spl("drone") + 10.0 * (on * rich).max(1e-6).log10();
            let w = self.wind.speed;
            self.bed(DRONES + i, if on > 0.01 { h } else { beds::NONE }, db, |_, seed| Gen::Drone(crate::made::Drone::new(kind, seed, crate::RATE)), [Drive { a: w, ..Drive::default() }; STREAMS]);
        }
    }
    /// One wide sound: begun where it is heard, its sides and level kept, let go where it is not.
    fn bed(&mut self, b: usize, h: Heard, db: f32, make: impl Fn(usize, u32) -> Gen, drives: [Drive; STREAMS]) {
        let (less, cut) = self.kept_out();
        let spl = h.db + db - less;
        let heard = spl > 0.0 && self.air.carries();
        self.bed_db[b] = if heard { spl } else { UNHEARD };
        self.wide_now[b] = h;
        // (The wide sounds are all the planet's own.)
        let l = self.levels.of(Family::Wind) * self.let_out(self.wide_of(b).0);
        let sides = Sides {
            // (As loud from one side as from two or from all four: their powers add up. A water is let out as a point as loud; what is all round one, 6 dB under it.)
            sides: h.sides.map(|(dir, share)| (dir, if (SURF..=RIVER).contains(&b) { 1.0 } else { 0.5 } * share.max(0.0).sqrt())),
            spread: h.spread,
            gain: if heard { self.ear.gain(spl) * l } else { 0.0 },
            cut: self.air.keeps(h.far.max(1.0)).min(cut),
            send: if heard { self.ear.gain(spl) * 0.15 * l } else { 0.0 },
            lfe: if heard { self.ear.gain(spl) * 0.2 * l } else { 0.0 },
        };
        if heard && !self.beds_on[b] {
            let seed = self.wides.whole();
            // (A recording in its place: each side at another place in it, so that they are not one.)
            let recorded = self.own.recorded.get(b).copied().flatten();
            let gens: [Gen; STREAMS] = std::array::from_fn(|k| match recorded {
                Some(clip) => Gen::Clip(ClipPlay { clip, at: k as f64 / STREAMS as f64 * self.clips.pcm.get(clip).map_or(0.0, |p| p.len() as f64), pitch: 1.0, looped: true }),
                None => make(k, seed.wrapping_add(k as u32 * 7919)),
            });
            self.beds_on[b] = true;
            crate::mixer::bed(b, gens, sides).for_each(|o| self.send(o));
        } else if self.beds_on[b] {
            self.send(Order::BedSides(b, sides));
            self.send(Order::BedDrive(b, drives));
            if !heard {
                self.beds_on[b] = false;
                self.send(Order::BedStop(b));
            }
        }
    }
    /// Each singer's phrases, as often as it sings now; one of its own, from one of them.
    fn life_calls(&mut self, m: &Moment, dt: f32) {
        let rich = 0.5 + 0.5 * self.living.richness;
        self.due.clear();
        self.living.calls(dt, &mut self.stream, |s| s.rate / 60.0 * life::activity(s.class, s.active, m) * rich, &mut self.due);
        for i in 0..self.due.len() {
            let (s, at) = self.due[i];
            let level = life::song(s.kind).3;
            let far = life::song(s.kind).2;
            let (name, db) = if far { ("call", 20.0 * (level / 1.0).log10()) } else { ("song", 20.0 * (level / 0.1).log10()) };
            let pitch = s.pitch * (0.97 + 0.06 * self.stream.share() as f32);
            let seed = s.seed ^ self.stream.whole();
            let how = How { layer: Layer::sung(s.class), voice: Voice::Song(s.kind), ..How::of(named(name), false) };
            let source = self.sung(&s, pitch, seed);
            self.start(named(name), Some(at), db, source, how);
        }
    }

    /// What the wind blows through where it is loudest.
    fn loudest_through(&self) -> Option<Through> {
        let sides = &self.wide_now[LEAVES].sides;
        self.through.iter().zip(sides).max_by(|a, b| a.1.1.total_cmp(&b.1.1)).and_then(|t| *t.0)
    }
    /// A wide sound's layer, its row, what calls in it.
    fn wide_of(&self, b: usize) -> (Layer, &'static Row, Voice) {
        let drone = |d: &life::DroneOf| match d {
            life::DroneOf::Bees(_) => (Layer::Insects, Voice::Bees),
            life::DroneOf::Bladders(_) => (Layer::Strange, Voice::Bladders),
            life::DroneOf::Pipes(..) => (Layer::Strange, Voice::Pipes),
        };
        let (name, (layer, voice)) = match b {
            WIND => ("wind", (Layer::Wind, Voice::None)),
            LEAVES => ("leaves", (Layer::Leaves, self.loudest_through().map_or(Voice::None, Voice::Blown))),
            SURF => ("surf", (Layer::Water, Voice::None)),
            SEA => ("sea", (Layer::Water, Voice::None)),
            RIVER => ("river", (Layer::Water, Voice::None)),
            CHORUSES..DRONES => ("chorus", self.living.crowd(b - CHORUSES).map_or((Layer::Strange, Voice::None), |c| (Layer::sung(c.class), Voice::Chorus(c.kind)))),
            _ => ("drone", self.living.drone(b - DRONES).as_ref().map_or((Layer::Strange, Voice::None), drone)),
        };
        (layer, named(name), voice)
    }
    /// All that plays now, as it reaches the ear, the wide sounds first: for a tool that shows it.
    pub fn told(&self) -> Vec<Told> {
        let wide = (0..BEDS).filter(|b| self.bed_db[*b] > 0.0).map(|b| {
            let ((layer, row, voice), h, spl) = (self.wide_of(b), self.wide_now[b], self.bed_db[b]);
            // (Past any ticket's: those are counted from 1.)
            Told { id: u32::MAX - b as u32, layer, row, voice, place: Place::Round(h.sides, h.spread, h.far), spl, open: spl, played: self.layers.has(layer) }
        });
        let points = self.slots.iter().filter(|s| !s.how.screen).map(|s| {
            let from = if s.how.with.is_some() { Vec3::ZERO } else { self.here };
            let place = s.at.map_or(Place::Here, |at| Place::At(at - from));
            let open = s.at.filter(|_| s.how.with.is_none()).map_or(s.heard, |at| way(at - self.here, self.own.row(s.k).spl + s.db, self.own.row(s.k).width, &self.air, &crate::place::Nothing).spl);
            Told { id: s.ticket, layer: s.how.layer, row: s.row, voice: s.how.voice, place, spl: s.heard, open, played: s.playing.is_some() && self.layers.has(s.how.layer) }
        });
        wide.chain(points).collect()
    }
}
