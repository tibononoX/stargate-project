//! The window: the view drawn in it, the eye flown over its land, the shaders made again as their files change.
//!
//! Hold a mouse button and move to look round; W A S D by their places on the keyboard (Z Q S D on a French one) to go, Space and Ctrl up and down, Shift faster,
//! the wheel for the speed; Home back where the view was taken; V: as many frames as the card can, or the screen's own; F11 full screen, Escape to quit.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use draw::camera::Camera;
use draw::land::Land;
use draw::times::Times;
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, ElementState, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

use crate::card::{Asked, Card};
use crate::files::Folder;

/// How often the shaders' folder is looked at, and the title told anew.
const LOOK: Duration = Duration::from_millis(100);
const TELL: Duration = Duration::from_millis(500);

/// Half as wide as the game sees, degrees.
pub const WIDE: f32 = 45.75;

pub fn open(asked: Asked, shaders: Folder, files: Folder, view: &str) -> Result<(), String> {
    let mut app = App { asked, shaders, files, view: view.into(), running: None, failed: None };
    let events = EventLoop::new().map_err(|e| e.to_string())?;
    events.set_control_flow(ControlFlow::Poll);
    events.run_app(&mut app).map_err(|e| e.to_string())?;
    if let Some(r) = &app.running {
        println!("{}", r.title);
    }
    app.failed.map_or(Ok(()), Err)
}

struct App {
    asked: Asked,
    shaders: Folder,
    files: Folder,
    view: String,
    running: Option<Running>,
    failed: Option<String>,
}

struct Running {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    card: Card,
    land: Land,
    times: Option<Times>,
    first: Camera,
    eye: Camera,
    speed: f32,
    held: HashSet<KeyCode>,
    looking: bool,
    last: Instant,
    looked: Instant,
    seen: Option<SystemTime>,
    told: Instant,
    title: String,
    frames: u32,
}

impl Running {
    fn new(events: &ActiveEventLoop, asked: &Asked, shaders: &Folder, files: &Folder) -> Result<Running, String> {
        let size = winit::dpi::LogicalSize::new(1600.0, 900.0);
        let window = Arc::new(events.create_window(Window::default_attributes().with_title("Stargate: the land in Rust").with_inner_size(size)).map_err(|e| e.to_string())?);
        let (card, surface) = Card::for_window(asked, window.clone())?;
        let can = surface.get_capabilities(&card.adapter);
        // (The land's colours are as they are to be shown: a surface that leaves them so, if it has one.)
        let format = can.formats.iter().copied().find(|f| f.remove_srgb_suffix() == *f).or(can.formats.first().copied()).ok_or("the window takes no picture")?;
        let inner = window.inner_size();
        let mut config = surface.get_default_config(&card.adapter, inner.width.max(1), inner.height.max(1)).ok_or("the window is not the card's")?;
        config.format = format;
        config.present_mode = if std::env::args().any(|a| a == "--free") { wgpu::PresentMode::AutoNoVsync } else { wgpu::PresentMode::AutoVsync };
        surface.configure(&card.device, &config);
        let mut land = card.land(asked, shaders, files, format)?;
        land.resize(&card.device, &card.queue, [config.width, config.height])?;
        // (A view written out wide, to be turned in: seen as wide as the game has it.)
        let mut first = Camera::of(&land.view.halves[0].see);
        first.wide = first.wide.min(WIDE.to_radians().tan());
        if std::env::args().any(|a| a == "--full") {
            window.set_fullscreen(Some(Fullscreen::Borderless(None)));
        }
        let times = Times::new(&card.device, &card.queue);
        println!("{}; its passes: {}", card.name, land.made.iter().map(|(p, [r, c])| format!("{} {:.0} ms", p.name(), r + c)).collect::<Vec<_>>().join(", "));
        println!(
            "Hold a mouse button to look round; W A S D, Space and Ctrl to fly, Shift faster, the wheel for the speed; Home: back; V: no waiting for the screen; F11; Escape."
        );
        let now = Instant::now();
        let speed = (0.4 * land.height()).clamp(40.0, 20_000.0);
        Ok(Running {
            window,
            surface,
            config,
            card,
            land,
            times,
            first,
            eye: first,
            speed,
            held: HashSet::new(),
            looking: false,
            last: now,
            looked: now,
            seen: shaders.changed(),
            told: now,
            title: String::new(),
            frames: 0,
        })
    }

    /// The eye carried on by the keys that are held.
    fn fly(&mut self) {
        let dt = self.last.elapsed().as_secs_f32().min(0.1);
        self.last = Instant::now();
        let held = |k| f32::from(u8::from(self.held.contains(&k)));
        let by = self.speed * dt * if self.held.contains(&KeyCode::ShiftLeft) { 5.0 } else { 1.0 };
        let (right, up, ahead) = (held(KeyCode::KeyD) - held(KeyCode::KeyA), held(KeyCode::Space) - held(KeyCode::ControlLeft), held(KeyCode::KeyW) - held(KeyCode::KeyS));
        if right != 0.0 || up != 0.0 || ahead != 0.0 {
            self.eye.go(right * by, up * by, ahead * by);
        }
    }

