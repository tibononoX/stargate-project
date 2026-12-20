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
}

/// What is asked in a beat, whoever asks (keys, a pad, a file): to the right, up and ahead, each from -1 to 1; faster; and which way the eye looks,
/// radians; how fast a free eye flies, a share of its height a second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Asked {
    pub go: [f64; 3],
    pub fast: bool,
    /// On foot, not flying.
    pub walks: bool,
    pub yaw: f64,
    pub pitch: f64,
    pub speed: f64,
}
/// Asks kept beat by beat, as bytes: 49 a beat, the numbers' own bits.
pub fn written(asks: &[Asked]) -> Vec<u8> {
    asks.iter().flat_map(|a| a.go.into_iter().chain([a.yaw, a.pitch, a.speed]).flat_map(f64::to_le_bytes).chain([u8::from(a.fast) | u8::from(a.walks) << 1])).collect()
}
/// And read again; what is cut short is left out.
pub fn read(bytes: &[u8]) -> Vec<Asked> {
    bytes
        .chunks_exact(49)
        .map(|c| {
            let at = |k: usize| f64::from_le_bytes(core::array::from_fn(|i| c[8 * k + i]));
            Asked { go: [at(0), at(1), at(2)], yaw: at(3), pitch: at(4), speed: at(5), fast: c[48] & 1 != 0, walks: c[48] & 2 != 0 }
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
    #[test]
    fn asks_are_read_as_they_were_written() {
        let asks = [Asked { go: [0.3, -1.0, 1.0], fast: true, walks: true, yaw: 2.5, pitch: -0.1, speed: 0.5 }, Asked::default()];
        assert_eq!(read(&written(&asks)), asks);
        assert_eq!(read(&written(&asks)[..60]).len(), 1);
    }
}
