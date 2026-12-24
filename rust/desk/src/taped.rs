//! What a copy given orders hears of its world, no device playing it (docs/recipes/driving-an-open-copy.md): mixed here as time goes by, as headphones would have
//! it, kept until it is written; and what is heard now, in words.
use std::path::Path;
use std::sync::Arc;

use sound::clips::Clips;
use sound::ears::{Ears, HEADS};
use sound::layers::{Place, Told};
use sound::mixer::{Mixer, Order};
use sound::render::{band, channel, level, write_wav};
use sound::{BLOCK, RATE};

/// s kept at the most: what is older is let go.
const KEPT: f32 = 600.0;
/// Its pitches told by so many bands, Hz.
const BANDS: [f32; 9] = [30.0, 60.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0];

pub struct Taped {
    mixer: Mixer,
    orders: rtrb::Consumer<Order>,
    owed: f64,
    kept: Vec<f32>,
}
impl Taped {
    pub fn new(clips: Arc<Clips>, orders: rtrb::Consumer<Order>) -> Taped {
        Taped { mixer: Mixer::new(Ears::Headphones(HEADS[1]), RATE, clips), orders, owed: 0.0, kept: Vec::new() }
    }
    /// So many seconds gone by.
    pub fn goes(&mut self, dt: f64) {
        while let Ok(o) = self.orders.pop() {
            self.mixer.order(o);
        }
        self.owed += dt * f64::from(RATE);
        while self.owed >= BLOCK as f64 {
            self.owed -= BLOCK as f64;
            let mut block = [0.0; BLOCK * 2];
            self.mixer.block(&mut block);
            self.kept.extend(block);
        }
        let most = (KEPT * RATE) as usize * 2;
        if self.kept.len() > most + most / 8 {
            self.kept.drain(..self.kept.len() - most);
        }
    }
    /// What was heard since the last time, written; how loud each second of it was, and its pitches.
    pub fn written(&mut self, to: &Path) -> Result<String, String> {
        let pcm = std::mem::take(&mut self.kept);
        let file = to.with_extension("wav");
        write_wav(&file, &pcm, 2, RATE).map_err(|e| format!("{}: {e}", file.display()))?;
        let (l, r) = (channel(&pcm, 2, 0), channel(&pcm, 2, 1));
        let each: Vec<f32> = l.chunks(RATE as usize).map(level).collect();
        let bands = BANDS.map(|lo| band(&l, lo, 2.0 * lo, RATE));
        let most = pcm.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        Ok(format!("{:.1} s in {}: {:.1} dB on the left, {:.1} on the right, its peak {most:.2}; each second {each:.0?}; its octaves from 30 Hz {bands:.0?}", l.len() as f32 / RATE, file.display(), level(&l), level(&r)))
    }
}
/// What is heard now, the loudest first.
pub fn said(used: f32, mut all: Vec<Told>) -> String {
    all.sort_by(|a, b| b.spl.total_cmp(&a.spl));
    let one = |t: &Told| {
        let place = match t.place {
            Place::At(p) => format!("{:.0} m off", p.length()),
            Place::Here => "at one's ear".to_string(),
            Place::Round(..) => "round one".to_string(),
        };
        format!("{} {:.0} dB, {place}{}", t.row.name, t.spl, if t.played { "" } else { " (no voice)" })
    };
    format!("the ear used to {used:.0} dB; {}", all.iter().filter(|t| t.spl > 0.0).map(one).collect::<Vec<_>>().join("; "))
}
