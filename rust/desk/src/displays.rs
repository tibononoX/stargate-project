//! The jumper's displays on its glass (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/06-the-displays.md; the owner, 2026-12-23: "Build them in the
//! game, and respect closely the mockups"): where to go on the left, the jumper itself on the right, what is under it in the middle, each called at once from the ring its key
//! brings, the left and the right never together. Here: what they keep from frame to frame, what the keys, the mouse and the wheel do in them, what they are told each frame, the order they are
//! laid in. Laid with the HUD's painter; no frame asks for memory.
pub mod ahead;
pub mod asked;
pub mod called;
pub mod clear;
pub mod deck;
pub mod globe;
pub mod go;
pub mod hand;
pub mod heights;
pub mod hints;
pub mod light;
pub mod lying;
pub mod plates;
pub mod point;
pub mod ring;
pub mod sheet;
pub mod ship;
pub mod small;
pub mod tablet;
pub mod under;

use web_time::Instant;

use sim::ship::Body;

use crate::controls::{Act, Shown};
use crate::hud::{Lens, Pane};
use crate::hud_edge::{Mode, Rail};
use crate::hud_painter::{BLUE, Painter, Words};
use called::{Called, DISPLAYS, eased};
use hand::{Hand, Icon, P2, soft};
pub use hints::{Free, HINTS, Hints, With};
use ring::{Wrong, wrong};
use sheet::{PICTURE, Rest, Sheet};
use ship::pages::{SETTINGS, STATUS};
use small::Small;

/// The rail and what marks the world are so much fainter while the ring is out; the world's marks, under a display that is out.
const FAINTER: f64 = 0.45;
pub(crate) const HIDDEN: f64 = 0.92;
/// A controller's stick pushed so far of all its way chooses, in their ring; less, it looks at one.
const CHOSEN: f64 = 0.75;
/// A frame of the displays is no longer than this, s: after a wait they go on from where they were.
const LONGEST: f64 = 0.1;

/// How much of a display's words there is as it comes.
pub fn said(out: f64) -> f64 {
    soft(out * 1.7)
}
/// How much of what is drawn over a picture there is, that so formed.
pub fn come_all(form: f64) -> f64 {
    soft((form - 0.55) / 0.45)
}
/// How much of the thing at one place of so many there is, one coming just after another.
pub fn come(out: f64, i: f64, n: usize) -> f64 {
    soft((out * 2.6 - 1.2 * i / n.max(1) as f64).clamp(0.0, 1.0))
}

/// What the displays are told this frame.
pub struct Told<'a> {
    pub mode: Mode,
    pub body: &'a Body,
    pub throttle: f64,
    pub parts: ship::Parts,
    /// The air's pressure round it, hPa; none, none.
    pub air: Option<f64>,
    pub day: bool,
    pub wrong: Wrong,
    /// The keys of its engine, its lights and its ramp, as the player has them.
    pub keys: &'a [Words; 3],
    /// How long the displays have run, s; how far one's head is aside of where it rests (so much across, so much up).
    pub now: f64,
    pub head: P2,
}
/// What the HUD knows of the flight, to tell them.
pub struct Flown<'a> {
    pub mode: Mode,
    pub body: &'a Body,
    /// How high it is over the ground, m; none, far from any, or its engine off: nothing to set down.
    pub high: Option<f64>,
    pub throttle: f64,
    pub parts: ship::Parts,
    pub air: Option<f64>,
    pub day: bool,
    /// In how long it meets the ground ahead; in how long its path in space comes down, s.
    pub meets: [Option<f64>; 2],
    pub dial: go::Dial,
    /// What its pilot asks of its turning: its nose up, to the right, its roll (`Piloting::steers`).
    pub steers: [f64; 3],
    /// It as its own screen shows it.
    pub ship: Option<deck::Now>,
}
impl<'a> Flown<'a> {
    /// Of the jumper flown: its mode and its throttle, its headlight asked for, its ramp and whether that waits to be asked for again, its sea's height, whether it is day under it, in how long it meets
    /// the ground (`Flown::meets`), what its world's gate does.
    pub fn of(
        p: &'a crate::piloting::Piloting,
        (mode, throttle): (Mode, f64),
        (lights, ramp, waits): (bool, [f64; 2], bool),
        (sea, day): (Option<f64>, bool),
        meets: [Option<f64>; 2],
        (dial, ship): (go::Dial, deck::Now),
    ) -> Flown<'a> {
        let body = &p.flying.ship;
        let air = p.air_outside(sea);
        Flown { mode, body, high: p.high.filter(|_| body.on), throttle, parts: ship::Parts { engine: body.on, lights, ramp, waits, gear: ship.gear.map_or(1.0, |g| g[0]) }, air, day, meets, dial, steers: p.steers, ship: Some(ship) }
    }
}

