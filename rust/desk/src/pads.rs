//! Game pads, read through gilrs (free, MIT or Apache 2.0: the one crate that reads XInput, DirectInput and the others the same way). Each
//! pad's buttons and sticks laid out as the standard pad of the browsers has them, which play's binds name (`sim::binds`).
use gilrs::{Axis, Button, EventType, Gilrs, MappingSource};

/// The standard pad's buttons: A B X Y, the bumpers, the triggers, Back, Start, the sticks pressed, the cross, the middle one.
pub const BUTTONS: usize = 17;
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
/// The most pads read at once.
pub const MOST: usize = 4;

/// One pad as it is held.
#[derive(Clone, Debug, Default)]
pub struct Held {
    pub id: String,
    pub standard: bool,
    pub axes: [f64; 4],
    pub buttons: [(bool, f64); BUTTONS],
}

/// The pads plugged in. With none to be read (no driver), nothing.
pub struct Pads {
    gilrs: Option<Gilrs>,
    pub list: Vec<Held>,
}
impl Default for Pads {
    fn default() -> Pads {
        Pads { gilrs: Gilrs::new().ok(), list: Vec::with_capacity(MOST) }
    }
}
impl Pads {
    /// What the pads did since the last frame: the buttons just pressed pushed into `pressed` (for the screens), each pad's state kept.
    pub fn read(&mut self, pressed: &mut Vec<usize>) {
        let Some(g) = &mut self.gilrs else {
            return;
        };
        while let Some(e) = g.next_event() {
            if let EventType::ButtonPressed(b, _) = e.event
                && let Some(i) = ORDER.iter().position(|o| *o == b)
            {
                pressed.push(i);
            }
        }
        let mut n = 0;
        for (_, pad) in g.gamepads().take(MOST) {
            if n == self.list.len() {
                self.list.push(Held::default());
            }
            let h = &mut self.list[n];
            if h.id != pad.name() {
                h.id.clear();
                h.id.push_str(pad.name());
            }
            h.standard = pad.mapping_source() != MappingSource::None;
            for (k, (axis, way)) in AXES.iter().enumerate() {
                h.axes[k] = f64::from(pad.value(*axis)) * way;
            }
            for (k, b) in ORDER.iter().enumerate() {
                h.buttons[k] = pad.button_data(*b).map_or((false, 0.0), |d| (d.is_pressed(), f64::from(d.value())));
            }
            n += 1;
        }
        self.list.truncate(n);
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
            s.axes.extend(h.axes.iter().map(|a| *a as f32));
            s.buttons.clear();
            s.buttons.extend(h.buttons.iter().map(|b| b.0));
        }
    }
    /// The first pad's sticks, for the screens.
    pub fn sticks(&self) -> [f32; 4] {
        self.list.first().map_or([0.0; 4], |h| h.axes.map(|a| a as f32))
    }
}
