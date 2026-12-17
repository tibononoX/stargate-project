//! Play in 3D's drawing, given a device and a picture to draw into: no window, no files, no clock of its own, so that the same code goes into a page as
//! WebAssembly. The trial of docs/WEBGPU_PLAN.md (phase 0): the land from 700 m up and the sky behind it, from what today's game gives its card for a view.

pub mod camera;
pub mod land;
pub mod set;
pub mod tiles;
pub mod times;
pub mod view;

/// Where what is drawn with comes from: a shader's text or a view's numbers, by name. The program reads them from the disk; a page would fetch them first.
pub trait Files {
    fn read(&self, name: &str) -> Result<Vec<u8>, String>;
    fn text(&self, name: &str) -> Result<String, String> {
        String::from_utf8(self.read(name)?).map_err(|e| format!("{name}: {e}"))
    }
}

/// What the card must be able to do. All of it is in WebGPU too, the first as `float32-filterable`; the timer is asked for only where there is one.
pub const NEEDS: wgpu::Features = wgpu::Features::FLOAT32_FILTERABLE;
/// What it makes use of where there is some: the card's timer; `subgroups`, for the land's colours by tiles.
pub const USES: wgpu::Features = wgpu::Features::TIMESTAMP_QUERY.union(wgpu::Features::SUBGROUP);

/// Its limits: WebGPU's own for every card, but for two, which a page may ask for too where the card has them: how much a pixel of the land's buffer holds
/// (68 bytes; WebGPU promises 32, desktop cards have 128), and how many tiles of the map lie in one texture (640; it promises 256, they have 2,048).
pub fn limits(has: &wgpu::Limits) -> wgpu::Limits {
    wgpu::Limits {
        max_texture_array_layers: 2048.min(has.max_texture_array_layers),
        max_color_attachment_bytes_per_sample: 128.min(has.max_color_attachment_bytes_per_sample),
        ..wgpu::Limits::default()
    }
}
