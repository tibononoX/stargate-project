//! The woods' crowns from afar, kept for a world: read off its pool's pictures once they are made (`crowns.rs` has the sums), told to the land each
//! season as its kinds' looks have them then.
use std::collections::HashMap;

use base::bytemuck::Zeroable;
use base::num::V4;
use draw::scene::Scene;
use forms::age::Look;

use crate::crowns::{Crowns, Now, Read, VIEWS, cover_crowns, crowns_of};

/// The crowns as read; what the land is told of them now, till it is taken.
#[derive(Default)]
pub struct Canopy {
    asked: Option<Asked>,
    crowns: Option<Crowns>,
    tell: Option<world::moment::Crowns>,
}

/// The pictures asked back of the card: whose they are (a tree's kind, its ball's radius, its layer), each layer's colours and surfaces.
struct Asked {
    trees: Vec<(usize, f64, u32)>,
    small: HashMap<u32, [draw::pictures::Asked; 2]>,
}

/// How many times smaller they are read, in halves: 8 points a side of a picture.
const SMALLER: u32 = 2;

impl Canopy {
    /// The pool's living trees' small pictures asked back of the card, smaller still. `trees`: each one's kind, its ball's radius, its layer of the
    /// pictures. Waited for here (`waits`), so that `taken` has them at once; but played on, its frames go on till they come (the card waited for, one
    /// frame took 77 ms: 2026-12-25), and for a page, which cannot wait.
    pub fn ask(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), scene: &Scene, trees: Vec<(usize, f64, u32)>, waits: bool) {
        let Some(far) = scene.trees_pictures() else { return };
        let mut small = HashMap::new();
        for (_, _, layer) in &trees {
            small.entry(*layer).or_insert_with(|| [0, 1].map(|k: usize| draw::pictures::ask_layers_at(device, queue, &far[k], (*layer, 1), SMALLER)));
        }
        self.asked = Some(Asked { trees, small });
        if waits && !cfg!(target_arch = "wasm32") {
            device.poll(wgpu::PollType::wait_indefinitely()).ok();
        }
    }
    /// Whether they are still to come.
    pub fn waits(&self) -> bool {
        self.asked.is_some()
    }
    /// The crowns read off them, once they are all there: whether they were now. (In a page they were never there at once, and its far woods kept the
    /// colours of before any is read: 2026-12-23.)
    pub fn taken(&mut self) -> bool {
        let Some(asked) = &self.asked else { return false };
        let mut small = HashMap::new();
        for (layer, [colours, surfaces]) in &asked.small {
            match (colours.read(), surfaces.read()) {
                (Some(Ok(c)), Some(Ok(s))) => {
                    small.insert(*layer, (c, s));
                }
                (Some(Err(e)), _) | (_, Some(Err(e))) => {
                    println!("its woods from a little up keep the colours of before: {e}");
                    self.asked = None;
                    return false;
                }
                _ => return false,
            }
        }
        let trees = self.asked.take().map(|a| a.trees).unwrap_or_default();
        let reads: Vec<_> = trees.iter().filter_map(|(kind, radius, layer)| small.get(layer).map(|s| Read { colours: &s.0, surfaces: &s.1, kind: *kind, radius: *radius })).collect();
        let (frames, px) = (draw::pictured::FRAMES as usize, (draw::pictured::PX >> SMALLER) as usize);
        let c = crowns_of(&reads, frames, px, |i, j| draw::pictured::frame_at(i as u32, j as u32)[0][1]);
        let told = |t: [f64; 4]| format!("{:.3} {:.3} {:.3}, light {:.2}", t[0], t[1], t[2], t[3]);
        println!("its woods from a little up, off their trees' pictures: firs {}; broadleaves {}", told(c.tones[1]), told(c.tones[VIEWS + 1]));
        self.crowns = Some(c);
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
