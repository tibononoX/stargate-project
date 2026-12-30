//! The window: egui's frame drawn by the processor into the window's own picture (`paint`), only when what is shown changed or the owner did
//! something, and only where it did. The reader (`reader`) is a thread beside it.
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, ViewportId, pos2, vec2};
use overview::clock::now;
use overview::handed::{self, Held};
use overview::live::{self, Live, Watch};
use overview::opens;
use overview::pages::issues::sent;
use overview::pages::{self, Asked, Page, Shown, Writing};
use overview::paint::{Cut, Kept, Painter};
use overview::parts::fades;
use overview::pictures::{self, Wanted};
use overview::read::issues::{self, OWNER};
use overview::read::place::Place;
use overview::read::{friends, laptop, machine, told, turns};
use overview::reader;
use overview::renew::{self, Mark, Stands};
use overview::view::View;
use overview::view::alerts::came;
use overview::view::runs::Span;
use ui::look;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, PhysicalKey};
use winit::platform::windows::WindowAttributesExtWindows;
use winit::window::{Icon, ResizeDirection, Window, WindowId};

/// How far its corners are cut, units (the frame's own).
const CUT: f32 = 1.2;
/// The least time between two pictures while something moves, ms: 60 a second.
const LEAST: u64 = 16;

type Surface = softbuffer::Surface<Rc<Window>, Rc<Window>>;

/// egui and its painter: a frame of what is shown laid out, then painted where it differs from the one painted last.
struct Drawn {
    ctx: egui::Context,
    painter: Painter,
    kept: Kept,
}
/// When egui wants to lay out again, the pointer it asks for, whether there is anything new to paint.
struct Laid {
    again: Duration,
    pointer: egui::CursorIcon,
    copied: Option<String>,
    new: bool,
}
impl Drawn {
    fn new() -> Drawn {
        let ctx = egui::Context::default();
        look::set(&ctx);
        // (Nothing fades in: each step of it would be a picture more.)
        ctx.all_styles_mut(|s| {
            s.animation_time = 0.0;
            s.visuals.text_cursor.blink = false;
            // (A bar pointed at is brighter, never wider: the owner, 2026-12-25, "turn the bar a bit brighter, but not enlarge it". It is caught from a little beside it too.)
            let bar = &mut s.spacing.scroll;
            bar.bar_width = bar.floating_width;
            bar.interact_background_opacity = bar.active_background_opacity;
        });
        Drawn { ctx, painter: Painter::default(), kept: Kept::default() }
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
        let ground = [if full { 0.0 } else { CUT * look::UNIT * ppp }, 2.0 * look::UNIT * ppp];
        let new = self.kept.take(std::mem::take(&mut out.shapes), fades(&self.ctx), size, ground, ppp);
        let copied = out.platform_output.commands.iter().find_map(|c| if let egui::OutputCommand::CopyText(t) = c { Some(t.clone()) } else { None });
        Laid { copied, again: out.viewport_output.get(&ViewportId::ROOT).map_or(Duration::MAX, |v| v.repaint_delay), pointer: out.platform_output.cursor_icon, new }
    }

    /// `pixels`: those it painted last. The parts it painted now.
    fn paint(&mut self, pixels: &mut [u32], size: [usize; 2]) -> Vec<Cut> {
        self.kept.paint(&self.painter, &self.ctx, pixels, look::pixels_per_point(size.map(|s| s as u32)))
    }
}

