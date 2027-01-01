use std::sync::{Arc, OnceLock};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use winit::window::Window;

use crate::files::dxc;
use crate::told::By;

/// The card's memory is taken so much at a time, MB; what is larger has a piece of its own.
const BLOCK: u64 = 32;

/// A small card: one of about 4 GB, as Windows tells it (3.9 of an RTX 3050 of 4 GB), in GB. It holds less from the start (`screened::Gets`; the owner, 2026-12-31, ticket 293).
const SMALL: std::ops::Range<f64> = 3.0..5.0;

/// What the first of these ways gives; none does, what each said.
fn first_of<W: Copy + std::fmt::Debug, T>(ways: [W; 2], mut tried: impl FnMut(W) -> Result<T, String>) -> Result<T, Vec<String>> {
    let mut why = Vec::new();
    for way in ways {
        match tried(way) {
            Ok(got) => return Ok(got),
            Err(e) => {
                eprintln!("no card by {way:?}: {e}");
                why.push(format!("{way:?}: {e}"));
            }
        }
    }
    Err(why)
}
/// No card at all: what the player is told, in the first line (`away::stopped`); then, for the run's log, what Windows lists and what was said.
fn none_found(wine: bool, cards: &[String], why: &[String]) -> String {
    let what = "No graphics card this game can use was found: it needs DirectX 12 or Vulkan.";
    let next = if wine { "On Linux, start it through Steam, with Proton, and bring the card's driver up to date." } else { "Bring your graphics card's driver up to date, then start the game again." };
    let listed = if cards.is_empty() { "none".into() } else { cards.join("; ") };
    format!("{what} {next}\nThe cards listed: {listed}\n{}", why.join("\n"))
}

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
    /// How much memory it has of its own, bytes, where that is told (Windows).
    pub own: Option<u64>,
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

    /// By the way asked for; that one finding no card that will do, by the other: Wine on Linux has no DirectX 12 of its own (ticket 292).
    fn made(by: By, window: Option<Arc<Window>>) -> Result<(Card, Option<wgpu::Surface<'static>>), String> {
        let ways = [wgpu::Backends::DX12, wgpu::Backends::VULKAN];
        first_of(if by.vulkan { [ways[1], ways[0]] } else { ways }, |way| {
            if ways.iter().position(|w| *w == way) < Some(by.without.into()) {
                return Err("as if it were not there (--without)".into());
            }
            Card::by(by, way, window.clone())
        })
        .map_err(|why| none_found(crate::computer::wine().is_some(), &crate::computer::cards(), &why))
    }
    fn by(by: By, way: wgpu::Backends, window: Option<Arc<Window>>) -> Result<(Card, Option<wgpu::Surface<'static>>), String> {
        let mut wanted = wgpu::InstanceDescriptor::new_without_display_handle();
        wanted.backends = way;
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
        // (Windows' and Linux's own drawing by the processor calls itself a card: a frame would take seconds.)
        let of = adapter.get_info();
        if of.device_type == wgpu::DeviceType::Cpu {
            return Err(format!("{} is no card, the processor draws for it", of.name));
        }
        let (device, queue) = pollster::block_on(adapter.request_device(&Card::wanted(&adapter, by.blocks))).map_err(|e| e.to_string())?;
        let mut card = Card::of(adapter, device, queue, instance);
        card.own = by.has.map(|gb| (gb * f64::from(1 << 30)) as u64).or_else(|| crate::memory::own(&card.name));
        Ok((card, surface))
    }
    /// Whether it is of those of about 4 GB, which are to hold less.
    pub fn is_small(&self) -> bool {
        self.own.is_some_and(|b| SMALL.contains(&(b as f64 / f64::from(1 << 30))))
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
        Card { name: format!("{}, {:?}", of.name, of.backend), driver: format!("{} {}", of.driver, of.driver_info), adapter, device, queue: queue.into(), instance, shown: Default::default(), own: None, lost, words: Default::default(), short: Default::default() }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_other_way_is_tried_where_the_first_finds_no_card() {
        let mut asked = Vec::new();
        let mut with = |there: &[u8]| {
            asked.clear();
            let got = first_of([1u8, 2], |w| {
                asked.push(w);
                there.contains(&w).then_some(w).ok_or(format!("none by {w}"))
            });
            (got, asked.clone())
        };
        assert_eq!(with(&[1, 2]), (Ok(1), vec![1]), "the second is left alone");
        assert_eq!(with(&[2]), (Ok(2), vec![1, 2]));
        assert_eq!(with(&[]).0.map_err(|e| e.len()), Err(2), "what each said");
    }
    /// The player reads the first line alone, cut at 300 letters (`away.rs`, `words`).
    #[test]
    fn no_card_is_said_with_what_to_do() {
        for wine in [false, true] {
            let said = none_found(wine, &["A card, 8 GB".into()], &["Backends(DX12): none".into()]);
            let first = said.lines().next().unwrap_or("");
            assert!(first.len() < 300 && first.contains("driver") && first.contains("Proton") == wine && !first.contains("Backends"), "{first}");
            assert!(said.contains("The cards listed: A card, 8 GB\nBackends(DX12): none"), "{said}");
        }
    }
}
