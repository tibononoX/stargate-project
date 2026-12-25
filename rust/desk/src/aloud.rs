//! What is heard, played: the sound crate's hearing and its mixer on the default device, opened, found again once lost, through headphones or its speakers.
//! The game's own (`heard`), and the Ascended Editor's audio tuner's, each with a hearing of its own; the tuner's hands back what comes out, to be measured.
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use sound::clips::Clips;
use sound::ears::{Ears, HEADS, Layout};
use sound::layers::Layers;
use sound::loudness::Range;
use sound::mixer::{Mixer, Order};
use sound::rates::Rates;
use sound::score::{Hearing, Levels};

/// Orders the ring to the device holds.
const ORDERS: usize = 2048;
/// s before a lost device is looked for again.
const AGAIN: f64 = 2.0;
/// The head headphones are heard by, of `HEADS`, until another is chosen.
pub const HEAD: usize = 1;

pub struct Aloud {
    pub hearing: Hearing,
    /// What comes out, for the tuner (`Aloud::handing_back`); none in the game.
    pub back: Option<Back>,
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
/// What mixes a hearing, a block at a time.
type Mixes = Box<dyn FnMut(&mut [f32]) + Send>;
/// Its other end: its orders; what comes out, if it is handed back.
type Ends = (rtrb::Producer<Order>, Option<rtrb::Consumer<f32>>);
/// What comes out handed back, to be measured.
pub struct Back {
    came: rtrb::Consumer<f32>,
    /// Samples a second.
    pub rate: f32,
    /// With no device, mixed here as time goes by (`Aloud::mixed`); s owed.
    here: Option<Mixes>,
    owed: f64,
}
impl Back {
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
/// One hearing's mixer, its orders taken before each block; `back`: what comes out handed back too (what nobody takes within a second is lost).
fn mixes(clips: &Arc<Clips>, back: bool) -> impl FnOnce(Ears) -> (Mixes, Ends) + use<> {
    let clips = clips.clone();
    move |ears| {
        let (tx, mut rx) = rtrb::RingBuffer::<Order>::new(ORDERS);
        let (mut out, came) = back.then(|| rtrb::RingBuffer::<f32>::new(sound::RATE as usize * ears.channels())).unzip();
        let mut mixer = Mixer::new(ears, sound::RATE, clips);
        let next = move |block: &mut [f32]| {
            while let Ok(o) = rx.pop() {
                mixer.order(o);
            }
            mixer.block(block);
            if let Some(out) = &mut out {
                block.iter().for_each(|v| drop(out.push(*v)));
            }
        };
        (Box::new(next), (tx, came))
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
        Aloud::opened(clips, mute, false)
    }
    /// The same, what comes out handed back to be measured; with no device, mixed as `mixed` is told time goes by.
    pub fn handing_back(clips: Arc<Clips>, mute: bool) -> Aloud {
        Aloud::opened(clips, mute, true)
    }
    fn opened(clips: Arc<Clips>, mute: bool, back: bool) -> Aloud {
        let lost = Arc::new(AtomicBool::new(false));
        let headphones = Some(HEAD);
        let ears = ears_for(2, headphones);
        let (out, here, (tx, came), ears, ch) = match (!mute).then(|| device(&lost, headphones, mixes(&clips, back))).flatten() {
            Some((s, ends, ears, ch)) => (Some(s), None, ends, ears, ch),
            None if back => {
                let (here, ends) = mixes(&clips, back)(ears);
                (None, Some(here), ends, ears, 2)
            }
            None => (None, None, (rtrb::RingBuffer::new(ORDERS).0, None), ears, 2),
        };
        let mut hearing = Hearing::new(tx, ears, Range::Normal, clips.clone());
        if out.is_some() {
            hearing.is_played();
        }
        let back = came.map(|came| Back { came, rate: sound::RATE, here, owed: 0.0 });
        Aloud { hearing, back, clips, out, mute, lost, tried: 0.0, headphones, ch }
    }
    /// No device: its orders given back, for who mixes them (`taped`).
    pub fn given(clips: Arc<Clips>) -> (Aloud, rtrb::Consumer<Order>) {
        let (tx, rx) = rtrb::RingBuffer::new(ORDERS);
        let headphones = Some(HEAD);
        let ears = ears_for(2, headphones);
        let hearing = Hearing::new(tx, ears, Range::Normal, clips.clone());
        (Aloud { hearing, back: None, clips, out: None, mute: true, lost: Arc::new(AtomicBool::new(false)), tried: 0.0, headphones, ch: 2 }, rx)
    }
    /// So many seconds gone by where no device plays what is handed back: mixed here, to be measured.
    pub fn mixed(&mut self, dt: f64) {
        let long = sound::BLOCK * self.hearing.ears.channels();
        let Some(b) = &mut self.back else { return };
        let Some(next) = &mut b.here else { return };
        b.owed += dt * f64::from(b.rate);
        let mut block = [0.0; sound::BLOCK * 8];
        while b.owed >= sound::BLOCK as f64 {
            b.owed -= sound::BLOCK as f64;
            next(&mut block[..long]);
        }
    }
    /// All of it heard again, by the figures saved, once the Ascended Editor's audio tuner asked for less or for others.
    pub fn given_back(&mut self) {
        // (Another of the heads: the player's own again.)
        if self.headphones.is_some() {
            self.through(Some(HEAD));
        }
        self.hearing.layers = Layers::ALL;
        self.hearing.heard_by(&crate::saved::heard_built());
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
        let Some((stream, (tx, came), ears, ch)) = device(&self.lost, self.headphones, mixes(&self.clips, self.back.is_some())) else { return false };
        if let Some((b, came)) = self.back.as_mut().zip(came) {
            (b.came, b.here) = (came, None);
        }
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
