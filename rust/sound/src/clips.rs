//! Today's recordings (`web/src/assets/sounds`) and the real sounds in takes (`sound/recordings`), read once, tidied (`mend`), one channel, kept at the nominal
//! level by their loudest part; those we make ourselves as recordings are, the jumper's (`craft`), with them.
use std::path::Path;

use crate::loudness::NOMINAL;
use crate::mend::{Found, heard, mended};
use crate::takes::{TAKES, Takes};

#[derive(Clone, Debug, Default)]
pub struct Clips {
    pub names: Vec<String>,
    pub pcm: Vec<Vec<f32>>,
    /// Hz, each its own.
    pub rates: Vec<f32>,
    /// Each one's takes, where it holds several; else none.
    pub takes: Vec<Takes>,
}
/// So many are read at once.
const AT_ONCE: usize = 4;
/// s: the window a clip's loudness is taken over.
const LOUDEST: f32 = 0.1;
impl Clips {
    /// Every `.mp3` under `dir`, by its path there without `.mp3`; one that cannot be read is said and left out.
    pub fn read(dir: &Path) -> (Clips, Vec<String>) {
        Clips::read_all(&[dir])
    }
    /// The same of more than one.
    pub fn read_all(dirs: &[&Path]) -> (Clips, Vec<String>) {
        let mut files = Vec::new();
        for dir in dirs {
            let mut own = Vec::new();
            walk(dir, &mut own);
            own.sort();
            files.extend(own.into_iter().map(|f| (*dir, f)));
        }
        // (A few at a time, where there are threads.)
        let many = files.len() + crate::craft::MADE;
        let one = |k: usize| {
            let mut own = Clips::default();
            let Some((dir, f)) = files.get(k) else {
                own.make(k - files.len());
                return (own, None);
            };
            let name = f.strip_prefix(dir).unwrap_or(f).with_extension("").to_string_lossy().replace('\\', "/");
            let e = std::fs::read(f).map_err(|e| e.to_string()).and_then(|b| own.take(&name, &b)).err();
            (own, e.map(|e| format!("{name}: {e}")))
        };
        let next = std::sync::atomic::AtomicUsize::new(0);
        let mut all: Vec<(usize, (Clips, Option<String>))> = std::thread::scope(|s| {
            let hands: Vec<_> = (0..AT_ONCE)
                .map(|_| {
                    s.spawn(|| {
                        std::iter::from_fn(|| {
                            let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            (k < many).then(|| (k, one(k)))
                        })
                        .collect::<Vec<_>>()
                    })
                })
                .collect();
            let none = |_| vec![(many, (Clips::default(), Some("some of the recordings: what read them failed".into())))];
            hands.into_iter().flat_map(|h| h.join().unwrap_or_else(none)).collect()
        });
        all.sort_by_key(|(k, _)| *k);
        let (mut clips, mut wrong) = (Clips::default(), Vec::new());
        for (_, (own, e)) in all {
            clips.names.extend(own.names);
            clips.pcm.extend(own.pcm);
            clips.rates.extend(own.rates);
            clips.takes.extend(own.takes);
            wrong.extend(e);
        }
        (clips, wrong)
    }
    /// Those we make, all of them: for who reads no folder (a page).
    pub fn made(mut self) -> Clips {
        (0..crate::craft::MADE).for_each(|k| self.make(k));
        self
    }
    fn make(&mut self, k: usize) {
        for (name, pcm) in crate::craft::recording(k) {
            self.add(name, pcm, crate::RATE);
        }
    }
    /// A recording by its bytes, tidied; what was found wrong with it.
    pub fn take(&mut self, name: &str, mp3: &[u8]) -> Result<Found, String> {
        let (channels, rate) = channels(mp3)?;
        let (pcm, found) = mended(channels, rate, heard(name));
        self.add(name.into(), pcm, rate);
        Ok(found)
    }
    /// One more, kept at the nominal level.
    pub fn add(&mut self, name: String, mut pcm: Vec<f32>, rate: f32) {
        let k = crate::dsp::gain(NOMINAL - loudest(&pcm, rate));
        pcm.iter_mut().for_each(|x| *x *= k);
        self.takes.push(if name.starts_with(TAKES) { Takes::of(&pcm, rate) } else { Takes::default() });
        self.names.push(name);
        self.pcm.push(pcm);
        self.rates.push(rate);
    }
    pub fn find(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|n| n == name)
    }
    pub fn seconds(&self, i: usize) -> f32 {
        self.pcm.get(i).map_or(0.0, |p| p.len() as f32 / self.rates[i])
    }
}
fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(read) = std::fs::read_dir(dir) else { return };
    for e in read.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "mp3") {
            out.push(p);
        }
    }
}
/// An mp3, its channels made one; its rate.
pub fn decode(bytes: &[u8]) -> Result<(Vec<f32>, f32), String> {
    let (all, rate) = channels(bytes)?;
    let k = 1.0 / all.len() as f32;
    Ok(((0..all[0].len()).map(|i| all.iter().map(|c| c.get(i).copied().unwrap_or(0.0)).sum::<f32>() * k).collect(), rate))
}
/// An mp3's channels, its rate.
pub fn channels(bytes: &[u8]) -> Result<(Vec<Vec<f32>>, f32), String> {
    let d = nanomp3::decode_all::<f32>(bytes);
    let ch = d.channels.map_or(0, |c| c.num() as usize);
    if ch == 0 || d.samples.is_empty() {
        return Err("no sound in it".into());
    }
    Ok(((0..ch).map(|c| d.samples.iter().skip(c).step_by(ch).copied().collect()).collect(), d.sample_rate as f32))
}
/// dBFS of its loudest stretch, by power.
pub fn loudest(pcm: &[f32], rate: f32) -> f32 {
    let w = ((LOUDEST * rate) as usize).clamp(1, pcm.len().max(1));
    let mut sum: f64 = pcm[..w.min(pcm.len())].iter().map(|x| f64::from(x * x)).sum();
    let mut most = sum;
    for i in w..pcm.len() {
        sum += f64::from(pcm[i] * pcm[i]) - f64::from(pcm[i - w] * pcm[i - w]);
        most = most.max(sum);
    }
    crate::dsp::db(((most / w as f64).max(1e-24)).sqrt() as f32)
}
