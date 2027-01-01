//! The screens: the pause menu and its options, the hints in the corner, where one is, the star map, the developer's panel. Drawn in the gate
//! room's look (docs/UI_STYLE.md) by egui, into plain lists of triangles (`packet::screens`) that `draw` lays over the frame. Told each frame what
//! the window did (`Input`) and where one is (`Here`); gives what the game is asked (`Asked`). Knows nothing of the card nor the window.
pub mod book;
pub mod chrome;
pub mod console;
pub mod controls;
mod controls_page;
mod dev;
pub mod help;
pub mod input;
pub mod letters;
pub mod loading;
pub mod look;
pub mod map;
mod menu;
mod padded;
mod pages;
mod pick;
pub mod settings;
pub mod shapes;
pub mod stored;
mod pointed;
mod toast;
pub mod told;
mod tune;
pub use egui::CursorIcon;
pub use pointed::Pointed;
pub use toast::Toast;

use egui::output::OutputEvent;
use egui::{Context, Event, Id, Modifiers, PointerButton, Pos2, RawInput, ViewportId, pos2, vec2};
use packet::screens::Shapes;
use sim::binds::Key;

use map::marked::Own;

pub use map::{decimals as pull_decimals, kind as body_kind, radius_km as body_radius_km};
pub use map::{Chart, EARTH, Kept, Level as MapLevel, Map, Stands, Want, framed as map_framed, ground};
pub use map::marked::{Placing, Places};
pub use map::going;
pub use settings::Settings;

/// What the window did since the last frame. Emptied by `Screens::frame`.
#[derive(Clone, Debug, Default)]
pub struct Input {
    pub size: [u32; 2],
    /// How many times larger than a window that size has them, a small one read from afar; under 1, as it has them.
    pub larger: f32,
    /// Seconds since the program began.
    pub time: f64,
    /// Where the pointer is, px from the window's top left; none, out of it.
    pub pointer: Option<[f32; 2]>,
    /// Its buttons pressed (true) or let go: 0 the left, 1 the right.
    pub clicks: Vec<(usize, bool)>,
    /// The wheel turned, lines.
    pub wheel: f32,
    /// Keys pressed (true) or let go, by their place on the keyboard.
    pub keys: Vec<(Key, bool)>,
    /// What was typed.
    pub text: String,
    /// A controller's buttons pressed: with no device, a standard pad's, as the standard one has them; else that device's, by its number.
    pub pad: Vec<(Option<String>, usize)>,
    /// The axes just pressed one way, where one is bound as a button.
    pub pushed: Vec<sim::binds::Press>,
    /// How far the mouse moved, px.
    pub moved: [f64; 2],
    /// The controllers plugged in, as they are held (the Controls page shows them).
    pub pads: Vec<PadShown>,
    /// Whether a device may be picked to be read whole: in a page, whose browser shows a few of its buttons else.
    pub may_ask: bool,
    /// The star map asked for by a controller: as its key does.
    pub map: bool,
    /// What an order asks of a control (`told`).
    pub asks: Vec<told::Ask>,
}

/// A controller as it is held: its name, whether it is laid out as the standard one, its axes (-1 to 1, down +; none, not heard from yet:
/// Windows tells an axis once it moves), its buttons down.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PadShown {
    pub name: String,
    pub standard: bool,
    pub axes: Vec<Option<f32>>,
    pub buttons: Vec<bool>,
}
/// Where a device's hats come among its axes (not a standard pad's): each two, across then up and down.
pub const HAT: usize = 32;

