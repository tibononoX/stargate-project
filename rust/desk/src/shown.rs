//! What a run with no window draws, seen in one all the same while the owner asks for it (2026-12-25: "a switch somewhere to have all sessions show what they
//! do"): a file their overview writes, named by the turn a session's job runs in (`STARGATE_SHOW`, scripts/turn.mjs). What was drawn is
//! only read: a picture written out is the same to the bit, seen or not. Nothing in here ever stops the run it shows. Till its first picture, the game's own
//! loading screen, with the steps the run is at (the owner, the same day, of a window left black for three minutes: "Did it hang?"). A timing has the window too
//! (2026-12-26: "Can timing sessions show their screens too"), without that screen, which draws beside what is timed; and in it nothing is drawn as frames are.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use draw::scene::Scene;
use draw::writes::Writes;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::platform::windows::EventLoopBuilderExtWindows;
use winit::window::{Window, WindowId};

use crate::card::Card;
use crate::ear::Asked;
use crate::screened::Screened;

/// Shown so often at the most; the last picture left on so long as a run ends.
const EACH: Duration = Duration::from_millis(33);
const RESTS: Duration = Duration::from_secs(3);
/// Windows fades a new window in for some quarter of a second.
const OPENS: Duration = Duration::from_millis(600);
/// The loading screen, drawn so often: its pulse says the run is alive, whatever the run waits for.
const PULSES: Duration = Duration::from_millis(50);
/// How large its letters are at the least, pixels: the window is a small one.
const READ: f32 = 14.0;
/// One of several worlds drawn at once keeps the window until it has drawn nothing for so long.
const KEEPS: Duration = Duration::from_secs(2);
/// The window's first size, Windows' own points.
const SIZE: [f64; 2] = [960.0, 540.0];
/// Rows from the picture's foot, as `show.wgsl` has them; four reads a pixel, as the window is smaller than most pictures.
const SHADER: &str = "
@group(0) @binding(0) var seen: texture_2d<f32>;
@group(0) @binding(1) var by: sampler;
struct At { @builtin(position) at: vec4f, @location(0) uv: vec2f }
@vertex fn corners(@builtin(vertex_index) k: u32) -> At {
  let c = vec2f(f32((k << 1u) & 2u), f32(k & 2u));
  return At(vec4f(c * 2.0 - 1.0, 0.0, 1.0), c);
}
@fragment fn pixels(i: At) -> @location(0) vec4f {
  let x = dpdx(i.uv) * 0.25;
  let y = dpdy(i.uv) * 0.25;
  let c = textureSample(seen, by, i.uv + x + y) + textureSample(seen, by, i.uv + x - y) + textureSample(seen, by, i.uv - x + y) + textureSample(seen, by, i.uv - x - y);
  return vec4f(c.rgb * 0.25, 1.0);
}";

/// A run's window, carried by its card; the cards of one program may share it (`desk/tests/common`: Windows gives a program one thread for its windows).
#[derive(Clone)]
pub struct Shown(Arc<Mutex<State>>, Arc<Mutex<Loads>>);
/// What a run loads before its first picture, apart from its window: whoever tells it never waits for one to be drawn.
#[derive(Default)]
struct Loads {
    /// Till a picture is drawn, or the run ends.
    on: bool,
    /// How far it has come, once told.
    at: Option<ui::loading::Opening>,
    /// What it is opened again for, said after its name.
    again: Option<&'static str>,
    hand: Option<JoinHandle<()>>,
}
impl Default for Shown {
    fn default() -> Shown {
        Shown(Arc::new(Mutex::new(State { asked: Asked::told("STARGATE_SHOW"), shut: Default::default(), loops: None, seen: None, drew: None })), Default::default())
    }
}

