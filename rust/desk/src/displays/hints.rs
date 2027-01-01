//! What the key hints say of the jumper's displays (rust/docs/systems/the-jumpers-hud-displays.md): which key, what it does now; what the cursor is for.
use super::Displays;
use super::hand::Icon;
use super::ring;
use super::ship::pages::STATUS;

/// What the hints say of them now: which key, held or not, what it does. So many at the most.
pub const HINTS: usize = 4;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum With {
    /// Up and down in the one in hand; left and right; what is in hand done, by its key, by it held; their key tapped, held, let go; the ring pushed.
    Along,
    Aside,
    /// The way that is right, alone: what is in hand told of on its screen, or not.
    Details,
    /// The tabs' own keys; what is seen from nearer's and farther's.
    Tabs,
    Zoom,
    Do,
    DoHeld,
    Key,
    Held,
    LetGo,
    Push,
    /// Out of a page, to where it was opened.
    Back,
}
/// What the cursor, freed by the use key held, is for now: nothing; to point at the land, flying with none of them out; what is shown by those out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Free {
    #[default]
    No,
    Land,
    Shown,
}
impl Free {
    /// As the hints say it.
    pub fn does(self) -> Option<&'static str> {
        match self {
            Free::No => None,
            Free::Land => Some("Point at the land"),
            Free::Shown => Some("The cursor"),
        }
    }
}
pub type Hints = [Option<(With, &'static str)>; HINTS];
impl Displays {
    pub fn hints(&self) -> Hints {
        let c = &self.called;
        let mut l: Hints = [None; HINTS];
        let mut n = 0;
        let mut put = |w: With, s: &'static str| {
            if n < HINTS {
                l[n] = Some((w, s));
                n += 1;
            }
        };
        if c.ringing() {
            put(With::Push, "Look at one");
            let way = match c.ring.way {
                Some(k) if c.ring.was[k as usize] => "Put it away",
                Some(_) => "Keep it out",
                None => "Leave it so",
            };
            put(With::LetGo, way);
            return l;
        }
        if self.on_deck() {
            let (aside, does) = self.deck.hints();
            put(With::Aside, aside);
            put(With::Do, does);
            match c.first_wrong() {
                Some(k) => put(With::Key, ring::name(k)),
                None => put(With::Tabs, "Another page"),
            }
            put(With::Back, "Back");
            return l;
        }
        if c.takes_keys() && c.hand == Icon::Go {
            // (So many hints at the most: that up and down go through a list is not said; with a mark in hand, how it is taken off is told in the place of
            // its other pages.)
            match self.go.marked_in_hand() {
                Some(_) => put(With::DoHeld, "Take it off"),
                None => put(With::Tabs, if self.go.places() { "Its filter" } else { "The list" }),
            }
            if !self.go.filters() {
                put(With::Details, "Its details");
            }
            if let Some(does) = self.go.does() {
                put(With::Do, does);
            }
        }
        if c.takes_keys() && c.hand == Icon::Ship {
            let first = self.ship.page == STATUS;
            put(With::Along, if first { "Another part" } else { "Another setting" });
            put(With::Do, self.ship.does());
            put(With::Tabs, if first { "Systems, settings" } else { "Another page" });
        }
        if c.takes_keys() && c.hand == Icon::Under {
            put(With::Zoom, "Nearer, farther");
            let [aside, does] = self.under.does();
            if let Some(s) = aside {
                put(With::Aside, s);
            }
            if let Some(s) = does {
                put(With::Do, s);
            }
        }
        match c.first_wrong() {
            Some(k) => put(With::Key, ring::name(k)),
            None if c.any() => put(With::Key, "Put away"),
            None => {
                let (k, n) = c.last();
                put(With::Key, if n > 1 { "The last ones back" } else { ring::name(k) });
                put(With::Held, "The displays");
            }
        }
        l
    }
}
