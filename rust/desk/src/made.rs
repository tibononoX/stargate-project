//! A world being made from its seed, and its stars, which come after it.
use std::sync::Arc;
use std::time::Duration;
use web_time::Instant;

use base::jobs::{Asked, Need, Pool, State};
use base::table::Id;
use rules::galaxy::{Galaxy, GalaxySky, galaxy_sky};
use world::kept::Keeper;
use world::worlds::{Begun, Eye, Placed, Squares, Stand, Which, World, Worlds};

use crate::fallen::Hung;

/// What the Ascended Editor saved, as each world made is given it (`desk::saved`), and the grass's forms its grass is made from.
pub type Saved = std::sync::Arc<world::saved::Saved>;
pub type Forms = world::numbers::grass::Forms;
/// The most other worlds held beside its own, made ahead as a ship nears them: as many as the ship's choice holds (`sim::near`). With two, a
/// third world near was never made: its choice kept asking, the table full.
pub const OTHERS: usize = sim::near::HELD_MOST;
/// Room for those besides: the one the open gate leads to, and one opened in the place of one's own (picked on a map, or begun again). In the others' own room, a ship that had come
/// down with four of its neighbours held found none left: its gate opened, and led nowhere (ticket 265).
const GONE_TO: usize = 2;
/// The most of them with a scene of their own, drawn beside one's own at once (`ahead.rs`).
pub const SCENES: usize = sim::near::SCENES_MOST;
/// A world none of whose jobs is done in so long never will be there.
const LONG: Duration = Duration::from_secs(60);
/// Nor in so many times that, whatever is still done for it.
const AT_MOST: u32 = 4;
/// How long a world is waited for as it is made (`Made::new`), and all of it round the eye with nobody looking (`Flown::settled`): as long as its jobs go on, some done within `LONG`. By the clock alone, a
/// world beside other programs' work was given up half made, though it lacked nothing but the processor (2026-12-31, four times).
pub(crate) struct Patience {
    began: Instant,
    /// How long its jobs had worked when one was last seen done, and when that was.
    done: (Duration, Instant),
    before: Duration,
}
impl Patience {
    pub fn new(pool: &Pool) -> Patience {
        let (now, worked) = (Instant::now(), pool.worked());
        Patience { began: now, done: (worked, now), before: worked }
    }
    pub fn lasts(&mut self, pool: &Pool) -> bool {
        self.goes_on(pool.worked(), Instant::now())
    }
    fn goes_on(&mut self, worked: Duration, now: Instant) -> bool {
        if worked != self.done.0 {
            self.done = (worked, now);
        }
        now - self.done.1 < LONG && now - self.began < AT_MOST * LONG
    }
    /// How much its jobs had of the processor, for whoever waited in vain.
    pub fn told(&self, pool: &Pool) -> String {
        let (worked, went) = ((pool.worked() - self.before).as_secs_f64(), self.began.elapsed().as_secs_f64());
        format!("its jobs done for {worked:.0} s of the {:.0} its threads had", went * pool.hands() as f64)
    }
}

/// Room for all the worlds held at once, each with so many squares.
fn room(squares: usize, pool: &Pool) -> Worlds {
    Worlds::new(1 + OTHERS + GONE_TO, squares, pool.hands())
}

