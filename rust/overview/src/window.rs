//! The window: egui's frame drawn by the processor into the window's own picture (`paint`), only when what is shown changed or the owner did
//! something. The reader (`reader`) is a thread beside it.
use std::num::NonZeroU32;
use std::rc::Rc;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use egui::epaint::ClippedShape;
use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, ViewportId, pos2, vec2};
use overview::pages::{self, Asked, Shown};
use overview::paint::{Painter, Sheet, glass};
use overview::read::place::Place;
use overview::read::{machine, told};
use overview::reader;
use overview::view::View;
use ui::look;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::platform::windows::WindowAttributesExtWindows;
use winit::window::{Icon, ResizeDirection, Window, WindowId};

/// How far its corners are cut, units (the frame's own).
const CUT: f32 = 1.2;
/// The least time between two pictures while the pointer moves, ms: 30 a second.
const LEAST: u64 = 33;

type Surface = softbuffer::Surface<Rc<Window>, Rc<Window>>;

/// egui and its painter: a frame of what is shown laid out, then painted in a sheet if it differs from the one painted last.
struct Drawn {
    ctx: egui::Context,
    painter: Painter,
    last: (Vec<ClippedShape>, [usize; 2]),
}
/// When egui wants to lay out again, the pointer it asks for, whether there is anything new to paint.
struct Laid {
    again: Duration,
    pointer: egui::CursorIcon,
    new: bool,
}
impl Drawn {
    fn new() -> Drawn {
        let ctx = egui::Context::default();
        look::set(&ctx);
        // (Nothing fades in: each step of it would be a picture more.)
        ctx.all_styles_mut(|s| s.animation_time = 0.0);
        Drawn { ctx, painter: Painter::default(), last: Default::default() }
    }

    fn lay(&mut self, size: [usize; 2], mut raw: RawInput, v: &View, shown: &mut Shown, full: bool) -> Laid {
        let ppp = look::pixels_per_point(size.map(|s| s as u32));
        raw.screen_rect = Some(egui::Rect::from_min_size(Pos2::ZERO, vec2(size[0] as f32, size[1] as f32) / ppp));
        raw.viewport_id = ViewportId::ROOT;
        raw.viewports.entry(ViewportId::ROOT).or_default().native_pixels_per_point = Some(ppp);
        // (A letters' picture no wider than it must be: it is held in memory twice.)
        raw.max_texture_side = Some(1024);
        raw.focused = true;
        let mut out = self.ctx.run_ui(raw, |ui| pages::draw(ui, v, shown, full));
        // (New letters alone change nothing seen: what shows them is new too.)
        self.painter.take(&out.textures_delta);
        out.textures_delta.clear();
        let now = (std::mem::take(&mut out.shapes), size);
        let new = now != self.last;
        self.last = now;
        Laid { again: out.viewport_output.get(&ViewportId::ROOT).map_or(Duration::MAX, |v| v.repaint_delay), pointer: out.platform_output.cursor_icon, new }
    }

    fn paint(&self, sheet: &mut Sheet, full: bool) {
        let ppp = look::pixels_per_point(sheet.size.map(|s| s as u32));
        glass(sheet, if full { 0.0 } else { CUT * look::UNIT * ppp }, 2.0 * look::UNIT * ppp);
        self.painter.paint(sheet, &self.ctx.tessellate(self.last.0.clone(), ppp), ppp);
    }
}

/// Pictures of what is shown, no window opened.
pub struct Still {
    drawn: Drawn,
    pixels: Vec<u32>,
    size: [usize; 2],
}
impl Still {
    pub fn new(size: [usize; 2]) -> Still {
        Still { drawn: Drawn::new(), pixels: vec![0; size[0] * size[1]], size }
    }
    pub fn draw(&mut self, v: &View, shown: &Shown) {
        self.drawn.lay(self.size, RawInput::default(), v, &mut shown.clone(), false);
        self.drawn.paint(&mut Sheet { pixels: &mut self.pixels, size: self.size }, false);
    }
}
pub fn still(v: &View, shown: &Shown, size: [usize; 2]) -> Vec<u32> {
    let mut s = Still::new(size);
    // (Twice: egui knows how large some things are only once it has laid them.)
    s.draw(v, shown);
    s.draw(v, shown);
    s.pixels
}

struct Program {
    place: Place,
    drawn: Drawn,
    view: View,
    shown: Shown,
    ask: Sender<()>,
    window: Option<(Rc<Window>, Surface)>,
    events: Vec<Event>,
    modifiers: Modifiers,
    pointer: Option<Pos2>,
    edge: Option<ResizeDirection>,
    start: Instant,
    last: Instant,
    failed: Option<String>,
    /// A picture asked for by ourselves: any other is Windows' own, which wants it painted whatever it holds.
    ours: bool,
    /// The size its corners were last cut for: whole, none.
    cut: Option<[u32; 2]>,
}

