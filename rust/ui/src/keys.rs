//! What the keys do here, told at the view's bottom right: in a menu, its own; in play, the game's (`Here::hints`).
use egui::{Painter, Rect, pos2};

use crate::{Here, MapLevel, Screens, Shown, controls, going, help, look, map};

impl Screens {
    /// The keys an open menu takes, told at the bottom right.
    fn menu_hints(&self, here: &Here) -> &'static [(&'static str, &'static str)] {
        match self.shown {
            _ if self.pick.taking() => &[("Esc", "Keep it"), ("Delete", "Clear it")],
            Some(Shown::Paused) => &[("Esc", "Resume")],
            Some(Shown::Options(_) | Shown::Encyclopedia) => &[("Esc", "Back")],
            Some(Shown::Map(MapLevel::Ground | MapLevel::Planet)) if here.places.marks.is_some() => &[("Esc", "Back, or close the map"), ("P", "Mark the place under the pointer")],
            Some(Shown::Map(_)) => &[("Esc", "Back, or close the map")],
            None if here.book.is_some() && !here.tunnel => &[("Esc", "Close the address book")],
            None if self.console.is_open() => &[("Esc", "Close the console"), ("Up", "A line given before"), ("Tab", "Complete")],
            None => &[],
        }
    }
    pub(crate) fn told_keys(&self, p: &Painter, screen: Rect, (here, playing): (&Here, bool)) {
        // (On a controller, what turns the tabs, as it is bound; in the encyclopedia, on a keyboard too.)
        let turns = match self.shown {
            Some(Shown::Options(_)) => Some("Another page"),
            Some(Shown::Map(_)) => Some("Another level"),
            Some(Shown::Encyclopedia) => Some("What you read before, or after"),
            _ => None,
        };
        let turns = turns.filter(|_| (self.padded.on || self.shown == Some(Shown::Encyclopedia)) && !self.pick.taking()).and_then(|does| {
            let b = self.settings.controls.controls().binds;
            let held = |p: &sim::binds::Press| if self.padded.on { matches!(p, sim::binds::Press::Button(None, _)) } else { matches!(p, sim::binds::Press::Key(_)) };
            let pad = |w: usize| b.buttons[w].iter().find(|p| held(p)).cloned();
            let name = |w: usize| pad(w).map(|p| controls::bound_name(&controls::Bound::Press(p), &self.pick.caps));
            Some((format!("{} / {}", name(sim::binds::TAB_LEFT)?, name(sim::binds::TAB_RIGHT)?), does))
        });
        let mut y = screen.bottom() - 1.6 * look::UNIT;
        let right = screen.right() - 2.0 * look::UNIT;
        let mut x = right;
        let game_hints = if self.shown.is_none() && playing && !self.console.is_open() { here.hints.iter().map(|(v, k, d)| (*v, k.as_str(), *d)).collect() } else { Vec::new() };
        for (verb, k, does) in self
            .menu_hints(here)
            .iter()
            .map(|(k, d)| (help::Verb::Press, if self.padded.on && *k == "Esc" && !self.pick.taking() { "B" } else { *k }, *d))
            .chain(turns.iter().map(|(k, d)| (help::Verb::Press, k.as_str(), *d)))
            .chain(game_hints)
            .filter(|_| !here.hints_apart)
        {
            let left = look::hinted(p, pos2(x, y), verb.word(), k, does, 1.0);
            // (Under the encyclopedia there is room for one line.)
            if self.shown == Some(Shown::Encyclopedia) {
                x = left - 2.0 * look::UNIT;
            } else {
                y -= 2.0 * look::UNIT;
            }
        }
        if self.shown.is_none() && playing && !here.hints_apart {
            let y = going::in_corner(p, pos2(right, y), &here.places);
            map::marked::in_corner(p, pos2(right, y), &here.places);
        }
    }
}
