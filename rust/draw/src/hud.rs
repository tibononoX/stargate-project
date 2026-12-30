//! The jumper's HUD on the card (rust/docs/systems/the-jumpers-hud.md): the marks desk laid out this frame, each a line, a letter off the letters'
//! picture, a filled triangle or the hologram's picture (`holo.rs`), drawn by a pass of its own onto the view once all else is (`pass/hud.wgsl`): on the
//! pane's plane at its depth, so that what is nearer than the glass hides it, and cut where the glass ends.
use base::bytemuck::{self, Pod, Zeroable};
use wgpu::util::DeviceExt;

/// Its block, its marks, the glass's outline, its letters' picture, as the shaders name them.
pub const BLOCK: &str = "hud";
pub const MARKS: &str = "hudMarks";
pub const GLASS: &str = "hudGlass";
pub const LETTERS: &str = "u_hudLetters";
/// The block of what its pass lays first: the line round what one can use.
pub(crate) use crate::outlined::BLOCK as OUTLINED;
/// So many marks at the most; so many corners of the glass's outline.
pub const MOST: usize = 8192;
pub const CORNERS: usize = 128;

/// What its pass is told each frame (`hud.wgsl`): the window, px; a pixel's way from the eye a pixel off the middle (one over the focal length); how
/// bright it all is; how many marks, how many corners the glass's outline has; how many times as dark a display's pane is over land; the pane's plane in the eye's frame (right, up, ahead; m): where its
/// reckoning begins, its way across and up it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Block {
    pub window: [f32; 2],
    pub per_px: f32,
    pub bright: f32,
    pub marks: u32,
    pub outline: u32,
    pub over_land: f32,
    /// The first of the marks that stand on the second plane (`stands`): those of a HUD that is a sheet of light in the cockpit; past them all: none.
    pub split: u32,
    pub origin: [f32; 4],
    pub across: [f32; 4],
    pub up: [f32; 4],
    pub star: [f32; 4],
    /// That plane: where it begins, its ways across and up.
    pub stands: [[f32; 4]; 3],
    /// The eye's way to a place of the window its marks are laid on, so many px to the right of its middle and over it: columns. That window is the eye's own; or, for a HUD fixed to a
    /// glass, that of an eye at rest before it, each place of it put where the glass is truly seen (desk/src/hud_lens.rs, `Still`).
    pub laid: [[f32; 4]; 3],
}

/// A mark, four times four numbers (`hud.wgsl`). A line: its ends (px from the window's top left), then its half width, its dark edge's width, its glow's,
/// and whether its ends are soft (1) or meet the next line's (0); a letter: its box (corner and size, px), then its corner in the letters' picture; a
/// triangle: two corners, then the third; the hologram's picture: its top left and top right, then its bottom left and how far into the picture its far
/// corner is (0 to 1 across and down); a pane's piece: its top left and top right, then its bottom left and the whole pane's left and right. Then its
/// colour, premultiplied; then its kind (0 a line, 1 a letter, 2 a triangle, 3 the hologram's picture, 4 a pane, 5 a pane darker over land), how dark its
/// edge is, and a line's way square to it at each end (radians: its corners' mitre, where it meets the next); a pane's soft edge (px), how far under the
/// pane's top it begins and how far under that the pane ends (px). A corner of the solids' picture (kind 6: `solids.rs`): its top left and top right on
/// the window, its bottom left and how far into the picture its far corner is, its colour's fourth number, how strong; its near corner in that picture
/// in its kind's last two numbers.
/// A piece that fades across (kind 7): its first corner and the one across from it, those under them, its colour, how strong at its first side and at the
/// other. A ring (kind 8): its middle, its radius and half its line's width (px), its soft edge and its glow, from which angle to which it goes (round
/// from the right, down first), its colour, how strong its light is and how filled it is. A letter made at another size (kind 9): its box on the window,
/// its box in the letters' picture. A leaning pane's piece (kind 10): its four corners, the whole pane's left and right and how dark it is, then as a
/// pane's. The light a display throws on the cabin (kind 11), never on the view: its middle, how far across and up (px), its colour. A piece of a ship's picture
/// from above (kind 15: `cutaway.rs`): its four corners, its colour's fourth number, how strong; which piece, sixteen a row, and how much of it each is. A box with rounded corners
/// (kind 16): its middle and the way from there to the middle of one side, half its other way, its corners' radius, half its line's width, its glow (px), how strong its light is, how filled it is.
pub type Mark = [[f32; 4]; 4];