/// Where one is and what is to be shown of it.
#[derive(Clone, Debug, Default)]
pub struct Here {
    /// Its world's name.
    pub world: String,
    /// The hour there, 0 to 24.
    pub hour: Option<f64>,
    /// Its latitude and longitude, degrees, and how high, m; none in space.
    pub on: Option<[f64; 3]>,
    /// What the keys do here, at this moment: a key's name, what it does.
    pub hints: Vec<(help::Verb, String, &'static str)>,
    /// They are shown by who lent the view (the Ascended Editor, behind its "?"): none is drawn over the game.
    pub hints_apart: bool,
    /// What the star map shows; none, no map yet.
    pub map: Option<Map>,
    /// The star map's level that fits where one is.
    pub fits: Option<MapLevel>,
    /// The developer's panel's figures, in groups; none in a game for players.
    pub dev: Option<Vec<DevLine>>,
    /// How the worlds' clock goes on, for that panel's controls of it.
    pub pace: Option<sim::clock::Pace>,
    /// The address book, open; none, shut.
    pub book: Option<book::Book>,
    /// The player's own places, while something of them may be shown.
    pub places: Places,
    /// The mouse turns the view: the dot in its middle shown.
    pub aim: bool,
    /// A word top right (the build's, from `tools/dev.ps1`); none, nothing.
    pub toast: Option<Toast>,
    /// Out in space with the free camera: the body it points at; none, nothing is.
    pub pointed: Option<Pointed>,
    /// How fast the free camera goes, m/s, and how many times as fast as a ship the wheel has it, while it is to be seen.
    pub speed: Option<(f64, f64)>,
    /// Which of the free cameras it is, and the body it goes by and how far its ground is, m, while that is to be seen.
    pub camera: Option<(&'static str, Option<(String, f64)>)>,
    /// On foot: where one looks and the gate's way, for the compass at the top of the view; none, no compass.
    pub compass: Option<map::ground::Compass>,
    /// A world being opened: its loading screen over the view (`loading`); nothing is taken from the player meanwhile, for play or for a menu.
    pub loading: Option<loading::Opening>,
    /// In the wormhole between two gates, to the end of its flash: nothing is shown over it nor taken from the player, but Esc's menu and its pages.
    pub tunnel: bool,
}

/// What the screens ask of the game this frame.
/// What was done on the screens that is heard (`Ui::did`): not what was only pointed at, nor what the game says of itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Did {
    /// A button, one of a list, a place of the map.
    pub pressed: bool,
    /// A bar moved.
    pub set: bool,
    pub opened: bool,
    pub shut: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Asked {
    pub quit: bool,
    /// Back where the run began (the pause menu's Respawn).
    pub respawn: bool,
    /// A device to be read whole: the browser's list of them (`Input::may_ask`).
    pub device: bool,
    /// The settings changed: to be put to work, and written.
    pub changed: bool,
    /// A screen is open: the keys and the mouse are its own, not play's.
    pub holds: bool,
    /// The hour where one is set, 0 to 24, and how the worlds' clock is to go on: the developer's panel's alone.
    pub hour: Option<f64>,
    pub pace: Option<sim::clock::Pace>,
    /// The developer's panel's buttons pressed.
    pub dev: Vec<dev::Do>,
    /// The address book's ask.
    pub book: Option<book::Asks>,
    /// The star map's ground, open: its view so high, dragged, back over the player.
    pub ground: Option<map::ground::Asks>,
    /// The worlds whose grounds the star map asks for, the one shown biggest last (today's `neighbourGroundOf`).
    pub grounds: Vec<map::Want>,
    /// What is done to the player's own places.
    pub places: Vec<Placing>,
    /// A line given in the console.
    pub typed: Option<String>,
}
pub use dev::{DevLine, Do};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Game,
    Graphics,
    Sound,
    Controls,
    Interface,
}
impl Page {
    pub const ALL: [Page; 5] = [Page::Game, Page::Graphics, Page::Sound, Page::Controls, Page::Interface];
    pub fn name(self) -> &'static str {
        ["Game", "Graphics", "Sound", "Controls", "Interface"][self as usize]
    }
}

/// What is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    Paused,
    Options(Page),
    Map(MapLevel),
}

/// How long a screen takes to be switched on, its words to come, to shut, a page's rows to slide in, s (UI_STYLE, "What moves").
pub const OPENS: f64 = 0.3;
pub const WORDS: f64 = 0.2;
pub const SHUTS: f64 = 0.17;
pub const SLIDES: f64 = 0.16;

pub struct Screens {
    /// What was done on the screens since it was last taken, to be heard.
    pub did: Did,
    ctx: Context,
    pub settings: Settings,
    /// What is open; none, the game alone.
    pub shown: Option<Shown>,
    /// What is drawn: what is open, or what is shutting.
    drawn: Option<Shown>,
    /// How far it is switched on, 0 to 1, and when that last changed, s.
    open: f32,
    last: f64,
    /// When the page last changed, s.
    paged: f64,
    page: Page,
    /// The developer's panel is open; it may be (a development build).
    pub dev: (bool, bool),
    /// The game's version, for the paused menu to say.
    pub version: String,
    pub pick: pick::Pick,
    pub console: console::Console,
    /// The toast last shown, and when it came, s.
    toasted: (Option<Toast>, f64),
    out: Shapes,
    raw: RawInput,
    /// The address book was open at the last frame; its search; it was being typed in.
    booked: bool,
    /// Where the developer's panel is drawn, while it is open: the pointer over it is its own, elsewhere the view's.
    dev_at: Option<egui::Rect>,
    /// What the star map keeps while it is open.
    mapped: map::State,
    /// The map's level that fits where one is, as last told.
    fits: MapLevel,
    query: String,
    typing: bool,
    /// The screens gone about in with a controller.
    padded: padded::Padded,
    /// What the last frame showed, as text, once asked (`tells`): for whoever drives the game by orders.
    pub told: Option<told::Screen>,
    /// How the pointer is to look over what the last frame showed: a hand over a star of the map, for the window to show.
    pub pointer: CursorIcon,
}

