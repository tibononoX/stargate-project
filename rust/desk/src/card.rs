use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use winit::window::Window;

use crate::files::dxc;
use crate::told::By;

#[derive(Clone)]
pub struct Card {
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub name: String,
    /// Its driver, as it tells it.
    pub driver: String,
    /// What it was found through: more windows' surfaces are made of it (the Ascended Editor's windows out).
    pub instance: wgpu::Instance,
    lost: Arc<AtomicBool>,
}

impl Card {
    pub fn new(by: By) -> Result<Card, String> {
        Ok(Card::made(by, None)?.0)
    }
    pub fn for_window(by: By, window: Arc<Window>) -> Result<(Card, wgpu::Surface<'static>), String> {
        let (card, surface) = Card::made(by, Some(window))?;
        Ok((card, surface.ok_or("the window takes no picture")?))
    }

    fn made(by: By, window: Option<Arc<Window>>) -> Result<(Card, Option<wgpu::Surface<'static>>), String> {
        let mut wanted = wgpu::InstanceDescriptor::new_without_display_handle();
        wanted.backends = if by.vulkan { wgpu::Backends::VULKAN } else { wgpu::Backends::DX12 };
        wanted.backend_options.dx12.shader_compiler = match dxc().filter(|_| !by.fxc) {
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
        Ok((Card { name: format!("{}, {:?}", of.name, of.backend), driver: format!("{} {}", of.driver, of.driver_info), adapter, device, queue, instance, lost }, surface))
    }

    /// Gone for good, by its own fault, its driver's, or on purpose: another is to be asked for.
    pub fn lost(&self) -> bool {
        self.lost.load(Relaxed)
    }
    /// Given up.
    pub fn lose(&self) {
        self.lost.store(true, Relaxed);
        self.device.destroy();
        self.device.poll(wgpu::PollType::Poll).ok();
    }
}