/// How the glass is seen this frame: the eye, the plane the rail is on, the rail for its seat.
#[derive(Clone, Copy)]
pub struct Glass<'a> {
    pub lens: &'a Lens,
    pub rim: &'a Pane,
    pub rail: &'a Rail,
    /// Laid on the window itself, the jumper seen from outside: how many of its pixels a point is.
    pub flat: Option<f64>,
}
impl<'a> Glass<'a> {
    /// The mockup's picture on it, from the seats it is pinned for.
    fn sheet(&self, rests: &[Rest; 2]) -> Sheet<'a> {
        self.flat.map_or_else(|| Sheet::of(&rests[usize::from(self.rail.side < 0.0)], self.lens, self.rim), |unit| Sheet::flat(self.lens, unit))
    }
}

pub struct Displays {
    pub called: Called,
    pub small: Small,
    /// The mockup's picture on the glass from either seat (the pilot's, the co-pilot's), found once.
    rests: Option<[Rest; 2]>,
    now: f64,
    last: Option<Instant>,
    /// So much more is to go by at the next frame, s: a test's.
    pub hurry: f64,
    /// What is under it was called, its marks on the land were asked to be fewer, since `onland.rs` last looked.
    pub(crate) swept: bool,
    pub(crate) fewer: bool,
    head: P2,
    pub ship: ship::State,
    pub go: go::State,
    pub heights: heights::Heights,
    pub under: under::State,
    pub deck: deck::Deck,
    pub land: point::Point,
    /// The HUD that stands in a cockpit as a sheet of light, where the ship has that one.
    pub tablet: tablet::Tablet,
    /// Whether its small pictures can be drawn: their meshes on the card.
    pub ready: bool,
    /// Its mode, the last frame; the planet's radius, m.
    mode: Option<Mode>,
    radius: f64,
    /// 1 from the pilot's seat; -1 from the co-pilot's, where all is laid the other way about: a way to the left asked there is one to the right of the sheet.
    side: f64,
    /// How far each is moved on the sheet, as last laid.
    moves: [P2; 3],
    wrong: Wrong,
    pub(crate) keys: [Words; 3],
    /// The cursor, while it is out (window px); where it is on the sheet; that it moved since the last frame, that it clicked.
    pointer: Option<P2>,
    pointed: Option<P2>,
    moved: bool,
    clicked: bool,
    /// Its seat left, one walks in the ship: they throw no light on what is by them as the seat sees it.
    pub(crate) left: bool,
    /// The jumper's own buttons pressed from here (`sim::beat`'s bits), for the controls' next beat.
    pub presses: u8,
}
impl Default for Displays {
    fn default() -> Displays {
        Displays {
            called: Called::default(),
            small: Small::default(),
            rests: None,
            now: 0.0,
            last: None,
            hurry: 0.0,
            swept: false,
            fewer: false,
            head: [0.0; 2],
            ship: ship::State::default(),
            go: go::State::default(),
            heights: heights::Heights::default(),
            under: under::State::default(),
            deck: deck::Deck::default(),
            land: point::Point::default(),
            tablet: tablet::Tablet::default(),
            ready: false,
            mode: None,
            radius: 0.0,
            side: 1.0,
            moves: [[0.0; 2]; 3],
            wrong: Wrong::default(),
            keys: [Words::default(); 3],
            pointer: None,
            pointed: None,
            moved: false,
            clicked: false,
            left: false,
            presses: 0,
        }
        .with_keys()
    }
}
/// What a place of the sheet is on: a row of one of them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Over {
    Go(go::Spot),
    Ship(ship::Spot),
    Under,
    Deck(deck::Spot),
    Details,
}

