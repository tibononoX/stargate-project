//! Through his own eyes (docs/rust-plan/30-the-person, PE3): where the view is from, in his head and steadied (`sim::bob`), on its way into it from behind him; and how it
//! shows him there, all of him but his head.
use draw::person::Shows;
use sim::bob::{bob_eye, bobbed, eye_at, head_from, placed};
use sim::foot::{Input, Mover};
use sim::rig::Eye;
use world::moment::At;

use super::Walking;

/// How much the view moves with his head through his eyes (today's setting at its default, its most).
const HEAD_BOB: f64 = 0.75;
/// From behind him into his eyes, or out of them, in so long, s.
const INTO_HIS_EYES: f64 = 0.3;

impl Walking {
    /// How the view shows him from `eye`; `behind`: from behind him, or from outside what he is in. In his head (his own eyes, or a seat's view that is near them), all but
    /// that; on its way there, whole until it is nearly in it.
    pub(crate) fn shows_him(&self, eye: [f64; 3], behind: bool) -> Option<Shows> {
        /// Nearer than this his head would be in the way, m.
        const IN_HIS_HEAD: f64 = 0.4;
        let head = self.person.as_ref()?.head(sim::bob::EYES)?;
        let near = base::sums::length([0, 1, 2].map(|k| eye[k] - head[k])) < IN_HIS_HEAD;
        Some(if near || (!behind && self.into >= 1.0 && self.map_eye.is_none()) { Shows::OwnEyes } else { Shows::Whole })
    }
    /// The same, as far as `eye` sees him: his body's ball, 1.3 m round his middle (`posed`, by a tool: always). Through his own eyes wherever he is: the eye is in him,
    /// and his feet are not told as he sits. `out`: he is not there to be seen.
    pub(crate) fn shown_to(&self, sight: &crate::sight::Sight, eye: [f64; 3], (behind, posed, out): (bool, bool, bool)) -> Shows {
        let seen = || self.feet().filter(|_| !posed).is_none_or(|f| sight.shows([f[0], f[1] + 0.9, f[2]], 1.3));
        self.shows_him(eye, behind).filter(|shows| !out && (*shows == Shows::OwnEyes || seen())).unwrap_or_default()
    }
    /// What is asked of him, by the way the view looks: on the chart; through his eyes he faces that way, whichever way he goes.
    pub(super) fn asked_by(&self, asked: &Input, yaw: f64) -> Input {
        let (sin, cos) = yaw.sin_cos();
        Input { x: asked.x * cos + asked.z * sin, z: -asked.x * sin + asked.z * cos, faces: (!self.behind()).then_some(yaw + core::f64::consts::PI), ..*asked }
    }
    /// Stood anew somewhere, the view is at once where it belongs, on no way there.
    pub(super) fn sees_anew(&mut self) {
        if self.walker.is_none() {
            (self.place, self.into) = (None, if self.behind() { 0.0 } else { 1.0 });
        }
    }
    /// Whether the view is through his own eyes now, all the way in them.
    pub(crate) fn in_his_eyes(&self) -> bool {
        !self.behind() && self.into >= 1.0 && self.map_eye.is_none()
    }
    /// The eye the view is from then, on the chart: a little ahead of his feet (`at` is over them).
    pub(crate) fn sees_from(&self) -> Option<&At> {
        self.drawn.as_ref().filter(|_| self.in_his_eyes())
    }
    /// The view through his eyes, his head carrying it: from behind him (`behind`) into them and back out, in a moment.
    pub(super) fn through_him(&mut self, m: &Mover, (yaw, pitch): (f64, f64), behind: Eye, s: f64) -> Eye {
        let by = s / INTO_HIS_EYES;
        self.into = (self.into + if self.behind() { -by } else { by }).clamp(0.0, 1.0);
        if self.into == 0.0 {
            (self.bob, self.place) = (None, None);
            return behind;
        }
        let (feet, stands) = ([m.x, m.y, m.z], [sim::bob::EYES[2], 0.0, self.eyes_of(m)]);
        let head = self.person.as_ref().and_then(|p| p.own_head(sim::bob::EYES)).map(|h| head_from(h, feet, m.facing));
        self.bob = head.map(|h| bobbed(self.bob.as_ref(), h, base::sums::length([m.vx, m.vz]) > 0.4 || !m.grounded, s));
        let place = placed(self.place, head.unwrap_or(stands), stands, pitch, s);
        self.place = Some(place);
        let own = bob_eye(eye_at(feet, &place, (yaw, pitch), m.facing), self.bob.as_ref(), m.facing, HEAD_BOB * self.motion);
        let k = sim::rig::smooth(0.0, 1.0, self.into);
        let mix = |a: f64, b: f64| a + (b - a) * k;
        if k == 1.0 { own } else { Eye { at: [0, 1, 2].map(|i| mix(behind.at[i], own.at[i])), yaw: behind.yaw + sim::foot::turn_to(behind.yaw, own.yaw) * k, pitch: mix(behind.pitch, own.pitch), roll: own.roll * k } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base::sums::length;
    use sim::beat::BEAT;
    use sim::foot::{Ground, Pace, STILL, moved};
    use sim::person::holds::Figure;

    /// How wide and how high the view is, the tangents of its halves (91.5 degrees, 16 by 9); how near its near edge is, m (piece.wgsl `NEAREST_`).
    const WIDE: [f64; 2] = [1.027, 0.578];
    const NEAREST: f64 = 0.05;

    /// What he does: its name, what he is asked at a time, how much farther down than level he looks on his way there is every one of `LOOKS`.
    type Does = (&'static str, fn(f64) -> Input);
    const LOOKS: [f64; 3] = [0.0, 40.0, 80.0];
    const DOES: [Does; 10] = [
        ("standing", |_| STILL),
        ("walking", |_| Input { z: 1.0, pace: Pace::Walk, ..STILL }),
        ("running", |_| Input { z: 1.0, ..STILL }),
        ("sprinting", |_| Input { z: 1.0, pace: Pace::Sprint, ..STILL }),
        ("running aside", |_| Input { x: 1.0, ..STILL }),
        ("stepping back", |_| Input { z: -1.0, ..STILL }),
        ("crouched", |_| Input { crouch: true, ..STILL }),
        ("crouched, on his way", |_| Input { z: 1.0, crouch: true, ..STILL }),
        ("jumping", |t| Input { z: 1.0, jump: t % 1.5 < 0.3, ..STILL }),
        ("setting off, stopping", |t| Input { z: if t % 1.4 < 0.7 { 1.0 } else { 0.0 }, ..STILL }),
    ];
    /// Him doing it, looking so far down: each beat, how he stands and the view.
    fn seen(who: Figure, does: fn(f64) -> Input, down: f64, mut each: impl FnMut(f64, &Mover, &Eye, &Walking)) {
        let mut w = Walking::of(who);
        let level = |_: f64, _: f64| 0.0;
        let ground = Ground { earth: &level, solids: &[], blocks: &[] };
        let (mut m, yaw, pitch) = (Mover::standing([0.0; 3], 0.0), core::f64::consts::PI, down.to_radians());
        let behind = Eye { at: [0.0; 3], yaw, pitch, roll: 0.0 };
        for k in 0..(5.0 / BEAT) as usize {
            let t = k as f64 * BEAT;
            let p = w.person.as_mut().expect("him");
            m = moved(&p.drive(&m), &Input { faces: Some(0.0), ..does(t) }, &ground, BEAT, 1.0);
            p.walk(&m, &ground, BEAT);
            let e = w.through_him(&m, (yaw, pitch), behind, BEAT);
            each(t, &m, &e, &w);
        }
    }
    /// A place as an eye sees it: to its right, up, ahead, m.
    fn before(e: &Eye, p: [f64; 3]) -> [f64; 3] {
        let d = [0, 1, 2].map(|k| p[k] - e.at[k]);
        let ((sy, cy), (sp, cp)) = (e.yaw.sin_cos(), e.pitch.sin_cos());
        let level = -d[0] * sy - d[2] * cy;
        [d[0] * cy - d[2] * sy, d[1] * cp + level * sp, level * cp - d[1] * sp]
    }

    /// Whatever he does, looking ahead or down at himself, nothing of him is cut open by the near edge of the view; looking ahead he does not stand in its way; and
    /// looking down he sees himself.
    #[test]
    fn nothing_of_him_cuts_the_view() {
        for who in [Figure::Man, Figure::Woman] {
            for (name, does) in DOES {
                for down in LOOKS {
                    let (mut nearest, mut highest, mut seen_of) = (f64::INFINITY, -9.0_f64, 0);
                    let (mut cut, mut k, mut throat) = (Vec::new(), 0, -9.0_f64);
                    seen(who, does, down, |t, _, e, w| {
                        k += 1;
                        if t < 1.0 || k % 7 > 0 {
                            return;
                        }
                        let p = w.person.as_ref().expect("him");
                        let (at, of) = p.own_corners();
                        let [_, y, z] = before(e, p.own_throat());
                        throat = throat.max(if z > 0.0 { y / z / WIDE[1] } else { -9.0 });
                        for i in of {
                            let [x, y, z] = before(e, at[i]);
                            // (Within the view's sides, taken a little wide.)
                            if z > 0.0 && x.abs() < WIDE[0] * z.max(NEAREST) && y.abs() < WIDE[1] * z.max(NEAREST) {
                                (nearest, highest, seen_of) = (nearest.min(z), highest.max(y / z), seen_of + 1);
                                if z < NEAREST * 1.1 {
                                    cut.push((t, z));
                                }
                            }
                        }
                    });
                    println!("{who:?}, {name}, {down:2.0} down: nearest {nearest:.2} m, up to {:.0} % of the view's height, {seen_of} corners seen, his collar at {throat:.2}", 50.0 + 50.0 * highest / WIDE[1]);
                    assert!(cut.is_empty(), "{who:?}, {name}, {down} down: cut at {:?}", cut[0]);
                    assert!(throat < -1.0, "{who:?}, {name}, {down} down: one looks into his collar, {throat:.2}");
                    assert!(down < 80.0 || seen_of > 1000, "{who:?}, {name}: he sees himself, looking down");
                }
            }
        }
    }

    /// His hand put out to what he looks at, there and back, standing and walking to it: it is in the view, and nothing of it nor of his arm is cut open by the view's near edge.
    #[test]
    fn a_hand_put_out_does_not_cut_the_view() {
        use sim::person::reaches::Reach;
        use sim::used::{Hand, Touch};
        let level = |_: f64, _: f64| 0.0;
        let ground = Ground { earth: &level, solids: &[], blocks: &[] };
        for who in [Figure::Man, Figure::Woman] {
            for (ahead, high, aside, hand) in [(0.55, 0.98, 0.0, Hand::Finger), (0.62, 1.02, -0.15, Hand::Finger), (0.6, 1.45, 0.0, Hand::Flat), (0.45, 1.3, 0.05, Hand::Flat), (0.6, 1.5, 0.3, Hand::Finger)] {
                for goes in [0.0, 0.25] {
                    let mut w = Walking::of(who);
                    let (mut m, mut near, mut seen_of) = (Mover::standing([0.0; 3], 0.0), f64::INFINITY, 0);
                    for k in 0..(1.6 / BEAT) as usize {
                        let t = k as f64 * BEAT;
                        let at = [aside, high, ahead + goes * 1.6];
                        let (y, z) = (at[1] - w.eyes_of(&m), at[2] - m.z);
                        let (yaw, pitch) = (core::f64::consts::PI + base::sums::atan2(at[0] - m.x, z), -base::sums::atan2(y, z));
                        let share = if t < 1.0 { 0.0 } else { ((t - 1.0) / 0.25).min((1.6 - t) / 0.25).clamp(0.0, 1.0) };
                        let touch = Touch { side: usize::from(aside < 0.18), at, way: [0.0, y / y.hypot(z), z / y.hypot(z)], hand };
                        let p = w.person.as_mut().expect("him");
                        p.reaches((share > 0.0).then_some(Reach { touch, share }), None);
                        m = moved(&p.drive(&m), &Input { faces: Some(0.0), z: if goes > 0.0 { 1.0 } else { 0.0 }, pace: Pace::Walk, ..STILL }, &ground, BEAT, 1.0);
                        p.walk(&m, &ground, BEAT);
                        let behind = Eye { at: [0.0; 3], yaw, pitch, roll: 0.0 };
                        let e = w.through_him(&m, (yaw, pitch), behind, BEAT);
                        if share == 0.0 || k % 3 > 0 {
                            continue;
                        }
                        let (corners, of) = w.person.as_ref().expect("him").own_corners();
                        for i in of {
                            let [x, y, z] = before(&e, corners[i]);
                            if z > 0.0 && x.abs() < WIDE[0] * z.max(NEAREST) && y.abs() < WIDE[1] * z.max(NEAREST) {
                                (near, seen_of) = (near.min(z), seen_of + 1);
                            }
                        }
                    }
                    println!("{who:?}, {hand:?} at {ahead} {high} {aside}, going {goes}: nearest {near:.2} m, {seen_of} corners seen");
                    assert!(near > NEAREST * 1.5 && seen_of > 500, "{who:?}, {hand:?} at {ahead} {high} {aside}: {near} {seen_of}");
                }
            }
        }
    }

    /// The view is as steady as it was when it was told from over his feet, his head's own moves over that: how fast its speed changes, m/s², the middle of all beats.
    #[test]
    fn the_view_is_steady_in_his_head() {
        for (name, does) in DOES {
            let (mut now, mut was): (Vec<[f64; 3]>, Vec<[f64; 3]>) = (Vec::new(), Vec::new());
            let mut from: Option<[f64; 3]> = None;
            let mut strays = [0.0_f64; 2];
            seen(Figure::Man, does, 0.0, |t, m, e, w| {
                let old = bob_eye(Eye { at: [m.x, m.y + w.eyes_of(m), m.z], yaw: e.yaw, pitch: 0.0, roll: 0.0 }, w.bob.as_ref(), m.facing, HEAD_BOB);
                let had = from.replace([m.x, m.y, m.z]);
                if t > 1.0 && had.is_some() {
                    (now.push(e.at), was.push(old.at));
                    let head = w.person.as_ref().and_then(|p| p.own_head(sim::bob::EYES)).expect("his head");
                    strays = [(strays[0], e.at), (strays[1], old.at)].map(|(most, at)| most.max(length([0, 1, 2].map(|k| head[k] - at[k]))));
                }
            });
            let shakes = |at: &[[f64; 3]]| {
                let mut all: Vec<f64> = at.windows(3).map(|w| length([0, 1, 2].map(|k| w[0][k] - 2.0 * w[1][k] + w[2][k])) / (BEAT * BEAT)).collect();
                all.sort_by(f64::total_cmp);
                [all[all.len() / 2], all[all.len() * 95 / 100]]
            };
            let ([a, a95], [b, b95]) = (shakes(&now), shakes(&was));
            println!("{name}: {a:.2} m/s² ({a95:.2} at the 95th), {b:.2} ({b95:.2}) before; his eyes {:.0} cm from the view at most, {:.0} before", strays[0] * 100.0, strays[1] * 100.0);
            assert!(a <= b * 1.15 + 0.1 && a95 <= b95 * 1.15 + 0.5, "{name}: {a:.2} against {b:.2}, {a95:.2} against {b95:.2}");
            assert!(strays[0] < strays[1], "{name}: the view {strays:.2?} m from his eyes");
        }
    }
}