pub fn run(place: Place, shown: Shown) {
    let events = match EventLoop::<View>::with_user_event().build() {
        Ok(e) => e,
        Err(e) => return eprintln!("No window: {e}"),
    };
    events.set_control_flow(ControlFlow::Wait);
    let (ask, asked) = channel();
    let (send, from) = (events.create_proxy(), place.clone());
    std::thread::spawn(move || {
        reader::run(&from, &asked, |v| {
            send.send_event(v).ok();
        });
    });
    let now = Instant::now();
    let mut program = Program {
        place,
        drawn: Drawn::new(),
        view: View::default(),
        shown,
        ask,
        window: None,
        events: Vec::new(),
        modifiers: Modifiers::NONE,
        pointer: None,
        edge: None,
        start: now,
        last: now,
        failed: None,
        ours: false,
        cut: None,
    };
    if let Err(e) = events.run_app(&mut program) {
        eprintln!("{e}");
    }
    if let Some(e) = program.failed {
        eprintln!("The window couldn't open: {e}");
    }
}

fn opened(events: &ActiveEventLoop) -> Result<(Rc<Window>, Surface), String> {
    let wanted = Window::default_attributes()
        .with_title("Stargate Galaxy Overview")
        .with_inner_size(winit::dpi::LogicalSize::new(1760.0, 1000.0))
        .with_min_inner_size(winit::dpi::LogicalSize::new(960.0, 560.0))
        .with_window_icon(Icon::from_rgba(crate::icon::rgba(32), 32, 32).ok())
        .with_taskbar_icon(Icon::from_rgba(crate::icon::rgba(64), 64, 64).ok())
        .with_decorations(false);
    let window = Rc::new(events.create_window(wanted).map_err(|e| e.to_string())?);
    let context = softbuffer::Context::new(window.clone()).map_err(|e| e.to_string())?;
    let surface = Surface::new(&context, window.clone()).map_err(|e| e.to_string())?;
    Ok((window, surface))
}

impl Program {
    fn size(&self) -> [u32; 2] {
        self.window.as_ref().map_or([1, 1], |(w, _)| w.inner_size().into())
    }
    fn again(&mut self) {
        self.ours = true;
        if let Some((w, _)) = &self.window {
            w.request_redraw();
        }
    }

    fn draw(&mut self, events: &ActiveEventLoop) {
        // (Until said otherwise at its end: a time to wake left in the past would have it wake without end.)
        events.set_control_flow(ControlFlow::Wait);
        let size = self.size();
        let Some((window, surface)) = &mut self.window else { return };
        let (Some(w), Some(h)) = (NonZeroU32::new(size[0]), NonZeroU32::new(size[1])) else { return };
        // (Asked of Windows: winit knows only of what went through it. What was pressed meanwhile is nothing's.)
        if machine::away() {
            self.events.clear();
            return;
        }
        let raw = RawInput { time: Some(self.start.elapsed().as_secs_f64()), events: std::mem::take(&mut self.events), ..Default::default() };
        let full = window.is_maximized();
        let pixels = size.map(|s| s as usize);
        let laid = self.drawn.lay(pixels, raw, &self.view, &mut self.shown, full);
        let ours = std::mem::take(&mut self.ours);
        // (Before it is painted: what is painted while the old shape holds is lost outside it.)
        let cut = (!full).then_some(size);
        let shaped = cut != self.cut;
        if shaped {
            // (Failed, it has square corners, dark.)
            machine::cut_corners(cut.map(|s| s.map(|s| s as i32)), (CUT * look::UNIT * look::pixels_per_point(size)) as i32).ok();
            self.cut = cut;
        }
        if laid.new || shaped || !ours {
            if surface.resize(w, h).is_err() {
                return;
            }
            let Ok(mut buffer) = surface.buffer_mut() else { return };
            self.drawn.paint(&mut Sheet { pixels: &mut buffer, size: pixels }, full);
            buffer.present().ok();
        }
        window.set_cursor(self.edge.map_or_else(|| cursor(laid.pointer), crate::edges::pointer));
        self.last = Instant::now();
        let window = window.clone();
        for a in std::mem::take(&mut self.shown.asked) {
            self.asked(events, &window, a);
        }
        // (A tip's delay, a menu opening: what egui itself asks. Never sooner than a picture's least time.)
        if laid.again < Duration::from_secs(60) {
            events.set_control_flow(ControlFlow::WaitUntil(self.last + laid.again.max(Duration::from_millis(LEAST))));
        }
    }