impl Displays {
    /// What the cursor would be for now.
    pub fn free(&self) -> Free {
        if self.any() {
            Free::Shown
        } else if self.mode == Some(Mode::Flight) {
            Free::Land
        } else {
            Free::No
        }
    }
    /// Another card, or its lists made anew: the land read is to be given again.
    pub fn lost(&mut self) {
        self.heights.lost();
        self.under.ahead.lost();
    }
    /// Whether the cursor may be freed for them: one is out.
    pub fn any(&self) -> bool {
        self.called.any()
    }
    /// Whether one is out or on its way, or the ring, or something wrong is told: they are laid.
    pub fn shown(&self) -> bool {
        self.called.out.iter().any(|o| o.v > 0.0 || o.to > 0.0) || self.called.ring.v > 0.0 || self.wrong.said.iter().any(Option::is_some)
    }
    /// What the controls are told of them: a display out which takes the keys; the ring out.
    pub fn takes(&self) -> [bool; 2] {
        [self.called.takes_keys(), self.called.ringing()]
    }
    fn with_keys(mut self) -> Displays {
        self.named(&sim::binds::Binds::default(), &Default::default());
        self
    }
    /// The keys the jumper's display names, as the player has them now.
    pub fn named(&mut self, binds: &sim::binds::Binds, caps: &ui::controls::Caps) {
        use sim::binds::{LIGHTS, ENGINE, RAMP};
        for (w, which) in self.keys.iter_mut().zip([ENGINE, LIGHTS, RAMP]) {
            w.clear();
            if let Some(p) = binds.buttons[which].first() {
                let _ = core::fmt::Write::write_str(w, &ui::controls::bound_name(&ui::controls::Bound::Press(p.clone()), caps));
            }
        }
    }
    /// The HUD is not up, or the keys were lost: all let go; the ring gone, with what it brought.
    pub fn let_go(&mut self) {
        self.called.let_go();
        (self.pointer, self.pointed, self.clicked) = (None, None, false);
    }
    /// The cursor is there (window px), or not out.
    pub fn point(&mut self, at: Option<P2>) {
        self.moved = at.is_some() && at != self.pointer;
        self.pointer = at;
    }
    /// The cursor clicked.
    pub fn click(&mut self) {
        self.clicked = self.pointer.is_some();
    }
    /// The wheel turned (up, +) with a display out: the list moved under the cursor; else as up and down in the one in hand.
    pub fn wheel(&mut self, by: f64) {
        if by == 0.0 || !self.called.any() {
            return;
        }
        let by = if by > 0.0 { -1 } else { 1 };
        if self.on_deck() {
            self.deck_wheel(by);
        } else if matches!(self.pointed.and_then(|p| self.over(p)), Some(Over::Go(_))) {
            self.go.scrolled(by);
        } else if self.called.takes_keys() && self.called.hand == Icon::Under {
            // (Rolled up, nearer, as a map is.)
            self.under.nearer(-by);
        } else {
            self.on(by);
        }
    }

