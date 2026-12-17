//! The card: its device, asked for with what the land needs; a view drawn on it without a window, to be timed or read back.

use std::time::Instant;

use draw::Files;
use draw::land::{Land, Making};
use draw::times::Times;

use crate::files::dxc;

#[derive(Clone, Default)]
pub struct Asked {
    pub vulkan: bool,
    pub fxc: bool,
    pub unchecked: bool,
    pub tiles: draw::land::By,
    pub salt: Option<u32>,
    pub one_by_one: bool,
}

pub struct Card {
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub name: String,
}

/// Each pass's time over some frames, and the frames' own.
pub struct Timed {
    pub passes: Vec<(&'static str, Vec<f64>)>,
    pub frames: f64,
}

fn median(v: &[f64]) -> f64 {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    if v.is_empty() { f64::NAN } else { v[v.len() / 2] }
}

impl Timed {
    pub fn told(&self) -> String {
        let of = |names: &dyn Fn(&str) -> bool| -> Vec<f64> {
            let all: Vec<_> = self.passes.iter().filter(|(n, _)| names(n)).collect();
            (0..all.first().map_or(0, |(_, t)| t.len())).map(|k| all.iter().map(|(_, t)| t[k]).sum()).collect()
        };
        let mut out =
            format!("land {:.2} ms, sky {:.2} ms, {:.0} frames a second with nothing to wait for", median(&of(&|n| n != "sky")), median(&of(&|n| n == "sky")), self.frames);
        for (name, t) in &self.passes {
            out += &format!("\n  {name:<9} {:.2} ms", median(t));
        }
        out
    }
}

impl Card {
    pub fn new(asked: &Asked) -> Result<Card, String> {
        Ok(Card::made(asked, None)?.0)
    }
    pub fn for_window(asked: &Asked, window: std::sync::Arc<winit::window::Window>) -> Result<(Card, wgpu::Surface<'static>), String> {
        let (card, surface) = Card::made(asked, Some(window))?;
        Ok((card, surface.ok_or("no surface")?))
    }
    fn made(asked: &Asked, window: Option<std::sync::Arc<winit::window::Window>>) -> Result<(Card, Option<wgpu::Surface<'static>>), String> {
        let mut wanted = wgpu::InstanceDescriptor::new_without_display_handle();
        wanted.backends = if asked.vulkan { wgpu::Backends::VULKAN } else { wgpu::Backends::DX12 };
        if !asked.fxc {
            wanted.backend_options.dx12.shader_compiler = match dxc() {
                Some(dxc_path) => wgpu::Dx12Compiler::DynamicDxc { dxc_path },
                None => wgpu::Dx12Compiler::Fxc,
            };
        } else {
            wanted.backend_options.dx12.shader_compiler = wgpu::Dx12Compiler::Fxc;
        }
        let instance = wgpu::Instance::new(wanted);
        let surface = window.map(|w| instance.create_surface(w)).transpose().map_err(|e| e.to_string())?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: surface.as_ref(),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let of = adapter.get_info();
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("the card"),
            required_features: draw::NEEDS | (adapter.features() & draw::USES),
            required_limits: draw::limits(&adapter.limits()),
            memory_hints: wgpu::MemoryHints::Performance,
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        Ok((Card { name: format!("{}, {:?}", of.name, of.backend), adapter, device, queue }, surface))
    }

    pub fn land(&self, asked: &Asked, shaders: &(dyn Files + Sync), files: &dyn Files, target: wgpu::TextureFormat) -> Result<Land, String> {
        let from = Instant::now();
        let clock = move || from.elapsed().as_secs_f64() * 1000.0;
        Land::new(
            &self.device,
            &self.queue,
            shaders,
            files,
            target,
            Making { unchecked: asked.unchecked, salt: asked.salt, one_by_one: asked.one_by_one, tiles: asked.tiles },
            &clock,
        )
    }

    /// So many frames one after another, with nothing to wait for, after some to warm up.
    pub fn timed(&self, land: &mut Land, n: usize) -> Result<Timed, String> {
        let mut times = Times::new(&self.device, &self.queue).ok_or("this card tells no time")?;
        let mut passes: Vec<(&'static str, Vec<f64>)> = Vec::new();
        let mut started = Instant::now();
        let warm = 60;
        let mut away = std::collections::VecDeque::new();
        for k in 0..n + warm {
            if k == warm {
                self.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
                started = Instant::now();
                times.read = 0;
            }
            let mut encoder = self.device.create_command_encoder(&Default::default());
            land.draw(&mut encoder, None, Some(&mut times));
            let sent = self.queue.submit([encoder.finish()]);
            let before = times.read;
            times.sent();
            if times.read > before && k > warm {
                for (i, (name, ms)) in times.last.iter().enumerate() {
                    if passes.len() <= i {
                        passes.push((name, Vec::new()));
                    }
                    passes[i].1.push(*ms);
                }
            }
            // (Two frames on their way at most, as a window has: the card never waits for us, nor we for long.)
            away.push_back(sent);
            if away.len() > 2 {
                self.device.poll(wgpu::PollType::Wait { submission_index: away.pop_front().flatten(), timeout: None }).map_err(|e| e.to_string())?;
            }
        }
        self.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        Ok(Timed { passes, frames: n as f64 / started.elapsed().as_secs_f64() })
    }

    /// The view drawn once and read back: four bytes a pixel, its lowest row first, as the game's own are written out.
    pub fn picture(&self, land: &mut Land) -> Result<Vec<u8>, String> {
        let [w, h] = land.size();
        let row = (w * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("picture"),
            size: u64::from(row) * u64::from(h),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        land.draw(&mut encoder, None, None);
        encoder.copy_texture_to_buffer(
            land.picture().as_image_copy(),
            wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.queue.submit([encoder.finish()]);
        buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        self.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let data = buffer.slice(..).get_mapped_range().map_err(|e| e.to_string())?;
        Ok(data.chunks_exact(row as usize).flat_map(|r| &r[..w as usize * 4]).copied().collect())
    }
}
