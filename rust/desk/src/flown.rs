//! A world made from its seed, flown over freely from its ground to space, or walked on: all of it, its land, its sky and its light, by our own rules.
use std::time::{Duration, Instant};

use base::jobs::Pool;
use draw::given::Given;
use draw::ground::{MOST, SQUARES};
use draw::programs::Trust;
use draw::scene::Scene;
use world::moment::{At, Back, Chart, LOOKS, Moment, Over, View, When};
use world::pieces::{Detail, Land};
use world::worlds::{Eye, Which};

use crate::card::Card;
use crate::fly::WIDE;
use crate::made::{LONG, Made};
use crate::open;
use crate::start::From;

/// How far the squares reach round an eye, times their own: as far as the finest pieces are drawn (today's reachFor).
const REACH: f64 = 4.2353;
/// What hands ask in a beat: to the right, up, ahead, each from -1 to 1; by how much faster.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    pub go: [f64; 3],
    pub fast: f64,
}

pub struct Flown {
    made: Made,
    pub over: Over,
    pub at: At,
    pub walks: bool,
    /// Who walks, while on foot.
    walking: crate::walking::Walking,
    /// Its beats, and what was asked in each while that is kept.
    paced: crate::walking::Paced,
    wide: f32,
    when: When,
    pace: f64,
    still: bool,
    pub moment: Moment,
    began: Instant,
    last: Instant,
    /// Its trees, grown as it is flown over.
    forest: crate::forest::Forest,
    /// Every tree near made at once: while all of it is waited for.
    whole: bool,
    /// Its land alone, no tree on it: for what is told of the land.
    pub bare: bool,
    /// Its woods' colours from afar were given (a view's): its own trees' are not told over them.
    pub crowns_told: bool,
}

fn scene_of(card: &Card, pool: &Pool, over: &Over, window: ([u32; 2], wgpu::TextureFormat), trust: Trust) -> Result<Scene, String> {
    let kind = if over.light.sky.airless() { "airless" } else { "living" };
    let mut scene = open::opened(card, pool, Given::empty(window.0, kind), window.1, trust)?;
    scene.over(&card.device, &card.queue, over)?;
    Ok(scene)
}

impl Flown {
    /// A world waited for, and the scene it is drawn in.
    pub fn new(card: &Card, pool: &Pool, which: Which, from: &From, window: ([u32; 2], wgpu::TextureFormat), trust: Trust) -> Result<(Flown, Scene), String> {
        let began = Instant::now();
        let (made, place) = Made::new(which, from.gate, SQUARES, pool)?;
        let over = Over::new(place.clone(), Land::new(&place, Detail::default())).ok_or("its system cannot say where it is")?;
        println!("its world in {:.2} s", began.elapsed().as_secs_f64());
        let scene = scene_of(card, pool, &over, window, trust)?;
        let [x, z, high, yaw, pitch] = from.place;
        let at = match from.at {
            Some([x, y, z, high, yaw, pitch]) => At { up: [x, y, z], y: high, yaw, pitch, roll: 0.0 },
            None => At::on_chart(&Chart::default(), [x, z], high, yaw.to_radians(), pitch.to_radians(), over.radius()),
        };
        let wide = from.wide.map_or(WIDE.to_radians().tan(), |w| w as f32);
        let when = When { time: from.time(&place.gate.env.day), since: 0.0, forced: from.weather() };
        let (still, moment, last) = (from.now.is_some(), Moment::default(), Instant::now());
        let forest = crate::forest::Forest::new(&place, pool);
        Ok((Flown { made, over, at, walks: false, walking: Default::default(), paced: Default::default(), wide, when, pace: from.pace, still, moment, began, last, forest, whole: false, bare: false, crowns_told: false }, scene))
    }