    /// What the keys asked since the last frame.
    pub fn asked(&mut self, asked: &Shown) {
        for a in asked.acts() {
            self.act(a);
        }
        if self.called.ringing() {
            match asked.stick {
                Some([x, y]) if x.hypot(y) >= CHOSEN => self.called.chosen([self.side * x * 60.0, y * 60.0]),
                Some([x, y]) => self.called.pushed([self.side * x * 60.0, y * 60.0]),
                None if asked.pushed != [0.0; 2] => self.called.push([self.side * asked.pushed[0], asked.pushed[1]]),
                None => {}
            }
        }
    }
    fn act(&mut self, a: Act) {
        // (Their key and a way pressed together, as one does in a hurry: the ring's, not a tap of the key.)
        if matches!(a, Act::Up | Act::Down | Act::Left | Act::Right) {
            self.called.hurried();
        }
        if self.called.ringing() {
            match a {
                Act::Key(down) => self.called.key(down),
                Act::Left => self.called.chosen([-40.0 * self.side, 0.0]),
                Act::Right => self.called.chosen([40.0 * self.side, 0.0]),
                Act::Down => self.called.chosen([0.0, 40.0]),
                Act::Up => self.called.pushed([0.0; 2]),
                Act::LeftOn | Act::RightOn | Act::Do | Act::Done | Act::One(_) | Act::Outside | Act::Avoids | Act::Precision | Act::NightVision | Act::Gear | Act::Ahead | Act::Back | Act::Tab(_) | Act::Zoom(_) => {}
                Act::OnLand => self.fewer = true,
            }
            return;
        }
        if self.deck_act(a) {
            return;
        }
        match a {
            Act::Key(down) => self.called.key(down),
            Act::One(k) => {
                if let Some(k) = DISPLAYS.get(k).copied() {
                    if self.called.is_out(k) { self.called.away(k) } else { self.called.call(k) }
                }
            }
            Act::Up => self.on(-1),
            Act::Down => self.on(1),
            Act::Left | Act::LeftOn => self.aside(-1.0),
            Act::Right => self.aside(1.0),
            // (The screen of what is in hand comes or goes once a press.)
            Act::RightOn if self.called.hand == Icon::Go => {}
            Act::RightOn => self.aside(1.0),
            Act::Tab(by) if self.called.takes_keys() => {
                let by = (self.side * f64::from(by)) as isize;
                match self.called.hand {
                    Icon::Go => self.go.aside(by),
                    Icon::Ship => self.ship.aside(by),
                    Icon::Under => {}
                }
            }
            Act::Tab(_) => {}
            // (Whichever display is in hand: nothing else is seen from nearer or farther.)
            Act::Zoom(by) if self.called.is_out(Icon::Under) => self.under.nearer(isize::from(by)),
            Act::Zoom(_) => {}
            // (A mark of one's own in hand: held, it is taken off; let go before, it is picked.)
            Act::Do if self.called.takes_keys() && self.called.hand == Icon::Go && self.go.begins() => {}
            Act::Do => self.done(),
            Act::Done => self.go.ends(),
            // (The ship's settings are left for its first page, as its systems are.)
            Act::Back if self.called.takes_keys() && self.called.hand == Icon::Ship && self.ship.page != STATUS => self.ship.turned_to(STATUS),
            Act::Back if self.called.takes_keys() => self.called.away(self.called.hand),
            Act::Back => {}
            // (The HUD's own: `hud.rs`; the ship's: `switched.rs`.)
            Act::Outside | Act::Avoids | Act::Precision | Act::NightVision | Act::Gear => {}
            Act::Ahead => self.go.asks.push(go::Marks::Ahead),
            // (Its marks on the land: `onland.rs`.)
            Act::OnLand => self.fewer = true,
        }
    }
    /// The next in the one in hand, or the one before.
    fn on(&mut self, by: isize) {
        if !self.called.takes_keys() {
            return;
        }
        match self.called.hand {
            Icon::Go => self.go.on(by),
            Icon::Ship => self.ship.on(by),
            // (It has no rows: nearer and farther have their own keys.)
            Icon::Under => {}
        }
    }
    fn aside(&mut self, by: f64) {
        if !self.called.takes_keys() {
            return;
        }
        match self.called.hand {
            // (Its tabs have their own keys. To the right, the screen that tells of what is in hand comes or goes, on whichever side it is.)
            Icon::Go if by > 0.0 && !self.go.filters() => self.go.told_more(),
            Icon::Go => {}
            // (Less is to the left from either seat. On its first page its nose is always ahead: nothing to turn.)
            Icon::Ship if self.ship.page == SETTINGS => self.ship.set.aside(by),
            Icon::Ship => {}
            Icon::Under => self.under.aside(by),
        }
    }
    /// What is in hand done.
    fn done(&mut self) {
        if !self.called.takes_keys() {
            return;
        }
        match self.called.hand {
            Icon::Ship if self.ship.page == SETTINGS => self.ship.set.turn(),
            Icon::Ship => {
                self.presses |= match self.ship.hand {
                    ship::ENGINE => sim::beat::ENGINE,
                    ship::LIGHTS => sim::beat::LIGHTS,
                    _ => sim::beat::RAMP,
                }
            }
            Icon::Go => self.go.pick(),
            Icon::Under => self.under.done(),
        }
    }
    /// How far out the screen is that tells of what is in hand in the list.
    fn detailed(&self) -> f64 {
        self.go.screen.min(self.called.out[Icon::Go as usize].v)
    }
    /// What the cursor is on.
    fn over(&self, p: P2) -> Option<Over> {
        if self.tablet.on {
            return self.over_tablet(p);
        }
        let on = |k: Icon| [p[0] - self.moves[k as usize][0], p[1] - self.moves[k as usize][1]];
        if self.called.is_out(Icon::Go)
            && let Some(s) = self.go.at(on(Icon::Go))
        {
            return Some(Over::Go(s));
        }
        if self.called.is_out(Icon::Ship)
            && let Some(s) = ship::at(&self.ship, on(Icon::Ship))
        {
            return Some(Over::Ship(s));
        }
        if self.deck.open {
            return self.over_deck(on(Icon::Ship), on(Icon::Go));
        }
        if self.detailed() > 0.5 && go::about::covers(on(Icon::Ship)) {
            return Some(Over::Details);
        }
        let p = on(Icon::Under);
        let under = p[0] > 640.0 && p[0] < 1160.0 && p[1] > 516.0 && p[1] < 652.0;
        (under && self.called.is_out(Icon::Under)).then_some(Over::Under)
    }

