//! Another world's land beside one's own (the plan's phase 9a, step 4; today's heldWorlds.ts `others`): a moon made ahead, airless, near
//! enough that its relief shows (`sim::near::LAND_PX`), is drawn by its own scene from the same eye, seen from its middle in its land's frame,
//! and laid into this one's view where it is nearer than all of this one's land (`pass/others.wgsl`), its ball left out of the sky. When its
//! frame takes the ship (`switching.rs`), that scene, which drew it so the frame before, is the one drawn: the moon does not change at the switch.
use draw::ground::MOST;
use draw::scene::Scene;
use sim::near::{LAND_PX, RELIEF};
use sim::space::Kind;
use sim::views::eye_turn;
use world::moment::{At, Chart, View};
use world::worlds::Eye;

use crate::ahead::WorldId;
use crate::card::Card;
use crate::flown::{Flown, REACH};

/// A way or a place, m.
type V3 = [f64; 3];

/// The world drawn beside: its place on the system's map, its world, the eye over it this beat.
#[derive(Clone, Copy, Debug)]
pub struct Beside {
    pub id: u32,
    pub world: WorldId,
    pub at: At,
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// An eye over one world (`here`: its chart, its radius, its land's ways in the system's, its hour's `heavens.axes`) as it is over another
/// (`there`: where that one's middle is from this one's, in this one's land's frame; its chart, its radius, its axes): the same place, the same
/// ways. As the ship is carried over at the switch (`sim::flying` `seen_from`, `gone_over`), the eye with it.
pub fn seen_there(at: &At, (chart, r, axes): (&Chart, f64, &[V3; 3]), (middle, chart_there, r_there, axes_there): (V3, &Chart, f64, &[V3; 3])) -> At {
    let frame = chart.frame(at.up);
    let own = packet::eye::axes(&packet::Eye { yaw: at.yaw as f32, pitch: at.pitch as f32, roll: at.roll as f32, at: [0.0; 3], wide: 1.0 });
    let in_land = |v: [f32; 3]| -> V3 { core::array::from_fn(|i| (0..3).map(|k| f64::from(v[k]) * frame[k][i]).sum()) };
    // (Out of this land's frame into the system's ways, then into that land's.)
    let over = |v: V3| -> V3 {
        let s: V3 = core::array::from_fn(|i| (0..3).map(|k| axes[k][i] * v[k]).sum());
        core::array::from_fn(|k| dot(s, axes_there[k]))
    };
    let p = over(core::array::from_fn(|i| at.up[i] * (r + at.y) - middle[i]));
    let far = dot(p, p).sqrt();
    let up = p.map(|c| c / far);
    let there = chart_there.frame(up);
    let local = |v: V3| -> V3 { core::array::from_fn(|k| dot(v, there[k])) };
    let (right, back) = (local(over(in_land(own[0]))), local(over(in_land(own[2]))));
    let [yaw, pitch, roll] = eye_turn(back.map(|c| -c), right);
    At { up, y: far - r_there, yaw, pitch, roll }
}

/// Whether a world's ball (its place on the system's map; so many of its radii off; `per_radian`: the view's px a radian) has its ground kept
/// as the sky asks for it: the coarse one, and the finer if it is drawn as wide as that is asked from (skyward.rs).
fn ball_kept(balls: &[(u32, bool, bool)], id: u32, radii: f64, per_radian: f64) -> bool {
    let across = 2.0 * (1.0 / radii.max(1.0)).asin() * per_radian;
    balls.iter().any(|&(b, small, fine)| b == id && small && (fine || across < crate::skyward::FINE_FROM))
}

/// The way the eye looks, in its land's frame.
pub(crate) fn ahead_of(at: &At, chart: &Chart) -> V3 {
    let frame = chart.frame(at.up);
    let back = packet::eye::axes(&packet::Eye { yaw: at.yaw as f32, pitch: at.pitch as f32, roll: at.roll as f32, at: [0.0; 3], wide: 1.0 })[2];
    core::array::from_fn(|i| -(0..3).map(|k| f64::from(back[k]) * frame[k][i]).sum::<f64>())
}

/// Whether a ball (its middle from this world's, in its land's frame; how far out its land and its air reach, m) is within the view from `at`
/// over this world (`r`, its radius; `wide`: the tangent of half the view's width), with room for a window as tall as it is wide and a tenth
/// of a radian more: a world beside is drawn a little before it comes in, its frame before smoothed with it. What the player cannot see is not
/// drawn (the owner's rule).
pub fn in_view(at: &At, (chart, r): (&Chart, f64), (middle, reach): (V3, f64), wide: f64) -> bool {
    let to: V3 = core::array::from_fn(|i| middle[i] - at.up[i] * (r + at.y));
    let far = dot(to, to).sqrt();
    if far <= reach {
        return true;
    }
    let off = (dot(to, ahead_of(at, chart)) / far).clamp(-1.0, 1.0).acos();
    off - (reach / far).asin() < (wide * core::f64::consts::SQRT_2).atan() + 0.1
}

impl Flown {
    /// The world whose land is drawn beside one's own this beat, if any, and the eye over it, for its squares: the nearest moon or planet the
    /// ship nears whose scene is ready, its relief seen, or the world left at the switch, which its scene drew till then (no pop to its ball); its
    /// air round it as its own scene draws it (`pass/others.wgsl`); at any height (the owner, 2026-12-22: "Remove that limit completely"; under
    /// 100 km the sky's bodies are where they are from the ground under the eye: its land is laid in from the eye, the ring of its air told the
    /// sky from there, as far off as 100 km is from that world, 0.015° from 384,000 km, 0.3° from 20,000). Out of
    /// the view (`in_view`) it is not drawn, its squares kept round its eye all the same, so that it is
    /// drawn the beat it comes in. The world left is let go of to its ball once its relief is under half a pixel and the ball's ground is
    /// kept as the sky asks for it (`ball_kept`; the owner, 2026-12-22: "Full scene only when its relief can be seen"), while it is out of
    /// the view: a ball and its world's own scene are not lit alike yet (a crescent with air, BUGS.md), so that it changes where none sees it.
    pub(crate) fn beside_at(&mut self) -> Option<(WorldId, Eye)> {
        let unseen = self.others.aside.filter(|_| self.others.unseen);
        (self.others.beside, self.others.unseen, self.others.aside) = (None, false, None);
        let (chart, r, axes) = (self.over.under.chart, self.over.radius(), self.over.light.hour.heavens.axes);
        let wide = f64::from(self.wide());
        let o = &mut self.others;
        if let Some(l) = o.left
            && unseen == Some(l)
            && o.near.iter().any(|n| n.id == l && n.px < LAND_PX && ball_kept(&o.balls, l, n.near, o.per_radian))
        {
            o.left = None;
        }
        // (Of those, the one whose scene is made: one at a time.)
        let n = o.near.iter().find(|n| matches!(n.b.key.kind(), Kind::Moon | Kind::Planet) && (n.px >= LAND_PX || o.left == Some(n.id)) && o.ahead.has(n.id))?;
        let (id, middle) = (n.id, n.b.at);
        let a = o.ahead.ready(id)?;
        let (r_there, axes_there) = (a.over.radius(), a.over.light.hour.heavens.axes);
        let at = seen_there(&self.at, (&chart, r, &axes), (middle, &a.over.under.chart, r_there, &axes_there));
        let high = (at.y - a.over.under.high).max(0.0) / self.finer;
        let on = Eye { at: a.over.place().globe.to_map(at.up).map(|v| v * (1.0 + at.y / r_there)), high, reach: REACH };
        let shown = in_view(&self.at, (&chart, r), (middle, r_there + RELIEF.max(a.over.light.sky.air.top)), wide);
        (o.beside, o.unseen, o.aside) = (shown.then_some(Beside { id, world: a.world, at }), !shown, Some(id));
        Some((a.world, on))
    }
    /// That world's land drawn by its own scene this beat (its pieces chosen, its moment told), seen as far aside as this one's next frame, and
    /// laid into this one's: told to it as that changes.
    pub(crate) fn beside_beat(&mut self, card: &Card, scene: &mut Scene, encoder: &mut wgpu::CommandEncoder, view: &View) -> Result<(), String> {
        let drawn = self.others.beside.and_then(|b| self.beside_drawn(card, scene, encoder, view, b));
        let o = &mut self.others;
        // (A beat it could not draw, its last frame kept rather than a hole where its ball was: `Moment::apart` follows what was laid.)
        let drawn = drawn.or(o.laid.filter(|l| o.beside.is_some() && l.1 == scene.size()));
        if drawn != o.laid {
            let views = drawn.and_then(|_| o.ahead.made()?.scene.as_drawn());
            scene.beside(&card.device, views)?;
            o.laid = drawn;
        }
        Ok(())
    }
    /// Which of those made was drawn, and at what size; none, if its land or its programs are not there.
    fn beside_drawn(&mut self, card: &Card, scene: &Scene, encoder: &mut wgpu::CommandEncoder, view: &View, b: Beside) -> Option<(u64, [u32; 2])> {
        let a = self.others.ahead.ready(b.id)?;
        let squares = self.made.squares_of(b.world)?;
        let size = scene.size();
        if a.scene.size() != size {
            a.scene.resize(&card.device, &card.queue, size).ok()?;
        }
        let place = a.over.place().clone();
        let seen = a.over.seen(&b.at, view);
        a.over.land.beat(&place, squares, &seen, self.began.elapsed().as_secs_f64(), MOST);
        if !a.scene.land(&card.queue, encoder, &place, squares, &a.over.land) {
            return None;
        }
        a.over.at(&b.at, view, squares, &self.when, &mut a.moment);
        if !a.scene.told(&card.queue, encoder, &a.moment, &a.over.shade) {
            return None;
        }
        a.scene.aside_as(scene);
        a.scene.draw(&card.queue, encoder, None, crate::window::timed(&mut self.others.times, card)).then_some((a.count, size))
    }
    /// Whether a world beside was left undrawn this beat, out of the view.
    pub fn beside_unseen(&self) -> bool {
        self.others.unseen
    }
    /// Whether another world's land was laid into this beat's frame.
    pub fn drawn_beside(&self) -> bool {
        self.others.laid.is_some()
    }
    /// What was sent to the card read back as it comes: its own scene's, and the scene's beside it, which keeps its light and its ground's
    /// colours as its own does.
    pub fn sent(&mut self, scene: &mut Scene) {
        scene.sent(&mut self.over.back);
        if self.others.laid.is_some()
            && let Some(a) = self.others.ahead.made()
        {
            a.scene.sent(&mut a.over.back);
            crate::window::times_sent(&mut self.others.times);
        }
    }
    /// What the scene beside took on the card, ms, the last frame read, while its land is drawn beside.
    pub fn beside_took(&self) -> Option<f64> {
        crate::window::took(&self.others.times).filter(|_| self.drawn_beside())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }
    fn same(a: &At, b: &At) -> bool {
        (0..3).all(|k| near(a.up[k], b.up[k])) && (a.y - b.y).abs() < 1e-4 && near(a.yaw, b.yaw) && near(a.pitch, b.pitch) && near(a.roll, b.roll)
    }
    /// A world's land's ways turned about a slanted axis, as another's are to this one's.
    fn turned(angle: f64) -> [V3; 3] {
        let (c, s) = (angle.cos(), angle.sin());
        let w = [0.48, 0.6, 0.64];
        let about = |v: V3| -> V3 {
            let k = [w[1] * v[2] - w[2] * v[1], w[2] * v[0] - w[0] * v[2], w[0] * v[1] - w[1] * v[0]];
            let d = dot(w, v) * (1.0 - c);
            core::array::from_fn(|i| v[i] * c + k[i] * s + w[i] * d)
        };
        [about([1.0, 0.0, 0.0]), about([0.0, 1.0, 0.0]), about([0.0, 0.0, 1.0])]
    }

