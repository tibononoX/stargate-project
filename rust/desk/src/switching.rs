//! From world to world by ship: the worlds of its system the jumper nears are made ahead, unseen, on the jobs' threads (`sim::near` says
//! which, and when), the nearest with its sky, its land and its scene ready on the card; when its frame takes the jumper, that world is the
//! one flown over from this beat on, the jumper where it was from its middle. No cover and no wait: only what is ready takes it.
use base::jobs::{Asked, Need, Pool, State};
use draw::scene::Scene;
use rules::bodies::Role;
use sim::drive::{moon_reach, nose_of};
use sim::near::{HeldAs, May, Near, Own, SCENES_MOST, Wanted, worlds_near, worlds_wanted};
use sim::space;
use world::moment::{At, View};
use world::worlds::{Begun, Body, Facts, Which};

use crate::ahead::{Ahead, Making, WorldId};
use crate::card::Card;
use crate::flown::Flown;

/// A world's scene beside is made whole (`Ahead::whole`) within so many times where its frame takes the ship: ahead of the switch.
const WHOLE_FROM: f64 = 1.25;

/// Another world held: its place in the system's map, the one made.
struct Held {
    id: u32,
    world: WorldId,
}
#[derive(Default)]
pub struct Others {
    held: Vec<Held>,
    pub(crate) near: Vec<Near>,
    /// Those held as the choice is told them: kept from frame to frame, so that none asks for memory.
    told: Vec<HeldAs>,
    wanted: Wanted,
    /// Which of its system's planets have ground, once asked; being asked, on a job's thread (every one's facts: 34 ms in a frame).
    lands: Vec<bool>,
    asked: Option<Asked<Vec<bool>>>,
    /// The next one held, what it begins with being made on a job's thread.
    begins: Option<(u32, Asked<Option<Begun>>)>,
    /// Those got ready to be gone over to, their scenes made: up to `SCENES_MOST`.
    pub(crate) ahead: Making,
    /// Its system's gate, while the jumper is over another of its worlds.
    gate_left: Option<crate::gated::Gated>,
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
    /// Those drawn beside by their own scenes, the world left at the last switch among them: drawn so however small they are, till out of the
    /// view (`beside.rs`), never let go of meanwhile.
    pub(crate) stays: Vec<u32>,
    /// Whether each is drawn over all of the window, not only in its part of it: for a test to compare.
    pub whole_window: bool,
    /// None drawn beside, each its ball in the sky: to compare the two, a test's.
    pub balls_only: bool,
}
impl Others {
    /// Whether another world is being made still, ahead of its being gone to.
    pub fn making(&self) -> bool {
        self.ahead.busy()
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
    pub(crate) fn others(&mut self, card: &Card, pool: &Pool, scene: &mut Scene) -> Result<(), String> {
        let size = scene.size();
        let Some(aloft) = self.near_now(size, pool) else { return Ok(()) };
        let detail = self.detail();
        let (system, seed) = (&self.over.light.sky.system, self.over.place().mapped.facts.which.seed);
        let (map, o) = (&system.map, &mut self.others);
        o.told.clear();
        o.told.extend(o.held.iter().map(|h| HeldAs { id: h.id, whole: self.made.placed(h.world).is_some(), scene: o.ahead.has(h.id) }));
        worlds_wanted(&o.near, &o.told, &mut o.wanted);
        // (Those drawn beside, while their own scenes stand for them, kept: let go of, they would change at once to their balls where one sees them.)
        let stays = &o.stays;
        o.wanted.leave.retain(|id| !stays.contains(id));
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
                    if let Some(world) = self.made.begun(b, pool) {
                        o.held.push(Held { id, world });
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
        let nears = o.near.iter().any(|n| aloft && n.over > 0.0 && n.near < WHOLE_FROM * n.over);
        o.ahead.keeps(card, pool, nears.then_some((self.made.own(), &self.over)), ((size, self.screen), &self.trust), scene);
        // Its land made whole as its frame nears the jumper flown: not in the switch's own frame.
        for n in o.near.iter().filter(|n| aloft && n.over > 0.0 && n.near < WHOLE_FROM * n.over) {
            if let Some(a) = o.ahead.get_mut(n.id) {
                a.wants_whole = true;
            }
        }
        // (Or its pages may soon be wanted, `beside.rs`. What it lacks made on a job's thread, then put in its place: no frame of 66 ms.)
        for a in o.ahead.all_mut().filter(|a| a.wants_whole) {
            a.grow(pool);
            if let Some((began, took)) = a.whole(card, pool)? {
                self.parts.push((&crate::ahead::WHOLE, began, took));
            }
        }
        for a in o.ahead.all_mut() {
            a.far_land(card, pool)?;
        }
        // Its frame takes the jumper: only one that is ready, and only in space.
        let Some((ahead, to)) = o.near.iter().find(|n| n.takes && aloft).and_then(|n| Some((o.ahead.take(n.id)?, n.b))) else { return Ok(()) };
        self.over_to(card, pool, scene, ahead, Some(&to))
    }
    /// The worlds near (`sim::near`), into `Others.near`: from where the jumper is, sat in it in space, else from the eye; whether it is so. None
    /// without a jumper.
    fn near_now(&mut self, size: [u32; 2], pool: &Pool) -> Option<bool> {
        let settles = self.settles();
        let Some(s) = self.ship.as_ref() else {
            self.others.near.clear();
            return None;
        };
        let (aloft, bodies) = (s.flying.aloft.filter(|_| self.seated || self.walking.is_aboard()), s.bodies());
        let (at, ahead) = aloft.map_or_else(
            || (self.at.up.map(|c| c * (self.over.radius() + self.at.y)), crate::beside::ahead_of(&self.at, &self.over.under.chart)),
            |a| (a.p, nose_of(a.q)),
        );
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
        let may = May { land: &|k| lands.get(usize::from(k)).is_some_and(|l| *l), big_as: 0.0, least: sim::drive::MOON_REACH_LEAST, per_radian: f64::from(size[0]) / (2.0 * wide), target: None };
        o.per_radian = may.per_radian;
        if o.near.capacity() == 0 {
            o.near.reserve(sim::flying::BODIES);
        }
        worlds_near(at, ahead, &own, bodies, &may, &mut o.near);
        Some(aloft.is_some())
    }
    /// Every world made ahead, whatever for: neared by ship, past the open gate, opened by its name, made again as it was saved.
    fn all_ahead(&mut self) -> impl Iterator<Item = &mut Ahead> {
        let more = [&mut self.trip.ahead, &mut self.opening.ahead, &mut self.remade.ahead];
        self.others.ahead.all_mut().chain(more.into_iter().flat_map(Making::all_mut))
    }
    /// Whether the new light can be turned in the scenes of the worlds made ahead (`Scene::light_ready`), each asked, with what this one's (`scene`) has for it.
    pub fn light_ready(&mut self, card: &Card, pool: &Pool, scene: &Scene, on: bool) -> Result<bool, String> {
        let mut ready = true;
        for a in self.all_ahead() {
            ready &= a.scene.light_ready(&card.device, pool, on, Some(scene))?;
        }
        Ok(ready)
    }
    /// It turned in them: what they draw is laid into this one's, in its own numbers, and told to it anew, their pictures being others.
    pub fn light_turned(&mut self, card: &Card, on: bool) -> Result<(), String> {
        for a in self.all_ahead() {
            a.scene.light_turned((&card.device, &card.queue), on)?;
        }
        for m in [&mut self.others.ahead, &mut self.trip.ahead, &mut self.opening.ahead, &mut self.remade.ahead] {
            m.opened_anew();
        }
        self.others.bound = false;
        Ok(())
    }
    /// A gate and its DHD stand on their own world alone (ticket 118): kept as they are while the jumper is over another, for its coming back.
    fn gate_left(&mut self) {
        let on = self.over.place().mapped.facts.which.body == world::other_world::Body::Gate;
        let left = self.gated.take();
        self.gated = if on { self.others.gate_left.take() } else { None };
        self.others.gate_left = self.others.gate_left.take().or(left);
    }
    /// Over to the world made ahead (`to`, among the bodies of the sky left; none: one of another system, through a gate): its sky, its land and its scene this one's from now on.
    pub(crate) fn over_to(&mut self, card: &Card, pool: &Pool, scene: &mut Scene, ahead: Ahead, to: Option<&space::Body>) -> Result<(), String> {
        let Ahead { id, world, mut over, scene: mut next, forest, season, .. } = ahead;
        // (Drawn beside till now, its colour and its depth alone: whole from now on, smoothed on from what was seen.)
        next.take_over(&card.device, &card.queue, scene)?;
        over.land.whole_room();
        over.land.hold_pages(true);
        let (axes, was) = (self.over.light.hour.heavens.axes, self.over.light.sky.system.me as u32);
        let mut old = std::mem::replace(&mut self.over, over);
        // (Each with the season its ground was painted by: another's, and all its far land was baked again.)
        let season = std::mem::replace(&mut self.kept_season, season);
        // (The far air's shade: a scene's own picture, and both have another from now on, or none.)
        (old.air_shade, self.over.air_shade) = Default::default();
        self.fires.clear();
        // (The look from high up as it was told, today's kept with --old-look.)
        let mut was_drawn = std::mem::replace(scene, next);
        // (A ride's tunnel goes on over the new one from this very frame.)
        scene.trip_from(&mut was_drawn);
        self.look_from_high(old.light.sky.from_high, card, scene);
        self.tint_levels(old.light.sky.tinted);
        if to.is_some() {
            self.over.light.sky.grounds_from(&old.light.sky);
        }
        let galaxy = old.light.galaxy.clone();
        // (The world left stays held, the nearest way back.)
        let left = self.made.enter(world);
        self.others.held.retain(|h| h.id != id);
        if to.is_some() {
            self.gate_left();
        }
        // (What was drawn beside is this world now; the others laid into this one's frame, the scene that takes them told so anew. The bodies
        // near were told in the frame left: told again once the jumper is over.)
        let o = &mut self.others;
        o.beside.clear();
        for l in &mut o.laid {
            l.take_if(|l| l.0 == id);
        }
        (o.bound, o.airs) = (false, [i32::MIN; SCENES_MOST]);
        o.stays.retain(|s| *s != id);
        o.near.clear();
        if to.is_some() {
            self.others.held.push(Held { id: was, world: left });
            // (Its land drawn beside the new one's from the first frame, from its sky and its land as they were: no pop where its ball would be.)
            self.others.ahead.keep(card, pool, (was, left, old), ((scene.size(), self.screen), &self.trust), &mut was_drawn)?;
            if let Some(a) = self.others.ahead.get_mut(was) {
                a.season = season;
            }
            crate::beside::stays(&mut self.others.stays, was);
        } else {
            // (Through a gate: another system, none of this one's worlds near it; its own stars asked for, the old ones shown till they come.)
            let seed = self.over.place().mapped.facts.which.seed;
            if seed != old.place().mapped.facts.which.seed {
                self.made.stars_of(seed, pool);
            }
            for h in self.others.held.drain(..) {
                self.made.let_go(h.world);
            }
            self.made.let_go(left);
            self.others = Others { gone: self.others.gone, ..Default::default() };
        }
        // (Its woods as far as they were grown ahead: `Ahead::grow`. The scene that drew the world left, its pieces' lists copied to the one that draws it
        // beside now: let go of.)
        // (On a job's thread, its woods with it: the frame does not wait for that.)
        let new_woods = forest.unwrap_or_else(|| crate::forest::Forest::new(self.over.place(), pool));
        let was_woods = std::mem::replace(&mut self.forest, new_woods);
        drop(crate::card::beside(pool, Need::Ahead, move || drop((was_drawn, was_woods))));
        if let Some(g) = &galaxy {
            scene.stars(&card.device, &card.queue, g)?;
            self.over.light.galaxy = Some(g.clone());
        }
        // (Aboard the jumper that is taken, one stands or sits in it as one did.)
        let aboard = to.is_some() && self.walking.is_aboard();
        let looked = self.at;
        if !aboard {
            self.walking.anew();
        }
        // (Its hour told as it is now, for where its sky's bodies are; then the jumper where it is from its middle.)
        let size = scene.size();
        let view = View { walks: false, wide: self.wide(), tall: size[1] as f32 / size[0] as f32, across: size[0] };
        self.at = At { up: [0.0, 1.0, 0.0], y: 10.0 * self.over.radius(), yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let squares = self.made.squares().ok_or("no world")?;
        self.over.light.look_at_suns(scene.new_light() && !self.old_suns, self.rays);
        self.over.at(&self.at, &view, squares, &self.when, &mut self.moment);
        let held = self.clock_held();
        if let (Some(ship), Some(to)) = (&mut self.ship, to)
            && ship.over_to(to, axes, &mut self.over, squares, held)
        {
            self.at = ship.eye(&self.over.under.chart, self.over.radius(), [0.0; 2]);
            // (The worlds near as they are from here: those drawn beside before are drawn so from this frame on, none turned to its ball at
            // the switch.)
            ship.told_again(&self.over);
            self.near_now(size, pool);
            if aboard {
                self.kept_aboard(&looked);
            }
        }
        self.hud.modes.arriving.over();
        self.others.gone += 1;
        println!("over to {:?}", self.over.place().mapped.facts.which.body);
        Ok(())
    }
}
