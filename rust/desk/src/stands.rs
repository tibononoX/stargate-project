//! Where the gate stands in what is flown over: each frame, whether it is here (its own world, its own chart) and in the view, how the eye sees it,
//! the land's light on it, its ground.
use draw::scene::Scene;
use forms::gate::told::Light;
use base::jobs::{Pool, State};

use crate::card::Card;
use crate::gated::{BALL, Gated, Seen};

/// Over a world by ship from so high, m, nothing that stands on it is seen: a gate and its DHD, some 9 m round, are under a pixel.
const FAR_OVER: f64 = 20_000.0;

impl crate::flown::Flown {
    /// Whether it is flown over so high that nothing standing on its land is seen, played: what stands there is made ready aside, a part at a time.
    pub(crate) fn far_over(&self) -> bool {
        !self.settles() && !self.trip.going() && self.high() > FAR_OVER
    }
    /// The gate this frame: told as it is seen where the chart is its own and the eye sees it (`sight.rs`), left out anywhere else and on any other world.
    pub(crate) fn gate_beat(&mut self, gated: &mut Option<Gated>, (card, pool): (&Card, &Pool), scene: &mut Scene, focal: f64) {
        let which = self.over.place().mapped.facts.which;
        self.lava_beat();
        self.plants_shine();
        if which.body != world::other_world::Body::Gate {
            // (No gate here: what is molten alone, as bright as the eye is open.)
            self.lamps_told(card, scene, sim::gate_light::numbers(None, self.over.light.open()[1], &[]), false);
            return scene.gate_told(&card.queue, None, false);
        }
        if gated.is_none() {
            // (Gone over to by ship, so high over its land that none of it would be seen: made on a job's thread, there long before it is.)
            if self.far_over() {
                let ago = self.dialled;
                let asked = self.others.gate_made.get_or_insert_with(|| crate::gate_ahead::made(card, pool, which.seed, Some(ago)));
                match asked.take() {
                    State::Waiting => return scene.gate_told(&card.queue, None, false),
                    State::Done(g) => (*gated, self.others.gate_made) = (g, None),
                    State::Failed => self.others.gate_made = None,
                }
            }
            if gated.is_none() {
                *gated = Gated::of_seed(which.seed);
            }
        }
        let (chart, at) = (&self.over.under.chart, &self.at);
        let [ex, ez] = chart.flat(at.up, self.over.radius());
        let eye = [ex, at.y, ez];
        // (Its ball, it and its DHD: in the view and not behind hills nor thick woods, or none of them is drawn into it; out of it, they still cast.)
        let in_view = self.sight.shows(BALL.0, BALL.1);
        let f = &self.moment.frame;
        let three = |v: base::num::V3<f32>| [f64::from(v.x), f64::from(v.y), f64::from(v.z)];
        let light = Light { from: three(f.u_sunTo), direct: three(f.u_direct), ambient: three(f.u_ambient) };
        let size = scene.size();
        let now = self.when.played;
        let Some(gated) = gated else { return };
        gated.footing = self.posed.unwrap_or_default().footing();
        let place = self.over.place().clone();
        if let (Some(squares), true) = (self.made.squares(), chart.at_gate) {
            let ground = gated.ground.get_or_insert_with(|| world::moment::gate_foot::GateFoot::new(&place));
            if let Some(foot) = ground.foot(&place, squares, f, &self.over.light.sky.colors) {
                gated.foot = foot;
                if let (Some(stands), true) = (ground.stands(&place, squares), in_view) {
                    self.weathered((card, scene), (&stands, &foot, which.seed), &gated.creepers);
                }
            }
            if gated.along.is_none() {
                gated.along = ground.along(&place, squares, world::moment::gate_foot::WATER);
            }
            if gated.dhd_high.is_none() {
                gated.dhd_high = ground.high_at(&place, squares, [forms::dhd::told::SPOT[0], forms::dhd::told::SPOT[1]]);
            }
        }
        let here = chart.at_gate.then(|| Seen { eye, axes: crate::dhd_hand::view_axes(&self.at), px: focal, size: (f64::from(size[0]), f64::from(size[1])), light, foot: gated.foot });
        // (Its machine, a frame on: what the gate and its DHD show of it.)
        let dialled = gated.dialled.get_or_insert_with(|| crate::dialled::Dialled::new(which.seed, self.dialled));
        if let Some(dhd) = &mut gated.dhd {
            // (Used by hand on foot: `dhd_hand.rs`.)
            if let (true, Some(high), true) = (chart.at_gate, gated.dhd_high, self.walks && !self.seated) {
                let place = forms::dhd::told::place_at(high);
                let size = sim::dhd_use::Size { w: f64::from(size[0]), h: f64::from(size[1]) };
                let drawn = sim::dhd_use::Eye { x: eye[0], y: eye[1], z: eye[2], pitch: self.at.pitch, yaw: self.at.yaw, level: 0.5, roll: self.at.roll };
                let told = crate::dhd_hand::Told { now, key: sim::dhd_use::Key { pressed: self.uses, down: self.controls.using() }, feet: self.walking.feet(), eyes: !self.walking.behind(), eye: drawn, focal, size, idle: sim::dhd_use::idle(dialled.machine.gate(dialled.here).as_ref()) };
                let mut pressed = None;
                gated.hand.beat(&told, high, &dhd.keys, |part| pressed = Some((part, sim::dhd_use::pressed_at(part, &place, &dhd.keys))));
                // (His hand goes to it, and presses it as it arrives.)
                let own_eye = self.walking.feet().map_or(eye, |[x, y, z]| [x, y + crate::walking::EYES, z]);
                self.used.dhds(&self.walking, own_eye, pressed).into_iter().flatten().for_each(|part| dialled.press_part(part, &dhd.keys, now));
                dhd.over = gated.hand.on.filter(|_| self.used.dials);
            } else {
                gated.hand.leave();
                dhd.over = None;
            }
            gated.doing = dialled.beat(&dhd.keys, now, &mut dhd.look);
        }
        self.gate_posed((&mut gated.doing, gated.dhd.as_mut()), dialled, now);
        let its = if chart.at_gate { dialled.light(&gated.doing, gated.horizon.glow(), (now, gated.horizon.clock()), &self.over.light) } else { sim::gate_light::numbers(None, self.over.light.open()[1], &[]) };
        self.lamps_told(card, scene, its, chart.at_gate);
        let wormhole = dialled.moves.and_then(|m| m.wormhole).map(|w| (w.passage, w.vortex));
        gated.horizon.beat(card, scene, wormhole, (now, self.when.since), here.as_ref().filter(|_| in_view));
        gated.kawoosh.beat(card, scene, wormhole, now, here.as_ref().filter(|_| in_view), gated.horizon.bent);
        gated.beat(card, scene, now, here.as_ref(), in_view);
        let by = here.as_ref().zip(gated.dhd_high).map(|(s, high)| (s, high, three(f.u_groundLight)));
        if let Some(dhd) = &mut gated.dhd {
            dhd.beat(card, scene, now, by, in_view);
        }
    }
}
