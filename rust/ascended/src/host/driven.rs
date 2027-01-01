//! The editor driven by orders (`desk::driven`): what they do is given as Windows' own events are, by the same doors, and what they ask is told of its
//! tabs, its pages and the view shown. While it is driven its owner's hands do nothing in it: its window stands behind the others, its mouse is never
//! caught, and its state file is read, never written.
use std::path::PathBuf;
use std::task::Poll;
use std::time::{Duration, Instant};

use desk::commands::Command;
use desk::driven::{Button, Driver, Drives, Facing, Input, Order, Over, Shooting, State, behind, by_gate, over, round, windows_own};
use egui::Event;
use ui::told::{Screen, asked};
use winit::dpi::PhysicalPosition;
use winit::event::{DeviceId, ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::KeyCode;
use winit::window::WindowAttributes;

use super::Program;
use crate::layout::{Layout, Out};
use crate::outs::Win;
use crate::tabs::Which;
use crate::views::Views;

const NOT_THERE: &str = "its first world is still being made";

pub(super) struct Driving {
    driver: Driver,
    seen: Seen,
    /// The windows out to be pictured with the editor's, each into its own file.
    outs: Vec<(Which, PathBuf)>,
    /// The owner's ear at its world, while they ask for it.
    ear: desk::ear::Ear,
    /// What its window's title says it is at.
    said: String,
}
/// What it is asked from one frame to the next.
struct Seen {
    /// Where the files an order names are.
    folder: PathBuf,
    shooting: Shooting,
    /// The editor's own, as its last pass laid it; with the view's over it.
    main: Screen,
    screen: Screen,
    /// The windows out, as their last passes laid them, and the one an order's hand is at.
    windows: Vec<(Which, Screen)>,
    hand: Hand,
    over: Over,
    grounds: super::grounds::Grounds,
    began: Instant,
}
/// Which window the pointer is in, and whose the keys are, the last pressed in (none: the editor's own); whether a button is held: the pointer is that window's
/// till it is let go, wherever it goes, as by Windows.
#[derive(Default)]
struct Hand {
    on: Option<Which>,
    keys: Option<Which>,
    held: bool,
}
impl Driving {
    /// None: the editor is not driven.
    pub fn new(t: &desk::told::Told) -> Result<Option<Driving>, String> {
        let Some(folder) = &t.drive else { return Ok(None) };
        let driver = Driver::new(folder, t.who.as_deref())?;
        let folder = driver.folder().into();
        let seen = Seen {
            folder,
            shooting: Shooting::default(),
            main: Screen::default(),
            screen: Screen::default(),
            windows: Vec::new(),
            hand: Hand::default(),
            over: Over::default(),
            grounds: Default::default(),
            began: Instant::now(),
        };
        Ok(Some(Driving { driver, seen, outs: Vec::new(), ear: Default::default(), said: String::new() }))
    }
    /// A pass of the editor's window, as it was laid out.
    pub fn laid(&mut self, ctx: &egui::Context, full: &egui::FullOutput) {
        self.seen.main.read(ctx, full);
    }
    /// A window out's pass, as it was laid out.
    pub fn laid_out(&mut self, which: Which, ctx: &egui::Context, full: &egui::FullOutput) {
        let all = &mut self.seen.windows;
        let k = all.iter().position(|w| w.0 == which).unwrap_or_else(|| {
            all.push((which, Screen::default()));
            all.len() - 1
        });
        all[k].1.read_of(Out::viewport_of(which), ctx, full);
    }
    /// A frame about to be shown, the view at `view` in it: its picture kept, if an order asked for it.
    pub fn shown(&mut self, card: &desk::card::Card, picture: &wgpu::Texture, view: Option<[u32; 4]>, out: &[Out]) {
        if let Some(to) = self.seen.shooting.wanted() {
            self.outs = out.iter().map(|o| (o.which, to.with_extension(format!("{}.png", o.which.name().replace(' ', "-"))))).collect();
        }
        self.seen.shooting.taken(card, picture, view);
    }
    /// The file a window out is pictured into now, if one was asked for since it was last drawn.
    pub fn out(&mut self, which: Which) -> Option<PathBuf> {
        self.outs.iter().position(|o| o.0 == which).map(|k| self.outs.swap_remove(k).1)
    }
}

impl Program {
    /// Given orders, not used by hand.
    pub(super) fn apart(&self) -> bool {
        self.o.told.drive.is_some()
    }
    /// A window out, and where it stands over the editor's, px of that one's (left, top, width, height).
    fn stands(&mut self, which: Which) -> Option<(&mut Win, [f32; 4])> {
        let main = self.window.as_ref()?.inner_position().ok()?;
        let w = self.outs.windows.iter_mut().find(|w| w.which == which)?;
        let (at, size) = (w.window.inner_position().ok()?, w.window.inner_size());
        Some((w, [(at.x - main.x) as f32, (at.y - main.y) as f32, size.width as f32, size.height as f32]))
    }
    pub(super) fn aside(&self, a: WindowAttributes) -> WindowAttributes {
        if self.apart() { behind(a) } else { a }
    }
    /// How long a frame takes at the least: the player's limit; driven, longer while no order is in hand and no world comes.
    pub(super) fn each(&self) -> Option<Duration> {
        let rests = self.driven.as_ref().filter(|_| !self.waits()).and_then(|d| d.driver.rests());
        rests.or(self.each)
    }
    /// Before an event of its window is heard: the orders' share of a frame, as it is asked for. True: the editor is driven, and that event is its
    /// owner's hand, not heard.
    pub(super) fn driven(&mut self, events: &ActiveEventLoop, e: &WindowEvent) -> bool {
        let Some(mut d) = self.driven.take() else { return false };
        if matches!(e, WindowEvent::RedrawRequested) {
            let now = d.seen.began.elapsed().as_secs_f64();
            d.seen.look(self);
            d.driver.beat(&mut Playing { program: self, events, seen: &mut d.seen }, now);
            if d.driver.closes && d.driver.rests().is_some() {
                events.exit();
            }
            // (In its title alone: in its heading its own words would be among those an order waits for.)
            let doing = d.driver.doing();
            if let Some(w) = &self.window
                && d.said != doing
            {
                w.set_title(&self.o.told.titled_at("Ascended Editor", &doing, ""));
                d.said = doing;
            }
            if let (Some(w), Some(v)) = (&self.window, self.views.as_ref().map(|v| &v.world)) {
                d.ear.beat(&v.flown, w.has_focus() && v.rect.is_some(), now, (&v.screened.ui.settings.sound, &self.o.root));
            }
        }
        self.driven = Some(d);
        !windows_own(e)
    }
}

impl Seen {
    /// What the last frame showed: the editor's own window, and those out over it.
    fn look(&mut self, p: &mut Program) {
        self.look_within(p);
        self.windows.retain(|w| p.layout.out.iter().any(|o| o.which == w.0));
        for (which, told) in &self.windows {
            if let Some((_, r)) = p.stands(*which) {
                self.screen.covered(r);
                told.laid_into(&mut self.screen, [r[0], r[1]]);
            }
        }
    }
    /// The editor's own, the game's screens and the DHD's keys where the view has them, where one is.
    fn look_within(&mut self, p: &mut Program) {
        asked(&p.ctx);
        self.screen.clear();
        self.main.laid_into(&mut self.screen, [0.0; 2]);
        let Some(views) = &mut p.views else { return };
        for v in views.each().filter(|v| v.screened.ui.told.is_none()) {
            v.screened.ui.tells();
        }
        let v = views.seen();
        let Some([l, t, w, h]) = v.rect else { return };
        let at = [l as f32, t as f32];
        if let Some(told) = &v.screened.ui.told {
            told.laid_into(&mut self.screen, at);
        }
        self.over.look(&v.flown, [w, h], (&mut self.screen, at));
    }
}

/// The editor, given orders.
struct Playing<'a> {
    program: &'a mut Program,
    events: &'a ActiveEventLoop,
    seen: &'a mut Seen,
}
impl Playing<'_> {
    /// The pointer's: to the window out it is over or was pressed in, else to the editor's own.
    fn event(&mut self, e: WindowEvent) {
        let device_id = DeviceId::dummy();
        if let WindowEvent::CursorMoved { position: at, .. } = &e
            && !self.seen.hand.held
        {
            let over = |p: &mut Program, w| {
                p.stands(w).is_some_and(|(_, [l, t, w, h])| egui::Rect::from_min_size(egui::pos2(l, t), egui::vec2(w, h)).contains(egui::pos2(at.x as f32, at.y as f32)))
            };
            let on = self.seen.windows.iter().rev().map(|w| w.0).find(|w| over(self.program, *w));
            if on != self.seen.hand.on {
                self.give(WindowEvent::CursorLeft { device_id });
                self.seen.hand.on = on;
            }
        }
        if let WindowEvent::MouseInput { state, .. } = &e {
            self.seen.hand.held = *state == ElementState::Pressed;
            self.seen.hand.keys = self.seen.hand.on;
        }
        self.give(e);
    }
    /// An event given to the window the pointer is in, its place told as that window counts it.
    fn give(&mut self, e: WindowEvent) {
        let Some((id, [l, t, ..])) = self.seen.hand.on.and_then(|w| self.program.stands(w)).map(|(w, r)| (w.window.id(), r)) else {
            return self.program.given(self.events, e);
        };
        let e = match e {
            WindowEvent::CursorMoved { device_id, position: p } => WindowEvent::CursorMoved { device_id, position: PhysicalPosition::new(p.x - f64::from(l), p.y - f64::from(t)) },
            e => e,
        };
        self.program.out_given(id, &e);
    }
    /// A key, those held with the others told to egui as Windows tells them.
    fn key(&mut self, code: KeyCode, down: bool, text: Option<&str>) {
        use KeyCode as K;
        let p = &mut *self.program;
        let m = p.modifiers;
        let [alt, ctrl, shift] = [(m.alt, [K::AltLeft, K::AltRight]), (m.ctrl, [K::ControlLeft, K::ControlRight]), (m.shift, [K::ShiftLeft, K::ShiftRight])]
            .map(|(was, keys)| if keys.contains(&code) { down } else { was });
        p.modifiers = ui::input::modifiers(alt, ctrl, shift);
        let modifiers = p.modifiers;
        if let Some((w, _)) = self.seen.hand.keys.and_then(|w| p.stands(w)) {
            w.hears(Event::ModifiersChanged(modifiers));
            if let Some(key) = ui::input::key_of(&format!("{code:?}")) {
                w.hears(Event::Key { key, physical_key: Some(key), pressed: down, repeat: false, modifiers });
            }
            text.filter(|_| down && !modifiers.ctrl).iter().for_each(|t| w.hears(Event::Text((*t).into())));
            return;
        }
        if modifiers != m {
            p.events.push(Event::ModifiersChanged(modifiers));
        }
        p.keyed(code, (down, false), text);
    }
}
impl Drives for Playing<'_> {
    fn hears(&mut self, i: Input) {
        let device_id = DeviceId::dummy();
        match i {
            Input::Pointer([x, y]) => self.event(WindowEvent::CursorMoved { device_id, position: PhysicalPosition::new(x, y) }),
            Input::Wheel(lines) => self.event(WindowEvent::MouseWheel { device_id, delta: MouseScrollDelta::LineDelta(0.0, lines), phase: TouchPhase::Moved }),
            Input::Button(b, down) => {
                let button = match b {
                    Button::Left => MouseButton::Left,
                    Button::Right => MouseButton::Right,
                    Button::Middle => MouseButton::Middle,
                };
                self.event(WindowEvent::MouseInput { device_id, state: if down { ElementState::Pressed } else { ElementState::Released }, button });
            }
            Input::Key { code, down, text } => self.key(code, down, text.as_deref()),
            Input::Mouse([x, y]) => match self.program.views.as_ref().is_some_and(Views::apart) {
                // (No world's view: what is drawn there is dragged by the pointer.)
                true => {
                    let ppp = f64::from(self.program.ctx.pixels_per_point());
                    let at = self.program.ctx.pointer_latest_pos().unwrap_or_default();
                    self.event(WindowEvent::CursorMoved { device_id, position: PhysicalPosition::new(f64::from(at.x) * ppp + x, f64::from(at.y) * ppp + y) });
                }
                false => self.program.moved(x, y),
            },
            // (No controller is heard here.)
            Input::Pad(_) => {}
            Input::Text(t) => {
                if let Some((w, _)) = self.seen.hand.keys.and_then(|w| self.program.stands(w)) {
                    return w.hears(Event::Text(t));
                }
                let fields = self.program.ctx.egui_wants_keyboard_input();
                match self.program.views.as_mut().filter(|vs| !fields && vs.seen().keyed && !vs.apart()) {
                    Some(vs) => _ = vs.hears().map(|v| v.screened.input.text.push_str(&t)),
                    None => self.program.events.push(Event::Text(t)),
                }
            }
            // (Of the editor's own or of the game's screens in the view: whose it is not hears nothing of it.)
            Input::Ask(a) => {
                if let Some(v) = self.program.views.as_mut().and_then(Views::hears) {
                    v.screened.input.asks.push(a.clone());
                }
                self.program.outs.windows.iter_mut().for_each(|w| w.hears(a.clone()));
                self.program.events.push(a);
            }
        }
    }
    fn screen(&self) -> &Screen {
        &self.seen.screen
    }
    fn size(&self) -> [u32; 2] {
        self.program.screen.as_ref().map_or([1; 2], |s| [s.config.width, s.config.height])
    }
    fn facing(&self) -> Result<Facing, String> {
        let views = self.program.views.as_ref().ok_or(NOT_THERE)?;
        if views.waits() {
            return Err("the view waits for its world".into());
        }
        let v = views.seen();
        let [l, t, w, h] = views.rect().ok_or("no view is shown: another tab is before it")?;
        let middle = [f64::from(l) + 0.5 * f64::from(w), f64::from(t) + 0.5 * f64::from(h)];
        if let Some(t) = views.ground() {
            let (way, each) = t.look.eye.facing();
            return Ok(Facing { way, each, by: Some((Button::Left, middle)), sat: None, open: false });
        }
        if views.shown == crate::views::Shown::Wormhole {
            let w = views.wormhole.as_ref().filter(|w| w.is_wet()).ok_or("in the wormhole the eye goes by itself: one looks round at the water, before it and after it")?;
            return Ok(Facing { way: w.water.way(), each: [crate::wormhole::water::TURN, -crate::wormhole::water::TURN].map(f64::to_degrees), by: Some((Button::Left, middle)), sat: None, open: false });
        }
        if let Some(s) = views.place() {
            return Ok(Facing { way: [s.look.turned, 0.0], each: [crate::sounds::map::TURN, 1.0], by: Some((Button::Left, middle)), sat: None, open: false });
        }
        if let Some(o) = &v.orbit {
            let (way, each) = o.facing();
            return Ok(Facing { way, each, by: Some((Button::Left, middle)), sat: None, open: false });
        }
        if v.flown.seated {
            return Err("sat in the jumper the mouse is its stick, or turns one's head: mouse 300 -20 moves it".into());
        }
        if v.handed() || v.booked() {
            return Err("the DHD or its address book has the mouse now".into());
        }
        if !v.keyed {
            return Err("the view has not the keys".into());
        }
        Ok(Facing { by: (!v.caught).then_some((Button::Right, middle)), ..over::facing(&v.flown, w) })
    }
    fn toward(&self, name: &str) -> Result<[f64; 2], String> {
        by_gate::toward(&self.program.views.as_ref().ok_or(NOT_THERE)?.seen().flown, name)
    }
    fn catches(&self) -> Result<Option<[f64; 2]>, String> {
        let views = self.program.views.as_ref().ok_or(NOT_THERE)?;
        let v = views.seen();
        let [l, t, w, h] = views.rect().ok_or("no view is shown: another tab is before it")?;
        // (Turned by a button held, once the view has the keys; one turned round its spot, or with no world's view, always.)
        Ok((!views.apart() && v.orbit.is_none() && !v.keyed && !views.waits()).then(|| [f64::from(l) + 0.5 * f64::from(w), f64::from(t) + 0.5 * f64::from(h)]))
    }
    fn states(&self) -> Vec<State> {
        let Some(views) = &self.program.views else { return Vec::new() };
        let v = views.seen();
        let shown = [("the view".to_string(), views.shown.name().to_string()), ("the tab in front".into(), self.program.layout.front.name().into())];
        let world = if v.orbit.is_some() { Vec::new() } else { round::states(&v.flown) };
        shown.into_iter().chain(world).collect()
    }
    fn waits(&self) -> Option<String> {
        let p = &*self.program;
        let Some(views) = &p.views else { return Some(p.coming.as_ref().map_or(NOT_THERE.into(), |m| over::loads(&m.loading()))) };
        if let Some(t) = views.ground().filter(|_| views.loading().is_none()) {
            return (!t.settled()).then(|| "the ground to be drawn".to_string());
        }
        if let Some(s) = views.place().filter(|_| views.loading().is_none()) {
            return (!s.settled()).then(|| "the place to be heard a while".to_string());
        }
        let v = views.seen();
        let plants = || v.stood.waits().map(|_| "its plants to be stood".to_string());
        views.loading().map(|l| over::loads(&l)).or_else(|| over::waits(&v.flown)).or_else(plants)
    }
    fn here(&mut self, all: bool) -> String {
        let p = &mut *self.program;
        let Some(views) = &mut p.views else { return NOT_THERE.into() };
        let shown = format!("the view: {}; the tab in front: {}\n", views.shown.name(), p.layout.front.name());
        if let Some(t) = views.ground() {
            let wrong = t.faults().map(|(who, what)| format!("\n{who}: {what}")).collect::<String>();
            return format!("{shown}{}: {}{wrong}", crate::textures::kinds::KINDS[t.look.kind].name, t.parts().join(", "));
        }
        if let Some(s) = views.place() {
            return shown + &s.said();
        }
        if let Some(w) = views.trip() {
            return shown + &w.said();
        }
        let v = views.seen();
        shown + &self.seen.over.told(&v.flown, p.caught.on, all)
    }
    fn does(&mut self, order: &Order, first: bool) -> Poll<Result<String, String>> {
        let p = &mut *self.program;
        if let Some(went) = self.seen.shooting.does(&self.seen.folder, order, first) {
            return went;
        }
        if let Order::State(file) = order {
            return Poll::Ready(p.stated(&self.seen.folder.join(file)));
        }
        let Some(views) = &mut p.views else { return Poll::Ready(Err(NOT_THERE.into())) };
        if let (Order::Ground(words) | Order::Grounds(words, _), Some(s)) = (order, &p.screen) {
            if first {
                p.layout.dock.show(crate::tabs::Which::Textures);
                p.layout.dock.show(crate::tabs::Which::View);
            }
            return match order {
                Order::Grounds(_, to) => self.seen.grounds.sheet(views, (&s.card, &p.o.root), (words, self.seen.folder.join(to)), first),
                _ => self.seen.grounds.shown(views, &p.o.root, words, first),
            };
        }
        if let Order::Sound(words) | Order::Sounds(words, _) = order {
            if first {
                p.layout.dock.show(crate::tabs::Which::Sounds);
                p.layout.dock.show(crate::tabs::Which::View);
            }
            return match order {
                Order::Sounds(_, to) => self.seen.grounds.written(views, (words, self.seen.folder.join(to)), &p.o.pool, first),
                _ => self.seen.grounds.heard(views, words, first),
            };
        }
        if let (Order::Wormhole(words) | Order::Wormholes(words, _), Some(s)) = (order, &p.screen) {
            if first {
                p.layout.dock.show(crate::tabs::Which::Wormhole);
                p.layout.dock.show(crate::tabs::Which::View);
            }
            return match order {
                Order::Wormholes(_, to) => self.seen.grounds.moments(views, &s.card, (words, &self.seen.folder.join(to)), first),
                _ => self.seen.grounds.ridden(views, words, first),
            };
        }
        // (The Wormhole Viewer's own: what it left before is lit anew.)
        if let (Order::Does(Command::Hour(h)), Some(w)) = (order, views.trip()) {
            w.to_hour = Some(h.clamp(0.0, 23.99));
            return Poll::Ready(w.hour.map(|_| String::new()).ok_or("no day goes by there".into()));
        }
        let v = if matches!(order, Order::Does(Command::World(_))) { &mut views.world } else { views.shown() };
        if v.orbit.is_some() && (matches!(order, Order::Does(Command::Go(..)) | Order::Level) || matches!(order, Order::Eye(e) if e.place.is_some())) {
            return Poll::Ready(Err("this view's eye is turned round its spot: go, and a look at a place, are the World view's".into()));
        }
        self.seen.over.does(&mut v.flown, &p.o.pool, order, first).unwrap_or_else(|| Poll::Ready(Err("not an order of the editor's".into())))
    }
}

impl Program {
    /// Its tabs, its pages and its settings as a state file keeps them, those there were let go of; its tabs all in its window.
    fn stated(&mut self, file: &std::path::Path) -> Result<String, String> {
        std::fs::metadata(file).map_err(|e| format!("{}: {e}", file.display()))?;
        let s = crate::state::read(file);
        self.layout = Layout::new(s.front, s.kept, (s.dock.as_ref(), &[])).set(s.settings).run_by(self.layout.whose.take());
        if let Some(v) = self.views.as_mut().and_then(|vs| vs.trees.as_mut()) {
            v.cleared();
        }
        Ok(String::new())
    }
}
