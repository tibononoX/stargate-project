//! The screens over the game (`ui`): the window's events made into what they are told, where one is made into what they show, what they draw laid
//! over the frame, and the player's settings, read at the start and written when changed, put to work in the world, the scene and the window.
use std::path::PathBuf;
use web_time::Instant;

use draw::scene::Scene;
use ui::settings::{Api, Edges, Graphics, Settings};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::KeyCode;
use world::moment::Reach;
use world::pieces::nodes::Detail;

use crate::card::Card;
use crate::flown::Flown;
use crate::hinted::{Fresh, Hinted};

/// The settings' file, beside the program's own files (out of git).
pub const FILE: &str = "settings.json";
/// Full screen: a window with no frame as large as the screen it is on, at that screen's own size; the screen itself is never set to another.
const WHOLE: winit::window::Fullscreen = winit::window::Fullscreen::Borderless(None);
/// What the screens ask of the program.
pub type Wishes = ui::Asked;

/// The key of the window a button of the developer's panel stands for.
pub fn key_of(d: ui::Do) -> winit::keyboard::KeyCode {
    use winit::keyboard::KeyCode;
    match d {
        ui::Do::Walk => KeyCode::F6,
        ui::Do::Later => KeyCode::PageUp,
        ui::Do::Sooner => KeyCode::PageDown,
        ui::Do::Edges => KeyCode::F7,
        ui::Do::Glow => KeyCode::F2,
        ui::Do::Waits => KeyCode::F10,
        ui::Do::Times => KeyCode::F8,
        ui::Do::Lose => KeyCode::F9,
        ui::Do::Levels => KeyCode::F4,
        ui::Do::Hud => KeyCode::F5,
        ui::Do::Mark => KeyCode::F12,
    }
}

pub struct Screened {
    pub ui: ui::Screens,
    painter: Option<draw::screens::Screens>,
    /// The star map's own drawing, under the screens.
    mapper: Option<draw::map::Mapper>,
    /// The same being made ahead.
    pub(crate) mapping: crate::maps_ahead::MapsAhead,
    pub input: ui::Input,
    file: Option<PathBuf>,
    began: Instant,
    here: ui::Here,
    /// The build's word, shown while the game has none of its own.
    built: Option<ui::Toast>,
    /// The free camera as it was last named on the screen, and the body it goes by.
    camera: Option<(&'static str, Option<u32>)>,
    /// What the hints were last made for.
    hinted: Option<Hinted>,
    fresh: Fresh,
    /// The world last named for the map, and the body its system's map calls it.
    galaxy: Option<crate::whereabouts::Named>,
    sights: crate::whereabouts::standing::Sights,
    /// What the developer's panel is told of the frames and of how fast one goes.
    pub watch: crate::watched::Watch,
    /// The mouse turns the view (the window's catch): the dot in its middle.
    pub aim: bool,
    /// The game started full screen by a word (`--full`), whatever its settings had: what those said then. So till that setting is changed.
    pub full: Option<bool>,
    /// `--drawn`: so many points in the place of those "Resolution" says, where it does not say Full: a small window tries what a large one has.
    pub drawn: Option<u32>,
    /// The settings could not be written the last time.
    pub unkept: bool,
}

impl Screened {
    /// The settings read from `file` (none: a run that tries or times something, which plays as the game's own defaults, in a window, and writes nothing).
    pub fn new(file: Option<PathBuf>, dev: bool) -> Screened {
        let mut settings = file.as_ref().and_then(|f| crate::files::text(f)).map_or_else(Settings::default, |w| Settings::read(&w));
        settings.graphics.full_screen &= file.is_some();
        // (Turned on by the player in the console, it stays so.)
        let dev = dev || settings.interface.dev;
        Screened::made(settings, file, dev)
    }
    fn made(settings: Settings, file: Option<PathBuf>, dev: bool) -> Screened {
        Screened {
            ui: ui::Screens::new(settings, dev),
            painter: None,
            mapper: None,
            mapping: Default::default(),
            input: ui::Input::default(),
            file,
            began: Instant::now(),
            here: ui::Here::default(),
            camera: None,
            hinted: None,
            fresh: Fresh::default(),
            built: None,
            galaxy: None,
            sights: Default::default(),
            watch: Default::default(),
            aim: false,
            full: None,
            drawn: None,
            unkept: false,
        }
    }
    /// The game's screens for another program's view (the Ascended Editor): the player's settings read from `file`, never written.
    pub fn reading(file: &std::path::Path) -> Screened {
        let settings = std::fs::read_to_string(file).map_or_else(|_| Settings::default(), |w| Settings::read(&w));
        Screened::made(settings, None, false)
    }
    /// The settings a run starts with, before its window: whether it is to speak to the card by Vulkan.
    pub fn vulkan(file: &std::path::Path) -> bool {
        crate::files::text(file).is_some_and(|w| Settings::read(&w).graphics.api == Api::Vulkan)
    }

