use std::collections::HashSet;
use web_time::Instant;

use packet::Eye;

use crate::flown::Hands;
use winit::event::MouseScrollDelta;
use winit::keyboard::KeyCode;

/// Half as wide as the game sees, degrees.
pub const WIDE: f32 = 45.75;

/// How far the wheel is turned, by its notches.
pub fn lines(delta: MouseScrollDelta) -> f32 {
    match delta {
        MouseScrollDelta::LineDelta(_, y) => y,
        MouseScrollDelta::PixelDelta(p) => p.y as f32 / 100.0,
    }
}

/// A free camera: W A S D by their places on the keyboard (Z Q S D on a French one), Space and Ctrl, Shift faster, the wheel for the speed.
pub struct Fly {
    pub eye: Eye,
    pub first: Eye,
    pub speed: f32,
    pub held: HashSet<KeyCode>,
    pub looking: bool,
    last: Instant,
}

impl Fly {
    pub fn new(mut first: Eye, high: f32) -> Fly {
        // (A view written out wide, to be turned in, is seen as wide as the game has it.)
        first.wide = first.wide.min(WIDE.to_radians().tan());
        Fly { eye: first, first, speed: (0.4 * high).clamp(40.0, 20_000.0), held: HashSet::new(), looking: false, last: Instant::now() }
    }

    /// Over a whole world, whose own place it has (`Flown`): its speed a share of how high one is, a second.
    pub fn over() -> Fly {
        Fly { speed: 0.5, ..Fly::new(Eye { yaw: 0.0, pitch: 0.0, roll: 0.0, at: [0.0; 3], wide: 1.0 }, 0.0) }
    }
    /// What the keys held ask.
    pub fn hands(&self) -> Hands {
        let held = |k| f64::from(u8::from(self.held.contains(&k)));
        let go = [held(KeyCode::KeyD) - held(KeyCode::KeyA), held(KeyCode::Space) - held(KeyCode::ControlLeft), held(KeyCode::KeyW) - held(KeyCode::KeyS)];
        Hands { go, fast: 1.0 + 4.0 * held(KeyCode::ShiftLeft) }
    }
    /// Carried on by the keys that are held.
    pub fn on(&mut self) {
        let dt = self.last.elapsed().as_secs_f32().min(0.1);
        self.last = Instant::now();
        let held = |k| f32::from(u8::from(self.held.contains(&k)));
        let by = self.speed * dt * (1.0 + 4.0 * held(KeyCode::ShiftLeft));
        let (right, up, ahead) = (held(KeyCode::KeyD) - held(KeyCode::KeyA), held(KeyCode::Space) - held(KeyCode::ControlLeft), held(KeyCode::KeyW) - held(KeyCode::KeyS));
        if right != 0.0 || up != 0.0 || ahead != 0.0 {
            draw::eye::go(&mut self.eye, right * by, up * by, ahead * by);
        }
    }
    pub fn turn(&mut self, x: f64, y: f64, wide: u32) {
        let each = 2.0 * self.eye.wide / wide as f32;
        self.eye.yaw -= x as f32 * each;
        self.eye.pitch = (self.eye.pitch + y as f32 * each).clamp(-1.55, 1.55);
    }
    pub fn faster(&mut self, by: f32) {
        self.speed = (self.speed * 1.2f32.powf(by)).clamp(0.02, 200_000.0);
    }
    pub fn let_go(&mut self) {
        self.held.clear();
        self.looking = false;
    }
}
