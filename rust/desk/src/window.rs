use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use web_time::Instant;

use base::jobs::Pool;
use base::profile::{Lane, Profiler};
use draw::given::Given;
use draw::scene::Scene;
use draw::times::Times;
use packet::Packet;
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

use crate::card::Card;
use crate::coming::Coming;
pub use crate::coming::Maker;
use crate::files::Folder;
use crate::flown::Flown;
use crate::fly::Fly;
use crate::open;
use crate::reports::Reports;
use crate::screened::Screened;
use crate::told::Told;

#[cfg(feature = "driven")]
mod driven;
mod pressed;
mod telling;

const KEYS: &str = "Hold a mouse button to look round; W A S D, Space and Ctrl to fly, Shift faster, the wheel for the speed; Home: back; \
F6: on foot, or flying again; on foot W A S D, Shift to sprint, Left Alt tapped to walk, Space, C; F by the puddle jumper (11 m to the gate's right, not drawn yet): sat in its pilot's seat; there \
U its engine, W S A D Space C to go, the mouse its stick, Q E to roll, X flight mode (W S then its throttle), Left Alt to look round, Y held to leave it; in its other seats the mouse looks round; \
PageUp and PageDown: an hour later, or sooner (a whole world's alone); F10: no waiting for the screen; F8: what the last frames took; \
F2: no glow round what is bright, the range of light not squeezed, or both as they are; F7: edges smoothed over several frames, in each alone, or not; F9: lose the card; F4: the far land coloured by its levels; \
F5: the jumper's HUD hidden, or not; F11; Escape.";
/// The developer's panel (F3) and its keys: a development build's, and a page's, which the site gives to its admins alone.
const DEV: bool = cfg!(any(feature = "watch", target_arch = "wasm32"));
/// What F4's colours tell (farPages.wgsl `levelsTinted`).
const LEVELS_TOLD: &str = "drawn live, the map's finest level there: grey the base map alone, green the first, yellow the second, orange the third, red the fourth; \
baked, the page that gives most: from the coarsest violet, blue, cyan, white, pink, dark green";
/// A frame so long is late, ns: what ran in it is told.
const LATE: u64 = 100_000_000;
/// A card lost twice within it is not asked for a third time.
const SOON: Duration = Duration::from_secs(5);

pub struct Opened {
    pub told: Told,
    pub root: PathBuf,
    pub folder: PathBuf,
    pub pool: Pool,
    pub reports: Arc<Reports>,
    /// When the program began.
    pub began: Instant,
}
/// What its world's maker holds it for (`coming::Maker`).
impl std::borrow::Borrow<Pool> for Opened {
    fn borrow(&self) -> &Pool {
        &self.pool
    }
}
/// What a page had ready before its window: its canvas, its card, its sound's clips. On a computer, nothing.
#[cfg(target_arch = "wasm32")]
pub use crate::web::Page;
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub struct Page;
#[cfg(not(target_arch = "wasm32"))]
impl Page {
    fn card(&self) -> Option<(Card, wgpu::Surface<'static>)> {
        None
    }
    fn heard(&self, root: &std::path::Path) -> crate::heard::Heard {
        crate::heard::Heard::open(root)
    }
}
/// ms of the pool's jobs done each frame in a page, where the pool has no threads: as one plays; behind a loading screen.
#[cfg(target_arch = "wasm32")]
const HELPED: [u64; 2] = [6, 200];

pub fn open(mut o: Opened, page: Page) -> Result<(), String> {
    // (The player's card first: their settings may ask for Vulkan.)
    if !cfg!(target_arch = "wasm32") && crate::screened::plays(&o.told) && Screened::vulkan(&o.root.join(crate::screened::FILE)) {
        o.told.by.vulkan = true;
    }
    let app = App { o: Arc::new(o), page, coming: None, running: None, failed: None };
    let events = EventLoop::new().map_err(|e| e.to_string())?;
    events.set_control_flow(ControlFlow::Poll);
    run(events, app)
}
/// A page's events are the browser's: the loop is handed to it, and this returns at once.
#[cfg(target_arch = "wasm32")]
fn run(events: EventLoop<()>, app: App) -> Result<(), String> {
    winit::platform::web::EventLoopExtWebSys::spawn_app(events, app);
    Ok(())
}
#[cfg(not(target_arch = "wasm32"))]
fn run(events: EventLoop<()>, mut app: App) -> Result<(), String> {
    events.run_app(&mut app).map_err(|e| e.to_string())?;
    if let Some(r) = &app.running {
        println!("{}", r.title);
    }
    // (The jobs in hand are not waited for, as letting the pool go does: a shader left for later may be 20 s from its end, and the window stood there all
    // that time, answering nothing. They end with the program; what they write is there whole or not at all.)
    std::mem::forget(app.o.clone());
    app.failed.map_or(Ok(()), Err)
}

