//! What is heard, played: the sound crate's hearing and its mixer on the default device, opened, found again once lost, through headphones or its speakers.
//! The game's own (`heard`), and the Ascended Editor's audio tuner's, each with a hearing of its own.
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use sound::clips::Clips;
use sound::ears::{Ears, HEADS, Layout};
use sound::loudness::Range;
use sound::mixer::{Mixer, Order};
use sound::score::{Hearing, Levels};

/// Orders the ring to the device holds.
const ORDERS: usize = 4096;
/// s before a lost device is looked for again.
const AGAIN: f64 = 2.0;
/// The head headphones are heard by, of `HEADS`, until another is chosen.
pub const HEAD: usize = 1;

pub struct Aloud {
    pub hearing: Hearing,
    clips: Arc<Clips>,
    out: Option<cpal::Stream>,
    /// None is ever opened: all is worked out, nothing played.
    mute: bool,
    lost: Arc<AtomicBool>,
    tried: f64,
    /// Through headphones, by which head; or the device's speakers.
    headphones: Option<usize>,
    /// The device's channels.
    ch: usize,
}
/// The ears a device of `ch` channels is heard by, as the player chose: headphones, or its own speakers (two channels: a stereo pair).
pub fn ears_for(ch: usize, headphones: Option<usize>) -> Ears {
    match (headphones, Ears::for_channels(ch)) {
        (Some(head), _) => Ears::Headphones(HEADS[head.min(HEADS.len() - 1)]),
        (None, Ears::Headphones(_)) => Ears::Speakers(Layout::Stereo),
        (None, e) => e,
    }
}
/// The device's own way out: its channels and rate, the mixer moved into what it calls.
fn device(clips: &Arc<Clips>, lost: &Arc<AtomicBool>, headphones: Option<usize>) -> Option<(cpal::Stream, rtrb::Producer<Order>, Ears, usize)> {
    let host = cpal::default_host();
    let dev = host.default_output_device()?;
    let config = dev.default_output_config().ok()?;
    if config.sample_format() != cpal::SampleFormat::F32 {
        println!("sound: the device wants {:?} samples, not f32: none played", config.sample_format());
        return None;
    }
    let config = config.config();
    let ch = usize::from(config.channels);
    // (The player's setting: headphones, or the device's own speakers; `Aloud::set` changes it.)
    let ears = ears_for(ch, headphones);
    let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(ORDERS);
    let mut mixer = Mixer::new(ears, config.sample_rate as f32, clips.clone());
    let made = mixer.channels();
    let mut block = vec![0.0f32; sound::BLOCK * made];
    let mut left = 0;
    let gone = lost.clone();
    let stream = dev
        .build_output_stream(
            config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                while let Ok(o) = rx.pop() {
                    mixer.order(o);
                }
                for frame in data.chunks_mut(ch) {
                    if left == 0 {
                        mixer.block(&mut block);
                        left = sound::BLOCK;
                    }
                    let at = (sound::BLOCK - left) * made;
                    for (c, o) in frame.iter_mut().enumerate() {
                        *o = if c < made { block[at + c] } else { 0.0 };
                    }
                    left -= 1;
                }
            },
            move |e| {
                println!("sound: {e}");
                gone.store(true, Ordering::Relaxed);
            },
            None,
        )
        .ok()?;
    stream.play().ok()?;
    Some((stream, tx, ears, ch))
}
/// Today's recordings (`web/src/assets/sounds`), read; one that cannot be is said and left out.
pub fn recordings(rust: &Path) -> Clips {
    let (clips, wrong) = Clips::read(&rust.join("../web/src/assets/sounds"));
    for w in wrong {
        println!("sound: {w}");
    }
    clips
}
impl Aloud {
    /// The default device opened; with none, or `mute`, nothing is played but all is worked out.
    pub fn of(clips: Arc<Clips>, mute: bool) -> Aloud {
        let lost = Arc::new(AtomicBool::new(false));
        let headphones = Some(HEAD);
        let (out, tx, ears, ch) = match (!mute).then(|| device(&clips, &lost, headphones)).flatten() {
            Some((s, tx, ears, ch)) => (Some(s), tx, ears, ch),
            None => (None, rtrb::RingBuffer::new(ORDERS).0, ears_for(2, headphones), 2),
        };
        let hearing = Hearing::new(tx, ears, Range::Normal, clips.clone());
        Aloud { hearing, clips, out, mute, lost, tried: 0.0, headphones, ch }
    }
    pub fn recorded(&self) -> &Arc<Clips> {
        &self.clips
    }
    /// Whether a device plays it.
    pub fn played(&self) -> bool {
        self.out.is_some()
    }
    /// A device lost (or none): the next looked for, every few seconds. True: it is another, and what lasts is to be asked for again.
    pub fn keep(&mut self, s: f64) -> bool {
        if self.mute || (self.out.is_some() && !self.lost.load(Ordering::Relaxed)) || s - self.tried < AGAIN {
            return false;
        }
        self.tried = s;
        self.out = None;
        self.lost.store(false, Ordering::Relaxed);
        let Some((stream, tx, ears, ch)) = device(&self.clips, &self.lost, self.headphones) else { return false };
        self.ch = ch;
        self.out = Some(stream);
        self.hearing.anew(tx, ears);
        true
    }
    /// The player's sound settings, heard from the next beat: the volumes, how wide loud and quiet stand apart, headphones or speakers.
    pub fn set(&mut self, s: &ui::settings::Sound) {
        self.hearing.levels = Levels { whole: s.whole, kinds: s.kinds };
        self.hearing.ear.range = match s.range {
            ui::settings::Range::Night => Range::Night,
            ui::settings::Range::Normal => Range::Normal,
            ui::settings::Range::Cinema => Range::Cinema,
        };
        self.through(s.headphones.then(|| self.headphones.unwrap_or(HEAD)));
    }
    /// Through headphones, by one of the heads there are, or the device's speakers. Ears of another count of channels than the mixer's need the device
    /// opened again (at once, by `keep`).
    pub fn through(&mut self, headphones: Option<usize>) {
        if headphones == self.headphones {
            return;
        }
        self.headphones = headphones;
        let ears = ears_for(self.ch, headphones);
        if ears.channels() == self.hearing.ears.channels() && (self.out.is_some() || self.mute) {
            self.hearing.set_ears(ears);
        } else {
            self.tried = f64::NEG_INFINITY;
            self.lost.store(true, Ordering::Relaxed);
        }
    }
    pub fn headphones(&self) -> bool {
        self.headphones.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_players_ears_win_over_the_devices_count() {
        assert_eq!(ears_for(2, Some(2)), Ears::Headphones(HEADS[2]));
        assert_eq!(ears_for(2, None), Ears::Speakers(Layout::Stereo));
        assert_eq!(ears_for(6, None), Ears::Speakers(Layout::Five1));
        // (Headphones on a device of six: heard in its first two.)
        assert!(matches!(ears_for(6, Some(HEAD)), Ears::Headphones(_)));
    }
}