/// Pictures of what is shown, no window opened.
pub struct Still {
    drawn: Drawn,
    pixels: Vec<u32>,
    size: [usize; 2],
    /// Where the mouse points, pixels.
    pub point: Option<(f32, f32)>,
    /// Pictures so far, a second apart: a tip waits for the mouse to rest.
    drawings: u32,
    events: Vec<Event>,
}
impl Still {
    pub fn new(size: [usize; 2]) -> Still {
        Still { drawn: Drawn::new(), pixels: vec![0; size[0] * size[1]], size, point: None, drawings: 0, events: Vec::new() }
    }
    pub fn draw(&mut self, v: &View, shown: &mut Shown) {
        // (Said once: moved again, even to where it is, it would not be at rest.)
        let pointed = self.point.filter(|_| self.drawings == 0).map(|(x, y)| Event::PointerMoved(pos2(x, y) / look::pixels_per_point(self.size.map(|s| s as u32))));
        self.drawings += 1;
        let raw = RawInput { time: Some(f64::from(self.drawings)), events: pointed.into_iter().chain(std::mem::take(&mut self.events)).collect(), ..RawInput::default() };
        self.drawn.lay(self.size, raw, v, shown, false);
        for one in std::mem::take(&mut shown.pictures.wanted) {
            let read = pictures::read(&one);
            shown.pictures.come(&self.drawn.ctx, one, read);
        }
        self.drawn.paint(&mut self.pixels, self.size);
    }
    /// The next one is painted whole.
    pub fn whole(&mut self) {
        self.drawn.kept.all();
    }
    /// The next one is given this: the mouse moved, its wheel turned.
    pub fn done(&mut self, events: Vec<Event>) {
        self.events = events;
    }
}
/// `held`: where the mouse took hold of what it carries to `point`.
pub fn still(v: &View, shown: &Shown, size: [usize; 2], point: Option<(f32, f32)>, held: Option<(f32, f32)>) -> Vec<u32> {
    let (mut s, mut shown) = (Still { point, ..Still::new(size) }, shown.clone());
    // (More than once: egui knows how large some things are only once it has laid them, and a tip comes to a mouse at rest.)
    for _ in 0..if point.is_some() { 5 } else { 2 } {
        s.draw(v, &mut shown);
    }
    if let (Some(from), Some(to)) = (held, point) {
        let at = |(x, y): (f32, f32)| pos2(x, y) / look::pixels_per_point(size.map(|s| s as u32));
        for events in [
            vec![Event::PointerMoved(at(from))],
            vec![Event::PointerButton { pos: at(from), button: PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE }],
            vec![Event::PointerMoved(at(to))],
            Vec::new(),
        ] {
            s.done(events);
            s.draw(v, &mut shown);
        }
    }
    s.pixels
}

/// What the threads beside the window send it.
enum Come {
    View(Box<View>),
    Live(Live),
    Picture(Wanted, Option<egui::ColorImage>),
    /// Files for a ticket: chosen, or a picture pasted, written down.
    Files(Vec<PathBuf>),
    /// A ticket written, or why it couldn't be.
    Written(Result<Done, String>),
    /// A new version of the program is there.
    New(Mark),
    /// It was opened, and is seen; or it could not be; or it said nothing in time.
    Renewed(Option<bool>),
}

/// A ticket written: which, and what was.
struct Done {
    n: u32,
    what: Writing,
}

struct Program {
    place: Place,
    send: EventLoopProxy<Come>,
    drawn: Drawn,
    view: View,
    shown: Shown,
    ask: Sender<reader::Want>,
    /// How closely the computer is looked at, and what it was last told.
    watch: Sender<Watch>,
    watched: Watch,
    /// The page drawn last.
    page: Page,
    /// The time its runs are looked at over.
    span: (Span, usize, usize),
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
    /// The one it takes the place of; its window is hidden till there is something to show, then says so.
    stands: Option<Stands>,
    hidden: bool,
    says: bool,
    /// The new version being opened, or that couldn't be.
    newer: Option<Mark>,
}

