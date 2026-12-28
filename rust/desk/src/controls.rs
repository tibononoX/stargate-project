//! What the window holds (keys, the mouse) made into what a beat is asked, through the player's binds (`sim::binds`): on foot, in the
//! jumper's pilot's seat (the mouse its stick while its engine is on, one's head while the look key is held or tapped), or flying a free eye. The
//! state of the hands (ramps, the stick, the throttle's setting, what was down) lives here; what it gives is all that play is told.
use sim::beat::{Asked, LEAVE, LIGHTS, MODE, ENGINE, RAMP, TORCH, USE, VIEW};
use sim::binds::{self, Binds, Feet, Key, Looks, Now, Pad, Press, Throttle, flight_of, flight_past, held_of, held_past, look_of, recentred, stick_moved, walk_curved};
use sim::foot::{Pace, STILL};
use sim::views::{LOOK_AHEAD, LOOK_TAP, Look, zoom_by, zoom_step};
use world::moment::{At, LOOKS};

use crate::flown::Hands;

/// How far a pixel of the mouse turns one's head in free view, radians (today's `LOOKS`).
const HEAD: f64 = 0.0035;
/// What uses what one stands by, the next way of seeing, his flashlight: today's own keys, till the player binds others.
const OWN: [Key; 3] = [Key::of("KeyF"), Key::of("KeyV"), Key::of("KeyT")];
/// What the window holds: the keys down; how far the mouse moved since it was last asked, px; whether its button is held (it turns a free
/// eye and one on foot only then), and its right one; how wide the window is, px, and the tangent of half its view.
#[derive(Clone, Debug, Default)]
pub struct Held {
    pub keys: Vec<Key>,
    pub mouse: [f64; 2],
    pub looking: bool,
    pub right: bool,
    pub wide: (u32, f64),
    /// The pads, as they are held.
    pub pads: Vec<crate::pads::Held>,
    /// The map open (its key, M by default): on foot, the camera up to its map view, as today's.
    pub map: bool,
}
/// What play is in as the hands are read: on foot; sat in the jumper; its engine on; in flight mode.
#[derive(Clone, Copy, Debug, Default)]
pub struct Seen {
    pub walks: bool,
    pub seated: bool,
    /// Seated where it is flown from.
    pub pilots: bool,
    pub on: bool,
    pub flies: bool,
    /// The HUD up; a display out, which takes its keys; its ring out, which takes the mouse and the stick.
    pub shows: [bool; 3],
    /// The display that has the keys has tabs; it is seen from nearer or farther, and has no rows.
    pub tabs: bool,
    pub zooms: bool,
    /// Seen from outside the jumper: how far round it and down the view is turned, radians.
    pub outside: Option<[f64; 2]>,
}

