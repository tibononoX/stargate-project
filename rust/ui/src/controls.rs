//! Every key, button and stick the game reads, in one list (the Controls page): the binds of `sim` (on foot, flying, the jumper's buttons) and the
//! game's own keys beside them; each place a key or a stick is bound to is a `Slot`, read and set the same way, named as the player says it.
use sim::binds::{AxisBind, Binds, DEAD, Key, Looks, Press, Source, TUNING, Tuning, Way};

/// The game's own keys, beside the binds: what uses what one stands by, the next way of seeing, the star map, the address book, his flashlight, a place marked by looking at it, the console.
pub const OWN: [&str; 7] = ["Use", "Change the view", "Star map", "Address book", "Flashlight", "Mark a place", "Console"];
/// The console's among them.
pub const CONSOLE: usize = 6;
/// Their keys at first: today's game's.
pub const OWN_KEYS: [&str; 7] = ["KeyF", "KeyV", "KeyM", "KeyH", "KeyT", "KeyP", "Backquote"];

#[derive(Clone, Debug, PartialEq)]
pub struct Controls {
    pub binds: Binds,
    pub own: [Key; 7],
    /// How fast the mouse turns one's head, beside the game's own (1).
    pub look: f32,
    /// Looking round with the arrows and the sticks, and the mouse's up and down.
    pub looks: Looks,
}
impl Default for Controls {
    fn default() -> Controls {
        Controls { binds: Binds::default(), own: OWN_KEYS.map(Key::of), look: 1.0, looks: Looks::default() }
    }
}

/// A place a key, a button or a stick is bound to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Foot(usize),
    Own(usize),
    /// A pair of keys or buttons on an axis: its bind, the plus one or the minus one.
    AxisKey {
        axis: usize,
        bind: usize,
        plus: bool,
    },
    /// A stick's axis, or the mouse's.
    Axis {
        axis: usize,
        bind: usize,
    },
    Button {
        button: usize,
        index: usize,
    },
}

/// What a slot holds.
#[derive(Clone, Debug, PartialEq)]
pub enum Bound {
    Press(Press),
    Source(Source),
}

pub struct Row {
    pub group: &'static str,
    pub name: &'static str,
    pub slots: Vec<Slot>,
    /// A flight axis's row: which (its binds are added to and taken off).
    pub axis: Option<usize>,
}

/// Their names, today's (`binds.ts` `NAMES`).
pub const FOOT: [&str; 8] = ["Forward", "Back", "Left", "Right", "Sprint (held)", "Walk or run (tapped)", "Jump", "Crouch"];
/// The flight's axes, as the list names them: what the minus way does, then the plus; then the view's (`sim::binds::VIEW`).
pub const AXES: [&str; 8] = ["Forward / back", "Left / right", "Up / down", "Yaw (nose left / right)", "Pitch (nose down / up)", "Roll (left / right)", "Turn the view left / right", "Turn the view down / up"];
/// Each pair's two ways, as they are said: the minus, the plus.
pub const WAYS: [[&str; 2]; 8] = [["Back", "Forward"], ["Left", "Right"], ["Down", "Up"], ["Left", "Right"], ["Down", "Up"], ["Left", "Right"], ["Left", "Right"], ["Down", "Up"]];
pub const BUTTONS: [&str; 29] = [
    "Engine on / off",
    "Hover / flight mode",
    "Throttle reverse",
    "Headlight on / off",
    "Ramp up / down",
    "Leave the seat (held)",
    "Free view (held; tapped, on or off)",
    "The displays (held: choose one)",
    "Up in a display",
    "Down in a display",
    "Left in a display",
    "Right in a display",
    "Do it in a display",
    "Where to go",
    "The jumper",
    "Reference Body",
    "HUD from outside, on / off",
    "Look round the jumper from outside (held; tapped, on or off)",
    "Marks on the land: all, landing alone, none",
    "Go back from a display",
    "Tab to the left (displays, menus)",
    "Tab to the right (displays, menus)",
    "Keeps off the ground, on / off",
    "Reference Body: nearer",
    "Reference Body: farther",
    "Precision mode, on / off",
    "Night vision, on / off",
    "Landing gear in / out",
    "Select what's ahead",
];

/// Those of the ship itself, that are told with its first ones.
pub const IN_FLIGHT: [usize; 5] = [sim::binds::AHEAD, sim::binds::GEAR, sim::binds::ORBIT, sim::binds::AVOIDS, sim::binds::PRECISION];