    /// The same world seen from itself: the eye as it was.
    #[test]
    fn an_eye_seen_from_its_own_world_is_where_it_was() {
        let chart = Chart::default();
        let axes = turned(0.7);
        let at = At { up: [0.6, 0.0, 0.8], y: 4.0e6, yaw: 0.4, pitch: 0.3, roll: -0.2 };
        let there = seen_there(&at, (&chart, 6.0e6, &axes), ([0.0; 3], &chart, 6.0e6, &axes));
        assert!(same(&at, &there), "{there:?}");
    }

    /// Over another world and back: where it was; its place from that world's middle the way and as far as that middle is from it; its ways the
    /// same in the system's.
    #[test]
    fn an_eye_over_another_world_is_the_same_place_and_ways() {
        let chart = Chart::default();
        let (here, there_axes) = (turned(0.3), turned(-1.1));
        let middle = [3.0e7, 1.0e6, -2.0e6];
        let at = At { up: [0.0, 0.6, 0.8], y: 2.9e7, yaw: 1.2, pitch: -0.5, roll: 0.3 };
        let r = (6.4e6, 12_200.0);
        let there = seen_there(&at, (&chart, r.0, &here), (middle, &chart, r.1, &there_axes));
        // (From there back here: this one's middle where it is from that one's, in that one's land's frame.)
        let home: V3 = into(&there_axes, out(&here, middle.map(|c| -c)));
        let again = seen_there(&there, (&chart, r.1, &there_axes), (home, &chart, r.0, &here));
        assert!(same(&at, &again), "{again:?}");
        // (Its place: as far from that middle as the eye is.)
        let p: V3 = core::array::from_fn(|i| at.up[i] * (r.0 + at.y) - middle[i]);
        assert!((dot(p, p).sqrt() - (r.1 + there.y)).abs() < 1e-3);
    }

