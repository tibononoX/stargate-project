pub mod afar;
pub mod all_made;
pub mod alone;
pub mod aurora;
mod belt;
pub mod bound;
mod carried;
pub mod cutaway;
pub mod cuts;
pub mod data;
pub mod dhd;
mod dotted;
pub mod dxil;
pub use packet::eye;
mod frame;
pub mod gate;
mod gate_waves;
pub mod given;
pub mod globed;
pub mod horizon;
pub mod holo;
pub mod hud;
pub mod kawoosh;
pub mod grass;
pub mod ground;
mod groups;
mod laid;
pub mod layers;
pub mod glow;
pub mod laps;
pub mod light;
pub mod list;
pub mod looks;
mod making;
pub mod map;
pub mod meadow;
pub mod sprouts;
pub mod opened;
pub mod pages;
pub mod onland;
pub mod outlined;
pub mod paint;
pub mod pictured;
pub mod strewn;
pub mod suns;
pub mod sunseen;
pub mod pressed;
pub mod sway;
pub mod pictures;
pub mod programs;
pub mod specks;
pub mod sped;
pub mod squares;
pub mod rings;
pub mod scene;
pub mod screens;
pub mod shade;
pub mod shafts;
pub mod smooth;
pub mod solids;
pub mod sown;
pub mod stones;
pub mod tables;
pub mod blank;
pub mod caves;
pub mod clouds;
pub mod times;
pub mod moves;
pub mod trees;
pub mod person;
pub mod ship;
pub mod through;
pub mod tracked;
pub mod trip;
mod by_itself;
pub mod ran;
mod waters;
pub mod waves;
pub mod weather_map;
pub mod whole;
pub mod worn;
pub mod writes;

/// What the card must be able to do. All of it is in WebGPU too, as `float32-filterable` and `depth32float-stencil8`.
pub const NEEDS: wgpu::Features = wgpu::Features::FLOAT32_FILTERABLE.union(wgpu::Features::DEPTH32FLOAT_STENCIL8);
/// What is made use of where it is: the card's own clock; its own code, kept (dxil.rs); pixels left out before they are painted, though they write their
/// own depth (`@early_depth_test`: the far trees' pictures), which a card without it paints and leaves out after.
pub const USES: wgpu::Features = wgpu::Features::TIMESTAMP_QUERY.union(wgpu::Features::PASSTHROUGH_SHADERS).union(wgpu::Features::SHADER_EARLY_DEPTH_TEST);

/// WebGPU's own limits, but for two a page may ask for too: what a pixel of the land's buffer holds (68 bytes; 32 are promised, desktop cards have 128), and
/// how many tiles of the map lie in one picture (640; 256 are promised, they have 2,048).
pub fn limits(has: &wgpu::Limits) -> wgpu::Limits {
    wgpu::Limits {
        max_texture_array_layers: 2048.min(has.max_texture_array_layers),
        max_color_attachment_bytes_per_sample: 128.min(has.max_color_attachment_bytes_per_sample),
        // (The near land's colour reads the ground's textures beside all the far land's does, its walls of rock's paint and the sea's waves: 25 pictures, where a page is promised 16.)
        max_sampled_textures_per_shader_stage: 25.min(has.max_sampled_textures_per_shader_stage),
        ..wgpu::Limits::default()
    }
}
