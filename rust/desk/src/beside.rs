//! Other worlds' lands beside one's own (the plan's phase 9a, step 4; today's heldWorlds.ts `others`): a moon or a planet made ahead, near
//! enough that its relief shows (`sim::near::LAND_PX`), is drawn by its own scene from the same eye, seen from its middle in its land's frame,
//! and laid into this one's view where it is nearer than all of this one's land (`pass/others.wgsl`), its ball left out of the sky; up to three
//! at once, each by its own scene. When its frame takes the ship (`switching.rs`), that scene, which drew it so the frame before, is the one
//! drawn: the moon does not change at the switch.
use std::f64::consts::FRAC_PI_2;

use draw::ground::MOST;
use draw::scene::Scene;
use sim::near::{LAND_PX, RELIEF, SCENES_MOST};
use sim::space::Kind;
use sim::views::eye_turn;
use world::moment::{At, Chart, View};
use world::worlds::Eye;

use crate::ahead::WorldId;
use crate::card::Card;
use crate::flown::{Flown, REACH};

/// A way or a place, m.
type V3 = [f64; 3];

/// A world drawn beside: its place on the system's map, its world, the eye over it this beat, and over its map for its squares; whether it is
/// in view (`in_view`), else not drawn.
#[derive(Clone, Copy, Debug)]
pub struct Beside {
    pub id: u32,
    pub world: WorldId,
    pub at: At,
    pub on: Eye,
    pub shown: bool,
}
/// One laid into this world's frame: its place on the system's map, which of those made it is, the size it was drawn at.
pub type Laid = (u32, u64, [u32; 2]);