struct App {
    o: Arc<Opened>,
    page: Page,
    /// Its world while it is made, before all else is there.
    coming: Option<Coming>,
    running: Option<Running>,
    failed: Option<String>,
}

struct Running {
    window: Arc<Window>,
    screen: Screen,
    /// None only while it passes from a lost card to another.
    scene: Option<Scene>,
    /// A whole world, in the place of a view.
    flown: Option<Flown>,
    /// What is heard there (none: `--quiet`, or no world).
    heard: Option<crate::heard::Heard>,
    #[cfg(feature = "watch")]
    watch: crate::watch::Watch,
    /// `--resume`: where it is, kept.
    keeper: Option<crate::resume::Keeper>,
    telemetry: crate::telemetry::Telemetry,
    profiler: Profiler,
    fly: Fly,
    /// What is held, as play is told it.
    held: crate::controls::Held,
    told: Instant,
    began: u64,
    again: Option<Instant>,
    title: String,
    frames: u32,
    /// The longest frame since it was last told, and when the last one ended.
    longest: (Duration, Instant),
    steps: crate::in_step::InStep,
    /// The menus, the hints, the map over the game; whether they held the keys at the last frame; when the next frame may be drawn.
    screened: Screened,
    holding: bool,
    /// The mouse caught by the view (`caught.rs`).
    caught: crate::caught::Caught,
    pads: crate::pads::Pads,
    paced: Instant,
    /// When the next one is waited for, while it is.
    due: Option<Instant>,
    /// What a frame says, printed aside.
    aside: base::aside::Aside,
    /// The worlds' grounds kept on the card, for the map and the sky.
    grounds: crate::skyward::Skyward,
    /// A mark asked for by the player (F12), left at the next chance.
    marks: bool,
    /// `--drive`: its orders.
    #[cfg(feature = "driven")]
    driven: Option<driven::Driving>,
}

/// What is the card's own, made anew when it is lost.
pub(crate) struct Screen {
    pub card: Card,
    /// None once let go: a window takes another card's pictures only when the last one's are gone.
    pub surface: Option<wgpu::Surface<'static>>,
    pub config: wgpu::SurfaceConfiguration,
    times: Option<Times>,
}

