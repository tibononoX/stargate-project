//! Today's recordings (`web/src/assets/sounds`), read once, made one channel, kept at the nominal level by their loudest part.
use std::path::Path;

use crate::loudness::NOMINAL;

#[derive(Clone, Debug, Default)]
pub struct Clips {
    pub names: Vec<String>,
    pub pcm: Vec<Vec<f32>>,
    /// Hz, each its own.
    pub rates: Vec<f32>,
}
/// s: the window a clip's loudness is taken over.
const LOUDEST: f32 = 0.1;
impl Clips {
    /// Every `.mp3` under `dir`, by its path there without `.mp3`; one that cannot be read is said and left out.
    pub fn read(dir: &Path) -> (Clips, Vec<String>) {
        let mut clips = Clips::default();
        let mut wrong = Vec::new();
        let mut files = Vec::new();
        walk(dir, &mut files);
        files.sort();
        for f in files {
            let name = f.strip_prefix(dir).unwrap_or(&f).with_extension("").to_string_lossy().replace('\\', "/");
            match std::fs::read(&f).map_err(|e| e.to_string()).and_then(|b| decode(&b)) {
                Ok((pcm, rate)) => clips.add(name, pcm, rate),
                Err(e) => wrong.push(format!("{name}: {e}")),
            }
        }
        (clips, wrong)
    }
    /// One more, kept at the nominal level.
    pub fn add(&mut self, name: String, mut pcm: Vec<f32>, rate: f32) {
        let k = crate::dsp::gain(NOMINAL - loudest(&pcm, rate));
        pcm.iter_mut().for_each(|x| *x *= k);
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
/// An mp3 to one channel, its rate.
pub fn decode(bytes: &[u8]) -> Result<(Vec<f32>, f32), String> {
    let d = nanomp3::decode_all::<f32>(bytes);
    let ch = d.channels.map_or(0, |c| c.num() as usize);
    if ch == 0 || d.samples.is_empty() {
        return Err("no sound in it".into());
    }
    let pcm = d.samples.chunks(ch).map(|f| f.iter().sum::<f32>() / ch as f32).collect();
    Ok((pcm, d.sample_rate as f32))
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