#[derive(Default)]
pub struct Hud {
    count: u32,
}
impl Hud {
    pub(crate) fn draw(&self, p: &mut wgpu::RenderPass<'_>) {
        if self.count > 0 {
            p.draw(0..4, 0..self.count);
        }
    }
    pub(crate) fn drawn(&self) -> bool {
        self.count > 0
    }
}

/// What the small pictures it lays are drawn into, each by its program: a ship's from above; how each of them, the hologram's and the displays' solids' too, meets its depth.
pub fn pictured(base: &str) -> Option<wgpu::TextureFormat> {
    crate::cutaway::target(base)
}
pub fn pictured_depth(base: &str) -> Option<wgpu::DepthStencilState> {
    match base {
        "holoflat" | "holocards" | "hologround" | "holoship" => Some(crate::holo::depth()),
        "cutRoom" => crate::cutaway::depth(base),
        _ => crate::solids::is(base).then(|| crate::solids::depth(base)),
    }
}

impl crate::scene::Scene {
    /// Its letters given (two bytes a pixel, `size` px: `ui::letters`), and the glass's outline on its own reckoning (across, up; m), round: its lists made
    /// where they are not, and from then on it draws what it is told. Again on a new card or another view (`hud_has`), or as the letters are made anew.
    pub fn hud_put(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), letters: &[u8], size: [u32; 2], outline: &[[f32; 2]]) -> Result<(), String> {
        for (name, bytes, usage) in [
            (BLOCK, size_of::<Block>(), wgpu::BufferUsages::UNIFORM),
            (MARKS, MOST * size_of::<Mark>(), wgpu::BufferUsages::STORAGE),
            (GLASS, CORNERS * 8, wgpu::BufferUsages::STORAGE),
        ] {
            if !self.data.buffers.contains_key(name) {
                let d = wgpu::BufferDescriptor { label: Some(name), size: bytes as u64, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false };
                self.data.buffers.insert(name.into(), device.create_buffer(&d));
            }
        }
        let extent = wgpu::Extent3d { width: size[0].max(1), height: size[1].max(1), depth_or_array_layers: 1 };
        let d = wgpu::TextureDescriptor {
            label: Some(LETTERS),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rg8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        };
        let mut whole = letters.to_vec();
        whole.resize((extent.width * extent.height * 2) as usize, 0);
        let t = device.create_texture_with_data(queue, &d, wgpu::util::TextureDataOrder::LayerMajor, &whole);
        self.data.pictures.insert(LETTERS.into(), t.create_view(&Default::default()));
        let mut corners = [[0f32; 2]; CORNERS];
        let n = outline.len().min(CORNERS);
        corners[..n].copy_from_slice(&outline[..n]);
        if let Some(b) = self.data.buffers.get(GLASS) {
            queue.write_buffer(b, 0, bytemuck::cast_slice(&corners));
        }
        // (Its hologram's picture, small till it is first drawn: its pass reads one.)
        let size = self.holo_size();
        self.holo_made(device, if size == [0, 0] { [64, 64] } else { size });
        let size = self.solids_size();
        self.solids_made(device, if size == [0, 0] { [64, 64] } else { size });
        let size = self.cutaway_size();
        self.cutaway_made(device, size.unwrap_or(crate::cutaway::NONE));
        self.regroup(device)
    }
    /// Whether its lists and its letters are, on this card and in this view.
    pub fn hud_has(&self) -> bool {
        self.data.buffers.contains_key(MARKS) && self.data.pictures.contains_key(LETTERS)
    }
    /// This frame's: what it is told, its marks (none: nothing of it is drawn).
    pub fn hud_told(&mut self, queue: &wgpu::Queue, block: &Block, marks: &[Mark]) {
        let n = if self.hud_has() { marks.len().min(MOST) } else { 0 };
        self.hud.count = n as u32;
        if n == 0 {
            return;
        }
        if let Some(b) = self.data.buffers.get(BLOCK) {
            queue.write_buffer(b, 0, bytemuck::bytes_of(&Block { marks: n as u32, ..*block }));
        }
        if let Some(b) = self.data.buffers.get(MARKS) {
            queue.write_buffer(b, 0, bytemuck::cast_slice(&marks[..n]));
        }
    }
}
