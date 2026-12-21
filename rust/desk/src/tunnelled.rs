//! The tunnel one sees between two gates: today's trip (`sim::trip`), stepped by the frames' own time and drawn in the place of the world's
//! frame (`draw::trip`), from the last view of the world left to all white, which the world there comes out of.
use base::bytemuck;
use draw::bound::made;
use draw::scene::Scene;
use draw::trip::{Onto, Shape};
use sim::trip::told::{self, By, Mesh, Room, Step, Target};
use sim::trip::{Trip, WORMHOLE};

use crate::card::Card;

/// How long a world is expected to take before it says, s (today's `voyage.ts`).
pub const EXPECTED: f64 = 8.0;
/// The last view is kept no wider than this, pixels (today's `SEEN`).
const SEEN: u32 = 1600;

/// Where a trip is: all white still to come, so much white left over the world there, or over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shows {
    Tunnel,
    White(f32),
    Over,
}
pub struct Tunnelled {
    trip: Trip,
    room: Room,
    block: Box<made::Trip>,
    /// The wall's size, once told; whether a frame of it was drawn.
    wall: Option<[u32; 2]>,
    drawn: bool,
}
impl Tunnelled {
    /// A trip along this way through the galaxy (light years), the same for the same two addresses (`sim::trip::seed_of`).
    pub fn new(way: &[[f64; 3]], seed: u32) -> Tunnelled {
        Tunnelled { trip: Trip::new(way, seed, EXPECTED, &WORMHOLE, false), room: Room::new(true), block: Box::new(bytemuck::Zeroable::zeroed()), wall: None, drawn: false }
    }
    /// The tunnel from the world of this seed to that one's, along the way its wormhole goes through the galaxy: none where either has no place.
    pub fn between(here: u32, there: u32) -> Option<Tunnelled> {
        let galaxy = rules::galaxy::Galaxy::new();
        // (A canon world's address as the book has it: `dialling::World::of`.)
        let (from, to) = (crate::dialling::World::of(here).address, crate::dialling::World::of(there).address);
        let way = galaxy.wormhole_way(galaxy.place_of_seed(here)?, &to)?;
        Some(Tunnelled::new(&way, sim::trip::seed_of(&from, &to)))
    }
    /// The world there is ready: the trip may end.
    pub fn ready(&mut self) {
        self.trip.ready();
    }
    /// The view as it is now kept as the last one of the world left, and the tunnel what the frame shows from now on.
    pub fn begin(&mut self, card: &Card, scene: &mut Scene) -> Result<(), String> {
        let by = (&card.device, &card.queue);
        if !scene.trip_has() {
            let ((corners, triangles), clouds) = (told::tube(), sim::trip::clouds::clouds_of(1));
            scene.trip_put(by, (&corners, &triangles), (&clouds, sim::trip::clouds::CLOUDS as u32), [sim::trip::rings::RINGS.many as u32, sim::trip::rings::ROWS as u32]);
        }
        scene.trip_left(by, SEEN)?;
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
        let (by, size) = ((&card.device, &card.queue), scene.size());
        if let Some(wall) = self.wall.filter(|_| scene.trip_has()) {
            scene.trip_begun(&card.device, wall)?;
        }
        let (block, wall, mut shows, mut failed) = (&mut *self.block, &mut self.wall, Shows::Tunnel, None);
        let view = self.trip.view(dt.min(0.05));
        told::draw(&mut self.room, &view, &WORMHOLE, [size[0] as usize, size[1] as usize], 1.0, &mut |step| match step {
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
                    (By::Picture, _) => "tripPicture",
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
