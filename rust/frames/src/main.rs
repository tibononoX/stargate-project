//! `frames [video] [--ffmpeg=<folder>]`: the frame tiles' window (docs/systems/frame-tiles.md). Drawn only when something changed: a key, the
//! mouse, a picture decoded.
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, ViewportId, pos2, vec2};
use frames::app::App;
use frames::probe::Tools;
use frames::{Msg, Sent};
use packet::screens::Shapes;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

const HELP: &str = "frames [video] [--ffmpeg=<the folder of ffmpeg.exe and ffprobe.exe>]\n  A video's frames as tiles. ffmpeg and ffprobe from the PATH, or that folder.";

struct Card {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    screens: draw::screens::Screens,
}

impl Card {
    fn new(window: Arc<Window>) -> Result<Card, String> {
        let mut wanted = wgpu::InstanceDescriptor::new_without_display_handle();
        wanted.backends = wgpu::Backends::PRIMARY;
        let instance = wgpu::Instance::new(wanted);
        let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
        let adapter =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions { compatible_surface: Some(&surface), ..Default::default() })).map_err(|e| e.to_string())?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor { label: Some("frames"), ..Default::default() })).map_err(|e| e.to_string())?;
        let can = surface.get_capabilities(&adapter);
        // (The colours as they are to be shown: egui's are already as the screen shows them.)
        let format = can.formats.iter().copied().find(|f| f.remove_srgb_suffix() == *f).or(can.formats.first().copied()).ok_or("the window takes no picture")?;
        let inner = window.inner_size();
        let mut config = surface.get_default_config(&adapter, inner.width.max(1), inner.height.max(1)).ok_or("the window is not the card's")?;
        config.format = format;
        config.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&device, &config);
        let screens = draw::screens::Screens::new(&device, format);
        Ok(Card { device, queue, surface, config, screens })
    }
}

struct Program {
    app: App,
    window: Option<Arc<Window>>,
    card: Option<Card>,
    ctx: egui::Context,
    events: Vec<Event>,
    modifiers: Modifiers,
    pointer: Option<Pos2>,
    start: Instant,
    out: Shapes,
    failed: Option<String>,
}

impl Program {
    fn ppp(&self) -> f32 {
        self.card.as_ref().map_or(1.0, |c| ui::look::pixels_per_point([c.config.width, c.config.height]))
    }

    fn draw(&mut self, events: &ActiveEventLoop) {
        let (Some(window), Some(card)) = (&self.window, &mut self.card) else { return };
        // (The window's picture first: egui's pictures given out after it are sure to reach the card.)
        use wgpu::CurrentSurfaceTexture as T;
        let frame = match card.surface.get_current_texture() {
            T::Success(t) | T::Suboptimal(t) => t,
            T::Outdated | T::Lost => {
                card.surface.configure(&card.device, &card.config);
                window.request_redraw();
                return;
            }
            _ => return,
        };
        let size = [card.config.width, card.config.height];
        let ppp = ui::look::pixels_per_point(size);
        let mut raw = RawInput { screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, vec2(size[0] as f32, size[1] as f32) / ppp)), ..Default::default() };
        raw.viewport_id = ViewportId::ROOT;
        raw.viewports.entry(ViewportId::ROOT).or_default().native_pixels_per_point = Some(ppp);
        raw.time = Some(self.start.elapsed().as_secs_f64());
        raw.focused = true;
        raw.events = std::mem::take(&mut self.events);
        let app = &mut self.app;
        let mut full = self.ctx.run_ui(raw, |ui| app.ui(ui));
        let prims = self.ctx.tessellate(std::mem::take(&mut full.shapes), full.pixels_per_point);
        self.out.clear();
        ui::shapes::fill(&mut self.out, &prims, &full.textures_delta, full.pixels_per_point);
        full.textures_delta.clear();
        let into = frame.texture.create_view(&Default::default());
        let mut encoder = card.device.create_command_encoder(&Default::default());
        let g = ui::look::GROUND;
        let clear = wgpu::Color { r: f64::from(g.r()) / 255.0, g: f64::from(g.g()) / 255.0, b: f64::from(g.b()) / 255.0, a: 1.0 };
        drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ground"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &into,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(clear), store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        }));
        card.screens.draw(&card.device, &card.queue, &mut encoder, &into, size, &self.out);
        card.queue.submit([encoder.finish()]);
        card.queue.present(frame);
        window.set_cursor(cursor(full.platform_output.cursor_icon));
        let again = full.viewport_output.get(&ViewportId::ROOT).map_or(Duration::MAX, |v| v.repaint_delay);
        if again.is_zero() {
            window.request_redraw();
        } else if again < Duration::from_secs(60) {
            events.set_control_flow(ControlFlow::WaitUntil(Instant::now() + again));
        }
    }
}

