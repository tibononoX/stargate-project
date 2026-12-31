//! The input over the editor's view (docs/ascended-editor-plan/02-the-program.md §5.5): the keys while it has them, the pointer and the
//! buttons over its rectangle, the mouse caught while the right button is held (and on foot by a click, freed by Esc); the DHD's hand and the
//! address book take them as in the game. A view whose loading screen is up hears nothing (the owner, 2026-12-23: "make sure the game cannot be
//! interacted with WHILE loading"): all of it comes through `Views`' doors below; the editor's own tabs, menus and window are not the view's.
use egui::{Event, Modifiers};
use winit::keyboard::KeyCode;

use crate::view::View;
use crate::views::Views;

pub(crate) type Key<'a> = (KeyCode, (bool, bool), Option<&'a str>);

impl Views {
    /// Whether what is shown, or the world's view behind it, waits for its world: its loading screen up, nothing taken for it.
    pub fn waits(&self) -> bool {
        self.loading().is_some() || self.seen().flown.loading().is_some()
    }
    /// The view shown, if it hears what is asked of it: not while it waits for its world, nor while the wormhole is what its picture shows.
    pub fn hears(&mut self) -> Option<&mut View> {
        if self.waits() || self.shown == crate::views::Shown::Wormhole { None } else { Some(self.shown()) }
    }
    /// Each frame: what was held as a loading screen came up let go of, its release unheard.
    pub fn hushed(&mut self) {
        if self.waits() {
            self.each().for_each(View::let_go);
        }
    }
    /// The pointer over the window: whether the view shown has it.
    pub fn pointed(&mut self, at: Option<[f64; 2]>) -> bool {
        self.hears().is_some_and(|v| v.pointed(at))
    }
    /// A mouse button (`left`, the right, or another: none), the pointer at `at`: the view's over it; the left pressed out of it, the keys are the
    /// column's.
    pub fn clicked(&mut self, at: Option<[f64; 2]>, left: Option<bool>, down: bool) {
        let over = self.pointed(at);
        if let (true, Some(left), Some(v)) = (over || !down, left, self.hears()) {
            return v.clicked(left, down);
        }
        let v = self.shown();
        if left == Some(true) && down && !v.over(at) {
            v.keyed = false;
            v.let_go();
        }
    }
    /// The wheel turned, lines; false: not over a view that hears it, egui's.
    pub fn wheel(&mut self, at: Option<[f64; 2]>, lines: f32) -> bool {
        let over = self.pointed(at);
        if let (true, Some(v)) = (over, self.hears()) {
            v.wheel(lines);
        }
        over
    }
    /// A key down or up, to the view shown while it has the keys; false: they are egui's (and while no world's view is shown: the one behind it, that had
    /// them last, hears none).
    pub fn key(&mut self, key: KeyCode, (down, repeat): (bool, bool), text: Option<&str>) -> bool {
        if !self.seen().keyed || self.apart() {
            return false;
        }
        if let Some(v) = self.hears().filter(|_| !repeat || !down) {
            v.key(key, down, text);
        }
        true
    }
}

/// A key as Windows gives it, down or up, held on (`repeat`) or not, what it types: the view's while it has the keys and no field types (`wants_keys`),
/// else egui's.
pub(crate) fn keyed(views: Option<&mut Views>, (events, modifiers): (&mut Vec<Event>, Modifiers), wants_keys: bool, (code, (down, repeat), text): Key<'_>) {
    if !wants_keys && views.is_some_and(|vs| vs.key(code, (down, repeat), text)) {
        return;
    }
    if let Some(key) = ui::input::key_of(&format!("{code:?}")) {
        events.push(Event::Key { key, physical_key: Some(key), pressed: down, repeat, modifiers });
    }
    if let Some(text) = text.filter(|t| down && !modifiers.ctrl && t.chars().all(|c| !c.is_control())) {
        events.push(Event::Text(text.to_string()));
    }
}

impl View {
    /// Whether the address book is open: the keys are its own then.
    pub(crate) fn booked(&self) -> bool {
        self.flown.gated.as_ref().is_some_and(|g| g.hand.book() != sim::dhd_use::Book::Shut)
    }
    /// Whether the DHD has the mouse, used by hand.
    pub(crate) fn handed(&self) -> bool {
        self.flown.gated.as_ref().is_some_and(|g| g.hand.frees_mouse())
    }

