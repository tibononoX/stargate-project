//! What each far tree seen as a dot is told: worked out once a tree, a point of a picture of its own (`pass/dotted.wgsl`), then read by its square's four corners
//! (`pass/dots_corners.wgsl`). Each corner worked all of it out anew before, its light and eight steps of its air: 2 to 4 ms of a frame seen from the air.
use crate::trees::Trees;

/// So many trees at the most, a point each: by rows so wide. Some 740,000 are told from 500 m over a jungle, those at two levels of groups twice.
const WIDE: u32 = 1024;
const HIGH: u32 = 1024;
pub(crate) const ROOM: u32 = WIDE * HIGH;
pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Uint;
/// Its layers, four numbers each: where it is on the screen and how wide; its picture; its light; the rest of it.
pub(crate) const LAYERS: u32 = 4;
pub(crate) const NAME: &str = "u_dotted";

/// The picture as it is read, and each of its layers as it is drawn into.
#[derive(Clone)]
pub(crate) struct Dotted {
    pub whole: wgpu::TextureView,
    pub layers: [wgpu::TextureView; LAYERS as usize],
}
impl Dotted {
    /// 64 MB, where a world's trees have their pictures; else a point, till they have (`room`).
    pub fn new(device: &wgpu::Device, room: bool) -> Dotted {
        let (width, height) = if room { (WIDE, HIGH) } else { (1, 1) };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(NAME),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: LAYERS },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let of = |dimension, base_array_layer, many| {
            texture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(dimension), base_array_layer, array_layer_count: Some(many), ..Default::default() })
        };
        Dotted { whole: of(wgpu::TextureViewDimension::D2Array, 0, LAYERS), layers: core::array::from_fn(|k| of(wgpu::TextureViewDimension::D2, k as u32, 1)) }
    }
}

/// A tile's trees told together, or its upper levels (`copy` 1): how many, their points from `from` on.
struct Lot {
    key: u64,
    many: u32,
    from: u32,
    copy: u32,
}
/// Every tile's trees first, then the upper level of those on their way from one level of groups to the next, of the tiles alone that may hold some: as they
/// are drawn. What there is no room for is left out, the last ones.
fn lots(shown: &[(u64, u32, bool)]) -> impl Iterator<Item = Lot> + '_ {
    let mut from = 0;
    (0..2).flat_map(move |copy| shown.iter().filter(move |s| copy == 0 || s.2).map(move |s| (s.0, s.1, copy))).filter_map(move |(key, many, copy)| {
        let many = many.min(ROOM - from);
        let lot = Lot { key, many, from, copy };
        from += many;
        (many > 0).then_some(lot)
    })
}
impl Trees {
    /// How many points are told this frame.
    pub(crate) fn told(&self) -> u32 {
        lots(&self.shown).last().map_or(0, |l| l.from + l.many)
    }
    /// Each tile's trees, a point each: where they begin and which level is asked is the draw's own number of its corner.
    pub(crate) fn tell_dots(&self, p: &mut wgpu::RenderPass<'_>) {
        for l in lots(&self.shown) {
            if self.tiled(p, l.key).is_some() {
                let corner = 2 * l.from + l.copy;
                p.draw(corner..corner + 1, 0..l.many);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No two are told to one point; what may not be at two levels is told once; none past the picture.
    #[test]
    fn each_has_a_point_of_its_own() {
        let shown = [(1, 5, true), (2, 0, true), (3, 7, false), (4, 2, true)];
        let all: Vec<_> = lots(&shown).map(|l| (l.key, l.many, l.from, l.copy)).collect();
        assert_eq!(all, [(1, 5, 0, 0), (3, 7, 5, 0), (4, 2, 12, 0), (1, 5, 14, 1), (4, 2, 19, 1)]);
        let many = [(1, ROOM - 3, true), (2, 9, false)];
        assert_eq!(lots(&many).map(|l| (l.many, l.from)).collect::<Vec<_>>(), [(ROOM - 3, 0), (3, ROOM - 3)]);
    }

    /// The shaders have its rows as wide and as many.
    #[test]
    fn its_rows_are_the_shaders() {
        let text = include_str!("../shaders/dots.wgsl");
        assert!(text.contains(&format!("const DOTTED_ = vec2u({WIDE}u, {HIGH}u);")), "dots.wgsl");
    }
}
