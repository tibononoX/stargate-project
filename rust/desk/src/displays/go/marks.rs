//! One's own marks in the list of where to go and on the land (docs/rust-plan/31-the-maps/05-marks.md): the nearest of the one store of them (`crate::placed`), told from outside; what
//! is done to them here is asked of who keeps them.
use super::{MARKS, Of, State, V3};
use crate::hud_painter::Words;

/// One's own mark (`crate::placed`): its number, where it is from the planet's middle, its name, what is there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub id: u64,
    pub at: V3,
    pub name: Words,
    pub fact: Words,
}
/// What is asked of them: one made there, what is there; one taken off. And of where one goes: that, or nothing any more.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Marks {
    Made(V3, Words),
    Off(u64),
    Go(Option<Of>),
    /// What the ship points at.
    Ahead,
    /// One has come to it.
    Came,
}
/// Where one goes that no row of the list is: from the planet's middle, its name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spotted {
    pub at: V3,
    pub name: Words,
}

impl State {
    /// A place marked as one's own: asked of who keeps them, it is there a frame later.
    pub fn mark(&mut self, at: V3, fact: Words) {
        self.asks.push(Marks::Made(at, fact));
    }
    /// Where one goes, as who keeps it has it (`crate::placed::destined`): what is picked here, whether its list is out or not.
    pub fn goes_to(&mut self, to: Option<(Of, Option<Spotted>)>) {
        let of = to.map(|t| t.0);
        self.spot = to.and_then(|t| t.1);
        if self.picked != of {
            (self.picked, self.away) = (of, false);
        }
    }
    /// Whether they have changed since they were told to it.
    pub fn lacks(&self, told: [u32; 2]) -> bool {
        self.told != Some(told)
    }
    /// Those there are now near the world the jumper is by, the last one made the last; `told`: how many times the store, and these, have changed. The list, which holds still, is made
    /// again only as the store changes. The one picked stays, however far it is left behind, while the store has it (`there`).
    pub fn marks_are(&mut self, told: [u32; 2], marks: impl Iterator<Item = Mark>, there: impl Fn(u64) -> bool) {
        let picked = self.marks.iter().find(|m| self.picked == Some(Of::Mark(m.id))).copied();
        let (first, last) = (self.told.is_none(), self.marks.last().map(|m| m.id));
        self.marks.clear();
        self.marks.extend(marks.take(MARKS));
        if let Some(p) = picked {
            if !there(p.id) {
                self.picked = None;
            } else if !self.marks.iter().any(|m| m.id == p.id) {
                self.marks.truncate(MARKS - 1);
                self.marks.insert(0, p);
            }
        }
        let anew = self.told.is_none_or(|t| t[0] != told[0]);
        self.anew |= anew;
        // (One was just made: its ring opens from it.)
        if anew && !first && self.marks.last().is_some_and(|m| last != Some(m.id) && there(m.id)) && last.is_none_or(|l| self.marks.iter().any(|m| m.id == l)) {
            self.marked = 0.0;
        }
        self.told = Some(told);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::with;
    use super::super::words;
    use super::*;

    /// Where one goes as the store has it is what is picked: a spot that no row of the list is, too; nothing any more, and nothing is.
    #[test]
    fn where_one_goes_is_what_is_picked() {
        let mut s = with(3);
        let spot = Spotted { at: [0.0, 7.0, 0.0], name: words("Jumper") };
        s.goes_to(Some((Of::Spot, Some(spot))));
        assert_eq!((s.picked, s.spot, s.kind()), (Some(Of::Spot), Some(spot), Some(super::super::Kind::Place)));
        s.goes_to(Some((Of::Place(1), None)));
        assert_eq!((s.picked, s.spot), (Some(Of::Place(1)), None));
        s.goes_to(None);
        assert!(s.picked.is_none() && s.asks.is_empty());
        // (Picked in the list: asked of who keeps it; picked again, let go.)
        s.pick();
        s.pick();
        assert_eq!(s.asks, [Marks::Go(Some(Of::Place(0))), Marks::Go(None)]);
    }
    /// The nearest marks change as the jumper goes: the one picked stays, however far, till the store has it no more; one just made is told by its ring, the list made again.
    #[test]
    fn the_mark_picked_stays_as_the_nearest_change() {
        let mut s = with(1);
        let of = |k: u64| Mark { id: k, at: [k as f64, 0.0, 0.0], name: words("Taiga"), fact: words("taiga") };
        s.marks_are([1, 1], (1..=32).map(of), |_| true);
        (s.picked, s.anew) = (Some(Of::Mark(3)), false);
        s.marks_are([1, 2], (40..=72).map(of), |_| true);
        assert!(s.marks.len() == MARKS && s.marks[0].id == 3 && s.picked == Some(Of::Mark(3)) && !s.anew && s.marked > 1.0);
        s.marks_are([2, 3], [of(71), of(80)].into_iter(), |k| k != 3);
        assert_eq!((s.picked, s.anew, s.marks.len()), (None, true, 2));
        s.marks_are([3, 4], [of(71), of(80), of(81)].into_iter(), |_| true);
        assert_eq!(s.marked, 0.0, "just made");
    }
}