impl Screen {
    /// On the card had (a page's), else on one asked for.
    fn new(told: &Told, window: &Arc<Window>, had: Option<(Card, wgpu::Surface<'static>)>) -> Result<Screen, String> {
        let (card, surface) = match had {
            Some(had) => had,
            None => Card::for_window(told.by, window.clone())?,
        };
        let can = surface.get_capabilities(&card.adapter);
        // (The colours are as they are to be shown: a surface that leaves them so, if it has one.)
        let format = can.formats.iter().copied().find(|f| f.remove_srgb_suffix() == *f).or(can.formats.first().copied()).ok_or("the window takes no picture")?;
        let inner = window.inner_size();
        let mut config = surface.get_default_config(&card.adapter, inner.width.max(1), inner.height.max(1)).ok_or("the window is not the card's")?;
        config.format = format;
        // (Driven: its picture read back when an order asks for it.)
        if told.drive.is_some() {
            config.usage |= can.usages & wgpu::TextureUsages::COPY_SRC;
        }
        config.present_mode = if told.free { wgpu::PresentMode::AutoNoVsync } else { wgpu::PresentMode::AutoVsync };
        surface.configure(&card.device, &config);
        let times = Times::new(&card.device, &card.queue);
        Ok(Screen { card, surface: Some(surface), config, times })
    }
    pub fn set(&self) {
        if let Some(s) = &self.surface {
            s.configure(&self.card.device, &self.config);
        }
    }
}

impl Running {
    /// The window, its card, its screens: a world is then made beside it (`coming.rs`).
    fn window(events: &ActiveEventLoop, o: &Opened, page: &Page) -> Result<(Arc<Window>, Screen, Screened), String> {
        let size = winit::dpi::LogicalSize::new(1600.0, 900.0);
        let attributes = Window::default_attributes().with_title(o.told.titled("Stargate Galaxy", ""));
        #[cfg(not(target_arch = "wasm32"))]
        let attributes = attributes.with_inner_size(size);
        // (A page's window is its canvas, as large as the page makes it.)
        #[cfg(target_arch = "wasm32")]
        let attributes = {
            let _ = size;
            winit::platform::web::WindowAttributesExtWebSys::with_canvas(attributes, Some(page.canvas.clone()))
        };
        #[cfg(feature = "driven")]
        let attributes = driven::attributes(attributes, &o.told);
        let window = Arc::new(events.create_window(attributes).map_err(|e| e.to_string())?);
        let screen = Screen::new(&o.told, &window, page.card())?;
        let mut screened = Screened::new(crate::screened::plays(&o.told).then(|| o.root.join(crate::screened::FILE)), DEV);
        if o.told.drive.is_some() {
            screened.apart();
        }
        Ok((window, screen, screened))
    }
    /// All of it in the window: the world made for it and its scene (none: a view, waited for).
    fn new((window, screen, mut screened): (Arc<Window>, Screen, Screened), made: Option<(Flown, Scene)>, o: &Opened, page: &Page) -> Result<Running, String> {
        let size = [screen.config.width, screen.config.height];
        let (flown, mut scene) = if let Some((mut f, s)) = made {
            f.load.before("its window and its card", o.began);
            f.settle_anew(&o.pool);
            f.look_from_high(!o.told.old_look, &screen.card, &s);
            f.tint_levels(o.told.levels);
            (f.over.suns.every, f.creepers) = (o.told.suns_timed, o.told.creepers);
            if o.told.keep.is_some() {
                f.keep();
            }
            (Some(f), s)
        } else {
            let trust = open::trust(&screen.card, o.told.by, &o.root.join("cache"));
            (None, open::opened(&screen.card, &o.pool, Given::read(&Folder(o.folder.clone()))?, screen.config.format, trust)?)
        };
        scene.resize(&screen.card.device, &screen.card.queue, size)?;
        scene.smoothing().edges = o.told.edges.unwrap_or_default();
        scene.glow_as(o.told.glow.unwrap_or(1.0));
        scene.squeeze_as(o.told.squeeze.unwrap_or(1.0));
        o.reports.card(&screen.card);
        o.reports.watch(&mut scene);
        screened.mapping.ask(&screen.card, &o.pool, screen.config.format);
        screened.full = o.told.full.then_some(screened.ui.settings.graphics.full_screen);
        println!("{}\n{KEYS}", screen.card.name);
        let mut flown = flown;
        flown.iter_mut().for_each(|f| {
            f.home_as(&o.told);
            f.hud_keeps(&o.told, &o.root, &o.pool);
        });
        screened.apply(flown.as_mut(), Some(&mut scene), &window);
        match (&o.told.resumed, &mut flown) {
            (Some(r), Some(f)) => r.put(f, &mut screened),
            (None, Some(f)) => crate::resume::asked(&o.told, f, &mut screened),
            _ => {}
        }
        if let Some(e) = o.told.edges {
            scene.smoothing().edges = e;
        }
        let mut heard = (flown.is_some() && !o.told.quiet).then(|| page.heard(&o.root));
        if let Some(h) = &mut heard {
            screened.heard(h);
        }
        let telemetry = crate::telemetry::Telemetry::open(&o.reports, o.told.who.as_deref(), &screen.card.name, size);
        if screened.ui.dev.1 {
            (screened.watch.run, screened.watch.build) = (Some(telemetry.run()), crate::built::Built::found(&o.root));
        }
        Ok(Running {
            heard,
            window,
            fly: if flown.is_some() { Fly::over() } else { Fly::new(scene.first_eye(), scene.height()) },
            held: Default::default(),
            grounds: Default::default(),
            screen,
            scene: Some(scene),
            flown,
            #[cfg(feature = "watch")]
            watch: crate::watch::Watch::new(&o.root, o.folder.clone()),
            keeper: o.told.resume.map(|_| crate::resume::Keeper::new(&o.root)),
            telemetry,
            profiler: Profiler::new(4096),
            told: Instant::now(),
            began: 0,
            again: None,
            title: String::new(),
            frames: 0,
            longest: (Duration::ZERO, Instant::now()),
            steps: Default::default(),
            holding: screened.loads(),
            screened,
            caught: crate::caught::Caught::driven(o.told.drive.is_some()),
            #[cfg(feature = "driven")]
            driven: driven::Driving::new(&o.told)?,
            pads: Default::default(),
            paced: Instant::now(),
            due: None,
            aside: base::aside::Aside::new(),
            marks: false,
        })
    }

