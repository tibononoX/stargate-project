use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use winit::window::Window;

use crate::files::dxc;

#[derive(Clone, Copy, Default)]
pub struct Asked {
    pub vulkan: bool,
    /// Direct3D's old compiler.
    pub fxc: bool,
}

pub struct Card {
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub name: String,
    lost: Arc<AtomicBool>,
}

impl Card {
    pub fn new(asked: Asked) -> Result<Card, String> {
        Ok(Card::made(asked, None)?.0)
    }
    pub fn for_window(asked: Asked, window: Arc<Window>) -> Result<(Card, wgpu::Surface<'static>), String> {
        let (card, surface) = Card::made(asked, Some(window))?;
        Ok((card, surface.ok_or("the window takes no picture")?))
    }

    fn made(asked: Asked, window: Option<Arc<Window>>) -> Result<(Card, Option<wgpu::Surface<'static>>), String> {
        let mut wanted = wgpu::InstanceDescriptor::new_without_display_handle();
        wanted.backends = if asked.vulkan { wgpu::Backends::VULKAN } else { wgpu::Backends::DX12 };
        wanted.backend_options.dx12.shader_compiler = match dxc().filter(|_| !asked.fxc) {
            Some(dxc_path) => wgpu::Dx12Compiler::DynamicDxc { dxc_path },
            None => wgpu::Dx12Compiler::Fxc,
        };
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
        let lost = Arc::new(AtomicBool::new(false));
        let told = lost.clone();
        device.set_device_lost_callback(move |_, _| told.store(true, Relaxed));
        Ok((Card { name: format!("{}, {:?}", of.name, of.backend), adapter, device, queue, lost }, surface))
    }

    /// Gone for good, by its own fault, its driver's, or on purpose: another is to be asked for.
    pub fn lost(&self) -> bool {
        self.lost.load(Relaxed)
    }
    pub fn lose(&self) {
        self.device.destroy();
        self.device.poll(wgpu::PollType::Poll).ok();
    }
}
