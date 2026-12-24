//! What is heard, played: the sound crate's hearing and its mixer on the default device, opened, found again once lost, through headphones or its speakers.
//! The game's own (`heard`), and the Ascended Editor's audio tuner's, each with a hearing of its own; the tuner's with another beside it, in step.
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use sound::clips::Clips;
use sound::ears::{Ears, HEADS, Layout};
use sound::loudness::Range;
use sound::mixer::{Mixer, Order};
use sound::rates::Rates;
use sound::score::{Hearing, Levels};
use sound::two::{Ends, Two};

/// Orders the ring to the device holds.
const ORDERS: usize = 2048;
/// s before a lost device is looked for again.
const AGAIN: f64 = 2.0;
/// The head headphones are heard by, of `HEADS`, until another is chosen.
pub const HEAD: usize = 1;

pub struct Aloud {
    pub hearing: Hearing,
    /// The tuner's second way of hearing the same place (`Aloud::both`); none in the game.
    pub beside: Option<Beside>,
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
/// A second hearing mixed in step with the first, one of them let out (`sound::two`), and what comes out handed back to be measured.
pub struct Beside {
    pub hearing: Hearing,
    second: Arc<AtomicBool>,
    came: rtrb::Consumer<f32>,
    /// Samples a second.
    pub rate: f32,
    /// With no device, both mixed here as time goes by (`Aloud::mixed`); s owed.
    here: Option<Two>,
    owed: f64,
}
impl Beside {
    /// The second let out, or the first: swapped at once, at the same place in time.
    pub fn let_out(&self, second: bool) {
        self.second.store(second, Ordering::Relaxed);
    }
    /// What came out since it was last asked, its channels one after another (a second of it at the most).
    pub fn came(&mut self, out: &mut Vec<f32>) {
        while let Ok(v) = self.came.pop() {
            out.push(v);
        }
    }
}
/// The ears a device of `ch` channels is heard by, as the player chose: headphones, or its own speakers (two channels: a stereo pair).
pub fn ears_for(ch: usize, headphones: Option<usize>) -> Ears {
    match (headphones, Ears::for_channels(ch)) {
        (Some(head), _) => Ears::Headphones(HEADS[head.min(HEADS.len() - 1)]),
        (None, Ears::Headphones(_)) => Ears::Speakers(Layout::Stereo),
        (None, e) => e,
    }
}
/// The default device playing what is `made` for its ears: blocks of `BLOCK` samples at `RATE`, brought to its own rate. With it, what was made beside, its ears and its channels.
fn device<B: FnMut(&mut [f32]) + Send + 'static, T>(lost: &Arc<AtomicBool>, headphones: Option<usize>, make: impl FnOnce(Ears) -> (B, T)) -> Option<(cpal::Stream, T, Ears, usize)> {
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
    let made = ears.channels();
    let (mut next, with) = make(ears);
    let mut rates = Rates::to(config.sample_rate as f32);
    let mut block = vec![0.0f32; sound::BLOCK * made];
    let mut left = 0;
    let gone = lost.clone();
    let stream = dev
        .build_output_stream(
            config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                let mut one = |frame: &mut [f32]| {
                    if left == 0 {
                        next(&mut block);
                        left = sound::BLOCK;
                    }
                    let at = (sound::BLOCK - left) * made;
                    frame.copy_from_slice(&block[at..at + frame.len()]);
                    left -= 1;
                };
                for frame in data.chunks_mut(ch) {
                    let (heard, none) = frame.split_at_mut(made.min(ch));
                    none.fill(0.0);
                    match &mut rates {
                        Some(r) => r.next(heard, &mut one),
                        None => one(heard),
                    }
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
    Some((stream, with, ears, ch))
}
/// One hearing's mixer on the device: its orders taken before each block.
fn alone(clips: &Arc<Clips>) -> impl FnOnce(Ears) -> (Box<dyn FnMut(&mut [f32]) + Send>, rtrb::Producer<Order>) + use<> {
    let clips = clips.clone();
    move |ears| {
        let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(ORDERS);
        let mut mixer = Mixer::new(ears, sound::RATE, clips);
        let next = move |block: &mut [f32]| {
            while let Ok(o) = rx.pop() {
                mixer.order(o);
            }
            mixer.block(block);
        };
        (Box::new(next), tx)
    }
}
/// Two of them in step.
fn paired(clips: &Arc<Clips>) -> impl FnOnce(Ears) -> (Box<dyn FnMut(&mut [f32]) + Send>, Ends) + use<> {
    let clips = clips.clone();
    move |ears| {
        let (mut two, ends) = Two::new(ears, sound::RATE, &clips);
        (Box::new(move |block: &mut [f32]| two.block(block)), ends)
    }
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
    /// Heard by what was saved of the sound when the game was built (`rust/saved/`), as the game is.
    pub fn as_saved(mut self) -> Aloud {
        self.hearing.heard_by(&crate::saved::heard_built());
        self
    }
    /// The default device opened; with none, or `mute`, nothing is played but all is worked out.
    pub fn of(clips: Arc<Clips>, mute: bool) -> Aloud {
        let lost = Arc::new(AtomicBool::new(false));
        let headphones = Some(HEAD);
        let (out, tx, ears, ch) = match (!mute).then(|| device(&lost, headphones, alone(&clips))).flatten() {
            Some((s, tx, ears, ch)) => (Some(s), tx, ears, ch),
            None => (None, rtrb::RingBuffer::new(ORDERS).0, ears_for(2, headphones), 2),
        };
        let mut hearing = Hearing::new(tx, ears, Range::Normal, clips.clone());
        if out.is_some() {
            hearing.is_played();
        }
        Aloud { hearing, beside: None, clips, out, mute, lost, tried: 0.0, headphones, ch }
    }
    /// No device: its orders given back, for who mixes them (`taped`).
    pub fn given(clips: Arc<Clips>) -> (Aloud, rtrb::Consumer<Order>) {
        let (tx, rx) = rtrb::RingBuffer::new(ORDERS);
        let headphones = Some(HEAD);
        let ears = ears_for(2, headphones);
        let hearing = Hearing::new(tx, ears, Range::Normal, clips.clone());
        (Aloud { hearing, beside: None, clips, out: None, mute: true, lost: Arc::new(AtomicBool::new(false)), tried: 0.0, headphones, ch: 2 }, rx)
    }
    /// The same with a second hearing beside it, both mixed whichever is let out; with no device, mixed as `mixed` is told time goes by.
    pub fn both(clips: Arc<Clips>, mute: bool) -> Aloud {
        let lost = Arc::new(AtomicBool::new(false));
        let headphones = Some(HEAD);
        let (out, ends, here, ears, ch) = match (!mute).then(|| device(&lost, headphones, paired(&clips))).flatten() {
            Some((s, with, ears, ch)) => (Some(s), with, None, ears, ch),
            None => {
                let ears = ears_for(2, headphones);
                let (two, ends) = Two::new(ears, sound::RATE, &clips);
                (None, ends, Some(two), ears, 2)
            }
        };
        let Ends { orders: [first, then], second, came } = ends;
        let [mut hearing, mut other] = [first, then].map(|tx| Hearing::new(tx, ears, Range::Normal, clips.clone()));
        if out.is_some() {
            hearing.is_played();
            other.is_played();
        }
        let beside = Some(Beside { hearing: other, second, came, rate: sound::RATE, here, owed: 0.0 });
        Aloud { hearing, beside, clips, out, mute, lost, tried: 0.0, headphones, ch }
    }
    /// So many seconds gone by where no device plays the two: mixed here, to be measured.
    pub fn mixed(&mut self, dt: f64) {
        let Some(b) = &mut self.beside else { return };
        let Some(two) = &mut b.here else { return };
        b.owed += dt * f64::from(b.rate);
        let mut block = [0.0; sound::BLOCK * 8];
        let long = sound::BLOCK * two.channels();
        while b.owed >= sound::BLOCK as f64 {
            b.owed -= sound::BLOCK as f64;
            two.block(&mut block[..long]);
        }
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
        let (stream, tx, ears, ch) = match &mut self.beside {
            None => match device(&self.lost, self.headphones, alone(&self.clips)) {
                Some(d) => d,
                None => return false,
            },
            Some(b) => {
                let Some((stream, ends, ears, ch)) = device(&self.lost, self.headphones, paired(&self.clips)) else { return false };
                let Ends { orders: [first, then], second, came } = ends;
                second.store(b.second.load(Ordering::Relaxed), Ordering::Relaxed);
                (b.second, b.came, b.here) = (second, came, None);
                b.hearing.anew(then, ears);
                b.hearing.is_played();
                (stream, first, ears, ch)
            }
        };
        self.ch = ch;
        self.out = Some(stream);
        self.hearing.anew(tx, ears);
        self.hearing.is_played();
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
            self.beside.iter_mut().for_each(|b| b.hearing.set_ears(ears));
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
