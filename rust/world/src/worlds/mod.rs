//! Worlds, several at once: each made in stages from what it is, off to the side, its map's squares made round whoever looks; kept while it is of use.
mod facts;
mod held;
mod hollows;
mod ground;
mod mapped;
mod placed;
mod squares;
mod scenes;
mod trodden;
pub mod view;

use std::sync::Arc;

use base::jobs::{Asked, Need, Pool, State};
use base::table::{Id, Table};

pub use facts::Facts;
pub use ground::{Bottom, Covered, Ground, Here, Own, River, Runs};
pub use mapped::{Gate, Mapped, Stand};
pub use placed::Placed;
pub use squares::{BAKED, Eye, Makers, NONE, Squares, Worth, reach_of};

use crate::kept::{self, Keeper, Kept};
use crate::map::crew::Crew;
pub use crate::other_world::{Body, MoonId, Which};
use crate::tiles::TileKey;

/// How far a world is made: what needs its map cannot be asked before there is one.
pub enum Stage {
    Facts(Arc<Facts>),
    Mapped(Arc<Mapped>),
    Placed(Arc<Placed>),
    /// It could not be made: a fault of ours, said once.
    Failed,
}
/// What comes next, being made.
enum Next {
    Mapped(Asked<Mapped>),
    Placed(Asked<Placed>),
    Nothing,
}
pub struct World {
    pub which: Which,
    land: Stand,
    pub stage: Stage,
    next: Next,
    need: Need,
    /// Its map's finer squares; none before it is placed.
    pub squares: Squares,
}
impl World {
    pub fn placed(&self) -> Option<&Arc<Placed>> {
        if let Stage::Placed(p) = &self.stage { Some(p) } else { None }
    }
    /// Whether one may stand on it round its gate: its ground there made at its finest.
    pub fn ready(&self) -> bool {
        self.placed().is_some_and(|p| p.around.iter().all(|k| self.squares.get(*k).is_some()))
    }
    fn step(&mut self, pool: &Pool, keeper: Option<&Keeper>) {
        self.next = match core::mem::replace(&mut self.next, Next::Nothing) {
            Next::Mapped(mut a) => match a.take() {
                State::Waiting => Next::Mapped(a),
                State::Done(m) => {
                    let (m, land, keeper, asks) = (Arc::new(m), self.land, keeper.cloned(), pool.asker_for(self.need));
                    self.stage = Stage::Mapped(m.clone());
                    Next::Placed(pool.ask(self.need, move |_| {
                        // (Not a world held to today's: how it is looked at from high up is told after, and its rules go by it.)
                        let keeper = keeper.filter(|_| m.facts.ranges);
                        if let Some(k) = &keeper {
                            let _ = m.planes.levels.kept.set(Kept::new(k(kept::map_sum(&m))));
                        }
                        let p = Placed::new(m, land, Crew(Some(&asks)));
                        if let Some(k) = &keeper {
                            let _ = p.kept.set(Kept::new(k(kept::sum(&p))));
                        }
                        p
                    }))
                }
                State::Failed => self.failed(),
            },
            Next::Placed(mut a) => match a.take() {
                State::Waiting => Next::Placed(a),
                State::Done(mut p) => {
                    p.first.drain(..).for_each(|(k, t)| self.squares.begin_with(k, t));
                    self.stage = Stage::Placed(Arc::new(p));
                    Next::Nothing
                }
                State::Failed => self.failed(),
            },
            Next::Nothing => Next::Nothing,
        }
    }
    fn failed(&mut self) -> Next {
        self.stage = Stage::Failed;
        Next::Nothing
    }
}

/// What a world begins with, before it has a map (`Worlds::begins`).
pub struct Begun {
    facts: Facts,
    squares: Squares,
}

