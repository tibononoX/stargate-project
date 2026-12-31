//! Game controllers, read through gilrs (free, MIT or Apache 2.0) by Windows.Gaming.Input, which sees every one plugged in: pads, sticks,
//! throttles, HOTAS, pedals, whatever their count of buttons (XInput alone saw Xbox pads only). A standard pad's buttons and sticks laid out
//! as the browsers' standard pad has them, which play's binds name (`sim::binds`); any other's as Windows numbers them, bound by its name.
//! They are read on a thread of their own (`aside`, `plugged`), so that no frame waits for a device that is slow to answer.
//! In a page the browser has them, read without gilrs (`paged`, `whole`).
#[cfg(not(target_arch = "wasm32"))]
mod aside;
#[cfg(windows)]
mod live;
#[cfg(target_arch = "wasm32")]
mod paged;
#[cfg(not(target_arch = "wasm32"))]
mod plugged;
pub mod whole;

/// The standard pad's buttons: A B X Y, the bumpers, the triggers, Back, Start, the sticks pressed, the cross, the middle one.
pub const BUTTONS: usize = 17;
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
    /// Another's name, axes and buttons, as they were just read; what is pushed begun anew where it is another device.
    #[cfg(not(target_arch = "wasm32"))]
    fn stands(&mut self, now: &Held) {
        if self.id != now.id {
            *self = Held { id: now.id.clone(), ..Held::default() };
        }
        self.standard = now.standard;
        self.axes.clone_from(&now.axes);
        self.seen.clone_from(&now.seen);
        self.buttons.clone_from(&now.buttons);
    }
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
#[derive(Default)]
pub struct Pads {
    /// Where they are read, from the first time they are asked for: a driven copy that hears none never begins it.
    #[cfg(not(target_arch = "wasm32"))]
    aside: Option<aside::Aside>,
    pub list: Vec<Held>,
    /// A screen had them: a controller's buttons are play's again once all are let go.
    lent: bool,
    /// What was pressed, by which device, when it came here: held a moment at the least.
    #[cfg(not(target_arch = "wasm32"))]
    met: Vec<(String, Met, web_time::Instant)>,
    #[cfg(target_arch = "wasm32")]
    known: Vec<paged::Known>,
}

/// A device's name, once those `taken` are: a second alike, " 2".
fn alike<'a>(name: String, taken: impl Iterator<Item = &'a str>) -> String {
    let next = format!("{name} ");
    let n = taken.filter(|t| *t == name || t.starts_with(&next)).count();
    if n > 0 { format!("{name} {}", n + 1) } else { name }
}

#[cfg(not(target_arch = "wasm32"))]
impl Pads {
    /// Whether the player may pick a device to be read whole: a page's alone; Windows gives each whole.
    pub fn may_ask(&self) -> bool {
        false
    }
    pub fn ask(&self) {}
    /// Their models, for a run's log: as Windows' list has them, or by their maker's numbers; never as a device calls itself, which may be after somebody.
    pub fn models(&self) -> Vec<String> {
        self.aside.as_ref().map(aside::Aside::models).unwrap_or_default()
    }
    /// The devices as they stand this moment, as a frame begins; the buttons pressed since the last one pushed into `pressed` with their device (none,
    /// any standard pad), for the screens. Where they are slow to answer, as they last stood (`Aside::take`).
    pub fn read(&mut self, pressed: &mut Vec<(Option<String>, usize)>) {
        let aside = self.aside.get_or_insert_with(|| aside::Aside::new(plugged::Plugged::default));
        self.met.retain(|m| m.2.elapsed().as_secs_f64() < TAPPED);
        aside.take(&mut self.list, pressed, &mut self.met);
        for h in &mut self.list {
            for (id, m, _) in &self.met {
                if *id == h.id {
                    h.meets(*m);
                }
            }
        }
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

#[cfg(all(test, not(target_arch = "wasm32")))]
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
    /// A button or a hat pressed and let go between two frames is held as play reads it; one held as it is.
    #[test]
    fn a_tap_between_two_frames_is_not_missed() {
        let mut h = Held { axes: vec![0.0; HAT + 2], buttons: vec![(false, 0.0), (true, 0.4)], ..Held::default() };
        [Met::Button(0), Met::Button(1), Met::Button(9), Met::Hat(1, -1.0)].into_iter().for_each(|m| h.meets(m));
        assert_eq!(h.buttons, [(true, 1.0), (true, 0.4)]);
        assert_eq!(h.axes[HAT..], [0.0, -1.0]);
    }
}
