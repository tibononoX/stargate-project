//! Through a gate's water, on the card (`through.wgsl`): what is told of an eye near it or past it, of whoever is in it, of the outline left in it. Past it
//! the eye sees the place behind it in the world's stead (`pass/beyond.wgsl`), and nothing of that world is drawn once none of it shows.
use base::bytemuck::{self, Pod, Zeroable};

pub const BLOCK: &str = "thr";
/// The mark of the person's own pixels: the place is laid round him, a little of it over him.
pub(crate) const OF_HIM: u32 = 64;

/// How a thing is cut by the water: it is not in it; it goes in from before it, seen on the eye's side of it alone; it is behind the gate, and nothing
/// of it comes out of the water's face. One rule for whatever crosses it: whose program asks `cutAway_` with its own is cut so.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cut {
    #[default]
    None,
    Through,
    Behind,
}

/// What its programs are told (`through.wgsl`, `Through`), in the gate's own frame, m.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Block {
    /// 1 where the eye is past the water; how much the place is all it sees; how far its streaks have drifted; 1 where the water is open.
    pub eye: [f32; 4],
    /// How high the water's middle is, its radius; how the person is cut.
    pub ring: [f32; 4],
    /// The outline left: how much of its time is gone.
    pub left: [f32; 4],
    /// Its limbs, each a line in the water, and how thick each is.
    pub limbs: [[f32; 4]; LIMBS],
    pub thick: [f32; LIMBS],
}
pub const LIMBS: usize = 16;

/// What of it the frame draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// The place, or the water paling before it.
    pub place: bool,
    /// The outline.
    pub outline: bool,
    /// The place is all the eye sees: nothing of the world is drawn.
    pub alone: bool,
    /// The eye is past the water: no sun in it.
    pub within: bool,
}
impl Shown {
    /// Whether a program of the frame has anything to draw.
    pub(crate) fn draws(&self, base: &str) -> bool {
        match base {
            "beyond" => self.place,
            "beyondHim" => self.place && self.within,
            "imprint" => self.outline,
            "rays" | "raysLight" | "shafts" => !self.within,
            "person" | "smooth" | "smoothLight" | "tone" | "keep" | "show" => true,
            _ => !self.alone,
        }
    }
}

impl crate::scene::Scene {
    /// This frame: what is told, what of it is drawn. After the frame's own numbers are (`told`): the sun's light in the eye is put out by it.
    pub fn through_told(&mut self, queue: &wgpu::Queue, told: &Block, shown: Shown) {
        // (Nothing to do with the gate's water, nor a frame ago: told already.)
        let nothing = *told == Block::default() && shown == Shown::default();
        if nothing && self.through == shown && !self.aside.through {
            return;
        }
        self.aside.through = !nothing;
        self.through = shown;
        if let Some(b) = self.data.buffers.get(BLOCK) {
            queue.write_buffer(b, 0, bytemuck::bytes_of(told));
        }
        if let Some(b) = self.data.buffers.get("shafts").filter(|_| shown.within) {
            crate::shafts::none_laid(queue, b);
        }
    }
}
