//! The map's squares on the card, as the shaders read them: a picture of their cells (`u_tiles`), and which of its layers holds the square of a place
//! (`u_where`). Its land has those round its eye (`ground.rs`); the land baked for afar those it is baked from (`afar.rs`).
use base::bytemuck;
use world::tiles::{KINDS, LEVELS, SIDE, TILE, TileKey, TileNumbers, level_size};

/// Squares held of a world.
pub const SQUARES: usize = 128;
/// Squares along a face's side at the finest level: a row of `u_where`.
const ACROSS: usize = level_size(LEVELS) as usize / TILE as usize;

pub struct OnCard {
    shown: Vec<Option<TileKey>>,
    places: Vec<u32>,
    tiles: wgpu::Texture,
    pub(crate) places_there: wgpu::Buffer,
}
impl OnCard {
    pub fn new(device: &wgpu::Device) -> OnCard {
        let tiles = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("squares"),
            size: wgpu::Extent3d { width: SIDE as u32, height: SIDE as u32, depth_or_array_layers: (KINDS * SQUARES) as u32 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let places = vec![0u32; (6 * LEVELS as usize * ACROSS * ACROSS).div_ceil(4)];
        let places_there = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("u_where"),
            size: 4 * places.len() as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        OnCard { shown: vec![None; SQUARES], places, tiles, places_there }
    }
    /// Whether that one is there.
    pub(crate) fn has(&self, k: TileKey) -> bool {
        self.shown.contains(&Some(k))
    }
    /// Its cells' picture, as the shaders bind it.
    pub(crate) fn view(&self) -> wgpu::TextureView {
        self.tiles.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() })
    }
    /// Those held now, each with its slot: those that came put on the card, no more than `most` of them (the others the next times), those that went
    /// forgotten. Whether all of them are there.
    pub fn hold<'a>(&mut self, queue: &crate::writes::Queue, now: impl Iterator<Item = (usize, TileKey, &'a TileNumbers)>, mut most: usize) -> bool {
        let mut whole = true;
        let mut come: [Option<(TileKey, &TileNumbers)>; SQUARES] = [None; SQUARES];
        for (slot, key, tile) in now {
            come[slot] = Some((key, tile));
        }
        for (slot, new) in come.into_iter().enumerate() {
            let was = self.shown[slot];
            if was == new.map(|n| n.0) {
                continue;
            }
            if let Some(k) = was {
                self.tell(queue, k, 0);
                self.shown[slot] = None;
            }
            if new.is_some() && most == 0 {
                whole = false;
                continue;
            }
            most -= usize::from(new.is_some());
            if let Some((k, t)) = new {
                for (kind, numbers) in t.kinds().enumerate() {
                    self.layer(queue, (kind * SQUARES + slot) as u32, numbers);
                }
                self.tell(queue, k, slot as u32 + 1);
            }
            self.shown[slot] = new.map(|n| n.0);
        }
        whole
    }
    fn layer(&self, queue: &crate::writes::Queue, z: u32, numbers: &[f32]) {
        let side = SIDE as u32;
        queue.lay(
            wgpu::TexelCopyTextureInfo { texture: &self.tiles, mip_level: 0, origin: wgpu::Origin3d { x: 0, y: 0, z }, aspect: wgpu::TextureAspect::All },
            bytemuck::cast_slice(numbers),
            wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
        );
    }
    /// Which slot the square of a place has, counted from 1: a byte a place.
    fn tell(&mut self, queue: &crate::writes::Queue, k: TileKey, slot: u32) {
        let at = (((k.level as usize - 1) * 6 + k.face as usize) * ACROSS + k.j as usize) * ACROSS + k.i as usize;
        let (word, by) = (&mut self.places[at / 4], 8 * (at % 4));
        // (Another may have come to that place already, in another slot.)
        *word = (*word & !(255 << by)) | (slot << by);
        queue.put(&self.places_there, at as u64 / 4 * 4, bytemuck::bytes_of(word));
    }
}
