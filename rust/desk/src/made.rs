//! A world being made from its seed, and its stars, which come after it.
use std::sync::Arc;
use std::time::{Duration, Instant};

use base::jobs::{Asked, Need, Pool, State};
use base::table::Id;
use rules::galaxy::{Galaxy, GalaxySky, galaxy_sky};
use world::worlds::{Eye, Placed, Squares, Stand, Which, World, Worlds};

/// A world not there in so long never will be.
pub const LONG: Duration = Duration::from_secs(60);

pub struct Made {
    worlds: Worlds,
    id: Id<World>,
    stars: Option<Asked<Option<GalaxySky>>>,
}
impl Made {
    /// Waited for, with room for so many squares.
    pub fn new(which: Which, gate: Stand, squares: usize, pool: &Pool) -> Result<(Made, Arc<Placed>), String> {
        let from = Instant::now();
        let mut worlds = Worlds::new(1, squares, pool.threads());
        let id = worlds.ask_at(which, gate, Need::UnderTheFeet, pool).ok_or("there is no such world")?;
        let stars = Some(pool.ask(Need::Ahead, move |_| galaxy_sky(&Galaxy::new(), which.seed)));
        while !worlds.get(id).is_some_and(World::ready) {
            worlds.beat(&[], pool);
            std::thread::sleep(Duration::from_millis(1));
            if from.elapsed() > LONG {
                return Err("its world is not made".into());
            }
        }
        let place = worlds.get(id).and_then(World::placed).ok_or("no world")?.clone();
        Ok((Made { worlds, id, stars }, place))
    }
    /// Its squares round an eye, and those its pieces wait for.
    pub fn beat(&mut self, on: Eye, waited: &[world::tiles::TileKey], pool: &Pool) {
        self.worlds.also(self.id, waited);
        self.worlds.beat(&[(self.id, on)], pool);
    }
    pub fn squares(&self) -> Option<&Squares> {
        self.worlds.get(self.id).map(|w| &w.squares)
    }
    /// Its stars, once.
    pub fn stars(&mut self) -> Option<Arc<GalaxySky>> {
        let state = self.stars.as_mut()?.take();
        if matches!(state, State::Waiting) {
            return None;
        }
        self.stars = None;
        if let State::Done(Some(g)) = state { Some(Arc::new(g)) } else { None }
    }
    pub fn waits(&self) -> bool {
        self.stars.is_some()
    }
}
