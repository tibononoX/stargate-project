//! The view from outside the jumper while one sits in it (docs/rust-plan/16-flying-better/03-the-outside-camera.md): from behind it and over it, turning after
//! it, its bank as the rest, how far off by how it flies (`sim::outside`); pushed back as it speeds up (`sim::views::followed`, `CHASE`), back behind it as free
//! view is let go (`back_behind`); from the seat out to it and back in half a second, a second from right before it; over a hill between, short
//! of what stands there (`kept_clear`, `sim::clear`), never under the ground.
use base::sums::length;
use sim::outside::{Going, Outside, STEEPEST, Seen, Slides, UNDER, WIDER, back_behind, held_over, kept_on};
use sim::ship::{V3, matrix_of, out_of, times};
use sim::views::{CHASE, Follow, eye_between, eye_turn, followed, foot_of, round_and_down, ways_in};
use world::moment::{At, Chart};

use crate::kept_clear::{Keeps, LOW};
use crate::piloting::Piloting;

/// Round a point so high over it, m (today's `ORBIT_OVER`).
const OVER: f64 = 2.4;
/// From the seat out to there, or back, s, twice as long from right before it, half round; on the way over its windshield, so far over and before its middle, m.
const SLIDES: f64 = 0.5;
const BEFORE: [f64; 3] = [0.0, 5.0, 7.0];
/// At so many places of its way out from the jumper the land is looked at, and passed so high, m.
const PLACES: usize = 4;
const OVER_LAND: f64 = 1.0;
/// It rises over the land between in some so long, s, and comes back down in the second.
const OVERS: [f64; 2] = [0.12, 0.6];
/// Held nearer than such a share of its way out by what stands behind, it rises so far over the jumper's roof, m, whole at the second: or that would hide
/// all that is ahead.
const HELD: [f64; 2] = [0.8, 0.45];
const OVER_ROOF: f64 = 1.5;
/// Its push as the jumper speeds up: whole ahead; sideways and up, where that is its turning, less, or it would slide too far.
const PUSHED: V3 = [0.35, 0.35, 1.0];

