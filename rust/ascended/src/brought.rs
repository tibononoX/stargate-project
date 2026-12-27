//! Where the editor's windows stand on the screen, so that what is let go over one is known by another (docs/ascended-editor-plan/02-the-program.md §7).
use egui::Pos2;

/// A window's inner corner on the screen, px, and its pixels to a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub at: [f32; 2],
    pub ppp: f32,
}
impl Default for Stand {
    fn default() -> Stand {
        Stand { at: [0.0; 2], ppp: 1.0 }
    }
}
impl Stand {
    pub fn of(window: &winit::window::Window, ppp: f32) -> Stand {
        let at = window.inner_position().unwrap_or_default();
        Stand { at: [at.x as f32, at.y as f32], ppp }
    }
    /// A place in it, points, on the screen, px.
    pub fn on_screen(self, p: Pos2) -> [f32; 2] {
        [self.at[0] + p.x * self.ppp, self.at[1] + p.y * self.ppp]
    }
    /// A place on the screen, px, in it, points.
    pub fn within(self, [x, y]: [f32; 2]) -> Pos2 {
        egui::pos2((x - self.at[0]) / self.ppp, (y - self.at[1]) / self.ppp)
    }
}

/// The editor's window, and the window out whose pass runs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stands {
    pub main: Stand,
    pub out: Stand,
}
