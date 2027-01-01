//! The launcher's window: its page painted by the processor (`painted`), only when what is shown has changed or the player did something.
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, ViewportId, pos2, vec2};
use launcher::brings::{Fault, Way};
use launcher::folders::{self, Which};
use launcher::home::Home;
use launcher::marks::{self, TITLE};
use launcher::page::{self, Asked, PIXELS, Runs, SIZE, Shown};
use launcher::runs::{self, Answer};
use launcher::site::Web;
use launcher::work::{At, Do, Offer, Say, State, Work, offered};
use painted::icon;
use painted::paint::{Kept, Painter};
use ui::look::{self, UNIT};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::platform::windows::WindowAttributesExtWindows;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{Icon, Window, WindowId};

const CUT: f32 = 1.2;
/// The least time between two pictures, ms; and between two looks at what comes.
const LEAST: u64 = 16;
const LOOKS: u64 = 100;

type Surface = softbuffer::Surface<Rc<Window>, Rc<Window>>;

struct Drawn {
    ctx: egui::Context,
    painter: Painter,
    kept: Kept,
}
impl Drawn {
    fn new() -> Drawn {
        let ctx = egui::Context::default();
        look::set(&ctx);
        ctx.all_styles_mut(|s| (s.animation_time, s.visuals.text_cursor.blink) = (0.0, false));
        Drawn { ctx, painter: Painter::default(), kept: Kept::default() }
    }
    /// How many pixels a point of egui's is.
    fn ppp(size: [usize; 2]) -> f32 {
        (size[0] as f32 / SIZE[0]).min(size[1] as f32 / SIZE[1]) / UNIT
    }
    /// When egui wants to lay out again, the pointer it asks for, whether there is anything new to paint.
    fn lay(&mut self, size: [usize; 2], mut raw: RawInput, s: &State, way: [u64; 2], shown: &mut Shown) -> (Duration, egui::CursorIcon, bool) {
        let ppp = Drawn::ppp(size);
        raw.screen_rect = Some(egui::Rect::from_min_size(Pos2::ZERO, vec2(size[0] as f32, size[1] as f32) / ppp));
        raw.viewport_id = ViewportId::ROOT;
        raw.viewports.entry(ViewportId::ROOT).or_default().native_pixels_per_point = Some(ppp);
        raw.max_texture_side = Some(1024);
        raw.focused = true;
        let mut out = self.ctx.run_ui(raw, |ui| page::draw(ui, s, way, shown));
        self.painter.take(&out.textures_delta);
        out.textures_delta.clear();
        look::fade(&self.ctx, &mut out.shapes);
        let new = self.kept.take(std::mem::take(&mut out.shapes), Vec::new(), size, [CUT * UNIT * ppp, 2.0 * UNIT * ppp], ppp);
        (out.viewport_output.get(&ViewportId::ROOT).map_or(Duration::MAX, |v| v.repaint_delay), out.platform_output.cursor_icon, new)
    }
    fn paint(&mut self, pixels: &mut [u32], size: [usize; 2]) {
        self.kept.paint(&self.painter, &self.ctx, pixels, Drawn::ppp(size));
    }
}
/// A picture of it, no window opened: for who looks, and the tests. `press`: pressed there before it, units.
pub fn still(s: &State, way: [u64; 2], shown: &Shown, size: [usize; 2], press: Option<[f32; 2]>) -> Vec<u32> {
    let (mut d, mut shown, mut pixels) = (Drawn::new(), shown.clone(), vec![0; size[0] * size[1]]);
    let press = press.map(|p| pos2(p[0], p[1]) * UNIT);
    let button = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    for k in 0..if press.is_some() { 6 } else { 2 } {
        let events = match (k, press) {
            (2, Some(p)) => vec![Event::PointerMoved(p), button(p, true)],
            (3, Some(p)) => vec![button(p, false)],
            _ => Vec::new(),
        };
        d.lay(size, RawInput { time: Some(0.1 * f64::from(k)), events, ..RawInput::default() }, s, way, &mut shown);
        d.paint(&mut pixels, size);
    }
    pixels
}

/// What the window hears of the threads beside it.
enum Heard {
    Work(Say),
    /// The folder picked; none, Windows' own window was closed.
    Picked(Which, Option<PathBuf>),
    /// The games that can be picked.
    Offered(Vec<Offer>),
    /// What the site had of the player's runs deleted, or why not.
    Forgotten(Result<(), Fault>),
}

