//! What sways in the wind on the card (docs/plant-maker-plan/21-the-wind.md): how supple each tree of the pool and each kind of the things is, by its
//! place in the trees' list (`trees::LIST`, the things' from `trees::PLANTS_AT` on), read by the corners of what stands (draw/shaders/sway.wgsl).
//! Nothing told: it stays still. What sways says how fast it goes in the picture's fourth channel (draw/shaders/swift.wgsl), which its two programs,
//! the land's and what goes with the jumper may write (`frame::kept_swift`); the smoothing over frames reads it there.
use base::bytemuck;
use crate::writes::Writes;

/// The list, as the shaders name it; its bytes.
pub const LIST: &str = "suppleOf";
pub const BYTES: usize = 16 * crate::trees::MOST;

impl crate::scene::Scene {
    /// How supple a tree of the pool is, or a kind of the things (its number after `trees::PLANTS_AT`): `forms::flora::supple::Supple`.
    pub fn supple_told(&self, queue: &wgpu::Queue, which: usize, supple: [f64; 4]) {
        if let Some(list) = self.data.buffers.get(LIST).filter(|_| which < crate::trees::MOST) {
            queue.put(list, 16 * which as u64, bytemuck::bytes_of(&supple.map(|v| v as f32)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::list::Res;

    /// The list as long as the shaders have it; what is seen by its corners and by its pictures reads it, the sun's maps never; the smoothing reads
    /// back what is told, still what is not.
    #[test]
    fn what_sways_reads_its_list_and_tells_how_fast() {
        let text = include_str!("../shaders/sway.wgsl");
        assert!(text.contains(&format!("var<uniform> {LIST}: array<vec4f, {}>;", crate::trees::MOST)) && BYTES <= 65536);
        let reads = |base: &str| crate::bound::made::PROGRAMS.iter().filter(|p| p.name.split('.').next() == Some(base)).any(|p| p.own.iter().any(|b| b.name == LIST));
        assert!(["trees", "trees_early", "sown", "sown_early", "afar", "sownFar"].iter().all(|b| reads(b)));
        assert!(!["shady", "shadow", "sownShade", "stones", "dots", "blades"].iter().any(|b| reads(b)));
        // (Of the picture's programs, the swaying ones, the land's, the jumper's and who is in it write it.)
        let writes = |base: &str, r: Res| crate::frame::kept_swift(base, &[(r, true)], vec![Some(wgpu::TextureFormat::Rgba8Unorm.into())])[0].as_ref().map(|t| t.write_mask);
        assert!(["colour", "trees", "sown", "ship", "person"].iter().all(|b| writes(b, Res::Colour) == Some(wgpu::ColorWrites::ALL)));
        assert!(["sky", "afar", "stones"].iter().all(|b| writes(b, Res::Colour) == Some(wgpu::ColorWrites::COLOR)));
        assert!(writes("sky", Res::Screen) == Some(wgpu::ColorWrites::ALL), "nothing but the picture");
        // (As swift.wgsl tells and reads it, eight bits: 0 and 255 still; within a fiftieth of the fastest, finer when slow.)
        let told = |v: f32| if v.abs() < 1e-4 { 255.0 } else { (127.0 + 126.0 * v.signum() * (v.abs() / 1.5).min(1.0).sqrt()).round() };
        let of = |k: f32| if (0.5..=253.5).contains(&k) { (k - 127.0) / 126.0 * ((k - 127.0) / 126.0).abs() * 1.5 } else { 0.0 };
        assert!(of(0.0) == 0.0 && of(255.0) == 0.0 && of(told(0.0)) == 0.0);
        for v in [-1.5f32, -0.4, -0.05, -0.002, 0.003, 0.02, 0.1, 0.7, 1.5] {
            assert!((1.0..=253.0).contains(&told(v)) && (of(told(v)) - v).abs() < 0.002 + 0.02 * v.abs(), "{v}: {}", of(told(v)));
        }
    }
}
