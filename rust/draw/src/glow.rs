//! The glow round what is brighter than the screen can show (docs/rust-plan/15-the-new-light, step L2e; only with the light in the scene's picture): light is
//! scattered in the eye itself, as the sun's is (`shafts.wgsl` `glareFrom_`), so round a lamp, a chevron, lava, a glint alike, by the one law: 10/θ³ + 0.6/θ² of
//! what comes in, θ in degrees, no more nearer than 0.3°. What the screen does show is scattered by the player's own eye: only what it cannot give is spread here.
//! Pictures of it, each half as wide as the one before (Jimenez, "Next Generation Post Processing in Call of Duty: Advanced Warfare", 2014): each spreads it
//! about twice as wide, and is laid as much as the law scatters at that width (`shares`); the smallest over the next, up to the first, which the last pass lays.
//! The suns are left out: their glare is worked out from what they are (`shafts.rs`).
//! In the fourth of each, how bright the view is there: what the range of light is squeezed by (`squeeze.wgsl`).
use crate::bound::{What, made};
use crate::data::Data;
use crate::groups::{Groups, Source};
use crate::programs::{Made, Programs};
use crate::times::Times;

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// How it is laid over the size above: as much as the pass is told.
pub const LAID: wgpu::BlendState = {
    let added = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::Constant, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
    wgpu::BlendState { color: added, alpha: added }
};
const NAME: &str = "u_glow";
const FROM: &str = "u_glowFrom";
/// Its sizes from the second on, for how bright they are, in their fourth (`squeeze.wgsl`), and how many.
const BROAD: (&str, u32) = ("u_broad", 3);
/// How many pictures, the first a quarter as wide as the window.
const SIZES: usize = 6;
const FIRST: u32 = 4;
/// The law, as the sun's glare has it (`shafts.wgsl`): by θ³, by θ², and nearer than which, degrees, it is no more.
const LAW: [f64; 3] = [10.0, 0.6, 0.3];
/// How wide a picture spreads a point once it is laid, in its own points.
const SPREADS: f64 = 1.2;

/// How much of what comes into the eye is scattered within so many degrees.
fn within(d: f64) -> f64 {
    let [by3, by2, least] = LAW;
    let near = (by3 / least.powi(3) + by2 / least.powi(2)) * 0.5 * d.min(least).powi(2);
    let on = if d > least { by3 * (1.0 / least - 1.0 / d) + by2 * (d / least).ln() } else { 0.0 };
    core::f64::consts::TAU * core::f64::consts::PI.powi(2) / 180.0f64.powi(2) * (near + on)
}
/// How much of each picture is laid, the window's pixels so many degrees wide: what the law scatters nearer that picture's own width than its neighbours'.
fn shares(pixel: f64) -> [f64; SIZES] {
    let wide = |k: f64| SPREADS * f64::from(FIRST) * pixel * k.exp2();
    core::array::from_fn(|k| within(wide(k as f64 + 0.5)) - if k > 0 { within(wide(k as f64 - 0.5)) } else { 0.0 })
}

/// How much of the glow is laid, how much the range of light is squeezed: 1, as the eye has it, as the game has it; 0, none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Much {
    pub glow: f64,
    pub squeeze: f64,
}
impl Default for Much {
    fn default() -> Much {
        Much { glow: 1.0, squeeze: 1.0 }
    }
}
impl Much {
    /// The next of what F2 goes through: no glow; its light's range as wide as it is; both as the game has them.
    pub fn turned(self) -> Much {
        let (glow, squeeze) = match (self.glow > 0.0, self.squeeze > 0.0) {
            (true, true) => (0.0, 1.0),
            (false, _) => (1.0, 0.0),
            (true, false) => (1.0, 1.0),
        };
        Much { glow, squeeze }
    }
}

