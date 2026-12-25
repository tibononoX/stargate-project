//! The tunnel one sees between two gates: today's trip (`sim::trip`), stepped by the frames' own time and drawn in the place of the world's
//! frame (`draw::trip`), from the last view of the world left to all white, which the world there comes out of.
use base::bytemuck;
use draw::bound::made;
use draw::scene::Scene;
use draw::trip::{Onto, Shape};
use sim::trip::told::{self, By, Mesh, Room, Step, Target};
use sim::trip::{LINES, Lines, Trip, WORMHOLE, WormholeParams};

use crate::card::Card;

/// How long a world is expected to take before it says, s (today's `voyage.ts`).
pub const EXPECTED: f64 = 8.0;
/// The last view is kept no wider than this, pixels (today's `SEEN`).
const SEEN: u32 = 1600;

/// A way through the galaxy for two gates that have none, light years.
const STRAIGHT: [[f64; 3]; 2] = [[0.0; 3], [8000.0, 0.0, 0.0]];

/// What the tunnel is drawn with, worked out: its tube's corners and triangles, its wall's clouds.
struct Cloth {
    tube: (Vec<f32>, Vec<u16>),
    clouds: Vec<u8>,
}
impl Cloth {
    fn made() -> Cloth {
        Cloth { tube: told::tube(), clouds: sim::trip::clouds::clouds_of(1) }
    }
    /// On this scene's card, once.
    fn put(&self, card: &Card, scene: &mut Scene) {
        let ways = [sim::trip::rings::RINGS.many as u32, sim::trip::rings::ROWS as u32];
        scene.trip_put((&card.device, &card.queue), (&self.tube.0, &self.tube.1), (&self.clouds, sim::trip::clouds::CLOUDS as u32), ways);
    }
}

