//! Through a gate's water, on the card (`through.wgsl`): what is told of an eye near it or past it, of whoever is in it, of the outline left in it. Past it
//! the eye sees the place behind it in the world's stead (`pass/beyond.wgsl`), and nothing of that world is drawn once none of it shows.
use base::bytemuck::{self, Pod, Zeroable};
use crate::writes::Writes;

pub const BLOCK: &str = "thr";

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
    /// How high the water's middle is, its radius; how the person is cut; how the ship one is in is.
    pub ring: [f32; 4],
    /// The outline left: how much of its time is gone (1: none left).
    pub left: [f32; 4],
    /// Its limbs, each a line in the water, and how thick each is.
    pub limbs: [[f32; 4]; LIMBS],
    pub thick: [f32; LIMBS],
    /// The water stirred by what is in it: how much; since when, s; how near one's own eyes it is seen from, 0 to 1; how wide the water is, from its middle, m.
    pub stir: [f32; 4],
    /// Each limb's cut in the water, a line and how thick, and how much it stirs it.
    pub across: [[f32; 4]; LIMBS],
    pub wide: [f32; LIMBS],
    pub strong: [f32; LIMBS],
    /// How high the ground is along the water, evenly from its left edge to its right, m: its foot goes into it (`pass/sheet.wgsl`).
    pub ground: [f32; GROUND],
    pub look: Look,
}
pub const GROUND: usize = 16;
pub const LIMBS: usize = 16;

/// How the place looks, as numbers told to its program, none in its text: colours as the screen shows them, 0 to 1.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Look {
    pub pale: [f32; 3],
    /// How much its streaks deepen it.
    pub deepens: f32,
    pub streak: [f32; 3],
    /// How much its light brightens it.
    pub brightens: f32,
    pub bright: [f32; 3],
    /// How much of the place lies over whoever is in it.
    pub over_him: f32,
    /// The water's back.
    pub back: [f32; 3],
    /// How bright the water is seen from its edge.
    pub edge: f32,
}
/// The place's (the owner's first clip, 2026-12-25, measured there: docs/wormhole-plan/in-and-out.md).
pub const LOOK: Look =
    Look { pale: [0.745, 0.925, 0.969], deepens: 0.62, streak: [0.50, 0.80, 0.915], brightens: 0.55, bright: [0.90, 0.985, 0.998], over_him: 0.66, back: [0.83, 0.955, 0.985], edge: 1.0 };

/// What of it the frame draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// The place, or the water paling before it.
    pub place: bool,
    /// The outline left in the water.
    pub outline: bool,
    /// The place is all the eye sees: nothing of the world is drawn.
    pub alone: bool,
    /// The eye is past the water: no sun in it.
    pub within: bool,
    /// One is in a ship that is in the water: it and its HUD are seen all the same.
    pub aboard: bool,
}
impl Shown {
    /// Whether a program of the frame has anything to draw.
    pub(crate) fn draws(&self, base: &str) -> bool {
        match base {
            "beyond" => self.place,
            "beyondHim" => self.place && self.within && !self.aboard,
            "imprint" => self.outline,
            "rays" => !self.within,
            "person" | "smooth" | "tone" | "keep" | "show" => true,
            "ship" | "ship_early" | "shipGlass" | "shipGlow" | "hud" => !self.alone || self.aboard,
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
            queue.put(b, 0, bytemuck::bytes_of(told));
        }
        if let Some(b) = self.data.buffers.get("shafts").filter(|_| shown.within) {
            crate::shafts::none_laid(queue, b);
        }
    }
}
