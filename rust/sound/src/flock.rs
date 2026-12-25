//! The birds too far to be told where they are (docs/systems/the-animals-voices.md): on each side a few of the kinds that live in the land there, singing their own
//! songs over one another, many at dawn, one now and then by day. Those near are birds in their trees (`living`).
use crate::calls::SongKind;
use crate::clips::Clips;
use crate::dsp::{Noise, OnePole};
use crate::songs::Song;
use crate::sung::Sung;

/// So many sing at once on one side (a song is a kilobyte and more: every source is as big as the biggest).
const AT_ONCE: usize = 1;
/// So many kinds a land has in it.
pub const KINDS: usize = 4;
/// s between two songs of one, at the liveliest.
const WAITS: [f32; 2] = [0.1, 2.6];
/// What brings them to some -20 dBFS at the liveliest (`tests/days.rs`).
const K: f32 = 1.0;
/// Which birds: each its song, its pitch, its kind's seed.
pub type Kinds = [Option<(SongKind, f32, u32)>; KINDS];

/// A song by real notes, or made.
#[derive(Clone, Copy, Debug)]
enum Heard {
    Real(Sung),
    Made(Song),
}
#[derive(Clone, Copy, Debug)]
struct One {
    song: Option<Heard>,
    /// Till it sings, s; how loud, from how far.
    waits: f32,
    loud: f32,
    air: OnePole,
}
#[derive(Clone, Copy, Debug)]
pub struct Flock {
    /// How lively the hour is, 0 to 1.
    pub busy: f32,
    kinds: Kinds,
    ones: [One; AT_ONCE],
    takes: u32,
    noise: Noise,
}
impl Flock {
    pub fn new(kinds: Kinds, seed: u32, rate: f32) -> Flock {
        let mut noise = Noise::new(seed);
        noise.white();
        let ones = std::array::from_fn(|_| One { song: None, waits: WAITS[1] * noise.share(), loud: 0.0, air: OnePole::new(5000.0, rate) });
        Flock { busy: 1.0, kinds, ones, takes: seed, noise }
    }
    fn begins(&mut self, k: usize, clips: &Clips, rate: f32) {
        let n = self.kinds.iter().flatten().count();
        let which = (self.noise.share() * n as f32) as usize;
        let Some((kind, pitch, bird)) = self.kinds.iter().flatten().nth(which.min(n.saturating_sub(1))).copied() else { return };
        self.takes = self.takes.wrapping_mul(0x9E37_79B1).wrapping_add(1);
        // (Far: a few of them clear, most of them faint and dull.)
        let near = self.noise.share().powi(2);
        // (Each its own bird, a little higher or lower than its fellows.)
        let (pitch, which) = (pitch * (0.94 + 0.12 * self.noise.share()), (bird, self.takes));
        let song = Sung::new(clips, kind, pitch, which).map_or_else(|| Heard::Made(Song::new(kind, pitch, which)), Heard::Real);
        self.ones[k] = One { song: Some(song), waits: 0.0, loud: 0.2 + 0.8 * near, air: OnePole::new(2600.0 + 4500.0 * near, rate) };
    }
    pub fn fill(&mut self, out: &mut [f32], clips: &Clips, rate: f32) -> bool {
        out.fill(0.0);
        let step = out.len() as f32 / rate;
        let mut part = [0.0; 128];
        for k in 0..AT_ONCE {
            if self.ones[k].song.is_none() {
                self.ones[k].waits -= step * self.busy;
                if self.ones[k].waits > 0.0 {
                    continue;
                }
                self.begins(k, clips, rate);
            }
            let one = &mut self.ones[k];
            let Some(song) = one.song.as_mut() else { continue };
            let mut on = true;
            for o in out.chunks_mut(part.len()) {
                let part = &mut part[..o.len()];
                on = match song {
                    Heard::Real(s) => s.fill(part, clips, rate),
                    Heard::Made(s) => s.fill(part, rate),
                };
                for (o, x) in o.iter_mut().zip(part) {
                    *o += one.air.low(*x) * one.loud * K;
                }
            }
            if !on {
                (one.song, one.waits) = (None, WAITS[0] + (WAITS[1] - WAITS[0]) * self.noise.share());
            }
        }
        true
    }
}
