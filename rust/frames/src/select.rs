//! What a click on a tile does to what is chosen, the video's tiles and the resources' pictures alike, as Windows' Explorer does (the owner,
//! 2026-12-22: "The deselect should also work with CTRL and Shift multi select"): a click, Ctrl held or not, chooses one tile or lets it
//! go, the others kept; Shift+click chooses the run from the tile last clicked without Shift, in place of what was chosen; Ctrl+Shift+click
//! adds it; either lets the run go if it was all chosen. A double click opens the tile, its first click undone.
use std::collections::BTreeSet;

use crate::spacing::run_of;

/// The keys held at a click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    No,
    Ctrl,
    Shift,
    CtrlShift,
}

impl Held {
    pub fn of(m: egui::Modifiers) -> Held {
        match (m.ctrl || m.command, m.shift) {
            (false, false) => Held::No,
            (true, false) => Held::Ctrl,
            (false, true) => Held::Shift,
            (true, true) => Held::CtrlShift,
        }
    }

    /// Those held at this frame's click: egui keeps the keys as they are at the frame's end, gone if let go within it.
    pub fn at_click(ui: &egui::Ui) -> Held {
        Held::of(ui.input(|i| {
            i.events
                .iter()
                .rev()
                .find_map(|e| if let egui::Event::PointerButton { button: egui::PointerButton::Primary, modifiers, .. } = e { Some(*modifiers) } else { None })
                .unwrap_or(i.modifiers)
        }))
    }
}

/// What a click on tiles does to what is chosen among them: where a run starts, what a double click undoes.
pub struct Clicks<T> {
    /// The tile last clicked without Shift: a run starts there.
    pub anchor: Option<u64>,
    /// The tile last clicked, and what was chosen before: a double click there undoes its first click.
    before: Option<(u64, BTreeSet<T>)>,
}

impl<T> Default for Clicks<T> {
    fn default() -> Clicks<T> {
        Clicks { anchor: None, before: None }
    }
}

impl<T: Ord + Clone> Clicks<T> {
    /// A click on the tile `at`, keys `held`, on what is `chosen`; `of` gives a tile's item, none past the last.
    pub fn click(&mut self, chosen: &mut BTreeSet<T>, at: u64, held: Held, of: impl Fn(u64) -> Option<T>) {
        self.before = Some((at, chosen.clone()));
        match held {
            Held::No | Held::Ctrl => {
                if let Some(t) = of(at)
                    && !chosen.remove(&t)
                {
                    chosen.insert(t);
                }
                self.anchor = Some(at);
            }
            Held::Shift | Held::CtrlShift => {
                let from = self.anchor.unwrap_or(at);
                let run: Vec<T> = run_of(from, at).filter_map(of).collect();
                if run.iter().all(|t| chosen.contains(t)) {
                    for t in &run {
                        chosen.remove(t);
                    }
                } else {
                    if held == Held::Shift {
                        chosen.clear();
                    }
                    chosen.extend(run);
                }
                self.anchor = Some(from);
            }
        }
    }

    /// A double click on the tile `at`: its first click undone, the tile now where a run starts.
    pub fn opened(&mut self, chosen: &mut BTreeSet<T>, at: u64) {
        if let Some((was, before)) = self.before.take()
            && was == at
        {
            *chosen = before;
        }
        self.anchor = Some(at);
    }

    /// A tile chosen or let go by other means (a key): a run starts there.
    pub fn at(&mut self, at: u64) {
        (self.anchor, self.before) = (Some(at), None);
    }

    /// Nothing clicked yet (another video, another list).
    pub fn reset(&mut self) {
        (self.anchor, self.before) = (None, None);
    }
}
