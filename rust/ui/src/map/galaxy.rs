//! The Galaxy level: the address book's star systems, each where its address puts it.
use egui::{Align2, Rect, Ui};

use crate::book;
use crate::look::{self, SECOND};

/// What the map is asked from the galaxy: down into a system, an address lit on the DHD, the map shut with it lit, the map shut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Went {
    Into(u32),
    Pick(u32),
    Dhd(u32),
    Shut,
}
/// What it is told each frame.
pub struct Told<'a> {
    pub book: Option<&'a book::Book>,
    pub here: u32,
    pub keys: &'a [String],
    pub shift: bool,
    pub ctrl: bool,
    pub dt: f64,
    pub still: bool,
}
/// What it keeps while the map is open.
#[derive(Default)]
pub struct Gal {
    pub picked: Option<u32>,
}
impl Gal {
    /// Esc: the one picked let go. False: none was.
    pub fn back(&mut self) -> bool {
        self.picked.take().is_some()
    }
    pub fn drawn(&mut self, ui: &mut Ui, r: Rect, t: &Told, _shown: &mut book::Shown, _changed: &mut bool) -> Option<Went> {
        let _ = (t.here, t.keys, t.shift, t.ctrl, t.dt, t.still);
        ui.painter().text(r.center(), Align2::CENTER_CENTER, if t.book.is_some() { "The galaxy" } else { "No address book here" }, look::read(1.2), SECOND);
        None
    }
}