    fn asked(&mut self, events: &ActiveEventLoop, window: &Window, a: Asked) {
        match a {
            Asked::Drag => {
                window.drag_window().ok();
                // (Windows keeps the button while the window moves: egui is told it was let go.)
                self.events.push(Event::PointerButton { pos: self.pointer.unwrap_or(Pos2::ZERO), button: PointerButton::Primary, pressed: false, modifiers: self.modifiers });
            }
            Asked::PutAway => machine::put_away(),
            Asked::Full => window.set_maximized(!window.is_maximized()),
            Asked::Close => events.exit(),
            Asked::Claude => started("explorer.exe", &["claude://code/needs-input"]),
            Asked::Launcher => {
                let file = self.place.repo.join(".claude/worktrees/rust-conversion/rust/tools/launcher.ps1");
                started("powershell.exe", &["-NoProfile", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-File", &file.to_string_lossy()]);
            }
            Asked::Settle(id) => {
                told::put_away(&self.place.told, &id).ok();
                self.ask.send(()).ok();
            }
        }
    }
}

/// A program started, with no console of its own, and left to itself.
fn started(program: &str, args: &[&str]) {
    use std::os::windows::process::CommandExt;
    std::process::Command::new(program).args(args).creation_flags(0x0800_0000).spawn().ok();
}

impl ApplicationHandler<View> for Program {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        match opened(events) {
            Ok(w) => self.window = Some(w),
            Err(e) => {
                self.failed = Some(e);
                events.exit();
            }
        }
    }

    fn new_events(&mut self, _: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::ResumeTimeReached { .. }) {
            self.again();
        }
    }

    /// What is read has changed.
    fn user_event(&mut self, _: &ActiveEventLoop, v: View) {
        if v.waits.len() != self.view.waits.len()
            && let Some((w, _)) = &self.window
        {
            // (Said on the taskbar too, for when it is put away.)
            w.set_title(&if v.waits.is_empty() { "Stargate Galaxy Overview".into() } else { format!("{} wait for you, Stargate Galaxy Overview", v.waits.len()) });
        }
        self.view = v;
        self.again();
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let size = self.size();
        let ppp = look::pixels_per_point(size);
        match event {
            WindowEvent::CloseRequested => return events.exit(),
            WindowEvent::RedrawRequested => return self.draw(events),
            WindowEvent::Focused(f) => {
                // (Come back to: what is read is made fresh at once.)
                if f {
                    self.ask.send(()).ok();
                }
                self.modifiers = Modifiers::NONE;
                self.events.push(Event::ModifiersChanged(self.modifiers));
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {}
            WindowEvent::CursorMoved { position, .. } => {
                let full = self.window.as_ref().is_some_and(|(w, _)| w.is_maximized());
                self.edge = (!full).then(|| crate::edges::edge((position.x, position.y), (f64::from(size[0]), f64::from(size[1])), f64::from(CUT * look::UNIT * ppp))).flatten();
                let at = pos2(position.x as f32 / ppp, position.y as f32 / ppp);
                self.pointer = Some(at);
                self.events.push(Event::PointerMoved(at));
                if self.last.elapsed() < Duration::from_millis(LEAST) {
                    return events.set_control_flow(ControlFlow::WaitUntil(self.last + Duration::from_millis(LEAST)));
                }
            }
            WindowEvent::CursorLeft { .. } => {
                (self.pointer, self.edge) = (None, None);
                self.events.push(Event::PointerGone);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if let (Some((w, _)), Some(e), ElementState::Pressed, MouseButton::Left) = (&self.window, self.edge, state, button) {
                    w.drag_resize_window(e).ok();
                    return;
                }
                let button = if button == MouseButton::Right { PointerButton::Secondary } else { PointerButton::Primary };
                self.events.push(Event::PointerButton { pos: self.pointer.unwrap_or(Pos2::ZERO), button, pressed: state == ElementState::Pressed, modifiers: self.modifiers });
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (unit, delta) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (egui::MouseWheelUnit::Line, vec2(x, y)),
                    MouseScrollDelta::PixelDelta(p) => (egui::MouseWheelUnit::Point, vec2(p.x as f32, p.y as f32) / ppp),
                };
                self.events.push(Event::MouseWheel { unit, delta, phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: self.modifiers });
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key
                    && let Some(key) = ui::input::key_of(&format!("{code:?}"))
                {
                    self.events.push(Event::Key { key, physical_key: Some(key), pressed: event.state == ElementState::Pressed, repeat: event.repeat, modifiers: self.modifiers });
                }
            }
            _ => return,
        }
        self.again();
    }
}

fn cursor(c: egui::CursorIcon) -> winit::window::CursorIcon {
    match c {
        egui::CursorIcon::PointingHand => winit::window::CursorIcon::Pointer,
        _ => winit::window::CursorIcon::Default,
    }
}