impl Screens {
    /// `dev`: whether the developer's panel may be opened.
    pub fn new(settings: Settings, dev: bool) -> Screens {
        let ctx = Context::default();
        look::set(&ctx);
        Screens {
            did: Did::default(),
            ctx,
            settings,
            shown: None,
            drawn: None,
            open: 0.0,
            last: 0.0,
            paged: 0.0,
            page: Page::Game,
            booked: false,
            pointer: CursorIcon::Default,
            dev_at: None,
            mapped: map::State::default(),
            fits: MapLevel::System,
            query: String::new(),
            typing: false,
            padded: padded::Padded::default(),
            dev: (false, dev),
            version: String::new(),
            pick: pick::Pick::default(),
            console: console::Console::default(),
            toasted: (None, 0.0),
            out: Shapes::default(),
            raw: RawInput::default(),
            told: None,
        }
    }
    /// What each frame shows told as text from now on (`told`).
    pub fn tells(&mut self) {
        told::asked(&self.ctx);
        self.told = Some(told::Screen::default());
    }

    /// On another card: its pictures, the letters', are made again.
    pub fn again(&mut self) {
        self.ctx = Context::default();
        look::set(&self.ctx);
        if self.told.is_some() {
            self.tells();
        }
    }

    /// What is drawn: what is open, or what is shutting.
    pub fn drawn(&self) -> Option<Shown> {
        self.drawn
    }

    /// What is open (not what is still shutting).
    pub fn shown(&self) -> Option<Shown> {
        self.shown
    }

    /// What this frame's clicks and changes add to what is heard.
    fn done(&mut self, ctx: &Context, events: &[OutputEvent], changed: bool) {
        // (Our own buttons tell no click of theirs: what was clicked is asked instead. A panel's empty part is no button, nor is a map where nothing is pointed at.)
        let empty = |id: Id| {
            let panel = ctx.pointer_interact_pos().and_then(|p| ctx.layer_id_at(p)).is_some_and(|l| id == l.id.with("move"));
            let map = ["galaxy map", "system map"].iter().any(|m| id == Id::NULL.with(*m));
            panel || (map && self.pointer != CursorIcon::PointingHand)
        };
        let told = events.iter().any(|e| matches!(e, OutputEvent::Clicked(_) | OutputEvent::DoubleClicked(_) | OutputEvent::TripleClicked(_)));
        let pressed = told || ctx.viewport(|v| v.interact_widgets.clicked).is_some_and(|id| !empty(id));
        self.did.pressed |= pressed;
        self.did.set |= changed && !pressed;
    }
    /// A screen opened, or another, or none.
    pub fn show(&mut self, s: Option<Shown>) {
        self.did.opened |= s.is_some() && self.shown.is_none();
        self.did.shut |= s.is_none() && self.shown.is_some();
        if matches!(s, Some(Shown::Map(_))) && !matches!(self.shown, Some(Shown::Map(_))) {
            self.mapped.opened();
        }
        if s.is_some() {
            self.drawn = s;
        }
        if let Some(Shown::Options(p)) = s {
            self.page = p;
        }
        if s != self.shown {
            self.paged = self.last;
        }
        self.shown = s;
        let caps = std::mem::take(&mut self.pick.caps);
        self.pick = pick::Pick::default();
        self.pick.caps = caps;
    }