/// What the player has of it now: how far off the wheel set it, m; half his view's own width, radians; how far round the jumper and down he has it turned by
/// hand, radians (none: he does not).
#[derive(Clone, Copy, Debug)]
pub struct Asks {
    pub far: f64,
    pub half: f64,
    pub orbit: Option<[f64; 2]>,
}
/// How far off the wheel set it, m: kept while one is in one's seat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Far(pub f64);
impl Default for Far {
    fn default() -> Far {
        Far(sim::outside::FAR)
    }
}
pub struct Chased {
    /// Turned so far round it and down (radians); how fast it comes back from there, free view let go.
    orbit: [f64; 2],
    homes: [f64; 2],
    /// How it turns after the jumper; its push as that speeds up.
    trail: Option<Slides>,
    chase: Option<Follow>,
    outside: Outside,
    over: Over,
    /// What stands near its way out.
    pub keeps: Keeps,
    /// How much wider each half of the view is now, radians.
    pub wider: f64,
    /// How far out it is from the seat, 0 to 1; whether it goes back in.
    out: f64,
    pub back: bool,
    /// How his head was turned in his seat as he left it, radians.
    pub left: [f64; 2],
    /// How much the view moves with the jumper, the player's comfort: 1 as the game has it, 0 rigid.
    pub motion: f64,
}
impl Default for Chased {
    fn default() -> Chased {
        Chased {
            orbit: [0.0; 2],
            homes: [0.0; 2],
            trail: None,
            chase: None,
            outside: Outside::default(),
            over: Over::default(),
            keeps: Keeps::default(),
            wider: 0.0,
            out: 0.0,
            back: false,
            left: [0.0; 2],
            motion: 1.0,
        }
    }
}
impl Chased {
    /// Out there already, as it was left.
    pub fn there() -> Chased {
        Chased { out: 1.0, ..Chased::default() }
    }
    /// About to leave the seat, or to go back in to it (the view key says which: it turns it round).
    pub fn begun() -> Chased {
        Chased { back: true, ..Chased::default() }
    }
    /// How far round the jumper and down it is turned now, radians; none on its way back in: his head is his own again.
    pub fn orbit(&self) -> Option<[f64; 2]> {
        (!self.back).then_some(self.orbit)
    }
    /// Whether it is back in the seat.
    pub fn is_in(&self) -> bool {
        self.back && self.out <= 0.0
    }
    /// Whose HUD is seen on the way out, and how much of it: the windshield's, gone as one leaves the seat; the window's (true), come as one is there.
    pub fn hud(&self) -> (bool, f64) {
        if self.out < 0.3 { (false, 1.0 - self.out / 0.3) } else { (true, ((self.out - 0.6) / 0.4).clamp(0.0, 1.0)) }
    }
    /// The eye `dt` s on, round the jumper; `seat`: where it is from its seat, slid out from and back to; `ground`: the land's height on the chart.
    pub fn eye(&mut self, p: &Piloting, (chart, r): (&Chart, f64), ground: impl Fn(f64, f64) -> f64, asks: &Asks, seat: At, dt: f64) -> At {
        let (b, own) = (&p.flying.ship, &p.flying.ship.craft.spec().outside);
        let big = own.far;
        let m = matrix_of(b.q);
        let goes = p.goes(r);
        let going = Going { mode: p.mode(), v: goes, sinks: -goes[1], high: p.high };
        // (Its speed widens it as it does from the seat, only more.)
        let widens = p.feeling.half_wider(self.motion);
        let Seen { far, over: high, down } = self.outside.step(&going, asks.far * big, [asks.half, WIDER * widens], dt);
        let (high, down) = (high * own.low, down + own.down);
        let lags = self.trail.get_or_insert(Slides::with(b.w)).step(b.w, self.motion, dt);
        let foot = foot_of(b);
        let over = out_of(&m, [0.0, OVER * big, 0.0]);
        let middle = [0, 1, 2].map(|k| foot[k] + over[k]);
        let low = p.high.is_some_and(|h| h < LOW + far);
        // (How high its eye would be over the least it may, turned so; far from the ground, anywhere.)
        let over = |orbit: [f64; 2]| {
            let nose = ways_in(times(times(b.q, lags[1]), round_and_down(orbit[0], (orbit[1] + down).clamp(-STEEPEST, STEEPEST))))[2];
            let [x, y, z] = [0, 1, 2].map(|k| middle[k] - nose[k] * far);
            if low { y - ground(x, z) - OVER_LAND } else { f64::INFINITY }
        };
        let to;
        (to, self.homes) = match asks.orbit {
            Some(by) => (by, [0.0; 2]),
            // (On its way in to the seat it goes from where it is; at no comfort asked for, a cut.)
            None if self.back => (self.orbit, self.homes),
            None if self.motion > 0.0 => back_behind(self.orbit, self.homes, dt),
            None => ([0.0; 2], [0.0; 2]),
        };
        self.orbit = if asks.orbit.is_some() || to[1].sin() < -UNDER { held_over(self.orbit, to, over, dt) } else { to };
        let round = round_and_down(self.orbit[0], (self.orbit[1] + down).clamp(-STEEPEST, STEEPEST));
        let c = followed(self.chase.as_ref(), b, round, p.gravity(), dt, &CHASE, self.motion);
        let [view, place] = lags.map(|lag| ways_in(times(times(b.q, lag), round)));
        let [port, up, nose] = view;
        let pushed = out_of(&m, [0, 1, 2].map(|k| c.push[k] * PUSHED[k]));
        let out = [0, 1, 2].map(|k| middle[k] - place[2][k] * far + up[k] * high + pushed[k]);
        let lift = self.over.beat(low.then_some((middle, out)), &ground, dt);
        let mut at = self.keeps.kept(middle, [out[0], out[1] + lift, out[2]], goes, dt);
        // (Kept near it by what stands behind, over its roof.)
        let from_it = |p: V3| length([0, 1, 2].map(|k| p[k] - middle[k]));
        let share = from_it(at) / from_it([out[0], out[1] + lift, out[2]]).max(1e-6);
        let near = ((HELD[0] - share) / (HELD[0] - HELD[1])).clamp(0.0, 1.0);
        let rises = OVER_ROOF * big * near;
        at = [0, 1, 2].map(|k| at[k] + up[k] * rises);
        if p.high.is_some() {
            at[1] = at[1].max(ground(at[0], at[2]) + OVER_LAND);
        }
        // (Over a hill, over its roof, off the ground: turned to it as much more.)
        let off = |p: V3| [0, 1, 2].map(|k| p[k] - middle[k]);
        let [nose, port] = kept_on([nose, port], off(out), off(at));
        let [yaw, pitch, roll] = eye_turn(nose, port.map(|v| -v));
        self.chase = Some(c);
        // (At no comfort asked for, a cut.)
        let step = if self.motion > 0.0 { dt / (SLIDES * (1.0 + self.orbit[0].abs() / core::f64::consts::PI)) } else { 1.0 };
        self.out = (self.out + if self.back { -step } else { step }).clamp(0.0, 1.0);
        let t = self.out * self.out * (3.0 - 2.0 * self.out);
        self.wider = widens * (1.0 + (WIDER - 1.0) * t);
        if t < 1.0 {
            let from = chart.flat(seat.up, r);
            let (from, by) = ([from[0], seat.y, from[1]], out_of(&m, BEFORE.map(|v| v * big)));
            let by = [0, 1, 2].map(|k| foot[k] + by[k]);
            // (Bent towards the place over its windshield: past it, not through its roof.)
            at = [0, 1, 2].map(|k| (1.0 - t) * (1.0 - t) * from[k] + 2.0 * t * (1.0 - t) * by[k] + t * t * at[k]);
            let [yaw, pitch, roll] = eye_between([seat.yaw, seat.pitch, seat.roll], [yaw, pitch, roll], t);
            return At { up: chart.way([at[0], at[2]], r), y: at[1], yaw, pitch, roll };
        }
        At { up: chart.way([at[0], at[2]], r), y: at[1], yaw, pitch, roll }
    }
}
/// How much higher the eye is so that its way out from the jumper passes over the land between, m: what each of its places asked for as it was last looked
/// at, one a beat in its turn (a height of the land is most of what this camera costs); whose turn it is; where it has come to, sooner up than down.
#[derive(Default)]
struct Over {
    asks: [f64; PLACES],
    turn: usize,
    now: f64,
}
impl Over {
    /// `dt` s on, along its way out; none: it is too high for any land to be between.
    fn beat(&mut self, way: Option<(V3, V3)>, ground: impl Fn(f64, f64) -> f64, dt: f64) -> f64 {
        if let Some((from, to)) = way {
            self.asks[self.turn] = lifted(from, to, self.turn, ground);
            self.turn = (self.turn + 1) % PLACES;
        } else {
            self.asks = [0.0; PLACES];
        }
        let to = self.asks.iter().copied().fold(0.0, f64::max).min(sim::outside::WHEEL[0]);
        let time = if to > self.now { OVERS[0] } else { OVERS[1] };
        self.now += (to - self.now) * (1.0 - (-dt / time).exp());
        self.now
    }
}
/// How much higher its way's end is to be to pass over the land at one of its places, m.
fn lifted(from: V3, to: V3, place: usize, ground: impl Fn(f64, f64) -> f64) -> f64 {
    let s = (place + 1) as f64 / PLACES as f64;
    let [x, y, z] = [0, 1, 2].map(|i| from[i] + (to[i] - from[i]) * s);
    (ground(x, z) + OVER_LAND - y) / s
}
impl crate::flown::Flown {
    /// The wheel, seen from outside: so many notches nearer. Whether it is.
    pub fn outside_wheel(&mut self, by: f64) -> bool {
        let takes = self.chased.is_some();
        if takes {
            self.outside_far.0 = sim::outside::wheeled(self.outside_far.0, -by);
        }
        takes
    }
    /// Seen from outside already, from so far off (m): as a run before this one left it.
    pub fn seen_from(&mut self, far: f64) {
        (self.chased, self.outside_far) = (Some(Chased::there()), Far(sim::outside::wheeled(far, 0.0)));
    }
}

