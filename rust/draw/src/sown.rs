//! The things of a world's own kinds on the card (the plant maker's, docs/plant-maker-plan/08: its low cacti, its mushrooms, its bushes, its small plants): kinds 43 to 63 of a
//! thing's word, after today's, and today's that a maker has taken over (`ours`), drawn by programs of their own (`sown`, `sownFar`, `sownShade`, draw/shaders/sown): their models as the things' are
//! (`Things`, by `Drawn::Sown`; a kind of a few forms, each at two levels, as the stones' are: `stones::slot`), their pictures in the things' own, each its kind's layer, those far off by the tile (`Scene::sown_far`); each kind's
//! numbers in a block its world fills (`Kinds`), its year's in the trees' list after today's plants' (`trees::PLANTS_AT` + its kind).
use base::bytemuck;

/// The first of them past today's 43, and how many a thing's kind may be (its six bits).
pub const AT: usize = 43;
pub const MANY: usize = 64;
/// Today's kinds a maker of the world's own has taken over: its bushes (`world::numbers::bushes`), its mushroom (the world's
/// first, `world::numbers::fungi`), its small plants (`world::numbers::herbs`), what is left on its ground
/// (`world::numbers::remains`: stumps, driftwood, uprooted and termites' mounds): all of them.
pub const TAKEN: [usize; 33] = [0, 9, 10, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42];
/// Whether a thing's kind is one of its world's own, drawn by these programs, or one of today's.
pub fn ours(kind: usize) -> bool {
    kind >= AT || TAKEN.contains(&kind)
}
/// The block, as the shaders name it.
pub const BLOCK: &str = "sownKinds";

/// Each kind's numbers (draw/shaders/sown/kinds.wgsl): its ball for a model a metre high (its middle over its foot, how far round), none for a kind
/// its world has not; what its model is drawn times, how it is turned (`TURNED`), by how much it strays from that (radians, one standard
/// deviation); how many of it
/// stand all year where there is no winter (none: every one, always); how many pixels wide its model is still drawn, as which of today's kinds the snow and the cold hide it; its look far off now, the north's then the south's (its colour, how many stand
/// now where there is one). By its kind. Then the way the wind always blows to where the eye is, on the chart (x and z, a unit long; nothing: none).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Kinds {
    pub balls: [[f32; 4]; MANY],
    pub own: [[f32; 4]; MANY],
    pub ways: [[f32; 4]; MANY],
    pub looks: [[f32; 4]; 2 * MANY],
    pub lee: [f32; 4],
}
/// What one's middle level adds to the kind it is told by, and one the wind has shaped, turned to its lee.
pub const MIDDLE: f32 = 64.0;
pub const BLOWN: f32 = 128.0;
/// Between so many pixels across, the whole model of a kind that has levels gives way to its middle one (draw/shaders/sown/kinds.wgsl `sownShown`).
pub const LEVELS: [f64; 2] = [120.0, 150.0];
/// How a kind is turned: any way; its tip to the sun's side (a barrel); its faces east and west (a prickly pear).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turned {
    Any = 0,
    ToTheSun = 1,
    EastWest = 2,
}

impl crate::scene::Scene {
    /// Its world's own kinds' numbers told: from now on what their programs read.
    pub fn sown_told(&self, queue: &wgpu::Queue, kinds: &Kinds) {
        if let Some(b) = self.data.buffers.get(BLOCK) {
            queue.write_buffer(b, 0, bytemuck::bytes_of(kinds));
        }
    }
    /// A kind's own numbers in the trees' list (its bark, its crown, its year now), where today's plants' are.
    pub fn sown_year_told(&self, queue: &wgpu::Queue, kind: usize, numbers: &crate::bound::made::Tree) {
        if kind < MANY {
            self.tree_told(queue, crate::trees::PLANTS_AT + kind, numbers);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The block as the shaders have it: as many kinds, its four arrays in this order; their numbers within the trees' list.
    #[test]
    fn the_block_is_the_shaders() {
        const { assert!(MANY == 64 && crate::trees::PLANTS_AT + MANY <= crate::trees::MOST) };
        let text = include_str!("../shaders/sown/kinds.wgsl");
        assert!(text.contains(&format!("struct SownKinds {{ balls: array<vec4f, {MANY}>, own: array<vec4f, {MANY}>, ways: array<vec4f, {MANY}>, looks: array<vec4f, {}>, lee: vec4f }}", 2 * MANY)));
        assert!(text.contains(&format!("clamp(({:.1} - px) / {:.1}, 0.0, 1.0)", LEVELS[1], LEVELS[1] - LEVELS[0])));
        assert!(MIDDLE as usize == MANY && BLOWN as usize == 2 * MANY);
        assert!(text.contains(&format!("var<uniform> {BLOCK}: SownKinds;")));
        assert!(text.contains(&format!("clamp(kind, 0, {})", MANY - 1)));
        assert_eq!(size_of::<Kinds>(), 16 * (5 * MANY + 1));
    }

    /// Their programs are drawn as today's plants and specks are, from the same corners and lists, each drawing only its own (`Drawn`); each binds
    /// their block, and the far one their pictures, after today's.
    #[test]
    fn its_programs_are_today_s_plants_and_specks() {
        use crate::strewn::Drawn;
        for (ours, today, by) in [("sown", "plant", Drawn::Sown), ("sown_early", "plant", Drawn::Sown), ("sownShade", "plantshade", Drawn::Sown), ("sownFar", "specks", Drawn::Things)] {
            assert_eq!(format!("{:?}", crate::laid::of(ours)), format!("{:?}", crate::laid::of(today)), "{ours}");
            assert_eq!(Drawn::of(ours), by, "{ours}");
            let program = crate::bound::made::PROGRAMS.iter().find(|p| p.name.split('.').next() == Some(ours)).unwrap_or_else(|| panic!("{ours}: no program"));
            assert!(program.own.iter().any(|b| b.name == BLOCK), "{ours}: its block");
        }
        assert_eq!((Drawn::of("plant"), Drawn::of("plantshade"), Drawn::of("things"), Drawn::of("rockshade")), (Drawn::Plants, Drawn::Plants, Drawn::Things, Drawn::Things));
        let far = crate::bound::made::PROGRAMS.iter().find(|p| p.name.starts_with("sownFar")).map(|p| p.own).unwrap_or_default();
        assert!(crate::specks::NAMES.iter().all(|n| far.iter().any(|b| b.name == *n)), "the things' pictures");
    }
}
