//! What is heard, played: the sound crate's hearing and its mixer on the default device, opened, found again once lost, through headphones or its speakers (`found`).
//! The game's own (`heard`), and the Ascended Editor's audio tuner's, each with a hearing of its own; the tuner's hands back what comes out, to be measured.
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use sound::clips::Clips;
use sound::ears::Ears;
use sound::layers::Layers;
use sound::loudness::Range;
use sound::mixer::{Mixer, Order};
use sound::rates::Rates;
use sound::score::{Hearing, Levels};

use found::{By, Found};

mod found;

/// Orders the ring to the device holds.
const ORDERS: usize = 2048;
/// s before a lost device is looked for again.
const AGAIN: f64 = 2.0;
pub use found::HEAD;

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
    /// What it is to be heard through; the device as it was found.
    by: By,
    found: Found,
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
/// The default device playing what is `made` for its ears: blocks of `BLOCK` samples at `RATE`, brought to its own rate. With it, what was made beside, its ears and what it was found to be.
fn device<B: FnMut(&mut [f32]) + Send + 'static, T>(lost: &Arc<AtomicBool>, by: By, make: impl FnOnce(Ears) -> (B, T)) -> Option<(cpal::Stream, T, Ears, Found)> {
    let host = cpal::default_host();
    let dev = host.default_output_device()?;
    let config = dev.default_output_config().ok()?;
    if config.sample_format() != cpal::SampleFormat::F32 {
        println!("sound: the device wants {:?} samples, not f32: none played", config.sample_format());
        return None;
    }
    let config = config.config();
    let ch = usize::from(config.channels);
    let found = Found::of(&dev, ch);
    let ears = by.ears(found);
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
                let mut heard = [0.0; 8];
                for frame in data.chunks_mut(ch) {
                    match &mut rates {
                        Some(r) => r.next(&mut heard[..made], &mut one),
                        None => one(&mut heard[..made]),
                    }
                    found::put(ears, &heard[..made], frame);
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
    Some((stream, with, ears, found))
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
                for v in block.iter() {
                    out.push(*v).ok();
                }
            }
        };
        (Box::new(next), (tx, came))
    }
}
/// Today's recordings (`web/src/assets/sounds`) and the real sounds (`sound/recordings`), read, or both as they came with the game; one that cannot be
/// is said and left out.
pub fn recordings(rust: &Path) -> Clips {
    let (clips, wrong) = match crate::away::beside("sounds") {
        Some(all) => Clips::read(&all),
        None => Clips::read_all(&[&rust.join("../web/src/assets/sounds"), &rust.join("sound/recordings")]),
    };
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
        let by = By::Auto;
        let ears = by.ears(Found::NONE);
        let (out, here, (tx, came), ears, found) = match (!mute).then(|| device(&lost, by, mixes(&clips, back))).flatten() {
            Some((s, ends, ears, found)) => (Some(s), None, ends, ears, found),
            None if back => {
                let (here, ends) = mixes(&clips, back)(ears);
                (None, Some(here), ends, ears, Found::NONE)
            }
            None => (None, None, (rtrb::RingBuffer::new(ORDERS).0, None), ears, Found::NONE),
        };
        let mut hearing = Hearing::new(tx, ears, Range::Normal, clips.clone());
        if out.is_some() {
            hearing.is_played();
        }
        let back = came.map(|came| Back { came, rate: sound::RATE, here, owed: 0.0 });
        Aloud { hearing, back, clips, out, mute, lost, tried: 0.0, by, found }
    }
    /// No device: its orders given back, for who mixes them (`taped`).
    pub fn given(clips: Arc<Clips>) -> (Aloud, rtrb::Consumer<Order>) {
        let (tx, rx) = rtrb::RingBuffer::new(ORDERS);
        let (by, found) = (By::Auto, Found::NONE);
        let ears = by.ears(found);
        let hearing = Hearing::new(tx, ears, Range::Normal, clips.clone());
        (Aloud { hearing, back: None, clips, out: None, mute: true, lost: Arc::new(AtomicBool::new(false)), tried: 0.0, by, found }, rx)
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
    /// All of it heard again, by the figures saved, once the Ascended Editor's audio tuner asked for less or for others (its ears are the settings', `set`).
    pub fn given_back(&mut self) {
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
        let Some((stream, (tx, came), ears, found)) = device(&self.lost, self.by, mixes(&self.clips, self.back.is_some())) else { return false };
        if let Some((b, came)) = self.back.as_mut().zip(came) {
            (b.came, b.here) = (came, None);
        }
        self.found = found;
        self.out = Some(stream);
        self.hearing.anew(tx, ears);
        self.hearing.is_played();
        true
    }
    /// The player's sound settings, heard from the next beat: the volumes, how wide loud and quiet stand apart, what it is heard through.
    pub fn set(&mut self, s: &ui::settings::Sound) {
        self.hearing.levels = Levels { whole: s.whole, kinds: s.kinds };
        self.hearing.ear.range = match s.range {
            ui::settings::Range::Night => Range::Night,
            ui::settings::Range::Normal => Range::Normal,
            ui::settings::Range::Cinema => Range::Cinema,
        };
        self.by(By::chosen(s.through));
    }
    /// Through headphones, by one of the heads there are, or the device's speakers (the tuner's).
    pub fn through(&mut self, headphones: Option<usize>) {
        self.by(headphones.map_or(By::Speakers(None), By::Headphones));
    }
    /// Ears of another count of channels than the mixer's need the device opened again (at once, by `keep`).
    fn by(&mut self, by: By) {
        if by == self.by {
            return;
        }
        self.by = by;
        let ears = by.ears(self.found);
        if ears.channels() == self.hearing.ears.channels() && (self.out.is_some() || self.mute) {
            self.hearing.set_ears(ears);
        } else {
            self.tried = f64::NEG_INFINITY;
            self.lost.store(true, Ordering::Relaxed);
        }
    }
    /// Which of the options' ways the device can play.
    pub fn offered(&self) -> [bool; ui::settings::Through::ALL.len()] {
        found::offered(self.found)
    }
    /// What it is heard through in fact, as the options name it.
    pub fn heard_by(&self) -> ui::settings::Through {
        found::named(self.by.ears(self.found))
    }
}