    /// Esc, the map's key, the panel's: what they open and shut. True if the key was the screens'.
    fn keyed(&mut self, k: Key) -> bool {
        if self.pick.taking() {
            return true;
        }
        let map = self.settings.controls.own.get(2).map(|w| Key::of(w));
        match (self.shown, k.code()) {
            (_, "F3") if self.dev.1 => self.dev.0 = !self.dev.0,
            (None, "Escape") => self.show(Some(Shown::Paused)),
            (Some(Shown::Options(_)), "Escape") => self.show(Some(Shown::Paused)),
            // (In the map, Esc goes back a step first.)
            (Some(Shown::Map(mut l)), "Escape") => {
                if self.mapped.back(&mut l) {
                    (self.shown, self.drawn) = (Some(Shown::Map(l)), Some(Shown::Map(l)));
                } else {
                    self.show(None);
                }
            }
            (Some(_), "Escape") => self.show(None),
            (None, _) if Some(k) == map => self.show(Some(Shown::Map(self.fits))),
            (Some(Shown::Map(_)), _) if Some(k) == map => self.show(None),
            _ => return false,
        }
        true
    }

    /// The keys the game is not to see: Esc, and while a screen is open, all.
    pub fn holds(&self) -> bool {
        self.shown.is_some() || self.typing || self.console.is_open()
    }
    /// How far the star map's eye is on its way to, over the galaxy: for the tests.
    #[doc(hidden)]
    pub fn mapped_far(&self) -> f64 {
        self.mapped.far()
    }
    /// Whether a key, a button or a stick is asked for, to be bound.
    pub fn binds(&self) -> bool {
        self.pick.taking()
    }
    /// The pointer is over a screen (the developer's panel, while play goes on): its clicks are not play's.
    pub fn has_pointer(&self) -> bool {
        // (The screens are laid over the whole window: over the panel means in its own corner, not anywhere egui draws.)
        let on_dev = self.dev.0 && (egui::Popup::is_any_open(&self.ctx) || self.dev_at.zip(self.ctx.pointer_latest_pos()).is_some_and(|(r, p)| r.contains(p)));
        self.shown.is_some() || on_dev || (self.booked && self.ctx.is_pointer_over_egui())
    }