pub struct Glow {
    views: [wgpu::TextureView; SIZES],
    /// Each size's read by what is made of it.
    down: Vec<wgpu::BindGroup>,
    up: Vec<wgpu::BindGroup>,
    /// How much of each is laid (`shares`), as the eye was last told.
    laid: [f64; SIZES],
    pub much: Much,
}
impl Glow {
    /// Its pictures for a window so large, the first given to the last pass.
    pub fn new(device: &wgpu::Device, programs: &Programs, data: &mut Data, much: Much, window: [u32; 2]) -> Result<Glow, String> {
        // (No smaller than what halves so many times.)
        let [width, height] = window.map(|v| v.div_ceil(FIRST).max(1 << (SIZES - 1)));
        let t = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(NAME),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: SIZES as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let views = core::array::from_fn(|k| t.create_view(&wgpu::TextureViewDescriptor { base_mip_level: k as u32, mip_level_count: Some(1), ..Default::default() }));
        data.pictures.insert(NAME.into(), views[0].clone());
        let broad = wgpu::TextureViewDescriptor { base_mip_level: 1, mip_level_count: Some(BROAD.1), ..Default::default() };
        data.pictures.insert(BROAD.0.into(), t.create_view(&broad));
        let read = |name: &'static str| {
            let own = made::PROGRAMS.iter().find(|p| p.name == name).ok_or("no glow")?.own;
            debug_assert!(own.iter().all(|b| b.what != What::Draw));
            let one = |v| Source { data, pictures: None, draws: None, own: None, numbers: &[], but: &[(FROM, v)] }.group(device, name, &programs.own[name], own);
            views.iter().map(one).collect::<Result<Vec<_>, String>>()
        };
        Ok(Glow { down: read("glowDown")?, up: read("glowUp")?, laid: [0.0; SIZES], much, views })
    }
    /// The window seen so (`see`, column after column), so many pixels high: how much of the first picture the last pass lays.
    pub fn told(&mut self, see: &[f32; 16], high: u32) -> f32 {
        let per_rad = 0.5 * [1, 5, 9].map(|k| f64::from(see[k]).powi(2)).iter().sum::<f64>().sqrt();
        self.laid = shares((1.0 / (per_rad * f64::from(high.max(1))).max(1e-9)).to_degrees()).map(|s| s * self.much.glow);
        self.laid[0] as f32
    }
    /// Drawn for this frame, once its edges are smoothed; its passes timed as one. (None till its programs are there: it is then laid as it was begun, dark.)
    pub fn draw(&self, encoder: &mut wgpu::CommandEncoder, programs: &Programs, groups: &Groups, times: Option<&mut Times>) {
        let of = |name| programs.get(name, None).and_then(|m| if let Made::Draws(p) = m { Some(p) } else { None });
        let (Some(from), Some(down), Some(up), Some((own, _))) = (of("glowFrom"), of("glowDown"), of("glowUp"), groups.own.get("glowFrom")) else { return };
        // (No glow: how bright the view is alone, where that is asked.)
        let last = match self.laid[0] > 0.0 {
            true => 2 * (SIZES - 1),
            false if self.much.squeeze > 0.0 => BROAD.1 as usize,
            false => return,
        };
        let full = 2 * (SIZES - 1);
        let marks = times.map(|t| t.several("glow"));
        for k in 0..=last {
            // (Down, each of the one before; then up, each laid over the one before.)
            let (program, group, into, by) = match k {
                0 => (from, own, 0, None),
                k if k < SIZES => (down, &self.down[k - 1], k, None),
                k => (up, &self.up[full + 1 - k], full - k, Some(self.laid[full + 1 - k] / self.laid[full - k])),
            };
            let load = if by.is_some() { wgpu::LoadOp::Load } else { wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT) };
            let colours = [Some(wgpu::RenderPassColorAttachment { view: &self.views[into], depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })];
            let timestamp_writes = marks.as_ref().and_then(|(set, m)| crate::times::one_of(set, *m, [k == 0, k == last]));
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("glow"), color_attachments: &colours, timestamp_writes, ..Default::default() });
            p.set_pipeline(program);
            if let Some(by) = by {
                p.set_blend_constant(wgpu::Color { r: by, g: by, b: by, a: by });
            }
            for (g, group) in groups.shared.iter().chain([group]).enumerate() {
                p.set_bind_group(g as u32, group, &[]);
            }
            p.draw(0..3, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One law for the sun's glare and for this: its numbers are those of `shafts.wgsl`.
    #[test]
    fn the_law_is_the_suns() {
        let text = include_str!("../shaders/shafts.wgsl");
        let [by3, by2, least] = LAW;
        assert!(text.contains(&format!("let off = max({least:?}, far_);")) && text.contains(&format!("light * ({by3:?} / (soft_ * soft_ * soft_) + {by2:?} / (soft_ * soft_))")), "shafts.wgsl's glare has other numbers");
    }
    /// The event horizon and the kawoosh give off their own light: they ask for no sun, no sky and no shade, so no shadow can show on them (the owner, 2026-12-25).
    #[test]
    fn no_shadow_falls_on_the_event_horizon() {
        for (name, text) in [("the pool", include_str!("../shaders/made/pass_sheet.wgsl")), ("the kawoosh", include_str!("../shaders/pass/lay.wgsl"))] {
            let uses = text.lines().find_map(|l| l.strip_prefix("//! uses: ")).expect("what it uses");
            assert!(uses.split(", ").any(|u| u == "glows") && !uses.split(", ").any(|u| u.starts_with("falls")), "{name}: {uses}");
        }
    }
    /// What is laid of all the pictures is what the law scatters, whatever the window; each wider one is laid less a point.
    #[test]
    fn each_width_is_laid_as_the_law_scatters() {
        // (As the brute sum of the law over rings has it.)
        let sum = |d: f64| (0..10_000).map(|k| (k as f64 + 0.5) * d / 1e4).map(|r| (LAW[0] / r.max(LAW[2]).powi(3) + LAW[1] / r.max(LAW[2]).powi(2)) * r * d / 1e4).sum::<f64>() * core::f64::consts::TAU / 180.0f64.powi(2) * core::f64::consts::PI.powi(2);
        for d in [0.1, 0.3, 1.0, 5.0] {
            assert!((within(d) / sum(d) - 1.0).abs() < 1e-3, "{d}: {} for {}", within(d), sum(d));
        }
        for pixel in [0.02, 0.045, 0.1] {
            let s = shares(pixel);
            let all: f64 = s.iter().sum();
            assert!(s.iter().all(|v| *v > 0.0) && (0.06..0.12).contains(&all), "{pixel}: {s:?}, {all}");
            assert!(s.windows(2).all(|w| w[1] / 4.0 < w[0]), "{pixel}: {s:?}");
        }
    }
}