    /// A frame of them begun: what was asked done, all of it so long later; what is wrong; what the frame lays behind all else.
    pub fn begun(&mut self, painter: &mut Painter, g: &Glass<'_>, plane: [[f64; 3]; 3], rails: &[Rail; 2], f: &Flown<'_>, asked: &Shown) {
        let now = Instant::now();
        let dt = self.last.replace(now).map_or(0.0, |was| (now - was).as_secs_f64()).min(LONGEST);
        let rests = *self.rests.get_or_insert_with(|| [Rest::of(plane, &rails[0]), Rest::of(plane, &rails[1])]);
        let sheet = g.sheet(&rests);
        self.tablet.on = false;
        self.ship.set.parts = false;
        (self.mode, self.side, self.moves) = (Some(f.mode), sheet.side, DISPLAYS.map(|k| sheet.moves(k)));
        self.asked(asked);
        self.pointing(&sheet);
        self.wrong = wrong(f);
        self.called.wrong = self.wrong.is();
        let head = self.aim(&sheet);
        self.later(dt, f, head);
        for _ in 0..(core::mem::take(&mut self.hurry) * 60.0).round() as usize {
            self.later(1.0 / 60.0, f, head);
        }
        self.behind(painter, &sheet);
    }
    fn pointing(&mut self, sheet: &Sheet<'_>) {
        self.pointed = self.pointer.and_then(|w| sheet.under(w));
        let over = self.pointed.and_then(|p| self.over(p));
        self.go.tip = if let Some(Over::Go(go::Spot::Page(k))) = over { Some(k) } else { None };
        self.ship.tip = if let Some(Over::Ship(ship::Spot::Page(k))) = over { Some(k) } else { None };
        if self.moved || self.clicked {
            match over {
                Some(Over::Go(s)) => {
                    self.called.hand = Icon::Go;
                    self.go.hand(s);
                }
                Some(Over::Ship(s)) => {
                    self.called.hand = Icon::Ship;
                    self.ship.pointed(s);
                }
                Some(Over::Under) => self.called.hand = Icon::Under,
                Some(Over::Deck(s)) => {
                    self.called.hand = Icon::Ship;
                    self.deck.pointed(s);
                }
                Some(Over::Details) | None => {}
            }
        }
        if core::mem::take(&mut self.clicked) {
            match over {
                Some(Over::Go(go::Spot::Page(k))) => self.go.turned_to(k),
                Some(Over::Ship(ship::Spot::Page(k))) => self.ship.turned_to(k),
                Some(Over::Deck(s)) => self.deck.clicked(s),
                Some(Over::Details) => {}
                Some(_) => self.done(),
                // (On the land: marked as one's own.)
                None => {
                    if let Some(m) = self.land.met.filter(|_| self.mode == Some(Mode::Flight)) {
                        self.go.mark(m.way.map(|v| v * (self.radius + m.high)), m.fact());
                    }
                }
            }
        }
        self.moved = false;
    }
    /// Where one's head goes to: aside with the cursor, or as far as one looks away from the glass's middle.
    fn aim(&self, sheet: &Sheet<'_>) -> P2 {
        let l = sheet.size();
        let at = self.pointed.or_else(|| sheet.point([0.5 * l[0], 0.5 * l[1]])).unwrap_or([0.5 * PICTURE[0], 0.5 * PICTURE[1]]);
        [sheet.side * ((at[0] / PICTURE[0] - 0.5) * 0.5).clamp(-0.25, 0.25), ((at[1] / PICTURE[1] - 0.5) * 0.4).clamp(-0.2, 0.2)]
    }
    fn later(&mut self, dt: f64, f: &Flown<'_>, head: P2) {
        self.now += dt;
        self.called.step(dt);
        if self.called.came(Icon::Go) {
            self.go.called();
        }
        if self.called.came(Icon::Ship) {
            self.ship.called();
        }
        if self.called.ringing() || !self.called.takes_keys() || self.called.hand != Icon::Go {
            self.go.rests();
        }
        if self.go.step(dt, &f.dial) {
            self.called.away(Icon::Go);
        }
        self.deck_later(dt, f.ship);
        self.go.screen = self.go.detailed() * (1.0 - self.called.out[Icon::Ship as usize].v);
        self.head = [0, 1].map(|k| eased(self.head[k], head[k], dt, 0.18));
        if self.called.came(Icon::Under) {
            self.swept = true;
            self.under.called();
        }
        self.under.kept(f.body.over_floor());
        self.under.step(dt, (f.mode, f.high), f.body.craft.spec().shows_ground);
        self.ship.hatch = f.body.craft != sim::craft::Craft::Jumper;
        self.ship.step(dt, &f.parts, f.steers);
    }
    /// What is darkened behind them, before all else is laid.
    fn behind(&self, painter: &mut Painter, sheet: &Sheet<'_>) {
        let h = &mut Hand::new(painter, sheet);
        let go = self.called.out[Icon::Go as usize].v;
        self.deck_behind(h, sheet);
        if go > 0.01 {
            h.moved(sheet.moves(Icon::Go), |h| go::behind(h, &self.go, go, self.called.hand == Icon::Go));
        }
        if self.detailed() > 0.01 {
            h.moved(sheet.moves(Icon::Ship), |h| go::about::behind(h, self.detailed()));
        }
        if self.called.out[Icon::Ship as usize].v > 0.01 {
            h.moved(sheet.moves(Icon::Ship), |h| ship::behind(h, &self.ship, self.called.out[Icon::Ship as usize].v));
        }
        let under = self.called.out[Icon::Under as usize].v;
        if under > 0.01 {
            h.moved(sheet.moves(Icon::Under), |h| under::behind(h, &self.under, under, self.under.mode()));
        }
        ring::behind(h, &self.called, &self.wrong);
    }

