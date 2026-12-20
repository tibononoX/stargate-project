//! The woods' crowns from afar, kept for a world: read off its pool's pictures once they are made (`crowns.rs` has the sums), told to the land each
//! season as its kinds' looks have them then.
use base::bytemuck::Zeroable;
use base::num::V4;
use draw::scene::Scene;
use forms::age::Look;

use crate::crowns::{Crowns, Now, Read, VIEWS, cover_crowns, crowns_of};

/// The crowns as read; what the land is told of them now, till it is taken.
#[derive(Default)]
pub struct Canopy {
    crowns: Option<Crowns>,
    tell: Option<world::moment::Crowns>,
}

impl Canopy {
    /// Read off the pool's living trees' small pictures, smaller still (8 points a side of a picture): waited for. `trees`: each one's kind, its ball's
    /// radius, its layer of the pictures.
    pub fn read(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), scene: &Scene, trees: &[(usize, f64, u32)]) {
        const SMALLER: u32 = 2;
        let Some(far) = scene.trees_pictures() else { return };
        let mut small = std::collections::HashMap::new();
        for (_, _, layer) in trees {
            if !small.contains_key(layer) {
                let read = |k: usize| draw::pictures::read_layer_at(device, queue, &far[k], *layer, SMALLER).ok();
                let (Some(colours), Some(surfaces)) = (read(0), read(1)) else { return };
                small.insert(*layer, (colours, surfaces));
            }
        }
        let reads: Vec<_> = trees.iter().filter_map(|(kind, radius, layer)| small.get(layer).map(|s| Read { colours: &s.0, surfaces: &s.1, kind: *kind, radius: *radius })).collect();
        let (frames, px) = (draw::pictured::FRAMES as usize, (draw::pictured::PX >> SMALLER) as usize);
        let c = crowns_of(&reads, frames, px, |i, j| draw::pictured::frame_at(i as u32, j as u32)[0][1]);
        let told = |t: [f64; 4]| format!("{:.3} {:.3} {:.3}, light {:.2}", t[0], t[1], t[2], t[3]);
        println!("its woods from a little up, off their trees' pictures: firs {}; broadleaves {}", told(c.tones[1]), told(c.tones[VIEWS + 1]));
        self.crowns = Some(c);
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
