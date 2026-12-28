//! Game controllers, read through gilrs (free, MIT or Apache 2.0) by Windows.Gaming.Input, which sees every one plugged in: pads, sticks,
//! throttles, HOTAS, pedals, whatever their count of buttons (XInput alone saw Xbox pads only). A standard pad's buttons and sticks laid out
//! as the browsers' standard pad has them, which play's binds name (`sim::binds`); any other's as Windows numbers them, bound by its name.
//! In a page the browser has them, read without gilrs (`paged`, `whole`).
#[cfg(not(target_arch = "wasm32"))]
use gilrs::ev::filter::{Filter, axis_dpad_to_button};
#[cfg(not(target_arch = "wasm32"))]
use gilrs::{Axis, Button, EventType, GamepadId, Gilrs, GilrsBuilder, MappingSource};

#[cfg(windows)]
mod live;
#[cfg(target_arch = "wasm32")]
mod paged;
pub mod whole;

/// The standard pad's buttons: A B X Y, the bumpers, the triggers, Back, Start, the sticks pressed, the cross, the middle one.
pub const BUTTONS: usize = 17;
#[cfg(not(target_arch = "wasm32"))]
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
#[cfg(not(target_arch = "wasm32"))]
const AXES: [(Axis, f64); 4] = [(Axis::LeftStickX, 1.0), (Axis::LeftStickY, -1.0), (Axis::RightStickX, 1.0), (Axis::RightStickY, -1.0)];
/// The most devices read at once.
pub const MOST: usize = 8;
/// Where a device's hats come among its axes: each two, across then up and down (`ui::controls::axis_name` names them).
pub const HAT: usize = ui::HAT;

/// One device as it is held. A standard pad's buttons and sticks laid out as the browsers' standard pad; any other's (a stick, a throttle, a
/// HOTAS, pedals) as Windows gives them, every one of them however many there are: its axes, then its hats (from `HAT`), its buttons.
#[derive(Clone, Debug, Default)]
pub struct Held {
    pub id: String,
    pub standard: bool,
    pub axes: Vec<f64>,
    /// Whether each axis has told where it is yet: until then it is taken for none (`sim::binds::heard`), never for half way.
    pub seen: Vec<bool>,
    /// Which ways each axis is pressed, where one is bound as a button.
    pub pushed: sim::binds::Pushed,
    /// Those of them pushed while a screen had it: play's again once let go (a lever left up is not pressed anew each time a map shuts).
    pub spent: sim::binds::Pushed,
    pub buttons: Vec<(bool, f64)>,
}
impl Held {
    /// What is pushed kept from play while a screen has the pads, and after till it is let go.
    fn keeps(&mut self, holding: bool) {
        self.spent = if holding { self.pushed } else { self.spent.of(&self.pushed) };
    }
    /// As play has it.
    fn to_play(&mut self) {
        self.pushed = self.pushed.but(&self.spent);
    }
    /// What was met since the last frame, or a moment ago, and is let go already: held still, or no beat of play would have seen it.
    fn meets(&mut self, m: Met) {
        match m {
            Met::Button(i) => {
                if let Some(b) = self.buttons.get_mut(i).filter(|b| !b.0) {
                    *b = (true, 1.0);
                }
            }
            Met::Hat(i, v) => {
                if let Some(a) = self.axes.get_mut(HAT + i).filter(|a| **a == 0.0) {
                    *a = v;
                }
            }
        }
    }
}
/// Something just pressed: a button, by its place in `Held::buttons`; a hat, by its place from `HAT` on, and where to.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Met {
    Button(usize),
    Hat(usize, f64),
}
/// So long at the least it is held, s: two beats of play, however short the tap and the frame.
const TAPPED: f64 = 1.0 / 60.0;