impl ApplicationHandler<Msg> for Program {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes().with_title("Frame tiles").with_inner_size(winit::dpi::LogicalSize::new(1600.0, 960.0));
        let made = events.create_window(attributes).map_err(|e| e.to_string()).map(Arc::new).and_then(|w| Card::new(w.clone()).map(|c| (w, c)));
        match made {
            Ok((w, c)) => (self.window, self.card) = (Some(w), Some(c)),
            Err(e) => {
                self.failed = Some(e);
                events.exit();
            }
        }
    }

    fn new_events(&mut self, _: &ActiveEventLoop, cause: StartCause) {
        if let (StartCause::ResumeTimeReached { .. }, Some(w)) = (cause, &self.window) {
            w.request_redraw();
        }
    }

    fn user_event(&mut self, _: &ActiveEventLoop, msg: Msg) {
        self.app.take(msg);
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let ppp = self.ppp();
        match event {
            WindowEvent::CloseRequested => return events.exit(),
            WindowEvent::RedrawRequested => return self.draw(events),
            WindowEvent::Resized(s) => {
                if let Some(c) = &mut self.card {
                    (c.config.width, c.config.height) = (s.width.max(1), s.height.max(1));
                    c.surface.configure(&c.device, &c.config);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let at = pos2(position.x as f32 / ppp, position.y as f32 / ppp);
                self.pointer = Some(at);
                self.events.push(Event::PointerMoved(at));
            }
            WindowEvent::CursorLeft { .. } => {
                self.pointer = None;
                self.events.push(Event::PointerGone);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let button = match button {
                    MouseButton::Right => PointerButton::Secondary,
                    MouseButton::Middle => PointerButton::Middle,
                    _ => PointerButton::Primary,
                };
                self.events.push(Event::PointerButton { pos: self.pointer.unwrap_or(Pos2::ZERO), button, pressed: state == ElementState::Pressed, modifiers: self.modifiers });
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (unit, delta) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (egui::MouseWheelUnit::Line, vec2(x, y)),
                    MouseScrollDelta::PixelDelta(p) => (egui::MouseWheelUnit::Point, vec2(p.x as f32, p.y as f32) / ppp),
                };
                self.events.push(Event::MouseWheel { unit, delta, phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: self.modifiers });
            }
            WindowEvent::ModifiersChanged(m) => {
                let s = m.state();
                self.modifiers = Modifiers { alt: s.alt_key(), ctrl: s.control_key(), shift: s.shift_key(), mac_cmd: false, command: s.control_key() };
                self.events.push(Event::ModifiersChanged(self.modifiers));
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state == ElementState::Pressed;
                if let PhysicalKey::Code(code) = event.physical_key
                    && let Some(key) = key_of(code)
                {
                    self.events.push(Event::Key { key, physical_key: Some(key), pressed, repeat: event.repeat, modifiers: self.modifiers });
                }
                if let Some(text) = event.text.filter(|t| pressed && !self.modifiers.ctrl && t.chars().all(|c| !c.is_control())) {
                    self.events.push(Event::Text(text.to_string()));
                }
            }
            WindowEvent::DroppedFile(path) => self.app.open(path),
            WindowEvent::Focused(false) => {
                self.modifiers = Modifiers::NONE;
                self.events.push(Event::ModifiersChanged(self.modifiers));
            }
            _ => return,
        }
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }
}

fn cursor(c: egui::CursorIcon) -> winit::window::CursorIcon {
    use winit::window::CursorIcon as W;
    match c {
        egui::CursorIcon::PointingHand => W::Pointer,
        egui::CursorIcon::Text => W::Text,
        egui::CursorIcon::ResizeHorizontal | egui::CursorIcon::ResizeColumn => W::EwResize,
        egui::CursorIcon::Grab => W::Grab,
        egui::CursorIcon::Grabbing => W::Grabbing,
        _ => W::Default,
    }
}

fn key_of(code: KeyCode) -> Option<egui::Key> {
    use KeyCode as C;
    use egui::Key as K;
    Some(match code {
        C::ArrowLeft => K::ArrowLeft,
        C::ArrowRight => K::ArrowRight,
        C::ArrowUp => K::ArrowUp,
        C::ArrowDown => K::ArrowDown,
        C::PageUp => K::PageUp,
        C::PageDown => K::PageDown,
        C::Home => K::Home,
        C::End => K::End,
        C::Escape => K::Escape,
        C::Enter | C::NumpadEnter => K::Enter,
        C::Tab => K::Tab,
        C::Backspace => K::Backspace,
        C::Delete => K::Delete,
        C::Space => K::Space,
        C::KeyK => K::K,
        C::KeyS => K::S,
        C::KeyC => K::C,
        C::KeyA => K::A,
        C::KeyV => K::V,
        C::KeyX => K::X,
        C::KeyZ => K::Z,
        _ => return None,
    })
}

fn main() {
    let mut first = None;
    let mut tools = Tools::default();
    for a in std::env::args().skip(1) {
        if a == "--help" || a == "-h" {
            return println!("{HELP}");
        } else if let Some(f) = a.strip_prefix("--ffmpeg=") {
            tools.folder = Some(PathBuf::from(f));
        } else if a.starts_with("--") {
            return eprintln!("Not known: {a}\n{HELP}");
        } else {
            first = Some(PathBuf::from(a));
        }
    }
    let events = match EventLoop::<Msg>::with_user_event().build() {
        Ok(e) => e,
        Err(e) => return eprintln!("No window: {e}"),
    };
    events.set_control_flow(ControlFlow::Wait);
    let proxy = events.create_proxy();
    let sent: Sent = Arc::new(move |m| {
        proxy.send_event(m).ok();
    });
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut program = Program {
        app: App::new(tools, sent, first),
        window: None,
        card: None,
        ctx,
        events: Vec::new(),
        modifiers: Modifiers::NONE,
        pointer: None,
        start: Instant::now(),
        out: Shapes::default(),
        failed: None,
    };
    if let Err(e) = events.run_app(&mut program) {
        eprintln!("{e}");
    }
    if let Some(e) = program.failed {
        eprintln!("The window couldn't open: {e}");
    }
}