/// What is asked of the jumper's displays by their bindings (`sim::binds::DISPLAYS` on).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Their key, down or let go.
    Key(bool),
    Up,
    Down,
    Left,
    Right,
    /// Still held, asked again.
    RightOn,
    /// What is in hand done: its key down, then let go.
    Do,
    Done,
    /// One by itself: where to go, the jumper, what is under it.
    One(usize),
    /// The HUD on or off as one sees the jumper from outside.
    Outside,
    /// Its marks on the land: all, the outline alone, none.
    OnLand,
    /// Whether it keeps itself off the ground.
    Avoids,
    /// Its throttle gentler in space, on or off.
    Precision,
    /// The one in hand put away.
    Back,
    /// The tab before (-1), or after (1).
    Tab(i8),
    /// What is under it seen from nearer (1), or from farther (-1).
    Zoom(i8),
}
/// A way held goes on by itself after so long, then so often, s.
const AGAIN: [f64; 2] = [0.4, 0.07];
/// So many asked between two frames at the most.
const ACTS: usize = 16;
/// The displays' keys as they were a beat ago, how long each way has been held, and what was asked since a frame last took it: the acts in their order,
/// how far the mouse pushed the ring (px), where the stick that turns the jumper has it (each way -1 to 1; none: at rest).
#[derive(Clone, Copy, Debug, Default)]
pub struct Shown {
    was: [bool; binds::BUTTONS.len() - binds::DISPLAYS],
    held: [f64; 4],
    acts: [Option<Act>; ACTS],
    pub pushed: [f64; 2],
    pub stick: Option<[f64; 2]>,
}
impl Shown {
    /// What was asked since it was last taken.
    pub fn take(&mut self) -> Shown {
        let told = *self;
        (self.acts, self.pushed) = ([None; ACTS], [0.0; 2]);
        told
    }
    pub fn acts(&self) -> impl Iterator<Item = Act> {
        self.acts.into_iter().flatten()
    }
    pub fn act(&mut self, a: Act) {
        if let Some(free) = self.acts.iter_mut().find(|x| x.is_none()) {
            *free = Some(a);
        }
    }
    /// A beat of its keys: the HUD up (none is heard else, but their key let go, and the one that turns it on from outside), a display out or its ring; at
    /// the controls.
    fn read(&mut self, b: &Binds, now: &Now, [up, takes, rings, pilots, tabs, zooms]: [bool; 6], dt: f64) {
        let ways_of = &b.buttons[binds::DISPLAY_UP..=binds::DISPLAY_DOWN];
        let ways = [Act::Up, Act::Down, Act::Left, Act::Right];
        // (Their key held, the ring still to come: a way brings it at once.)
        let mut rung = false;
        for k in 0..self.was.len() {
            // (What flies it stays the flight's, but for the tabs', which are theirs while there are some.)
            let own = tabs && (binds::TAB_LEFT..=binds::TAB_RIGHT).contains(&(binds::DISPLAYS + k));
            let presses = &b.buttons[binds::DISPLAYS + k];
            // (Its rows' ways too, on a controller's cross: theirs while the display in hand has rows.)
            let rows = (binds::ZOOM_IN..=binds::ZOOM_OUT).contains(&(binds::DISPLAYS + k)) && !zooms;
            let held = presses.iter().any(|p| binds::press_of(Some(p), now) > 0.5 && (own || !binds::flies(b, p)) && !(rows && ways_of.iter().any(|w| w.contains(p))));
            let was = core::mem::replace(&mut self.was[k], held);
            rung |= k == 0 && held && up;
            match binds::DISPLAYS + k {
                binds::DISPLAYS if held != was && (up || was) => self.act(Act::Key(held)),
                binds::DISPLAY_DO if held && !was && takes => self.act(Act::Do),
                binds::DISPLAY_DO if was && !held => self.act(Act::Done),
                n @ binds::DISPLAY_ONE..=binds::DISPLAY_LAST if held && !was && up => self.act(Act::One(n - binds::DISPLAY_ONE)),
                binds::HUD_OUTSIDE if held && !was && pilots => self.act(Act::Outside),
                binds::ON_LAND if held && !was && up => self.act(Act::OnLand),
                binds::AVOIDS if held && !was && pilots => self.act(Act::Avoids),
                binds::PRECISION if held && !was && pilots => self.act(Act::Precision),
                binds::DISPLAY_BACK if held && !was && takes => self.act(Act::Back),
                binds::TAB_LEFT if held && !was && tabs => self.act(Act::Tab(-1)),
                binds::TAB_RIGHT if held && !was && tabs => self.act(Act::Tab(1)),
                binds::ZOOM_IN if held && !was && up => self.act(Act::Zoom(1)),
                binds::ZOOM_OUT if held && !was && up => self.act(Act::Zoom(-1)),
                n @ binds::DISPLAY_UP..=binds::DISPLAY_RIGHT => {
                    let (way, t) = (ways[n - binds::DISPLAY_UP], &mut self.held[n - binds::DISPLAY_UP]);
                    let before = *t;
                    *t = if held { before + dt } else { 0.0 };
                    let again = |t: f64| ((t - AGAIN[0]) / AGAIN[1]).floor().max(-1.0);
                    if held && (takes || rings || rung) && (!was || !rings && again(*t) > again(before)) {
                        self.act(if was && way == Act::Right { Act::RightOn } else { way });
                    }
                }
                _ => {}
            }
        }
    }
}
/// A controller's own buttons that are nobody's to bind: what uses what one stands by (Y), the next way of seeing (View).
const PAD_OWN: [usize; 2] = [3, 8];
/// Its view button held so long opens the star map, s (the owner, 2026-12-25); let go before, it changes the view.
const MAP_HOLD: f64 = 0.4;
/// A controller's stick is pushed, not only trembling at rest, from so far.
const PUSHED: f64 = 0.25;
/// The devices with so many axes of each standard controller alone (2: its left stick's; 0: neither stick's).
fn sticks_kept<'a>(pads: &[Pad<'a>; crate::pads::MOST], n: usize) -> [Pad<'a>; crate::pads::MOST] {
    pads.map(|p| if p.standard { Pad { axes: &p.axes[..p.axes.len().min(n)], pushed: &p.pushed[..p.pushed.len().min(n)], ..p } } else { p })
}
pub struct Controls {
    pub binds: Binds,
    /// The use key, the view key, the flashlight's.
    pub own: [Key; 3],
    /// How fast the mouse turns one's head and the eye, beside the game's own (1).
    pub speed: f64,
    /// Looking round: the mouse's up and down turned, the arrows' and the right stick's speeds and curves, the left stick's.
    pub looks: Looks,
    ramps: [f64; 6],
    throttle: Throttle,
    feet: Feet,
    stick: [f64; 2],
    /// The jumper's buttons and the use key as they were a beat ago.
    was: (u8, bool),
    leave: f64,
    pub(crate) look: Look,
    /// Whether the jumper was seen from outside a beat ago.
    outside: bool,
    /// The controllers' sticks are the ring's, from when it comes till they are let back to their middle; a controller was the last thing touched.
    lent: bool,
    /// Each of a controller's sticks (left, right) pushed since before the ring came: not the ring's till it has been let back.
    pushed_before: [bool; 2],
    pub by_pad: bool,
    /// Free view turned on by a click of a controller's button, till its next (the owner, 2026-12-25: "clicking it allow free cam mode in toggle"); that button
    /// as it was a beat ago.
    pub cam: bool,
    clicked: bool,
    /// A controller's use button as it was a beat ago, and used with on foot since it went down; the leave key held since before one sat down.
    used: [bool; 2],
    still: bool,
    zoom: f64,
    reversed: bool,
    reversed_was: bool,
    /// Whether the view key was down a beat ago; the flashlight's.
    viewed: bool,
    torched: bool,
    /// For how long a controller's view button is held, s; held long enough: the star map is asked for, till the window takes it.
    viewing: f64,
    pub maps: bool,
    /// What the jumper's displays were asked; the jumper's own buttons one of them pressed (`sim::beat`'s bits), for the next beat.
    pub displays: Shown,
    pub presses: u8,
}
impl Default for Controls {
    fn default() -> Controls {
        Controls { binds: Binds::default(), own: OWN, speed: 1.0, looks: Looks::default(), ramps: [0.0; 6], throttle: Throttle::notched(), feet: Feet::default(), stick: [0.0; 2], was: (0, false), leave: 0.0, look: LOOK_AHEAD, outside: false, lent: false, pushed_before: [false; 2], by_pad: false, cam: false, clicked: false, used: [false; 2], still: false, zoom: 0.0, reversed: false, reversed_was: false, viewed: false, viewing: 0.0, maps: false, torched: false, displays: Shown::default(), presses: 0 }
    }
}
impl Controls {
    /// Whether the use key is down, as the last beat read it.
    pub fn using(&self) -> bool {
        self.was.1
    }
    /// Free view a beat on, its key `held` or not, the mouse `moved` or not: whether the mouse turns one's head now, or the view from outside.
    fn looked(&mut self, seen: &Seen, held: bool, moved: bool, dt: f64) -> bool {
        // (In a seat it is not flown from, free view always, its key not needed: one's head eases ahead from how one sat down till the mouse
        // first moves, then stays where it is turned. The owner, 2026-12-22: "seating on seats that can't fly the jumper ... should let you free
        // look at all time and by default (not having to hold Lalt for it)". Its key is the pilot's and the co-pilot's alone, as today's.)
        let aside = seen.seated && !seen.pilots;
        // (Up from a seat, one's head is ahead again for the next: turned in one it is not flown from, it stayed so at the controls, ticket 96.)
        if !seen.seated {
            self.look = LOOK_AHEAD;
        }
        // (Seen from outside, the same by a binding of its own turns the view round the jumper, from where that is; out there or back in, begun anew.)
        if core::mem::replace(&mut self.outside, seen.outside.is_some()) != seen.outside.is_some() {
            // (Its key held on: no tap of the new view, whenever it is let go.)
            self.look = Look { held: self.look.held.map(|_| LOOK_TAP), ..LOOK_AHEAD };
        }
        self.look = self.look.step(seen.seated && !aside && held, dt, false);
        if aside && moved {
            self.look.back = false;
        }
        let looking = aside || seen.seated && self.look.free();
        if !looking && seen.outside.is_some() {
            // (Let go, nothing is asked: the view comes back behind the ship, `chased.rs`.)
            self.look = LOOK_AHEAD;
        }
        looking
    }
    /// What still turns the jumper (its yaw, its nose, its roll) while the mouse, a controller's right stick and the arrows turn the view round it: a controller's
    /// left stick, a flight stick, other keys (`now` has no more than those of the devices). `listed`: a display out has the arrows.
    fn turned_still(&mut self, now: &Now<'_>, listed: bool) -> [f64; 3] {
        let turns = flight_of(&self.binds, &Now { mouse: [0.0; 2], ..*now }, &mut self.ramps.clone(), 0.0, self.reversed);
        if !listed && look_of(&Now { pads: &[], ..*now }, &self.looks) != [0.0; 2] {
            (self.ramps[3], self.ramps[4]) = (0.0, 0.0);
            return [0.0, 0.0, turns[5]];
        }
        [turns[3], turns[4], turns[5]]
    }
    /// The view from outside turned round the jumper from where it is: by the mouse, by what looking round has in `now` (the arrows, the right stick).
    fn turned_round(&mut self, at: [f64; 2], now: &Now<'_>, mouse: [f64; 2], dt: f64) {
        let ([left, rises], up) = (look_of(now, &self.looks), if self.looks.invert { -1.0 } else { 1.0 });
        let by = [mouse[0] * HEAD * self.speed - left * self.looks.turn.to_radians() * dt, (mouse[1] * HEAD * self.speed - rises * self.looks.turn_up.to_radians() * dt) * up];
        [self.look.yaw, self.look.pitch] = sim::outside::orbited(at, by);
    }
    /// Whether free view is asked: its binding held or tapped, `looked` tells which; a controller's button of it turns it on with a click, off with the next. From
    /// outside and from the seat each begins with none.
    fn free_asked(&mut self, now: &Now<'_>, seen: &Seen) -> bool {
        let which = &self.binds.buttons[if seen.outside.is_some() { binds::ORBIT } else { binds::LOOK }];
        let held = |pads: bool| which.iter().any(|p| matches!(p, Press::Button(None, _)) == pads && binds::press_of(Some(p), now) > 0.5);
        let (key, button) = (held(false), held(true));
        let clicked = !core::mem::replace(&mut self.clicked, button) && button;
        self.cam &= seen.pilots && self.outside == seen.outside.is_some();
        if clicked && seen.pilots {
            self.cam = !self.cam;
            if !self.cam {
                // (Off however soon: no tap of a key.)
                self.look.held = self.look.held.map(|_| LOOK_TAP);
            }
        }
        key || self.cam
    }
    /// What pushes their ring as it stands (right and down +; none: at rest): either stick of a controller, the left one free for the thumb that does not hold
    /// their button. A flight stick flies on, and never pushes it (the owner, 2026-12-26: "the menu wheel on HOTAS at least, shouldn't take pitch/roll into
    /// inputs like a mouse would"); nor does a stick that was flying the jumper as the ring came, till it is let back.
    fn pushes(&mut self, now: &Now<'_>) -> Option<[f64; 2]> {
        let mut most = [0.0; 2];
        let far = |s: &[f64; 2]| s[0].hypot(s[1]);
        for k in 0..2 {
            let one = |p: &Pad<'_>| p.axes.get(2 * k..2 * k + 2).map_or([0.0; 2], |s| [s[0], s[1]].map(|v| binds::tuned(v, &binds::TUNING)));
            let s = now.pads.iter().filter(|p| p.standard).map(one).fold([0.0; 2], |m, s| if far(&s) > far(&m) { s } else { m });
            self.pushed_before[k] &= far(&s) > PUSHED;
            if !self.pushed_before[k] && far(&s) > far(&most) {
                most = s;
            }
        }
        Some(most).filter(|s| far(s) > 0.1)
    }
    /// Told of a beat's devices: whether a controller was the last thing touched; whether the controllers' sticks are the ring's.
    fn touched(&mut self, now: &Now<'_>, mouse: [f64; 2], rings: bool) {
        let standard = || now.pads.iter().filter(|p| p.standard);
        let pushed = standard().any(|p| p.axes.iter().any(|a| a.abs() > PUSHED));
        if !now.keys.is_empty() || mouse != [0.0; 2] {
            self.by_pad = false;
        } else if pushed || standard().any(|p| p.buttons.iter().any(|b| b.0)) {
            self.by_pad = true;
        }
        if !rings {
            self.pushed_before = [0, 2].map(|k| standard().any(|p| p.axes.iter().skip(k).take(2).any(|a| a.abs() > PUSHED)));
        }
        self.lent = rings || self.lent && pushed;
    }
    /// Whether a controller's use button (Y) is used with, and its view button (View) was tapped; held, it asks for the star map. One button sits down, stands up and uses: held on from the one, it
    /// is not the other.
    fn used_by_pad(&mut self, now: &Now<'_>, seated: bool, dt: f64) -> [bool; 2] {
        let [y, view] = PAD_OWN.map(|k| now.pads.iter().any(|p| p.standard && p.buttons.get(k).is_some_and(|b| b.0)));
        self.used = [y, y && !seated && (self.used[1] || !self.used[0])];
        self.still = held_of(&self.binds.buttons[binds::LEAVE], now) && (self.still || !seated);
        let was = self.viewing;
        self.viewing = if view { was + dt } else { 0.0 };
        self.maps |= was < MAP_HOLD && self.viewing >= MAP_HOLD;
        [self.used[1], !view && was > 0.0 && was < MAP_HOLD]
    }
    /// A beat's asks: `mouse`, how far it moved for this beat, px; `at`, the eye, whose way the mouse turns out of the seat; a free eye's
    /// hands and speed.
    pub fn read(&mut self, held: &Held, mouse: [f64; 2], seen: Seen, at: &At, (h, speed): (&Hands, f64), dt: f64) -> Asked {
        let pads: [Pad; crate::pads::MOST] = std::array::from_fn(|i| held.pads.get(i).map_or(Pad { id: "", standard: false, axes: &[], seen: &[], pushed: &[], buttons: &[] }, |h| Pad { id: &h.id, standard: h.standard, axes: &h.axes, seen: &h.seen, pushed: &h.pushed.0, buttons: &h.buttons })); let now = Now { keys: &held.keys, mouse: self.stick, pads: &pads[..held.pads.len().min(crate::pads::MOST)] };
        self.touched(&now, mouse, seen.shows[2]);
        let [pad_uses, pad_views] = self.used_by_pad(&now, seen.seated, dt);
        let (pilots, piloting) = (seen.pilots, seen.pilots && seen.on);
        // (What is pressed this beat, not held since before.)
        let b = &self.binds.buttons;
        // (While a display is out, or their key held for the ring, a key that is also one of its own is the display's.)
        let taken = if seen.shows[1] || seen.shows[2] || pilots && held_of(&b[binds::DISPLAYS], &now) { &b[binds::DISPLAYS..binds::DISPLAY_ONE] } else { &[] };
        let tabbed = if pilots && seen.tabs { binds::DISPLAY_BACK..binds::TAB_RIGHT + 1 } else { 0..0 };
        let zoomed = if pilots && seen.zooms { &b[binds::ZOOM_IN..=binds::ZOOM_OUT] } else { &[] };
        let taken = &[taken, &b[tabbed.clone()], zoomed][..];
        // (Followed out of the seat too: what is held as one sits down is not pressed then.)
        let held_down = [binds::ENGINE, binds::MODE, binds::LIGHTS, binds::RAMP].iter().enumerate().fold(0u8, |bits, (k, which)| bits | u8::from(held_past(&b[*which], taken, &now)) << k);
        let down = if pilots { held_down } else { 0 };
        let [up, takes, rings] = seen.shows.map(|s| s && pilots);
        self.displays.read(&self.binds, &now, [up, takes, rings, pilots, pilots && seen.tabs, seen.zooms], dt);
        let uses = held.keys.contains(&self.own[0]) || pad_uses;
        let views = held.keys.contains(&self.own[1]) || pad_views;
        let mut does = down & !self.was.0 | if pilots { core::mem::take(&mut self.presses) } else { 0 } | if uses && !self.was.1 { USE } else { 0 } | if views && !self.viewed { VIEW } else { 0 };
        self.viewed = views;
        // (His flashlight anywhere; at the jumper's controls, its key the headlight's where they share it, not his flashlight's too, as today's.)
        let torch = held.keys.contains(&self.own[2]) && !(pilots && b[binds::LIGHTS].contains(&Press::Key(self.own[2])));
        does |= if torch && !self.torched { TORCH } else { 0 };
        self.torched = torch;
        debug_assert_eq!([ENGINE, MODE, LIGHTS, RAMP], [1, 2, 4, 8]);
        let reverses = pilots && held_of(&b[binds::REVERSE], &now);
        self.reversed ^= reverses && !self.reversed_was;
        self.reversed_was = reverses;
        let leaves = seen.seated && !self.still && held_past(&b[binds::LEAVE], taken, &now);
        let before = self.leave;
        self.leave = if leaves { self.leave + dt } else { 0.0 };
        if leaves && self.leave >= binds::LEAVE_HOLD && before < binds::LEAVE_HOLD {
            does |= LEAVE;
        }
        self.was = (held_down, uses);
        // (The mouse: the jumper's stick while its engine is on; one's head in free view; out of the seat, the eye's way while its button is held.)
        let held_look = self.free_asked(&now, &seen);
        // (What a controller's right stick asks of looking round, by itself.)
        let stick = look_of(&Now { keys: &[], ..now }, &self.looks);
        let looking = self.looked(&seen, held_look, mouse != [0.0; 2] || stick != [0.0; 2], dt);
        self.zoom = zoom_step(self.zoom, looking && held.right, dt);
        let each = 2.0 * held.wide.1 / f64::from(held.wide.0.max(1)) * self.speed;
        let up = if self.looks.invert { -1.0 } else { 1.0 };
        let (mut yaw, mut pitch) = (at.yaw, at.pitch);
        if seen.shows[2] {
            // (Their ring's: the jumper's stick comes back to the middle meanwhile.)
            self.displays.pushed = [self.displays.pushed[0] + mouse[0], self.displays.pushed[1] + mouse[1]];
        } else if piloting && !looking {
            self.stick = stick_moved(self.stick, mouse, self.binds.mouse);
        } else if let Some(at) = seen.outside.filter(|_| looking) {
            // (By the mouse; by the right stick and the arrows as the view on foot, but while a display out has the arrows.)
            self.turned_round(at, &Now { keys: if seen.shows[1] { &[] } else { now.keys }, ..now }, mouse, dt);
        } else if looking {
            // (By the mouse and by a controller's right stick.)
            let per = HEAD * self.speed / zoom_by(self.zoom);
            let by = [stick[0] * self.looks.turn, stick[1] * self.looks.turn_up].map(|d| d.to_radians() * dt / per);
            self.look = self.look.moved([mouse[0] - by[0], (mouse[1] - by[1]) * up], per);
        } else if !seen.seated {
            // (The mouse while its button is held; the arrows and the right stick at their speeds, as today's rig.)
            let [turn, way] = look_of(&now, &self.looks);
            let dragged = if held.looking { mouse } else { [0.0; 2] };
            if [turn, way, dragged[0], dragged[1]] != [0.0; 4] {
                yaw += turn * self.looks.turn.to_radians() * dt - dragged[0] * each;
                pitch = (pitch + (dragged[1] * each - way * self.looks.turn_up.to_radians() * dt) * up).clamp(-LOOKS, LOOKS);
            }
        }
        // (The mouse is the ring's while that is out.)
        let now = Now { mouse: if seen.shows[2] { [0.0; 2] } else { self.stick }, ..now };
        let bare = sticks_kept(&pads, if self.lent { 0 } else { 2 });
        // (A controller's right stick is the view's in free view.)
        let flying = if self.lent || looking { Now { pads: &bare[..now.pads.len()], ..now } } else { now };
        let mut fly = flight_past(&self.binds, &self.binds.buttons[tabbed], &flying, &mut self.ramps, dt, self.reversed);
        // (While their ring is out, a controller's sticks push it, as they stand, and the mouse by how far it moved; all else flies on.)
        self.displays.stick = if seen.shows[2] { self.pushes(&now) } else { None };
        if looking && seen.outside.is_some() {
            [fly[3], fly[4], fly[5]] = self.turned_still(&flying, seen.shows[1]);
        }
        // (In its middle in free view; back to the middle by itself as the mouse rests, flying.)
        self.stick = if !piloting || looking { [0.0; 2] } else { recentred(self.stick, dt, self.binds.recenter) };
        if !seen.flies {
            self.throttle = Throttle::notched();
        } else if piloting {
            self.throttle.on(&self.binds, &flying, dt);
        }
        // (Seated, the walk key is not his: it is the look key by default.)
        let foot = if seen.walks && !seen.seated { self.feet.read(&now, &self.binds.foot, true, self.looks.dead_walk) } else { STILL };
        let [fx, fz] = walk_curved([foot.x, foot.z], self.looks.curve_walk);
        let pace = [Pace::Walk, Pace::Run, Pace::Sprint].iter().position(|p| *p == foot.pace).unwrap_or(1) as u8;
        Asked { go: h.go, fast: h.fast > 1.0, speed, walks: seen.walks, yaw, pitch, foot: [fx, fz], pace, jump: foot.jump, crouch: foot.crouch, fly: if piloting { fly } else { [0.0; 6] }, throttle: self.throttle.set, head: [self.look.yaw, self.look.pitch], does, itself: false, map: held.map }
    }
    /// The throttle's setting, 0 to 1 (none out of flight mode).
    pub(crate) fn throttle(&self) -> f64 {
        self.throttle.set
    }
    /// The throttle left set so by the hand that brings the jumper in.
    pub(crate) fn throttle_set(&mut self, set: f64) {
        self.throttle.set = set;
    }
    /// The window lost the keys: all let go.
    pub fn let_go(&mut self) {
        (self.ramps, self.stick, self.was, self.leave, self.displays) = ([0.0; 6], [0.0; 2], (0, false), 0.0, Shown::default());
        self.look = self.look.step(false, 0.0, true);
        (self.cam, self.clicked) = (false, false);
    }
}