/// The rows of the list, in the order it shows them.
pub fn rows(c: &Controls) -> Vec<Row> {
    let mut rows: Vec<Row> = OWN.iter().enumerate().map(|(i, name)| Row { group: "Anywhere", name, slots: vec![Slot::Own(i)], axis: None }).collect();
    rows.extend(FOOT.iter().enumerate().map(|(i, name)| Row { group: "On foot", name, slots: vec![Slot::Foot(i)], axis: None }));
    for (axis, name) in AXES.iter().enumerate() {
        let slots = c.binds.axes[axis]
            .iter()
            .enumerate()
            .flat_map(|(bind, b)| match b {
                AxisBind::Keys(..) => vec![Slot::AxisKey { axis, bind, plus: false }, Slot::AxisKey { axis, bind, plus: true }],
                AxisBind::Axis(..) => vec![Slot::Axis { axis, bind }],
            })
            .collect();
        rows.push(Row { group: if axis < sim::binds::VIEW { "Flying the jumper" } else { "Camera" }, name, slots, axis: Some(axis) });
    }
    // (Reverse only once a throttle has its full range, as today's.)
    let full = c.binds.axes[0].iter().any(|b| matches!(b, AxisBind::Axis(_, t) if t.full));
    let order = (0..sim::binds::DISPLAYS).chain(IN_FLIGHT).chain(sim::binds::DISPLAYS..sim::binds::ORBIT).chain([sim::binds::ZOOM_IN, sim::binds::ZOOM_OUT, sim::binds::DISPLAY_BACK, sim::binds::TAB_LEFT, sim::binds::TAB_RIGHT, sim::binds::ON_LAND, sim::binds::NIGHT_VISION]);
    for (button, name) in order.map(|b| (b, BUTTONS[b])).filter(|(b, _)| *b != sim::binds::REVERSE || full) {
        let n = c.binds.buttons[button].len().max(1);
        let group = if button < sim::binds::DISPLAYS || IN_FLIGHT.contains(&button) { "In the jumper" } else { "The jumper's displays" };
        rows.push(Row { group, name, slots: (0..n + 1).map(|index| Slot::Button { button, index }).collect(), axis: None });
    }
    rows
}

fn foot_key(c: &mut Controls, i: usize) -> Option<&mut Key> {
    let f = &mut c.binds.foot;
    [&mut f.forward, &mut f.back, &mut f.left, &mut f.right, &mut f.sprint, &mut f.walk, &mut f.jump, &mut f.crouch].into_iter().nth(i)
}

/// What a slot holds (none: nothing yet).
pub fn get(c: &Controls, s: Slot) -> Option<Bound> {
    match s {
        Slot::Foot(i) => {
            let f = &c.binds.foot;
            [f.forward, f.back, f.left, f.right, f.sprint, f.walk, f.jump, f.crouch].get(i).map(|k| Bound::Press(Press::Key(*k)))
        }
        Slot::Own(i) => c.own.get(i).map(|k| Bound::Press(Press::Key(*k))),
        Slot::AxisKey { axis, bind, plus } => match c.binds.axes.get(axis)?.get(bind)? {
            AxisBind::Keys(minus, p) => if plus { p } else { minus }.clone().map(Bound::Press),
            AxisBind::Axis(..) => None,
        },
        Slot::Axis { axis, bind } => match c.binds.axes.get(axis)?.get(bind)? {
            AxisBind::Axis(source, _) => Some(Bound::Source(source.clone())),
            AxisBind::Keys(..) => None,
        },
        Slot::Button { button, index } => c.binds.buttons.get(button)?.get(index).cloned().map(Bound::Press),
    }
}