/// All the worlds there are now, and who makes their squares.
pub struct Worlds {
    table: Table<World>,
    /// Those there are, in the order they were asked for.
    all: Vec<Id<World>>,
    makers: Makers,
    /// How many squares each may keep.
    room: usize,
    /// Their land as today's game had it, without its mountains' ranges, its glaciers, its warm seas' shallows and its smallest lakes near (`as_today`).
    today_s: bool,
    /// What the Ascended Editor saved, laid over the code's numbers of each world made from now on (`world::saved`), but one held to today's.
    pub saved: Arc<crate::saved::Saved>,
    /// Who keeps what takes their rules long from one start of the game to the next (`crate::kept`); none: all is made. Not of a world held to today's.
    pub keeper: Option<Keeper>,
}
impl Worlds {
    /// `most` worlds at once, each with room for so many squares, made by so many at a time.
    pub fn new(most: usize, room: usize, makers: usize) -> Worlds {
        Worlds { table: Table::new(most), all: Vec::with_capacity(most), makers: Makers::new(makers), room, today_s: false, saved: Arc::default(), keeper: None }
    }
    /// The same, their land made as today's game made it, without its mountains' ranges (9b, i), its glaciers (9b, o), its warm seas' shallows (9b, p) and its lake districts' smallest lakes near (9b, q): what is held to today's game, and `--old-look`.
    pub fn as_today(self, today_s: bool) -> Worlds {
        Worlds { today_s, ..self }
    }
    /// The same, what the Ascended Editor saved laid over the code's numbers of each world made (`world::saved`).
    pub fn with_saved(self, saved: Arc<crate::saved::Saved>) -> Worlds {
        Worlds { saved, ..self }
    }
    /// A world, its facts there at once, the rest to come; the one there is, if it was asked for already. None where there is no room for one more, or no such
    /// world to stand on (`Facts::new`).
    pub fn ask(&mut self, which: Which, need: Need, pool: &Pool) -> Option<Id<World>> {
        self.ask_at(which, Stand::Drawn, need, pool)
    }
    /// The same, placed where `land` says. One that there is already stays placed as it was.
    pub fn ask_at(&mut self, which: Which, land: Stand, need: Need, pool: &Pool) -> Option<Id<World>> {
        if let Some(id) = self.find(which) {
            return Some(id);
        }
        self.added(which, land, need, pool)
    }
    /// What `begun` takes of a world, to be made on any thread (some ms: too long for a frame). None: no such world to stand on.
    pub fn begins(&self, which: Which) -> impl FnOnce() -> Option<Begun> + Send + use<> {
        let room = self.room;
        move || Some(Begun { facts: Facts::new(which)?, squares: Squares::new(room) })
    }
    /// The one there is already, if it was asked for.
    pub fn find(&self, which: Which) -> Option<Id<World>> {
        self.all.iter().copied().find(|id| self.table.get(*id).is_some_and(|w| w.which == which))
    }
    /// As `ask`, all it begins with there: none where there is no room for one more.
    pub fn begun(&mut self, b: Begun, need: Need, pool: &Pool) -> Option<Id<World>> {
        self.find(b.facts.which).or_else(|| self.begun_at(b, Stand::Drawn, need, pool))
    }
    /// One there is made again beside itself, stood on where it is, what the Ascended Editor saved as it is now laid over it: none where there is no
    /// room for one more. Till the first is let go of, it is the first that `ask` gives.
    pub fn again(&mut self, id: Id<World>, need: Need, pool: &Pool) -> Option<Id<World>> {
        let w = self.table.get(id)?;
        self.added(w.which, w.land, need, pool)
    }
    /// Whether they are held to today's game (`as_today`).
    pub fn today_s(&self) -> bool {
        self.today_s
    }
    fn added(&mut self, which: Which, land: Stand, need: Need, pool: &Pool) -> Option<Id<World>> {
        let b = self.begins(which)()?;
        self.begun_at(b, land, need, pool)
    }
    fn begun_at(&mut self, Begun { mut facts, squares }: Begun, land: Stand, need: Need, pool: &Pool) -> Option<Id<World>> {
        facts.ranges = !self.today_s;
        if self.today_s {
            facts = facts.with_today_s_orbits();
        } else {
            facts.saved = self.saved.clone();
        }
        let (which, facts) = (facts.which, Arc::new(facts));
        let f = facts.clone();
        // (With whichever threads have nothing more needed to do: its map and its gate's place are 4.2 s of one alone, 2.2 with six, over eight worlds, 2026-12-29.)
        let asks = pool.asker_for(need);
        let next = Next::Mapped(pool.ask(need, move |_| Mapped::new(f, Crew(Some(&asks)))));
        let id = self.table.add(World { which, land, stage: Stage::Facts(facts), next, need, squares })?;
        self.all.push(id);
        Some(id)
    }
    /// Squares of a world wanted besides those round its eyes, till told again: what its pieces of land wait for (`Land::wanted`).
    pub fn also(&mut self, id: Id<World>, keys: &[TileKey]) {
        if let Some(w) = self.table.get_mut(id) {
            w.squares.also(keys);
        }
    }
    /// Squares of a world held whatever its eyes, till told again (empty: none): a still view's, for the reference drawing (`Squares::pin`).
    pub fn pin(&mut self, id: Id<World>, keys: &[TileKey]) {
        if let Some(w) = self.table.get_mut(id) {
            w.squares.pin(keys);
        }
    }
    /// Squares of a world wanted for its land baked for afar, till told again, the most first (`pieces::afar::Afar::asks`).
    pub fn afar(&mut self, id: Id<World>, keys: &[TileKey]) {
        if let Some(w) = self.table.get_mut(id) {
            w.squares.afar(keys);
        }
    }
    pub fn get(&self, id: Id<World>) -> Option<&World> {
        self.table.get(id)
    }
    /// It goes, with all it has; what is being made for it is dropped.
    pub fn let_go(&mut self, id: Id<World>) {
        self.taken(id);
    }
    /// The same, given to whoever lets go of it aside: its squares are some hundreds of MB.
    pub fn taken(&mut self, id: Id<World>) -> Option<World> {
        self.all.retain(|w| *w != id);
        self.table.take(id)
    }
    pub fn ids(&self) -> impl Iterator<Item = Id<World>> + '_ {
        self.all.iter().copied()
    }
    /// A beat: what was made taken in, the squares wanted round each eye asked for, the nearest of the finest first, whichever world they are of. It asks for
    /// no memory but as a stage ends.
    pub fn beat(&mut self, eyes: &[(Id<World>, Eye)], pool: &Pool) {
        self.makers.take(|id, key, tile| match self.table.get_mut(id) {
            Some(w) => w.squares.made(key, tile),
            None => tile,
        });
        for id in &self.all {
            let Some(w) = self.table.get_mut(*id) else { continue };
            w.step(pool, self.keeper.as_ref());
            let Stage::Placed(p) = &w.stage else { continue };
            w.squares.beat(p, eyes.iter().filter(|e| e.0 == *id).map(|e| &e.1));
        }
        while self.makers.free(pool) {
            let best = self.all.iter().filter_map(|id| Some((*id, self.table.get(*id)?.squares.most_wanted()?))).max_by(|a, b| a.1.total_cmp(&b.1));
            let Some(w) = best.and_then(|b| Some((b.0, self.table.get_mut(b.0)?))) else { break };
            let (id, World { squares, stage: Stage::Placed(p), .. }) = w else { break };
            let Some(key) = squares.begin() else { break };
            self.makers.ask(pool, (id, key), p, squares.old());
        }
    }
}