pub struct Made {
    worlds: Worlds,
    id: Id<World>,
    stars: Option<Asked<Option<GalaxySky>>>,
    /// The wait for one asked to be opened in place, if jobs fall meanwhile.
    hung: Option<Hung>,
}
impl crate::switching::Others {
    /// The worlds beside, the eye over each, the squares its land's pieces wait for and those its land baked for afar asks for.
    pub(crate) fn asks(&self) -> impl Iterator<Item = (Id<World>, Eye, [&[world::tiles::TileKey]; 2])> {
        let of = |b: &crate::beside::Beside| self.ahead.get(b.id).map(|a| (b.world, b.on, [&a.over.land.wanted[..], &a.over.land.afar.asks[..]]));
        self.beside.iter().filter_map(of)
    }
}
impl Made {
    /// Waited for, with room for so many squares; its land today's game's, without its mountains' ranges, where `today_s` says.
    /// `keeper`: who keeps what takes long; none: all is made.
    /// `told`: the step it is at, again and again while it waits (`loading::STEPS`: its maps, then its gate).
    pub fn new(which: Which, (gate, today_s, keeper): (Stand, bool, Option<Keeper>), squares: usize, (pool, told): (&Pool, &mut dyn FnMut(usize))) -> Result<(Made, Arc<Placed>), String> {
        let mut patience = Patience::new(pool);
        let mut worlds = room(squares, pool).as_today(today_s);
        // (What the Ascended Editor saved, over the code's numbers: none on land held to today's.)
        worlds.saved = crate::saved::built();
        worlds.keeper = keeper;
        let id = worlds.ask_at(which, gate, Need::UnderTheFeet, pool).ok_or("there is no such world")?;
        let stars = Some(pool.ask(Need::Ahead, move |_| galaxy_sky(&Galaxy::new(), which.seed)));
        while !worlds.get(id).is_some_and(World::ready) {
            told(usize::from(worlds.get(id).is_some_and(|w| !matches!(w.stage, world::worlds::Stage::Facts(_)))));
            worlds.beat(&[], pool);
            pool.rest(1);
            if !patience.lasts(pool) {
                return Err(format!("its world is not made, {}", patience.told(pool)));
            }
        }
        let place = worlds.get(id).and_then(World::placed).ok_or("no world")?.clone();
        Ok((Made { worlds, id, stars, hung: None }, place))
    }
    /// Its squares round an eye, and those its pieces wait for; other worlds' held beside it the same, their lands drawn from the same eye
    /// (`beside.rs`), up to `SCENES`. All in one: a world whose eye is not told this beat keeps none of its squares round one.
    /// `afar`: the squares its land baked for afar asks for (`Afar::asks`).
    pub fn beat<'a>(
        &mut self,
        on: Eye,
        (waited, afar): (&[world::tiles::TileKey], &[world::tiles::TileKey]),
        beside: impl Iterator<Item = (Id<World>, Eye, [&'a [world::tiles::TileKey]; 2])>,
        pool: &Pool,
    ) {
        self.worlds.also(self.id, waited);
        self.worlds.afar(self.id, afar);
        let (mut eyes, mut n) = ([(self.id, on); 1 + SCENES], 1);
        for (id, there, [waited, afar]) in beside.take(SCENES) {
            self.worlds.also(id, waited);
            self.worlds.afar(id, afar);
            (eyes[n], n) = ((id, there), n + 1);
        }
        self.worlds.beat(&eyes[..n], pool);
    }
    /// Another world of its system made ahead, unseen: none where there is no room for one more, or no such world to stand on.
    pub fn ahead(&mut self, which: Which, pool: &Pool) -> Option<Id<World>> {
        self.worlds.ask(which, Need::Ahead, pool)
    }
    /// The same, what it begins with made on a job's thread first (`Worlds::begins`): then `begun`.
    pub(crate) fn begins(&self, which: Which, pool: &Pool) -> Asked<Option<Begun>> {
        let begins = self.worlds.begins(which);
        pool.ask(Need::UnderTheFeet, move |_| begins())
    }
    pub(crate) fn begun(&mut self, b: Begun, need: Need, pool: &Pool) -> Option<Id<World>> {
        self.worlds.begun(b, need, pool)
    }
    /// What the Ascended Editor saved, read again: laid over the code's for every world made from now.
    pub(crate) fn saved_anew(&mut self, saved: Saved) {
        self.worlds.saved = saved;
    }
    /// Its own made again beside it, with what was saved since (`remade.rs`): none where there is no room for one more.
    pub(crate) fn again(&mut self, pool: &Pool) -> Option<Id<World>> {
        self.worlds.again(self.id, Need::UnderTheFeet, pool)
    }
    /// Whether its worlds are held to today's game: nothing saved is laid over them.
    pub(crate) fn as_today(&self) -> bool {
        self.worlds.today_s()
    }
    /// Whether it cannot be made: its job fell.
    pub(crate) fn fell(&self, id: Id<World>) -> bool {
        self.worlds.get(id).is_some_and(|w| matches!(w.stage, world::worlds::Stage::Failed))
    }
    /// Another is asked to be opened, waited for from now on.
    pub(crate) fn waits_anew(&mut self, pool: &Pool) {
        self.hung = Some(pool.fell().into());
    }
    /// Whether the one waited for so never comes: it cannot be made, or the jobs of its wait keep falling.
    pub(crate) fn never(&mut self, id: Id<World>, pool: &Pool) -> bool {
        self.fell(id) || self.hung.as_mut().is_some_and(|h| h.is(pool.fell(), Instant::now()))
    }
    /// Whether one of them has its map yet.
    pub(crate) fn mapped(&self, id: Id<World>) -> bool {
        self.worlds.get(id).is_some_and(|w| !matches!(w.stage, world::worlds::Stage::Facts(_)))
    }
    /// Its own, among those held.
    pub(crate) fn own(&self) -> Id<World> {
        self.id
    }
    /// One of them, once it is placed.
    pub fn placed(&self, id: Id<World>) -> Option<Arc<Placed>> {
        self.worlds.get(id).filter(|w| w.ready()).and_then(World::placed).cloned()
    }
    pub fn let_go(&mut self, id: Id<World>) {
        if id != self.id {
            self.worlds.let_go(id);
        }
    }
    /// The same, given to whoever lets go of it aside.
    pub fn taken(&mut self, id: Id<World>) -> Option<World> {
        if id == self.id { None } else { self.worlds.taken(id) }
    }
    /// One made ahead its own from now on; the one it was, which stays held.
    pub fn enter(&mut self, id: Id<World>) -> Id<World> {
        std::mem::replace(&mut self.id, id)
    }
    /// Its squares held whatever the eye, till told again (empty: none): a still view's, for the reference drawing (`reference.rs`).
    pub fn pin(&mut self, keys: &[world::tiles::TileKey]) {
        self.worlds.pin(self.id, keys);
    }
    /// How many of its squares may be pinned at once.
    pub fn pin_room(&self) -> usize {
        self.worlds.get(self.id).and_then(|w| Some(w.squares.pin_room(w.placed()?))).unwrap_or(0)
    }
    pub fn squares(&self) -> Option<&Squares> {
        self.worlds.get(self.id).map(|w| &w.squares)
    }
    /// Another's held beside it.
    pub fn squares_of(&self, id: Id<World>) -> Option<&Squares> {
        self.worlds.get(id).map(|w| &w.squares)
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
    /// The stars of another seed's system asked for (a world of another system gone over to): taken as the old ones are, once there.
    pub fn stars_of(&mut self, seed: u32, pool: &Pool) {
        self.stars = Some(pool.ask(Need::Ahead, move |_| galaxy_sky(&Galaxy::new(), seed)));
    }
    pub fn waits(&self) -> bool {
        self.stars.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Waited for as long as jobs are done, however slowly; not where none is any more, nor for ever.
    #[test]
    fn a_world_is_waited_for_while_its_jobs_go_on() {
        let began = Instant::now();
        let at = |s: u32| began + s * Duration::from_secs(1);
        let new = || Patience { began, done: (Duration::ZERO, began), before: Duration::ZERO };
        let mut slow = new();
        assert!((1..=4).all(|k| slow.goes_on(k * Duration::from_millis(1), at(50 * k))), "a job done each 50 s");
        assert!(!slow.goes_on(Duration::from_millis(5), at(240)), "for ever");
        let mut stuck = new();
        assert!(stuck.goes_on(Duration::ZERO, at(59)) && !stuck.goes_on(Duration::ZERO, at(60)), "none done any more");
    }

    /// Ticket 265: a ship's neighbours all held, the gate still leads somewhere, and another world still opens.
    #[test]
    fn a_gate_leads_on_with_every_neighbour_held() {
        let pool = Pool::new(1);
        let mut worlds = room(1, &pool);
        let own = worlds.ask(Which::gate(3000), Need::Idle, &pool);
        let beside: Vec<_> = (1..=OTHERS as u32).map(|k| worlds.ask(Which::gate(3000 + k), Need::Idle, &pool)).collect();
        assert!(own.is_some() && beside.iter().all(Option::is_some), "its own, and all its neighbours");
        let gone: Vec<_> = [114, 11].map(|seed| worlds.ask(Which::gate(seed), Need::Idle, &pool)).into();
        assert!(gone.iter().all(Option::is_some), "the world a gate leads to, and one opened: {gone:?}");
    }
}
