//! The mouse pressed and its wheel turned in the view, no menu over it: whose they are.
use winit::event::MouseScrollDelta;

use super::Running;
use crate::flown::Flown;

impl Running {
    /// A click in the view: at the jumper's controls, the cursor out, its displays'; the DHD's, while it has the mouse; else the mouse caught.
    pub(super) fn clicked(&mut self) {
        if self.screened.ui.holds() || self.flown.as_mut().is_some_and(Flown::hud_click) {
            return;
        }
        match self.flown.as_mut().and_then(|f| f.gated.as_mut()).map(|g| &mut g.hand).filter(|h| !self.screened.tunnel() && h.frees_mouse()) {
            Some(h) => h.pointer.clicks += 1,
            None => self.caught.wanted = true,
        }
    }
    /// The wheel: at the jumper's controls, its displays'; how far off one sees it from outside; else how fast the free camera goes, or how far off a body it goes round.
    pub(super) fn wheeled(&mut self, delta: MouseScrollDelta) {
        let (y, held) = (crate::fly::lines(delta), self.screened.ui.holds() || self.screened.tunnel());
        if !held && !self.flown.as_mut().is_some_and(|f| f.hud_wheel(f64::from(y)) || f.outside_wheel(f64::from(y)) || f.camera_wheel(f64::from(y))) {
            self.fly.faster(y);
        }
    }
}
