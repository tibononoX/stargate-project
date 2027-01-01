//! The game's window driven by orders (`crate::driven`): what they do is given as Windows' own events are, by the same doors, and what they ask is told of
//! the world flown. While it is driven its owner's hands do nothing in it: its window stands behind the others, its mouse is never caught, no controller
//! is read, no device plays it (what it hears is kept to be written once asked for, `taped`), and the player's settings are read, never written.
use std::path::PathBuf;
use std::task::Poll;
use std::time::Duration;

use ui::told::Screen;
use web_time::Instant;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{DeviceId, ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowAttributes;

use super::{App, Running};
use crate::commands::Command;
use crate::driven::{Button, Driver, Drives, Facing, Input, Order, Over, Shooting, State, Typed, behind, by_gate, over, to_walk, windows_own};
use crate::flown::Flown;
use crate::told::Told;

pub(super) struct Driving {
    driver: Driver,
    seen: Seen,
    /// The owner's ear at it, while they ask for it.
    ear: crate::ear::Ear,
}
/// What it is asked from one frame to the next.
struct Seen {
    /// Where the files an order names go.
    folder: PathBuf,
    shooting: Shooting,
    screen: Screen,
    over: Over,
    began: Instant,
}
impl Seen {
    fn new(folder: PathBuf) -> Seen {
        Seen { folder, shooting: Shooting::default(), screen: Screen::default(), over: Over::default(), began: Instant::now() }
    }
}
/// The orders typed in the console of a game nobody else drives: its player's hands heard all the same.
pub(super) struct Typing {
    typed: Typed,
    seen: Seen,
}
impl Typing {
    pub fn shown(&mut self, card: &crate::card::Card, picture: &wgpu::Texture) {
        self.seen.shooting.taken(card, picture, None);
    }
}
impl Driving {
    /// None: the game is not driven.
    pub fn new(t: &Told) -> Result<Option<Driving>, String> {
        let Some(folder) = &t.drive else { return Ok(None) };
        let driver = Driver::new(folder, t.who.as_deref())?;
        let seen = Seen::new(driver.folder().into());
        Ok(Some(Driving { driver, seen, ear: Default::default() }))
    }
    /// What it is at, for its window's title.
    pub fn doing(&self) -> String {
        self.driver.doing()
    }
    /// A frame about to be shown: its picture kept, if an order asked for it.
    pub fn shown(&mut self, card: &crate::card::Card, picture: &wgpu::Texture) {
        self.seen.shooting.taken(card, picture, None);
    }
}

/// Its window: behind the others, as large as `--size` has it.
pub(super) fn attributes(a: WindowAttributes, t: &Told) -> WindowAttributes {
    match (&t.drive, t.size) {
        (None, _) => a,
        (Some(_), None) => behind(a),
        (Some(_), Some([w, h])) => behind(a).with_inner_size(PhysicalSize::new(w, h)),
    }
}

impl Running {
    /// How long a frame takes at the least: the player's limit; driven, longer while no order is in hand and no world comes.
    pub(super) fn each(&self) -> Option<Duration> {
        let limit = self.screened.frame_time().map(Duration::from_secs_f64);
        let rests = self.driven.as_ref().filter(|_| !self.screened.loads() && !self.screened.tunnel()).and_then(|d| d.driver.rests());
        rests.or(limit)
    }
}
impl App {
    /// Before an event is heard: the orders' share of a frame, as it is asked for. True: the game is driven, and that event is its owner's hand, not heard.
    pub(super) fn driven(&mut self, events: &ActiveEventLoop, e: &WindowEvent) -> bool {
        if matches!(e, WindowEvent::RedrawRequested) {
            self.ordered(events);
        }
        let Some(mut d) = self.running.as_mut().and_then(|r| r.driven.take()) else { return false };
        if matches!(e, WindowEvent::RedrawRequested) {
            let now = d.seen.began.elapsed().as_secs_f64();
            if let Some(r) = &self.running {
                d.seen.look(r);
            }
            d.driver.beat(&mut Playing { app: self, events, seen: &mut d.seen }, now);
            if d.driver.closes && d.driver.rests().is_some() {
                events.exit();
            }
            if let Some(r) = &self.running
                && let Some(f) = &r.flown
            {
                d.ear.beat(f, r.window.has_focus(), now, (&r.screened.ui.settings.sound, &self.o.root));
            }
        }
        if let Some(r) = &mut self.running {
            r.driven = Some(d);
        }
        !windows_own(e)
    }
    /// An order typed in the console, a frame of it: the console shut first, whose keys it may press.
    fn ordered(&mut self, events: &ActiveEventLoop) {
        let Some(r) = &mut self.running else { return };
        let (line, by) = (r.commanding.order.take(), r.commanding.typing.take());
        let Some(mut t) = by.or_else(|| line.is_some().then(|| Typing { typed: Typed::default(), seen: Seen::new(self.o.reports.folder().into()) })) else { return };
        if line.is_some() && r.screened.ui.told.is_none() {
            r.screened.ui.tells();
        }
        let (mut went, given) = (None, line.is_some());
        if given || t.typed.busy() {
            t.seen.look(r);
            let now = t.seen.began.elapsed().as_secs_f64();
            let p = &mut Playing { app: self, events, seen: &mut t.seen };
            went = match line {
                Some(line) => t.typed.given(p, &line).err().map(|why| {
                    // (Neither a command nor an order: told as a command.)
                    let none = why.starts_with("no order");
                    let why = if none { crate::commands::line(&line).err().unwrap_or(why) } else { why };
                    (line, Err(why))
                }),
                None => t.typed.beat(p, now),
            };
        }
        let Some(r) = &mut self.running else { return };
        // (Read and in hand, it has the keys: one misspelt leaves the console open.)
        if given && t.typed.busy() {
            r.screened.ui.console.shut();
        }
        if let Some((line, went)) = went {
            r.screened.ui.console.answered(&line, went);
            if r.driven.is_none() {
                r.screened.ui.told = None;
            }
        }
        r.commanding.typing = Some(t);
    }
}

impl Seen {
    /// What the last frame showed: the screens, the DHD's keys as they are on it, where one is.
    fn look(&mut self, r: &Running) {
        self.screen.clear();
        if let Some(t) = &r.screened.ui.told {
            t.laid_into(&mut self.screen, [0.0; 2]);
        }
        if let Some(f) = &r.flown {
            self.over.look(f, [r.screen.config.width, r.screen.config.height], (&mut self.screen, [0.0; 2]));
        }
    }
}

/// The game, given orders.
struct Playing<'a> {
    app: &'a mut App,
    events: &'a ActiveEventLoop,
    seen: &'a mut Seen,
}
impl Playing<'_> {
    fn flown(&self) -> Result<(&Running, &Flown), String> {
        let r = self.app.running.as_ref().ok_or("the game is not there yet")?;
        Ok((r, r.flown.as_ref().ok_or("no world is flown over")?))
    }
    fn event(&mut self, e: WindowEvent) {
        self.app.given(self.events, e);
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
            // (A world being loaded takes nothing: `App::given` sees to the others.)
            i => {
                let Some(r) = self.app.running.as_mut().filter(|r| !r.screened.loads()) else { return };
                match i {
                    Input::Key { code, down, text } => r.keyed(code, (down, false), text.as_deref()),
                    Input::Text(t) => r.screened.input.text.push_str(&t),
                    Input::Ask(a) => r.screened.input.asks.push(a),
                    Input::Mouse([x, y]) => r.moved(x, y),
                    Input::Pad(p) => {
                        let was = r.pads.list.first().map(|h| h.buttons.clone()).unwrap_or_default();
                        r.screened.input.pad.extend(p.down.iter().filter(|k| !was.get(**k).is_some_and(|b| b.0)).map(|k| (None, *k)));
                        r.pads.list = vec![p.held()];
                        r.pads.shown(&mut r.screened.input.pads);
                    }
                    _ => {}
                }
            }
        }
    }
    fn screen(&self) -> &Screen {
        &self.seen.screen
    }
    fn size(&self) -> [u32; 2] {
        self.app.running.as_ref().map_or([1; 2], |r| [r.screen.config.width, r.screen.config.height])
    }
    fn facing(&self) -> Result<Facing, String> {
        let (r, f) = self.flown()?;
        if !r.caught.on {
            return Err("the mouse does not turn the view now".into());
        }
        Ok(over::facing(f, self.size()[0]))
    }
    fn toward(&self, name: &str) -> Result<[f64; 2], String> {
        by_gate::toward(self.flown()?.1, name)
    }
    fn world(&mut self) -> Result<&mut Flown, String> {
        self.app.running.as_mut().and_then(|r| r.flown.as_mut()).ok_or("no world is flown over".into())
    }
    fn catches(&self) -> Result<Option<[f64; 2]>, String> {
        let (r, f) = self.flown()?;
        if r.screened.loads() {
            return Err("a world is being loaded".into());
        }
        if let Some(s) = r.screened.ui.shown.filter(|_| r.screened.ui.holds()) {
            return Err(format!("{s:?} is open and has the mouse: key Esc shuts it"));
        }
        if r.screened.tunnel() {
            return Err("one is in the wormhole, and it takes nothing but Esc's menu: wait settled".into());
        }
        if f.gated.as_ref().is_some_and(|g| g.hand.frees_mouse()) {
            return Err("the DHD or its address book has the mouse: let go of F, key Esc shuts the book".into());
        }
        let [w, h] = self.size().map(f64::from);
        Ok((!r.caught.on).then_some([w / 2.0, h / 2.0]))
    }
    fn states(&self) -> Vec<State> {
        let Ok((r, f)) = self.flown() else { return Vec::new() };
        let open = r.screened.ui.shown.map_or("play".into(), |s| format!("{s:?} open"));
        self.seen.over.states(f).into_iter().chain([("the screen".into(), open)]).collect()
    }
    fn waits(&self) -> Option<String> {
        self.flown().ok().and_then(|(_, f)| over::waits(f))
    }
    fn here(&mut self, all: bool) -> String {
        let walks = self.world().ok().and_then(to_walk).map_or(String::new(), |w| format!("\n{w}"));
        match self.flown() {
            Ok((r, f)) => {
                let shown = r.screened.ui.shown.map_or(String::new(), |s| format!("\n{s:?} open"));
                let glass = if all { f.hud_said() } else { String::new() };
                self.seen.over.told(f, r.caught.on, all) + &walks + &shown + &glass
            }
            Err(e) => e,
        }
    }
    fn does(&mut self, order: &Order, first: bool) -> Poll<Result<String, String>> {
        if let Some(went) = self.seen.shooting.does(&self.seen.folder, order, first) {
            return went;
        }
        let App { o, running, .. } = &mut *self.app;
        if let (Order::Held, Some(r)) = (order, running.as_ref()) {
            let card = &r.screen.card;
            return Poll::Ready(crate::memory::by_name(&card.device, 60).map(|names| format!("{}\n{names}", crate::memory::in_words(&card.name))));
        }
        if let (Order::Passes(n), Some(r)) = (order, running.as_mut()) {
            let Some(scene) = &mut r.scene else { return Poll::Ready(Err("nothing is drawn yet".into())) };
            return Poll::Ready(crate::bench::timed(&r.screen.card, scene, *n).map(|t| t.told()));
        }
        // (Its own sound, kept from when it is first asked for.)
        if let (Order::Sound(words) | Order::Sounds(words, _), Some(r)) = (order, running.as_mut())
            && words.is_empty()
        {
            let Some(h) = &mut r.heard else {
                r.heard = Some(crate::heard::Heard::taped(&o.root));
                return Poll::Ready(Ok("kept from now on: ask again for what is heard".into()));
            };
            return Poll::Ready(match order {
                Order::Sounds(_, to) => h.written(&self.seen.folder.join(to)),
                _ => Ok(r.flown.as_ref().map_or(h.said(), |f| {
                    let there = crate::round::There::of(f);
                    format!("{}; {}; its season: {:?}; {}", h.said(), f.lay.said(), there.season, h.who(&there))
                })),
            });
        }
        if let (Order::Does(Command::Dev(on)), Some(r)) = (order, running.as_mut()) {
            return Poll::Ready(Ok(r.dev_turned(*on, o)));
        }
        let Some(f) = running.as_mut().and_then(|r| r.flown.as_mut()) else { return Poll::Ready(Err("no world is flown over".into())) };
        self.seen.over.does(f, &o.pool, order, first).unwrap_or_else(|| Poll::Ready(Err("the Ascended Editor's alone".into())))
    }
}