    /// A window's event, as far as the screens are told it (its keys: `keyed`).
    pub fn event(&mut self, e: &WindowEvent) {
        let i = &mut self.input;
        match e {
            WindowEvent::CursorMoved { position, .. } => i.pointer = Some([position.x as f32, position.y as f32]),
            WindowEvent::CursorLeft { .. } => i.pointer = None,
            // (Its other buttons press nothing: a side button over Quit quit the game.)
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => i.clicks.push((0, *state == ElementState::Pressed)),
            WindowEvent::MouseInput { state, button: MouseButton::Right, .. } => i.clicks.push((1, *state == ElementState::Pressed)),
            WindowEvent::MouseWheel { delta: MouseScrollDelta::LineDelta(_, y), .. } => i.wheel += y,
            WindowEvent::MouseWheel { delta: MouseScrollDelta::PixelDelta(p), .. } => i.wheel += p.y as f32 / 40.0,
            _ => {}
        }
    }
    /// A key, as the window tells it: by its place on the keyboard, if it has one; held on (`repeat`); what it types.
    pub fn keyed(&mut self, key: Option<KeyCode>, (down, repeat): (bool, bool), text: Option<&str>) {
        if let Some(k) = key.filter(|_| !repeat).and_then(crate::controls::named) {
            self.input.keys.push((k, down));
        }
        if let (true, Some(t)) = (down, text) {
            self.input.text.extend(t.chars().filter(|c| !c.is_control()));
        }
    }
    /// Where the compass is on foot, while one is shown: left, top, width and height, as shares of the picture's own.
    pub fn compass(&self) -> Option<[f32; 4]> {
        self.here.compass.as_ref()?;
        Some(ui::ground::compass_in(self.input.size, self.input.larger))
    }
    /// Driven by orders: the player's settings as they were read, never written, in a window; what the screens show told as text.
    pub fn apart(&mut self) {
        self.file = None;
        self.ui.settings.graphics.full_screen = false;
        self.ui.tells();
    }

    /// The address book asked: an address picked is where one goes, lit on the DHD, and shuts it; Esc shuts it.
    pub fn booked(flown: Option<&mut Flown>, asks: Option<ui::book::Asks>) {
        let (Some(f), Some(asks)) = (flown, asks) else { return };
        if let ui::book::Asks::Pick(seed) = asks {
            f.goes_to_system(seed);
        }
        if let Some(g) = &mut f.gated {
            g.hand.shut_book();
        }
    }
    /// What was asked of the player's own places done; the bookmarks the settings had are moved among them.
    pub fn placed(&mut self, flown: Option<&mut Flown>, asks: Vec<ui::Placing>) {
        if flown.is_some_and(|f| f.places_asked(asks, &mut self.ui.settings.book.stars, self.input.size)) {
            self.write();
        }
    }
    /// A key pressed in play: the address book's, the player's, opens or shuts it; at the jumper's controls with its HUD up, a key that is also its
    /// displays' is theirs.
    pub fn book_key(&self, key: KeyCode, flown: Option<&mut Flown>) {
        let Some(name) = crate::controls::named(key) else { return };
        let c = self.ui.settings.controls.controls();
        let shows = |f: &Flown| f.hud_takes()[0] && c.binds.buttons[sim::binds::DISPLAYS..].iter().flatten().any(|p| *p == sim::binds::Press::Key(name));
        if name == c.own[3]
            && let Some(f) = flown
            && !shows(f)
            && let Some(g) = f.gated.as_mut()
        {
            g.hand.book_key();
        }
    }