    /// What a controller does in them, and the keys that turn what is open, its pages or its levels.
    fn by_pad(&mut self, input: &mut Input, here: &Here) {
        // (Its view button, held, opened the map: it shuts it.)
        input.map |= matches!(self.shown, Some(Shown::Map(_))) && input.pad.iter().any(|(device, b)| device.is_none() && *b == padded::VIEW);
        let of = match self.shown {
            // (On the ground's map, its buttons; on the others, what is on them, by the arrows.)
            Some(Shown::Map(l)) if l != MapLevel::Ground => padded::Of::Map,
            Some(_) => padded::Of::Controls,
            None if here.book.is_some() && !here.tunnel => padded::Of::Controls,
            None => padded::Of::Nothing,
        };
        self.did.pressed |= self.padded.read(input, of, &self.ctx);
        // (Not while words are typed.)
        let tabbed = matches!(self.shown, Some(Shown::Options(_) | Shown::Map(_))) && !self.typing;
        if tabbed && !(input.keys.is_empty() && input.pad.is_empty() && input.pushed.is_empty()) {
            let binds = self.settings.controls.controls().binds;
            if let Some(next) = padded::turned(input, self.shown, &binds) {
                self.show(Some(next));
            }
        }
    }
    /// So much later: a screen on its way in or out.
    fn goes_on(&mut self, dt: f64) {
        let still = self.settings.game.motion <= 0.0;
        let want = if self.shown.is_some() { 1.0 } else { 0.0 };
        self.open = if still {
            want
        } else if want > self.open {
            (self.open + (dt / OPENS) as f32).min(1.0)
        } else if want < self.open {
            (self.open - (dt / SHUTS) as f32).max(0.0)
        } else {
            want
        };
        if self.open <= 0.0 && self.shown.is_none() {
            self.drawn = None;
        }
    }
    /// What its last frame is to draw.
    pub fn shapes(&self) -> &Shapes {
        &self.out
    }
    /// A frame: what was done to the window, where one is. Gives what is to be drawn, and what is asked.
    pub fn frame(&mut self, input: &mut Input, here: &Here) -> (&Shapes, Asked) {
        let mut asked = Asked::default();
        self.fits = here.fits.unwrap_or(MapLevel::System);
        if here.loading.is_some() {
            self.locked(input);
        } else {
            // (A binding being taken has a controller's buttons itself.)
            if !self.pick.taking() {
                self.by_pad(input, here);
            }
            if here.tunnel {
                self.tunnelled(input);
            }
        }
        // (Over play alone: a menu, the map, the book, a world being opened have the keys.)
        let may = self.shown.is_none() && here.loading.is_none() && !here.tunnel && here.book.is_none();
        asked.typed = self.console.keys(input, self.settings.controls.own.get(controls::CONSOLE).map_or(Key::of(controls::OWN_KEYS[controls::CONSOLE]), |w| Key::of(w)), may);
        let map = core::mem::take(&mut input.map).then(|| self.settings.controls.controls().own[2]);
        let pressed: Vec<Key> = input.keys.iter().filter(|(_, down)| *down).map(|(k, _)| *k).chain(map).collect();
        // (A key being bound takes what is pressed, Esc and the map's key with them.)
        self.pick.pads.clone_from(&input.pads);
        self.pick.may_ask = input.may_ask;
        let (changed, taken) = self.pick.take(&mut self.settings, &pressed, &input.pad, input.moved);
        asked.changed |= changed;
        if !taken {
            for k in &pressed {
                // (Esc clears the address book's search, else shuts it; while it is typed in, the keys are its own.)
                if here.book.is_some() && self.shown.is_none() && !here.tunnel && k.code() == "Escape" {
                    if self.query.is_empty() {
                        asked.book = Some(book::Asks::Shut);
                    } else {
                        self.query.clear();
                    }
                    continue;
                }
                // (The galaxy's search being typed in: its keys are its own, but Esc, which empties it.)
                let mapped = matches!(self.shown, Some(Shown::Map(_)));
                // (The Controls page's search too, but Esc, which goes back.)
                let optioned = matches!(self.shown, Some(Shown::Options(_)));
                if self.typing && (here.book.is_some() || mapped || optioned) && !((mapped || optioned) && k.code() == "Escape") {
                    continue;
                }
                if !self.keyed(*k) && matches!(self.shown, Some(Shown::Map(_))) {
                    self.mapped.keys.push(k.code().to_string());
                }
            }
            for (k, down) in &input.keys {
                match k.code() {
                    "ShiftLeft" | "ShiftRight" => self.mapped.shift = *down,
                    "ControlLeft" | "ControlRight" => self.mapped.ctrl = *down,
                    _ => {}
                }
            }
        }
        // (Taken for a binding, it presses nothing on the page: Space or Enter bound to a line in hand asked for its key again.)
        if taken {
            input.keys.retain(|(_, down)| !*down);
        }
        self.booked = here.book.is_some() && self.shown.is_none() && !here.tunnel;
        let dt = (input.time - self.last).clamp(0.0, 0.1);
        self.last = input.time;
        self.goes_on(dt);
        self.out.clear();
        if here.toast != self.toasted.0 {
            self.toasted = (here.toast, input.time);
        }
        asked.holds = here.tunnel;
        if !self.anything(here) {
            self.told.iter_mut().for_each(told::Screen::clear);
            self.pointer = CursorIcon::Default;
            input_cleared(input);
            return (&self.out, asked);
        }
        self.raw_from(input);
        let ctx = self.ctx.clone();
        let before = self.shown;
        let mut full = ctx.run_ui(std::mem::take(&mut self.raw), |ui| {
            self.drawn_ui(ui, here, &mut asked);
            self.padded.outlined(ui.ctx());
        });
        self.pointer = full.platform_output.cursor_icon;
        self.done(&ctx, &full.platform_output.events, asked.changed);
        self.shown_told(&ctx, &mut full, here.compass.is_some());
        // (A button chose another screen: shown as Esc would show it, what is drawn with it.)
        if self.shown != before {
            let chosen = self.shown;
            self.shown = before;
            self.show(chosen);
        }
        let ppp = full.pixels_per_point;
        let prims = ctx.tessellate(std::mem::take(&mut full.shapes), ppp);
        shapes::fill(&mut self.out, &prims, &full.textures_delta, ppp);
        full.textures_delta.clear();
        self.map_out(ppp);
        // (In a field of words alone: a control in hand on a controller has the keyboard too.)
        self.typing = ((here.book.is_some() && self.shown.is_none()) || matches!(self.shown, Some(Shown::Map(_) | Shown::Options(_)))) && ctx.text_edit_focused();
        asked.holds = self.holds() || here.loading.is_some() || here.tunnel;
        input_cleared(input);
        (&self.out, asked)
    }