    /// Where those out are on the window (left, top, right, bottom; px): kept clear of the arrows at the glass's edge.
    pub fn boxes(&self, g: &Glass<'_>) -> [Option<[f64; 4]>; 4] {
        let Some(rests) = self.rests else { return [None; 4] };
        let sheet = g.sheet(&rests);
        let on = |k: Icon, [x0, y0, x1, y1]: [f64; 4], out: f64| {
            let [x, y] = sheet.moves(k);
            let (a, b) = (sheet.on([x0 + x, y0 + y]), sheet.on([x1 + x, y1 + y]));
            (out > 0.3).then(|| Some([a?[0].min(b?[0]), a?[1].min(b?[1]), a?[0].max(b?[0]), a?[1].max(b?[1])])).flatten()
        };
        let its = |k: Icon| {
            let b = match k {
                Icon::Go => [sheet::go_spine(160.0) - 20.0, 150.0, sheet::go_spine(460.0) + 290.0, 470.0],
                Icon::Ship => self.lies(),
                Icon::Under => [552.0, 470.0, 1170.0, 652.0],
            };
            on(k, b, self.called.out[k as usize].v)
        };
        let map = self.deck_there();
        let aside = if map > 0.0 { on(Icon::Go, deck::glass::MAP, map) } else { on(Icon::Ship, go::about::round(), self.detailed()) };
        [its(Icon::Go), its(Icon::Ship), its(Icon::Under), aside]
    }

    /// Where the ship's display lies, a box round it, on the page it is on.
    fn lies(&self) -> [f64; 4] {
        if self.deck.open { deck::glass::round(&self.deck) } else { ship::round(&self.ship) }
    }
    /// Whether a point of the sheet is where a display lies when it is out.
    fn covering(&self, k: Icon, by: P2, p: P2) -> bool {
        let [x, y] = [p[0] - by[0], p[1] - by[1]];
        match k {
            Icon::Go => x < sheet::go_spine(y) + 290.0 && y > 150.0 && y < 470.0,
            Icon::Ship => {
                // (Its rows follow its line, which leans: no farther from it than at their foot.)
                let [left, top, _, foot] = self.lies();
                let wide = if self.ship.page == STATUS { f64::INFINITY } else { sheet::ship_spine(foot) - left };
                x > left.max(sheet::ship_spine(y) - wide) && x < sheet::ship_spine(y) + 20.0 && y > top && y < foot
            }
            Icon::Under => x > 640.0 && x < 1170.0 && y > 470.0 && y < 652.0,
        }
    }

