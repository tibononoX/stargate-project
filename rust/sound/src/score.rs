//! What is heard, on the game's side: each sound's way to the ear worked out, the loudest at the ear keeping their voices (the rest counted, not
//! played), the wide sounds placed from the land, the living things calling as their hour and warmth say; all sent to the mixer as orders.
use std::sync::Arc;

use base::glam::Vec3;
use base::stream::Stream;
use rules::environment::{Biome, Season, Variant};

use crate::beds::{self, Heard, Land, Ring, Spread};
use crate::blown::{self, Blown, Through};
use crate::calls::{Chorus, Phrase};
use crate::clips::Clips;
use crate::echoes::Room;
use crate::ears::Ears;
use crate::frame::{Frame, KEPT};
use crate::layers::{Layer, Layers, Place, Told, Voice};
use crate::life::{self, Active, Life, Moment};
use crate::loudness::{Ear, NOMINAL, Range, sum};
use crate::made::{ClipPlay, Drive, DroneKind, Gen, Leaves, River, Sea, Surf, Wind as WindGen};
use crate::mixer::{BEDS, LATEST, Order, POINTS, Placing, STREAMS, Sides};
use crate::own::{Own, WIDE, place_of};
use crate::place::{Air, Around, EARTH, UNHEARD, Way, room, way};
use crate::table::{Family, Row, TABLE, row};
use crate::wind::{Spot, Wind, crown, wind};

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
    layer: Layer,
    voice: Voice,
}
impl How {
    fn of(row: &Row, looped: bool) -> How {
        How { looped, screen: false, layer: Layer::of(row), voice: Voice::None }
    }
}
/// The wide sounds' places among the mixer's beds.
const WIND: usize = 0;
const LEAVES: usize = 1;
const SURF: usize = 2;
const SEA: usize = 3;
const RIVER: usize = 4;
const CHORUSES: usize = 5;
const DRONES: usize = 11;
/// s between the place's works.
const ROOM_EVERY: f64 = 1.0;
const RING_EVERY: f64 = 0.5;
/// The interface's sounds: dBFS, and always a voice.
const SCREEN_DBFS: f32 = -24.0;
const SCREEN_HEARD: f32 = 200.0;
/// So many sounds counted at once (those without a voice wait for one).
const COUNTED: usize = 64;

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
    /// The player's volumes, applied at each sound's next placing.
    pub levels: Levels,
    /// The layers heard: all of them, but in a tool. One silenced is worked out as ever, and the ear used to it.
    pub layers: Layers,
    /// What it is heard by over the table's and the code's: what was saved; what a tool tries (`heard_by`).
    own: Own,
    /// The voice of the wind that plays now, where there are such; the wind it plays by: the crowns' own, where trees shelter the ear.
    through: Option<Through>,
    crowns: f32,
    pub ear: Ear,
    pub ears: Ears,
    clips: Arc<Clips>,
    frame: Option<Frame>,
    here: Vec3,
    /// Where the singers were placed round.
    here_placed: Vec3,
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
    life: Life,
    calls: Vec<f64>,
    places: Vec<[Vec3; 4]>,
    ring: Option<Ring>,
    pub wind: Wind,
    now: f64,
    room_at: f64,
    ring_at: f64,
    tickets: u32,
    stream: Stream,
    /// The wide sounds' own: one begun again leaves the singers' as it was, so that two hearings of one place stay in step.
    wides: Stream,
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
            levels: Levels::default(),
            layers: Layers::ALL,
            own: Own::default(),
            through: None,
            crowns: 0.0,
            ear: Ear::new(range),
            ears,
            clips,
            frame: None,
            here: Vec3::ZERO,
            here_placed: Vec3::ZERO,
            air: EARTH,
            slots: Vec::with_capacity(COUNTED),
            voices: [None; POINTS],
            beds_on: [false; BEDS],
            bed_db: [UNHEARD; BEDS],
            wide_now: [beds::NONE; BEDS],
            lasting: UNHEARD,
            silent: false,
            life: Life::default(),
            calls: Vec::new(),
            places: Vec::new(),
            ring: None,
            wind: Wind { speed: 0.0, from: Vec3::ZERO },
            now: 0.0,
            room_at: -1.0,
            ring_at: -1.0,
            tickets: 0,
            stream: Stream::new(7, 3),
            wides: Stream::new(7, 4),
            unplayed: 0,
        }
    }
    fn send(&mut self, o: Order) {
        // (The ring full: the mixer is behind; what is dropped is said again next beat.)
        let _ = self.tx.push(o);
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
        self.ears = ears;
        self.slots.clear();
        self.voices = [None; POINTS];
        self.beds_on = [false; BEDS];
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
        self.life = life::life_of(w.biome, w.variant, w.lives, w.habitability, w.seed);
        self.calls = self.life.singers.iter().map(|_| 0.0).collect();
        self.places = self.life.singers.iter().map(|_| [Vec3::ZERO; 4]).collect();
        for b in 0..BEDS {
            if self.beds_on[b] {
                self.send(Order::BedStop(b));
                self.beds_on[b] = false;
            }
        }
        (self.stream, self.wides) = (Stream::new(w.seed, 9), Stream::new(w.seed, 10));
        self.ring = None;
        self.place_singers();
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
    fn start(&mut self, row: &'static Row, at: Option<Vec3>, db: f32, source: Gen, how: How) -> Ticket {
        self.tickets = self.tickets.wrapping_add(1);
        let ticket = self.tickets;
        let long = match &source {
            Gen::Clip(c) => f64::from(self.clips.seconds(c.clip) / c.pitch.max(0.1)),
            Gen::Phrase(p) => f64::from(p.length()),
            Gen::Hit(_) => 2.0,
            _ => f64::INFINITY,
        };
        if self.slots.len() >= COUNTED {
            self.unplayed += 1;
            return Ticket(ticket);
        }
        let mut s = Slot { ticket, row, k: place_of(row), at, db, way: Way { spl: UNHEARD, dir: Vec3::Z, cut: 20_000.0, late: 0.0, hidden: 0.0 }, heard: UNHEARD, playing: None, ends: self.now + long, how };
        self.place_one(&mut s, &crate::place::Nothing);
        let Some(v) = self.voice_for(s.heard) else {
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
    /// A voice for a sound heard at `heard`: a free one, or the quietest's if it is quieter.
    fn voice_for(&mut self, heard: f32) -> Option<usize> {
        if let Some(v) = self.voices.iter().position(|v| v.is_none()) {
            return Some(v);
        }
        let (v, quiet) = self.voices.iter().enumerate().filter_map(|(v, t)| t.and_then(|t| self.slots.iter().find(|s| s.ticket == t)).map(|s| (v, s.heard))).min_by(|a, b| a.1.total_cmp(&b.1))?;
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
    /// What is heard now: the ear moved and turned, each sound's way, the place's echoes, the wide sounds, the living things.
    pub fn beat(&mut self, now: f64, l: &Listener, around: &dyn Around, land: &dyn Land, moment: &Moment, spot: &Spot) {
        let dt = (now - self.now).clamp(0.0, 0.5) as f32;
        self.now = now;
        self.air = l.air;
        let moved_far = self.frame.is_none_or(|f| f.local(l.at).length() > KEPT as f32);
        if moved_far {
            // (What was placed in the old frame is placed again in the new one.)
            let new = Frame::at(l.at, l.up);
            if let Some(old) = self.frame {
                for s in &mut self.slots {
                    s.at = s.at.map(|p| new.local(old.planet(p)));
                }
                for p in self.places.iter_mut().flatten() {
                    *p = new.local(old.planet(*p));
                }
            }
            self.frame = Some(new);
        }
        let Some(frame) = self.frame else { return };
        self.here = frame.local(l.at);
        if moved_far {
            self.here_placed = self.here;
        }
        if (self.here - self.here_placed).length() > 150.0 {
            self.place_singers();
        }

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
            self.ring = Some(beds::ring(land));
        }
        self.ended();
        // (A tenth of the sounds a beat asks what hides them.)
        let n = self.slots.len();
        let first = (now * 60.0) as usize % 6;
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
        self.wide(moment, spot.high);
        self.life_calls(moment, dt);
        // (The ear gets used to what lasts, its loops and the wide sounds: not to a bang, nor to the interface.)
        let lasting = self.slots.iter().filter(|s| s.how.looped && !s.how.screen).map(|s| s.heard);
        self.lasting = sum(lasting.chain(self.bed_db.iter().copied()));
        self.ear.hear(self.lasting, dt);
    }
    /// Those whose time is over let go.
    fn ended(&mut self) {
        let now = self.now;
        let mut i = 0;
        while i < self.slots.len() {
            let s = self.slots[i];
            if !s.how.looped && now > s.ends + 0.25 + f64::from(s.way.late) {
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
        s.way = match s.at {
            Some(at) => way(at - self.here, spl, f.width, &self.air, around),
            None => Way { spl: if self.air.carries() { spl - 6.0 } else { UNHEARD }, dir: Vec3::Z, cut: 20_000.0, late: 0.0, hidden: 0.0 },
        };
        s.heard = s.way.spl.max(if f.body > 0.0 { spl - 12.0 } else { UNHEARD });
    }
    /// The way kept, its direction and loudness by where it is now (as one walks between two looks at what hides it).
    fn redirect(&self, s: &mut Slot) {
        let Some(at) = s.at else { return };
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
        Placing { gain: p.gain * l, body: p.body * l, send: p.send * l, lfe: p.lfe * l, ..p }
    }
    fn placed(&self, s: &Slot) -> Placing {
        if s.how.screen {
            return Placing { dir: Vec3::Z, gain: crate::dsp::gain(SCREEN_DBFS - NOMINAL), ..crate::mixer::HERE };
        }
        let f = self.own.row(s.k);
        let gain = if f.air > 0.0 { self.ear.gain(s.way.spl) * f.air } else { 0.0 };
        let body = if f.body > 0.0 { self.ear.gain(f.spl + s.db - 12.0) * f.body } else { 0.0 };
        let echo = if f.air > 0.0 && self.air.carries() { self.ear.gain(s.way.spl + 6.0 * s.way.hidden) * f.echo * 0.5 } else { 0.0 };
        Placing { dir: s.way.dir, gain, body, cut: s.way.cut, late: s.way.late.min(LATEST), spread: (f.width / (s.way.late * self.air.speed()).max(1.0)).min(1.0), send: echo, lfe: gain * f.low }
    }
    /// What a sound of a layer is multiplied by: whether it is heard at all, and how it is brought to another way's loudness.
    fn let_out(&self, l: Layer) -> f32 {
        self.layers.gain(l) * self.own.brought.filter(|b| b.0 == l).map_or(1.0, |b| crate::dsp::gain(b.1))
    }
    fn spl(&self, name: &str) -> f32 {
        self.own.named(name).spl
    }
    /// The wide sounds from the land round the ear, their levels and sides.
    fn wide(&mut self, m: &Moment, high: f32) {
        let Some(r) = self.ring else { return };
        let aloft = 1.0 / (1.0 + (high.max(0.0) / 30.0).powf(1.3));
        let ground = 20.0 * aloft.max(1e-6).log10();
        let v = self.wind.speed;
        let air = self.air.impedance_db();
        let mut wind_h = beds::heard(&r, Spread::Area(beds::anywhere, 1e9, 0.0));
        let up = self.wind.from;
        for s in &mut wind_h.sides {
            s.1 *= 1.0 + 0.6 * s.0.dot(up);
        }
        wind_h.db = 18.0 + self.spl("wind") + 40.0 * v.max(0.5).log10();
        self.bed(WIND, wind_h, air, 0.0, |seed| Gen::Wind(WindGen::new(seed, v)), Drive { a: v, ..Drive::default() });
        self.leaves(&r, air + ground, m.season);
        let heavy = (0.3 + 0.05 * v).min(1.0);
        let surf = beds::heard(&r, Spread::Line(|p| if p.water == beds::Water::Sea { 1.0 } else if p.water == beds::Water::Lake { 0.15 } else { 0.0 }));
        self.bed(SURF, surf, air + ground + self.spl("surf") + 6.0 * (heavy - 0.5), 0.0, |seed| Gen::Surf(Surf::new(seed, 9.0, heavy)), Drive { a: heavy, ..Drive::default() });
        let sea = beds::heard(&r, Spread::Area(beds::shore, 300.0, 1.0));
        self.bed(SEA, sea, air + ground + self.spl("sea"), 0.0, |seed| Gen::Sea(Sea::new(seed, 9.0, crate::RATE)), Drive::default());
        let river = beds::heard(&r, Spread::Line(beds::river));
        self.bed(RIVER, river, air + ground + self.spl("river"), 0.0, |seed| Gen::River(River::new(seed, 0.6, crate::RATE)), Drive { a: 0.6, ..Drive::default() });
        self.choruses(&r, m, air + ground);
    }
    /// What the wind blows through: today's one hiss, or, where it has them, its cover's own voice (one for all the land near, not yet each side's).
    fn leaves(&mut self, r: &Ring, base: f32, season: Option<Season>) {
        let through = blown::most(r).map(|t| t.in_season(season)).filter(|t| self.own.voice(*t).is_some());
        if through != self.through && self.beds_on[LEAVES] {
            self.beds_on[LEAVES] = false;
            self.send(Order::BedStop(LEAVES));
        }
        self.through = through;
        let v = if through.is_some() { self.crowns } else { self.wind.speed };
        let much = |p: &beds::Patch| blown::at(p).filter(|_| through.is_some()).map_or(p.trees + 0.3 * p.grass, |t| t.1);
        let voice = through.and_then(|t| self.own.voice(t));
        let make = |seed| voice.map_or_else(|| Gen::Leaves(Leaves::new(seed, v, crate::RATE)), |n| Gen::Blown(Blown::new(n, seed, v, crate::RATE)));
        let db = base + self.spl("leaves") + 20.0 + 30.0 * v.max(0.5).log10();
        self.bed(LEAVES, beds::over_area(r, much, 60.0, 1.0), db, 0.0, make, Drive { a: v, ..Drive::default() });
    }
    fn choruses(&mut self, r: &Ring, m: &Moment, base: f32) {
        let rich = 0.5 + 0.5 * self.life.richness;
        for i in 0..(DRONES - CHORUSES) {
            let Some(c) = self.life.choruses.get(i).copied() else {
                self.bed(CHORUSES + i, beds::NONE, 0.0, 0.0, |_| Gen::Silent, Drive::default());
                continue;
            };
            let on = life::activity(c.class, c.active, m) * rich;
            let from = if c.class == life::Class::Frog { Spread::Area(beds::wet, 120.0, 0.0) } else { Spread::Area(beds::green, 150.0, 0.4) };
            let h = beds::heard(r, from);
            let db = base + self.spl("chorus") + 20.0 * (c.level / 0.07).log10() + 10.0 * on.max(1e-6).log10();
            let pace = life::pace(c.warmth, m.celsius);
            let (call, many) = (c.call, c.many as usize);
            self.bed(CHORUSES + i, if on > 0.01 { h } else { beds::NONE }, db, 0.0, |seed| Gen::Chorus(Chorus::new(call, many.div_ceil(STREAMS).max(1), seed ^ c.seed, crate::RATE)), Drive { a: pace, ..Drive::default() });
        }
        for i in 0..(BEDS - DRONES) {
            let Some(d) = self.life.drones.get(i).copied() else {
                self.bed(DRONES + i, beds::NONE, 0.0, 0.0, |_| Gen::Silent, Drive::default());
                continue;
            };
            let (kind, from, on) = match d {
                life::DroneOf::Bees(hz) => (DroneKind::Bees(hz), Spread::Area(beds::green, 30.0, 0.5), life::activity(life::Class::Insect, Active::Day, m)),
                life::DroneOf::Bladders(p) => (DroneKind::Bladders(p), Spread::Area(beds::trees, 150.0, 0.5), 1.0),
                life::DroneOf::Pipes(p, q) => (DroneKind::Pipes(p, q), Spread::Area(beds::anywhere, 250.0, 0.0), 1.0),
            };
            let h = beds::heard(r, from);
            let db = base + self.spl("drone") + 10.0 * (on * rich).max(1e-6).log10();
            let w = self.wind.speed;
            self.bed(DRONES + i, if on > 0.01 { h } else { beds::NONE }, db, 0.0, |seed| Gen::Drone(crate::made::Drone::new(kind, seed, crate::RATE)), Drive { a: w, ..Drive::default() });
        }
    }
    /// One wide sound: begun where it is heard, its sides and level kept, let go where it is not.
    fn bed(&mut self, b: usize, h: Heard, db: f32, _: f32, make: impl Fn(u32) -> Gen, drive: Drive) {
        let spl = h.db + db;
        let heard = spl > 0.0 && self.air.carries();
        self.bed_db[b] = if heard { spl } else { UNHEARD };
        self.wide_now[b] = h;
        // (The wide sounds are all the planet's own.)
        let l = self.levels.of(Family::Wind) * self.let_out(self.wide_of(b).0);
        let sides = Sides {
            sides: h.sides,
            spread: h.spread,
            gain: if heard { self.ear.gain(spl) * l } else { 0.0 },
            cut: self.air.keeps(h.far.max(1.0)),
            send: if heard { self.ear.gain(spl) * 0.15 * l } else { 0.0 },
            lfe: if heard { self.ear.gain(spl) * 0.2 * l } else { 0.0 },
        };
        if heard && !self.beds_on[b] {
            let seed = self.wides.whole();
            // (A recording in its place: each side at another place in it, so that they are not one.)
            let recorded = self.own.recorded.get(b).copied().flatten();
            let gens: [Gen; STREAMS] = std::array::from_fn(|k| match recorded {
                Some(clip) => Gen::Clip(ClipPlay { clip, at: k as f64 / STREAMS as f64 * self.clips.pcm.get(clip).map_or(0.0, |p| p.len() as f64), pitch: 1.0, looped: true }),
                None => make(seed.wrapping_add(k as u32 * 7919)),
            });
            self.beds_on[b] = true;
            self.send(Order::Bed(b, gens, sides));
        } else if self.beds_on[b] {
            self.send(Order::BedSides(b, sides));
            self.send(Order::BedDrive(b, drive));
            if !heard {
                self.beds_on[b] = false;
                self.send(Order::BedStop(b));
            }
        }
    }
    /// The singers' places, round where the ear is: birds in the trees, the far beasts far off.
    fn place_singers(&mut self) {
        let here = self.here;
        self.here_placed = here;
        let r = &mut self.stream;
        for (i, s) in self.life.singers.iter().enumerate() {
            for p in self.places[i].iter_mut() {
                let a = r.share() as f32 * std::f32::consts::TAU;
                let d = r.between(f64::from(s.far.0), f64::from(s.far.1)) as f32;
                let up = if s.class == life::Class::Bird { 4.0 + 8.0 * r.share() as f32 } else { 1.0 };
                *p = here + Vec3::new(a.sin() * d, up, a.cos() * d);
            }
        }
    }
    /// Each singer's phrases, as often as it sings now; one of its own, from one of them.
    fn life_calls(&mut self, m: &Moment, dt: f32) {
        let rich = 0.5 + 0.5 * self.life.richness;
        for i in 0..self.life.singers.len() {
            let s = self.life.singers[i];
            let on = life::activity(s.class, s.active, m) * rich;
            let per_s = s.rate / 60.0 * on;
            if per_s <= 0.0 {
                continue;
            }
            self.calls[i] -= f64::from(dt);
            if self.calls[i] > 0.0 {
                continue;
            }
            let next = -(1.0 - self.stream.share()).max(1e-6).ln() / f64::from(per_s);
            self.calls[i] = next;
            let who = (self.stream.share() * f64::from(s.many.min(4))) as usize;
            let at = self.places[i][who.min(3)];
            let level = life::song(s.kind).3;
            let far = life::song(s.kind).2;
            let (name, db) = if far { ("call", 20.0 * (level / 1.0).log10()) } else { ("song", 20.0 * (level / 0.1).log10()) };
            let pitch = s.pitch * (0.97 + 0.06 * self.stream.share() as f32);
            let seed = s.seed ^ self.stream.whole();
            let how = How { layer: Layer::sung(s.class), voice: Voice::Song(s.kind), ..How::of(named(name), false) };
            self.start(named(name), Some(at), db, Gen::Phrase(Phrase::new(s.kind, pitch, seed)), how);
        }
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
            LEAVES => ("leaves", (Layer::Leaves, self.through.map_or(Voice::None, Voice::Blown))),
            SURF => ("surf", (Layer::Water, Voice::None)),
            SEA => ("sea", (Layer::Water, Voice::None)),
            RIVER => ("river", (Layer::Water, Voice::None)),
            CHORUSES..DRONES => ("chorus", self.life.choruses.get(b - CHORUSES).map_or((Layer::Strange, Voice::None), |c| (Layer::sung(c.class), Voice::Chorus(c.kind)))),
            _ => ("drone", self.life.drones.get(b - DRONES).map_or((Layer::Strange, Voice::None), drone)),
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
            let place = s.at.map_or(Place::Here, |at| Place::At(at - self.here));
            let open = s.at.map_or(s.heard, |at| way(at - self.here, self.own.row(s.k).spl + s.db, self.own.row(s.k).width, &self.air, &crate::place::Nothing).spl);
            Told { id: s.ticket, layer: s.how.layer, row: s.row, voice: s.how.voice, place, spl: s.heard, open, played: s.playing.is_some() && self.layers.has(s.how.layer) }
        });
        wide.chain(points).collect()
    }
}