/// Where a trip is: all white still to come, so much white left over the world there, or over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shows {
    Tunnel,
    White(f32),
    Over,
}
pub struct Tunnelled {
    /// The numbers it is drawn with, and when the lines of a trip's start come: the game's own, or an editor's.
    pub numbers: WormholeParams,
    pub lines: Lines,
    trip: Trip,
    room: Room,
    block: Box<made::Trip>,
    /// The wall's size, once told; whether a frame of it was drawn.
    wall: Option<[u32; 2]>,
    drawn: bool,
    /// What it is drawn with, till it is on the card.
    cloth: Option<Cloth>,
}
impl Tunnelled {
    /// A trip along this way through the galaxy (light years), the same for the same two addresses (`sim::trip::seed_of`).
    pub fn new(way: &[[f64; 3]], seed: u32) -> Tunnelled {
        Tunnelled::with(way, seed, WORMHOLE, EXPECTED, false)
    }
    /// The same by other numbers, a world that takes so long to come, s, and less motion where asked for (`calm`).
    pub fn with(way: &[[f64; 3]], seed: u32, numbers: WormholeParams, expected: f64, calm: bool) -> Tunnelled {
        Tunnelled {
            trip: Trip::new(way, seed, expected, &numbers, calm),
            numbers,
            lines: LINES,
            room: Room::new(true),
            block: Box::new(bytemuck::Zeroable::zeroed()),
            wall: None,
            drawn: false,
            cloth: None,
        }
    }
    /// The tunnel from the world of this seed to that one's, along the way its wormhole goes through the galaxy; a straight one where either has no place
    /// in it: whatever the two are, it hides the world there while it loads.
    pub fn between(here: u32, there: u32) -> Tunnelled {
        let galaxy = rules::galaxy::Galaxy::new();
        // (A canon world's address as the book has it: `dialling::World::of`.)
        let (from, to) = (crate::dialling::World::of(here).address, crate::dialling::World::of(there).address);
        let way = galaxy.place_of_seed(here).and_then(|at| galaxy.wormhole_way(at, &to)).unwrap_or_else(|| STRAIGHT.to_vec());
        Tunnelled::new(&way, sim::trip::seed_of(&from, &to))
    }
    /// The same, with what it is drawn with: all of it worked out ahead, on a job's thread, while the wormhole is open.
    pub fn worked_out(here: u32, there: u32) -> Tunnelled {
        Tunnelled { cloth: Some(Cloth::made()), ..Tunnelled::between(here, there) }
    }
    /// What it is drawn with on this scene's card, if it is not there yet (again where the card was lost).
    fn laid(&mut self, card: &Card, scene: &mut Scene) {
        let cloth = self.cloth.take();
        if !scene.trip_has() {
            cloth.unwrap_or_else(Cloth::made).put(card, scene);
        }
    }
    /// Whether a frame of it was drawn.
    pub fn shown(&self) -> bool {
        self.drawn
    }
    /// How it stands, for what it sounds like.
    pub fn riding(&self) -> sound::ride::Riding {
        let (t, stars) = (&self.trip, self.trip.slit_heard());
        let s = |x: Option<f64>| x.map(|x| x as f32);
        sound::ride::Riding {
            t: t.time as f32,
            leans: t.leans() as f32,
            bend: t.bends() as f32,
            white: s(t.white_from()),
            stars: s(stars.first),
            closes: s(stars.closes),
            pace: self.numbers.slit_pace as f32,
            loud: 1.0,
        }
    }
    /// The bands of light that pass, from the so-manieth on, till so far on in its time.
    pub fn passes(&self, from: usize, until: f64) -> impl Iterator<Item = sound::ride::Band> + '_ {
        let of = |b: &sim::trip::Band| sound::ride::Band { at: b.at as f32, goes: b.goes as f32, long: b.long as f32, bright: b.bright as f32 };
        self.trip.bands().iter().skip(from).take_while(move |b| b.at < until).map(of)
    }
    pub fn seed(&self) -> u32 {
        self.trip.seed()
    }
    /// Its trip as it stands; taken to another moment, or another trip put in its place, stepped there by whoever has it (the Ascended Editor's bar).
    pub fn trip(&self) -> &Trip {
        &self.trip
    }
    pub fn goes_to(&mut self, trip: Trip) {
        self.trip = trip;
    }
    /// The world there is ready: the trip may end.
    pub fn ready(&mut self) {
        self.trip.ready();
    }
    /// The view as it is now kept as the last one of the world left, and the tunnel what the frame shows from now on.
    pub fn begin(&mut self, card: &Card, scene: &mut Scene) -> Result<(), String> {
        self.laid(card, scene);
        scene.trip_left((&card.device, &card.queue), SEEN)?;
        self.room.pictured(true);
        scene.trip_covers(true);
        Ok(())
    }
    /// A frame of it, `s` seconds after the last: stepped, and drawn while it is the tunnel.
    pub fn beat(&mut self, card: &Card, scene: &mut Scene, s: f64) -> Result<Shows, String> {
        let dt = if self.drawn { s.min(0.25) } else { 0.0 };
        let mut left = dt;
        while left > 1e-6 {
            let step = left.min(1.0 / 60.0);
            self.trip.step(step);
            left -= step;
        }
        if self.trip.over() {
            return Ok(Shows::Over);
        }
        self.laid(card, scene);
        let (by, size) = ((&card.device, &card.queue), scene.size());
        if let Some(wall) = self.wall.filter(|_| scene.trip_has()) {
            scene.trip_begun(&card.device, wall)?;
        }
        let (block, wall, mut shows, mut failed) = (&mut *self.block, &mut self.wall, Shows::Tunnel, None);
        let view = self.trip.view(dt.min(0.05)).from_within(&self.lines);
        told::draw(&mut self.room, &view, &self.numbers, [size[0] as usize, size[1] as usize], 1.0, &mut |step| match step {
            Step::Wall { size, .. } => {
                *wall = Some([size[0] as u32, size[1] as u32]);
                failed = scene.trip_begun(&card.device, [size[0] as u32, size[1] as u32]).err().or(failed.take());
            }
            Step::Rings(rings) => scene.trip_ways(&card.queue, rings),
            Step::Emptied { target: Target::View, colour, .. } => shows = Shows::White(colour[0]),
            Step::Draw(d, table) => {
                table.iter().for_each(|(name, v)| draw::trip::put(block, name, v));
                let onto = if d.target == Target::Wall { Onto::Wall } else { Onto::View };
                let name = match (d.by, onto) {
                    (By::Tube, _) => "tripTube",
                    (By::Streak, Onto::Wall) => "tripStreak",
                    (By::Streak, Onto::View) => "tripStreakOver",
                    (By::Slit, Onto::Wall) => "tripSlit",
                    (By::Slit, Onto::View) => "tripSlitOver",
                    (By::Star, _) => "tripStar",
                    (By::Light, _) => "tripLight",
                    (By::Shown, _) => "tripShown",
                    (By::Picture, _) => "tripLines",
                };
                let shape = match d.mesh {
                    Mesh::Tube => Shape::Tube,
                    Mesh::Square => Shape::Strips(d.instances as u32),
                    Mesh::Corner => Shape::Whole,
                };
                scene.trip_drawn(by, name, block, onto, shape);
            }
            Step::Copies => failed = scene.trip_walled(by).err().or(failed.take()),
            _ => {}
        });
        self.drawn = true;
        failed.map_or(Ok(shows), Err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is heard goes by the trip's own moments.
    #[test]
    fn its_sound_has_the_trips_own_moments() {
        use sim::trip::{ARRIVAL, ENTRY, MOUTH, slit::SLIT};
        use sound::ride::parts;
        let same = |a: &[f32], b: &[f64]| assert_eq!(a.to_vec(), b.iter().map(|x| *x as f32).collect::<Vec<_>>());
        same(&[parts::BACK, parts::DRAWN, parts::GONE], &[ENTRY.back, ENTRY.drawn, ENTRY.gone]);
        same(&parts::TURNS, &[ENTRY.turns_from, ENTRY.turns_to]);
        same(&[parts::COMES], &[ARRIVAL.comes]);
        same(&parts::MOUTH, &[MOUTH.goes, MOUTH.closes]);
        same(&parts::STARS, &[SLIT.bands, SLIT.lit, SLIT.gone]);
    }

    /// Two gates with no way between them through the galaxy: a straight tunnel, which goes on till the world there is ready, then ends.
    #[test]
    fn a_way_there_is_not_is_a_straight_tunnel() {
        let mut t = Tunnelled::new(&STRAIGHT, 7);
        (0..60 * 90).for_each(|_| t.trip.step(1.0 / 60.0));
        assert!(!t.trip.over() && t.trip.white_at.is_none(), "it goes on for as long as it takes");
        t.ready();
        let frames = (0..60 * 20).take_while(|_| {
            t.trip.step(1.0 / 60.0);
            !t.trip.over()
        });
        assert!((60..60 * 10).contains(&frames.count()), "then it ends");
    }
}