/// A key of the window's as play names it: by its place on the keyboard, the name browsers give it (which is the window's own for it).
pub fn named(key: winit::keyboard::KeyCode) -> Option<Key> {
    use core::fmt::Write;
    struct Name([u8; 20], usize);
    impl Write for Name {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            let n = s.len().min(20 - self.1);
            self.0[self.1..self.1 + n].copy_from_slice(&s.as_bytes()[..n]);
            self.1 += n;
            Ok(())
        }
    }
    let mut name = Name([0; 20], 0);
    write!(name, "{key:?}").ok()?;
    core::str::from_utf8(&name.0[..name.1]).ok().map(Key::of)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::rig::{Ask, RIG, Rig, View, Who, eye_for, rigged};

    /// Today's M on foot: the map open, the camera up to its map view (900 m, 72° down), through his eyes too; shut, back down to him.
    #[test]
    fn the_maps_key_takes_the_view_up_and_back() {
        let mut screens = ui::Screens::new(ui::settings::Settings::default(), false);
        let mut press = |t: f64| {
            let mut i = ui::Input { size: [1920, 1080], time: t, keys: vec![(Key::of("KeyM"), true), (Key::of("KeyM"), false)], ..Default::default() };
            screens.frame(&mut i, &ui::Here::default());
            matches!(screens.shown(), Some(ui::Shown::Map(_)))
        };
        let (mut c, at) = (Controls::default(), At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 });
        let (land, who) = (|_: f64, _: f64| 0.0, Who { at: [0.0; 3], v: [0.0; 2], facing: 0.0, sprints: false, crouches: false });
        let mut rig = Rig::at([0.0; 3], 0.0, &RIG);
        // (Three seconds of beats with the map open or not, as the window tells the hands.)
        let mut beats = |map: bool| {
            let held = Held { map, ..Held::default() };
            for _ in 0..360 {
                let a = c.read(&held, [0.0; 2], Seen { walks: true, ..Seen::default() }, &at, (&Hands::default(), 1.0), crate::beats::BEAT);
                rig = rigged(&rig, &RIG, &who, &Ask { turn: 0.0, way: 0.0, drag: [0.0; 2], view: View::Eyes, map: a.map }, &land, crate::beats::BEAT, None);
            }
            (rig.map, eye_for(&rig, &RIG, &land, false, None))
        };
        let (map, up) = beats(press(0.0));
        assert!(map > 0.99 && up.at[1] > 800.0 && (up.pitch - 72f64.to_radians()).abs() < 0.01, "up: {map} {up:?}");
        let (map, down) = beats(press(0.5));
        assert!(map < 0.004 && down.at[1] < 3.0, "back: {map} {down:?}");
    }

    /// On foot the right stick turns the view at the player's speed; the mouse's up and down turned the other way once asked; the left stick's
    /// tilt along its curve.
    #[test]
    fn looking_round_takes_the_player_s_settings() {
        let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let hands = Hands { go: [0.0; 3], fast: 1.0 };
        let walks = Seen { walks: true, ..Seen::default() };
        let pad = crate::pads::Held { id: "Pad".into(), standard: true, axes: vec![0.0, -0.5, -1.0, 0.0], buttons: vec![(false, 0.0); crate::pads::BUTTONS], ..Default::default() };
        let held = Held { pads: vec![pad], wide: (1000, 1.0), ..Held::default() };
        let mut c = Controls::default();
        let a = c.read(&held, [0.0; 2], walks, &at, (&hands, 1.0), 0.1);
        assert!((a.yaw - 95f64.to_radians() * 0.1).abs() < 1e-12 && a.pitch == 0.0, "{} {}", a.yaw, a.pitch);
        assert!((a.foot[1] + ((0.5 - 0.18) / (0.95 - 0.18f64)).powf(1.4)).abs() < 1e-9, "{:?}", a.foot);
        c.looks = Looks { invert: true, turn: 200.0, ..Looks::default() };
        let mouse = Held { looking: true, wide: (1000, 1.0), ..Held::default() };
        let a = c.read(&mouse, [0.0, 10.0], walks, &at, (&hands, 1.0), 0.1);
        assert!((a.pitch + 0.02).abs() < 1e-12 && a.yaw == 0.0, "{} {}", a.yaw, a.pitch);
        let a = c.read(&held, [0.0; 2], walks, &at, (&hands, 1.0), 0.1);
        assert!((a.yaw - 200f64.to_radians() * 0.1).abs() < 1e-12);
    }
    /// In a seat the jumper is not flown from, the mouse turns one's head always, no key held (the owner, 2026-12-22: "should let you free look
    /// at all time and by default (not having to hold Lalt for it)"): sat down, one's head eases ahead till the mouse moves, then stays where it
    /// is turned. In the pilot's seat, its engine on, the mouse is its stick, one's head ahead; its look key turns it.
    #[test]
    fn a_seat_it_is_not_flown_from_looks_round_freely() {
        let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let hands = Hands { go: [0.0; 3], fast: 1.0 };
        let held = Held { wide: (1000, 1.0), ..Held::default() };
        let aside = Seen { walks: true, seated: true, pilots: false, on: true, flies: false, shows: [false; 3], tabs: false, zooms: false, outside: None };
        // (Sat down looking aside: eased ahead.)
        let mut c = Controls { look: Look::from([0.5, 0.0, 0.75f64.sqrt()]), ..Controls::default() };
        let turned = c.look.yaw.abs();
        let a = c.read(&held, [0.0; 2], aside, &at, (&hands, 1.0), 0.1);
        assert!(a.head[0].abs() < turned * 0.6, "eased ahead as one sat: {:?} from {turned}", a.head);
        // (The mouse moved, no key held: one's head turned, and so it stays.)
        let a = c.read(&held, [100.0, -40.0], aside, &at, (&hands, 1.0), 0.1);
        let head = a.head;
        assert!((head[0] - (c.look.yaw)).abs() < 1e-12 && head[0] > 0.2 && head[1] < -0.1, "turned by the mouse: {head:?}");
        for _ in 0..30 {
            let a = c.read(&held, [0.0; 2], aside, &at, (&hands, 1.0), 0.1);
            assert_eq!(a.head, head, "it stays where it is turned");
        }
        assert!(a.fly == [0.0; 6], "not flying it");
        // (Up from it, then in the pilot's seat: ahead from the first beat, not as it was turned there.)
        let pilot = Seen { pilots: true, ..aside };
        c.read(&held, [0.0; 2], Seen { walks: true, ..Seen::default() }, &at, (&hands, 1.0), 0.1);
        assert_eq!(c.read(&held, [0.0; 2], pilot, &at, (&hands, 1.0), 0.1).head, [0.0; 2], "ahead at the controls after another seat");
        // (In the pilot's seat, its engine on: the mouse its stick, one's head ahead.)
        let mut c = Controls::default();
        let a = c.read(&held, [100.0, -40.0], pilot, &at, (&hands, 1.0), 0.1);
        assert_eq!(a.head, [0.0; 2], "the pilot's head ahead without its key");
        assert!(c.stick != [0.0; 2], "the mouse its stick");
    }
    /// His flashlight's key (T at first) turns it on or off anywhere, once a press; at the jumper's controls, where its headlight has the same key,
    /// that key is the headlight's alone, as today's; the headlight bound to another, his flashlight's there too; in another seat, his always.
    #[test]
    fn the_flashlight_s_key_and_the_headlight_s() {
        let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let hands = Hands { go: [0.0; 3], fast: 1.0 };
        let (t, none) = (Held { keys: vec![Key::of("KeyT")], wide: (1000, 1.0), ..Held::default() }, Held { wide: (1000, 1.0), ..Held::default() });
        let does = |c: &mut Controls, h: &Held, seen: Seen| c.read(h, [0.0; 2], seen, &at, (&hands, 1.0), 0.01).does & (TORCH | LIGHTS);
        let walks = Seen { walks: true, ..Seen::default() };
        let mut c = Controls::default();
        assert_eq!([does(&mut c, &t, walks), does(&mut c, &t, walks), does(&mut c, &none, walks), does(&mut c, &t, walks)], [TORCH, 0, 0, TORCH], "once a press");
        let pilot = Seen { walks: true, seated: true, pilots: true, on: true, flies: false, shows: [false; 3], tabs: false, zooms: false, outside: None };
        assert_eq!(does(&mut Controls::default(), &t, pilot), LIGHTS, "at the controls, the headlight's");
        let mut c = Controls::default();
        c.binds.buttons[binds::LIGHTS] = vec![Press::Key(Key::of("KeyL"))];
        assert_eq!(does(&mut c, &t, pilot), TORCH, "the headlight on another key");
        assert_eq!(does(&mut Controls::default(), &t, Seen { pilots: false, ..pilot }), TORCH, "in another seat");
    }

    /// At the pilot's controls, its engine on, these keys and this pad's buttons held for a beat: what the displays were asked.
    fn asked(c: &mut Controls, keys: &[&str], buttons: &[usize], shows: [bool; 3], dt: f64) -> Vec<Act> {
        let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let mut pressed = vec![(false, 0.0); crate::pads::BUTTONS];
        buttons.iter().for_each(|b| pressed[*b] = (true, 1.0));
        let pad = crate::pads::Held { id: "Pad".into(), standard: true, axes: vec![0.0; 4], buttons: pressed, ..Default::default() };
        let held = Held { keys: keys.iter().map(|k| Key::of(k)).collect(), pads: vec![pad], wide: (1000, 1.0), ..Held::default() };
        c.read(&held, [0.0; 2], Seen { walks: false, seated: true, pilots: true, on: true, flies: true, shows, tabs: false, zooms: false, outside: None }, &at, (&Hands::default(), 1.0), dt);
        c.displays.take().acts().collect()
    }
    const UP: [bool; 3] = [true, false, false];
    const OUT: [bool; 3] = [true, true, false];
    const RINGS: [bool; 3] = [true, false, true];

    /// The displays' own bindings (the owner, 2026-12-23: "Dont forget to add proper bindings for the new functions"): their key told down and let go; the ways and
    /// what does heard only while a display is out; the same from a pad; changed on the Controls page, the new one is heard, the old one no more.
    #[test]
    fn the_displays_are_asked_by_their_bindings() {
        let mut c = Controls::default();
        assert_eq!(asked(&mut c, &["KeyH"], &[], UP, 0.01), [Act::Key(true)]);
        assert_eq!(asked(&mut c, &["KeyH"], &[], UP, 0.01), [], "held: told once");
        assert_eq!(asked(&mut c, &[], &[], UP, 0.01), [Act::Key(false)]);
        assert_eq!(asked(&mut c, &["ArrowDown", "Enter"], &[], UP, 0.01), [], "none out: nothing to move in");
        asked(&mut c, &[], &[], UP, 0.01);
        assert_eq!(asked(&mut c, &["KeyH", "ArrowLeft"], &[], UP, 0.01), [Act::Key(true), Act::Left], "both at once: the ring's");
        asked(&mut c, &[], &[], UP, 0.01);
        assert_eq!(asked(&mut c, &["ArrowDown", "Enter"], &[], OUT, 0.01), [Act::Down, Act::Do]);
        asked(&mut c, &[], &[], OUT, 0.01);
        assert_eq!(asked(&mut c, &[], &[13, 0], OUT, 0.01), [Act::Down, Act::Do], "the pad's cross and A");
        asked(&mut c, &[], &[], OUT, 0.01);
        // (The pad's cross up is the lights' too: with a display out it is the display's alone.)
        assert_eq!((asked(&mut c, &[], &[12], OUT, 0.01), c.was.0 & LIGHTS), (vec![Act::Up], 0));
        asked(&mut c, &[], &[], UP, 0.01);
        asked(&mut c, &[], &[12], UP, 0.01);
        assert_eq!(c.was.0 & LIGHTS, LIGHTS);
        asked(&mut c, &[], &[], UP, 0.01);
        c.binds.buttons[binds::DISPLAYS] = vec![Press::Key(Key::of("KeyJ"))];
        c.binds.buttons[binds::DISPLAY_ONE + 2] = vec![Press::Key(Key::of("KeyN"))];
        assert_eq!(asked(&mut c, &["KeyH"], &[], UP, 0.01), []);
        assert_eq!(asked(&mut c, &["KeyJ", "KeyN"], &[], UP, 0.01), [Act::Key(true), Act::One(2)]);
        // (The HUD gone while it is held: told let go, so that nothing stays held.)
        assert_eq!(asked(&mut c, &["KeyJ", "KeyN"], &[], [false; 3], 0.01), []);
        assert_eq!(asked(&mut c, &[], &[], [false; 3], 0.01), [Act::Key(false)]);
        assert_eq!(asked(&mut c, &["KeyJ"], &[], [false; 3], 0.01), []);
    }
    /// A way held goes on by itself after a while; in the ring it does not.
    #[test]
    fn a_way_held_goes_on_by_itself() {
        let count = |shows: [bool; 3]| {
            let mut c = Controls::default();
            (0..100).map(|_| asked(&mut c, &["ArrowDown"], &[], shows, 0.01).len()).sum::<usize>()
        };
        let n = count(OUT);
        assert!((8..=11).contains(&n), "one, then one each 0.07 s from 0.4 s on: {n}");
        assert_eq!(count(RINGS), 1);
    }
    /// Seen from outside, its binding held, the mouse and the right stick turn the view round the jumper with no end, from where that is, and the jumper not at all;
    /// let go, nothing is asked of the view, which comes back behind it; tapped, it stays on. Back in the seat, one's head is ahead.
    #[test]
    fn from_outside_its_binding_turns_the_view_all_round() {
        let (hands, at) = (Hands::default(), At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 });
        let mut c = Controls::default();
        let mut seen = Seen { walks: true, seated: true, pilots: true, on: true, flies: true, shows: [false; 3], tabs: false, zooms: false, outside: Some([0.5, 0.1]) };
        let alt = Held { keys: vec![Key::of("AltLeft")], ..Held::default() };
        let read = |c: &mut Controls, held: &Held, mouse, seen| c.read(held, mouse, seen, &at, (&hands, 1.0), 0.1);
        let mut round = 0.0;
        for _ in 0..80 {
            let a = read(&mut c, &alt, [40.0, 0.0], seen);
            let was = seen.outside.unwrap_or_default();
            round += (was[0] - a.head[0]).rem_euclid(core::f64::consts::TAU);
            assert!((a.head[1] - 0.1).abs() < 1e-9 && a.fly[3..5] == [0.0; 2], "{a:?}");
            seen.outside = Some(a.head);
        }
        assert!((round - 80.0 * 40.0 * HEAD).abs() < 1e-6 && round > core::f64::consts::TAU, "{round}");
        let a = read(&mut c, &Held::default(), [0.0; 2], seen);
        assert_eq!(a.head, [0.0; 2], "let go: nothing asked");
        let pad = crate::pads::Held { id: "Pad".into(), standard: true, axes: vec![0.0, 0.0, 1.0, 0.0], buttons: (0..crate::pads::BUTTONS).map(|k| (k == 11, f64::from(u8::from(k == 11)))).collect(), ..Default::default() };
        // (A controller's right stick clicked, however long it is held: free view on, its left stick flying on, till it is clicked again.)
        let still = crate::pads::Held { axes: vec![0.5, 0.0, 1.0, 0.0], buttons: vec![(false, 0.0); crate::pads::BUTTONS], ..pad.clone() };
        let with = |p: &crate::pads::Held| Held { pads: vec![p.clone()], ..Held::default() };
        let a = read(&mut c, &with(&still), [0.0; 2], seen);
        assert!(a.head == [0.0; 2] && a.fly[3] > 0.9 && a.fly[5] > 0.3, "not clicked: it yaws: {a:?}");
        for outside in [seen.outside, None] {
            let (mut c, there) = (Controls::default(), Seen { outside, ..seen });
            for _ in 0..5 {
                let a = read(&mut c, &with(&pad), [0.0; 2], there);
                assert!(a.head != outside.unwrap_or_default() && a.fly[3] == 0.0 && c.cam, "clicked: {a:?}");
            }
            let a = read(&mut c, &with(&still), [0.0; 2], there);
            assert!(c.cam && a.fly[3] == 0.0 && a.fly[5] > 0.3, "let go: still on, rolled by its left stick: {a:?}");
            read(&mut c, &with(&pad), [0.0; 2], there);
            assert!(!c.cam && read(&mut c, &with(&still), [0.0; 2], there).fly[3] > 0.9, "clicked again: off");
            // (Two clicks as quick as can be: off too.)
            read(&mut c, &with(&pad), [0.0; 2], there);
            read(&mut c, &with(&still), [0.0; 2], there);
            read(&mut c, &with(&pad), [0.0; 2], there);
            assert!(read(&mut c, &with(&still), [0.0; 2], there).fly[3] > 0.9, "quickly: off");
        }
        let pad = still;
        c = Controls::default();
        read(&mut c, &with(&crate::pads::Held { axes: vec![0.0; 4], buttons: (0..crate::pads::BUTTONS).map(|k| (k == 11, f64::from(u8::from(k == 11)))).collect(), ..pad.clone() }), [0.0; 2], seen);
        // (A flight stick of one's own goes on turning the jumper; with a display out, the right stick still turns the view.)
        c.binds.axes[3].push(binds::AxisBind::Axis(binds::Source::Axis(Some("Stick".into()), 0), binds::TUNING));
        let stick = crate::pads::Held { id: "Stick".into(), axes: vec![0.8], ..Default::default() };
        let a = read(&mut c, &Held { pads: vec![pad, stick], ..Held::default() }, [0.0; 2], Seen { shows: [true, true, false], ..seen });
        assert!((a.fly[3] - 0.8).abs() < 0.05 && a.head[0] != seen.outside.unwrap_or_default()[0], "{a:?}");
        let mut c = Controls::default();
        read(&mut c, &alt, [0.0; 2], seen);
        read(&mut c, &Held::default(), [0.0; 2], seen);
        assert!(read(&mut c, &Held::default(), [40.0, 0.0], seen).head != [0.0; 2], "tapped: on");
        assert_eq!(read(&mut c, &Held::default(), [0.0; 2], Seen { outside: None, ..seen }).head, [0.0; 2], "ahead in the seat");
        // (Its key held as one goes back in or out, and let go just after: no tap, the mouse is the jumper's again.)
        for outside in [None, Some([0.0; 2])] {
            let (mut c, there) = (Controls::default(), Seen { outside, ..seen });
            read(&mut c, &alt, [0.0; 2], Seen { outside: if outside.is_some() { None } else { Some([0.0; 2]) }, ..seen });
            read(&mut c, &alt, [0.0; 2], there);
            read(&mut c, &Held::default(), [0.0; 2], there);
            let a = read(&mut c, &Held::default(), [60.0, 0.0], there);
            assert!(a.fly[3] > 0.0 && a.head == [0.0; 2], "the mouse is the jumper's: {outside:?}");
        }
    }
    /// A flight stick never pushes the ring, and flies on under it; nor does a controller's stick that was flying as the ring came, till it is let back.
    #[test]
    fn what_flies_as_the_ring_comes_flies_on() {
        let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let flying = Seen { seated: true, pilots: true, on: true, flies: true, shows: OUT, ..Seen::default() };
        let rings = Seen { shows: RINGS, ..flying };
        let mut c = Controls::default();
        let own = |k: usize| sim::binds::AxisBind::Axis(sim::binds::Source::Axis(Some("Stick".into()), k), binds::TUNING);
        c.binds.axes[4].push(own(1));
        c.binds.axes[5].push(own(0));
        let stick = crate::pads::Held { id: "Stick".into(), standard: false, axes: vec![-0.9, 0.9], buttons: vec![(false, 0.0); 4], ..Default::default() };
        let pad = |x: f64| crate::pads::Held { id: "Pad".into(), standard: true, axes: vec![x, 0.0, 0.0, 0.0], buttons: vec![(false, 0.0); crate::pads::BUTTONS], ..Default::default() };
        let mut read = |pads: Vec<crate::pads::Held>, seen: Seen| {
            let a = c.read(&Held { pads, wide: (1000, 1.0), ..Held::default() }, [0.0; 2], seen, &at, (&Hands::default(), 1.0), 0.01);
            (a.fly, c.displays.take().stick)
        };
        let (fly, pushes) = read(vec![stick], rings);
        assert!(fly[5] < -0.5 && fly[4] > 0.5 && pushes.is_none(), "{fly:?} {pushes:?}");
        read(vec![pad(0.9)], flying);
        assert_eq!(read(vec![pad(0.9)], rings).1, None, "it was rolling the jumper");
        read(vec![pad(0.0)], rings);
        assert!(read(vec![pad(0.9)], rings).1.is_some_and(|s| s[0] > 0.8), "let back, then pushed");
    }
    /// What is under it seen from nearer and farther by its own keys, whatever display is in hand; by a controller's cross while that one has no rows.
    #[test]
    fn nearer_and_farther_have_their_own_keys() {
        let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let does = |key: Option<&str>, down: Option<usize>, zooms: bool| {
            let mut c = Controls::default();
            let buttons = (0..crate::pads::BUTTONS).map(|k| (down == Some(k), f64::from(u8::from(down == Some(k))))).collect();
            let pad = crate::pads::Held { id: "Pad".into(), standard: true, axes: vec![0.0; 4], buttons, ..Default::default() };
            let seen = Seen { seated: true, pilots: true, on: true, shows: OUT, zooms, ..Seen::default() };
            let held = Held { pads: vec![pad], keys: key.into_iter().map(Key::of).collect(), ..Held::default() };
            c.read(&held, [0.0; 2], seen, &at, (&Hands::default(), 1.0), 0.01);
            c.displays.take().acts().collect::<Vec<_>>()
        };
        assert_eq!(does(Some("PageUp"), None, false), [Act::Zoom(1)]);
        assert_eq!(does(Some("NumpadSubtract"), None, true), [Act::Zoom(-1)]);
        assert!(does(None, Some(12), true).contains(&Act::Zoom(1)));
        assert_eq!(does(None, Some(12), false), [Act::Up]);
    }
    /// While the ring is out, a controller's either stick and the mouse push it, right and down +; the jumper is left as it is, till the stick is let back.
    #[test]
    fn the_ring_is_pushed_by_what_turns_it() {
        let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let mut c = Controls::default();
        let seen = Seen { walks: false, seated: true, pilots: true, on: true, flies: true, shows: RINGS, tabs: false, zooms: false, outside: None };
        let pad = |axes: Vec<f64>| crate::pads::Held { id: "Pad".into(), standard: true, axes, buttons: vec![(false, 0.0); crate::pads::BUTTONS], ..Default::default() };
        let held = Held { pads: vec![pad(vec![0.0, 0.0, 0.9, 0.0])], wide: (1000, 1.0), ..Held::default() };
        let a = c.read(&held, [12.0, 5.0], seen, &at, (&Hands::default(), 1.0), 0.01);
        assert_eq!([a.fly[3], a.fly[4]], [0.0; 2]);
        let told = c.displays.take();
        assert_eq!(told.pushed, [12.0, 5.0]);
        assert!(told.stick.is_some_and(|s| s[0] > 0.5 && s[1].abs() < 1e-9), "{:?}", told.stick);
        let held = Held { pads: vec![pad(vec![0.0, 0.0, 0.0, 0.9])], ..held };
        c.read(&held, [0.0; 2], seen, &at, (&Hands::default(), 1.0), 0.01);
        assert!(c.displays.take().stick.is_some_and(|s| s[1] > 0.5), "pulled down, down");
        // (The left stick, their button held by the other thumb: the ring's alone; the ring gone, not the jumper's till it is let back to its middle.)
        let left = Held { pads: vec![pad(vec![-0.9, 0.0, 0.0, 0.0])], ..held.clone() };
        let mut read = |held: &Held, seen: Seen| (c.read(held, [0.0; 2], seen, &at, (&Hands::default(), 1.0), 0.01).fly, c.displays.take().stick, c.by_pad);
        let (fly, stick, by_pad) = read(&left, seen);
        assert!(fly == [0.0; 6] && stick.is_some_and(|s| s[0] < -0.5) && by_pad, "{fly:?} {stick:?}");
        let gone = Seen { shows: OUT, ..seen };
        assert_eq!(read(&left, gone).0, [0.0; 6], "still pushed: nothing");
        read(&Held { pads: vec![pad(vec![0.0; 4])], ..held.clone() }, gone);
        assert!(read(&left, gone).0[5] < -0.5, "let back and pushed again: it rolls");
        assert!(!read(&Held { keys: vec![Key::of("KeyW")], ..held.clone() }, gone).2, "the keyboard touched last");
    }
    /// One button uses, sits down and stands up: held on from sitting down it does not stand up, nor held on from standing up sit down again; its cross with their
    /// key held is the ring's, not the ramp's.
    #[test]
    fn a_controller_s_y_sits_down_and_stands_up() {
        let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let mut c = Controls::default();
        let mut does = |down: &[usize], seated: bool, beats: usize| {
            let buttons = (0..crate::pads::BUTTONS).map(|k| (down.contains(&k), f64::from(u8::from(down.contains(&k))))).collect();
            let pad = crate::pads::Held { id: "Pad".into(), standard: true, axes: vec![0.0; 4], buttons, ..Default::default() };
            let held = Held { pads: vec![pad], ..Held::default() };
            let seen = Seen { walks: true, seated, pilots: seated, on: true, flies: false, shows: [seated, false, false], tabs: false, zooms: false, outside: None };
            (0..beats).fold(0, |all, _| all | c.read(&held, [0.0; 2], seen, &at, (&Hands::default(), 1.0), 0.1).does)
        };
        assert_eq!(does(&[3], false, 1), USE);
        assert_eq!(does(&[3], true, 20), 0, "sat down, still held");
        assert_eq!(does(&[], true, 1), 0);
        assert_eq!(does(&[3], true, 8), LEAVE, "held anew: up, once");
        assert_eq!(does(&[3], false, 20), 0, "up, still held");
        assert_eq!((does(&[], false, 1), does(&[3], false, 3)), (0, USE));
        assert_eq!((does(&[], true, 1), does(&[8], true, 3), does(&[], true, 2)), (0, 0, VIEW), "tapped, as it is let go");
        assert_eq!((does(&[8], true, 9), does(&[], true, 2)), (0, 0), "held, it is the map's");
        assert_eq!((does(&[], true, 1), does(&[2, 13], true, 1), does(&[], true, 1), does(&[13], true, 1)), (0, 0, 0, RAMP));
        assert_eq!((does(&[], true, 1), does(&[15], true, 1)), (0, ENGINE));
        assert!(core::mem::take(&mut c.maps), "asked for once");
    }
    /// With tabs out its bumpers are theirs, and slide it no more; without, they slide it.
    #[test]
    fn the_bumpers_are_the_tabs_while_there_are_some() {
        let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let does = |tabs: bool| {
            let mut c = Controls::default();
            let buttons = (0..crate::pads::BUTTONS).map(|k| (k == 5, f64::from(u8::from(k == 5)))).collect();
            let pad = crate::pads::Held { id: "Pad".into(), standard: true, axes: vec![0.0; 4], buttons, ..Default::default() };
            let seen = Seen { walks: true, seated: true, pilots: true, on: true, shows: [true, true, false], tabs, ..Seen::default() };
            let fly = c.read(&Held { pads: vec![pad], ..Held::default() }, [0.0; 2], seen, &at, (&Hands::default(), 1.0), 0.1).fly;
            (fly[1] > 0.0, c.displays.take().acts().collect::<Vec<_>>())
        };
        assert_eq!(does(true), (false, vec![Act::Tab(1)]));
        assert_eq!(does(false), (true, vec![]));
    }
    /// A controller's left stick turns its nose (pulled back, up) and rolls it, its right stick yaws it and takes it up and down, its triggers forward and back, its bumpers aside.
    #[test]
    fn a_controller_flies_it_as_it_is_laid_out() {
        let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let seen = Seen { walks: false, seated: true, pilots: true, on: true, flies: false, shows: [true, false, false], tabs: false, zooms: false, outside: None };
        let none = 99;
        // (The axis pushed, which way; the button down; the way it asks for, and which way.)
        for (axis, by, down, way, asks) in [
            (0, 1.0, none, 5, 1.0),
            (1, 1.0, none, 4, 1.0),
            (2, 1.0, none, 3, 1.0),
            (3, -1.0, none, 2, 1.0),
            (0, 0.0, 7, 0, 1.0),
            (0, 0.0, 6, 0, -1.0),
            (0, 0.0, 5, 1, 1.0),
            (0, 0.0, 4, 1, -1.0),
        ] {
            let mut axes = vec![0.0; 4];
            axes[axis] = by;
            let buttons = (0..crate::pads::BUTTONS).map(|k| (k == down, f64::from(u8::from(k == down)))).collect();
            let pad = crate::pads::Held { id: "Pad".into(), standard: true, axes, buttons, ..Default::default() };
            let a = Controls::default().read(&Held { pads: vec![pad], ..Held::default() }, [0.0; 2], seen, &at, (&Hands::default(), 1.0), 0.5).fly;
            let told: [f64; 6] = core::array::from_fn(|k| if k == way { asks } else { 0.0 });
            assert!(a.iter().zip(told).all(|(a, t)| (a - t).abs() < 0.05), "{axis} {by} {down}: {a:?}, not {told:?}");
        }
    }
}