pub fn run(place: Place, shown: Shown, stands: Option<Stands>) {
    machine::first();
    let events = match EventLoop::<Come>::with_user_event().build() {
        Ok(e) => e,
        Err(e) => return eprintln!("No window: {e}"),
    };
    events.set_control_flow(ControlFlow::Wait);
    let (ask, asked) = channel();
    let (send, from) = (events.create_proxy(), place.clone());
    std::thread::spawn(move || {
        reader::run(&from, stands.is_some(), &asked, |v| {
            send.send_event(Come::View(Box::new(v))).ok();
        });
    });
    let (watch, watched) = channel();
    let send = events.create_proxy();
    std::thread::spawn(move || {
        live::run(&watched, |l| {
            send.send_event(Come::Live(l)).ok();
        });
    });
    if let Ok(own) = std::env::current_exe() {
        let send = events.create_proxy();
        std::thread::spawn(move || {
            renew::watch(own, |m| {
                send.send_event(Come::New(m)).ok();
            });
        });
    }
    let (small, pasted) = (place.small, place.pasted.clone());
    if !small {
        std::thread::spawn(move || handed::sweep(&pasted, now()));
    }
    let send = events.create_proxy();
    let now = Instant::now();
    let mut program = Program {
        place,
        send,
        drawn: Drawn::new(),
        view: View { small, ..View::default() },
        shown,
        ask,
        watch,
        watched: Watch::Kept,
        page: Page::Home,
        span: Default::default(),
        window: None,
        events: Vec::new(),
        modifiers: Modifiers::NONE,
        pointer: None,
        edge: None,
        start: now,
        last: now,
        failed: None,
        ours: false,
        stands,
        hidden: stands.is_some(),
        says: false,
        newer: None,
    };
    if let Err(e) = events.run_app(&mut program) {
        eprintln!("{e}");
    }
    if let Some(e) = program.failed {
        eprintln!("The window couldn't open: {e}");
    }
}