struct Program {
    drawn: Drawn,
    state: State,
    shown: Shown,
    way: Arc<Way>,
    ask: Sender<Do>,
    send: EventLoopProxy<Heard>,
    window: Option<(Rc<Window>, Surface)>,
    events: Vec<Event>,
    pointer: Option<Pos2>,
    held: Modifiers,
    start: Instant,
    last: Instant,
    failed: Option<String>,
    remove: bool,
    home: Home,
    /// The site, for the player's runs; its address.
    web: Arc<Web>,
    site: String,
}
/// What is asked of the site is ended as the window closes, waited for so long.
const CLOSES: Duration = Duration::from_secs(3);
/// Whether the player asked for it all to be removed.
pub fn run(work: Work, web: Arc<Web>, address: &str) -> Result<bool, String> {
    let events = EventLoop::<Heard>::with_user_event().build().map_err(|e| e.to_string())?;
    events.set_control_flow(ControlFlow::Wait);
    let (ask, asked) = channel();
    let (send, way) = (events.create_proxy(), work.way.clone());
    let (says, installed) = (send.clone(), work.installed());
    let (tells, site, home, key) = (send.clone(), work.site.clone(), work.home.clone(), work.key.clone());
    let own = home.clone();
    let mut answer = Answer::of(&own);
    let asks = installed && answer.open();
    if asks {
        answer.seen();
        answer.keep(&own).ok();
    }
    // (Beside what is brought: neither waits for the other.)
    std::thread::spawn(move || _ = tells.send_event(Heard::Offered(offered(site.as_ref(), &home, &key))));
    let worker = std::thread::spawn(move || work.run(&asked, &|s| _ = says.send_event(Heard::Work(s))));
    let now = Instant::now();
    let shown = Shown { installed, runs: Runs::of(&answer, runs::any(&own), asks), ..Shown::default() };
    let mut program = Program {
        drawn: Drawn::new(),
        state: State::default(),
        shown,
        way,
        ask,
        send,
        window: None,
        events: Vec::new(),
        pointer: None,
        held: Modifiers::NONE,
        start: now,
        last: now,
        failed: None,
        remove: false,
        home: own,
        web,
        site: address.trim_end_matches('/').into(),
    };
    events.run_app(&mut program).map_err(|e| e.to_string())?;
    // (What is being written is ended first: what came of a file is kept for the next time.)
    program.way.stop.store(true, Ordering::Relaxed);
    let Program { ask, failed, remove, state, window, .. } = program;
    drop(ask);
    // (Nothing answers in it any more.)
    window.iter().for_each(|(w, _)| w.set_visible(false));
    // (While the game is played nothing is written: its end is not waited for.)
    if state.at != At::Playing {
        // (What moves is put back or ended; a site that says nothing is not waited for: cut anywhere, what is here stays whole.)
        let end = Instant::now() + CLOSES;
        while !worker.is_finished() && (state.at == At::Moving || Instant::now() < end) {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    failed.map_or(Ok(remove), Err)
}

fn opened(events: &ActiveEventLoop) -> Result<(Rc<Window>, Surface), String> {
    let picture = |size| Icon::from_rgba(icon::rgba(size, page::icon), size as u32, size as u32).ok();
    let wanted = Window::default_attributes()
        .with_title(TITLE)
        .with_inner_size(LogicalSize::new(SIZE[0] * PIXELS, SIZE[1] * PIXELS))
        .with_resizable(false)
        .with_window_icon(picture(32))
        .with_taskbar_icon(picture(64))
        .with_decorations(false)
        .with_transparent(true);
    let window = Rc::new(events.create_window(wanted).map_err(|e| e.to_string())?);
    // (In the middle of its screen; a screen smaller than it has the whole of it all the same.)
    if let Some(m) = window.current_monitor() {
        let (screen, own) = (m.size(), window.outer_size());
        let (fits_x, fits_y) = (f64::from(screen.width) * 0.96 / f64::from(own.width), f64::from(screen.height) * 0.9 / f64::from(own.height));
        let by = fits_x.min(fits_y).min(1.0);
        let size = winit::dpi::PhysicalSize::new((f64::from(own.width) * by) as u32, (f64::from(own.height) * by) as u32);
        if by < 1.0 {
            _ = window.request_inner_size(size);
        }
        let at = m.position();
        window.set_outer_position(winit::dpi::PhysicalPosition::new(at.x + (screen.width.saturating_sub(size.width) / 2) as i32, at.y + (screen.height.saturating_sub(size.height) / 2) as i32));
    }
    let context = softbuffer::Context::new(window.clone()).map_err(|e| e.to_string())?;
    let surface = Surface::new(&context, window.clone()).map_err(|e| e.to_string())?;
    Ok((window, surface))
}

impl Program {
    fn again(&self) {
        if let Some((w, _)) = &self.window {
            w.request_redraw();
        }
    }
    fn draw(&mut self, events: &ActiveEventLoop) {
        events.set_control_flow(ControlFlow::Wait);
        let Some((window, surface)) = &mut self.window else { return };
        let size: [u32; 2] = window.inner_size().into();
        let (Some(w), Some(h)) = (NonZeroU32::new(size[0]), NonZeroU32::new(size[1])) else { return };
        let raw = RawInput { time: Some(self.start.elapsed().as_secs_f64()), events: std::mem::take(&mut self.events), ..Default::default() };
        let way = [&self.way.came, &self.way.of].map(|n| n.load(Ordering::Relaxed));
        let pixels = size.map(|s| s as usize);
        let (again, pointer, _) = self.drawn.lay(pixels, raw, &self.state, way, &mut self.shown);
        if surface.resize(w, h).is_err() {
            return;
        }
        let Ok(mut buffer) = surface.buffer_mut() else { return };
        if buffer.age() != 1 {
            self.drawn.kept.all();
        }
        self.drawn.paint(&mut buffer, pixels);
        buffer.present().ok();
        window.set_cursor(if pointer == egui::CursorIcon::PointingHand { winit::window::CursorIcon::Pointer } else if pointer == egui::CursorIcon::Text { winit::window::CursorIcon::Text } else { winit::window::CursorIcon::Default });
        self.last = Instant::now();
        let window = window.clone();
        for a in std::mem::take(&mut self.shown.asked) {
            self.asked(events, &window, a);
        }
        // (While something comes, how far it is; a tip's delay, which egui asks.)
        let looks = if matches!(self.state.at, At::Coming | At::Moving) { Duration::from_millis(LOOKS) } else { Duration::MAX };
        let next = again.max(Duration::from_millis(LEAST)).min(looks);
        if next < Duration::from_secs(60) {
            events.set_control_flow(ControlFlow::WaitUntil(self.last + next));
        }
    }
    fn asked(&mut self, events: &ActiveEventLoop, window: &Window, a: Asked) {
        match a {
            Asked::Drag => {
                window.drag_window().ok();
                // (Windows keeps the button while the window moves: egui is told it was let go.)
                self.events.push(Event::PointerButton { pos: self.pointer.unwrap_or(Pos2::ZERO), button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
            }
            Asked::PutAway => window.set_minimized(true),
            Asked::Close => events.exit(),
            Asked::Work(d) => _ = self.ask.send(d),
            Asked::Open(which) => {
                let folder = &self.shown.places[which as usize];
                std::fs::create_dir_all(folder).ok();
                marks::show(folder);
            }
            Asked::Choose(which) => {
                let (send, now) = (self.send.clone(), self.shown.places[which as usize].clone());
                let over = match window.window_handle().map(|h| h.as_raw()) {
                    Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
                    _ => 0,
                };
                self.shown.choosing = true;
                // (Beside it: Windows' own window holds the thread it is opened by.)
                std::thread::spawn(move || {
                    let title = if which == Which::Game { "Where the game goes" } else { "Where your own files are kept" };
                    _ = send.send_event(Heard::Picked(which, marks::picked(title, &now, over)));
                });
            }
            Asked::Remove => {
                self.remove = true;
                events.exit();
            }
            Asked::Erase => {
                self.shown.word = Some(match self.home.erases(self.shown.branch) {
                    Ok(()) => "Your save is erased: the next start is a new game".into(),
                    Err(e) => format!("Your save couldn't be erased: {e}"),
                });
                self.shown.save = self.home.has_save(self.shown.branch);
                self.again();
            }
            Asked::Answer { yes, name } => self.answers(|a| {
                a.named(&name);
                a.says(yes, runs::now())
            }),
            Asked::Name(name) => {
                self.answers(|a| {
                    a.named(&name);
                    Some(())
                });
                let (web, home) = (self.web.clone(), self.home.clone());
                // (What the site has is known by its new name at once.)
                std::thread::spawn(move || runs::alone(&home, true).map(|_held| runs::send(&home, web.as_ref())));
            }
            Asked::Forget => {
                let (web, home, send) = (self.web.clone(), self.home.clone(), self.send.clone());
                std::thread::spawn(move || _ = send.send_event(Heard::Forgotten(runs::forget(&home, web.as_ref()))));
            }
            Asked::Sent => {
                let folder = runs::folder(&self.home, self.shown.branch);
                std::fs::create_dir_all(&folder).ok();
                marks::show(&folder);
            }
            Asked::Privacy => marks::goes(&format!("{}/galaxy/privacy", self.site)),
        }
    }
    /// What the player says of their runs, kept before it is shown: one that can't be kept is no yes.
    fn answers(&mut self, says: impl FnOnce(&mut Answer) -> Option<()>) {
        let mut a = Answer::of(&self.home);
        let done = says(&mut a).ok_or("Windows gave no number by chance".to_string()).and_then(|()| a.keep(&self.home).map_err(|e| e.to_string()));
        if let Err(e) = done {
            self.shown.word = Some(format!("Your answer couldn't be kept: {e}"));
            a = Answer::of(&self.home);
        }
        self.shown.runs = Runs::of(&a, runs::any(&self.home), false);
        self.again();
    }
}
impl Program {
    /// Not installed yet, it is only where it will go; else it is moved.
    fn picked(&mut self, which: Which, picked: Option<PathBuf>) {
        self.shown.choosing = false;
        let Some(picked) = picked else { return };
        self.shown.word = None;
        match folders::taken(which, &picked, &self.shown.places[1 - which as usize]) {
            Err(e) => self.shown.word = Some(e),
            Ok(folder) if !self.shown.installed => {
                self.shown.free[which as usize] = folders::free(&folder);
                self.shown.places[which as usize] = folder;
            }
            Ok(folder) => _ = self.ask.send(Do::Move(which, folder)),
        }
    }
    fn says(&mut self, events: &ActiveEventLoop, say: Say) {
        match say {
            Say::Over => events.exit(),
            Say::State(s) => {
                // (Out of sight while one plays; back in front once the game is over.)
                if let Some((w, _)) = &self.window
                    && (s.at == At::Playing) != (self.state.at == At::Playing)
                {
                    w.set_visible(s.at != At::Playing);
                    if s.at != At::Playing {
                        w.focus_window();
                        self.shown.runs.any = runs::any(&self.home);
                    }
                }
                if let Some(places) = s.places.clone().filter(|p| *p != self.shown.places) {
                    self.shown.free = places.each_ref().map(|p| folders::free(p));
                    self.shown.places = places;
                }
                (self.shown.word, self.shown.branch, self.shown.erasing) = (None, s.branch, false);
                self.shown.save = self.home.has_save(s.branch);
                self.state = s;
            }
        }
    }
}
impl ApplicationHandler<Heard> for Program {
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
    fn user_event(&mut self, events: &ActiveEventLoop, heard: Heard) {
        match heard {
            Heard::Work(say) => self.says(events, say),
            Heard::Picked(which, folder) => self.picked(which, folder),
            Heard::Offered(all) => self.shown.offered = all,
            Heard::Forgotten(done) => {
                self.shown.word = Some(match done {
                    Ok(()) => "Everything the site had of your games is deleted".into(),
                    Err(Fault::Disk(e)) => format!("This computer's disk: {e}"),
                    Err(_) => "The site can't be reached: nothing is deleted yet. Try again later".into(),
                });
                self.shown.runs.any = runs::any(&self.home);
            }
        }
        self.again();
    }
    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some((window, _)) = &self.window else { return };
        let ppp = Drawn::ppp(<[u32; 2]>::from(window.inner_size()).map(|s| s as usize)).max(0.01);
        match event {
            WindowEvent::CloseRequested => return events.exit(),
            WindowEvent::RedrawRequested => return self.draw(events),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } | WindowEvent::Focused(_) => {}
            WindowEvent::CursorMoved { position, .. } => {
                let at = pos2(position.x as f32 / ppp, position.y as f32 / ppp);
                self.pointer = Some(at);
                self.events.push(Event::PointerMoved(at));
                if self.last.elapsed() < Duration::from_millis(LEAST) {
                    return events.set_control_flow(ControlFlow::WaitUntil(self.last + Duration::from_millis(LEAST)));
                }
            }
            WindowEvent::CursorLeft { .. } => {
                // (Where it was is kept: a press may be told just after, with no place of its own.)
                self.events.push(Event::PointerGone);
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                self.events.push(Event::PointerButton { pos: self.pointer.unwrap_or(Pos2::ZERO), button: PointerButton::Primary, pressed: state == ElementState::Pressed, modifiers: Modifiers::NONE });
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (unit, delta) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (egui::MouseWheelUnit::Line, vec2(x, y)),
                    MouseScrollDelta::PixelDelta(p) => (egui::MouseWheelUnit::Point, vec2(p.x as f32, p.y as f32) / ppp),
                };
                self.events.push(Event::MouseWheel { unit, delta, phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: Modifiers::NONE });
            }
            WindowEvent::KeyboardInput { event, .. } => {
                // (What is written, whatever the keyboard; with Ctrl or Alt alone it is an order. AltGr is both.)
                if let Some(text) = event.text.as_ref().filter(|t| event.state == ElementState::Pressed && self.held.ctrl == self.held.alt && !t.chars().any(char::is_control)) {
                    self.events.push(Event::Text(text.to_string()));
                }
                let key = match event.physical_key {
                    winit::keyboard::PhysicalKey::Code(code) => ui::input::key_of(&format!("{code:?}")),
                    _ => None,
                };
                let Some(key) = key else { return self.again() };
                let modifiers = self.held;
                self.events.push(Event::Key { key, physical_key: Some(key), pressed: event.state == ElementState::Pressed, repeat: event.repeat, modifiers });
            }
            WindowEvent::ModifiersChanged(m) => {
                let m = m.state();
                self.held = Modifiers { alt: m.alt_key(), ctrl: m.control_key(), shift: m.shift_key(), mac_cmd: false, command: m.control_key() };
                return;
            }
            _ => return,
        }
        self.again();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Another version out: Play is the one here still, Update under the menu brings the other, and is nowhere else.
    #[test]
    fn an_update_is_asked_for_by_its_own_button() {
        let pressed = |s: &State, at: [f32; 2]| {
            let (mut d, mut shown, mut asked) = (Drawn::new(), Shown { settings: true, ..Shown::default() }, vec![]);
            let at = pos2(at[0], at[1]) * UNIT;
            let button = |pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
            for (k, events) in [vec![], vec![Event::PointerMoved(at)], vec![button(true)], vec![button(false)]].into_iter().enumerate() {
                d.lay([1080, 645], RawInput { time: Some(k as f64 * 0.1), events, ..RawInput::default() }, s, [0, 0], &mut shown);
                asked.append(&mut shown.asked);
            }
            asked
        };
        let none = State { at: At::Ready, ..State::default() };
        let out = State { next: Some(("0.3.0".into(), 0, vec![])), ..none.clone() };
        let (play, update) = ([page::BRANCH[0], page::BRANCH[1] - 4.3], [page::BRANCH[0], page::BRANCH[1] + 3.45]);
        assert_eq!((pressed(&out, play), pressed(&out, update)), (vec![Asked::Work(Do::Play(None))], vec![Asked::Work(Do::Update)]));
        assert_eq!((pressed(&none, play), pressed(&none, update)), (vec![Asked::Work(Do::Play(None))], vec![]));
    }

    /// A seed written and chosen is played, figures alone taken; none written, nothing is; the save chosen, it is the save's.
    #[test]
    fn a_seed_is_written_and_played() {
        let (mut d, mut shown) = (Drawn::new(), Shown { settings: true, ..Shown::default() });
        let s = State { at: At::Ready, ..State::default() };
        let button = |at: [f32; 2], pressed| Event::PointerButton { pos: pos2(at[0], at[1]) * UNIT, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        let mut k = 0.0;
        let mut goes = |shown: &mut Shown, events: Vec<Event>| {
            k += 0.1;
            d.lay([1080, 645], RawInput { time: Some(k), events, ..RawInput::default() }, &s, [0, 0], shown);
            std::mem::take(&mut shown.asked)
        };
        let clicked = |at: [f32; 2]| [vec![Event::PointerMoved(pos2(at[0], at[1]) * UNIT)], vec![button(at, true)], vec![button(at, false)]];
        let play = [page::BRANCH[0], page::BRANCH[1] - 4.3];
        let mut presses = |shown: &mut Shown, at: [f32; 2]| clicked(at).into_iter().flat_map(|e| goes(shown, e)).collect::<Vec<Asked>>();
        presses(&mut shown, [60.0, 40.0]);
        assert_eq!(presses(&mut shown, play), [Asked::Work(Do::Play(None))]);
        shown.custom = true;
        assert!(presses(&mut shown, play).is_empty() && shown.word.is_some(), "none written");
        shown.seed = "64x38 09".into();
        assert_eq!((presses(&mut shown, play), shown.seed.as_str()), (vec![Asked::Work(Do::Play(Some(643_809)))], "643809"));
        shown.custom = false;
        assert_eq!(presses(&mut shown, play), [Asked::Work(Do::Play(None))]);
    }
}