/// The devices plugged in. With none to be read (no driver), nothing.
#[cfg_attr(target_arch = "wasm32", derive(Default))]
pub struct Pads {
    #[cfg(not(target_arch = "wasm32"))]
    gilrs: Option<Gilrs>,
    pub list: Vec<Held>,
    /// A screen had them: a controller's buttons are play's again once all are let go.
    lent: bool,
    /// Each device's name as play and the binds know it, given once it is plugged in.
    #[cfg(not(target_arch = "wasm32"))]
    named: Vec<(GamepadId, String)>,
    /// What was pressed, by which, when: held a moment at the least.
    #[cfg(not(target_arch = "wasm32"))]
    met: Vec<(GamepadId, Met, web_time::Instant)>,
    /// Those Windows has heard from, asked each frame how they stand; when the others were last asked for.
    #[cfg(windows)]
    live: Vec<(GamepadId, live::Live)>,
    #[cfg(windows)]
    asked: Option<web_time::Instant>,
    #[cfg(target_arch = "wasm32")]
    known: Vec<paged::Known>,
}
#[cfg(not(target_arch = "wasm32"))]
impl Default for Pads {
    fn default() -> Pads {
        Pads {
            // (Without its own filters: a tenth of each axis's way was dead round its middle, a stick's two ways together, under the player's own dead zone, and a move of
            // less than a hundredth was not told: the owner, 2026-12-28, "it feels like there is a deadzone (despite have it set to 0)".)
            gilrs: GilrsBuilder::new().with_default_filters(false).set_update_state(false).build().ok(),
            list: Vec::with_capacity(MOST),
            lent: false,
            named: Vec::new(),
            met: Vec::with_capacity(32),
            #[cfg(windows)]
            live: Vec::new(),
            #[cfg(windows)]
            asked: None,
        }
    }
}

/// A device's name, once those `taken` are: a second alike, " 2".
fn alike<'a>(name: String, taken: impl Iterator<Item = &'a str>) -> String {
    let next = format!("{name} ");
    let n = taken.filter(|t| *t == name || t.starts_with(&next)).count();
    if n > 0 { format!("{name} {}", n + 1) } else { name }
}

/// A device's name: the one Windows keeps for it in its game controllers' list (the name the device gives of itself, "VPC Throttle MT-50CM2"),
/// else Windows' own for it, else its vendor and product numbers; a second alike, " 2".
#[cfg(not(target_arch = "wasm32"))]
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
#[allow(unsafe_code)] // (Windows' registry read through its own call: the one way to it without a crate.)
fn kept_name(vendor: u16, product: u16) -> Option<String> {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let key = wide(&format!(r"System\CurrentControlSet\Control\MediaProperties\PrivateProperties\Joystick\OEM\VID_{vendor:04X}&PID_{product:04X}"));
    let value = wide("OEMName");
    let mut buf = [0u16; 256];
    let mut size = (buf.len() * 2) as u32;
    // SAFETY: every pointer is to a live buffer of the size told; the key and the value end in 0.
    let status = unsafe { RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &raw mut size) };
    if status != 0 {
        return None;
    }
    let n = (size as usize / 2).min(buf.len());
    let name = String::from_utf16_lossy(&buf[..n]).trim_end_matches('\0').trim().to_string();
    (!name.is_empty()).then_some(name)
}
#[cfg(not(any(windows, target_arch = "wasm32")))]
fn kept_name(_: u16, _: u16) -> Option<String> {
    None
}

/// Whether Windows takes a device for a pad laid out as the standard one (an Xbox controller, its uuid none); elsewhere, whether gilrs knows
/// its layout.
#[cfg(not(target_arch = "wasm32"))]
fn standard(p: &gilrs::Gamepad) -> bool {
    if cfg!(windows) { p.uuid() == [0; 16] } else { p.mapping_source() != MappingSource::None }
}

/// A raw element's code as Windows.Gaming.Input gives it to gilrs: its kind (0 a button, 1 an axis, 2 a hat's half) and its number.
#[cfg(not(target_arch = "wasm32"))]
fn raw(code: gilrs::ev::Code) -> (u32, usize) {
    let c = code.into_u32();
    (c >> 16, (c & 0xffff) as usize)
}
#[cfg(not(target_arch = "wasm32"))]
fn put<T: Clone + Default>(v: &mut Vec<T>, i: usize, x: T) {
    if v.len() <= i {
        v.resize(i + 1, T::default());
    }
    v[i] = x;
}