    /// A lost card met: another asked for, all made again on it, the eye where it was.
    fn again(&mut self, o: &Opened) -> Result<(), String> {
        let _open = self.profiler.span(Lane::Frame, &"another card");
        let Some(scene) = self.scene.take() else { return Err("no card could be had again".into()) };
        if self.again.is_some_and(|t| t.elapsed() < SOON) {
            return Err("the card is lost again as soon as it is had".into());
        }
        let from = Instant::now();
        self.again = Some(from);
        self.screen.surface = None;
        self.screen = Screen::new(&o.told, &self.window, None)?;
        let card = &self.screen.card;
        let format = self.screen.config.format;
        self.scene = Some(match &mut self.flown {
            Some(f) => {
                let mut next = f.again(card, &o.pool, (scene.size(), format), open::trust(card, o.told.by, &o.root.join("cache")))?;
                next.much_as(scene.much());
                next
            }
            None => scene.again(&card.device, &card.queue, &o.pool, format)?,
        });
        o.reports.card(&self.screen.card);
        self.screened.lost();
        self.screened.mapping.ask(&self.screen.card, &o.pool, format);
        self.grounds.afar.lost();
        self.scene.iter_mut().for_each(|s| o.reports.watch(s));
        o.reports.black.say(format_args!("the card was lost; another in {:.2} s", from.elapsed().as_secs_f64()));
        self.telemetry.said(&format!("the card was lost; another in {:.2} s", from.elapsed().as_secs_f64()));
        self.screened.watch.said("the card was lost");
        println!("the card was lost; another, and all that was on it, in {:.2} s: the picture is back once its programs are", from.elapsed().as_secs_f64());
        Ok(())
    }

    fn beat(&mut self, o: &Opened) -> Result<crate::screened::Wishes, String> {
        let began = self.profiler.now();
        if self.began > 0 && began - self.began > LATE {
            self.aside.said(format!("a frame took {:.0} ms:\n{}", (began - self.began) as f64 / 1e6, self.profiler.told(self.began)));
            self.telemetry.late(began - self.began, &self.profiler.since(self.began));
            self.screened.watch.late(began - self.began, &self.profiler.since(self.began));
        }
        // (The last frame's times on the processor, for the developer's panel while it is open.)
        if self.began > 0 && self.screened.ui.dev.0 {
            self.screened.watch.cpu_add(&self.profiler.since(self.began), began - self.began);
            self.flown.iter().for_each(|f| self.screened.watch.looks.beat(f, &o.pool));
        }
        self.began = began;
        // (Told to lose it: once, some seconds in.)
        if o.told.lose && self.again.is_none() && began > 4_000_000_000 {
            self.screen.card.lose();
        }
        if self.screen.card.lost() {
            self.again(o)?;
        }
        self.fly.on();
        #[cfg(target_arch = "wasm32")]
        {
            let _help = self.profiler.span(Lane::Frame, &"the pool's jobs");
            o.pool.lend(HELPED[usize::from(self.flown.as_ref().is_some_and(|f| f.loading().is_some()))]);
        }
        if let Some(scene) = &mut self.scene {
            let _open = self.profiler.span(Lane::Frame, &"files and programs");
            #[cfg(feature = "watch")]
            if let (Some(saved), Some(f)) = (self.watch.look(&self.screen.card, &o.pool, scene), &mut self.flown) {
                f.saved_anew(saved);
            }
            #[cfg(not(feature = "watch"))]
            for _wrong in scene.programs.take().1 {
                #[cfg(target_arch = "wasm32")]
                crate::web::said(&_wrong.1);
            }
        }
        let asked = self.draw(o);
        // (Right after the beats this picture shows: before the next one's, a step was heard a picture late.)
        if let (Some(h), Some(f)) = (&mut self.heard, &self.flown) {
            let _heard = self.profiler.span(Lane::Frame, &"what is heard");
            self.screened.heard_by(h.beat(f, o.began.elapsed().as_secs_f64()));
        }
        asked
    }


