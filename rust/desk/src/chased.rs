//! The view from outside the jumper while one sits in it (today's far view seated, `CameraTrial.tsx`): round a point over it, from behind it as it
//! turns, a little after it and pushed back as it speeds up (`sim::views::followed`, `CHASE`), back behind it by itself as it goes ahead once not
//! turned round for a moment (`orbit_back`), never under the ground.
use sim::ship::{matrix_of, out_of};
use sim::views::{CHASE, Follow, ORBIT_PITCH, eye_turn, followed, foot_of, orbit_back, round_and_down, ways_in};
use world::moment::{At, Chart};

use crate::piloting::Piloting;

/// Round a point so high over it, m (today's `ORBIT_OVER`); so far from it at first (today's `orbit.far`).
const OVER: f64 = 2.4;
const FAR: f64 = 22.0;

pub struct Chased {
    /// Turned so far round it and down (radians), so far off (m), for so long not turned by hand (s).
    orbit: [f64; 2],
    far: f64,
    idle: f64,
    chase: Option<Follow>,
    /// How much the view moves with the jumper, the player's comfort: 1 as the game has it, 0 rigid.
    pub motion: f64,
}
impl Default for Chased {
    fn default() -> Chased {
        Chased { orbit: [0.0, ORBIT_PITCH], far: FAR, idle: 9.0, chase: None, motion: 1.0 }
    }
}
impl Chased {
    /// The eye `dt` s on, round the jumper; `head`: one's head turned so far from ahead in free view (none: [0, 0]), which turns the view round
    /// it; `ground`: the land's height on the chart.
    pub fn eye(&mut self, p: &Piloting, (chart, r): (&Chart, f64), ground: impl Fn(f64, f64) -> f64, head: [f64; 2], dt: f64) -> At {
        let b = &p.flying.ship;
        let m = matrix_of(b.q);
        if head == [0.0; 2] {
            let nose = [m[6], m[7], m[8]];
            self.idle += dt;
            self.orbit = orbit_back(self.orbit, b.v[0] * nose[0] + b.v[1] * nose[1] + b.v[2] * nose[2], self.idle, dt);
        } else {
            (self.orbit, self.idle) = ([head[0], ORBIT_PITCH + head[1]], 0.0);
        }
        let c = followed(self.chase.as_ref(), b, round_and_down(self.orbit[0], self.orbit[1]), p.gravity(), dt, &CHASE, self.motion);
        let [port, _, nose] = ways_in(c.q);
        let foot = foot_of(b);
        let over = out_of(&m, [0.0, OVER, 0.0]);
        let (cx, cy, cz) = (foot[0] + over[0], foot[1] + over[1], foot[2] + over[2]);
        let (x, z) = (cx - nose[0] * self.far + c.shove[0], cz - nose[2] * self.far + c.shove[2]);
        let y = (cy - nose[1] * self.far + c.shove[1]).max(ground(x, z) + 1.0);
        let [yaw, pitch, roll] = eye_turn(nose, port.map(|v| -v));
        self.chase = Some(c);
        At { up: chart.way([x, z], r), y, yaw, pitch, roll }
    }
    /// Sat in anew: behind it again.
    pub fn reset(&mut self) {
        *self = Chased::default();
    }
}
