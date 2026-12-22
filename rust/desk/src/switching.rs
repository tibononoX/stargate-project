//! From world to world by ship: the worlds of its system the jumper nears are made ahead, unseen, on the jobs' threads (`sim::near` says
//! which, and when), the nearest with its sky, its land and its scene ready on the card; when its frame takes the jumper, that world is the
//! one flown over from this beat on, the jumper where it was from its middle. No cover and no wait: only what is ready takes it.
use base::jobs::Pool;
use draw::scene::Scene;
use rules::bodies::Role;
use sim::drive::{moon_reach, nose_of};
use sim::near::{HeldAs, May, Near, Own, Wanted, worlds_near, worlds_wanted};
use sim::space::{self, Which as Key};
use world::moment::{At, View};
use world::worlds::Which;

use crate::ahead::{Ahead, Making, WorldId};
use crate::card::Card;
use crate::flown::Flown;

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
    /// Which of its system's planets have ground, once asked.
    lands: Vec<(u8, bool)>,
    /// The one got ready to be gone over to.
    pub(crate) ahead: Making,
    /// The sky's balls whose ground the card keeps, by their places on the system's map: the coarse one, the finer (`Skyward::tell`); so many
    /// pixels a radian of the view.
    pub(crate) balls: Vec<(u32, bool, bool)>,
    pub(crate) per_radian: f64,
    /// The one whose land is drawn beside one's own this beat, and the eye over it (`beside.rs`); which of those made, at what size, the scene
    /// was last told to lay in.
    pub(crate) beside: Option<crate::beside::Beside>,
    pub(crate) laid: Option<(u64, [u32; 2])>,
    /// What the scene beside took on the card, once it was first drawn (none inside where the card tells no time).
    pub(crate) times: Option<Option<crate::window::Clock>>,
    /// How many times one went over to another world.
    pub gone: u32,
    /// The world left at the last switch: drawn beside by its own scene while that is held, however small (`beside.rs`).
    pub(crate) left: Option<u32>,
    /// Whether the world beside was left undrawn this beat, out of the view (`beside::in_view`); which it was.
    pub(crate) unseen: bool,
    pub(crate) aside: Option<u32>,
}
impl Flown {
    /// A beat of the worlds beside its own: those the jumper nears made ahead, the one that takes it gone over to, sat in it in space. On the
    /// chart and on foot, those near the eye, still drawn beside as long as their relief is seen, none taking it (the owner, 2026-12-22: "Remove
    /// that limit completely").
    pub(crate) fn others(&mut self, card: &Card, pool: &Pool, scene: &mut Scene) -> Result<(), String> {
        let Some(s) = self.ship.as_ref() else {
            self.others.near.clear();
            return Ok(());
        };
        let (aloft, bodies) = (s.flying.aloft.filter(|_| self.seated), s.bodies());
        let (at, ahead) = aloft.map_or_else(
            || (self.at.up.map(|c| c * (self.over.radius() + self.at.y)), crate::beside::ahead_of(&self.at, &self.over.under.chart)),
            |a| (a.p, nose_of(a.q)),
        );
        let detail = self.detail();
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
            // (The gate's planet too, the world one came from: its moons' planet.)
            let gate = |k: u8| map.system.planets.get(usize::from(k)).is_some_and(|p| p.gate);
            o.lands.extend(bodies.iter().filter_map(|b| if let Key::Planet(k) = b.key { Some((k, gate(k) || world::worlds::Facts::new(Which { seed, body: world::other_world::Body::Planet(k) }).is_some())) } else { None }));
        }
        let (lands, size) = (&o.lands, scene.size());
        // (Every moon a world, a small one too, taken within as many of its radii as it lets go of the ship at least: phase 9a.)
        let may = May { land: &|k| lands.iter().any(|l| l.0 == k && l.1), big_as: 0.0, least: sim::drive::MOON_REACH_LEAST, per_radian: f64::from(size[0]) / (2.0 * wide), target: None };
        o.per_radian = may.per_radian;
        if o.near.capacity() == 0 {
            o.near.reserve(sim::flying::BODIES);
        }
        worlds_near(at, ahead, &own, bodies, &may, &mut o.near);
        o.told.clear();
        o.told.extend(o.held.iter().map(|h| HeldAs { id: h.id, whole: self.made.placed(h.world).is_some(), scene: o.ahead.has(h.id) }));
        worlds_wanted(&o.near, &o.told, &mut o.wanted);
        // (The world left, while its own scene stands for it beside, kept: let go of, it would change at once to its ball where one sees it.)
        let left = o.left;
        o.wanted.leave.retain(|id| Some(*id) != left);
        // Let go of; made ahead.
        for id in &o.wanted.leave {
            if let Some(k) = o.held.iter().position(|h| h.id == *id) {
                self.made.let_go(o.held.swap_remove(k).world);
            }
            o.ahead.let_go(*id);
        }
        if let Some(id) = o.wanted.make
            && let Some(which) = Which::of_map(seed, map, id as usize)
            && let Some(world) = self.made.ahead(which, pool)
        {
            o.held.push(Held { id, world });
        }
        // Its sky, its land and its scene, for the nearest that is to have them.
        let wants = o.wanted.scenes.first().copied().and_then(|id| o.held.iter().find(|h| h.id == id));
        if let Some((h, place)) = wants.and_then(|h| Some((h, self.made.placed(h.world)?))) {
            o.ahead.ask(h.id, h.world, place, detail, pool);
        }
        o.ahead.beat(card, pool, (size, self.screen), &self.trust)?;
        // Its frame takes the jumper: only one that is ready, and only in space.
        let Some((ahead, to)) = o.near.iter().find(|n| n.takes && aloft.is_some()).and_then(|n| Some((o.ahead.take(n.id)?, n.b))) else { return Ok(()) };
        self.over_to(card, pool, scene, ahead, Some(&to))
    }
    /// Over to the world made ahead (`to`, among the bodies of the sky left; none: one of another system, through a gate): its sky, its land and its scene this one's from now on.
    pub(crate) fn over_to(&mut self, card: &Card, pool: &Pool, scene: &mut Scene, ahead: Ahead, to: Option<&space::Body>) -> Result<(), String> {
        let Ahead { id, world, over, scene: next, .. } = ahead;
        let (axes, was) = (self.over.light.hour.heavens.axes, self.over.light.sky.system.me as u32);
        let old = std::mem::replace(&mut self.over, over);
        // (The look from high up as it was told, today's kept with --old-look.)
        let _ = std::mem::replace(scene, next);
        self.look_from_high(old.light.sky.from_high, card, scene);
        let galaxy = old.light.galaxy.clone();
        // (The world left stays held, the nearest way back.)
        let left = self.made.enter(world);
        self.others.held.retain(|h| h.id != id);
        // (What was drawn beside is this world now; the bodies near were told in the frame left.)
        (self.others.beside, self.others.laid) = (None, None);
        self.others.near.clear();
        if to.is_some() {
            self.others.held.push(Held { id: was, world: left });
            self.others.lands.clear();
            // (Its land drawn beside the new one's from the first frame, from its sky and its land as they were: no pop where its ball would be.)
            self.others.ahead.keep(card, pool, (was, left, old), (scene.size(), self.screen), &self.trust)?;
            self.others.left = Some(was);
        } else {
            // (Through a gate: another system, none of this one's worlds near it.)
            for h in self.others.held.drain(..) {
                self.made.let_go(h.world);
            }
            self.made.let_go(left);
            self.others = Others { gone: self.others.gone, ..Default::default() };
        }
        if let Some(g) = &galaxy {
            scene.stars(&card.device, &card.queue, g)?;
            self.over.light.galaxy = Some(g.clone());
        }
        let place = self.over.place().clone();
        self.forest = crate::forest::Forest::new(&place, pool);
        self.walking.anew();
        // (Its hour told as it is now, for where its sky's bodies are; then the jumper where it is from its middle.)
        let size = scene.size();
        let view = View { walks: false, wide: self.wide(), tall: size[1] as f32 / size[0] as f32, across: size[0] };
        self.at = At { up: [0.0, 1.0, 0.0], y: 10.0 * self.over.radius(), yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let squares = self.made.squares().ok_or("no world")?;
        self.over.at(&self.at, &view, squares, &self.when, &mut self.moment);
        if let (Some(ship), Some(to)) = (&mut self.ship, to)
            && ship.over_to(to, axes, &mut self.over, squares, self.still)
        {
            self.at = ship.eye(&self.over.under.chart, self.over.radius(), [0.0; 2]);
        }
        self.others.gone += 1;
        println!("over to {:?}", self.over.place().mapped.facts.which.body);
        Ok(())
    }
}
