use std::sync::{Arc, OnceLock};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use winit::window::Window;

use crate::files::dxc;
use crate::told::By;

/// The card's memory is taken so much at a time, MB; what is larger has a piece of its own.
const BLOCK: u64 = 32;

#[derive(Clone)]
pub struct Card {
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: draw::writes::Queue,
    pub name: String,
    /// Its driver, as it tells it.
    pub driver: String,
    /// What it was found through: more windows' surfaces are made of it (the Ascended Editor's windows out).
    pub instance: wgpu::Instance,
    /// What is drawn with no window, seen in one while the owner asks for it.
    pub shown: crate::shown::Shown,
    lost: Arc<AtomicBool>,
    /// It had no memory left for something asked of it (`met`).
    short: Arc<AtomicBool>,
    /// What it said of the first thing it had none for: which it was, and not always for want of memory (ticket 268).
    words: Arc<OnceLock<String>>,
}

impl Card {
    pub fn new(by: By) -> Result<Card, String> {
        Ok(Card::made(by, None)?.0)
    }
    pub fn for_window(by: By, window: Arc<Window>) -> Result<(Card, wgpu::Surface<'static>), String> {
        // (A page's card is had only by waiting, which a page cannot: a lost one is not had again there yet.)
        if cfg!(target_arch = "wasm32") {
            return Err("the card was lost: load the page again".into());
        }
        let (card, surface) = Card::made(by, Some(window))?;
        Ok((card, surface.ok_or("the window takes no picture")?))
    }

    fn made(by: By, window: Option<Arc<Window>>) -> Result<(Card, Option<wgpu::Surface<'static>>), String> {
        let mut wanted = wgpu::InstanceDescriptor::new_without_display_handle();
        wanted.backends = if by.vulkan { wgpu::Backends::VULKAN } else { wgpu::Backends::DX12 };
        // (How many tiles of each kind are drawn is written by the game's own shader, `sort`, from the first of each: wgpu would read it again on the card
        // before it draws them, each frame, in a pass and two buffers of its own.)
        wanted.flags.remove(wgpu::InstanceFlags::VALIDATION_INDIRECT_CALL);
        wanted.backend_options.dx12.shader_compiler = match dxc().filter(|_| !by.fxc) {
            Some(dxc_path) => wgpu::Dx12Compiler::DynamicDxc { dxc_path },
            None => wgpu::Dx12Compiler::Fxc,
        };
        // (As if the card had no more than so many hundredths of what it has: to try what a small one does, on any.)
        wanted.memory_budget_thresholds.for_resource_creation = by.room;
        let instance = wgpu::Instance::new(wanted);
        let surface = window.map(|w| instance.create_surface(w)).transpose().map_err(|e| e.to_string())?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: surface.as_ref(),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let (device, queue) = pollster::block_on(adapter.request_device(&Card::wanted(&adapter, by.blocks))).map_err(|e| e.to_string())?;
        Ok((Card::of(adapter, device, queue, instance), surface))
    }

    /// A page's card, by WebGPU, for its canvas: asked for without waiting, as a page must.
    #[cfg(target_arch = "wasm32")]
    pub async fn for_canvas(canvas: web_sys::HtmlCanvasElement) -> Result<(Card, wgpu::Surface<'static>), String> {
        let mut wanted = wgpu::InstanceDescriptor::new_without_display_handle();
        wanted.backends = wgpu::Backends::BROWSER_WEBGPU;
        let instance = wgpu::Instance::new(wanted);
        let surface = instance.create_surface(wgpu::SurfaceTarget::Canvas(canvas)).map_err(|e| e.to_string())?;
        let options = wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, compatible_surface: Some(&surface), ..Default::default() };
        let adapter = instance.request_adapter(&options).await.map_err(|e| format!("no WebGPU here: {e}"))?;
        let (device, queue) = adapter.request_device(&Card::wanted(&adapter, None)).await.map_err(|e| e.to_string())?;
        Ok((Card::of(adapter, device, queue, instance), surface))
    }
    fn wanted(adapter: &wgpu::Adapter, blocks: Option<u64>) -> wgpu::DeviceDescriptor<'static> {
        wgpu::DeviceDescriptor {
            label: Some("the card"),
            required_features: draw::NEEDS | (adapter.features() & draw::USES),
            required_limits: draw::limits(&adapter.limits()),
            // (By wgpu's own blocks, of 256 MB, a flight to a moon and back left 5.6 GB taken for 3.7 used, and each taken held the card for longer: 2026-12-30.)
            memory_hints: {
                let block = blocks.unwrap_or(BLOCK) << 20;
                wgpu::MemoryHints::Manual { suballocated_device_memory_block_size: block..block }
            },
            ..Default::default()
        }
    }
    fn of(adapter: wgpu::Adapter, device: wgpu::Device, queue: wgpu::Queue, instance: wgpu::Instance) -> Card {
        let of = adapter.get_info();
        let lost = Arc::new(AtomicBool::new(false));
        let told = lost.clone();
        device.set_device_lost_callback(move |_, _| told.store(true, Relaxed));
        Card { name: format!("{}, {:?}", of.name, of.backend), driver: format!("{} {}", of.driver, of.driver_info), adapter, device, queue: queue.into(), instance, shown: Default::default(), lost, words: Default::default(), short: Default::default() }
    }

    /// From now on, one that has no memory left for what is asked of it is taken as lost, for whoever looks at `lost` each frame and makes all again on
    /// another. Till that is told, the program ends there, as it does of any other wrong word to the card.
    pub fn met(&self) {
        let (lost, short, words) = (self.lost.clone(), self.short.clone(), self.words.clone());
        self.device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| match e {
            wgpu::Error::OutOfMemory { source } => {
                words.get_or_init(|| told_in_full(source.as_ref()));
                short.store(true, Relaxed);
                lost.store(true, Relaxed);
            }
            // (What follows from it: the thing that is not there, asked to be drawn with.)
            _ if lost.load(Relaxed) => {}
            e => panic!("wgpu error: {e}"),
        }));
    }
    /// What it said as it ran short, if it did.
    pub fn words(&self) -> &str {
        self.words.get().map_or("", String::as_str)
    }
    /// Lost for want of memory.
    pub fn short(&self) -> bool {
        self.short.load(Relaxed)
    }

    /// Gone for good, by its own fault, its driver's, or on purpose: another is to be asked for.
    pub fn lost(&self) -> bool {
        self.lost.load(Relaxed)
    }
    /// The same, for who asks from another thread.
    pub(crate) fn lost_flag(&self) -> Arc<AtomicBool> {
        self.lost.clone()
    }
    /// Given up, and all it held let go of before this returns: that waits for the card to have done with it, and goes only as the device is asked again
    /// (else what is made on the next one finds the card as full as it was).
    pub fn empties(&self) {
        self.lose();
        for _ in 0..2 {
            self.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: Some(std::time::Duration::from_secs(2)) }).ok();
        }
    }
    /// Given up.
    pub fn lose(&self) {
        self.lost.store(true, Relaxed);
        self.device.destroy();
        self.device.poll(wgpu::PollType::Poll).ok();
    }
}

/// An error and all it comes from, on one line.
fn told_in_full(e: &(dyn std::error::Error + 'static)) -> String {
    let all = std::iter::successors(Some(e), |e| e.source()).map(ToString::to_string).collect::<Vec<_>>().join(": ");
    all.split_whitespace().collect::<Vec<_>>().join(" ")
}
