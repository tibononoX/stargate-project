//! The devices plugged in, asked by the thread that reads them (`aside.rs`): gilrs for what is pressed and plugged in, Windows itself for how each axis stands
//! (`live.rs`).
use gilrs::ev::filter::{Filter, axis_dpad_to_button};
use gilrs::{Axis, Button, EventType, GamepadId, Gilrs, GilrsBuilder, MappingSource};

use super::aside::{Reads, Told};
#[cfg(windows)]
use super::live;
use super::{BUTTONS, HAT, Held, MOST, Met, alike};

const ORDER: [Button; BUTTONS] = [
    Button::South,
    Button::East,
    Button::West,
    Button::North,
    Button::LeftTrigger,
    Button::RightTrigger,
    Button::LeftTrigger2,
    Button::RightTrigger2,
    Button::Select,
    Button::Start,
    Button::LeftThumb,
    Button::RightThumb,
    Button::DPadUp,
    Button::DPadDown,
    Button::DPadLeft,
    Button::DPadRight,
    Button::Mode,
];
/// Its sticks: the left across and down, the right across and down (down is +, as in the browsers).
const AXES: [(Axis, f64); 4] = [(Axis::LeftStickX, 1.0), (Axis::LeftStickY, -1.0), (Axis::RightStickX, 1.0), (Axis::RightStickY, -1.0)];
/// The most things told that are heard before the sticks are read again.
const MANY: usize = 64;