/// Puts `b` in the slot, or empties it (none). What cannot go there (a stick for a key, a button where a key alone is read) is left out.
pub fn set(c: &mut Controls, s: Slot, b: Option<Bound>) {
    match (s, b) {
        (Slot::Foot(i), Some(Bound::Press(Press::Key(k)))) => {
            if let Some(f) = foot_key(c, i) {
                *f = k;
            }
        }
        (Slot::Own(i), Some(Bound::Press(Press::Key(k)))) => {
            if let Some(o) = c.own.get_mut(i) {
                *o = k;
            }
        }
        (Slot::AxisKey { axis, bind, plus }, b) => {
            if let Some(AxisBind::Keys(minus, p)) = c.binds.axes.get_mut(axis).and_then(|a| a.get_mut(bind)) {
                let press = match b {
                    Some(Bound::Press(p)) => Some(p),
                    None => None,
                    Some(Bound::Source(_)) => return,
                };
                *(if plus { p } else { minus }) = press;
            }
        }
        (Slot::Axis { axis, bind }, Some(Bound::Source(source))) => {
            let Some(list) = c.binds.axes.get_mut(axis) else { return };
            if bind == list.len() {
                let dead = match &source {
                    Source::Axis(Some(_), _) => DEAD[0],
                    Source::Axis(None, _) => DEAD[1],
                    Source::MouseX | Source::MouseY => DEAD[2],
                };
                // (A stick pushed on goes to -: up for the view at first, as a controller's; a hat's up is +.)
                let invert = axis == sim::binds::VIEW + 1 && matches!(source, Source::Axis(_, i) if i < crate::HAT);
                list.push(AxisBind::Axis(source, Tuning { dead, invert, ..TUNING }));
            } else if let Some(AxisBind::Axis(s, _)) = list.get_mut(bind) {
                *s = source;
            }
        }
        (Slot::Button { button, index }, b) => {
            let Some(list) = c.binds.buttons.get_mut(button) else { return };
            match b {
                Some(Bound::Press(p)) if index < list.len() => list[index] = p,
                Some(Bound::Press(p)) => list.push(p),
                None if index < list.len() => drop(list.remove(index)),
                _ => {}
            }
        }
        _ => {}
    }
}