    /// The star map's own drawing, under the screens.
    fn map_out(&mut self, scale: f32) {
        if let (Some(Shown::Map(_)), Some(c)) = (self.shown, self.mapped.cut.take()) {
            let draws = std::mem::take(&mut self.mapped.painted);
            self.out.map = (!draws.is_empty()).then(|| packet::map::Map { cut: [c.min.x, c.min.y, c.width(), c.height()], scale, draws });
        }
    }
    /// Whether anything is to be drawn: a menu, a loading screen, or what is play's own, none of it over the tunnel between two gates.
    fn anything(&self, here: &Here) -> bool {
        let plays = self.dev.0 || self.console.shows() || (!here.hints.is_empty() && !here.hints_apart) || here.toast.is_some() || here.book.is_some() || here.aim || here.pointed.is_some() || here.speed.is_some() || here.camera.is_some() || here.compass.is_some() || going::speaks(&here.places);
        self.drawn.is_some() || here.loading.is_some() || (plays && !here.tunnel)
    }

    /// What the frame shows, told to whoever drives the game (`told.rs`); the compass's sliding figures apart, where one is drawn. Then its lists' ends are
    /// faded (`look::fade`): told first, or their words would be told once a band.
    fn shown_told(&mut self, ctx: &egui::Context, full: &mut egui::FullOutput, compass: bool) {
        if let Some(t) = &mut self.told {
            t.read(ctx, full);
            if self.drawn.is_none() && compass {
                t.aside(map::ground::compass_at(ctx.content_rect()), full.pixels_per_point);
            }
        }
        look::fade(ctx, &mut full.shapes);
    }

    /// A world being opened takes nothing from the player, Esc's menu with the rest, and shuts what was open (the owner, 2026-12-23: "make sure the game
    /// cannot be interacted with WHILE loading").
    fn locked(&mut self, input: &mut Input) {
        input_cleared(input);
        (self.mapped.shift, self.mapped.ctrl) = (false, false);
        if self.shown.is_some() {
            self.show(None);
        }
    }

    /// In the wormhole, a loading screen of its own (the owner, 2026-12-23: "no UI should be shown above it and the player is basically locked out", "only
    /// exception is Esc menu and its submenus"): the map shut at once if it was open, nothing heard but Esc; with its menu open, the menu's own, as in play.
    fn tunnelled(&mut self, input: &mut Input) {
        if matches!(self.shown, Some(Shown::Map(_))) {
            self.show(None);
        }
        if matches!(self.drawn, Some(Shown::Map(_))) {
            (self.drawn, self.open) = (None, 0.0);
        }
        if self.shown.is_none() {
            let mut keys = std::mem::take(&mut input.keys);
            keys.retain(|(k, down)| *down && k.code() == "Escape");
            input_cleared(input);
            input.keys = keys;
            (self.typing, self.mapped.shift, self.mapped.ctrl) = (false, false, false);
        }
    }

