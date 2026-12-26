//! The fixed beat, and what is asked in one: play goes on by beats of 1/120 s, however long a frame took, so that the same asks give the same
//! result; a late frame does eight at the most, then time slips. What was asked, beat by beat, can be kept and played again.

/// A beat, s; the most of them a frame does.
pub const BEAT: f64 = 1.0 / 120.0;
pub const MOST: u32 = 8;

/// The time owed to the beats.
#[derive(Clone, Copy, Debug, Default)]
pub struct Beats {
    owed: f64,
}
impl Beats {
    /// So many seconds gone by: how many beats are due now.
    pub fn due(&mut self, seconds: f64) -> u32 {
        self.owed += seconds.max(0.0);
        // (A hair short of a beat is a beat: sixty frames a second are two each, not one then three.)
        let n = ((self.owed + 1e-9) / BEAT).floor();
        if n > f64::from(MOST) {
            self.owed = 0.0;
            return MOST;
        }
        self.owed = (self.owed - n * BEAT).max(0.0);
        n as u32
    }
    /// How much of the next beat has gone by, 0 to 1: how far between the last two a frame is drawn, a beat late.
    pub fn share(&self) -> f64 {
        (self.owed / BEAT).clamp(0.0, 1.0)
    }
}

/// What is asked in a beat, whoever asks (keys, a pad, a file). Of a free eye: to the right, up and ahead, each from -1 to 1; faster; how fast
/// it flies, a share of its height a second. Which way the eye looks, radians. On foot: a way to go as he faces (to his right, back), his
/// pace (0 walking, 1 running, 2 sprinting), a jump, a crouch. Sat in the jumper: each way of its flight (`binds::AXES`), its throttle's
/// setting in flight mode, how one's head is turned from ahead; and what is done this beat (`ENGINE` ... `TORCH`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Asked {
    pub go: [f64; 3],
    pub fast: bool,
    pub speed: f64,
    /// On foot, not flying.
    pub walks: bool,
    pub yaw: f64,
    pub pitch: f64,
    pub foot: [f64; 2],
    pub pace: u8,
    pub jump: bool,
    pub crouch: bool,
    pub fly: [f64; 6],
    pub throttle: f64,
    pub head: [f64; 2],
    pub does: u8,
    /// Its mode changed by it as it brings itself in, not by its pilot: to hover, in space too.
    pub itself: bool,
    /// The map open (today's M): on foot, the camera up to its map view (`rig`'s `map`).
    pub map: bool,
}
/// Done in a beat: the jumper's power, its mode, its lights, its ramp toggled; what one stands by used; a seat left.
pub const ENGINE: u8 = 1;
pub const MODE: u8 = 2;
pub const LIGHTS: u8 = 4;
pub const RAMP: u8 = 8;
pub const USE: u8 = 16;
pub const LEAVE: u8 = 32;
/// The next way of seeing on foot (today's V).
pub const VIEW: u8 = 64;
/// His flashlight turned on or off (today's T, the player's own key; `torch`).
pub const TORCH: u8 = 128;
/// A beat's asks as bytes: so many, the numbers' own bits.
pub const BYTES: usize = 17 * 8 + 3;
impl Asked {
    fn numbers(&self) -> [f64; 17] {
        let (g, f, h) = (self.go, self.fly, self.head);
        [g[0], g[1], g[2], self.speed, self.yaw, self.pitch, self.foot[0], self.foot[1], f[0], f[1], f[2], f[3], f[4], f[5], self.throttle, h[0], h[1]]
    }
}
/// Asks kept beat by beat, as bytes.
pub fn written(asks: &[Asked]) -> Vec<u8> {
    let flags = |a: &Asked| u8::from(a.fast) | u8::from(a.walks) << 1 | u8::from(a.jump) << 2 | u8::from(a.crouch) << 3 | u8::from(a.map) << 4 | u8::from(a.itself) << 5;
    asks.iter().flat_map(|a| a.numbers().into_iter().flat_map(f64::to_le_bytes).chain([flags(a), a.pace, a.does])).collect()
}
/// And read again; what is cut short is left out.
pub fn read(bytes: &[u8]) -> Vec<Asked> {
    bytes
        .chunks_exact(BYTES)
        .map(|c| {
            let at = |k: usize| f64::from_le_bytes(core::array::from_fn(|i| c[8 * k + i]));
            let (flags, pace, does) = (c[136], c[137], c[138]);
            let bit = |k: u8| flags >> k & 1 != 0;
            Asked { go: [at(0), at(1), at(2)], speed: at(3), yaw: at(4), pitch: at(5), foot: [at(6), at(7)], fly: core::array::from_fn(|k| at(8 + k)), throttle: at(14), head: [at(15), at(16)], fast: bit(0), walks: bit(1), jump: bit(2), crouch: bit(3), map: bit(4), itself: bit(5), pace, does }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_of_any_length_make_whole_beats() {
        let mut b = Beats::default();
        assert_eq!((0..60).map(|_| b.due(1.0 / 60.0)).sum::<u32>(), 120, "a second at sixty frames");
        assert_eq!((0..144).map(|_| b.due(1.0 / 144.0)).sum::<u32>(), 120, "a second at 144");
        // (A late frame does eight, and what is left of it is let go.)
        assert_eq!([b.due(0.5), b.due(0.0), b.due(BEAT)], [MOST, 0, 1]);
    }
    /// Drawn between the last two beats, what goes steadily is drawn evenly at any rate of frames, its clock uneven by 0.3 ms; at the last beat, not
    /// (ticket 136).
    #[test]
    fn frames_drawn_between_beats_go_evenly() {
        for rate in [60.0, 75.0, 144.0] {
            let (mut b, mut beats, mut was, mut worst) = (Beats::default(), 0.0, [0.0; 2], [0.0_f64; 2]);
            for k in 0..500 {
                let s = 1.0 / rate + 0.0003 * f64::from(k * 7 % 5 - 2) / 2.0;
                beats += f64::from(b.due(s));
                let at = [(beats - 1.0 + b.share()) * BEAT * 100.0, beats * BEAT * 100.0];
                if k > 0 {
                    worst = [0, 1].map(|i| worst[i].max((at[i] - was[i] - 100.0 * s).abs()));
                }
                was = at;
            }
            println!("at {rate} frames a second, 100 m/s: off by {:.4} m between two beats, {:.2} m at the last", worst[0], worst[1]);
            assert!(worst[0] < 1e-6 && worst[1] > 0.3);
        }
    }
    #[test]
    fn asks_are_read_as_they_were_written() {
        let one = Asked { go: [0.3, -1.0, 1.0], fast: true, walks: true, yaw: 2.5, pitch: -0.1, speed: 0.5, foot: [0.6, -0.8], pace: 2, jump: true, crouch: false, fly: [1.0, -0.5, 0.25, 0.1, -0.2, 0.3], throttle: 0.7, head: [0.4, -0.3], does: ENGINE | USE, map: true, itself: true };
        let asks = [one, Asked::default()];
        assert_eq!(read(&written(&asks)), asks);
        assert_eq!(read(&written(&asks)[..BYTES + 9]).len(), 1);
    }
}
