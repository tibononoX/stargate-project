//! The ships where they stand in what is flown over, each frame, the one at hand and those that stand by (`berths.rs`): how each is parked and shown (`sim::ship`'s body), the sun's way
//! and the light there, the sun's near map, the eye; drawn by `shipped.rs`, each in its turn (`Scene::ship_in_turn`).
use draw::scene::Scene;
use forms::jumper::told::{Look, Parked, WorldLight};
use sim::ship::{STANDS, matrix_of};
use sim::aboard::in_view::{Gaze, along};
use sim::aboard::lamps::{InCabin, SpaceLit, lamps_dimmed, outside_lux, outside_seen, space_lit};

use crate::boarding::{Boarding, parked_of};
use crate::card::Card;
use crate::piloting::Piloting;
use crate::shipped::{Seen, Shipped};

/// A sun gone behind a ship's wall out of the window, or come from it, goes or comes in the eye in so long, s.
const WALLED: f64 = 0.15;

impl crate::flown::Flown {
    /// The light on the jumper kept from its planet's middle, out of the air, and the sun's way there on the chart; none under that, where it has
    /// the land's. (Lit as the land under it, it was black, and its cabin, wherever that land had its night: ticket 97.)
    fn in_space(&self) -> Option<(SpaceLit, [f64; 3])> {
        let (fl, light, f) = (&self.ship.as_ref()?.flying, &self.over.light, &self.moment.frame);
        fl.aloft.as_ref()?;
        let open = f64::from(f.u_eye);
        let (sun, g) = (&light.hour.sun, f.u_groundLight);
        let mut lit = space_lit(light.hour.star, [sun.light, fl.sun], open, [g.x, g.y, g.z].map(f64::from), [self.over.radius(), self.at.y]);
        // (By a star near enough to be a fire in the view, in that fire's colour, and held as it is.)
        lit.direct = light.hour.cast[0].on(lit.direct);
        lit.ground = self.others.lit_below(lit.ground, open);
        Some((lit, [sun.at[0], sun.at[1], -sun.at[2]]))
    }
    /// The star where the eye sees it, right, up and ahead of it, and the cosine of how wide it is, once it is so wide that words are laid over it; over 1 else.
    pub(crate) fn star_seen(&self) -> [f32; 4] {
        let sun = &self.over.light.hour.sun;
        if sun.radius < 0.05 || self.ship.as_ref().is_none_or(|s| s.flying.aloft.is_none()) {
            return [0.0, 0.0, 0.0, 2.0];
        }
        let to = [sun.at[0], sun.at[1], -sun.at[2]];
        let [x, y, z] = crate::dhd_hand::view_axes(&self.at).map(|a| (a[0] * to[0] + a[1] * to[1] + a[2] * to[2]) as f32);
        // (Its third way is back.)
        [x, y, -z, sun.radius.cos() as f32]
    }
    /// What the ground under it sends up to the jumper in space, for an eye open as by day.
    pub(crate) fn sent_up(&self) -> Option<[f64; 3]> {
        let open = f64::from(self.moment.frame.u_eye);
        self.in_space().filter(|_| open > 0.0).map(|(lit, _)| lit.ground.map(|c| c / open))
    }
    /// The light outside where the eye is, lux on level ground (out of the air, on a face turned to the sun), as the frame before was told it; high up
    /// no less than what is in view there closes the eye for.
    pub(crate) fn outside(&self) -> f64 {
        let f = &self.moment.frame;
        let three = |v: base::num::V3<f32>| [f64::from(v.x), f64::from(v.y), f64::from(v.z)];
        let cd = if f.u_adapted.y > 0.0 { 1.0 / f64::from(f.u_adapted.y) } else { 0.0 };
        let outside = match self.in_space() {
            Some((lit, _)) => outside_lux(lit.direct, [0.0; 3], 1.0, cd),
            None => outside_lux(three(f.u_direct), three(f.u_ambient), f64::from(f.u_sunTo.y), cd),
        };
        outside_seen(outside, f64::from(f.u_adapted.x), self.high())
    }
    /// The cabin of the ship the eye sees the most of, as a room it is in, its lamps as they are about to be, and whether they are on their way up: the eye metered by
    /// their light as much as it sees of it, its view so high for its width (`tall`). None: no ship here.
    pub(crate) fn cabin_seen(&self, tall: f64) -> Option<(InCabin, bool)> {
        let wide = f64::from(self.wide());
        let eye = Gaze { at: self.eye_there(), axes: crate::dhd_hand::view_axes(&self.at), half: [wide, wide * tall] };
        self.vessels().filter_map(|v| self.cabin_of(v, &eye)).reduce(|a, b| if b.0.share > a.0.share { b } else { a })
    }
    /// A sun out of the window, from a ship's rooms: in the eye by whether a wall is before it or a way out, not as it was last seen (the owner, 2026-12-29: "in orbit I
    /// could see the sun's glare through the tel'tak"). By the moment last told, `s` seconds on; in the window, as the card counts it.
    pub(crate) fn suns_behind_walls(&mut self, s: f64) {
        let see = self.moment.see;
        for (k, sun) in self.moment.suns().into_iter().enumerate() {
            let way = [0, 1, 2].map(|i| f64::from(sun[i]));
            if sun[3] <= 0.0 || draw::sunseen::in_window(&see, way) {
                continue;
            }
            let eye = along(self.eye_there(), rules::vec3::unit3(way));
            let Some((c, _)) = self.vessels().filter_map(|v| self.cabin_of(v, &eye)).reduce(|a, b| if b.0.share > a.0.share { b } else { a }).filter(|c| c.0.share > 0.0) else { continue };
            let seen = &mut self.over.back.sun_seen.get_or_insert([1.0; 3])[k];
            *seen += (c.out - *seen) * (1.0 - (-s.max(0.0) / WALLED).exp());
        }
    }
    fn cabin_of(&self, (p, boarding): (&Piloting, Option<&Boarding>), eye: &Gaze) -> Option<(InCabin, bool)> {
        let (b, boarding) = (&p.flying.ship, boarding?);
        let [now, soon] = self.ship_lit(p, boarding);
        let c = boarding.seen(&parked_of(b), &b.craft.spec().plan.without(soon, p.switches.taken()), eye, self.ship_flown(Some(boarding)));
        // (Its lamps on their way up: the eye closes with them, not after, as today's.)
        Some((c, b.craft.spec().plan.brightens(&now, &soon)))
    }
    /// Where the eye this frame is drawn from is, on its chart.
    pub(crate) fn eye_there(&self) -> [f64; 3] {
        let [x, z] = self.over.under.chart.flat(self.at.up, self.over.radius());
        [x, self.at.y, z]
    }
    /// Where the jumper is, as the eye this frame is drawn from is told (`Moment::stood`): what the smoothing over frames looks for its hull and its
    /// cabin by (ticket 135: they shivered as it flew, looked for where the land had been). From the eye as it is drawn, on its chart.
    pub(crate) fn ridden(&self) -> Option<([f64; 3], [[f64; 3]; 3])> {
        let p = crate::boarding::parked_of(&self.ship.as_ref()?.flying.ship);
        let (chart, stood) = (&self.over.under.chart, &self.moment.stood);
        let ([ex, ez], frame) = (chart.flat(self.at.up, self.over.radius()), chart.frame(self.at.up));
        let told = |v: [f64; 3]| [0, 1, 2].map(|k| frame[0][k] * v[0] + frame[1][k] * v[1] + frame[2][k] * v[2]);
        let off = told([p.at[0] - ex, p.at[1] - self.at.y, p.at[2] - ez]);
        Some(([0, 1, 2].map(|k| stood.at[k] + off[k]), [0, 3, 6].map(|c| told([p.turn[c], p.turn[c + 1], p.turn[c + 2]]))))
    }
    /// The ships this frame, timed; none of them in the first beats of a world gone over to (`tripping.rs`). Each has its place among them, by its ID (
    /// `Shipped::who`); nothing is drawn where none is.
    pub(crate) fn ships_beat(&self, shipped: &mut Vec<Shipped>, by: (&Card, &base::jobs::Pool), scene: &mut Scene, focal: f64) -> Result<crate::flown::Timed, String> {
        let (from, yet) = (web_time::Instant::now(), self.jumper_yet());
        let (own, inside) = (self.ship.as_ref().map(|p| p.id), self.aboard_what());
        scene.smoothing().ridden = self.ridden();
        self.places_told(shipped);
        // (Who is in which told of all before any is drawn: he is lit by that one's light.)
        for (k, s) in shipped.iter().enumerate() {
            scene.ship_in_turn(k);
            scene.ship_has_him(s.who.is_some() && inside == s.who, s.who.is_some() && own == s.who);
        }
        scene.ship_in_turn(0);
        let mut done = scene.ship_lights_him(&by.0.device);
        for k in 0..shipped.len() {
            scene.ship_in_turn(k);
            let (before, from) = shipped.split_at_mut(k);
            let Some((s, after)) = from.split_first_mut() else { break };
            match self.vessels().find(|v| s.who == Some(v.0.id)).filter(|_| yet && done.is_ok()) {
                Some(ship) => {
                    let craft = s.craft();
                    for o in before.iter().chain(&*after).filter(|o| o.craft() == craft && self.posed.is_none()) {
                        s.shares(o);
                    }
                    done = self.ship_beat(ship, s, by, scene, focal);
                }
                None => scene.ship_begun(),
            }
        }
        scene.ship_in_turn(0);
        done.map(|()| (&"the ships" as &&str, from, from.elapsed()))
    }
    /// A place for each ship that is here: the one it had; else one no ship here has, of its craft if there is one, that has its meshes already.
    fn places_told(&self, shipped: &mut Vec<Shipped>) {
        for id in self.vessels().map(|v| v.0.id) {
            if shipped.iter().any(|s| s.who == Some(id)) {
                continue;
            }
            let free = |s: &Shipped| s.who.is_none_or(|w| self.vessels().all(|v| v.0.id != w));
            let k = shipped.iter().position(|s| free(s) && s.craft() == id.craft).or_else(|| shipped.iter().position(free));
            let k = k.unwrap_or_else(|| {
                shipped.push(Shipped::default());
                shipped.len() - 1
            });
            shipped[k].taken_by(id);
        }
    }
    /// The light on the land where the eye is, as a ship there is told it.
    pub(crate) fn land_lit(&self) -> WorldLight {
        let f = &self.moment.frame;
        let three = |v: base::num::V3<f32>| [f64::from(v.x), f64::from(v.y), f64::from(v.z)];
        WorldLight { direct: three(f.u_direct), ambient: three(f.u_ambient), ground: Some(three(f.u_groundLight)), wide: [0.0; 4], adapt: f64::from(f.u_adapted.x), cd: if f.u_adapted.y > 0.0 { 1.0 / f64::from(f.u_adapted.y) } else { 0.0 } }
    }
    /// The eye as a ship is seen from it.
    pub(crate) fn eye_seen(&self, scene: &Scene, focal: f64) -> Seen {
        let size = scene.size();
        Seen { eye: self.eye_there(), axes: crate::dhd_hand::view_axes(&self.at), px: focal, size: (f64::from(size[0]), f64::from(size[1])) }
    }
    /// One of them this frame, on this world's chart.
    fn ship_beat(&self, (p, boarding): (&Piloting, Option<&Boarding>), shipped: &mut Shipped, (card, pool): (&Card, &base::jobs::Pool), scene: &mut Scene, focal: f64) -> Result<(), String> {
        let b = &p.flying.ship;
        let parked = Parked { at: sim::views::foot_of(b), turn: matrix_of(b.q) };
        // (Parked, its ramp down and its door open, as today's has it; flown, its ramp up.)
        let door = if b.craft.rooms().is_some() { 0.0 } else { 1.0 };
        let mut look = self.ship_look(b, boarding).unwrap_or(Look { lift: STANDS, power: [0.0; 2], panels: None, dials: None, groups: None, drive: b.drive, turn: 0.0, pods: b.pods.at, door, head: 0.0, weapons: 0.0, gear: 1.0 - b.pods.at, hood: 0.0, whites: 0.0, low: if b.touching { 1.0 } else { 0.0 } });
        let craft = self.posed.map_or(b.craft, |p| p.craft);
        shipped.shows(craft);
        shipped.pinned = self.posed.and_then(|p| p.level);
        // (Its lamps dimmed by the light outside, as today's: at night a few hundredths of what they give by day. Drawn full, its cabin was
        // white at night: the owner, 2026-12-22, "jumper light is overly bright".)
        // (What stands for one in a viewer has its look's alone.)
        let lit = boarding.filter(|g| g.craft() == craft).map(|g| self.ship_lit(p, g)[0]);
        let plan = &craft.spec().plan;
        let lit = lit.unwrap_or_else(|| plan.of(lamps_dimmed(look.power, look.panels, look.dials, self.outside(), self.ship_flown(boarding))));
        let (power, panels) = plan.told(&lit);
        // (Its glow is a part of the jumper's model alone.)
        let head = self.head_lit(b.craft) && b.craft.rooms().is_none();
        (look.power, look.panels, look.groups, look.head) = (power, Some(panels), Some(lit), if head { 1.0 } else { 0.0 });
        look.whites = p.switches.taken();
        let (lit, space) = (self.land_lit(), self.in_space().filter(|_| p.flying.aloft.is_some()));
        let lit = space.map_or(lit, |(s, _)| {
            // (As wide as it is in the view: its light comes from all of that, the less of it a beam.)
            let wide = self.over.light.hour.sun.radius.sin();
            let [r, g, b] = s.direct;
            WorldLight { direct: s.direct.map(|c| c * (1.0 - wide.powi(12))), ambient: [0.0; 3], ground: Some(s.ground), wide: [r, g, b, wide], ..lit }
        });
        let to = self.moment.frame.u_sunTo;
        let sun = space.map_or([to.x, to.y, to.z].map(f64::from), |s| s.1);
        let eye = self.eye_seen(scene, focal);
        let map = self.over.suns.cast();
        // (Drawn into the view only where the eye sees it: its ball, whichever way it is turned, out of the view or behind hills and thick woods, and it
        // only casts. From inside it, always.)
        let seen = self.sight.shows(parked.at, craft.numbers().reach).then_some(&eye);
        // (It stood still on its chart there, and the near map's own grain speckled its rim, till another world's frame took it: 2026-12-25.)
        shipped.alone = space.is_some();
        scene.ship_worn(self.ship_worn(p.id));
        shipped.beat((card, pool, self.whole), scene, (&parked, &look), sun, &lit, map.as_ref().map(|(k, see)| (*k, see)), seen)
    }
}