#[cfg(test)]
mod tests {
    use super::{Over, PLACES, V3};

    /// Over flat land its way out is as it was; with a hill between or under it, it goes over that.
    #[test]
    fn it_goes_over_the_land_between() {
        const DT: f64 = 1.0 / 120.0;
        let way: (V3, V3) = ([0.0, 5.0, 0.0], [0.0, 6.0, -20.0]);
        let lifted = |ground: &dyn Fn(f64, f64) -> f64| {
            let mut o = Over::default();
            let looks = std::cell::Cell::new(0);
            let looked = |x: f64, z: f64| {
                looks.set(looks.get() + 1);
                ground(x, z)
            };
            let all: Vec<f64> = (0..240).map(|_| o.beat(Some(way), looked, DT)).collect();
            assert!(looks.get() == 240 && all.windows(2).all(|w| w[1] >= w[0] && w[1] - w[0] < 0.4), "one look a beat; up with no jump");
            assert!((all[239] - all[60]).abs() < 0.1, "there within half a second");
            for _ in 0..600 {
                o.beat(None, looked, DT);
            }
            assert!(o.now < 0.01, "back down, high over any land");
            all[239]
        };
        assert_eq!(lifted(&|_, _| 0.0), 0.0);
        assert!((lifted(&|_, z| if z < -9.0 && z > -11.0 { 6.0 } else { 0.0 }) - 3.0).abs() < 1e-3);
        assert!((lifted(&|_, z| if z < -19.0 { 8.0 } else { 0.0 }) - 3.0).abs() < 1e-3);
        assert_eq!(lifted(&|_, _| f64::NEG_INFINITY), 0.0, "its height not known there");
        assert_eq!(PLACES, 4);
    }
}
