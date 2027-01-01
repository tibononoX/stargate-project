//! A copy given orders, in its owner's hand: its window moved by its heading, sized by its edges, put away or shut by its three, as Windows' own frame lets any window be (the owner,
//! 2027-01-01: "when a session opens the AE for testing purposes, I can't drag its window to move it"). Nothing else of it hears that hand, and no order moves the window: the pointer of the
//! orders is another (`Program::at`, `Win::at`).
use ui::chrome::{Asked, Edge, Under, under};
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::window::Window;

#[derive(Default)]
pub struct ByHand {
    /// What its pointer is over, of the frame; which of its three it went down on.
    over: Option<Under>,
    down: Option<Asked>,
}

impl ByHand {
    /// The edge it would size the window by.
    pub fn edge(&self) -> Option<Edge> {
        match self.over {
            Some(Under::Edge(e)) => Some(e),
            _ => None,
        }
    }
    /// An event of the window's from that hand, `ppp` pixels of it a point: moved and sized here; what else its frame is asked for, one of its three let go where it was pressed.
    pub fn hears(&mut self, e: &WindowEvent, window: &Window, ppp: f32) -> Option<Asked> {
        match e {
            WindowEvent::CursorMoved { position, .. } => {
                let size = window.inner_size();
                self.over = under((position.x, position.y), (f64::from(size.width), f64::from(size.height)), ppp, window.is_maximized());
            }
            WindowEvent::CursorLeft { .. } => (self.over, self.down) = (None, None),
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => return self.pressed(*state == ElementState::Pressed, window),
            _ => {}
        }
        None
    }
    fn pressed(&mut self, down: bool, window: &Window) -> Option<Asked> {
        if !down {
            let was = self.down.take()?;
            return (self.over == Some(Under::Frame(was))).then_some(was);
        }
        match self.over? {
            Under::Edge(e) => window.drag_resize_window(crate::host::resize(e)).ok()?,
            Under::Frame(Asked::Drag) => window.drag_window().ok()?,
            Under::Frame(other) => self.down = Some(other),
        }
        None
    }
}
