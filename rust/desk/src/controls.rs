//! What the window holds (keys, the mouse) made into what a beat is asked, through the player's binds (`sim::binds`): on foot, in the
//! jumper's pilot's seat (the mouse its stick while it is powered, one's head while the look key is held or tapped), or flying a free eye. The
//! state of the hands (ramps, the stick, the throttle's setting, what was down) lives here; what it gives is all that play is told.
use sim::beat::{Asked, LEAVE, LIGHTS, MODE, POWER, RAMP, TORCH, USE, VIEW};
use sim::binds::{self, Binds, Feet, Key, Looks, Now, Pad, Press, Throttle, flight_of, held_of, look_of, recentred, stick_moved, walk_curved};
use sim::foot::{Pace, STILL};
use sim::views::{LOOK_AHEAD, Look, zoom_by, zoom_step};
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
/// What play is in as the hands are read: on foot; sat in the jumper; its power on; in flight mode.
#[derive(Clone, Copy, Debug, Default)]
pub struct Seen {
    pub walks: bool,
    pub seated: bool,
    /// Seated where it is flown from.
    pub pilots: bool,
    pub on: bool,
    pub flies: bool,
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
    look: Look,
    zoom: f64,
    reversed: bool,
    reversed_was: bool,
    /// Whether the view key was down a beat ago; the flashlight's.
    viewed: bool,
    torched: bool,
}
impl Default for Controls {
    fn default() -> Controls {
        Controls { binds: Binds::default(), own: OWN, speed: 1.0, looks: Looks::default(), ramps: [0.0; 6], throttle: Throttle::default(), feet: Feet::default(), stick: [0.0; 2], was: (0, false), leave: 0.0, look: LOOK_AHEAD, zoom: 0.0, reversed: false, reversed_was: false, viewed: false, torched: false }
    }
}
impl Controls {
    /// Whether the use key is down, as the last beat read it.
    pub fn using(&self) -> bool {
        self.was.1
    }
    /// A beat's asks: `mouse`, how far it moved for this beat, px; `at`, the eye, whose way the mouse turns out of the seat; a free eye's
    /// hands and speed.
    pub fn read(&mut self, held: &Held, mouse: [f64; 2], seen: Seen, at: &At, (h, speed): (&Hands, f64), dt: f64) -> Asked {
        let pads: [Pad; crate::pads::MOST] = std::array::from_fn(|i| held.pads.get(i).map_or(Pad { id: "", standard: false, axes: &[], buttons: &[] }, |h| Pad { id: &h.id, standard: h.standard, axes: &h.axes, buttons: &h.buttons })); let now = Now { keys: &held.keys, mouse: self.stick, pads: &pads[..held.pads.len().min(crate::pads::MOST)] };
        let (pilots, piloting) = (seen.pilots, seen.pilots && seen.on);
        // (What is pressed this beat, not held since before.)
        let b = &self.binds.buttons;
        let down = [binds::POWER, binds::MODE, binds::LIGHTS, binds::RAMP].iter().enumerate().fold(0u8, |bits, (k, which)| bits | u8::from(pilots && held_of(&b[*which], &now)) << k);
        let uses = held.keys.contains(&self.own[0]);
        let views = held.keys.contains(&self.own[1]);
        let mut does = down & !self.was.0 | if uses && !self.was.1 { USE } else { 0 } | if views && !self.viewed { VIEW } else { 0 };
        self.viewed = views;
        // (His flashlight anywhere; at the jumper's controls, its key the headlight's where they share it, not his flashlight's too, as today's.)
        let torch = held.keys.contains(&self.own[2]) && !(pilots && b[binds::LIGHTS].contains(&Press::Key(self.own[2])));
        does |= if torch && !self.torched { TORCH } else { 0 };
        self.torched = torch;
        debug_assert_eq!([POWER, MODE, LIGHTS, RAMP], [1, 2, 4, 8]);
        let reverses = pilots && held_of(&b[binds::REVERSE], &now);
        self.reversed ^= reverses && !self.reversed_was;
        self.reversed_was = reverses;
        let leaves = seen.seated && held_of(&b[binds::LEAVE], &now);
        let before = self.leave;
        self.leave = if leaves { self.leave + dt } else { 0.0 };
        if leaves && self.leave >= binds::LEAVE_HOLD && before < binds::LEAVE_HOLD {
            does |= LEAVE;
        }
        self.was = (down, uses);
        // (The mouse: the jumper's stick while it is powered; one's head in free view; out of the seat, the eye's way while its button is held.)
        // (In a seat it is not flown from, free view always, its key not needed: one's head eases ahead from how one sat down till the mouse
        // first moves, then stays where it is turned. The owner, 2026-12-22: "seating on seats that can't fly the jumper ... should let you free
        // look at all time and by default (not having to hold Lalt for it)". Its key is the pilot's and the co-pilot's alone, as today's.)
        let aside = seen.seated && !pilots;
        // (Up from a seat, one's head is ahead again for the next: turned in one it is not flown from, it stayed so at the controls, ticket 96.)
        if !seen.seated {
            self.look = LOOK_AHEAD;
        }
        self.look = self.look.step(seen.seated && !aside && held_of(&b[binds::LOOK], &now), dt, false);
        if aside && mouse != [0.0; 2] {
            self.look.back = false;
        }
        let looking = aside || seen.seated && self.look.free();
        self.zoom = zoom_step(self.zoom, looking && held.right, dt);
        let each = 2.0 * held.wide.1 / f64::from(held.wide.0.max(1)) * self.speed;
        let up = if self.looks.invert { -1.0 } else { 1.0 };
        let (mut yaw, mut pitch) = (at.yaw, at.pitch);
        if piloting && !looking {
            self.stick = stick_moved(self.stick, mouse, self.binds.mouse);
        } else if looking {
            self.look = self.look.moved([mouse[0], mouse[1] * up], HEAD * self.speed / zoom_by(self.zoom));
        } else if !seen.seated {
            // (The mouse while its button is held; the arrows and the right stick at their speeds, as today's rig.)
            let [turn, way] = look_of(&now, &self.looks);
            let dragged = if held.looking { mouse } else { [0.0; 2] };
            if [turn, way, dragged[0], dragged[1]] != [0.0; 4] {
                yaw += turn * self.looks.turn.to_radians() * dt - dragged[0] * each;
                pitch = (pitch + (dragged[1] * each - way * self.looks.turn_up.to_radians() * dt) * up).clamp(-LOOKS, LOOKS);
            }
        }
        let now = Now { mouse: self.stick, ..now };
        let fly = flight_of(&self.binds, &now, &mut self.ramps, dt, self.reversed);
        // (In its middle in free view; back to the middle by itself as the mouse rests, flying.)
        self.stick = if !piloting || looking { [0.0; 2] } else { recentred(self.stick, dt, self.binds.recenter) };
        if !seen.flies {
            self.throttle = Throttle::default();
        } else if piloting {
            self.throttle.on(&self.binds, &now, dt);
        }
        // (Seated, the walk key is not his: it is the look key by default.)
        let foot = if seen.walks && !seen.seated { self.feet.read(&now, &self.binds.foot, true) } else { STILL };
        let [fx, fz] = walk_curved([foot.x, foot.z], self.looks.curve_walk);
        let pace = [Pace::Walk, Pace::Run, Pace::Sprint].iter().position(|p| *p == foot.pace).unwrap_or(1) as u8;
        Asked { go: h.go, fast: h.fast > 1.0, speed, walks: seen.walks, yaw, pitch, foot: [fx, fz], pace, jump: foot.jump, crouch: foot.crouch, fly: if piloting { fly } else { [0.0; 6] }, throttle: self.throttle.set, head: [self.look.yaw, self.look.pitch], does, map: held.map }
    }
    /// The throttle's setting, 0 to 1 (none out of flight mode).
    pub(crate) fn throttle(&self) -> f64 {
        self.throttle.set
    }
    /// The window lost the keys: all let go.
    pub fn let_go(&mut self) {
        (self.ramps, self.stick, self.was, self.leave) = ([0.0; 6], [0.0; 2], (0, false), 0.0);
        self.look = self.look.step(false, 0.0, true);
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
    /// is turned. In the pilot's seat, powered, the mouse is its stick, one's head ahead; its look key turns it.
    #[test]
    fn a_seat_it_is_not_flown_from_looks_round_freely() {
        let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let hands = Hands { go: [0.0; 3], fast: 1.0 };
        let held = Held { wide: (1000, 1.0), ..Held::default() };
        let aside = Seen { walks: true, seated: true, pilots: false, on: true, flies: false };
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
        // (In the pilot's seat, powered: the mouse its stick, one's head ahead.)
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
        let pilot = Seen { walks: true, seated: true, pilots: true, on: true, flies: false };
        assert_eq!(does(&mut Controls::default(), &t, pilot), LIGHTS, "at the controls, the headlight's");
        let mut c = Controls::default();
        c.binds.buttons[binds::LIGHTS] = vec![Press::Key(Key::of("KeyL"))];
        assert_eq!(does(&mut c, &t, pilot), TORCH, "the headlight on another key");
        assert_eq!(does(&mut Controls::default(), &t, Seen { pilots: false, ..pilot }), TORCH, "in another seat");
    }
}