/// The places told so: the others' names are the same on every keyboard.
pub const CAPPED: [&str; 37] = [
    "KeyA", "KeyB", "KeyC", "KeyD", "KeyE", "KeyF", "KeyG", "KeyH", "KeyI", "KeyJ", "KeyK", "KeyL", "KeyM", "KeyN", "KeyO", "KeyP", "KeyQ", "KeyR", "KeyS", "KeyT", "KeyU", "KeyV", "KeyW",
    "KeyX", "KeyY", "KeyZ", "Comma", "Period", "Semicolon", "Quote", "Slash", "Backslash", "BracketLeft", "BracketRight", "Minus", "Equal", "Backquote",
];
/// What is written on the letters' and the signs' keys of the player's own keyboard, by the keys' places: told by the window; none told, an American one's.
#[derive(Clone, Debug, Default)]
pub struct Caps(pub Vec<(&'static str, char)>);

/// A key's name as it is written on it: `KeyW` W (Z on a French keyboard), `ShiftLeft` Left Shift.
pub fn key_name(k: &Key, caps: &Caps) -> String {
    let code = k.code();
    if let Some((_, c)) = caps.0.iter().find(|(at, _)| *at == code) {
        return c.to_uppercase().collect();
    }
    if let Some(l) = code.strip_prefix("Key").or(code.strip_prefix("Digit")) {
        return l.into();
    }
    for (side, word) in [("Left", "Left "), ("Right", "Right ")] {
        if let Some(what) = code.strip_suffix(side) {
            let what = match what {
                "Control" => "Ctrl",
                "Meta" => "Windows",
                w => w,
            };
            return format!("{word}{what}");
        }
    }
    match code {
        "Comma" => ",".into(),
        "Period" => ".".into(),
        "ArrowUp" => "Up Arrow".into(),
        "ArrowDown" => "Down Arrow".into(),
        "PageUp" => "Page Up".into(),
        "PageDown" => "Page Down".into(),
        "NumpadAdd" => "Pad +".into(),
        "NumpadSubtract" => "Pad −".into(),
        "Escape" => "Esc".into(),
        c if c.starts_with("Numpad") => format!("Pad {}", &c[6..]),
        c => c.into(),
    }
}

/// A controller's buttons, as laid out on the standard one (an Xbox controller).
pub const PAD_BUTTONS: [&str; 17] =
    ["A", "B", "X", "Y", "LB", "RB", "LT", "RT", "View", "Menu", "Left stick in", "Right stick in", "D-pad up", "D-pad down", "D-pad left", "D-pad right", "Guide"];
pub const PAD_AXES: [&str; 4] = ["Left stick across", "Left stick up and down", "Right stick across", "Right stick up and down"];

/// A device's axes as Windows numbers them, which most sticks and throttles follow (DirectInput's: X, Y, Z, their turns, a slider, a dial).
const RAW_AXES: [&str; 8] = ["X", "Y", "Z", "Rx", "Ry", "Rz", "Slider", "Dial"];

/// An axis's name: a standard pad's by the standard one; any other device's by its number, its usual part, a hat's by its number and way.
pub fn axis_name(standard: bool, i: usize) -> String {
    if standard {
        return PAD_AXES.get(i).map_or_else(|| format!("Axis {}", i + 1), |n| (*n).into());
    }
    if i >= crate::HAT {
        let k = i - crate::HAT;
        return format!("Hat {} {}", k / 2 + 1, if k.is_multiple_of(2) { "across" } else { "up and down" });
    }
    RAW_AXES.get(i).map_or_else(|| format!("Axis {}", i + 1), |n| format!("Axis {} ({n})", i + 1))
}
/// A button's name: a standard pad's by the standard one; any other device's by its number.
pub fn button_name(standard: bool, i: usize) -> String {
    match PAD_BUTTONS.get(i) {
        Some(n) if standard => (*n).into(),
        _ => format!("Button {}", i + 1),
    }
}

/// An axis pressed one way, by its name: a stick's or a hat's by where it is pushed; one off its end by the axis's own.
pub fn way_name(standard: bool, i: usize, way: Way) -> String {
    let up = way == Way::Up;
    let told = |across: bool, high: bool| match (across, high) {
        (true, true) => "right",
        (true, false) => "left",
        (false, true) => "up",
        (false, false) => "down",
    };
    match way {
        Way::FromLow | Way::FromHigh => axis_name(standard, i),
        // (A standard controller's sticks go up to -, a hat's to +.)
        _ if standard && i < 4 => format!("{} stick {}", ["Left", "Right"][i / 2], told(i.is_multiple_of(2), up == i.is_multiple_of(2))),
        _ if !standard && i >= crate::HAT => format!("Hat {} {}", (i - crate::HAT) / 2 + 1, told((i - crate::HAT).is_multiple_of(2), up)),
        _ => format!("{} {}", axis_name(standard, i), if up { "+" } else { "-" }),
    }
}

pub fn bound_name(b: &Bound, caps: &Caps) -> String {
    let device = |d: &Option<std::sync::Arc<str>>| d.as_ref().map_or(String::new(), |n| format!("{n}: "));
    match b {
        Bound::Press(Press::Key(k)) => key_name(k, caps),
        Bound::Press(Press::Button(d, i)) => format!("{}{}", device(d), button_name(d.is_none(), *i)),
        Bound::Press(Press::Axis(d, i, way)) => format!("{}{}", device(d), way_name(d.is_none(), *i, *way)),
        Bound::Source(Source::MouseX) => "Mouse across".into(),
        Bound::Source(Source::MouseY) => "Mouse up and down".into(),
        Bound::Source(Source::Axis(d, i)) => format!("{}{}", device(d), axis_name(d.is_none(), *i)),
    }
}

/// Whether a slot takes a stick (else a key or a button).
pub fn takes_axis(s: Slot) -> bool {
    matches!(s, Slot::Axis { .. })
}
/// Whether a slot takes a key alone (on foot, the game's own).
pub fn keys_alone(s: Slot) -> bool {
    matches!(s, Slot::Foot(_) | Slot::Own(_))
}

/// A pair of keys or buttons added to an axis, none yet: gives the slot of its minus one, to be pressed.
pub fn add_keys(c: &mut Controls, axis: usize) -> Option<Slot> {
    let list = c.binds.axes.get_mut(axis)?;
    list.push(AxisBind::Keys(None, None));
    Some(Slot::AxisKey { axis, bind: list.len() - 1, plus: false })
}
/// The slot a stick added to an axis takes (past its last bind): what is moved there is added, tuned as its kind is at first.
pub fn new_axis(c: &Controls, axis: usize) -> Slot {
    Slot::Axis { axis, bind: c.binds.axes.get(axis).map_or(0, Vec::len) }
}
/// An axis's bind taken off.
pub fn drop_bind(c: &mut Controls, axis: usize, bind: usize) {
    if let Some(list) = c.binds.axes.get_mut(axis)
        && bind < list.len()
    {
        list.remove(bind);
    }
}
/// The tuning of an axis's stick (none: a pair of keys there).
pub fn tuning(c: &mut Controls, axis: usize, bind: usize) -> Option<&mut Tuning> {
    match c.binds.axes.get_mut(axis)?.get_mut(bind)? {
        AxisBind::Axis(_, t) => Some(t),
        AxisBind::Keys(..) => None,
    }
}