    fn raw_from(&mut self, input: &Input) {
        let ppp = look::pixels_per_point(input.size) * input.larger.max(1.0);
        let r = &mut self.raw;
        r.viewport_id = ViewportId::ROOT;
        r.viewports.entry(ViewportId::ROOT).or_default().native_pixels_per_point = Some(ppp);
        r.screen_rect = Some(egui::Rect::from_min_size(Pos2::ZERO, vec2(input.size[0] as f32, input.size[1] as f32) / ppp));
        r.time = Some(input.time);
        r.focused = true;
        r.events.clear();
        let at = if self.padded.on { self.padded.points(&self.ctx) } else { None }.or(input.pointer.map(|[x, y]| pos2(x / ppp, y / ppp)));
        match at {
            Some(p) => r.events.push(Event::PointerMoved(p)),
            None => r.events.push(Event::PointerGone),
        }
        for (b, down) in &input.clicks {
            let button = if *b == 1 { PointerButton::Secondary } else { PointerButton::Primary };
            r.events.push(Event::PointerButton { pos: at.unwrap_or(Pos2::ZERO), button, pressed: *down, modifiers: Modifiers::NONE });
        }
        if input.wheel != 0.0 {
            r.events.push(Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: vec2(0.0, input.wheel),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: Modifiers::NONE,
            });
        }
        for (k, down) in &input.keys {
            if let Some(key) = egui_key(k.code()) {
                r.events.push(Event::Key { key, physical_key: None, pressed: *down, repeat: false, modifiers: Modifiers::NONE });
            }
        }
        if !input.text.is_empty() && !self.pick.taking() {
            r.events.push(Event::Text(input.text.clone()));
        }
        r.events.extend(input.asks.iter().cloned());
    }
    /// On a controller, what turns the tabs, as it is bound.
    fn turned(&self) -> Option<(String, &'static str)> {
        let turns = match self.shown {
            Some(Shown::Options(_)) => Some("Another page"),
            Some(Shown::Map(_)) => Some("Another level"),
            _ => None,
        };
        turns.filter(|_| self.padded.on && !self.pick.taking()).and_then(|does| {
            let b = self.settings.controls.controls().binds;
            let pad = |w: usize| b.buttons[w].iter().find(|p| matches!(p, sim::binds::Press::Button(None, _))).cloned();
            let name = |w: usize| pad(w).map(|p| controls::bound_name(&controls::Bound::Press(p), &self.pick.caps));
            Some((format!("{} / {}", name(sim::binds::TAB_LEFT)?, name(sim::binds::TAB_RIGHT)?), does))
        })
    }
    /// The keys an open menu takes, told at the bottom right.
    fn menu_hints(&self, here: &Here) -> &'static [(&'static str, &'static str)] {
        match self.shown {
            _ if self.pick.taking() => &[("Esc", "Keep it"), ("Delete", "Clear it")],
            Some(Shown::Paused) => &[("Esc", "Resume")],
            Some(Shown::Options(_)) => &[("Esc", "Back")],
            Some(Shown::Map(MapLevel::Ground | MapLevel::Planet)) if here.places.marks.is_some() => &[("Esc", "Back, or close the map"), ("P", "Mark the place under the pointer")],
            Some(Shown::Map(_)) => &[("Esc", "Back, or close the map")],
            None if here.book.is_some() && !here.tunnel => &[("Esc", "Close the address book")],
            None if self.console.is_open() => &[("Esc", "Close the console"), ("Up", "A line given before"), ("Tab", "Complete")],
            None => &[],
        }
    }

    fn drawn_ui(&mut self, ui: &mut egui::Ui, here: &Here, asked: &mut Asked) {
        look::glass(ui, self.settings.interface.glass);
        let screen = ui.max_rect();
        if let Some(o) = &here.loading {
            loading::drawn(ui.painter(), o, screen, (self.last, self.settings.game.motion <= 0.0));
        }
        let words = if self.settings.game.motion <= 0.0 { 1.0 } else { ((self.open - OPENS as f32 / (OPENS + WORDS) as f32).max(0.0) * 3.0).min(1.0) };
        let slide = if self.settings.game.motion <= 0.0 { 1.0 } else { ((self.last - self.paged) / SLIDES).clamp(0.0, 1.0) as f32 };
        if self.drawn.is_some() {
            look::vignette(ui.painter(), screen, self.open);
        }
        match self.drawn {
            Some(Shown::Paused) => menu::paused(ui, screen, (self.open, words, here.tunnel, &self.version), asked, &mut self.shown, &mut self.page),
            Some(Shown::Options(_)) => {
                let mut c = menu::Options { settings: &mut self.settings, page: &mut self.page, pick: &mut self.pick, shown: &mut self.shown };
                menu::options(ui, screen, (self.open, words, slide), &mut c, asked);
            }
            Some(Shown::Map(level)) => {
                let mut l = level;
                let fits = here.fits;
                let mut own = Own { told: &here.places, asks: &mut asked.places };
                let (asks, changed) = map::shown(ui, screen, (self.open, words, self.last), (here.map.as_ref(), &mut own), (&mut l, fits), &mut self.settings, &mut self.mapped);
                asked.changed |= changed;
                if asks.book.is_some() {
                    asked.book = asks.book;
                }
                asked.ground = self.mapped.ground_asks.take();
                asked.grounds = std::mem::take(&mut self.mapped.wanted);
                if self.shown.is_some() {
                    self.shown = if asks.shut { None } else { Some(Shown::Map(l)) };
                }
                self.drawn = Some(Shown::Map(l));
            }
            None => {}
        }
        // (Over a world being opened, and over the tunnel between two gates, none of play's: its compass, its aim, its hints.)
        let playing = here.loading.is_none() && !here.tunnel;
        if self.drawn.is_none() && playing {
            told_of_the_way(ui.painter(), screen, here);
            match &here.book {
                Some(b) => {
                    let mut own = Own { told: &here.places, asks: &mut asked.places };
                    asked.changed |= book::shown(ui, screen, b, (&mut self.settings.book, &mut own), &mut self.query, &mut asked.book);
                }
                None if here.aim => book::reticle(ui.painter(), screen, self.settings.interface.reticle),
                None => {}
            }
        }
        if self.drawn.is_none() && playing && self.console.shows() {
            self.console.drawn(ui, screen);
        }
        // (Between two gates one is nowhere.)
        if self.drawn.is_some() && !here.tunnel {
            menu::where_one_is(ui, screen, here, &self.settings, words);
        }
        // (The Controls page has boxes all down its right: no room for it there.)
        if self.dev.0 && !here.tunnel && self.drawn != Some(Shown::Options(Page::Controls)) {
            // (Beside a menu or the address book, which are at the left too: over it neither could be read.)
            let left = match self.drawn {
                Some(Shown::Paused) => menu::PAUSED[0] + menu::PAUSED[1] + 1.5,
                Some(Shown::Options(_)) => menu::options_wide(screen) / look::UNIT + 3.5,
                _ if here.book.is_some() => book::RIGHT + 1.5,
                _ if self.console.shows() => console::RIGHT + 1.5,
                _ => 1.2,
            };
            let most = if matches!(self.drawn, Some(Shown::Options(_))) { menu::SAID[1] + 1.0 } else { dev::HIGHEST };
            self.dev_at = Some(dev::panel(ui, (screen.left() + left * look::UNIT, most), here.dev.as_deref().unwrap_or(&[]), (here.pace, here.hour), (asked, &mut self.settings.book.tried)));
        } else {
            self.dev_at = None;
        }
        if let Some(t) = here.toast.filter(|_| !here.tunnel) {
            let still = self.settings.game.motion <= 0.0;
            toast::drawn(ui, screen, t, (self.last - self.toasted.1, self.last), self.drawn.is_some(), still);
        }
        let turns = self.turned();
        let mut y = screen.bottom() - 1.6 * look::UNIT;
        let right = screen.right() - 2.0 * look::UNIT;
        let p = ui.painter();
        let game_hints = if self.shown.is_none() && playing && !self.console.is_open() { here.hints.iter().map(|(v, k, d)| (*v, k.as_str(), *d)).collect() } else { Vec::new() };
        for (verb, k, does) in self.menu_hints(here).iter().map(|(k, d)| (help::Verb::Press, if self.padded.on && *k == "Esc" && !self.pick.taking() { "B" } else { *k }, *d)).chain(turns.iter().map(|(k, d)| (help::Verb::Press, k.as_str(), *d))).chain(game_hints).filter(|_| !here.hints_apart) {
            look::hinted(p, pos2(right, y), verb.word(), k, does, 1.0);
            y -= 2.0 * look::UNIT;
        }
        if self.shown.is_none() && playing && !here.hints_apart {
            let y = going::in_corner(p, pos2(right, y), &here.places);
            map::marked::in_corner(p, pos2(right, y), &here.places);
        }
        // (While a menu is switched on or off, it is drawn each frame.)
        if self.drawn.is_some() {
            ui.ctx().request_repaint();
        }
    }
}