    /// A moon straight ahead is in view, behind not; one a quarter turn aside only once it is so wide that its edge comes in; one whose land
    /// the eye is in always.
    #[test]
    fn a_world_beside_is_drawn_only_in_view() {
        let chart = Chart::default();
        let (r, wide) = (6.0e6, 1.0264);
        let at = At { up: [0.6, 0.0, 0.8], y: 4.0e5, yaw: 0.4, pitch: 0.3, roll: -0.2 };
        let eye: V3 = core::array::from_fn(|i| at.up[i] * (r + at.y));
        let ahead = ahead_of(&at, &chart);
        let side = [ahead[1] * at.up[2] - ahead[2] * at.up[1], ahead[2] * at.up[0] - ahead[0] * at.up[2], ahead[0] * at.up[1] - ahead[1] * at.up[0]];
        let side = side.map(|c| c / dot(side, side).sqrt());
        let put = |way: V3, far: f64| -> V3 { core::array::from_fn(|i| eye[i] + way[i] * far) };
        assert!(in_view(&at, (&chart, r), (put(ahead, 1.0e8), 1.0e6), wide));
        assert!(!in_view(&at, (&chart, r), (put(ahead.map(|c| -c), 1.0e8), 1.0e6), wide));
        assert!(!in_view(&at, (&chart, r), (put(side, 1.0e8), 1.0e6), wide));
        assert!(in_view(&at, (&chart, r), (put(side, 1.0e8), 9.0e7), wide));
        assert!(in_view(&at, (&chart, r), (put(side, 1.0e6), 2.0e6), wide));
    }

    fn out(axes: &[V3; 3], v: V3) -> V3 {
        core::array::from_fn(|i| (0..3).map(|k| axes[k][i] * v[k]).sum())
    }
    fn into(axes: &[V3; 3], v: V3) -> V3 {
        core::array::from_fn(|k| dot(v, axes[k]))
    }
}