    /// The shaders whose files changed made again, and how long that took from the moment they were saved.
    fn look(&mut self, shaders: &Folder) {
        if self.looked.elapsed() < LOOK {
            return;
        }
        self.looked = Instant::now();
        let changed = shaders.changed();
        if changed == self.seen {
            return;
        }
        self.seen = changed;
        let from = Instant::now();
        let (made, errors) = self.land.load(&self.card.device, shaders, &move || from.elapsed().as_secs_f64() * 1000.0);
        for e in &errors {
            eprintln!("{e}\n(drawn as before)");
        }
        if !made.is_empty() {
            let since = changed.and_then(|t| t.elapsed().ok()).unwrap_or_default();
            println!("{} made again, seen {:.2} s after it was saved", made.join(", "), since.as_secs_f64());
        }
    }

    fn draw(&mut self) -> Result<(), String> {
        use wgpu::CurrentSurfaceTexture as T;
        let frame = match self.surface.get_current_texture() {
            T::Success(t) | T::Suboptimal(t) => t,
            T::Timeout | T::Occluded => return Ok(()),
            T::Outdated | T::Lost => {
                self.surface.configure(&self.card.device, &self.config);
                return Ok(());
            }
            T::Validation => return Err("the window's picture was refused".into()),
        };
        self.land.look(&self.card.queue, &self.eye);
        let into = frame.texture.create_view(&Default::default());
        let mut encoder = self.card.device.create_command_encoder(&Default::default());
        self.land.draw(&mut encoder, Some(&into), self.times.as_mut());
        self.card.queue.submit([encoder.finish()]);
        if let Some(t) = &mut self.times {
            t.sent();
        }
        self.card.queue.present(frame);
        self.frames += 1;
        Ok(())
    }

    fn tell(&mut self, view: &str) {
        let since = self.told.elapsed();
        if since < TELL {
            return;
        }
        let land: f64 = self.times.iter().flat_map(|t| &t.last).filter(|(n, _)| *n != "sky").map(|(_, ms)| ms).sum();
        let title = format!(
            "Stargate: the land in Rust, {view}: {:.0} frames a second, the land {land:.1} ms, {} x {}, {}, {:.1} km up, {:.0} m/s",
            f64::from(self.frames) / since.as_secs_f64(),
            self.config.width,
            self.config.height,
            self.card.name,
            (self.land.height() + self.eye.at[1]) / 1000.0,
            self.speed
        );
        // (Told on the way out too, for a script that times the window.)
        self.window.set_title(&title);
        self.title = title;
        self.told = Instant::now();
        self.frames = 0;
    }

    fn pressed(&mut self, events: &ActiveEventLoop, key: KeyCode) {
        match key {
            KeyCode::Escape => events.exit(),
            KeyCode::Home => self.eye = self.first,
            KeyCode::F11 => self.window.set_fullscreen(if self.window.fullscreen().is_some() { None } else { Some(Fullscreen::Borderless(None)) }),
            KeyCode::KeyV => {
                self.config.present_mode = if self.config.present_mode == wgpu::PresentMode::AutoVsync { wgpu::PresentMode::AutoNoVsync } else { wgpu::PresentMode::AutoVsync };
                self.surface.configure(&self.card.device, &self.config);
            }
            _ => {}
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.running.is_none() {
            match Running::new(events, &self.asked, &self.shaders, &self.files) {
                Ok(r) => self.running = Some(r),
                Err(e) => {
                    self.failed = Some(e);
                    events.exit();
                }
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(r) = &mut self.running else { return };
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                (r.config.width, r.config.height) = (size.width, size.height);
                r.surface.configure(&r.card.device, &r.config);
                if let Err(e) = r.land.resize(&r.card.device, &r.card.queue, [size.width, size.height]) {
                    self.failed = Some(e);
                    events.exit();
                }
            }
            WindowEvent::Focused(false) => {
                r.held.clear();
                r.looking = false;
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    if event.state == ElementState::Pressed {
                        if r.held.insert(key) {
                            r.pressed(events, key);
                        }
                    } else {
                        r.held.remove(&key);
                    }
                }
            }
            WindowEvent::MouseInput { state, .. } => r.looking = state == ElementState::Pressed,
            WindowEvent::MouseWheel { delta, .. } => {
                let by = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 100.0,
                };
                r.speed = (r.speed * 1.2f32.powf(by)).clamp(1.0, 200_000.0);
            }
            WindowEvent::RedrawRequested => {
                r.fly();
                r.look(&self.shaders);
                if let Err(e) = r.draw() {
                    self.failed = Some(e);
                    events.exit();
                }
                r.tell(&self.view);
            }
            _ => {}
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: winit::event::DeviceId, event: DeviceEvent) {
        if let (Some(r), DeviceEvent::MouseMotion { delta: (x, y) }) = (&mut self.running, event)
            && r.looking
        {
            let each = 2.0 * r.eye.wide / r.config.width as f32;
            r.eye.yaw -= x as f32 * each;
            r.eye.pitch = (r.eye.pitch + y as f32 * each).clamp(-1.55, 1.55);
        }
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(r) = &self.running {
            r.window.request_redraw();
        }
    }
}
