//! Where each uniform of today's star map programs lies in its block (made by rust/tools/today/mapShaders.mjs: not to be changed by hand).

/// A program's block: its size, bytes; its uniforms, by name: where each begins, its floats (9: a 3 by 3 matrix, by columns of four), how many
/// (a list's each begins a four of floats on).
pub struct Block {
    pub bytes: usize,
    pub rows: &'static [(&'static str, usize, usize, usize)],
}

/// Space: its block's bytes, each uniform's place (bytes) and how many it holds.
pub const SPACE: Block = Block { bytes: 80, rows: &[("u_right", 0, 3, 1), ("u_up", 16, 3, 1), ("u_back", 32, 3, 1), ("u_lens", 48, 4, 1), ("u_band", 64, 3, 1), ("u_show", 76, 1, 1)] };
/// Line: its block's bytes, each uniform's place (bytes) and how many it holds.
pub const LINE: Block = Block { bytes: 32, rows: &[("u_lens", 0, 4, 1), ("u_dpr", 16, 1, 1), ("u_show", 20, 1, 1)] };
/// Star: its block's bytes, each uniform's place (bytes) and how many it holds.
pub const STAR: Block = Block { bytes: 192, rows: &[("u_quad", 0, 4, 1), ("u_lens", 16, 4, 1), ("u_depth", 32, 1, 1), ("u_zero", 36, 1, 1), ("u_px", 40, 1, 1), ("u_detail", 44, 1, 1), ("u_show", 48, 1, 1), ("u_frame", 64, 9, 1), ("u_core", 112, 3, 1), ("u_limb", 128, 3, 1), ("u_glow", 144, 4, 1), ("u_reach", 160, 1, 1), ("u_face", 176, 4, 1)] };
/// Hole: its block's bytes, each uniform's place (bytes) and how many it holds.
pub const HOLE: Block = Block { bytes: 144, rows: &[("u_quad", 0, 4, 1), ("u_lens", 16, 4, 1), ("u_depth", 32, 1, 1), ("u_px", 36, 1, 1), ("u_show", 40, 1, 1), ("u_axis", 48, 3, 1), ("u_hot", 64, 3, 1), ("u_mid", 80, 3, 1), ("u_cool", 96, 3, 1), ("u_disc", 112, 4, 1), ("u_solid", 128, 1, 1)] };
/// World: its block's bytes, each uniform's place (bytes) and how many it holds.
pub const WORLD: Block = Block { bytes: 848, rows: &[("u_quad", 0, 4, 1), ("u_lens", 16, 4, 1), ("u_depth", 32, 1, 1), ("u_zero", 36, 1, 1), ("u_px", 40, 1, 1), ("u_detail", 44, 1, 1), ("u_show", 48, 1, 1), ("u_frame", 64, 9, 1), ("u_sun", 112, 3, 2), ("u_light", 144, 3, 2), ("u_mode", 176, 1, 1), ("u_ground", 192, 3, 1), ("u_second", 208, 3, 1), ("u_sea", 224, 3, 1), ("u_cap", 240, 3, 1), ("u_cloud", 256, 3, 1), ("u_over", 272, 4, 1), ("u_grain", 288, 4, 1), ("u_craters", 304, 1, 1), ("u_air", 320, 4, 1), ("u_bands", 336, 1, 1), ("u_band", 352, 4, 14), ("u_spot", 576, 4, 1), ("u_spotColor", 592, 3, 1), ("u_ringlets", 604, 1, 1), ("u_ringlet", 608, 4, 8), ("u_ringColor", 736, 3, 1), ("u_pole", 752, 3, 1), ("u_shadow", 768, 4, 1), ("u_mapped", 784, 1, 1), ("u_cubed", 788, 1, 1), ("u_solidOnly", 792, 1, 1), ("u_groundFrame", 800, 9, 1)] };
/// Glow: its block's bytes, each uniform's place (bytes) and how many it holds.
pub const GLOW: Block = Block { bytes: 16, rows: &[("u_zero", 0, 1, 1)] };
/// Disc: its block's bytes, each uniform's place (bytes) and how many it holds.
pub const DISC: Block = Block { bytes: 96, rows: &[("u_eye", 0, 3, 1), ("u_right", 16, 3, 1), ("u_up", 32, 3, 1), ("u_back", 48, 3, 1), ("u_lens", 64, 4, 1), ("u_f", 80, 1, 1), ("u_show", 84, 1, 1)] };