struct State {
    asked: Asked,
    /// Shut by its owner: not opened again in this run.
    shut: Arc<AtomicBool>,
    /// The windows' own thread, once there is one.
    loops: Option<EventLoopProxy<Ask>>,
    seen: Option<Seen>,
    drew: Option<Instant>,
}
/// The window as one card draws in it (its surface let go before it).
struct Seen {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    by: wgpu::Sampler,
    device: wgpu::Device,
    window: Arc<Window>,
}
/// What it draws.
enum What<'a> {
    Picture(&'a wgpu::Texture),
    Loading(&'a mut Screened),
}
type Had = (Arc<Window>, wgpu::Surface<'static>);
/// A surface of that card's, on the window there is or a new one: Windows gives a window's own handle to its thread alone.
struct Ask {
    instance: wgpu::Instance,
    window: Option<Arc<Window>>,
    to: mpsc::Sender<Option<Had>>,
}

/// A run begins: its window, its loading screen in it till something is drawn, by a thread of its own.
pub fn begins(card: &Card) {
    let (Ok(s), Ok(mut l)) = (card.shown.0.lock(), card.shown.1.lock()) else { return };
    if !s.asked.may() || l.on || crate::bench::timing() {
        return;
    }
    l.on = true;
    let card = card.clone();
    l.hand = std::thread::Builder::new().name("shown".into()).spawn(move || loading(&card)).ok();
}
/// How far what it loads has come.
pub fn loads(card: &Card, at: impl FnOnce() -> ui::loading::Opening) {
    if let Some(mut l) = card.shown.1.lock().ok().filter(|l| l.on) {
        l.comes(at());
    }
}
/// Its world opened once more before it is drawn, for this: its bar begins again, and says so.
pub fn anew(card: &Card, why: &'static str) {
    if let Some(mut l) = card.shown.1.lock().ok().filter(|l| l.on) {
        (l.at, l.again) = (None, Some(why));
    }
}
impl Loads {
    /// Forward only, as the game's: what is waited for once more, near the end, does not take it back.
    fn comes(&mut self, mut at: ui::loading::Opening) {
        if self.at.as_ref().is_none_or(|was| at.done() > was.done()) {
            if let Some(why) = self.again {
                at.name = format!("{}, {why}", at.name);
            }
            self.at = Some(at);
        }
    }
}
fn loading(card: &Card) {
    let mut screen = Screened::new(None, false);
    loop {
        let at = match card.shown.1.lock() {
            Ok(l) if l.on => l.at.clone(),
            _ => return,
        };
        screen.opens(at);
        if let Ok(mut s) = card.shown.0.lock() {
            // (A picture may have come meanwhile: it stays.)
            if s.drew.is_none() && s.window(card, Instant::now()) {
                let _ = s.seen.as_mut().is_some_and(|w| w.draws(card, What::Loading(&mut screen)));
            }
        }
        std::thread::sleep(PULSES);
    }
}
/// The loading screen put away: whether there was one.
fn loaded(card: &Card) -> bool {
    card.shown.1.lock().is_ok_and(|mut l| std::mem::take(&mut l.on))
}
/// What was just drawn.
pub fn frame(card: &Card, scene: &Scene) {
    // (The first of a run waits for the loading screen's last frame, or a run of one picture would never show it. After that, another thread's world being
    // shown, this frame goes unseen.)
    let first = loaded(card);
    let s = if first { card.shown.0.lock().ok() } else { card.shown.0.try_lock().ok() };
    if let Some(mut s) = s {
        s.shows(card, scene.picture());
    }
}
/// Before frames are timed: a timing's window opened, if it is asked for, and left till Windows has it on the screen. One that opened as a flight began made the
/// longest of its beats some 1 ms longer; opened before it, no figure moves, though the flight is seen in it (2026-12-26).
pub fn stands(card: &Card, scene: &Scene) {
    if crate::bench::timing() {
        let there = |card: &Card| card.shown.0.lock().is_ok_and(|s| s.seen.is_some());
        let was = there(card);
        frame(card, scene);
        if !was && there(card) {
            std::thread::sleep(OPENS);
        }
    }
}
/// A run ends: its last picture left on for a moment, then its window shut.
pub fn ends(card: &Card) {
    loaded(card);
    // (Its thread waited for: it holds the card.)
    let hand = card.shown.1.lock().ok().and_then(|mut l| l.hand.take());
    hand.map(JoinHandle::join);
    let Ok(mut s) = card.shown.0.lock() else { return };
    while let (Some(_), Some(t)) = (&s.seen, s.drew) {
        if t.elapsed() >= RESTS || s.shut.load(Relaxed) || !s.asked.on(Instant::now()) {
            break;
        }
        std::thread::sleep(EACH);
    }
    s.seen = None;
}

impl State {
    fn shows(&mut self, card: &Card, picture: &wgpu::Texture) {
        if self.window(card, Instant::now()) && self.seen.as_mut().is_some_and(|w| w.draws(card, What::Picture(picture))) {
            self.drew = Some(Instant::now());
        }
    }
    /// Whether there is a window to draw in now, on this card: opened if it is asked for and there is none.
    fn window(&mut self, card: &Card, now: Instant) -> bool {
        if self.shut.load(Relaxed) || !self.asked.on(now) {
            self.seen = None;
            return false;
        }
        let since = self.drew.map_or(Duration::MAX, |t| now - t);
        let own = self.seen.as_ref().is_some_and(|w| w.device == card.device);
        if card.lost() || since < EACH || (!own && self.seen.is_some() && since < KEEPS) {
            return false;
        }
        if !own {
            let window = self.seen.take().map(|w| w.window);
            self.seen = self.opened(card, window);
            if self.seen.is_none() {
                // (No window to be had: not asked for again.)
                self.asked.never();
            }
        }
        self.seen.is_some()
    }
    fn opened(&mut self, card: &Card, window: Option<Arc<Window>>) -> Option<Seen> {
        if self.loops.is_none() {
            let (to, from) = mpsc::channel();
            let shut = self.shut.clone();
            std::thread::spawn(move || {
                let Ok(events) = EventLoop::<Ask>::with_user_event().with_any_thread(true).build() else { return };
                events.set_control_flow(ControlFlow::Wait);
                if to.send(events.create_proxy()).is_ok() {
                    events.run_app(&mut Windows(shut)).ok();
                }
            });
            self.loops = Some(from.recv().ok()?);
        }
        let (to, from) = mpsc::channel();
        self.loops.as_ref()?.send_event(Ask { instance: card.instance.clone(), window, to }).ok()?;
        let (window, surface) = from.recv().ok()??;
        Seen::new(card, window, surface)
    }
}

struct Windows(Arc<AtomicBool>);
impl ApplicationHandler<Ask> for Windows {
    fn resumed(&mut self, _: &ActiveEventLoop) {}
    fn user_event(&mut self, events: &ActiveEventLoop, a: Ask) {
        let said = |k: &str| std::env::var(k).ok();
        let title = crate::told::title("Stargate Galaxy", said("STARGATE_TURN").as_deref(), said("STARGATE_FOR").as_deref(), "");
        let new = || {
            let of = Window::default_attributes().with_title(title).with_inner_size(winit::dpi::LogicalSize::new(SIZE[0], SIZE[1]));
            events.create_window(crate::driven::behind(of)).ok().map(Arc::new)
        };
        let had = a.window.or_else(new).and_then(|w| Some((w.clone(), a.instance.create_surface(w).ok()?)));
        a.to.send(had).ok();
    }
    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        if matches!(e, WindowEvent::CloseRequested) {
            self.0.store(true, Relaxed);
        }
    }
}

impl Seen {
    fn new(card: &Card, window: Arc<Window>, surface: wgpu::Surface<'static>) -> Option<Seen> {
        let device = card.device.clone();
        let can = surface.get_capabilities(&card.adapter);
        // (The colours are as they are to be shown, as in the game's own window.)
        let format = can.formats.iter().copied().find(|f| f.remove_srgb_suffix() == *f).or(can.formats.first().copied())?;
        let size = window.inner_size();
        let mut config = surface.get_default_config(&card.adapter, size.width.max(1), size.height.max(1))?;
        (config.format, config.present_mode) = (format, wgpu::PresentMode::AutoNoVsync);
        surface.configure(&device, &config);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("shown"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shown"),
            layout: None,
            vertex: wgpu::VertexState { module: &module, entry_point: Some("corners"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState { module: &module, entry_point: Some("pixels"), compilation_options: Default::default(), targets: &[Some(format.into())] }),
            multiview_mask: None,
            cache: None,
        });
        let by = device.create_sampler(&wgpu::SamplerDescriptor { label: Some("shown"), mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
        Some(Seen { surface, config, pipeline, by, device, window })
    }
    /// The picture in the window, whole, or the loading screen. False: it took none this time.
    fn draws(&mut self, card: &Card, what: What) -> bool {
        use wgpu::CurrentSurfaceTexture as T;
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return false;
        }
        if [size.width, size.height] != [self.config.width, self.config.height] {
            (self.config.width, self.config.height) = (size.width, size.height);
            self.surface.configure(&self.device, &self.config);
        }
        let frame = match self.surface.get_current_texture() {
            T::Success(f) | T::Suboptimal(f) => f,
            T::Outdated | T::Lost => {
                self.surface.configure(&self.device, &self.config);
                return false;
            }
            _ => return false,
        };
        let into = frame.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shown"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &into,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            if let What::Picture(t) = &what {
                let view = t.create_view(&Default::default());
                let entries = [
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.by) },
                ];
                let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("shown"), layout: &self.pipeline.get_bind_group_layout(0), entries: &entries });
                let [x, y, w, h] = fitted([size.width, size.height], [t.width(), t.height()]);
                p.set_viewport(x, y, w, h, 0.0, 1.0);
                p.set_pipeline(&self.pipeline);
                p.set_bind_group(0, &group, &[]);
                p.draw(0..3, 0..1);
            }
        }
        if let What::Loading(screen) = what {
            screen.input.larger = (READ / (ui::look::UNIT * ui::look::pixels_per_point([size.width, size.height]))).clamp(1.0, 2.0);
            let _ = screen.draw(card, &mut encoder, &into, [size.width, size.height], self.config.format, None, (Vec::new(), &[]));
        }
        card.queue.send(encoder.finish());
        card.queue.present(frame);
        true
    }
}