    /// On another card, the last one lost: its land to be made again, its light read again.
    pub fn again(&mut self, card: &Card, pool: &Pool, window: ([u32; 2], wgpu::TextureFormat), trust: Trust) -> Result<Scene, String> {
        self.over.land = Land::new(self.over.place(), Detail::default());
        self.over.back = Back::default();
        let mut scene = scene_of(card, pool, &self.over, window, trust)?;
        if let Some(g) = &self.over.light.galaxy {
            scene.stars(&card.device, &card.queue, g)?;
        }
        Ok(scene)
    }
    /// So many hours of its clock later.
    pub fn later(&mut self, hours: f64) {
        self.when.time += hours / 24.0 * self.over.place().gate.env.day.minutes * 60_000.0;
    }
    pub fn turn(&mut self, x: f64, y: f64, wide: u32) {
        let each = 2.0 * f64::from(self.wide) / f64::from(wide);
        self.at.yaw -= x * each;
        self.at.pitch = (self.at.pitch + y * each).clamp(-LOOKS, LOOKS);
    }
    /// Its world's time, ms.
    pub fn now(&self) -> f64 {
        self.when.time
    }
    /// How high over the ground, m.
    pub fn high(&self) -> f64 {
        self.at.y - self.over.under.high
    }
    /// Carried on, by whole beats of 1/120 s however long the frame was: on foot along the ground; flying as fast as it is high.
    pub fn go(&mut self, h: &Hands, speed: f64, s: f64) {
        for _ in 0..self.paced.due(s) {
            self.paced.note(h, &self.at, (speed, self.walks));
            self.one(h, speed, crate::walking::BEAT);
        }
    }
    /// What is asked kept from now on, beat by beat; and what was kept, as a file's bytes.
    pub fn keep(&mut self) {
        self.paced.keep();
    }
    pub fn kept(&self) -> Vec<u8> {
        self.paced.written()
    }
    /// Asks kept before played again, beat by beat: the same from the same place ends at the same place, to the bit.
    pub fn play(&mut self, bytes: &[u8]) {
        for (h, [yaw, pitch], (speed, walks)) in crate::walking::asked(bytes) {
            if walks != self.walks {
                self.walk();
            }
            (self.at.yaw, self.at.pitch) = (yaw, pitch);
            self.one(&h, speed, crate::walking::BEAT);
        }
    }
    /// One beat.
    fn one(&mut self, h: &Hands, speed: f64, s: f64) {
        if self.walks {
            self.over.follow(&mut self.at);
            return self.afoot(h, s);
        }
        if h.go != [0.0; 3] {
            let by = speed * h.fast * self.high().max(20.0) * s;
            let r = self.over.radius();
            let [right, up, ahead] = h.go.map(|v| v * by);
            self.at = self.at.flown(&self.over.under.chart, [right, up, ahead], r);
        }
        self.over.follow(&mut self.at);
        if let Some(squares) = self.made.squares()
            && let Some(ground) = self.over.under.floor(self.at.up, squares)
        {
            // (On foot on it; flying never in it.)
            self.at.y = self.at.y.max(ground + crate::walking::EYES);
        }
    }
    /// On foot: carried on over the land as it is drawn and what lies on it (`walking.rs`).
    fn afoot(&mut self, h: &Hands, s: f64) {
        let Some(squares) = self.made.squares() else { return };
        let place = self.over.place().clone();
        let things = (!self.bare).then(|| self.forest.things());
        self.at = self.walking.step((&place, squares, &mut self.over.under), things, &self.at, h, s);
    }
    /// On foot, or flying again from there.
    pub fn walk(&mut self) {
        self.walks = !self.walks;
        self.walking = Default::default();
    }

