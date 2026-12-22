//! The input over the editor's view (docs/ascended-editor-plan/02-the-program.md §5.5): the keys while it has them, the pointer and the
//! buttons over its rectangle, the mouse caught while the right button is held (and on foot by a click, freed by Esc); the DHD's hand and the
//! address book take them as in the game.
use winit::keyboard::KeyCode;

use crate::view::View;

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
                KeyCode::PageUp => self.flown.later(1.0),
                KeyCode::PageDown => self.flown.later(-1.0),
                _ => {}
            }
            self.screened.book_key(key, Some(&mut self.flown));
        }
    }

    /// The pointer over the window, px from its top left; none, out of it. Gives whether it is over the view.
    pub fn pointed(&mut self, at: Option<[f64; 2]>) -> bool {
        let within = |[x, y]: [f64; 2], [l, t, w, h]: [u32; 4]| x >= f64::from(l) && y >= f64::from(t) && x < f64::from(l + w) && y < f64::from(t + h);
        let inside = at.zip(self.rect).filter(|(p, r)| within(*p, *r) && self.corner.is_none_or(|c| !within(*p, c)));
        self.pointer = inside.map(|([x, y], [l, t, ..])| [(x - f64::from(l)) as f32, (y - f64::from(t)) as f32]);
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
        } else {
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
