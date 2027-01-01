//! SHIP among the displays (`displays.rs`, `tablet.rs`; rust/docs/systems/the-ships-own-screen.md): it is the second page of the ship's display, and has its keys, its cursor and its wheel till
//! another page is turned to, or that display is put away; on the jumper's glass its rows are that display's, its map on the other side, where the list of where to go would be.
use super::super::hand::{Hand, Icon, P2, soft};
use super::super::sheet::Sheet;
use super::super::ship::pages::{STATUS, SYSTEMS};
use super::super::{Displays, Over};
use super::{Now, glass, plated, rows};
use crate::controls::Act;

/// The page before it is gone so far into its opening; its own rows come from then on, all there by so much of it.
const GOES: f64 = 0.2;
const COMES: f64 = 0.55;

impl Displays {
    /// Whether it has the keys.
    pub fn on_deck(&self) -> bool {
        self.deck.open && self.called.takes_keys() && self.called.hand == Icon::Ship
    }
    /// A key pressed while it has them: whether it was for it. (Its pages' own are the display's.)
    pub(in super::super) fn deck_act(&mut self, a: Act) -> bool {
        if !self.on_deck() {
            return false;
        }
        match a {
            Act::Up => self.deck.on(-1),
            Act::Down => self.deck.on(1),
            // (Less is to the left from either seat.)
            Act::Left | Act::LeftOn => self.deck.aside(-1.0, a == Act::LeftOn),
            Act::Right | Act::RightOn => self.deck.aside(1.0, a == Act::RightOn),
            Act::Do => self.deck.does(),
            Act::Back if self.deck.back() => {}
            Act::Back => self.ship.turned_to(STATUS),
            Act::Done => {}
            _ => return false,
        }
        true
    }
    /// A frame of it, the ship as it is now: opened as its page is turned to, what is under the ship put away for it; shut as another is, or as that is called.
    pub(in super::super) fn deck_later(&mut self, dt: f64, now: Option<Now>) {
        let c = &mut self.called;
        let on = self.ship.page == SYSTEMS && c.is_out(Icon::Ship);
        if on && !self.deck.open {
            if c.is_out(Icon::Under) {
                c.away(Icon::Under);
            }
            self.deck.opens();
        } else if on && c.is_out(Icon::Under) {
            self.ship.turned_to(STATUS);
        }
        if self.deck.open && !(self.ship.page == SYSTEMS && c.is_out(Icon::Ship)) {
            self.deck.shut();
        }
        self.deck.now = now;
        (self.deck.style, self.deck.full) = if self.tablet.on { (&rows::PLATES, plated::full(self.tablet.parted)) } else { (&rows::GLASS, glass::full()) };
        self.deck.step(dt);
    }
    /// How much there is of its rows.
    pub(in super::super) fn deck_comes(&self) -> f64 {
        soft(((self.deck.out() - GOES) / (COMES - GOES)).clamp(0.0, 1.0))
    }
    /// What of it the cursor is on, on the glass, its list and its map each where they are.
    pub(in super::super) fn over_deck(&self, list: P2, map: P2) -> Option<Over> {
        glass::spot(&self.deck, list, map, self.side).map(Over::Deck).or(glass::covers(list, map).then_some(Over::Details))
    }
    /// The wheel turned with it open, the cursor on one of its rows: its list moved under it, else as up and down.
    pub(in super::super) fn deck_wheel(&mut self, by: isize) {
        match self.pointed.and_then(|p| self.over(p)) {
            Some(Over::Deck(super::Spot::Row(_) | super::Spot::Tenth(..))) => self.deck.scrolled(by),
            _ => self.deck.on(by),
        }
    }
    /// What is darkened behind it; it, over all else of the glass.
    pub(in super::super) fn deck_behind(&self, h: &mut Hand<'_>, sheet: &Sheet<'_>) {
        let v = self.deck_there();
        if v > 0.01 {
            h.moved(sheet.moves(Icon::Ship), |h| glass::behind_list(h, &self.deck, v));
            h.moved(sheet.moves(Icon::Go), |h| glass::behind_map(h, v));
        }
    }
    pub(in super::super) fn deck_laid(&self, h: &mut Hand<'_>, [list, map]: [P2; 2]) {
        let v = soft(self.called.out[Icon::Ship as usize].v);
        if v > 0.01 && self.deck.out() > 0.01 {
            h.moved(list, |h| glass::list(h, &self.deck, v * self.deck_comes()));
            h.moved(map, |h| glass::whole(h, &self.deck, v));
        }
    }
    /// How much of it is out on the glass.
    pub(crate) fn deck_there(&self) -> f64 {
        self.deck.out().min(self.called.out[Icon::Ship as usize].v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::displays::With;
    use crate::displays::ship::pages::SETTINGS;

    /// The ship's display: its pages turned by the same keys as the list's; its systems have their own keys, its settings are changed in hand; back to its first page, then away; called, it
    /// is on that one.
    #[test]
    fn the_ship_s_pages_have_their_own_keys() {
        let mut d = Displays::default();
        let later = |d: &mut Displays| {
            (0..60).for_each(|_| {
                d.called.step(1.0 / 60.0);
                if d.called.came(Icon::Ship) {
                    d.ship.called();
                }
                d.deck_later(1.0 / 60.0, Some(super::super::now_of(sim::craft::Craft::Jumper)));
                d.ship.step(1.0 / 60.0, &crate::displays::ship::Parts::default(), [0.0; 3]);
            });
        };
        d.act(Act::One(1));
        d.act(Act::One(2));
        d.called.hand = Icon::Ship;
        later(&mut d);
        d.act(Act::Tab(1));
        later(&mut d);
        assert!(d.on_deck() && d.ship.page == SYSTEMS && !d.called.is_out(Icon::Under) && d.deck_there() > 0.99, "its systems, alone");
        d.act(Act::Do);
        assert!(d.presses == 0 && d.hints().iter().flatten().any(|h| h.0 == With::Tabs));
        d.act(Act::Tab(1));
        later(&mut d);
        assert!(!d.on_deck() && d.ship.page == SETTINGS && d.ship.shows(SETTINGS) > 0.99 && d.deck.out() == 0.0);
        let was = d.ship.set.now;
        d.act(Act::Down);
        d.act(Act::Do);
        assert_eq!((d.ship.set.turned, was[1]), (Some((1, 1)), 0));
        d.act(Act::Left);
        assert_eq!(d.ship.set.turned, Some((1, 0)));
        d.act(Act::Back);
        assert!(d.ship.page == STATUS && d.called.is_out(Icon::Ship));
        d.act(Act::Tab(1));
        later(&mut d);
        d.act(Act::One(2));
        later(&mut d);
        assert!(d.ship.page == STATUS && !d.deck.open && d.called.is_out(Icon::Under), "what is under it called: its systems make room");
        d.called.hand = Icon::Ship;
        d.act(Act::Tab(1));
        d.act(Act::Back);
        d.act(Act::Back);
        assert!(!d.called.is_out(Icon::Ship));
    }
}