    /// The card was lost: what was on it is made again on the next.
    pub fn lost(&mut self) {
        (self.painter, self.mapper, self.mapping) = Default::default();
        self.ui.again();
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        card: &Card,
        encoder: &mut wgpu::CommandEncoder,
        into: &wgpu::TextureView,
        size: [u32; 2],
        format: wgpu::TextureFormat,
        flown: Option<&Flown>,
        (kept, cubes): (Vec<ui::Kept>, &[(i32, &wgpu::TextureView)]),
    ) -> ui::Asked {
        let asked = self.told(size, flown, kept);
        self.laid(card, encoder, into, size, format, cubes);
        asked
    }
    /// A frame of the screens worked out, for a window of so many pixels: before the world is drawn, which they may hide (`fills`). What they ask.
    pub fn told(&mut self, size: [u32; 2], flown: Option<&Flown>, kept: Vec<ui::Kept>) -> ui::Asked {
        self.input.size = size;
        self.input.time = self.began.elapsed().as_secs_f64();
        let full = self.ui.shown.is_some() || self.ui.dev.0;
        if let Some(f) = flown {
            // (One of the jumper's options turned, by its key or in its list: the player's choice from then on.)
            if f.hud.keep(&mut self.ui.settings.game) {
                self.write();
            }
            let now = self.fresh.told(Hinted::of(f), self.input.time);
            if self.hinted != Some(now) {
                (self.here.hints, self.hinted) = (now.said(&self.ui.settings.controls.controls(), &self.ui.pick.caps), Some(now));
            }
            self.here.toast = f.ramp_warned().map(|text| ui::Toast { text, busy: true }).or(f.no_ground().map(|text| ui::Toast { text, busy: false })).or(self.built);
            self.pointed_told(f);
            self.here.fits = Some(crate::whereabouts::fits(f));
            if full {
                self.watch.open = self.ui.shown;
                self.here.pace = self.ui.dev.0.then(|| f.pace());
                crate::whereabouts::here_of(&mut self.here, &mut self.galaxy, f, (self.ui.dev.0.then_some(&mut self.watch), size));
            }
        }
        if let Some(m) = self.here.map.as_mut() {
            if let Some(f) = flown.filter(|_| full) {
                m.stands = self.sights.stands(f, &kept);
            }
            m.grounds = kept;
        }
        let gated = flown.and_then(|f| f.gated.as_ref());
        let tried = self.ui.settings.book.tried;
        let book = |d: &crate::dialled::Dialled| crate::booked::book_of(d, tried);
        // (The galaxy's systems are the address book's.)
        if let Some(m) = self.here.map.as_mut().filter(|_| full) {
            m.book = gated.and_then(|g| g.dialled.as_ref()).map(book);
        }
        self.here.book = gated.filter(|g| g.hand.book() != sim::dhd_use::Book::Shut).and_then(|g| g.dialled.as_ref()).map(book);
        self.here.aim = self.aim && flown.is_some_and(|f| f.walks && !f.seated);
        // (A world being opened: its loading screen, nothing else of play's; none told where there is no world yet, `loading`.)
        if let Some(f) = flown {
            self.here.loading = f.loading().map(crate::loading::shown);
        }
        self.here.tunnel = flown.is_some_and(|f| f.trip.covers());
        let loading = self.here.loading.is_some();
        self.here.aim &= !loading;
        // (The compass at the top of the view on foot, no screen open; none in the place behind a gate's water, which has no north.)
        self.here.compass = flown.filter(|f| self.ui.shown.is_none() && !loading && !f.crossing.within).and_then(crate::whereabouts::compass_of);
        // (One's own places are lent to the screens for this frame alone; where one goes, in play too.)
        (self.here.places.going, self.here.places.said) = (None, None);
        if let Some(f) = flown.filter(|f| full || self.here.book.is_some() || f.placed.marks.to.is_some() || (f.walks && !f.seated)) {
            self.here.places = f.places_lent();
        }
        let (_, asked) = self.ui.frame(&mut self.input, &self.here);
        self.here.places.marks = None;
        if asked.changed {
            // (Its keys may be others now: the hints said anew.)
            self.hinted = None;
            self.write();
        }
        asked
    }
    /// The body the free camera points at, by its name (asked for as it changes alone).
    fn pointed_told(&mut self, f: &Flown) {
        self.here.speed = f.free_speed();
        let camera = f.camera_shown();
        if camera != self.camera {
            (self.here.camera, self.camera) = (camera.map(|(c, by)| (c, by.and_then(|id| f.called(id)).map(|name| (name, 0.0)))), camera);
        }
        if let (Some((_, Some(by))), Some(far)) = (&mut self.here.camera, f.camera_far()) {
            by.1 = far;
        }
        let Some(p) = f.pointed() else {
            self.here.pointed = None;
            return;
        };
        let name = self.here.pointed.take().filter(|was| was.id == p.id).map(|was| was.name).or_else(|| f.called(p.id));
        self.here.pointed = name.map(|name| ui::Pointed { id: p.id, name, far: p.far, on: p.on.map(|c| c as f32), large: p.large as f32 });
    }
    /// Whether the star map hides the whole window in the frame worked out: nothing of the world is seen, so nothing of it is drawn.
    pub fn fills(&self, size: [u32; 2]) -> bool {
        self.ui.shapes().map.as_ref().is_some_and(|m| m.fills(size))
    }
    /// The frame worked out (`told`) laid over what `into` holds.
    pub fn laid(&mut self, card: &Card, encoder: &mut wgpu::CommandEncoder, into: &wgpu::TextureView, size: [u32; 2], format: wgpu::TextureFormat, cubes: &[(i32, &wgpu::TextureView)]) {
        let shapes = self.ui.shapes();
        self.mapper = self.mapper.take().or_else(|| self.mapping.take());
        if let Some(map) = &shapes.map {
            let mapper = self.mapper.get_or_insert_with(|| draw::map::Mapper::new(&card.device, format));
            mapper.draw(&card.device, &card.queue, encoder, into, size, map, cubes);
        }
        if !shapes.none() {
            let painter = self.painter.get_or_insert_with(|| draw::screens::Screens::new(&card.device, format));
            painter.draw(&card.device, &card.queue, encoder, into, size, shapes);
        }
    }