    /// A key, down or up, while the view has the keys.
    pub fn key(&mut self, key: KeyCode, down: bool, text: Option<&str>) {
        if let Some(o) = &mut self.orbit {
            if !o.key(key, down) && down {
                match key {
                    KeyCode::PageUp => self.flown.later(1.0),
                    KeyCode::PageDown => self.flown.later(-1.0),
                    _ => {}
                }
            }
            return;
        }
        if self.booked() {
            if let Some(k) = desk::controls::named(key) {
                self.screened.input.keys.push((k, down));
            }
            if let (true, Some(t)) = (down, text) {
                self.screened.input.text.extend(t.chars().filter(|c| !c.is_control()));
            }
            return;
        }
        if !down {
            self.fly.held.remove(&key);
            return;
        }
        if key == KeyCode::Escape {
            self.caught = false;
            return;
        }
        if self.fly.held.insert(key) {
            match key {
                KeyCode::F6 => {
                    self.flown.walk();
                    self.caught = false;
                }
                KeyCode::KeyC => self.flown.next_camera(),
                KeyCode::PageUp => self.flown.later(1.0),
                KeyCode::PageDown => self.flown.later(-1.0),
                _ => {}
            }
            self.screened.book_key(key, Some(&mut self.flown));
        }
    }

    /// The pointer over the view (none elsewhere, nor over its seed's corner), with its rectangle.
    fn inside(&self, at: Option<[f64; 2]>) -> Option<([f64; 2], [u32; 4])> {
        let within = |[x, y]: [f64; 2], [l, t, w, h]: [u32; 4]| x >= f64::from(l) && y >= f64::from(t) && x < f64::from(l + w) && y < f64::from(t + h);
        at.zip(self.rect).filter(|(p, r)| within(*p, *r) && self.corner.is_none_or(|c| !within(*p, c)))
    }
    pub fn over(&self, at: Option<[f64; 2]>) -> bool {
        self.inside(at).is_some()
    }
    /// The pointer over the window, px from its top left; none, out of it. Gives whether it is over the view.
    pub fn pointed(&mut self, at: Option<[f64; 2]>) -> bool {
        self.pointer = self.inside(at).map(|([x, y], [l, t, ..])| [(x - f64::from(l)) as f32, (y - f64::from(t)) as f32]);
        if let (Some([x, y]), Some([.., w, h])) = (self.pointer, self.rect)
            && let Some(g) = self.flown.gated.as_mut()
        {
            g.hand.pointer.at = Some([f64::from(x) / f64::from(w.max(1)), f64::from(y) / f64::from(h.max(1))]);
        }
        self.pointer.is_some()
    }

    /// A mouse button over the view (`left`, else the right), pressed or let go.
    pub fn clicked(&mut self, left: bool, down: bool) {
        if let Some(o) = &mut self.orbit {
            if left {
                o.turning = down;
            } else {
                o.panning = down;
            }
            self.keyed |= down;
            return;
        }
        self.screened.input.clicks.push((usize::from(!left), down));
        if !left {
            self.looking = down;
            return;
        }
        if !down {
            return;
        }
        self.keyed = true;
        if self.handed() {
            if let Some(g) = self.flown.gated.as_mut() {
                g.hand.pointer.clicks += 1;
            }
        } else if self.flown.walks || self.flown.seated {
            self.caught = true;
        }
    }

    /// The wheel turned over the view, lines.
    pub fn wheel(&mut self, lines: f32) {
        if let Some(o) = &mut self.orbit {
            o.wheel(lines);
        } else if self.booked() {
            self.screened.input.wheel += lines;
        } else if !self.flown.camera_wheel(f64::from(lines)) {
            self.fly.faster(lines);
        }
    }

    /// The mouse moved, px, as the device tells it.
    pub fn moved(&mut self, x: f64, y: f64) {
        if let Some(o) = self.orbit.as_mut().filter(|o| o.turning || o.panning) {
            if o.turning {
                o.turn([x, y]);
            } else {
                o.pan([x, y]);
            }
            return;
        }
        self.screened.input.moved = [self.screened.input.moved[0] + x, self.screened.input.moved[1] + y];
        if self.flown.seated || self.fly.looking {
            self.held.mouse = [self.held.mouse[0] + x, self.held.mouse[1] + y];
        }
    }

    /// Whether the mouse is to be caught (hidden and held) now: the right button held, or caught on foot, and not while the DHD or the book has it.
    pub fn catches(&mut self) -> bool {
        if let Some(o) = &self.orbit {
            return o.turning || o.panning;
        }
        let on = (self.looking || self.caught) && !self.handed() && !self.booked() && self.keyed;
        self.fly.looking = on;
        self.screened.aim = on;
        on
    }

    /// Every key and button let go: the view left, or the window's focus lost.
    pub fn let_go(&mut self) {
        if let Some(o) = &mut self.orbit {
            o.let_go();
        }
        self.fly.let_go();
        self.flown.let_go();
        (self.looking, self.caught) = (false, false);
    }
}