#[cfg(not(target_arch = "wasm32"))]
impl Pads {
    /// Whether the player may pick a device to be read whole: a page's alone; Windows gives each whole.
    pub fn may_ask(&self) -> bool {
        false
    }
    pub fn ask(&self) {}
    /// What the devices did since the last frame: the buttons just pressed pushed into `pressed` with their device (none, any standard pad),
    /// for the screens.
    fn heard(&mut self, pressed: &mut Vec<(Option<String>, usize)>) {
        self.met.retain(|m| m.2.elapsed().as_secs_f64() < TAPPED);
        let Some(g) = &mut self.gilrs else {
            return;
        };
        while let Some(e) = g.next_event().filter_ev(&axis_dpad_to_button, g) {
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
            if let EventType::ButtonPressed(b, code) = e.event {
                if standard(&pad) {
                    if let Some(i) = ORDER.iter().position(|o| *o == b) {
                        pressed.push((None, i));
                        self.met.push((e.id, Met::Button(i), web_time::Instant::now()));
                    }
                } else if let (0, i) = raw(code) {
                    let name = self.named.iter().find(|n| n.0 == e.id).map(|n| n.1.clone());
                    pressed.push((name, i));
                    self.met.push((e.id, Met::Button(i), web_time::Instant::now()));
                }
            } else if let EventType::AxisChanged(_, v, code) = e.event
                && v != 0.0
                && let (2, i) = raw(code)
            {
                self.met.push((e.id, Met::Hat(i, f64::from(v)), web_time::Instant::now()));
            }
        }
    }
    /// The devices as they stand this moment, as a frame begins: what they did since the last heard (`heard`), then each one's axes and buttons.
    pub fn read(&mut self, pressed: &mut Vec<(Option<String>, usize)>) {
        self.heard(pressed);
        let Some(g) = &mut self.gilrs else {
            return;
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
            self.met.iter().filter(|m| m.0 == id).for_each(|m| h.meets(m.1));
            n += 1;
        }
        self.list.truncate(n);
    }
}
impl Pads {
    /// The pads as play has them: none while a screen holds them; what shut it (A, B) not play's too, till a controller's buttons are all let go.
    /// `pushed`: the axes just pressed one way, for the screens.
    pub fn to_play(&mut self, held: &mut Vec<Held>, holding: bool, pushed: &mut Vec<sim::binds::Press>) {
        for h in &mut self.list {
            let device = || (!h.standard).then(|| h.id.as_str().into());
            h.pushed.step(&h.axes, &h.seen, |i, way| pushed.push(sim::binds::Press::Axis(device(), i, way)));
            h.keeps(holding);
        }
        if holding {
            self.lent = true;
            return held.clear();
        }
        held.clone_from(&self.list);
        held.iter_mut().for_each(Held::to_play);
        self.lent &= held.iter().any(|h| h.standard && h.buttons.iter().any(|b| b.0));
        if self.lent {
            held.iter_mut().filter(|h| h.standard).for_each(|h| h.buttons.fill((false, 0.0)));
        }
    }
    /// The pads as the screens show them: kept as they are while nothing moved.
    pub fn shown(&self, into: &mut Vec<ui::PadShown>) {
        into.resize_with(self.list.len(), Default::default);
        for (s, h) in into.iter_mut().zip(&self.list) {
            if s.name != h.id {
                s.name.clone_from(&h.id);
            }
            s.standard = h.standard;
            s.axes.clear();
            s.axes.extend(h.axes.iter().zip(&h.seen).map(|(a, seen)| seen.then_some(*a as f32)));
            s.buttons.clear();
            s.buttons.extend(h.buttons.iter().map(|b| b.0));
        }
    }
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
#[cfg(all(test, windows))]
mod tests {
    use super::*;

    /// A lever left up while a map is open is no press as the map shuts; let down and up again, it is.
    #[test]
    fn a_lever_left_up_under_a_map_is_no_press() {
        let mut h = Held { axes: vec![-1.0], seen: vec![true], ..Held::default() };
        let mut plays = |v: f64, holding: bool| {
            h.axes[0] = v;
            h.pushed.step(&h.axes, &h.seen, |_, _| {});
            h.keeps(holding);
            let mut p = h.clone();
            p.to_play();
            p.pushed.0[0] >> (sim::binds::Way::FromLow as u8) & 1 == 1
        };
        assert_eq!([(-1.0, false), (0.9, false), (0.9, true), (0.9, false), (0.9, false), (-1.0, false), (0.9, false)].map(|(v, h)| plays(v, h)), [false, true, false, false, false, false, true]);
    }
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
    /// A button or a hat pressed and let go between two frames is held as play reads it; one held as it is.
    #[test]
    fn a_tap_between_two_frames_is_not_missed() {
        let mut h = Held { axes: vec![0.0; HAT + 2], buttons: vec![(false, 0.0), (true, 0.4)], ..Held::default() };
        [Met::Button(0), Met::Button(1), Met::Button(9), Met::Hat(1, -1.0)].map(|m| h.meets(m));
        assert_eq!(h.buttons, [(true, 1.0), (true, 0.4)]);
        assert_eq!(h.axes[HAT..], [0.0, -1.0]);
    }
}

/// A device Windows lays out as it is (not a standard pad): its elements by their own numbers. Axes Windows turned into buttons (gilrs takes
/// some for triggers) are axes again, their 0 to 1 back to -1 to 1.
#[cfg(not(target_arch = "wasm32"))]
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
