//! SHIP among the displays (`displays.rs`, `tablet.rs`; rust/docs/systems/the-ships-own-screen.md): it opens in the place of the list whose options it is one of, and has its keys, its cursor and
//! its wheel until it is left, or another display is called; how it is laid on the jumper's glass, that list gone first.
use super::super::hand::{Hand, Icon, P2, soft};
use super::super::sheet::Sheet;
use super::super::{Displays, Over};
use super::{Now, glass, plated, rows};
use crate::controls::Act;

/// The list whose place it takes is gone so far into its opening; its own rows come from then on, all there by so much of it.
const GOES: f64 = 0.4;
const COMES: f64 = 0.8;

impl Displays {
    /// Whether it has the keys.
    pub fn on_deck(&self) -> bool {
        self.deck.open && self.called.takes_keys() && self.called.hand == Icon::Go
    }
    /// A key pressed while it has them: whether it was for it.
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
            Act::Back => self.deck.back(),
            Act::Done | Act::Tab(_) => {}
            _ => return false,
        }
        true
    }
    /// A frame of it, the ship as it is now: opened as it was asked for, the two others put away for it; left with the list it is in, or as another is called.
    pub(in super::super) fn deck_later(&mut self, dt: f64, now: Option<Now>) {
        let c = &mut self.called;
        if core::mem::take(&mut self.go.opens) && c.is_out(Icon::Go) {
            for k in [Icon::Ship, Icon::Under] {
                if c.is_out(k) {
                    c.away(k);
                }
            }
            c.hand = Icon::Go;
            self.deck.opens();
        }
        if self.deck.open && (!c.is_out(Icon::Go) || c.is_out(Icon::Ship) || c.is_out(Icon::Under)) {
            self.deck.shut();
        }
        self.deck.now = now;
        (self.deck.style, self.deck.full) = if self.tablet.on { (&rows::PLATES, plated::full(self.tablet.parted)) } else { (&rows::GLASS, glass::full()) };
        self.deck.step(dt);
    }
    /// How much there is of the list whose place it takes; of its own.
    pub(in super::super) fn deck_fades(&self) -> P2 {
        let v = self.deck.out();
        [1.0 - (v / GOES).min(1.0), soft(((v - GOES) / (COMES - GOES)).clamp(0.0, 1.0))]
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
            h.moved(sheet.moves(Icon::Go), |h| glass::behind_list(h, &self.deck, v));
            h.moved(sheet.moves(Icon::Ship), |h| glass::behind_map(h, v));
        }
    }
    pub(in super::super) fn deck_laid(&self, h: &mut Hand<'_>, [list, map]: [P2; 2]) {
        let v = soft(self.called.out[Icon::Go as usize].v);
        if v > 0.01 && self.deck.out() > 0.01 {
            h.moved(list, |h| glass::list(h, &self.deck, v * self.deck_fades()[1]));
            h.moved(map, |h| glass::whole(h, &self.deck, v));
        }
    }
    /// How much of it is out on the glass.
    pub(crate) fn deck_there(&self) -> f64 {
        self.deck.out().min(self.called.out[Icon::Go as usize].v)
    }
}