    /// A beat of it: what was made taken in, its moment told, the frame before it begun. False: something it is drawn with is not there yet.
    pub fn beat(&mut self, card: &Card, pool: &Pool, scene: &mut Scene, encoder: &mut wgpu::CommandEncoder, s: f64) -> Result<bool, String> {
        if let Some(g) = self.made.stars() {
            scene.stars(&card.device, &card.queue, &g)?;
            self.over.light.galaxy = Some(g);
        }
        let size = scene.size();
        let view = View { walks: self.walks, wide: self.wide, tall: size[1] as f32 / size[0] as f32, across: size[0] };
        let (place, r) = (self.over.place().clone(), self.over.radius());
        let on = Eye { at: place.globe.to_map(self.at.up).map(|v| v * (1.0 + self.at.y / r)), high: self.high().max(0.0), reach: REACH };
        self.made.beat(on, &self.over.land.wanted, pool);
        let squares = self.made.squares().ok_or("no world")?;
        let seen = self.over.seen(&self.at, &view);
        self.over.land.beat(&place, squares, &seen, self.began.elapsed().as_secs_f64(), MOST);
        if !scene.land(&card.queue, encoder, &place, squares, &self.over.land) {
            return Ok(false);
        }
        if !self.still {
            self.when.time += s * 1000.0 * self.pace;
        }
        self.when.since = s;
        // (The sun's maps of its trees: drawn again as they come.)
        (self.over.suns.on, self.over.suns.stood) = (!self.bare, self.forest.stood());
        self.over.at(&self.at, &view, squares, &self.when, &mut self.moment);
        let there = scene.told(&card.queue, encoder, &self.moment, &self.over.shade);
        // (Its trees: a metre's pixels a metre away, the year's moment for its north and how much later its south's.)
        let focal = f64::from(size[0]) / (2.0 * f64::from(self.wide));
        let year = (self.over.light.hour.season + 0.25, self.over.light.sky.tones.later());
        if !self.bare {
            self.forest.beat((card, scene, pool), (&place, squares), (&self.at, &self.over.under.chart, &seen), (focal, self.high()), year, (self.whole, &self.over.suns.draws, self.over.back.ground.is_some()));
            // (The woods' colour from afar: its own trees', once their pictures are read, unless a view's was asked for.)
            if let Some(c) = self.forest.crowns().filter(|_| !self.crowns_told) {
                self.over.light.crowns = Some(c);
            }
        }
        Ok(there)
    }
    /// The seconds since it was last asked.
    pub fn since(&mut self) -> f64 {
        let s = self.last.elapsed().as_secs_f64();
        self.last = Instant::now();
        s.min(0.25)
    }

    /// All it wants waited for: its land whole, its light read back, the eye settled.
    pub fn settled(&mut self, card: &Card, pool: &Pool, scene: &mut Scene) -> Result<(), String> {
        let from = Instant::now();
        // (Its trees first, grown on the pool's threads: no beat goes by meanwhile, each is a second of its clock here.)
        while !self.bare && self.forest.waits() && from.elapsed() < LONG {
            self.forest.taken(card, scene);
            std::thread::sleep(Duration::from_millis(1));
        }
        let mut still = 0;
        self.whole = true;
        while still < 40 {
            let mut encoder = card.device.create_command_encoder(&Default::default());
            self.began -= Duration::from_secs(1);
            let there = self.beat(card, pool, scene, &mut encoder, 1.0)?;
            card.queue.submit([encoder.finish()]);
            scene.sent(&mut self.over.back);
            card.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
            // (Its far trees' tiles come from the jobs' threads: given a moment, so that few beats go by meanwhile.)
            let afield = !self.bare && self.forest.waits_afield();
            if afield {
                std::thread::sleep(Duration::from_millis(5));
            }
            let waits = afield
                || !there || self.made.waits() || self.over.land.waiting() > 0 || self.over.back.light.is_none() || self.over.back.read.is_none() || self.over.back.ground.is_none();
            still = if waits { 0 } else { still + 1 };
            if from.elapsed() > LONG {
                return Err(format!("{} pieces still wait", self.over.land.waiting()));
            }
        }
        self.whole = false;
        println!("all of it in {:.2} s", from.elapsed().as_secs_f64());
        Ok(())
    }
}