/// One more drawn beside by its own scene till out of the view (`Others.stays`): as many as may be drawn beside, and the world left.
pub(crate) fn stays(stays: &mut Vec<u32>, id: u32) {
    if stays.capacity() == 0 {
        stays.reserve(SCENES_MOST + 1);
    }
    if !stays.contains(&id) && stays.len() < stays.capacity() {
        stays.push(id);
    }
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
/// as the sky asks for it: the coarse one, and the finer if it is drawn as wide as that is asked from (skyward.rs); none, if it is drawn too
/// small to be asked any: a world left far behind, out of the view, is not drawn beside for good.
fn ball_kept(balls: &[(u32, bool, bool)], id: u32, radii: f64, per_radian: f64) -> bool {
    let across = 2.0 * (1.0 / radii.max(1.0)).asin() * per_radian;
    across < crate::skyward::GROUND_FROM || balls.iter().any(|&(b, small, fine)| b == id && small && (fine || across < crate::skyward::FINE_FROM))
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

/// The part of a window `size` pixels large (`half`: the tangents of half its width and half its height) where a ball under the eye's feet shows,
/// its middle `far` away, `reach` wide: its left, its top, its width, its height, a few pixels more than it takes on each side. All of it, from
/// within the ball.
pub fn part_of(at: &At, (far, reach): (f64, f64), half: [f64; 2], size: [u32; 2]) -> [u32; 4] {
    let axes = packet::eye::axes(&packet::Eye { yaw: at.yaw as f32, pitch: at.pitch as f32, roll: at.roll as f32, at: [0.0; 3], wide: 1.0 });
    let [across, up, ahead] = [-axes[0][1], -axes[1][1], axes[2][1]].map(|c| far * f64::from(c));
    // (Seen from over it or from its side, a ball lies between the two lines from the eye that touch it.)
    let span = |to: f64, half: f64| -> [f64; 2] {
        let off = to.hypot(ahead);
        if off <= reach {
            return [0.0, 1.0];
        }
        let (mid, wide) = (to.atan2(ahead), (reach / off).asin());
        [mid - wide, mid + wide].map(|a| {
            let t = if a.abs() < FRAC_PI_2 { a.tan() / half } else { a.signum() };
            0.5 + 0.5 * t.clamp(-1.0, 1.0)
        })
    };
    let ([x0, x1], [y0, y1]) = (span(across, half[0]), span(up, half[1]));
    let px = |from: f64, to: f64, n: u32| {
        let a = (from * f64::from(n) - PART_MORE).floor().max(0.0) as u32;
        let b = ((to * f64::from(n) + PART_MORE).ceil() as u32).min(n);
        (a.min(n - 1), b.max(a.min(n - 1) + 1))
    };
    let ((left, right), (top, under)) = (px(x0, x1, size[0]), px(1.0 - y1, 1.0 - y0, size[1]));
    [left, top, right - left, under - top]
}
/// So many pixels more: a frame is seen a hair aside from the last (`Smooth`).
const PART_MORE: f64 = 4.0;

/// So long what one world's ground sends up into its cabin takes to give way to another's, once that one's frame took it, s.
const GIVES_WAY: f64 = 8.0;
impl crate::switching::Others {
    /// What its ground sends up into the jumper's cabin in space (`ground`), the eye so open: just come from another world's frame, whose ground lit
    /// it till then, this one's comes in as that one's goes, no step in its cabin's walls.
    pub(crate) fn lit_below(&self, ground: [f64; 3], open: f64) -> [f64; 3] {
        let Some((was, age)) = self.from_below else { return ground };
        // (Slowly at both ends.)
        let k = age / GIVES_WAY;
        let k = k * k * (3.0 - 2.0 * k);
        [0, 1, 2].map(|c| was[c] * open * (1.0 - k) + ground[c] * k)
    }
    /// So many seconds more since the world left was left.
    pub(crate) fn left_since(&mut self, s: f64) {
        self.from_below = self.from_below.map(|(was, age)| (was, age + s)).filter(|f| f.1 < GIVES_WAY);
    }
}
impl Flown {
    /// The worlds whose lands are drawn beside one's own this beat, up to `SCENES_MOST`, and the eye over each, for its squares: the moons and
    /// planets the ship nears whose scenes are ready, the nearest first, their relief seen, or drawn beside already, the world left at the switch
    /// among them (`Others.stays`: no pop to its ball); their air round them as their own scenes draw it (`pass/others.wgsl`); at any height
    /// (the owner, 2026-12-22: "Remove that limit completely"; under 100 km the sky's bodies are where they are from the ground under the eye:
    /// its land is laid in from the eye, the ring of its air told the sky from there, as far off as 100 km is from that world, 0.015° from
    /// 384,000 km, 0.3° from 20,000). Out of the view (`in_view`) one is not drawn, its squares kept round its eye all the same, so that it is
    /// drawn the beat it comes in. One drawn beside goes back to its ball once its relief is under half a pixel and the ball's ground is kept
    /// as the sky asks for it (`ball_kept`; the owner, 2026-12-22: "Full scene only when its relief can be seen"), while it is out of the
    /// view: a ball and its world's own scene are not lit alike yet (a crescent with air, BUGS.md), so that it changes where none sees it.
    pub(crate) fn beside_at(&mut self) {
        let (chart, r, axes) = (self.over.under.chart, self.over.radius(), self.over.light.hour.heavens.axes);
        let (wide, time) = (f64::from(self.wide()), self.over.light.hour.time);
        let o = &mut self.others;
        if o.beside.capacity() == 0 {
            o.beside.reserve(SCENES_MOST);
        }
        let (near, beside, balls, per) = (&o.near, &o.beside, &o.balls, o.per_radian);
        let unseen = |id: u32| beside.iter().any(|b| b.id == id && !b.shown);
        o.stays.retain(|&id| !near.iter().any(|n| n.id == id && unseen(id) && n.px < LAND_PX && ball_kept(balls, id, n.near, per)));
        o.beside.clear();
        let lands = !o.balls_only;
        for n in o.near.iter().filter(|n| lands && matches!(n.b.key.kind(), Kind::Moon | Kind::Planet) && (n.px >= LAND_PX || o.stays.contains(&n.id))) {
            let Some(a) = o.ahead.ready(n.id).filter(|_| o.beside.len() < SCENES_MOST) else { continue };
            // (Turned as it is at this land's own moment: told before its first beat, whose eye was nowhere, all the planet's land looked through for
            // its far land's pages, a frame of 200 ms; and out of the view, where its own moment is not told, it is turned on: ticket 30 too.)
            a.over.light.sky.turned(time, &mut a.over.light.hour);
            let (r_there, axes_there) = (a.over.radius(), a.over.light.hour.heavens.axes);
            let at = seen_there(&self.at, (&chart, r, &axes), (n.b.at, &a.over.under.chart, r_there, &axes_there));
            let high = (at.y - a.over.under.high).max(0.0) / self.finer;
            let on = Eye { at: a.over.place().globe.to_map(at.up).map(|v| v * (1.0 + at.y / r_there)), high, reach: REACH };
            let shown = in_view(&self.at, (&chart, r), (n.b.at, r_there + RELIEF.max(a.over.light.sky.air.top)), wide);
            o.beside.push(Beside { id: n.id, world: a.world, at, on, shown });
        }
    }
    /// Those worlds' lands drawn by their own scenes this beat (their pieces chosen, their moments told), seen as far aside as this one's next
    /// frame, and laid into this one's: told to it as that changes, the ring of each one's air each beat.
    pub(crate) fn beside_beat(&mut self, card: &Card, scene: &mut Scene, encoder: &mut wgpu::CommandEncoder, view: &View) -> Result<(), String> {
        let (mut laid, mut n) = ([None; SCENES_MOST], 0);
        // (One world's land baked for afar a beat, its own before those beside: no beat has two worlds' bakes to do.)
        let mut baking = !self.over.land.afar.bakes.is_empty();
        for k in 0..self.others.beside.len() {
            let b = self.others.beside[k];
            if !b.shown {
                continue;
            }
            let drawn = self.beside_drawn(card, scene, encoder, view, (b, &mut baking));
            // (A beat it could not draw, its last frame kept rather than a hole where its ball was: `Moment::apart` follows what was laid.)
            let drawn = drawn.or_else(|| self.others.laid.iter().flatten().find(|l| l.0 == b.id && l.2 == scene.drawn_size()).copied());
            if let Some(l) = drawn {
                (laid[n], n) = (Some(l), n + 1);
            }
        }
        let o = &mut self.others;
        for l in laid.iter().flatten() {
            stays(&mut o.stays, l.0);
        }
        if laid != o.laid || !o.bound {
            let views: Vec<[wgpu::TextureView; 2]> = laid.iter().flatten().filter_map(|l| o.ahead.get(l.0)?.scene.as_drawn()).collect();
            scene.beside(&card.device, &views)?;
            (o.laid, o.bound) = (laid, true);
        }
        let planets = &self.over.light.hour.planets;
        let airs = laid.map(|l| l.and_then(|l| planets.iter().position(|p| p.body == Some(l.0 as usize))).map_or(-1, |k| k as i32));
        // (Their light, told by the eye of each over its own world, as this world's eye sees it: it is one eye.)
        let open = self.over.light.open()[1];
        let opens = laid.map(|l| l.and_then(|l| o.ahead.get(l.0)).map_or(1.0, |a| (open / a.over.light.open()[1]) as f32));
        if (airs, opens) != (o.airs, o.opens) {
            scene.beside_airs(&card.queue, airs, opens);
            (o.airs, o.opens) = (airs, opens);
        }
        Ok(())
    }
    /// Which of those made was drawn, and at what size; none, if its land or its programs are not there.
    fn beside_drawn(&mut self, card: &Card, scene: &Scene, encoder: &mut wgpu::CommandEncoder, view: &View, (b, baking): (Beside, &mut bool)) -> Option<Laid> {
        let a = self.others.ahead.ready(b.id)?;
        let squares = self.made.squares_of(b.world)?;
        let size = scene.drawn_size();
        if [a.scene.size(), a.scene.drawn_size()] != [scene.size(), size] {
            a.scene.resize_by(&card.device, &card.queue, scene.size(), Some(scene)).ok()?;
            self.others.bound = false;
        }
        let place = a.over.place().clone();
        let seen = a.over.seen(&b.at, view);
        // (Its relief's pages, once one may be wanted soon: asked for, made on a job's thread and put in their place a few beats later, still
        // before any is wanted (`Land::pages_soon`'s margin), as in a scene that had them from the start: `switching.rs`.)
        if a.over.land.pages_soon(&seen) {
            a.wants_whole = true;
            a.hurries.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        a.over.land.lacks = a.scene.lacks_land();
        a.over.land.afar.able = !*baking && !a.over.land.lacks && a.scene.afar_there() && a.scene.afar_able();
        a.over.land.beat(&place, squares, &seen, self.began.elapsed().as_secs_f64(), MOST);
        // (What its land baked for afar tells, taken further down: all of it the next beat, if this one ends before.)
        a.over.land.afar.all = true;
        *baking |= !a.over.land.afar.bakes.is_empty();
        // (Its land's room grown this beat, one more piece wanted than it had: the card's for them too, before they are made.)
        a.scene.room_for(&card.device, encoder, a.over.land.room()).ok()?;
        a.scene.afar_before(encoder);
        if !a.scene.land(&card.queue, encoder, &place, squares, &a.over.land) {
            return None;
        }
        a.over.light.sky.rays = self.rays;
        // (One eye sees both: as open there as it is here, or its colours were those of another eye's, and changed at the switch.)
        a.over.light.eye_from(&self.over.light);
        a.over.at(&b.at, view, squares, &self.when, &mut a.moment);
        if !a.scene.told(&card.queue, encoder, &a.moment, &a.over) {
            return None;
        }
        a.clouded.told(None, &card.queue, encoder, &mut a.scene, (&a.over, &b.at, a.moment.frame.u_airs.x), self.clouded.step);
        a.scene.afar(&card.device, &card.queue, encoder, &a.moment.frame, (&a.over.land.afar, &place, squares)).ok()?;
        a.over.land.afar.all = false;
        if crate::ringed::season(&mut a.season, a.over.light.hour.season, &mut a.scene) {
            a.over.land.afar.anew();
        }
        a.scene.aside_as(scene);
        // (Only the part of the window its ball and its air take: what the player cannot see is not drawn.)
        let r = a.over.radius();
        let air = self.over.light.hour.planets.iter().find(|p| p.body == Some(b.id as usize)).map_or(0.0, |p| (p.reach - 1.0) * r);
        let reach = r + RELIEF.max(a.over.light.sky.air.top).max(a.over.land.bounds.highest + 1000.0).max(air);
        let half = [f64::from(view.wide), f64::from(view.wide * view.tall)];
        a.scene.only(if self.others.whole_window { [0, 0, size[0], size[1]] } else { part_of(&b.at, (r + b.at.y, reach), half, size) });
        a.scene.draw(&card.queue, encoder, None, crate::window::timed(&mut a.times, card)).then_some((b.id, a.count, size))
    }
    /// How many beats a land, its own or one beside, would have wanted a page of its relief its scene did not hold (`Land::pages_missed`):
    /// none, if they were made whole in time (`Ahead::whole`).
    pub fn pages_missed(&self) -> u32 {
        let o = &self.others;
        self.over.land.pages_missed() + o.ahead.held().filter_map(|id| o.ahead.get(id)).map(|a| a.over.land.pages_missed()).sum::<u32>()
    }
    /// How many pages of its land baked for afar the scene beside of that world holds (its place on the system's map), and whether more are on their way.
    pub fn far_beside(&self, id: u32) -> Option<(usize, bool)> {
        let a = self.others.ahead.get(id)?;
        let far = &a.over.land.afar;
        Some((far.pages(), a.wants_far() && (!a.scene.afar_there() || far.waits() || !far.asks.is_empty())))
    }
    /// The eye over each of the worlds beside, as their lands have it.
    pub fn eyes_beside(&self) -> impl Iterator<Item = &At> {
        self.others.beside.iter().map(|b| &b.at)
    }
    /// Whether a world near enough for its own land to be drawn beside is still to come: its scene, its land's pieces. (Not one to the side: it is made
    /// only once one looks its way (`sim::near`, `make`), and its land comes only while it is in the view: a picture of world 272 waited for good for one.)
    pub(crate) fn waits_beside(&self) -> bool {
        let o = &self.others;
        let mut lands = o.near.iter().filter(|n| matches!(n.b.key.kind(), Kind::Moon | Kind::Planet) && n.px >= LAND_PX).take(SCENES_MOST);
        let unseen = |id: u32| o.beside.iter().any(|b| b.id == id && !b.shown);
        let comes = |a: &crate::ahead::Ahead| a.scene.programs.waiting() || a.over.land.waiting() > 0 || a.over.land.afar.waits() || self.far_beside(a.id).is_some_and(|(_, comes)| comes);
        lands.any(|n| o.ahead.get(n.id).map_or(n.make, |a| !unseen(n.id) && comes(a)))
    }
    /// What the scene of that world beside was last told: to compare with what one's own is once over it, a test's.
    pub fn moment_beside(&self, id: u32) -> Option<&world::moment::Moment> {
        Some(&self.others.ahead.get(id)?.moment)
    }
    /// Whether a world beside was left undrawn this beat, out of the view.
    pub fn beside_unseen(&self) -> bool {
        self.others.beside.iter().any(|b| !b.shown)
    }
    /// Whether the balls of those beside have all they need to stand for them (`ball_kept`): asked for while they are in view alone.
    pub fn balls_there(&self) -> bool {
        let o = &self.others;
        o.beside.iter().all(|b| o.near.iter().any(|n| n.id == b.id && ball_kept(&o.balls, n.id, n.near, o.per_radian)))
    }
    /// Whether another world's land was laid into this beat's frame.
    pub fn drawn_beside(&self) -> bool {
        self.others.laid.iter().any(Option::is_some)
    }
    /// Which worlds' lands were laid into it, by their places on the system's map.
    pub fn laid_beside(&self) -> impl Iterator<Item = u32> + '_ {
        self.others.laid.iter().flatten().map(|l| l.0)
    }
    /// Which worlds have scenes of their own made, drawn beside or not, by their places on the system's map.
    pub fn scenes_beside(&self) -> impl Iterator<Item = u32> + '_ {
        self.others.ahead.held()
    }
    /// What was sent to the card read back as it comes: its own scene's, and the scenes' beside it, which keep their light and their grounds'
    /// colours as its own does.
    pub fn sent(&mut self, scene: &mut Scene) {
        scene.sent(&mut self.over.back);
        let o = &mut self.others;
        for l in o.laid.iter().flatten() {
            if let Some(a) = o.ahead.get_mut(l.0) {
                a.scene.sent(&mut a.over.back);
                crate::window::times_sent(&mut a.times);
            }
        }
    }
    /// What the scenes beside took on the card, ms, each its last frame read, while their lands are drawn beside.
    pub fn beside_took(&self) -> Option<f64> {
        let took = self.others.laid.iter().flatten().filter_map(|l| crate::window::took(&self.others.ahead.get(l.0)?.times));
        took.reduce(|a, b| a + b)
    }
    /// The same, pass by pass, of the scene beside that world (its place on the system's map).
    pub fn beside_passes(&self, id: u32) -> Option<&[(&'static str, f64)]> {
        Some(&self.others.ahead.get(id)?.times.as_ref()?.as_ref()?.last)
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

    /// The part a world beside is drawn in holds every point of its ball that is seen, whichever way the eye looks, and little more; all of the
    /// window from within it.
    #[test]
    fn a_world_beside_is_drawn_in_its_part_of_the_window() {
        let (size, half, r) = ([1600u32, 900], [1.0264, 1.0264 * 900.0 / 1600.0], 1.0e6);
        for k in 0..400 {
            let t = f64::from(k);
            let (far, yaw, pitch, roll) = (r * (1.02 + 0.05 * (t % 97.0)), 0.61 * t, -1.5 + (0.37 * t) % 3.0, (0.23 * t) % 6.0);
            let at = At { up: [0.0, 1.0, 0.0], y: far - r, yaw, pitch, roll };
            let [left, top, wide, tall] = part_of(&at, (far, r), half, size);
            assert!(wide > 0 && tall > 0 && left + wide <= size[0] && top + tall <= size[1], "{:?}", [left, top, wide, tall]);
            let axes = packet::eye::axes(&packet::Eye { yaw: yaw as f32, pitch: pitch as f32, roll: roll as f32, at: [0.0; 3], wide: 1.0 }).map(|a| a.map(f64::from));
            let mut held = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
            for n in 0..4000 {
                let (y, turn) = (1.0 - (2.0 * f64::from(n) + 1.0) / 4000.0, f64::from(n) * 2.399_963);
                let ring = (1.0 - y * y).sqrt();
                let p = [r * ring * turn.cos(), r * y - far, r * ring * turn.sin()];
                let ahead = -dot(p, axes[2]);
                let (x, y) = (dot(p, axes[0]) / ahead / half[0], dot(p, axes[1]) / ahead / half[1]);
                if ahead > 0.0 && x.abs() < 1.0 && y.abs() < 1.0 {
                    let q = [(0.5 + 0.5 * x) * 1600.0, (0.5 - 0.5 * y) * 900.0];
                    held = [held[0].min(q[0]), held[1].min(q[1]), held[2].max(q[0]), held[3].max(q[1])];
                }
            }
            if held[0] < held[2] {
                let [l, u, w, h] = [left, top, wide, tall].map(f64::from);
                assert!(l <= held[0] && u <= held[1] && l + w >= held[2] && u + h >= held[3], "{at:?}: {held:?} out of {:?}", [l, u, l + w, u + h]);
            }
        }
        // (Straight down at it, four radii over it: as wide and as tall as it is seen.)
        let level = At { up: [0.0, 1.0, 0.0], y: 4.0 * r, yaw: 0.0, pitch: FRAC_PI_2, roll: 0.0 };
        let [_, _, wide, tall] = part_of(&level, (5.0 * r, r), half, size);
        let across = (0.2f64.asin().tan() / half[0] * 1600.0) as u32;
        assert!(wide.abs_diff(across) < 12 && tall.abs_diff(across) < 12, "{wide} by {tall}, not {across}");
        assert_eq!(part_of(&level, (0.9 * r, r), half, size), [0, 0, 1600, 900]);
    }

    fn out(axes: &[V3; 3], v: V3) -> V3 {
        core::array::from_fn(|i| (0..3).map(|k| axes[k][i] * v[k]).sum())
    }
    fn into(axes: &[V3; 3], v: V3) -> V3 {
        core::array::from_fn(|k| dot(v, axes[k]))
    }
}
