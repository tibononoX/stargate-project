use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use base::jobs::{Asked, Need, Pool, State};
use winit::window::Window;

use crate::files::dxc;
use crate::told::By;

/// What makes or lets go of the card's things, done on a job's thread. In a page with threads those things stay with the thread that made them
/// (docs/systems/the-page.md): done here, at once.
#[cfg(not(all(target_arch = "wasm32", target_feature = "atomics")))]
#[track_caller]
pub fn beside<T: Send + 'static>(pool: &Pool, need: Need, f: impl FnOnce() -> T + Send + 'static) -> Asked<T> {
    pool.ask(need, move |_| f())
}
#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
pub fn beside<T>(_: &Pool, _: Need, f: impl FnOnce() -> T) -> Asked<T> {
    Asked::there(f())
}
/// Between two large things a job makes on the card: the card's memory is one thread's at a time, and the frame has its turn at it (400 MB asked for at
/// once held it up for 35 ms: 2026-12-25).
pub fn gives_way() {
    if !cfg!(target_arch = "wasm32") {
        std::thread::sleep(std::time::Duration::from_millis(3));
    }
}
/// What a job makes (`A`), then as it is on the card (`B`: its buffers, its pictures): played on, put there on a job's thread too, and no frame waits
/// for it (the woods' own took 200 ms of the frame another world's frame takes the jumper in, 2026-12-25).
pub enum Laying<A, B> {
    Made(Asked<A>),
    Laid(Asked<B>),
}
impl<A: Send + 'static, B: Send + 'static> Laying<A, B> {
    /// Whether it was made, and is on its way to the card or there.
    pub fn is_laid(&self) -> bool {
        matches!(self, Laying::Laid(_))
    }
    /// It, once it is on the card: `lay` puts it there, on the pool's threads where there is a frame to keep (`played`); else here, at once.
    pub fn take(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), played: Option<&Pool>, lay: fn(&wgpu::Device, &wgpu::Queue, A) -> B) -> State<B> {
        let made = match self {
            Laying::Laid(b) => return b.take(),
            Laying::Made(a) => match a.take() {
                State::Done(made) => made,
                State::Waiting => return State::Waiting,
                State::Failed => return State::Failed,
            },
        };
        let Some(pool) = played else { return State::Done(lay(device, queue, made)) };
        let (device, queue) = (device.clone(), queue.clone());
        *self = Laying::Laid(beside(pool, Need::Ahead, move || lay(&device, &queue, made)));
        State::Waiting
    }
}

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
    /// What is drawn with no window, seen in one while the owner asks for it.
    pub shown: crate::shown::Shown,
    lost: Arc<AtomicBool>,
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
        let instance = wgpu::Instance::new(wanted);
        let surface = window.map(|w| instance.create_surface(w)).transpose().map_err(|e| e.to_string())?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: surface.as_ref(),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let (device, queue) = pollster::block_on(adapter.request_device(&Card::wanted(&adapter))).map_err(|e| e.to_string())?;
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
        let (device, queue) = adapter.request_device(&Card::wanted(&adapter)).await.map_err(|e| e.to_string())?;
        Ok((Card::of(adapter, device, queue, instance), surface))
    }
    fn wanted(adapter: &wgpu::Adapter) -> wgpu::DeviceDescriptor<'static> {
        wgpu::DeviceDescriptor {
            label: Some("the card"),
            required_features: draw::NEEDS | (adapter.features() & draw::USES),
            required_limits: draw::limits(&adapter.limits()),
            memory_hints: wgpu::MemoryHints::Performance,
            ..Default::default()
        }
    }
    fn of(adapter: wgpu::Adapter, device: wgpu::Device, queue: wgpu::Queue, instance: wgpu::Instance) -> Card {
        let of = adapter.get_info();
        let lost = Arc::new(AtomicBool::new(false));
        let told = lost.clone();
        device.set_device_lost_callback(move |_, _| told.store(true, Relaxed));
        Card { name: format!("{}, {:?}", of.name, of.backend), driver: format!("{} {}", of.driver, of.driver_info), adapter, device, queue, instance, shown: Default::default(), lost }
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
