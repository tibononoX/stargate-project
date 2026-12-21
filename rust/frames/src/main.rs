//! `frames [video] [--ffmpeg=<folder>]`: the frame tiles alone in a window of their own (docs/systems/frame-tiles.md), until the editor to
//! come holds them, in a window of ours from edge to edge (chrome.rs); no console beside it, built for use (`--release`). Drawn only when
//! something changed: a key, the mouse, or the tool's threads asking egui for a frame (a picture decoded).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod chrome;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, ViewportId, pos2, vec2};
use frames::FrameTiles;
use frames::probe::Tools;
use packet::screens::Shapes;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{ResizeDirection, Window, WindowId};

const HELP: &str = "frames [video] [--ffmpeg=<the folder of ffmpeg.exe and ffprobe.exe>] [--resources=<folder>]\n  A video's frames as tiles. ffmpeg and ffprobe \
                    from the PATH, or that folder. Frames flagged with a label go to the show's resources: show-resources beside the repository, or that folder.";

struct Card {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    screens: draw::screens::Screens,
    /// Whether the window shows what lies behind its cut corners (a DirectX 12 picture composed by Windows); else they are the ground's.
    see_through: bool,
}

impl Card {
    /// DirectX 12 first, whose picture Windows can compose with what lies behind; else what the computer has.
    fn new(window: Arc<Window>) -> Result<Card, String> {
        Card::on(window.clone(), wgpu::Backends::DX12).or_else(|_| Card::on(window, wgpu::Backends::PRIMARY))
    }

    fn on(window: Arc<Window>, backends: wgpu::Backends) -> Result<Card, String> {
        let mut wanted = wgpu::InstanceDescriptor::new_without_display_handle();
        wanted.backends = backends;
        wanted.backend_options.dx12.presentation_system = wgpu::Dx12SwapchainKind::DxgiFromVisual;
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
        // (egui's colours come premultiplied, and the screens' blending keeps them so.)
        let see_through = can.alpha_modes.contains(&wgpu::CompositeAlphaMode::PreMultiplied);
        if see_through {
            config.alpha_mode = wgpu::CompositeAlphaMode::PreMultiplied;
        }
        surface.configure(&device, &config);
        let screens = draw::screens::Screens::new(&device, format);
        Ok(Card { device, queue, surface, config, screens, see_through })
    }
}

struct Program {
    tiles: FrameTiles,
    window: Option<Arc<Window>>,
    card: Option<Card>,
    ctx: egui::Context,
    events: Vec<Event>,
    modifiers: Modifiers,
    pointer: Option<Pos2>,
    /// The pointer's place in pixels, and the window's edge it would size it by.
    at: (f64, f64),
    edge: Option<ResizeDirection>,
    start: Instant,
    out: Shapes,
    failed: Option<String>,
}

impl Program {
    fn ppp(&self) -> f32 {
        self.card.as_ref().map_or(1.0, |c| ui::look::pixels_per_point([c.config.width, c.config.height]))
    }