    /// The keys' hints drawn by who lends the view, none over the game: what they say then (`keys`).
    pub fn keys_apart(&mut self) {
        self.here.hints_apart = true;
    }
    pub fn keys(&self) -> &[(ui::help::Verb, String, &'static str)] {
        &self.here.hints
    }
    /// Whether a world is being opened, its loading screen over all: nothing is then taken from the player.
    pub fn loads(&self) -> bool {
        self.here.loading.is_some()
    }
    /// Whether one is in the wormhole between two gates, to the end of its flash: play takes nothing from the player then, the screens Esc's menu alone.
    pub fn tunnel(&self) -> bool {
        self.here.tunnel
    }
    /// A world being opened before there is one (`Flown::new_told`): its loading screen, told outright.
    pub fn loading(&mut self, l: Option<crate::loading::Loading>) {
        self.opens(l.map(crate::loading::shown));
    }
    /// A loading screen in the caller's own words (a hidden run's window, `shown.rs`).
    pub fn opens(&mut self, o: Option<ui::loading::Opening>) {
        self.here.loading = o;
    }
    /// The build's word, a toast top right till another; none, nothing.
    pub fn building(&mut self, said: Option<ui::Toast>) {
        (self.built, self.here.toast) = (said, said);
    }

    /// The settings put to work: in the world flown, its scene, the window.
    /// The Sound page's settings, heard from the next beat.
    pub fn heard(&mut self, h: &mut crate::heard::Heard) {
        h.set(&self.ui.settings.sound);
        self.heard_by(h);
    }
    /// What it is heard through in fact, for its page to say: another device may be plugged in at any time; what was done on the screens, heard.
    pub fn heard_by(&mut self, h: &mut crate::heard::Heard) {
        h.screens(std::mem::take(&mut self.ui.did));
        let (s, by) = (&mut self.ui.settings.sound, h.through());
        (s.found, s.offered, s.headphones) = (by, h.offered(), by == ui::settings::Through::Headphones);
    }
    pub fn apply(&mut self, flown: Option<&mut Flown>, scene: Option<&mut Scene>, window: &winit::window::Window) {
        self.applied(flown, scene);
        let asked = self.asked_full();
        if window.fullscreen().is_some() != asked {
            window.set_fullscreen(asked.then_some(WHOLE));
        }
    }
    /// How its window is when it opens: over the whole screen at once, its loading screen too, where it is to be (a page's stays as its browser has it).
    pub fn window_opens(&mut self, full: bool) -> Option<winit::window::Fullscreen> {
        self.full = full.then_some(self.ui.settings.graphics.full_screen);
        (!cfg!(target_arch = "wasm32") && self.asked_full()).then_some(WHOLE)
    }
    /// Full screen, or back in its window, by its key: its setting changed, so kept, and shown so on its page.
    pub(crate) fn full_other(&mut self, window: &winit::window::Window) {
        self.full = None;
        self.ui.settings.graphics.full_screen = window.fullscreen().is_none();
        self.write();
        self.apply(None, None, window);
    }
    /// The keys named as the player's keyboard has them now; the hints said anew.
    pub(crate) fn keys_named(&mut self) {
        self.ui.pick.caps = ui::controls::Caps(crate::controls::caps());
        self.hinted = None;
    }
    /// Whether the window is to be full screen: as its setting has it, or as it was started, till that is changed.
    fn asked_full(&mut self) -> bool {
        let own = self.ui.settings.graphics.full_screen;
        self.full = self.full.filter(|then| *then == own);
        own || self.full.is_some()
    }
    /// The settings put to work in the world and its scene alone, not the window (the Ascended Editor's, whose window is its own).
    pub fn applied(&self, flown: Option<&mut Flown>, scene: Option<&mut Scene>) {
        let s = &self.ui.settings;
        let g = &s.graphics;
        if let Some(f) = flown {
            f.widen(s.game.wide);
            f.walking.plays(s.game.person.figure());
            (f.walking.bodiless, f.used.outlines) = (s.game.bodiless, s.interface.outlines);
            (f.motion, f.rays) = (f64::from(s.game.motion), f64::from(s.game.rays));
            f.hud.kept(&s.game);
            let c = s.controls.controls();
            (f.controls.binds, f.controls.own, f.controls.speed, f.controls.looks) = (c.binds, [c.own[0], c.own[1], c.own[4], c.own[5]], f64::from(c.look), c.looks);
            f.hud.displays.named(&f.controls.binds, &self.ui.pick.caps);
            drawn_by(f, g);
            if g.drawn.points().is_some() && self.drawn.is_some() {
                f.points = self.drawn;
            }
        }
        if let Some(scene) = scene {
            scene.smoothing().edges = match g.edges {
                Edges::Off => draw::smooth::Edges::Off,
                Edges::Simple => draw::smooth::Edges::Simple,
                Edges::Frames => draw::smooth::Edges::Frames,
            };
        }
    }

    /// The hour where one is set to `hour`.
    pub fn hour(&self, f: &mut Flown, hour: f64) {
        if let Some(now) = self.here.hour {
            f.later((hour - now + 12.0).rem_euclid(24.0) - 12.0);
        }
    }

    /// How long a frame is to take at the least, s; none, no limit.
    pub fn frame_time(&self) -> Option<f64> {
        let l = self.ui.settings.graphics.limit;
        (l > 0).then(|| 1.0 / f64::from(l))
    }

    pub(crate) fn dev_kept(&mut self, on: bool) {
        self.ui.settings.interface.dev = on;
        self.write();
    }
    fn write(&mut self) {
        if let Some(f) = &self.file {
            self.unkept = !crate::files::keep(f, &self.ui.settings.written());
        }
    }
}

/// A run that plays, not one that tries or times something: it reads the player's settings and writes them.
pub fn plays(t: &crate::told::Told) -> bool {
    t.shot.is_none() && t.time.is_none() && t.tour.is_none() && t.level.is_none() && t.pops.is_none() && t.pops_finer.is_none() && t.reference.is_none() && t.weigh.is_none() && t.sunmap.is_none() && t.lights.is_none()
}

/// A picture's or a timing's told a quality (`--quality`), and how many points at the most (`--drawn`), over the quality's own.
pub fn drawn_as_told(f: &mut Flown, level: Option<ui::settings::Level>, points: Option<u32>) {
    if let Some(level) = level {
        let mut g = Graphics::default();
        g.at(level);
        drawn_by(f, &g);
    }
    f.points = points.or(f.points);
}
/// What a card gets: the one place where the player's Graphics settings become numbers. The settings stay the player's own: what else is to hold a number down
/// (a card of little memory, ticket 293) does it here, after they are read, and never writes them.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Gets {
    /// How fine its land is; how far its near ground, its grass and its trees go.
    detail: Detail,
    reach: Reach,
    /// How many points the world is drawn at, at the most; none, the window's own.
    points: Option<u32>,
    /// No more worlds made ahead than the one gone to and the one left.
    few: bool,
}
/// How fine the first world of a run is made, its settings not read yet.
pub fn at_first(small: bool) -> Detail {
    Gets::of(&Graphics::default(), small).detail
}
/// How fine a world is drawn and how far, by the player's Graphics settings; and by its card, if it is a small one.
fn drawn_by(f: &mut Flown, g: &Graphics) {
    let gets = Gets::of(g, f.small);
    f.detailed(gets.detail);
    f.over.under.reach = gets.reach;
    f.points = gets.points;
    f.others.ahead.thrift |= gets.few;
}
impl Gets {
    /// `small`: a card of about 4 GB (`Card::is_small`). What it holds less of is what is seen least: with all of it such a card was full by its first world's gate, and 1.8 GB
    /// over by a moon (an RTX 3050, 2026-12-31, ticket 293). Half the pages: at the most 0.8 % of a picture's points differ by more than 8 of 255.
    fn of(g: &Graphics, small: bool) -> Gets {
        let usual = Detail { pages: if small { world::pieces::PAGES / 2 } else { world::pieces::PAGES }, ..Detail::default() };
        let detail = g.land.of([
            Detail { k: 2.5, finest: 120.0, morph: 0.3, ..usual },
            Detail { k: 3.0, finest: 160.0, morph: 0.3, ..usual },
            usual,
            Detail { k: 6.0, finest: 300.0, morph: 0.3, ..usual },
        ]);
        let detail = Detail { high: g.aloft.of([2.0, 2.5, usual.high, 3.0]), ..detail };
        let near = g.ground.of([200.0f32, 230.0, 270.0, 400.0]) - 35.0;
        let reach = Reach {
            near: [near * 130.0 / 235.0, near],
            grass: g.grass.of([200.0, 500.0, 750.0, 1000.0]),
            trees: g.trees.of([3000.0, 5000.0, 6500.0, 8000.0]),
            models: g.trees.of([60.0, 100.0, 150.0, 150.0]),
            parallax: g.depth.of([0.0, 6.0, 10.0, 15.0]),
            surf: g.surf,
        };
        Gets { detail, reach, points: g.drawn.points(), few: small }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mouse's side buttons and its wheel's press nothing on a screen.
    #[test]
    fn its_left_and_right_buttons_alone_click() {
        let mut s = Screened::new(None, false);
        for button in [MouseButton::Back, MouseButton::Left, MouseButton::Middle, MouseButton::Right] {
            s.event(&WindowEvent::MouseInput { device_id: winit::event::DeviceId::dummy(), state: ElementState::Pressed, button });
        }
        assert_eq!(s.input.clicks, [(0, true), (1, true)]);
    }

    /// Not a player's until they ask for it in the console; then theirs at each start, till they turn it off. In our own builds always.
    #[test]
    fn dev_mode_is_kept_once_it_is_turned_on() {
        let dir = std::env::temp_dir().join(format!("stargate-dev-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let begins = |ours: bool| Screened::new(Some(dir.join(FILE)), ours);
        assert!(!begins(false).ui.dev.1 && begins(true).ui.dev.1);
        begins(false).dev_kept(true);
        assert_eq!(begins(false).ui.dev, (false, true), "it may be opened, and is not by itself");
        begins(false).dev_kept(false);
        assert!(!begins(false).ui.dev.1);
        std::fs::remove_dir_all(&dir).expect("cleared");
    }

    /// What each quality gives of the land, its height and its ground, as before they were set apart; each alone changes its own.
    #[test]
    fn the_land_from_the_air_and_the_grounds_depth_are_set_apart() {
        use ui::settings::Level;
        let of = |g: &Graphics| { let t = Gets::of(g, false); (t.detail.k, t.detail.high, t.reach.near[1], t.reach.parallax) };
        let each = Level::ALL.map(|l| {
            let mut g = Graphics::default();
            g.at(l);
            of(&g)
        });
        assert_eq!(each, [(2.5, 2.0, 165.0, 0.0), (3.0, 2.5, 195.0, 6.0), (4.0, 3.0, 235.0, 10.0), (6.0, 3.0, 365.0, 15.0)]);
        assert_eq!(of(&Graphics { aloft: Level::Low, ..Graphics::default() }), (4.0, 2.0, 235.0, 10.0));
        assert_eq!(of(&Graphics { depth: Level::Low, ..Graphics::default() }), (4.0, 3.0, 235.0, 0.0));
    }
    /// The surf is simulated at every quality but Low; by itself, it changes nothing else.
    #[test]
    fn the_surf_is_left_out_at_low_alone() {
        use ui::settings::Level;
        let each = Level::ALL.map(|l| {
            let mut g = Graphics::default();
            g.at(l);
            Gets::of(&g, false).reach.surf
        });
        assert_eq!(each, [false, true, true, true]);
        let usual = Gets::of(&Graphics::default(), false);
        assert_eq!(Gets::of(&Graphics { surf: false, ..Graphics::default() }, false), Gets { reach: Reach { surf: false, ..usual.reach }, ..usual });
    }
    /// Every quality leaves the window all its points; "Resolution", the player's own pick, holds them.
    #[test]
    fn each_quality_gets_its_points() {
        use ui::settings::Level;
        let points = Level::ALL.map(|l| {
            let mut g = Graphics::default();
            g.at(l);
            Gets::of(&g, false).points
        });
        assert_eq!(points, [None; 4]);
        let held = ui::settings::Drawn::ALL.map(|drawn| Gets::of(&Graphics { drawn, ..Graphics::default() }, false).points);
        assert_eq!(held, [Some(1920 * 1080), Some(2560 * 1440), None]);
    }
    /// A small card holds less, at any quality, and is drawn as fine and as far as another; any other has all of it.
    #[test]
    fn a_small_card_holds_less_and_no_other_does() {
        for l in ui::settings::Level::ALL {
            let mut g = Graphics::default();
            g.at(l);
            let [usual, small] = [false, true].map(|s| Gets::of(&g, s));
            assert_eq!((usual.detail.pages, usual.few, small.detail.pages, small.few), (1024, false, 512, true));
            assert_eq!(small, Gets { few: true, detail: Detail { pages: 512, ..usual.detail }, ..usual });
        }
        assert_eq!(at_first(false), Detail::default());
    }

    /// A player's game opens over the whole screen, unless they chose a window; what tries or times something, and what is driven, in a window.
    #[test]
    fn it_opens_over_the_whole_screen_for_a_player_alone() {
        let file = std::env::temp_dir().join(format!("stargate-opens-{}.json", std::process::id()));
        _ = std::fs::remove_file(&file);
        assert_eq!(Screened::new(Some(file.clone()), false).window_opens(false), Some(WHOLE), "nothing kept yet");
        std::fs::write(&file, r#"{"graphics":{"whole_screen":false}}"#).expect("written");
        let mut chose = Screened::new(Some(file.clone()), false);
        assert_eq!((chose.window_opens(false), chose.window_opens(true)), (None, Some(WHOLE)), "a window chosen; by a word all the same");
        // (A file of before has a window that nobody chose: it was the game's own start.)
        std::fs::write(&file, r#"{"graphics":{"full_screen":false,"limit":120}}"#).expect("written");
        let mut before = Screened::new(Some(file.clone()), false);
        assert_eq!((before.window_opens(false), before.ui.settings.graphics.limit), (Some(WHOLE), 120));
        _ = std::fs::remove_file(&file);
        assert_eq!(Screened::new(None, false).window_opens(false), None);
        let mut driven = Screened::new(Some(file), false);
        driven.apart();
        assert_eq!(driven.window_opens(false), None);
    }

    /// Started full screen by a word, it is so whatever its settings had, till that setting is changed: by it from then on.
    #[test]
    fn full_screen_by_a_word_holds_till_its_setting_is_changed() {
        let mut s = Screened::new(None, false);
        s.ui.settings.graphics.full_screen = false;
        assert!(!s.asked_full(), "in a window as its settings have it");
        s.full = Some(false);
        assert!(s.asked_full() && s.asked_full(), "full screen as it was asked, and stays so");
        s.ui.settings.graphics.full_screen = true;
        assert!(s.asked_full(), "by its setting now");
        s.ui.settings.graphics.full_screen = false;
        assert!(!s.asked_full(), "back in its window by its setting");
    }
}
