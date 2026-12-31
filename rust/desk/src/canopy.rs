//! The woods' crowns from afar, kept for a world: read off its pool's pictures once they are made (`crowns.rs` has the sums), told to the land each
//! season as its kinds' looks have them then.
use std::collections::HashMap;

use base::bytemuck::Zeroable;
use base::jobs::{self, Need, Pool, State};
use base::num::V4;
use draw::scene::Scene;
use forms::age::Look;

use crate::crowns::{Crowns, Now, Read, VIEWS, cover_crowns, crowns_of};

/// The crowns as read; what the land is told of them now, till it is taken.
#[derive(Default)]
pub struct Canopy {
    asked: Option<Asked>,
    /// They are all there, their sums being made on a job's thread.
    summed: Option<jobs::Asked<Result<Crowns, String>>>,
    crowns: Option<Crowns>,
    tell: Option<world::moment::Crowns>,
}

/// The pictures asked back of the card: whose they are (a tree's kind, its ball's radius, its layer), each layer's colours and surfaces.
struct Asked {
    trees: Vec<(usize, f64, u32)>,
    small: HashMap<u32, [draw::pictures::Asked; 2]>,
    /// The layers not asked back yet.
    left: Vec<u32>,
}
/// Played on, so many layers asked back a beat: all of them in one took 25 ms of it (2026-12-25).
const ASKED: usize = 3;

/// How many times smaller they are read, in halves: 8 points a side of a picture.
const SMALLER: u32 = 2;

/// The crowns' sums, off their trees' small pictures by layer.
fn summed(Asked { trees, small, .. }: Asked) -> Result<Crowns, String> {
    let mut read = HashMap::new();
    for (layer, pictures) in &small {
        let [Some(colours), Some(surfaces)] = pictures.each_ref().map(draw::pictures::Asked::read) else { return Err("not there yet".into()) };
        read.insert(*layer, (colours?, surfaces?));
    }
    let reads: Vec<_> = trees.iter().filter_map(|(kind, radius, layer)| read.get(layer).map(|s| Read { colours: &s.0, surfaces: &s.1, kind: *kind, radius: *radius })).collect();
    let (frames, px) = (draw::pictured::FRAMES as usize, (draw::pictured::PX >> SMALLER) as usize);
    let c = crowns_of(&reads, frames, px, |i, j| draw::pictured::frame_at(i as u32, j as u32)[0][1]);
    let told = |t: [f64; 4]| format!("{:.3} {:.3} {:.3}, light {:.2}", t[0], t[1], t[2], t[3]);
    println!("its woods from a little up, off their trees' pictures: firs {}; broadleaves {}", told(c.tones[1]), told(c.tones[VIEWS + 1]));
    Ok(c)
}