    fn draw(&mut self, o: &Opened) -> Result<crate::screened::Wishes, String> {
        use wgpu::CurrentSurfaceTexture as T;
        let (s, Some(scene)) = (&mut self.screen, &mut self.scene) else { return Ok(Default::default()) };
        let Some(surface) = &s.surface else { return Ok(Default::default()) };
        let frame = {
            let _open = self.profiler.span(Lane::Frame, &"the screen's picture");
            match surface.get_current_texture() {
                T::Success(t) | T::Suboptimal(t) => t,
                T::Timeout | T::Occluded => return Ok(Default::default()),
                T::Outdated | T::Lost => {
                    s.set();
                    return Ok(Default::default());
                }
                // (A lost card refuses first, and says why later, if at all.)
                T::Validation => {
                    s.card.lose();
                    return Ok(Default::default());
                }
            }
        };
        let _open = self.profiler.span(Lane::Frame, &"drawn");
        let into = frame.texture.create_view(&Default::default());
        let mut encoder = s.card.device.create_command_encoder(&Default::default());
        // (The pads: their presses to the screens; to play, unless a screen holds them.)
        let pads = self.profiler.span(Lane::Frame, &"the pads");
        if o.told.drive.is_none() || o.told.pads {
            self.pads.read(&mut self.screened.input.pad);
            self.pads.shown(&mut self.screened.input.pads);
            self.screened.input.may_ask = self.pads.may_ask();
        }
        drop(pads);
        self.pads.to_play(&mut self.held.pads, self.holding, &mut self.screened.input.pushed);
        let there = if let Some(f) = &mut self.flown {
            self.held.map = matches!(self.screened.ui.shown(), Some(ui::Shown::Map(_)));
            f.placed.mapped = self.held.map;
            let with = crate::played::With { card: &s.card, pool: &o.pool, reports: &o.reports, profiler: &self.profiler };
            let there = crate::played::beat(f, scene, (&self.fly, &mut self.held, &mut self.grounds), with, &mut encoder, s.config.width)?;
            self.screened.input.map |= core::mem::take(&mut f.controls.maps);
            there
        } else {
            scene.look(&s.card.queue, &Packet { eye: self.fly.eye });
            true
        };
        if there {
            let _drawn = self.profiler.span(Lane::Frame, &"the scene told the card");
            scene.draw(&s.card.queue, &mut encoder, Some(&into), s.times.as_mut());
        }
        let cubes: Vec<_> = scene.globe().map(|g| (0, self.grounds.afar.home_or(self.flown.as_ref(), g))).into_iter().chain(self.grounds.afar.cubes()).collect();
        let grounds = (self.grounds.afar.told(), cubes.as_slice());
        let asked = {
            let _screens = self.profiler.span(Lane::Frame, &"the screens");
            self.screened.draw(&s.card, &mut encoder, &into, [s.config.width, s.config.height], s.config.format, self.flown.as_ref(), grounds)
        };
        let orders = {
            let _closed = self.profiler.span(Lane::Frame, &"the card's orders written");
            encoder.finish()
        };
        {
            let _sent = self.profiler.span(Lane::Frame, &"sent to the card");
            s.card.queue.submit([orders]);
        }
        if let Some(f) = &mut self.flown {
            f.sent(scene);
        }
        if let Some(t) = &mut s.times {
            t.sent();
        }
        #[cfg(feature = "driven")]
        if let Some(d) = &mut self.driven {
            d.shown(&s.card, &frame.texture);
        }
        {
            let _shown = self.profiler.span(Lane::Frame, &"shown");
            s.card.queue.present(frame);
        }
        self.frames += 1;
        let ended = Instant::now();
        // (How long it took from when it was to begin, the card's own with it, as its last one read.)
        let card = s.times.as_ref().map_or(0.0, |t| t.last.iter().map(|(_, ms)| ms).sum::<f64>()) / 1000.0;
        let seen = self.steps.sent(surface, ended.saturating_duration_since(self.paced) + Duration::from_secs_f64(card));
        self.telemetry.frame(ended - self.longest.1, seen);
        self.longest = (self.longest.0.max(ended - self.longest.1), ended);
        Ok(asked)
    }

