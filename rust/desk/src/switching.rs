//! From world to world by ship: the worlds of its system the jumper nears are made ahead, unseen, on the jobs' threads (`sim::near` says
//! which, and when), the nearest with its sky, its land and its scene ready on the card; when its frame takes the jumper, that world is the
//! one flown over from this beat on, the jumper where it was from its middle. No cover and no wait: only what is ready takes it.
use web_time::Instant;

use base::jobs::{Asked, Need, Pool, State};
use draw::scene::Scene;
use rules::bodies::Role;
use sim::drive::{moon_reach, nose_of};
use sim::near::{HeldAs, May, Near, Nose, Own, SCENES_MOST, Wanted, worlds_near, worlds_wanted};
use sim::space;
use world::moment::{At, Over, View};
use world::worlds::{Begun, Body, Facts, Which, World};

use crate::ahead::{Ahead, Making, WorldId};
use crate::card::Card;
use crate::flown::Flown;

/// Another world held: its place in the system's map, the one made.
struct Held {
    id: u32,
    world: WorldId,
    /// How much of it was there when last told: nothing yet, its land, its scene too.
    there: u8,
    from: Instant,
}
impl Held {
    fn new(id: u32, world: WorldId) -> Held {
        Held { id, world, there: 0, from: Instant::now() }
    }
    /// Told once each, as it comes, and how far off it is still: whether it is there before one is.
    fn told(&mut self, now: &HeldAs, near: &[Near]) {
        let there = u8::from(now.whole) + u8::from(now.whole && now.scene);
        if there > std::mem::replace(&mut self.there, there)
            && let Some(n) = near.iter().find(|n| n.id == self.id)
        {
            let (what, s) = (["", "land", "scene"][usize::from(there)], self.from.elapsed().as_secs_f64());
            println!("ahead: {:?} ({:?}), its {what} there after {s:.1} s, {:.0} of its radii off, {:.0} its frame's", n.b.key, n.part, n.near, n.over);
        }
    }
}
/// What is left at a switch: the scene that drew the world left, with its woods; that world's sky and its land, and those held beside it (some GB of the
/// computer's memory and of the card's, 100 to 220 ms of the frame that let go of them itself: the owner's five trips through a gate, 2026-12-25).
#[expect(dead_code, reason = "kept only to be let go of, some frames on")]
pub(crate) enum Left {
    Drawn(Box<(Scene, crate::forest::Forest)>),
    Over(Box<Over>),
    Beside(Box<Others>),
    Held(Box<World>),
}
#[derive(Default)]
pub struct Others {
    held: Vec<Held>,
    pub(crate) near: Vec<Near>,
    /// Those held as the choice is told them: kept from frame to frame, so that none asks for memory.
    told: Vec<HeldAs>,
    wanted: Wanted,
    /// Where the nose of the ship one is in has it go, with nothing set on its list.
    nose: Nose,
    /// Which of its system's planets have ground, once asked; being asked, on a job's thread (every one's facts: 34 ms in a frame).
    lands: Vec<bool>,
    asked: Option<Asked<Vec<bool>>>,
    /// The next one held, what it begins with being made on a job's thread.
    begins: Option<(u32, Asked<Option<Begun>>)>,
    /// Those got ready to be gone over to, their scenes made: up to `SCENES_MOST`.
    pub(crate) ahead: Making,
    /// Its system's gate, while the jumper is over another of its worlds.
    pub(crate) gate_left: Option<crate::gated::Gated>,
    /// The gate of the world gone over to, being made on a job's thread (`stands.rs`).
    pub(crate) gate_made: Option<Asked<Option<crate::gated::Gated>>>,
    /// The sky's balls whose ground the card keeps, by their places on the system's map: the coarse one, the finer (`Skyward::tell`); so many
    /// pixels a radian of the view.
    pub(crate) balls: Vec<(u32, bool, bool)>,
    /// Whether the ground of a body in the view of its sky is still being made (`Skyward`).
    pub(crate) grounds_owed: bool,
    pub(crate) per_radian: f64,
    /// Those whose land is drawn beside one's own this beat, or would be in view, each the eye over it (`beside.rs`); which of those made, at
    /// what size, the scene was last told to lay in, each in its place, and which of its sky's planets each is.
    pub(crate) beside: Vec<crate::beside::Beside>,
    pub(crate) laid: [Option<crate::beside::Laid>; SCENES_MOST],
    pub(crate) airs: [i32; SCENES_MOST],
    /// How much more open the eye is over this world than over each of theirs, as the scene was last told.
    pub(crate) opens: [f32; SCENES_MOST],
    /// Whether the scene was told those laid in: not yet, the switch after (the one gone over to is the scene now).
    pub(crate) bound: bool,
    /// How many times one went over to another world.
    pub gone: u32,
    /// What drew the worlds left, and they: the card may draw from it yet.
    pub(crate) leaving: crate::laying::Leaving<Left>,
    /// What the ground of the world left sent up to the jumper, for an eye open as by day; how long ago it was left, s (`Flown::in_space`).
    pub(crate) from_below: Option<([f64; 3], f64)>,
    /// Those drawn beside by their own scenes, the world left at the last switch among them: drawn so however small they are, till out of the
    /// view (`beside.rs`), never let go of meanwhile.
    pub(crate) stays: Vec<u32>,
    /// Whether each is drawn over all of the window, not only in its part of it: for a test to compare.
    pub whole_window: bool,
    /// None drawn beside, each its ball in the sky: to compare the two, a test's.
    pub balls_only: bool,
    /// No other world's frame takes the jumper, however near: to compare the frames on both sides of a switch, a test's.
    pub own_kept: bool,
}
impl Others {
    /// Whether another world is being made still, ahead of its being gone to.
    pub fn making(&self) -> bool {
        self.ahead.busy()
    }
    /// What was drawn beside is this world now; the others laid into this one's frame, the scene that takes them told so anew. The bodies near were
    /// told in the frame left: told again once the jumper is over.
    fn gone_over(&mut self, id: u32) {
        self.beside.clear();
        for l in &mut self.laid {
            l.take_if(|l| l.0 == id);
        }
        (self.bound, self.airs) = (false, [i32::MIN; SCENES_MOST]);
        self.stays.retain(|s| *s != id);
        self.near.clear();
    }
    /// Whether that world is one of those held beside its own (a world opened in place may be the same one: `opening.rs`).
    pub(crate) fn holds(&self, world: WorldId) -> bool {
        self.held.iter().any(|h| h.world == world)
    }
}
impl Flown {
    /// A beat of the worlds beside its own: those the jumper nears made ahead, the one that takes it gone over to, aboard it in space. On the
    /// chart and on foot, those near the eye, still drawn beside as long as their relief is seen, none taking it (the owner, 2026-12-22: "Remove
    /// that limit completely").
    /// `s`: how long since the last, s.
    pub(crate) fn others(&mut self, card: &Card, pool: &Pool, scene: &mut Scene, s: f64) -> Result<(), String> {
        let size = scene.size();
        self.nose_told(s);
        let Some(aloft) = self.near_now(size, pool) else { return Ok(()) };
        let detail = self.detail();
        let (system, seed) = (&self.over.light.sky.system, self.over.place().mapped.facts.which.seed);
        let (map, o) = (&system.map, &mut self.others);
        o.told.clear();
        // (Those drawn beside, while their own scenes stand for them, kept: let go of, they would change at once to their balls where one sees them.)
        let stays = &o.stays;
        for h in &mut o.held {
            let now = HeldAs { id: h.id, whole: self.made.placed(h.world).is_some(), scene: o.ahead.has(h.id), stays: stays.contains(&h.id) };
            h.told(&now, &o.near);
            o.told.push(now);
        }
        worlds_wanted(&o.near, &o.told, &mut o.wanted);
        // Let go of; made ahead.
        for id in &o.wanted.leave {
            if let Some(k) = o.held.iter().position(|h| h.id == *id) {
                self.made.let_go(o.held.swap_remove(k).world);
            }
            o.ahead.let_go(*id);
        }
        o.begins.take_if(|b| Some(b.0) != o.wanted.make);
        if let Some(id) = o.wanted.make
            && let Some(which) = Which::of_map(seed, map, id as usize)
        {
            match o.begins.get_or_insert_with(|| (id, self.made.begins(which, pool))).1.take() {
                State::Waiting => {}
                State::Done(Some(b)) => {
                    o.begins = None;
                    // (Out in space before the squares of the land one is by, which never end: behind them a moon took 81 s, in place of 3. One at a time, and
                    // by half the threads at most.)
                    let need = if aloft { Need::UnderTheFeet } else { Need::Ahead };
                    if let Some(world) = self.made.begun(b, need, pool) {
                        o.held.push(Held::new(id, world));
                    }
                }
                _ => o.begins = None,
            }
        }
        // Its sky, its land and its scene, for the first of those to have them that has none: past the most, the one held ranked last let go
        // of for it, never one drawn beside.
        let wants = o.wanted.scenes.iter().enumerate().find(|(_, id)| !o.ahead.has(**id));
        let wants = wants.and_then(|(k, id)| Some((k, o.held.iter().find(|h| h.id == *id)?)));
        if let Some((k, h, place)) = wants.and_then(|(k, h)| Some((k, h, self.made.placed(h.world)?)))
            && o.ahead.room_for(k, &o.wanted.scenes, &o.stays)
        {
            let need = if k == 0 { Need::UnderTheFeet } else { Need::Ahead };
            o.ahead.ask((h.id, h.world), place, (detail, need), pool);
        }
        o.ahead.beat(card, pool, (size, self.screen), &self.trust, scene)?;
        // (The world one is on opened anew to be drawn beside that one, before its frame takes the jumper: not in the switch's own frame.)
        let nears = o.near.iter().any(|n| aloft && n.soon());
        o.ahead.keeps(card, pool, nears.then_some((self.made.own(), &self.over)), ((size, self.screen), &self.trust), scene);
        // Its land made whole as its frame nears the jumper flown: not in the switch's own frame.
        for n in o.near.iter().filter(|n| aloft && n.soon()) {
            if let Some(a) = o.ahead.get_mut(n.id) {
                a.wants_whole = true;
            }
        }
        // (Or its pages may soon be wanted, `beside.rs`. What it lacks made on a job's thread, then put in its place: no frame of 66 ms.)
        for a in o.ahead.all_mut().filter(|a| a.wants_whole) {
            a.grow(pool);
            if let Some((began, took)) = a.whole(card, pool, scene)? {
                self.parts.push((&crate::ahead::WHOLE, began, took));
            }
        }
        let clouded = self.clouded.own();
        for a in o.ahead.all_mut() {
            a.far_land(card, pool)?;
            a.clouded.as_of(&clouded);
            a.clouded.readied((card, pool), &mut a.scene, a.over.place())?;
            if a.wants_whole {
                a.jumper(card)?;
            }
        }
        // Its frame takes the jumper: only one that is ready, with all the switch needs of it made beforehand (some frames later is no matter; made in
        // that frame, one saw it), and only in space.
        let Some((ahead, to)) = o.near.iter().find(|n| n.takes && aloft && !o.own_kept && o.ahead.laid(n.id)).and_then(|n| Some((o.ahead.take(n.id)?, n.b))) else { return Ok(()) };
        self.over_to(card, pool, scene, ahead, Some(&to))
    }
    /// The ship one sits or stands in, flown on out of its world's air: its place and its way, from that world's middle.
    fn aloft(&self) -> Option<sim::aloft::Aloft> {
        self.ship.as_ref().and_then(|s| s.flying.aloft).filter(|_| self.in_ship())
    }
    fn in_ship(&self) -> bool {
        self.seated || self.walking.is_aboard()
    }
    /// The nose of the ship told what it points at, out in space.
    fn nose_told(&mut self, s: f64) {
        let Some((ship, a)) = self.ship.as_ref().zip(self.aloft()) else { return self.others.nose = Nose::default() };
        let at = sim::freed::pointed(ship.bodies(), a.p, nose_of(a.q)).and_then(|b| b.id);
        self.others.nose.points(at, s);
    }
    /// Where one goes, its world made before any other (`sim::near`): the free camera, to what it was sent to; in a ship, to the body set on its
    /// list, else to what its nose was held on.
    pub(crate) fn goes_to(&self) -> Option<u32> {
        if self.flies_free() {
            return self.freed.aims;
        }
        let listed = match self.hud.displays.go.picked.filter(|_| self.in_ship()) {
            Some(crate::displays::go::Of::Body(b)) => Some(b),
            _ => None,
        };
        listed.or(self.others.nose.to)
    }
    /// The worlds near (`sim::near`), into `Others.near`: from where the jumper is, sat in it in space, else from the eye; whether it is so. None
    /// without a jumper.
    fn near_now(&mut self, size: [u32; 2], pool: &Pool) -> Option<bool> {
        let settles = self.settles();
        // (The free camera's own sky, whether or not a ship is on this world.)
        let free = self.freed.bodies().filter(|_| self.flies_free());
        let Some(bodies) = free.or_else(|| self.ship.as_ref().map(|s| s.bodies())) else {
            self.others.near.clear();
            return None;
        };
        let aloft = self.aloft();
        // (Its own world's neighbours made ahead only from space; kept as long as one is in a ship.)
        let out = aloft.is_some() || self.is_out();
        let (target, mine) = (self.goes_to(), [out, out || self.in_ship()]);
        let (at, ahead) =
            aloft.map_or_else(|| (self.at.up.map(|c| c * (self.over.radius() + self.at.y)), crate::beside::ahead_of(&self.at, &self.over.under.chart)), |a| (a.p, nose_of(a.q)));
        let (system, seed, wide) = (&self.over.light.sky.system, self.over.place().mapped.facts.which.seed, f64::from(self.wide()));
        let (map, o) = (&system.map, &mut self.others);
        // (One's own world: the moon it is, the planet that moon goes round, how far its pull holds.)
        let me = &map.bodies[system.me];
        let round = map.parent(me).filter(|_| me.role == Role::Moon).and_then(|p| map.bodies.iter().position(|b| b.id == p.id));
        let round = round.and_then(|r| bodies.iter().find(|b| b.id == Some(r as u32)));
        // (A moon's never under the reach at which it took the ship, its Hill sphere as `worlds_near` has it: else its planet would take it back at
        // once.)
        let sphere = round.map_or(system.sphere, |r| {
            let from = (r.at[0] * r.at[0] + r.at[1] * r.at[1] + r.at[2] * r.at[2]).sqrt();
            let took = (from * (system.mass / (3.0 * r.mass.max(1e-12))).cbrt()).max(sim::drive::MOON_REACH_LEAST * self.over.radius());
            system.sphere.min(moon_reach(self.over.radius(), system.mass, from, r.mass)).max(took)
        });
        let own = Own { moon: round.map(|_| system.me as u32), round: round.map(|r| r.key), sphere };
        if o.lands.is_empty() {
            // (Asked of every planet there is, the one it is over too: the same after a switch. None is near till it is known, but as a view settles, which
            // waits for it.)
            let gates: Vec<bool> = map.system.planets.iter().map(|p| p.gate).collect();
            let land = move |k: usize| Facts::new(Which { seed, body: Body::Planet(k as u8) }).is_some();
            let all = move || -> Vec<bool> { gates.iter().enumerate().map(|(k, gate)| *gate || land(k)).collect() };
            if settles {
                o.lands = all();
            } else if let State::Done(lands) = o.asked.get_or_insert_with(|| pool.ask(Need::ThisFrame, move |_| all())).take() {
                (o.lands, o.asked) = (lands, None);
            }
        }
        let lands = &o.lands;
        // (Every moon a world, a small one too, taken within as many of its radii as it lets go of the ship at least: phase 9a.)
        let may = May {
            land: &|k| lands.get(usize::from(k)).is_some_and(|l| *l),
            big_as: 0.0,
            least: sim::drive::MOON_REACH_LEAST,
            per_radian: f64::from(size[0]) / (2.0 * wide),
            target,
            mine,
        };
        o.per_radian = may.per_radian;
        if o.near.capacity() == 0 {
            o.near.reserve(sim::flying::BODIES);
        }
        worlds_near(at, ahead, &own, bodies, &may, &mut o.near);
        Some(out)
    }
    /// A gate and its DHD stand on their own world alone (ticket 118): kept as they are while the jumper is over another, for its coming back.
    fn gate_left(&mut self) {
        let on = self.over.place().mapped.facts.which.body == world::other_world::Body::Gate;
        let left = self.gated.take();
        self.gated = if on { self.others.gate_left.take() } else { None };
        // (What creeps at it stood in the scene left.)
        self.gated.iter_mut().for_each(|g| g.creepers.again());
        self.others.gate_made = None;
        self.others.gate_left = self.others.gate_left.take().or(left);
    }
    /// The free camera's eye told from the new world, and what is near it there.
    fn free_eye_over(&mut self, goes: bool, size: [u32; 2], pool: &Pool) {
        if goes && self.flies_free() {
            self.freed_over();
            self.near_now(size, pool);
        }
    }
    /// Over to the world made ahead (`to`, among the bodies of the sky left; none: one of another system, through a gate): its sky, its land and its scene this one's from now on.
    pub(crate) fn over_to(&mut self, card: &Card, pool: &Pool, scene: &mut Scene, ahead: Ahead, to: Option<&space::Body>) -> Result<(), String> {
        let (began, left_on) = (Instant::now(), (self.over.place().mapped.facts.which, self.over.radius()));
        let Ahead { id, world, mut over, scene: mut next, forest, season, clouded, .. } = ahead;
        // (Drawn beside till now, its colour and its depth alone: whole from now on, smoothed on from what was seen.)
        next.take_over(&card.device, &card.queue, scene)?;
        over.land.whole_room();
        over.land.hold_pages(true);
        let (axes, was) = (self.over.light.hour.heavens.axes, self.over.light.sky.system.me as u32);
        let from_below = to.and_then(|_| self.sent_up());
        let mut old = std::mem::replace(&mut self.over, over);
        // (Each with the season its ground was painted by, another's and all its far land was baked again; and with its clouds, its scene's already.)
        let (season, clouded) = (std::mem::replace(&mut self.kept_season, season), std::mem::replace(&mut self.clouded, clouded));
        // (One made ahead for a gate or opened in place had never been told the switch: it had none.)
        self.clouded.as_of(&clouded.own());
        // (The far air's shade: a scene's own picture, and both have another from now on, or none.)
        (old.air_shade, self.over.air_shade) = Default::default();
        (self.fires, self.lava) = Default::default();
        // (The look from high up as it was told, today's kept with --old-look.)
        let mut was_drawn = std::mem::replace(scene, next);
        // (A ride's tunnel goes on over the new one from this very frame, the sun's maps are drawn in again.)
        scene.takes(&mut was_drawn);
        self.look_from_high(old.light.sky.from_high, card, scene);
        self.tint_levels(old.light.sky.tinted);
        if to.is_some() {
            self.over.light.sky.grounds_from(&old.light.sky);
            self.over.light.eye_from(&old.light);
            // (What the cabin leaves seen of the sun, till this one's scene has read it: its rays would come on for those beats.)
            self.over.back.sun_seen = old.back.sun_seen;
        }
        let galaxy = old.light.galaxy.clone();
        // (The world left stays held, the nearest way back.)
        let left = self.made.enter(world);
        self.others.held.retain(|h| h.id != id);
        if to.is_some() {
            self.gate_left();
        }
        self.others.gone_over(id);
        if to.is_some() {
            self.others.held.push(Held::new(was, left));
            // (Its land drawn beside the new one's from the first frame, from its sky and its land as they were: no pop where its ball would be.)
            self.others.ahead.keep(card, pool, (was, left, old), ((scene.size(), self.screen), &self.trust), &mut was_drawn)?;
            if let Some(a) = self.others.ahead.get_mut(was) {
                (a.season, a.clouded) = (season, clouded);
            }
            crate::beside::stays(&mut self.others.stays, was);
        } else {
            // (Through a gate: another system, none of this one's worlds near it; its own stars asked for, the old ones shown till they come.)
            let seed = self.over.place().mapped.facts.which.seed;
            if seed != old.place().mapped.facts.which.seed {
                self.made.stars_of(seed, pool);
            }
            let mut was = std::mem::take(&mut self.others);
            (self.others.gone, self.others.leaving) = (was.gone, std::mem::take(&mut was.leaving));
            self.others.ahead.kinds = std::mem::take(&mut was.ahead.kinds);
            for id in was.held.drain(..).map(|h| h.world).chain([left]) {
                if let Some(world) = self.made.taken(id) {
                    self.others.leaving.let_go(Left::Held(Box::new(world)));
                }
            }
            self.others.leaving.let_go(Left::Beside(Box::new(was)));
            self.others.leaving.let_go(Left::Over(Box::new(old)));
        }
        // (Its woods as far as they were grown ahead: `Ahead::grow`. The scene that drew the world left, its pieces' lists copied to the one that draws it
        // beside now, goes with its woods some frames on, on a job's thread: no frame waits for that.)
        let mut new_woods = forest.unwrap_or_else(|| crate::forest::Forest::new(self.over.place(), pool));
        new_woods.room_from(scene, &mut self.forest, &was_drawn);
        let was_woods = std::mem::replace(&mut *self.forest, new_woods);
        self.others.leaving.let_go(Left::Drawn(Box::new((was_drawn, was_woods))));
        if let Some(g) = &galaxy {
            scene.stars(&card.device, &card.queue, g)?;
            self.over.light.galaxy = Some(g.clone());
        }
        // (Aboard the jumper that is taken, one stands or sits in it as one did.)
        let goes = to.is_some() && !self.flies_free() || self.trip.flown();
        let (aboard, looked) = (self.left_it(left_on, goes), self.at);
        // (Its hour told as it is now, for where its sky's bodies are; then the jumper where it is from its middle.)
        let size = scene.size();
        let view = View { walks: false, wide: self.wide(), tall: size[1] as f32 / size[0] as f32, across: size[0] };
        self.at = At { up: [0.0, 1.0, 0.0], y: 10.0 * self.over.radius(), yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let squares = self.made.squares().ok_or("no world")?;
        self.over.light.sky.rays = self.rays;
        self.over.at(&self.at, &view, squares, &self.when, &mut self.moment);
        let held = self.clock_held();
        if let (Some(ship), Some(to)) = (&mut self.ship, to)
            && ship.over_to(to, axes, &mut self.over, squares, held)
        {
            self.at = ship.eye(&self.over.under.chart, self.over.radius(), [0.0; 2]);
            // (The worlds near as they are from here: those drawn beside before are drawn so from this frame on, none turned to its ball at
            // the switch.)
            self.near_now(size, pool);
            if aboard {
                self.kept_aboard(&looked);
            }
        }
        self.free_eye_over(to.is_some(), size, pool);
        self.hud.modes.arriving.over();
        self.others.from_below = from_below.map(|g| (g, 0.0));
        self.others.gone += 1;
        println!("over to {:?}, in {:.1} ms", self.over.place().mapped.facts.which.body, began.elapsed().as_secs_f64() * 1000.0);
        Ok(())
    }
    /// That world left (which, its radius): its ships stay there, but the one one is taken in (`goes`): whether one stands or sits in it still.
    fn left_it(&mut self, (which, radius): (Which, f64), goes: bool) -> bool {
        let aboard = goes && self.walking.is_aboard();
        if which != self.over.place().mapped.facts.which {
            self.ships_left(which, radius, goes);
        }
        if !aboard {
            self.walking.anew();
        }
        aboard
    }
}