/// With none to be read (no driver), nothing.
pub struct Plugged {
    gilrs: Option<Gilrs>,
    list: Vec<Held>,
    /// Each device's name as play and the binds know it, given once it is plugged in.
    named: Vec<(GamepadId, String)>,
    /// What was pressed since it was last told, and by which.
    pressed: Vec<(Option<String>, usize)>,
    met: Vec<(String, Met)>,
    /// Their models, and whose they are.
    models: Vec<String>,
    modelled: Vec<GamepadId>,
    /// Those Windows has heard from, asked each time how they stand; when the others were last asked for.
    #[cfg(windows)]
    live: Vec<(GamepadId, live::Live)>,
    #[cfg(windows)]
    asked: Option<web_time::Instant>,
}
impl Default for Plugged {
    fn default() -> Plugged {
        Plugged {
            // (Without its own filters: a tenth of each axis's way was dead round its middle, a stick's two ways together, under the player's own dead zone, and a move of
            // less than a hundredth was not told: the owner, 2026-12-28, "it feels like there is a deadzone (despite have it set to 0)".)
            gilrs: GilrsBuilder::new().with_default_filters(false).set_update_state(false).build().ok(),
            list: Vec::with_capacity(MOST),
            named: Vec::new(),
            pressed: Vec::new(),
            met: Vec::with_capacity(32),
            models: Vec::new(),
            modelled: Vec::new(),
            #[cfg(windows)]
            live: Vec::new(),
            #[cfg(windows)]
            asked: None,
        }
    }
}
impl Plugged {
    /// What the devices did since the last read: the buttons just pressed kept with their device (none, any standard pad), for the screens. Whether
    /// more is left: each thing told asks the device its name, dear under Proton (ticket 296), and the sticks are not to wait for all of it.
    fn heard(&mut self) -> bool {
        let Some(g) = &mut self.gilrs else {
            return false;
        };
        for _ in 0..MANY {
            let Some(e) = g.next_event().filter_ev(&axis_dpad_to_button, g) else { return false };
            if e.is_dropped() {
                continue;
            }
            g.update(&e);
            // (Plugged in again it is another to Windows.)
            #[cfg(windows)]
            if matches!(e.event, EventType::Connected | EventType::Disconnected) {
                self.live.retain(|l| l.0 != e.id);
            }
            // (One met this moment may tell of itself before gilrs has written it down, as the game starts above all: `gamepad` ends the game then. Its next events count.)
            let Some(pad) = g.connected_gamepad(e.id) else { continue };
            if !self.named.iter().any(|n| n.0 == e.id) {
                let name = name_of(&pad, &self.named);
                self.named.push((e.id, name));
            }
            let name = || self.named.iter().find(|n| n.0 == e.id).map(|n| n.1.clone()).unwrap_or_default();
            if let EventType::ButtonPressed(b, code) = e.event {
                if standard(&pad) {
                    if let Some(i) = ORDER.iter().position(|o| *o == b) {
                        self.pressed.push((None, i));
                        self.met.push((name(), Met::Button(i)));
                    }
                } else if let (0, i) = raw(code) {
                    self.pressed.push((Some(name()), i));
                    self.met.push((name(), Met::Button(i)));
                }
            } else if let EventType::AxisChanged(_, v, code) = e.event
                && v != 0.0
                && let (2, i) = raw(code)
            {
                self.met.push((name(), Met::Hat(i, f64::from(v))));
            }
        }
        true
    }
}
impl Reads for Plugged {
    /// The devices as they stand this moment: what they did since the last heard (`heard`), then each one's axes and buttons.
    fn read(&mut self) -> bool {
        let left = self.heard();
        let Some(g) = &mut self.gilrs else {
            return false;
        };
        // (Windows has a device's first reading some tenths of a second after it is met: asked again now and then until it has.)
        #[cfg(windows)]
        let asks = self.asked.is_none_or(|t| t.elapsed().as_millis() > 250);
        #[cfg(windows)]
        if asks {
            self.asked = Some(web_time::Instant::now());
        }
        let mut n = 0;
        for (id, pad) in g.gamepads().take(MOST) {
            if !self.named.iter().any(|n| n.0 == id) {
                let name = name_of(&pad, &self.named);
                self.named.push((id, name));
            }
            if n == self.list.len() {
                self.list.push(Held::default());
            }
            let h = &mut self.list[n];
            let name = &self.named.iter().find(|m| m.0 == id).expect("named").1;
            if h.id != *name {
                *h = Held { id: name.clone(), ..Held::default() };
            }
            h.standard = standard(&pad);
            #[cfg(windows)]
            if asks && !self.live.iter().any(|l| l.0 == id) {
                let numbers = |p: &gilrs::Gamepad| (p.vendor_id().unwrap_or(0), p.product_id().unwrap_or(0));
                let (v, d) = numbers(&pad);
                let nth = g.gamepads().take_while(|p| p.0 != id).filter(|p| numbers(&p.1) == (v, d)).count();
                self.live.extend(live::Live::of(v, d, nth, turned(&pad)).map(|l| (id, l)));
            }
            #[cfg(windows)]
            let live = self.live.iter_mut().find(|l| l.0 == id).map(|l| &mut l.1);
            if h.standard {
                h.axes.resize(AXES.len(), 0.0);
                h.seen.resize(AXES.len(), true);
                h.buttons.resize(BUTTONS, (false, 0.0));
                for (k, (axis, way)) in AXES.iter().enumerate() {
                    h.axes[k] = f64::from(pad.value(*axis)) * way;
                }
                for (k, b) in ORDER.iter().enumerate() {
                    h.buttons[k] = pad.button_data(*b).map_or((false, 0.0), |d| (d.is_pressed(), f64::from(d.value())));
                }
                #[cfg(windows)]
                if let Some([x, y, z, w, left, right]) = live.and_then(|l| l.sticks()) {
                    h.axes.copy_from_slice(&[x, -y, z, -w]);
                    (h.buttons[6].1, h.buttons[7].1) = (left, right);
                }
            } else {
                read_raw(h, pad.state());
                #[cfg(windows)]
                if let Some(l) = live {
                    // (Unplugged this moment: as it was.)
                    let turned = core::mem::take(&mut l.turned);
                    if let Some(axes) = l.axes() {
                        stand(h, axes, &turned);
                    }
                    l.turned = turned;
                }
            }
            n += 1;
        }
        self.list.truncate(n);
        let ids = || g.gamepads().take(MOST).map(|(id, _)| id);
        if !ids().eq(self.modelled.iter().copied()) {
            self.modelled = ids().collect();
            self.models = g.gamepads().take(MOST).map(|(_, p)| model_of(&p)).collect();
        }
        left
    }
    fn tells(&mut self, told: &mut Told) {
        told.list.truncate(self.list.len());
        told.list.resize_with(self.list.len(), Held::default);
        told.list.iter_mut().zip(&self.list).for_each(|(to, h)| to.stands(h));
        told.pressed.append(&mut self.pressed);
        told.met.append(&mut self.met);
        if told.models != self.models {
            told.models.clone_from(&self.models);
        }
    }
}

/// A device's model: as Windows' list has it, or by its maker's numbers.
fn model_of(p: &gilrs::Gamepad) -> String {
    let (v, d) = (p.vendor_id().unwrap_or(0), p.product_id().unwrap_or(0));
    kept_name(v, d).unwrap_or_else(|| format!("{v:04X}:{d:04X}"))
}
/// A device's name: the one Windows keeps for it in its game controllers' list (the name the device gives of itself, "VPC Throttle MT-50CM2"),
/// else Windows' own for it, else its vendor and product numbers; a second alike, " 2".
fn name_of(p: &gilrs::Gamepad, taken: &[(GamepadId, String)]) -> String {
    let (v, d) = (p.vendor_id().unwrap_or(0), p.product_id().unwrap_or(0));
    let own = p.name();
    let generic = own.is_empty() || own.eq_ignore_ascii_case("HID-compliant game controller") || own == "unknown";
    let name = match kept_name(v, d) {
        Some(n) => n,
        None if !generic => own.to_string(),
        None => format!("Game controller {v:04X}:{d:04X}"),
    };
    alike(name, taken.iter().map(|(_, n)| n.as_str()))
}