    /// The edge the pointer is on, if the window can be sized (not while it takes the whole screen).
    fn sizing_edge(&self) -> Option<ResizeDirection> {
        let (w, c) = (self.window.as_ref()?, self.card.as_ref()?);
        if w.is_maximized() {
            return None;
        }
        chrome::edge(self.at, (f64::from(c.config.width), f64::from(c.config.height)), f64::from(chrome::CUT * self.ppp()))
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
        let tiles = &mut self.tiles;
        let whole = window.is_maximized();
        let mut asked = None;
        let mut full = self.ctx.run_ui(raw, |ui| asked = chrome::window(ui, whole, |ui| tiles.ui(ui)));
        let prims = self.ctx.tessellate(std::mem::take(&mut full.shapes), full.pixels_per_point);
        self.out.clear();
        ui::shapes::fill(&mut self.out, &prims, &full.textures_delta, full.pixels_per_point);
        full.textures_delta.clear();
        let into = frame.texture.create_view(&Default::default());
        let mut encoder = card.device.create_command_encoder(&Default::default());
        let g = ui::look::GROUND;
        let clear =
            if card.see_through { wgpu::Color::TRANSPARENT } else { wgpu::Color { r: f64::from(g.r()) / 255.0, g: f64::from(g.g()) / 255.0, b: f64::from(g.b()) / 255.0, a: 1.0 } };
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
        window.set_cursor(self.edge.map_or_else(|| cursor(full.platform_output.cursor_icon), chrome::sizing));
        match asked {
            Some(chrome::Asked::Drag) => {
                window.drag_window().ok();
                // (Windows keeps the button while the window moves: egui is told it was let go.)
                self.events.push(Event::PointerButton { pos: self.pointer.unwrap_or(Pos2::ZERO), button: PointerButton::Primary, pressed: false, modifiers: self.modifiers });
            }
            Some(chrome::Asked::Away) => window.set_minimized(true),
            Some(chrome::Asked::Full) => window.set_maximized(!whole),
            Some(chrome::Asked::Close) => return events.exit(),
            None => {}
        }
        let again = full.viewport_output.get(&ViewportId::ROOT).map_or(Duration::MAX, |v| v.repaint_delay);
        if again.is_zero() {
            window.request_redraw();
        } else if again < Duration::from_secs(60) {
            events.set_control_flow(ControlFlow::WaitUntil(Instant::now() + again));
        }
    }
}

impl ApplicationHandler for Program {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        use winit::platform::windows::WindowAttributesExtWindows;
        let attributes = Window::default_attributes()
            .with_title("Frame tiles")
            .with_inner_size(winit::dpi::LogicalSize::new(1600.0, 960.0))
            .with_min_inner_size(winit::dpi::LogicalSize::new(900.0, 560.0))
            .with_decorations(false)
            .with_transparent(true)
            .with_no_redirection_bitmap(true);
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

    /// egui asked for a frame, from a thread of the tool.
    fn user_event(&mut self, _: &ActiveEventLoop, (): ()) {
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
                self.at = (position.x, position.y);
                self.edge = self.sizing_edge();
                if let (Some(w), Some(e)) = (&self.window, self.edge) {
                    w.set_cursor(chrome::sizing(e));
                }
                let at = pos2(position.x as f32 / ppp, position.y as f32 / ppp);
                self.pointer = Some(at);
                self.events.push(Event::PointerMoved(at));
            }
            WindowEvent::CursorLeft { .. } => {
                self.pointer = None;
                self.edge = None;
                self.events.push(Event::PointerGone);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if let (Some(w), Some(e), ElementState::Pressed, MouseButton::Left) = (&self.window, self.edge, state, button) {
                    w.drag_resize_window(e).ok();
                    return;
                }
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
            WindowEvent::DroppedFile(path) => self.tiles.open(path),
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
        C::KeyF => K::F,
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
    let mut resources = None;
    for a in std::env::args().skip(1) {
        if a == "--help" || a == "-h" {
            return println!("{HELP}");
        } else if let Some(f) = a.strip_prefix("--ffmpeg=") {
            tools.folder = Some(PathBuf::from(f));
        } else if let Some(f) = a.strip_prefix("--resources=") {
            resources = Some(PathBuf::from(f));
        } else if a.starts_with("--") {
            return eprintln!("Not known: {a}\n{HELP}");
        } else {
            first = Some(PathBuf::from(a));
        }
    }
    let events = match EventLoop::with_user_event().build() {
        Ok(e) => e,
        Err(e) => return eprintln!("No window: {e}"),
    };
    events.set_control_flow(ControlFlow::Wait);
    let proxy = events.create_proxy();
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    // (A frame asked for at once wakes the loop; one asked for later is read from the frame's own output, in `draw`.)
    ctx.set_request_repaint_callback(move |asked| {
        if asked.delay.is_zero() {
            proxy.send_event(()).ok();
        }
    });
    let mut tiles = FrameTiles::new(&ctx, tools, first);
    if let Some(r) = resources {
        tiles.set_resources(r);
    }
    let mut program = Program {
        tiles,
        window: None,
        card: None,
        ctx,
        events: Vec::new(),
        modifiers: Modifiers::NONE,
        pointer: None,
        at: (0.0, 0.0),
        edge: None,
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