fn opened(events: &ActiveEventLoop, stands: Option<Stands>, small: bool) -> Result<(Rc<Window>, Surface), String> {
    let mut wanted = Window::default_attributes()
        .with_title(if small { "Stargate Galaxy Laptop" } else { "Stargate Galaxy Overview" })
        .with_inner_size(if small { winit::dpi::LogicalSize::new(1180.0, 740.0) } else { winit::dpi::LogicalSize::new(1760.0, 1000.0) })
        .with_min_inner_size(winit::dpi::LogicalSize::new(960.0, 560.0))
        .with_window_icon(Icon::from_rgba(crate::icon::rgba(32), 32, 32).ok())
        .with_taskbar_icon(Icon::from_rgba(crate::icon::rgba(64), 64, 64).ok())
        .with_decorations(false)
        // (Its corners are cut by what is painted, clear there. Given a shape of Windows' own, a region, it would no longer be the compositor's to
        // frame: Windows itself would then draw its old grey frame over the page, at each new title and each change of the focus.)
        .with_transparent(true);
    if let Some(s) = stands {
        wanted = wanted.with_position(winit::dpi::PhysicalPosition::new(s.at[0], s.at[1])).with_active(s.keys).with_visible(false);
        if !s.full {
            wanted = wanted.with_inner_size(winit::dpi::PhysicalSize::new(s.size[0], s.size[1]));
        }
    }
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

    /// Has the reader look now.
    fn look(&self) {
        self.ask.send(self.shown.want(1)).ok();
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
        if laid.new || !ours {
            if surface.resize(w, h).is_err() {
                return;
            }
            let Ok(mut buffer) = surface.buffer_mut() else { return };
            // (Made anew, its size changed: it holds nothing of the last one.)
            if buffer.age() != 1 {
                self.drawn.kept.all();
            }
            let parts = self.drawn.paint(&mut buffer, pixels);
            let of = |c: &Cut| {
                let [x, y, right, low] = c.map(|v| v as u32);
                Some(softbuffer::Rect { x, y, width: NonZeroU32::new(right - x)?, height: NonZeroU32::new(low - y)? })
            };
            // (What Windows itself asks is the whole of it, whatever it holds.)
            let shown = if ours { buffer.present_with_damage(&parts.iter().filter_map(of).collect::<Vec<_>>()) } else { buffer.present() };
            shown.ok();
        }
        window.set_cursor(self.edge.map_or_else(|| cursor(laid.pointer), crate::edges::pointer));
        self.last = Instant::now();
        if !self.hidden && std::mem::take(&mut self.says) {
            use std::io::Write;
            let mut out = std::io::stdout();
            writeln!(out, "{}", renew::SEEN).and_then(|()| out.flush()).ok();
        }
        let window = window.clone();
        if let Some(words) = laid.copied {
            handed::copy(&words);
        }
        for one in std::mem::take(&mut self.shown.pictures.wanted) {
            self.beside(move || Some(Come::Picture(one.clone(), pictures::read(&one))));
        }
        for a in std::mem::take(&mut self.shown.asked) {
            self.asked(events, &window, a);
        }
        if self.span != (self.shown.span, self.shown.over, self.shown.used) {
            self.span = (self.shown.span, self.shown.over, self.shown.used);
            self.look();
        }
        if self.page != self.shown.page {
            // (The branches' folders and the game's runs are looked at only while they are shown.)
            let was = std::mem::replace(&mut self.page, self.shown.page);
            if [was, self.page].iter().any(|p| [Page::Home, Page::Game, Page::Telemetry, Page::Turns, Page::Tokens].contains(p)) {
                self.look();
            }
        }
        if self.watched != self.shown.page.watch() {
            self.watched = self.shown.page.watch();
            self.watch.send(self.watched).ok();
        }
        // (A tip's delay, a menu opening: what egui itself asks. Never sooner than a picture's least time.)
        if laid.again < Duration::from_secs(60) {
            events.set_control_flow(ControlFlow::WaitUntil(self.last + laid.again.max(Duration::from_millis(LEAST))));
        }
    }

    /// Something that takes a while, in a thread; what comes of it is sent back.
    fn beside(&self, does: impl FnOnce() -> Option<Come> + Send + 'static) {
        let send = self.send.clone();
        std::thread::spawn(move || {
            if let Some(come) = does() {
                send.send_event(come).ok();
            }
        });
    }

    /// A ticket on the disk, its files copied (a video takes a while), its session told.
    fn write(&mut self, w: Writing) {
        self.shown.busy = true;
        let place = self.place.clone();
        self.beside(move || {
            let written = match w.n {
                None => issues::open(&place.issues, &w.draft, w.to.unwrap_or_default(), now()),
                Some(n) => issues::more(&place.issues, n, &w.draft, w.to, now()).map(|()| n),
            };
            if let Ok(n) = written {
                if !w.tell.is_empty() && w.tell != OWNER {
                    opens::note(&place.repo, &w.tell, &w.note(n));
                }
                // (What was pasted is copied beside its ticket by now.)
                for f in w.draft.files.iter().filter(|f| f.starts_with(&place.pasted)) {
                    std::fs::remove_file(f).ok();
                }
            }
            Some(Come::Written(written.map(|n| Done { n, what: w }).map_err(|e| e.to_string())))
        });
    }
    fn written(&mut self, w: Result<Done, String>) {
        self.shown.busy = false;
        match w {
            Ok(Done { n, what }) => {
                sent(&mut self.shown, &what, n);
                self.look();
            }
            Err(e) => self.shown.failed = Some(format!("It couldn't be written: {e}")),
        }
    }

    /// A new version opened in this one's place, if nothing is being written, and only where this one is whole in view or has the keys: it would else come
    /// over what the owner has in front of it. Asked again every two seconds.
    fn renew(&mut self, m: Mark) {
        let Some((w, _)) = &self.window else { return };
        let keys = w.has_focus();
        if self.hidden || self.newer == Some(m) || !renew::rests(&self.shown) || machine::away() || !(keys || machine::share() >= 1.0) {
            return;
        }
        let (Ok(at), Ok(own)) = (w.outer_position(), std::env::current_exe()) else { return };
        self.newer = Some(m);
        let stands = Stands { at: at.into(), size: w.inner_size().into(), full: w.is_maximized(), keys };
        let mut new = std::process::Command::new(own);
        new.arg(format!("--{}={}", if self.place.small { "laptop" } else { "repo" }, self.place.repo.display())).args(renew::args(&self.shown, stands));
        self.beside(move || Some(Come::Renewed(renew::opened(new))));
    }

    /// What the clipboard holds: words where words are written, files and a picture to a ticket.
    fn paste(&mut self) {
        match handed::held() {
            Held::Words(t) => self.events.push(Event::Paste(t)),
            Held::Files(f) => self.shown.add(f),
            Held::Picture(p) => {
                let dir = self.place.pasted.clone();
                self.beside(move || handed::picture(&p, &dir, now()).map(|f| Come::Files(vec![f])));
            }
            Held::Nothing => {}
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
            Asked::Claude => opens::claude(),
            Asked::Session(id) => opens::session(&id),
            Asked::Open(what) => opens::open(&self.place.repo, what),
            Asked::Show(file) => opens::show(&file),
            Asked::Files => self.beside(|| handed::chosen().map(|f| Come::Files(vec![f]))),
            Asked::Write(w) => self.write(w),
            Asked::Favour(tags) => {
                turns::favour(&self.place.turns, &turns::Favour { tags, whos: Vec::new() }).ok();
                self.look();
            }
            Asked::First(id) => {
                turns::put_first(&self.place.turns, &id).ok();
                self.look();
            }
            Asked::Order(ids) => {
                turns::put_order(&self.place.turns, &ids).ok();
                self.look();
            }
            Asked::Rank(ids) => {
                told::rank(&self.place.told, &ids).ok();
                self.look();
            }
            Asked::Goal(goal) => {
                told::aim(&self.place.told, goal).ok();
                self.look();
            }
            Asked::Pin(plan) => {
                told::pin(&self.place.told, plan.as_deref()).ok();
                self.look();
            }
            Asked::Pause(on) => {
                turns::pause(&self.place.turns, on, now()).ok();
                self.look();
            }
            Asked::Heard(on) => {
                turns::hear(&self.place.turns, on, now()).ok();
                self.look();
            }
            Asked::Seen(on) => {
                turns::show(&self.place.turns, on, now()).ok();
                self.look();
            }
            Asked::Timings(on) => {
                turns::untime(&self.place.turns, !on, now()).ok();
                self.look();
            }
            Asked::RunTimings => {
                turns::run_timings(&self.place.turns, now()).ok();
                self.look();
            }
            Asked::Laptop(on) => {
                laptop::switch(&self.place.turns, on, now()).ok();
                self.look();
            }
            Asked::Mode(mode) => {
                turns::pick(&self.place.turns, mode, now()).ok();
                self.look();
            }
            Asked::Hide(id, on) => {
                friends::hide(&self.place.web, &id, on).ok();
                self.look();
            }
            Asked::Page(what) => opens::page(&what),
            Asked::Settle(id) => {
                told::put_away(&self.place.told, &id).ok();
                self.look();
            }
        }
    }
}

