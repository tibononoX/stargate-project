//! The waves the gate's water throws on what it lights, out of focus (`world/rules/falls/lamps.wgsl`, `shimmer`): a small picture made once, that goes on past
//! its sides. Two sizes of wave, each a sum of ripples running every way: a colour holds them at one moment, the next a quarter of a swing later, so
//! that the shader has them at any moment, running, by one look at it.
use std::f64::consts::TAU;

use wgpu::util::DeviceExt;

pub const NAME: &str = "u_gateWaves";
/// Its side, px.
pub const SIDE: u32 = 64;
/// Each size's ripples: how many, how many of them go in the picture's side at the least and at the most; how strong they are in it, as a mean.
const SIZES: [(u32, f64, f64); 2] = [(14, 3.0, 5.5), (22, 7.0, 11.0)];
const STRONG: f64 = 0.4;

/// Its bytes, four a pixel: the broad ones now and a quarter later, the fine ones so; 128: none.
pub fn made() -> Vec<u8> {
    let mut out = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for k in 0..SIDE * SIDE {
        let at = [f64::from(k % SIDE), f64::from(k / SIDE)].map(|v| (v + 0.5) / f64::from(SIDE));
        for (many, least, most) in SIZES {
            let (mut now, mut later) = (0.0, 0.0);
            for i in 0..many {
                let n = f64::from(i);
                // (Whole numbers of them each way, or it would show its sides; no two alike.)
                let (turn, long) = (n * 2.399_96, least + (most - least) * (n * 0.618_034).fract());
                let (sin, cos) = (TAU * ((turn.cos() * long).round() * at[0] + (turn.sin() * long).round() * at[1]) + n * n * 1.7 + most).sin_cos();
                now += cos;
                later += sin;
            }
            let k = STRONG / f64::from(many).sqrt() * std::f64::consts::SQRT_2;
            out.extend([now, later].map(|v| (127.5 + 127.5 * (v * k).clamp(-1.0, 1.0)).round() as u8));
        }
    }
    out
}

/// It, on the card.
pub(crate) fn picture(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
    let d = wgpu::TextureDescriptor {
        label: Some(NAME),
        size: wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    };
    device.create_texture_with_data(queue, &d, wgpu::util::TextureDataOrder::MipMajor, &made()).create_view(&Default::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_waves_run_and_dim_nothing_as_a_mean() {
        let bytes = made();
        let of = |c: usize| bytes.chunks_exact(4).map(move |p| f64::from(p[c]) / 127.5 - 1.0);
        for c in 0..4 {
            let many = f64::from(SIDE * SIDE);
            let (mean, strong) = (of(c).sum::<f64>() / many, (of(c).map(|v| v * v).sum::<f64>() / many).sqrt());
            assert!(mean.abs() < 0.02, "colour {c} lightens or dims all: {mean}");
            assert!((strong - STRONG).abs() < 0.06, "colour {c}: {strong}");
        }
        // (No seam: from its last row to its first as from any row to the next.)
        let row = |y: u32| of(2).skip((y * SIDE) as usize).take(SIDE as usize).collect::<Vec<_>>();
        let step = |a: u32, b: u32| row(a).iter().zip(row(b)).map(|(a, b)| (a - b).abs()).sum::<f64>() / f64::from(SIDE);
        let most = (1..SIDE).map(|y| step(y - 1, y)).fold(0.0, f64::max);
        assert!(step(SIDE - 1, 0) <= most * 1.05);
    }
}
