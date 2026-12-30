//! The mouse caught by the view, as today's game has it: a click in the view takes it, hidden and held there (locked where the system can, else
//! kept in the window and brought back to its middle), and it turns the view with no button; a menu, Esc, the window left or the DHD's use free
//! it. Freed by the window left, a click takes it again; freed by a menu or the DHD, it comes back by itself once that lets it go. In a page the
//! browser holds it, and Esc is the browser's while it does: it lets the mouse go and tells the game of no key (`let_go`); Esc coming up is enough for it to, so it is asked for the mouse only then (`keyed`).
use ui::CursorIcon;
use winit::dpi::PhysicalPosition;
use winit::window::{CursorGrabMode, Window};

/// A browser that does not hold the mouse so long after it was asked to has refused: it does for a second or so after Esc, s.
const REFUSED: f64 = 0.5;

/// The pointer's look as the screens ask for it (ticket 53: the star map's hand was asked for and never shown): the window's own name for it.
pub fn looks(c: CursorIcon) -> winit::window::CursorIcon {
    use winit::window::CursorIcon as W;
    match c {
        CursorIcon::PointingHand => W::Pointer,
        CursorIcon::Text => W::Text,
        CursorIcon::ResizeHorizontal | CursorIcon::ResizeColumn => W::EwResize,
        CursorIcon::ResizeVertical | CursorIcon::ResizeRow => W::NsResize,
        CursorIcon::ResizeNeSw => W::NeswResize,
        CursorIcon::ResizeNwSe => W::NwseResize,
        CursorIcon::Grab => W::Grab,
        CursorIcon::Grabbing => W::Grabbing,
        _ => W::Default,
    }
}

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
    /// How the pointer looks now (`looks`).
    look: CursorIcon,
    /// In a page: when the browser was asked for it, and whether it has held it since.
    asked: Option<web_time::Instant>,
    held: bool,
    /// In a page: Esc is down; the browser refused the mouse, asked for again at the next key.
    esc: bool,
    refused: bool,
}

impl Caught {
    /// Driven by orders (`apart`), or not.
    pub fn driven(apart: bool) -> Caught {
        Caught { apart, ..Caught::default() }
    }
    /// The pointer's look, as the screens ask for it this frame.
    pub fn look(&mut self, window: &Window, look: CursorIcon) {
        if look != self.look {
            self.look = look;
            window.set_cursor(looks(look));
        }
    }
    /// In a page, a key as the window tells it. Chromium lets the mouse go on whatever it hears of Esc, its coming up too: asked for while the one that shuts a
    /// menu is still down, it was let go of at once, and the menu came back (2026-12-26). And one it refused (it does for a second or so after Esc, and with
    /// nothing pressed for some five) is asked for again at any key, not at a click alone.
    pub fn keyed(&mut self, esc: bool, down: bool) {
        if esc {
            self.esc = down;
        } else if down && self.refused {
            (self.refused, self.wanted) = (false, true);
        }
    }
    /// The window left: no key is down, and the mouse is caught again at a click alone.
    pub fn left(&mut self) {
        (self.wanted, self.esc, self.refused) = (false, false, false);
    }
    /// Whether it is to be caught now.
    fn wants(&self, free: bool) -> bool {
        self.wanted && !free && !self.esc
    }
    /// Each frame: caught if it is wanted and nothing else has the mouse (`free`: a menu or the DHD has it).
    pub fn keep(&mut self, window: &Window, free: bool) {
        let on = self.wants(free);
        if on != self.on {
            self.on = on;
            self.confined = false;
            if self.apart {
                return;
            }
            (self.asked, self.held) = (on.then(web_time::Instant::now), false);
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
    /// Whether a page's browser has let the mouse go by itself, which is what Esc does there (a computer never does). The one who asks gives it to the
    /// menus as the key it was; the mouse is caught again once they let it go.
    pub fn let_go(&mut self, window: &Window) -> bool {
        let since = self.asked.map_or(0.0, |a| a.elapsed().as_secs_f64());
        #[cfg(target_arch = "wasm32")]
        let holds = crate::web::holds_mouse();
        #[cfg(not(target_arch = "wasm32"))]
        let holds = self.on;
        let (was, gone) = (self.on, self.heard(holds, since));
        if was && !self.on {
            window.set_cursor_visible(true);
        }
        gone
    }
    /// What the browser says of the mouse, asked for so many s ago: whether it held it and holds it no more. One that never did refused: only a click
    /// or a key asks again.
    fn heard(&mut self, holds: bool, since: f64) -> bool {
        if !self.on || self.apart {
            return false;
        }
        let gone = self.held && !holds;
        self.held = holds;
        if gone {
            self.on = false;
        } else if !holds && since > REFUSED {
            (self.on, self.wanted, self.refused) = (false, false, true);
        }
        gone
    }
    /// The pointer moved there (px), the window so big.
    pub fn moved(&mut self, x: f64, y: f64, size: [u32; 2]) {
        self.at = [x / f64::from(size[0].max(1)), y / f64::from(size[1].max(1))];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Esc shuts the menu: the mouse is asked for once it is up, not before, or the browser lets it go as it comes up and the menu is back.
    #[test]
    fn the_mouse_is_asked_for_once_esc_is_up() {
        let mut c = Caught { wanted: true, ..Caught::default() };
        c.keyed(true, true);
        assert!(!c.wants(false));
        c.keyed(true, false);
        assert!(c.wants(false) && !c.wants(true));
        c.keyed(true, true);
        c.left();
        assert!(!c.esc && !c.wants(false), "the window left with it down: not held for good");
    }
    /// As a browser does: it takes a moment to hold the mouse, lets it go on Esc with no key told, and refuses for a while after.
    #[test]
    fn a_browser_that_lets_the_mouse_go_is_heard_once() {
        let caught = || Caught { wanted: true, on: true, ..Caught::default() };
        let mut c = caught();
        assert!(!c.heard(false, 0.1) && c.on, "it is only being asked");
        assert!(!c.heard(true, 0.2) && !c.heard(true, 90.0) && c.on, "it holds it");
        assert!(c.heard(false, 91.0) && !c.on && c.wanted, "it let it go: caught again once the menu does");
        assert!(!c.heard(false, 92.0), "told once");
        let mut c = caught();
        assert!(!c.heard(false, 0.6) && !c.on && !c.wanted, "refused: not asked for again by itself");
        c.keyed(true, true);
        c.keyed(true, false);
        assert!(!c.wanted, "Esc asks for nothing");
        c.keyed(false, true);
        assert!(c.wants(false), "any other key does");
        let mut c = Caught { apart: true, ..caught() };
        assert!(!c.heard(false, 9.0) && c.on, "a driven copy never asks the browser for it");
    }
}