    /// What the screens asked put to work.
    fn answered(&mut self, events: &ActiveEventLoop, a: crate::screened::Wishes) {
        if a.quit {
            #[cfg(target_arch = "wasm32")]
            crate::web::left();
            events.exit();
        }
        if a.device {
            self.pads.ask();
        }
        if a.respawn {
            self.flown.iter_mut().for_each(Flown::respawn);
        }
        self.grounds.wanted.clone_from(&a.grounds);
        // (Into the wormhole: the view has the mouse, no pointer over the tunnel but over Esc's menu.)
        let tunnel = self.screened.tunnel();
        if a.holds && !self.holding {
            self.fly.let_go();
            self.flown.iter_mut().for_each(Flown::let_go);
            self.caught.wanted |= tunnel && self.window.has_focus();
        }
        self.holding = a.holds;
        // (The mouse: a menu has it while it is open, and it is caught again as the menu shuts if it was before (the owner, 2026-12-21); the
        // DHD has it while it is used by hand.)
        let hand = self.flown.as_mut().and_then(|f| f.gated.as_mut()).map(|g| &mut g.hand);
        let dhd = hand.is_some_and(|h| {
            h.pointer.at = Some(self.caught.at);
            h.frees_mouse()
        });
        // (At the jumper's controls, the use key held with a display out: the cursor, to pick its rows.)
        let cursor = !a.holds && self.flown.as_ref().is_some_and(Flown::hud_cursor);
        self.caught.keep(&self.window, if tunnel { self.screened.ui.holds() } else { a.holds || dhd || cursor });
        self.caught.look(&self.window, self.screened.ui.pointer);
        if self.caught.let_go(&self.window) {
            for down in [true, false] {
                self.keyed(KeyCode::Escape, (down, false), None);
            }
        }
        if let Some(f) = &mut self.flown {
            let s = self.window.inner_size();
            f.hud_pointer(cursor.then(|| [self.caught.at[0] * f64::from(s.width), self.caught.at[1] * f64::from(s.height)]));
        }
        self.fly.looking = self.caught.on;
        self.screened.aim = self.caught.on;
        crate::screened::Screened::booked(self.flown.as_mut(), a.book);
        self.screened.placed(self.flown.as_mut(), a.places);
        // (The star map's ground: the rig up over him as high as asked, the view dragged or sent back over him.)
        if let Some(f) = &mut self.flown {
            f.walking.map = a.ground.map(|g| g.high);
            if let Some(g) = a.ground {
                let focal = f64::from(self.window.inner_size().width) / (2.0 * f64::from(f.wide()));
                f.walking.panned(g.drag, g.home, focal);
            }
        }
        if a.changed {
            self.screened.apply(self.flown.as_mut(), self.scene.as_mut(), &self.window);
            if let Some(h) = &mut self.heard {
                self.screened.heard(h);
            }
        }
        if let (Some(h), Some(f)) = (a.hour, &mut self.flown) {
            self.screened.hour(f, h);
        }
        if let (Some(p), Some(f)) = (a.pace, &mut self.flown) {
            f.paced(p);
        }
        for d in a.dev {
            let key = crate::screened::key_of(d);
            self.pressed(key);
        }
    }

    fn pressed(&mut self, key: KeyCode) {
        let s = &mut self.screen;
        match key {
            KeyCode::Home => self.fly.eye = self.fly.first,
            KeyCode::F6 => self.flown.iter_mut().for_each(Flown::walk),
            KeyCode::PageUp if self.screened.ui.dev.1 => self.flown.iter_mut().for_each(|f| f.later(1.0)),
            KeyCode::PageDown if self.screened.ui.dev.1 => self.flown.iter_mut().for_each(|f| f.later(-1.0)),
            KeyCode::F11 => self.window.set_fullscreen(if self.window.fullscreen().is_some() { None } else { Some(Fullscreen::Borderless(None)) }),
            // (A page asks for no other card yet: it would only stop.)
            KeyCode::F9 if !cfg!(target_arch = "wasm32") => s.card.lose(),
            KeyCode::F12 => self.marks = self.screened.ui.dev.1,
            KeyCode::F2 if self.screened.ui.dev.1 => {
                if let Some(scene) = &mut self.scene {
                    // (Both; no glow; its light's range as wide as it is; both.)
                    let (glow, squeeze) = match (scene.glows() > 0.0, scene.squeezes() > 0.0) {
                        (true, true) => (0.0, 1.0),
                        (false, _) => (1.0, 0.0),
                        (true, false) => (1.0, 1.0),
                    };
                    scene.glow_as(glow);
                    scene.squeeze_as(squeeze);
                    telling::says(&format!("the glow round what is bright: {glow}; the range of light squeezed: {squeeze}"));
                }
            }
            KeyCode::F4 => {
                if let Some(f) = &mut self.flown {
                    let on = !f.levels_tinted();
                    f.tint_levels(on);
                    telling::says(&format!("the far land coloured by its levels {}: {LEVELS_TOLD}", if on { "on" } else { "off" }));
                }
            }
            KeyCode::F5 => self.flown.iter_mut().for_each(|f| f.hud.hid = !f.hud.hid),
            KeyCode::F7 => self.scene.iter_mut().for_each(|scene| telling::says(&format!("edges smoothed {}", scene.smoothing().turned()))),
            KeyCode::F8 => {
                let mut each: String = s.times.iter().flat_map(|t| &t.last).map(|(n, ms)| format!("{ms:>8.3} ms Card {n}\n")).collect();
                if let Some(ms) = self.flown.as_ref().and_then(Flown::beside_took) {
                    each += &format!("{ms:>8.3} ms Card, the world beside\n");
                }
                for (map, ms) in ["near", "far", "wide"].iter().zip(self.scene.as_ref().map_or([None; 3], Scene::suns_took)) {
                    each += &ms.map(|ms| format!("{ms:>8.3} ms Card, the sun's {map} map (its last drawing)\n")).unwrap_or_default();
                }
                telling::says(&format!("{each}{}", self.profiler.told(self.profiler.now().saturating_sub(20_000_000))));
            }
            KeyCode::F10 => {
                let waits = s.config.present_mode == wgpu::PresentMode::AutoVsync;
                s.config.present_mode = if waits { wgpu::PresentMode::AutoNoVsync } else { wgpu::PresentMode::AutoVsync };
                s.set();
            }
            _ => {}
        }
    }