    /// The displays, over the rail and the marks of the world (laid since the mark `from`, fainter while the ring is out).
    pub fn lay(&mut self, painter: &mut Painter, g: &Glass<'_>, f: &Flown<'_>, [from, world]: [usize; 2], (n, b): (&go::Near<'_>, &under::Below<'_>)) {
        let ring = soft(self.called.ring.v);
        if ring > 0.0 {
            painter.dimmed(from, (1.0 - FAINTER * ring) as f32);
        }
        let Some(rests) = self.rests else { return };
        let sheet = g.sheet(&rests);
        // (The world's own marks nearly gone where a display is out over them; hovering, not under its middle one, where the land under it is drawn at all times.)
        let covers: [f64; 3] = core::array::from_fn(|k| if k == Icon::Under as usize && self.under.mode() == Mode::Hover { 0.0 } else { self.called.out[k].v });
        // (From outside, none over the keys' hints.)
        let hints = g.flat.map(|unit| crate::hud_outside::Outside::hints(g.lens.size, unit));
        let (detailed, decked) = (self.detailed(), self.deck_there());
        if hints.is_some() || covers.iter().any(|v| *v > 0.0) {
            painter.dimmed_by(world, &|w| {
                if hints.is_some_and(|h| w[0] > h[0] && w[1] > h[1]) {
                    return 0.0;
                }
                let v = sheet.point(w).map_or(0.0, |p| DISPLAYS.iter().filter(|k| self.covering(**k, sheet.moves(**k), p)).map(|k| covers[*k as usize]).fold(0.0, f64::max));
                let ([x, y], go) = (sheet.moves(Icon::Ship), sheet.moves(Icon::Go));
                let v = if detailed > v && sheet.point(w).is_some_and(|p| go::about::covers([p[0] - x, p[1] - y])) { detailed } else { v };
                let v = if decked > v && sheet.point(w).is_some_and(|p| deck::glass::on_map([p[0] - go[0], p[1] - go[1]])) { decked } else { v };
                1.0 - HIDDEN * v
            });
        }
        self.small.begin(if painter.own > 0.0 { painter.own } else { painter.unit });
        let h = &mut Hand::new(painter, &sheet);
        let told =
            Told { mode: f.mode, body: f.body, throttle: f.throttle, parts: f.parts, air: f.air, day: f.day, wrong: self.wrong, keys: &self.keys, now: self.now, head: self.head };
        let out = |k: Icon| (self.called.out[k as usize].v, self.called.out[k as usize].form, self.called.hand == k);
        // (The light each throws on what is by it: the pillar, the sill.)
        for (k, at, across, high, strong) in
            [(Icon::Go, [170.0, 330.0], 270.0, 1.2, 0.20), (Icon::Ship, [1330.0, 690.0], 250.0, 0.42, 0.20), (Icon::Under, [792.0, 700.0], 260.0, 0.42, 0.26)]
        {
            // (From outside, neither is by it.)
            let (v, form, _) = if sheet.flat || self.left { continue } else { out(k) };
            h.thrown(at, across, high, strong * v * form);
        }
        for k in DISPLAYS {
            let o = self.called.out[k as usize];
            if o.v < 0.999 || o.to > 0.0 {
                h.lit_there(k, o.v, BLUE);
            }
        }
        self.radius = n.here.from.radius;
        let cursor = (f.mode == Mode::Flight && ring == 0.0).then_some(self.pointed).flatten().filter(|p| self.over(*p).is_none());
        self.land.at(self.pointer.filter(|_| cursor.is_some()).and_then(|w| g.lens.from_window(w)), n.here);
        if let Some(p) = cursor.filter(|_| out(Icon::Ship).0 <= 0.3 && out(Icon::Under).0 <= 0.3) {
            self.land.lay(h, p, b.sea.unwrap_or(0.0));
        }
        h.alpha(1.0 - FAINTER * ring, |h| go::on_the_land(h, &self.go, n));
        let its = out(Icon::Go);
        let at = |k: Icon| sheet.moves(k);
        let mut row = None;
        h.moved(at(Icon::Go), |h| row = go::go(h, (&mut self.small, &mut self.heights), &mut self.go, its, &told, n));
        if let Some(r) = row.filter(|_| detailed > 0.01) {
            let [x, y] = sheet.moves(Icon::Ship);
            let on = self.pointed.map(|p| [p[0] - x, p[1] - y]);
            h.moved(at(Icon::Ship), |h| go::details(h, (&mut self.small, &mut self.heights), &mut self.go, &r, (detailed, its.1, on), &told, n));
        }
        h.moved(at(Icon::Ship), |h| ship::ship(h, &mut self.small, &self.ship, out(Icon::Ship), &told));
        self.deck_laid(h, [at(Icon::Ship), at(Icon::Go)]);
        h.moved(at(Icon::Under), |h| under::under(h, &mut self.small, &mut self.under, out(Icon::Under), &told, (n, &mut self.go), b));
        ring::warned(h, &self.called, &self.wrong, self.now);
        ring::ring(h, &self.called, &self.wrong);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The way to the right held calls the screen of what is in hand, or puts it away, once; the ship's display called, the list is put away.
    #[test]
    fn its_details_come_and_go_once_a_press() {
        let mut d = Displays::default();
        d.act(Act::One(0));
        assert!(d.called.is_out(Icon::Go) && d.called.hand == Icon::Go);
        let told = |d: &mut Displays, a: Act| {
            d.act(a);
            d.go.step(10.0, &go::Dial::default());
            d.go.detailed() > 0.5
        };
        assert_eq!([Act::Right, Act::RightOn, Act::RightOn, Act::Right].map(|a| told(&mut d, a)), [false, false, false, true]);
        d.act(Act::One(1));
        assert!(!d.called.is_out(Icon::Go) && told(&mut d, Act::Right), "not its key now");
        d.act(Act::One(0));
        // (On the filter's page there is nothing more to tell: away by itself, and back with the list.)
        d.act(Act::Tab(1));
        assert!(!d.called.is_out(Icon::Ship) && !told(&mut d, Act::Left) && d.go.details_on());
        d.act(Act::Tab(-1));
        assert!(told(&mut d, Act::Left));
    }
    /// What its bindings ask reaches the display in hand: each called by its own key, put away by it again; up and down, what does it, and what the hints say of it.
    #[test]
    fn what_is_asked_reaches_the_one_in_hand() {
        let mut d = Displays::default();
        assert_eq!(d.hints()[0], Some((With::Key, "Where to go")), "none out: its key brings the last one");
        d.act(Act::Down);
        d.act(Act::Do);
        assert_eq!((d.presses, d.any()), (0, false), "none out: nothing done");
        d.act(Act::One(1));
        assert!(d.called.is_out(Icon::Ship) && d.takes() == [true, false]);
        d.act(Act::Do);
        assert_eq!(core::mem::take(&mut d.presses), sim::beat::ENGINE);
        d.act(Act::Down);
        d.act(Act::Do);
        assert_eq!(core::mem::take(&mut d.presses), sim::beat::LIGHTS);
        d.act(Act::Down);
        d.act(Act::Down);
        assert_eq!(d.hints()[1], Some((With::Do, "Open the ramp")));
        d.act(Act::Do);
        assert_eq!(core::mem::take(&mut d.presses), sim::beat::RAMP);
        d.act(Act::One(2));
        assert!(d.called.is_out(Icon::Ship) && d.called.is_out(Icon::Under) && d.called.hand == Icon::Under);
        assert!(d.hints().iter().flatten().any(|h| *h == (With::Zoom, "Nearer, farther")));
        d.under.step(9.0, (Mode::Flight, Some(500.0)), 80.0);
        let far = d.under.reach();
        d.act(Act::Up);
        d.under.step(9.0, (Mode::Flight, Some(500.0)), 80.0);
        assert_eq!(d.under.reach(), far, "its rows' ways are not for it");
        for (by, to) in [(-1, far + 1.0), (1, far)] {
            d.act(Act::Zoom(by));
            d.under.step(9.0, (Mode::Flight, Some(500.0)), 80.0);
            assert_eq!(d.under.reach(), to);
        }
        d.act(Act::One(2));
        d.act(Act::One(1));
        assert!(!d.any(), "its own key again puts it away");
    }
    /// Its key held, the ring: a way pushes it, the hints say what letting go does.
    #[test]
    fn the_ring_is_pushed_by_the_ways() {
        let mut d = Displays::default();
        d.act(Act::Key(true));
        for _ in 0..20 {
            d.called.step(1.0 / 60.0);
        }
        assert_eq!((d.takes(), d.hints()[1]), ([false, true], Some((With::LetGo, "Leave it so"))));
        let mut pushed = Shown::default();
        pushed.pushed = [90.0, 0.0];
        d.asked(&pushed);
        assert_eq!((d.called.ring.way, d.hints()[1]), (Some(Icon::Ship), Some((With::LetGo, "Keep it out"))));
        // (By a way, at once.)
        d.act(Act::Down);
        assert!(d.called.is_out(Icon::Under) && !d.called.is_out(Icon::Ship) && !d.called.ringing());
        d.act(Act::Key(false));
        assert!(d.called.is_out(Icon::Under));
        // (Both at once, the key let go before the ring had come by itself.)
        d.act(Act::Key(true));
        d.act(Act::Right);
        d.act(Act::Key(false));
        assert!(d.called.is_out(Icon::Under) && d.called.is_out(Icon::Ship));
        d.act(Act::One(1));
        // (By the stick, as it stands; by the mouse, as it moves.)
        d.act(Act::Key(true));
        for _ in 0..20 {
            d.called.step(1.0 / 60.0);
        }
        let mut told = Shown::default();
        told.stick = Some([-0.6, 0.1]);
        d.asked(&told);
        assert_eq!(d.called.ring.way, Some(Icon::Go));
        (told.stick, told.pushed) = (None, [90.0, 0.0]);
        d.asked(&told);
        assert_eq!(d.called.ring.way, Some(Icon::Ship));
        // (From the co-pilot's seat the list is on the right, the jumper on the left.)
        d.side = -1.0;
        for (way, out) in [([0.6, 0.0], Icon::Go), ([-0.6, 0.0], Icon::Ship), ([0.0, 0.6], Icon::Under)] {
            told.stick = Some(way);
            d.asked(&told);
            assert_eq!(d.called.ring.way, Some(out));
        }
        told.stick = Some([0.6, 0.1]);
        d.asked(&told);
        assert_eq!(d.called.ring.way, Some(Icon::Go));
        (told.stick, told.pushed) = (None, [-90.0, 0.0]);
        d.asked(&told);
        assert_eq!(d.called.ring.way, Some(Icon::Ship));
        d.let_go();
        assert!(!d.called.ringing() && !d.called.is_out(Icon::Ship));
        // (Pushed all the way, at once.)
        d.act(Act::Key(true));
        (0..20).for_each(|_| d.called.step(1.0 / 60.0));
        (told.stick, told.pushed) = (Some([-0.9, 0.1]), [0.0; 2]);
        d.asked(&told);
        assert!(!d.called.ringing() && d.called.is_out(Icon::Ship));
    }
}
