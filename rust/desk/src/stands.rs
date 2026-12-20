//! Where the gate stands in what is flown over: each frame, whether it is here (its own world, its own chart) and in the view, how the eye sees it,
//! the land's light on it, its ground.
use draw::scene::Scene;
use forms::gate::told::Light;

use crate::card::Card;
use crate::gated::{BALL, Gated, Seen};

impl crate::flown::Flown {
    /// The gate this frame: told as it is seen where the chart is its own and it is in the view, left out anywhere else and on any other world.
    pub(crate) fn gate_beat(&self, gated: &mut Option<Gated>, card: &Card, scene: &mut Scene, seen: &world::pieces::Seen, focal: f64) {
        let which = self.over.place().mapped.facts.which;
        if which.body != world::other_world::Body::Gate {
            return scene.gate_told(&card.queue, None, false);
        }
        if gated.is_none() {
            *gated = Gated::of_seed(which.seed);
        }
        let (chart, at) = (&self.over.under.chart, &self.at);
        let [ex, ez] = chart.flat(at.up, self.over.radius());
        let eye = [ex, at.y, ez];
        // (The eye's axes and the chart's there, both in the gate's land's frame: its ball told in the eye's.)
        let frame = chart.frame(at.up);
        let rel: [f64; 3] = core::array::from_fn(|k| BALL.0[k] - eye[k]);
        let way: [f64; 3] = core::array::from_fn(|k| frame[0][k] * rel[0] + frame[1][k] * rel[1] + frame[2][k] * rel[2]);
        let local = seen.axes.map(|a| a[0] * way[0] + a[1] * way[1] + a[2] * way[2]);
        let in_view = seen.sides.iter().all(|s| s[0] * local[0] + s[1] * local[1] + s[2] * local[2] + s[3] >= -BALL.1 * (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt());
        let f = &self.moment.frame;
        let three = |v: base::num::V3<f32>| [f64::from(v.x), f64::from(v.y), f64::from(v.z)];
        let light = Light { from: three(f.u_sunTo), direct: three(f.u_direct), ambient: three(f.u_ambient) };
        let size = scene.size();
        let now = self.when.time;
        let Some(gated) = gated else { return };
        let place = self.over.place().clone();
        if let (Some(squares), true) = (self.made.squares(), chart.at_gate) {
            let ground = gated.ground.get_or_insert_with(|| world::moment::gate_foot::GateFoot::new(&place));
            if let Some(foot) = ground.foot(&place, squares, f, &self.over.light.sky.colors) {
                gated.foot = foot;
            }
            if gated.dhd_high.is_none() {
                gated.dhd_high = ground.high_at(&place, squares, [forms::dhd::told::SPOT[0], forms::dhd::told::SPOT[1]]);
            }
        }
        let here = chart.at_gate.then(|| Seen { eye, axes: seen.axes.map(|a| core::array::from_fn(|k| frame[k][0] * a[0] + frame[k][1] * a[1] + frame[k][2] * a[2])), px: focal, size: (f64::from(size[0]), f64::from(size[1])), light, foot: gated.foot });
        // (Its machine, a frame on: what the gate and its DHD show of it.)
        let dialled = gated.dialled.get_or_insert_with(|| crate::dialled::Dialled::new(which.seed, self.dialled));
        if let Some(dhd) = &mut gated.dhd {
            if let (true, true, Some(high)) = (self.uses, chart.at_gate, gated.dhd_high) {
                let back = seen.axes[2];
                dialled.press(&dhd.keys, high, eye, core::array::from_fn(|k| -(frame[k][0] * back[0] + frame[k][1] * back[1] + frame[k][2] * back[2])), now);
            }
            (gated.doing, dhd.look) = dialled.beat(&dhd.keys, now);
        }
        scene.gate_light(&card.queue, &if chart.at_gate { dialled.light(&gated.doing, gated.horizon.glow(), now, self.over.light.open()[1]) } else { sim::gate_light::numbers(None, self.over.light.open()[1], &[]).flat() });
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