    /// A key as the window tells it, to the screens and to play: held on (`repeat`) or not, what it types.
    fn keyed(&mut self, key: KeyCode, (down, repeat): (bool, bool), text: Option<&str>) {
        self.screened.keyed(Some(key), (down, repeat), text);
        self.key(key, down);
    }
    fn key(&mut self, key: KeyCode, down: bool) {
        // (Esc is the menus', and while one is open every key; in the wormhole none is play's.)
        if down && (key == KeyCode::Escape || self.screened.ui.holds() || self.screened.tunnel()) {
            return;
        }
        if !down {
            self.fly.held.remove(&key);
        } else if self.fly.held.insert(key) {
            // (In the jumper with what is under it out, these see it from nearer and farther, and change no hour.)
            if !matches!(key, KeyCode::PageUp | KeyCode::PageDown) || !self.flown.as_ref().is_some_and(Flown::hud_under) {
                self.pressed(key);
            }
            self.screened.book_key(key, self.flown.as_mut());
        }
    }

    /// The mouse moved, as the device counts.
    fn moved(&mut self, x: f64, y: f64) {
        if self.screened.loads() {
            return;
        }
        self.screened.input.moved = [self.screened.input.moved[0] + x, self.screened.input.moved[1] + y];
        if self.screened.ui.holds() || self.screened.tunnel() || !self.caught.on {
            return;
        }
        match &self.flown {
            // (Caught: sat in the jumper, the mouse is its stick or one's head; else it turns the eye.)
            Some(f) if f.seated || self.fly.looking => self.held.mouse = [self.held.mouse[0] + x, self.held.mouse[1] + y],
            None if self.fly.looking => self.fly.turn(x, y, self.screen.config.width),
            _ => {}
        }
    }

    fn sized(&mut self, width: u32, height: u32) -> Result<(), String> {
        (self.screen.config.width, self.screen.config.height) = (width, height);
        self.screen.set();
        let card = &self.screen.card;
        self.scene.as_mut().map_or(Ok(()), |s| s.resize(&card.device, &card.queue, [width, height]))
    }
}

impl App {
    fn failed(&mut self, events: &ActiveEventLoop, e: String) {
        #[cfg(target_arch = "wasm32")]
        crate::web::said(&e);
        self.failed = Some(e);
        events.exit();
    }