impl ApplicationHandler<Come> for Program {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        match opened(events, self.stands, self.place.small) {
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
    fn user_event(&mut self, events: &ActiveEventLoop, come: Come) {
        let v = match come {
            Come::View(v) => *v,
            Come::Live(l) => {
                self.shown.live = l;
                return self.again();
            }
            Come::Picture(one, picture) => {
                self.shown.pictures.come(&self.drawn.ctx, one, picture);
                return self.again();
            }
            Come::Files(f) => {
                self.shown.add(f);
                return self.again();
            }
            Come::Written(w) => {
                self.written(w);
                return self.again();
            }
            Come::New(m) => return self.renew(m),
            Come::Renewed(seen) => {
                match seen {
                    Some(true) => events.exit(),
                    Some(false) => {}
                    // (Tried again at the next look of its own file.)
                    None => self.newer = None,
                }
                return;
            }
        };
        // (Said on the taskbar too, for when it is put away.)
        let title = v.title();
        if let Some((w, _)) = self.window.as_ref().filter(|_| title != self.view.title()) {
            w.set_title(&title);
        }
        // (A ticket no session could check: the taskbar's button lights up, unless the owner is here or the overview was only just opened.)
        let told = |of: &View| of.tickets.iter().filter_map(|t| t.new.clone()).collect::<Vec<_>>();
        if self.view.come >= overview::read::Come::Own
            && let (before, Some((w, _))) = (told(&self.view), &self.window)
            && !w.has_focus()
            && told(&v).iter().any(|n| !before.contains(n))
        {
            w.request_user_attention(Some(winit::window::UserAttentionType::Informational));
        }
        // (A notice: it flashes until the owner comes, those of before it was opened too.)
        if let Some((w, _)) = self.window.as_ref().filter(|(w, _)| !w.has_focus() && came(&self.view.alerts, &v.alerts)) {
            w.request_user_attention(Some(winit::window::UserAttentionType::Critical));
        }
        self.view = v;
        if let (true, Some(s), Some((w, _))) = (self.hidden, self.stands, &self.window) {
            let show = || {
                if s.full {
                    w.set_maximized(true);
                }
                w.set_visible(true);
            };
            if s.keys { show() } else { machine::keeping_the_keys(show) }
            (self.hidden, self.says) = (false, true);
        }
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
                    self.look();
                    self.watch.send(self.watched).ok();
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
                let button = match button {
                    MouseButton::Left => PointerButton::Primary,
                    MouseButton::Right => PointerButton::Secondary,
                    // (The wheel pressed, those at its side: they click nothing here.)
                    _ => return,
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
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state == ElementState::Pressed;
                // (A letter by what is written on it, wherever the keyboard has it; the rest by its place: a figure needs no Shift.)
                let letter = if let Key::Character(c) = &event.logical_key { c.chars().next().filter(char::is_ascii_alphabetic) } else { None };
                let placed = if let PhysicalKey::Code(code) = event.physical_key { ui::input::key_of(&format!("{code:?}")) } else { None };
                let key = letter.and_then(|c| egui::Key::from_name(&c.to_ascii_uppercase().to_string())).or(placed);
                let control = self.modifiers.ctrl && !self.modifiers.alt;
                match (key, control && pressed) {
                    (Some(egui::Key::V), true) => self.paste(),
                    (Some(egui::Key::C), true) => self.events.push(Event::Copy),
                    (Some(egui::Key::X), true) => self.events.push(Event::Cut),
                    (Some(key), _) => self.events.push(Event::Key { key, physical_key: placed, pressed, repeat: event.repeat, modifiers: self.modifiers }),
                    (None, _) => {}
                }
                if let (Some(t), true, false) = (&event.text, pressed, control)
                    && !t.chars().any(char::is_control)
                {
                    self.events.push(Event::Text(t.to_string()));
                }
            }
            WindowEvent::ModifiersChanged(m) => {
                let m = m.state();
                self.modifiers = Modifiers { alt: m.alt_key(), ctrl: m.control_key(), shift: m.shift_key(), mac_cmd: false, command: m.control_key() };
                self.events.push(Event::ModifiersChanged(self.modifiers));
            }
            WindowEvent::DroppedFile(f) => self.shown.add([f]),
            _ => return,
        }
        self.again();
    }
}

fn cursor(c: egui::CursorIcon) -> winit::window::CursorIcon {
    match c {
        egui::CursorIcon::PointingHand => winit::window::CursorIcon::Pointer,
        egui::CursorIcon::Grab => winit::window::CursorIcon::Grab,
        egui::CursorIcon::Text => winit::window::CursorIcon::Text,
        _ => winit::window::CursorIcon::Default,
    }
}