/// Over play: on foot its compass; out in space what the free camera points at; how fast that camera goes, and which it is.
fn told_of_the_way(p: &egui::Painter, screen: egui::Rect, here: &Here) {
    if let Some(c) = &here.compass {
        let named = |id| here.places.marks.as_ref()?.get(id).map(|m| &*m.name);
        map::ground::compass(p, screen, c, &named);
    }
    if let Some(at) = &here.pointed {
        pointed::drawn(p, screen, at);
    }
    if let Some(speed) = here.speed {
        pointed::speed(p, screen, speed);
    }
    if let Some((camera, by)) = &here.camera {
        pointed::camera(p, screen, (camera, by.as_ref()));
    }
}
fn input_cleared(i: &mut Input) {
    i.clicks.clear();
    i.keys.clear();
    i.text.clear();
    i.pad.clear();
    i.pushed.clear();
    i.asks.clear();
    (i.wheel, i.moved, i.map) = (0.0, [0.0; 2], false);
}

/// The keys a text box and the menus read, from their place on the keyboard.
fn egui_key(code: &str) -> Option<egui::Key> {
    use egui::Key as K;
    Some(match code {
        "Backspace" => K::Backspace,
        "Delete" => K::Delete,
        "Enter" | "NumpadEnter" => K::Enter,
        "Tab" => K::Tab,
        "ArrowLeft" => K::ArrowLeft,
        "ArrowRight" => K::ArrowRight,
        "ArrowUp" => K::ArrowUp,
        "ArrowDown" => K::ArrowDown,
        "Home" => K::Home,
        "End" => K::End,
        "Space" => K::Space,
        _ => return None,
    })
}
