//! The mouse caught by the view, as today's game has it: a click in the view takes it, hidden and held there (locked where the system can, else
//! kept in the window and brought back to its middle), and it turns the view with no button; a menu, Esc, the window left or the DHD's use free
//! it. Freed by the window left, a click takes it again; freed by a menu or the DHD, it comes back by itself once that lets it go.
use winit::dpi::PhysicalPosition;
use winit::window::{CursorGrabMode, Window};

#[derive(Default)]
pub struct Caught {
    /// The player asked for it (a click in the view), and nothing has let it go since.
    pub wanted: bool,
    /// Caught now.
    pub on: bool,
    /// Kept in the window only (the system has no lock): brought back to its middle each frame.
    confined: bool,
    /// Where the pointer is, 0 to 1 across and down the window.
    pub at: [f64; 2],
    /// Driven by orders: the computer's own mouse stays its owner's, never held nor hidden.
    apart: bool,
}

impl Caught {
    /// Driven by orders (`apart`), or not.
    pub fn driven(apart: bool) -> Caught {
        Caught { apart, ..Caught::default() }
    }
    /// Each frame: caught if it is wanted and nothing else has the mouse (`free`: a menu or the DHD has it).
    pub fn keep(&mut self, window: &Window, free: bool) {
        let on = self.wanted && !free;
        if on != self.on {
            self.on = on;
            self.confined = false;
            if self.apart {
                return;
            }
            if on {
                if window.set_cursor_grab(CursorGrabMode::Locked).is_err() {
                    self.confined = window.set_cursor_grab(CursorGrabMode::Confined).is_ok();
                }
            } else {
                let _ = window.set_cursor_grab(CursorGrabMode::None);
            }
            window.set_cursor_visible(!on);
        }
        if self.on && self.confined {
            let s = window.inner_size();
            let _ = window.set_cursor_position(PhysicalPosition::new(s.width / 2, s.height / 2));
        }
    }
    /// The pointer moved there (px), the window so big.
    pub fn moved(&mut self, x: f64, y: f64, size: [u32; 2]) {
        self.at = [x / f64::from(size[0].max(1)), y / f64::from(size[1].max(1))];
    }
}