/// The name Windows keeps for a device in its game controllers' list (DirectInput's: `OEMName` under its vendor and product numbers).
#[cfg(windows)]
fn kept_name(vendor: u16, product: u16) -> Option<String> {
    let key = format!(r"System\CurrentControlSet\Control\MediaProperties\PrivateProperties\Joystick\OEM\VID_{vendor:04X}&PID_{product:04X}");
    crate::computer::registered(crate::computer::HKEY_CURRENT_USER, &key, "OEMName")
}
#[cfg(not(windows))]
fn kept_name(_: u16, _: u16) -> Option<String> {
    None
}

/// Whether Windows takes a device for a pad laid out as the standard one (an Xbox controller, its uuid none); elsewhere, whether gilrs knows
/// its layout.
fn standard(p: &gilrs::Gamepad) -> bool {
    if cfg!(windows) { p.uuid() == [0; 16] } else { p.mapping_source() != MappingSource::None }
}

/// A raw element's code as Windows.Gaming.Input gives it to gilrs: its kind (0 a button, 1 an axis, 2 a hat's half) and its number.
fn raw(code: gilrs::ev::Code) -> (u32, usize) {
    let c = code.into_u32();
    (c >> 16, (c & 0xffff) as usize)
}
fn put<T: Clone + Default>(v: &mut Vec<T>, i: usize, x: T) {
    if v.len() <= i {
        v.resize(i + 1, T::default());
    }
    v[i] = x;
}

/// The axes gilrs turns over: those it takes for a stick's up and down.
#[cfg(windows)]
fn turned(p: &gilrs::Gamepad) -> Vec<usize> {
    let of = |a| p.axis_code(a).map(raw).filter(|c| c.0 == 1).map(|c| c.1);
    [Axis::LeftStickY, Axis::RightStickY].into_iter().filter_map(of).collect()
}
/// A device's axes as they stand (0 to 1, as Windows has them), turned as gilrs turns them.
#[cfg(windows)]
fn stand(h: &mut Held, axes: &[f64], turned: &[usize]) {
    for (i, a) in axes.iter().enumerate() {
        put(&mut h.axes, i, (a * 2.0 - 1.0) * if turned.contains(&i) { -1.0 } else { 1.0 });
        put(&mut h.seen, i, true);
    }
    let n = h.axes.len();
    h.seen.resize(n, false);
}
/// A device Windows lays out as it is (not a standard pad): its elements by their own numbers. Axes Windows turned into buttons (gilrs takes
/// some for triggers) are axes again, their 0 to 1 back to -1 to 1.
fn read_raw(h: &mut Held, state: &gilrs::ev::state::GamepadState) {
    for (code, d) in state.axes() {
        let at = match raw(code) {
            (1, i) => i,
            (2, i) => HAT + i,
            _ => continue,
        };
        put(&mut h.axes, at, f64::from(d.value()));
        put(&mut h.seen, at, true);
    }
    for (code, d) in state.buttons() {
        match raw(code) {
            (0, i) => put(&mut h.buttons, i, (d.is_pressed(), f64::from(d.value()))),
            (1, i) => {
                put(&mut h.axes, i, f64::from(d.value()) * 2.0 - 1.0);
                put(&mut h.seen, i, true);
            }
            (2, i) => {
                put(&mut h.axes, HAT + i, f64::from(d.value()) * 2.0 - 1.0);
                put(&mut h.seen, HAT + i, true);
            }
            _ => {}
        }
    }
    let n = h.axes.len();
    h.seen.resize(n, false);
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    /// (The owner's throttle: two of its levers rest at their end, which is where a device not heard from yet has them, so gilrs never told of them.)
    #[test]
    fn a_lever_stands_where_windows_has_it_before_it_moves() {
        let mut h = Held { axes: vec![0.25, 0.0], seen: vec![true, false], ..Held::default() };
        stand(&mut h, &[0.5, 1.0, 0.501, 0.0, 0.0, 1.0], &[1, 5]);
        assert!((h.axes[2] - 0.002).abs() < 1e-12, "the least push told as it is");
        h.axes[2] = 0.0;
        assert_eq!(h.axes, [0.0, -1.0, 0.0, -1.0, -1.0, -1.0], "each where it stands now, whatever gilrs told of it before");
        assert!(h.seen.iter().all(|s| *s) && h.seen.len() == 6);
    }
}