    /// A window's event heard, or one made by an order.
    fn given(&mut self, events: &ActiveEventLoop, event: WindowEvent) {
        let Some(r) = &mut self.running else { return };
        if r.screened.loads() && !crate::coming::windows_own(&event) {
            return;
        }
        r.screened.event(&event);
        let mut done = Ok(());
        let pointed = r.screened.ui.has_pointer();
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => done = r.sized(size.width, size.height),
            WindowEvent::Focused(false) => {
                r.caught.left();
                r.caught.keep(&r.window, true);
                r.fly.let_go();
                r.flown.iter_mut().for_each(Flown::let_go);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let (down, text) = (event.state == ElementState::Pressed, event.text.as_deref());
                if cfg!(target_arch = "wasm32") {
                    r.caught.keyed(event.physical_key == PhysicalKey::Code(KeyCode::Escape), down);
                }
                match event.physical_key {
                    PhysicalKey::Code(key) => r.keyed(key, (down, event.repeat), text),
                    PhysicalKey::Unidentified(_) => r.screened.keyed(None, (down, event.repeat), text),
                }
            }
            WindowEvent::CursorMoved { position, .. } => r.caught.moved(position.x, position.y, [r.screen.config.width, r.screen.config.height]),
            WindowEvent::MouseInput { state, button: winit::event::MouseButton::Right, .. } => r.held.right = state == ElementState::Pressed && r.caught.on,
            WindowEvent::MouseInput { state: ElementState::Pressed, button: winit::event::MouseButton::Left, .. } if !pointed => r.clicked(),
            WindowEvent::MouseWheel { delta, .. } => r.wheeled(delta),
            WindowEvent::RedrawRequested => {
                let asked = r.beat(&self.o);
                let from = r.profiler.now();
                match asked {
                    Ok(a) => r.answered(events, a),
                    Err(e) => done = Err(e),
                }
                r.tell(&self.o);
                r.profiler.note(&"what was asked done, what is told", Lane::Frame, from, r.profiler.now() - from);
                if self.o.told.load && r.flown.as_ref().is_none_or(|f| f.loading().is_none()) {
                    events.exit();
                }
            }
            _ => {}
        }
        if let Err(e) = done {
            self.failed(events, e);
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.running.is_some() || self.coming.is_some() {
            return;
        }
        let begun = Running::window(events, &self.o, &self.page).and_then(|w| {
            match self.o.told.world {
                Some(which) => self.coming = Some(Coming::new(w, &self.o, which)?),
                None => self.running = Some(Running::new(w, None, &self.o, &self.page)?),
            }
            Ok(())
        });
        if let Err(e) = begun {
            self.failed(events, e);
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if let Some(c) = &mut self.coming {
            match event {
                WindowEvent::CloseRequested => events.exit(),
                WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => c.sized(size.width, size.height),
                WindowEvent::RedrawRequested => c.frame(),
                _ => {}
            }
        }
        #[cfg(feature = "driven")]
        if self.driven(events, &event) {
            return;
        }
        self.given(events, event);
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: winit::event::DeviceId, event: DeviceEvent) {
        if let (Some(r), DeviceEvent::MouseMotion { delta: (x, y) }) = (&mut self.running, event)
            && self.o.told.drive.is_none()
        {
            r.moved(x, y);
        }
    }

    fn exiting(&mut self, _: &ActiveEventLoop) {
        if let Some(r) = &mut self.running {
            r.kept(&self.o, true);
        }
        // (What was asked, written as it closes.)
        if let (Some(file), Some(f)) = (&self.o.told.keep, self.running.as_ref().and_then(|r| r.flown.as_ref())) {
            let _ = std::fs::write(file, f.kept());
        }
    }
    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if self.coming.as_ref().is_some_and(Coming::there) {
            match self.coming.take().map(|c| c.taken().and_then(|(w, made)| Running::new(w, Some(made), &self.o, &self.page))) {
                Some(Ok(r)) => self.running = Some(r),
                Some(Err(e)) => return self.failed(events, e),
                None => {}
            }
        }
        if let Some(c) = &mut self.coming {
            return events.set_control_flow(c.waits().map_or(ControlFlow::Poll, ControlFlow::WaitUntil));
        }
        let Some(r) = &mut self.running else { return };
        // (The player's frame limit: the next frame waited for.)
        #[cfg(feature = "driven")]
        let each = r.each();
        #[cfg(not(feature = "driven"))]
        let each = r.screened.frame_time().map(Duration::from_secs_f64);
        if let Some(each) = each {
            let (now, next) = (Instant::now(), r.steps.next(r.paced, each));
            if now < next {
                events.set_control_flow(ControlFlow::WaitUntil(next));
                r.due = Some(next);
                return;
            }
            // (How long after its time it was woken: a frame late for that was told late for nothing.)
            if let Some(late) = r.due.take().map(|due| now.saturating_duration_since(due).as_nanos() as u64) {
                r.profiler.note(&"woken after its time", Lane::Frame, r.profiler.now().saturating_sub(late).max(1), late);
            }
            r.paced = if now - next < each { next } else { now };
        }
        events.set_control_flow(ControlFlow::Poll);
        r.window.request_redraw();
    }
}

/// The card's clock, for a scene of its own (`switching::Others`).
pub(crate) type Clock = Times;
/// The card's clock for the scene beside, made the first time it is drawn (`beside.rs`).
pub(crate) fn timed<'a>(times: &'a mut Option<Option<Times>>, card: &Card) -> Option<&'a mut Times> {
    times.get_or_insert_with(|| Times::new(&card.device, &card.queue)).as_mut()
}
/// What its last frame read took, ms.
pub(crate) fn took(times: &Option<Option<Times>>) -> Option<f64> {
    Some(times.as_ref()?.as_ref()?.last.iter().map(|(_, ms)| ms).sum())
}
/// Its passes read back, as they come.
pub(crate) fn times_sent(times: &mut Option<Option<Times>>) {
    if let Some(Some(t)) = times {
        t.sent();
    }
}