impl Canopy {
    /// The pool's living trees' small pictures asked back of the card, smaller still. `trees`: each one's kind, its ball's radius, its layer of the
    /// pictures. Waited for here (`waits`), so that `taken` has them at once; but played on, a few a beat, its frames going on till they come (the card
    /// waited for, one frame took 77 ms: 2026-12-25), and for a page, which cannot wait.
    pub fn ask(&mut self, card: (&wgpu::Device, &draw::writes::Queue), scene: &Scene, trees: Vec<(usize, f64, u32)>, waits: bool) {
        if scene.trees_pictures().is_none() {
            return;
        }
        let mut left: Vec<u32> = trees.iter().map(|t| t.2).collect();
        left.sort_unstable();
        left.dedup();
        self.asked = Some(Asked { trees, small: HashMap::new(), left });
        if waits {
            self.asked_back(card, scene, usize::MAX);
            card.1.send_all([]);
            if !cfg!(target_arch = "wasm32") {
                card.0.poll(wgpu::PollType::wait_indefinitely()).ok();
            }
        }
    }
    /// So many more of its layers asked back.
    fn asked_back(&mut self, (device, queue): (&wgpu::Device, &draw::writes::Queue), scene: &Scene, most: usize) {
        let (Some(a), Some(far)) = (&mut self.asked, scene.trees_pictures()) else { return };
        // (In one list, sent with the frame's: a list and a sending each, six a beat, were 70 to 90 ms of two seconds after an arrival, 2026-12-31.)
        let layers = a.left.split_off(a.left.len().saturating_sub(most));
        let each = layers.iter().flat_map(|layer| [0, 1].map(|k: usize| (&far[k], *layer)));
        let mut asked = draw::pictures::ask_with_the_frame(device, queue, each, SMALLER).into_iter();
        a.small.extend(layers.iter().filter_map(|layer| Some((*layer, [asked.next()?, asked.next()?]))));
    }
    /// Whether they are still to come.
    pub fn waits(&self) -> bool {
        self.asked.is_some() || self.summed.is_some()
    }
    /// The crowns read off them, once they are all there: whether they were now. (In a page they were never there at once, and its far woods kept the
    /// colours of before any is read: 2026-12-23.) `played`: they are read and summed on the pool's threads (15 ms).
    pub fn taken(&mut self, card: (&wgpu::Device, &draw::writes::Queue), scene: &Scene, played: Option<&Pool>) -> bool {
        match self.summed.as_mut().map(jobs::Asked::take) {
            Some(State::Done(c)) => {
                self.summed = None;
                return self.come(c);
            }
            Some(State::Failed) => self.summed = None,
            Some(State::Waiting) | None => {}
        }
        if self.asked.as_ref().is_some_and(|a| !a.left.is_empty()) {
            self.asked_back(card, scene, if played.is_some() { ASKED } else { usize::MAX });
            return false;
        }
        let Some(asked) = self.asked.take_if(|a| a.small.values().flatten().all(draw::pictures::Asked::there)) else { return false };
        match played {
            Some(pool) => {
                self.summed = Some(crate::laying::beside(pool, Need::Ahead, move || summed(asked)));
                false
            }
            None => self.come(summed(asked)),
        }
    }
    fn come(&mut self, c: Result<Crowns, String>) -> bool {
        match c {
            Ok(c) => self.crowns = Some(c),
            Err(e) => {
                println!("its woods from a little up keep the colours of before: {e}");
                return false;
            }
        }
        true
    }
    /// A kind's crown's colour on the whole from a little up, and the light left in it: off its own pictures, once read, where its world grows it.
    pub fn kind(&self, kind: usize) -> Option<[f32; 4]> {
        self.crowns.as_ref().filter(|c| c.areas[kind] > 0.0).map(|c| c.kinds[kind * VIEWS + 1].map(|v| v as f32))
    }
    /// What the land is told for this moment of the year (its north's, its south's `later` more): each cover's crowns, by its kinds' looks then
    /// (`look`: a kind's at a moment; none, a kind the world has not).
    pub fn tell(&mut self, look: &dyn Fn(f64, usize) -> Option<Look>, phase: f64, later: f64) {
        let Some(crowns) = &self.crowns else { return };
        let now = |at: f64| {
            move |kind: usize| match look(at, kind) {
                Some(l) => Now { tint: core::array::from_fn(|k| (l.tone[0][k] + l.tone[1][k]) / 2.0), leaves: l.leaves, bloom: [1.0, 1.0, 1.0, 0.0] },
                None => Now { tint: [1.0; 3], leaves: 1.0, bloom: [1.0, 1.0, 1.0, 0.0] },
            }
        };
        let (north, south) = (now(phase), now(phase + later));
        let covers = cover_crowns(crowns, [&north, &south]);
        let mut f: Box<world::given::Frame> = Box::new(Zeroable::zeroed());
        f.u_crowns = crowns.tones.map(|t| V4::new(t[0] as f32, t[1] as f32, t[2] as f32, t[3] as f32));
        f.u_crownWays = crowns.ways.map(|w| V4::new(w[0] as f32, w[1] as f32, 0.0, 0.0));
        for (to, from) in f.u_coverCrowns.iter_mut().zip(&covers.tones) {
            *to = V4::from(*from);
        }
        for (to, from) in f.u_coverBlooms.iter_mut().zip(&covers.blooms) {
            *to = V4::from(*from);
        }
        for (to, from) in f.u_coverFirs.iter_mut().zip(&covers.firs) {
            *to = V4::new(*from, 0.0, 0.0, 0.0);
        }
        self.tell = Some(world::moment::Crowns(f));
    }
    /// What the land is told, when it has changed: once.
    pub fn told(&mut self) -> Option<world::moment::Crowns> {
        self.tell.take()
    }
}