/// Where a picture stands in a window, whole, in its middle: its corner and its size.
fn fitted(window: [u32; 2], picture: [u32; 2]) -> [f32; 4] {
    let ([w, h], [a, b]) = (window.map(|v| v as f32), picture.map(|v| v.max(1) as f32));
    let by = (w / a).min(h / b);
    let (wide, tall) = ((a * by).min(w), (b * by).min(h));
    [(w - wide) / 2.0, (h - tall) / 2.0, wide, tall]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The owner, 2026-12-23, of the game's: "The loading screen is jumping back and forth".
    #[test]
    fn a_run_s_loading_goes_back_only_where_it_says_so() {
        let at = |step, within| crate::loading::shown_whole(crate::loading::Loading { which: world::worlds::Which::gate(3000), step, within });
        let mut l = Loads::default();
        let told = |l: &mut Loads, step, within| {
            l.comes(at(step, within));
            l.at.clone().map(|o| (o.name, o.step, o.within))
        };
        assert_eq!(told(&mut l, 4, 0.5), Some(("World 3000".into(), 4, 0.5)));
        assert_eq!(told(&mut l, 4, 0.2), Some(("World 3000".into(), 4, 0.5)));
        (l.at, l.again) = (None, Some("first picture"));
        assert_eq!(told(&mut l, 0, 0.0), Some(("World 3000, first picture".into(), 0, 0.0)));
        assert_eq!(told(&mut l, 6, 1.0), Some(("World 3000, first picture".into(), 6, 1.0)));
        assert_eq!(told(&mut l, 4, 0.9), Some(("World 3000, first picture".into(), 6, 1.0)));
    }
    #[test]
    fn a_picture_stands_whole_in_the_middle_of_its_window() {
        assert_eq!(fitted([960, 540], [1920, 1080]), [0.0, 0.0, 960.0, 540.0]);
        assert_eq!(fitted([960, 540], [540, 540]), [210.0, 0.0, 540.0, 540.0]);
        assert_eq!(fitted([400, 800], [320, 160]), [0.0, 300.0, 400.0, 200.0]);
    }
}
