//! A world's own stones on the card (the plant maker's slice 5, docs/plant-maker-plan/06-stones.md): drawn by programs of their own (`stones`,
//! `stoneFar`, `stoneShade`, their pictures painted by `stonePainter`; draw/shaders/stones). A kind is a few forms, each at three levels, each of these a
//! model among the things' (`slot`, past every kind's own); their pictures are in the things' own, a layer a kind; each kind's numbers in a block its
//! world fills (`Kinds`).
use base::bytemuck;
use crate::writes::Writes;

/// The block, as the shaders name it; how many rows a kind has in it.
pub const BLOCK: &str = "stoneKinds";
pub const ROWS: usize = 8;
/// A kind's forms at the most (`forms::rocks::kinds::FORMS_MOST`: desk's `stones` holds the two alike).
pub const FORMS: usize = 6;
/// Its models' levels: whole; folded, its outline kept; in a few faces, for the sun's far map alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Full = 0,
    Middle = 1,
    Rough = 2,
}

/// Each kind's numbers by its thing's number, `ROWS` rows a kind as draw/shaders/stones/kinds.wgsl has them.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Kinds {
    pub rows: [[f32; 4]; ROWS * crate::sown::MANY],
}

/// Where a form's model at a level is kept among the things' (`strewn::Things`): past every kind's own.
pub const fn slot(kind: usize, form: usize, level: Level) -> usize {
    crate::sown::MANY + (kind * FORMS + form) * 3 + level as usize
}

impl crate::scene::Scene {
    /// Its world's stones' numbers told: from now on what their programs read.
    pub fn stones_told(&self, queue: &wgpu::Queue, kinds: &Kinds) {
        if let Some(b) = self.data.buffers.get(BLOCK) {
            queue.put(b, 0, bytemuck::bytes_of(kinds));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The block as the shaders have it; no two models in one place, none in a kind's own.
    #[test]
    fn the_block_is_the_shaders_and_each_model_has_its_place() {
        let text = include_str!("../shaders/stones/kinds.wgsl");
        assert!(text.contains(&format!("struct StoneKinds {{ rows: array<vec4f, {}> }}", ROWS * crate::sown::MANY)));
        assert!(text.contains(&format!("var<uniform> {BLOCK}: StoneKinds;")) && text.contains(&format!("rows[{ROWS} * clamp(kind, 0, {}) + k]", crate::sown::MANY - 1)));
        let mut all: Vec<usize> = (0..crate::sown::MANY).flat_map(|k| (0..FORMS).flat_map(move |f| [Level::Full, Level::Middle, Level::Rough].map(|l| slot(k, f, l)))).collect();
        all.sort_unstable();
        assert!(all[0] == crate::sown::MANY && all.windows(2).all(|w| w[1] == w[0] + 1));
    }

    /// Their programs read the corners and the lists the things' do; each binds their block, and the far one the things' pictures.
    #[test]
    fn its_programs_read_as_the_things_do() {
        use crate::strewn::Drawn;
        for (ours, by) in [("stones", Drawn::Stones), ("stoneShade", Drawn::Stones), ("stonePainter", Drawn::Sown), ("stoneFar", Drawn::Sown)] {
            // (Those made with no list, the pictures' and the far ones, are drawn by no kind's model.)
            assert_eq!(Drawn::of(ours), by, "{ours}");
            let program = crate::bound::made::PROGRAMS.iter().find(|p| p.name.split('.').next() == Some(ours)).unwrap_or_else(|| panic!("{ours}: no program"));
            assert!(program.own.iter().any(|b| b.name == BLOCK), "{ours}: its block");
        }
        let far = crate::bound::made::PROGRAMS.iter().find(|p| p.name.starts_with("stoneFar")).map(|p| p.own).unwrap_or_default();
        assert!(crate::specks::NAMES.iter().all(|n| far.iter().any(|b| b.name == *n)), "the things' pictures");
    }
}
