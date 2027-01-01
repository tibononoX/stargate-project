//! A ship's settings on its display (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/ship-display.html): what there is to set (`options.rs`), a row each, what
//! the one in hand does told under it; on the jumper's glass, and on a screen of the HUD that stands in a cockpit. Nothing here asks the computer for memory.
use super::super::called::eased;
use super::super::hand::{Hand, Look, P2, Say, mix};
use super::super::plates::{self, BAR, CORAL, CREAM, IVORY, cut};
use super::super::sheet::ship_spine;
use super::options::{ALL, DIMS, MANY, SCREENS, Set, next};
use crate::hud_painter::{Align, CYAN, LIGHT, PALE, WHITE};

/// How wide it is on the glass; how far in what is set under another is.
pub(super) const WIDE: f64 = 262.0;
const IN: f64 = 14.0;
/// Its words' sizes: a name, in hand or not; what it is; what is told of it, and how far each line of that is under the last.
const NAME: P2 = [13.0, 15.0];
const IS: f64 = 13.0;
const TOLD: f64 = 11.5;
const LINE: f64 = 14.0;

/// The row in hand, how far the hand has come to it; what each is now, one turned here till its HUD has taken it; whether the HUD has screens to part.
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub hand: usize,
    lit: f64,
    pub now: Set,
    pub turned: Option<(usize, u8)>,
    pub parts: bool,
}
impl State {
    pub fn many(&self) -> usize {
        if self.parts { MANY } else { SCREENS }
    }
    pub fn on(&mut self, by: isize) {
        self.hand = self.hand.saturating_add_signed(by).min(self.many() - 1);
    }
    /// The one in hand turned: the next of what it may be.
    pub fn turn(&mut self) {
        let to = next(self.hand, self.now[self.hand]);
        (self.now[self.hand], self.turned) = (to, Some((self.hand, to)));
    }
    /// Less of the one in hand, or more: none past the ends.
    pub fn aside(&mut self, by: f64) {
        let (k, was) = (self.hand, self.now[self.hand]);
        let to = was.saturating_add_signed(if by > 0.0 { 1 } else { -1 }).min(ALL[k].of.len() as u8 - 1);
        if to != was {
            (self.now[k], self.turned) = (to, Some((k, to)));
        }
    }
    pub fn step(&mut self, dt: f64) {
        self.hand = self.hand.min(self.many() - 1);
        self.lit = eased(self.lit, self.hand as f64, dt, 0.05);
    }
    fn by(&self, i: usize) -> f64 {
        (1.0 - (i as f64 - self.lit).abs()).clamp(0.0, 1.0)
    }
    fn is(&self, i: usize) -> &'static str {
        ALL[i].of[usize::from(self.now[i])]
    }
}
/// How a HUD lays its rows: the first's height, how far each is under the last, how much room what is told of one takes, how many there is room for.
struct Rows {
    first: f64,
    each: f64,
    opens: f64,
    shown: usize,
}
const GLASS: Rows = Rows { first: 366.0, each: 25.0, opens: 32.0, shown: 9 };
const PLATE: Rows = Rows { first: 43.0, each: 23.0, opens: 31.0, shown: 7 };
impl Rows {
    /// How far its list is gone down, in rows: the one in hand near its middle.
    fn top(&self, s: &State) -> f64 {
        (s.lit - 0.5 * (self.shown - 1) as f64).clamp(0.0, s.many().saturating_sub(self.shown) as f64)
    }
    fn y(&self, s: &State, i: usize) -> f64 {
        self.first + self.each * (i as f64 - self.top(s)) + self.opens * (0..i).map(|k| s.by(k)).sum::<f64>()
    }
    /// How much of a row is there: less toward an end of the list where there is more.
    fn there(&self, s: &State, i: usize) -> f64 {
        let (y, top) = (self.y(s, i), self.top(s));
        let last = self.first + self.each * (self.shown as f64 - 0.45) + self.opens;
        let more = ((last - y) / if top < (s.many() as f64 - self.shown as f64) - 0.02 { 36.0 } else { 6.0 }).clamp(0.0, 1.0);
        more.min(((y - self.first + 13.0) / if top > 0.02 { 32.0 } else { 6.0 }).clamp(0.0, 1.0))
    }
    /// The row at a height: what is told under it is its own too.
    fn at(&self, s: &State, y: f64) -> Option<usize> {
        let from = |i: usize| self.y(s, i) - 0.5 * self.each;
        (0..s.many()).find(|i| y >= from(*i) && y < from(*i) + self.each + self.opens * s.by(*i) && self.there(s, *i) > 0.2)
    }
    fn foot(&self, s: &State) -> f64 {
        self.first + self.each * s.many().min(self.shown) as f64 + self.opens - 8.0
    }
}
/// Whether it is off: its light is hollow.
fn off(is: &str) -> bool {
    is == "Off"
}
fn deep(i: usize) -> f64 {
    if i == DIMS { IN } else { 0.0 }
}

/// Where its foot is on the glass.
pub(super) fn foot(s: &State) -> f64 {
    GLASS.foot(s)
}
/// The row at a place of the glass; of a screen.
pub fn at(s: &State, [x, y]: P2) -> Option<usize> {
    GLASS.at(s, y).filter(|_| x > ship_spine(y) - WIDE - 12.0 && x < ship_spine(y) + 14.0)
}
pub fn at_plate(s: &State, [x0, y0, x1, _]: [f64; 4], [x, y]: P2) -> Option<usize> {
    PLATE.at(s, y - y0).filter(|_| x > x0 && x < x1)
}
/// On the glass, off its spine, in hand or not.
pub fn glass(h: &mut Hand<'_>, s: &State, hand: bool) {
    for (i, o) in ALL.iter().enumerate().take(s.many()) {
        let (y, there, is) = (GLASS.y(s, i), GLASS.there(s, i), s.is(i));
        let (x, by) = (ship_spine(y), if hand { s.by(i) } else { 0.5 * s.by(i) });
        h.there(there, |h| {
            if by > 0.01 {
                let (top, foot) = (y - 14.0, y + 14.0 + GLASS.opens * s.by(i));
                let end = |y: f64, d: f64| [ship_spine(y) - d, y];
                h.band([end(top, 2.0), end(foot, 2.0)], [end(top, WIDE + 12.0), end(foot, WIDE + 12.0)], by);
            }
            let light = if off(is) { Look::of(LIGHT, 1.4).op(0.6).glow(1.0) } else { Look::of(if by > 0.5 { WHITE } else { CYAN }, 1.4).glow(5.0) };
            h.ring([x, y], mix(3.4, 4.6, by), &light, if off(is) { 0.0 } else { 1.0 });
            h.word([x - WIDE + deep(i), y + 4.6], o.name, &Say::of(mix(NAME[0], NAME[1], by), WHITE));
            let ink = if by > 0.5 { WHITE } else { CYAN };
            h.word([x - 16.0, y + 4.6], is, &Say::of(IS, ink).op(if off(is) { 0.75 } else { 1.0 }).to(Align::End));
            h.there(s.by(i), |h| {
                for (n, line) in o.told.iter().enumerate() {
                    let y = y + 20.0 + LINE * n as f64;
                    h.word([ship_spine(y - 3.0) - WIDE + deep(i), y], line, &Say::of(TOLD, PALE));
                }
            });
        });
    }
}
/// On a screen.
pub fn plate(h: &mut Hand<'_>, s: &State, [x0, y0, x1, _]: [f64; 4], hand: bool) {
    for (i, o) in ALL.iter().enumerate().take(s.many()) {
        let (y, there, is, by) = (y0 + PLATE.y(s, i), PLATE.there(s, i), s.is(i), s.by(i));
        h.there(there, |h| {
            if by > 0.01 {
                let (bar, held) = (cut([x0 + 8.0, y - 12.0, x1 - 10.0, y + 12.0 + PLATE.opens * by], [6.0; 4]), if hand { by } else { 0.5 * by });
                h.plate(&bar, &BAR, held);
                h.round(&bar, &Look::of(plates::GOLD, 1.3).op(held).glow(3.0));
            }
            let light = if off(is) { Look::of(CREAM, 1.5).op(0.6).glow(1.0) } else { Look::of(if by > 0.5 { IVORY } else { CORAL }, 1.5).glow(3.0) };
            h.ring([x0 + 27.0, y], 3.8, &light, if off(is) { 0.0 } else { 1.0 });
            let x = x0 + 42.0 + deep(i);
            h.word([x, y + 4.6], o.name, &Say::of(13.0, IVORY));
            h.word([x1 - 22.0, y + 4.6], is, &Say::of(12.5, plates::GOLD).op(if off(is) { 0.75 } else { 1.0 }).to(Align::End));
            h.there(by, |h| {
                for (n, line) in o.told.iter().enumerate() {
                    h.word([x, y + 20.0 + LINE * n as f64], line, &Say::of(TOLD, CREAM));
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::displays::sheet::Sheet;
    use crate::hud_painter::Painter;

    fn of(parts: bool, hand: usize) -> State {
        let mut s = State { parts, hand, ..State::default() };
        (0..120).for_each(|_| s.step(1.0 / 60.0));
        s
    }
    /// Each row is under the cursor where it is laid, what is told of the one in hand too, whichever that is; that one and its words are wholly there, in both HUDs.
    #[test]
    fn its_rows_are_under_the_cursor() {
        for (rows, parts, high) in [(&GLASS, false, 640.0), (&PLATE, true, 246.0)] {
            for hand in 0..of(parts, 0).many() {
                let s = of(parts, hand);
                assert!(rows.there(&s, hand) > 0.9 && rows.y(&s, hand) + 20.0 + LINE < high, "{hand}");
                for i in (0..s.many()).filter(|i| rows.there(&s, *i) > 0.3) {
                    assert_eq!(rows.at(&s, rows.y(&s, i)), Some(i), "{hand} in hand");
                }
                assert_eq!(rows.at(&s, rows.y(&s, hand) + 20.0 + LINE), Some(hand));
            }
        }
    }
    /// Turned, one is the next of what it may be, and its HUD is told; the screens are there only where a HUD has some.
    #[test]
    fn one_is_turned_from_its_row() {
        let mut s = of(false, 0);
        s.on(99);
        assert_eq!((s.hand, of(true, 99).hand), (SCREENS - 1, SCREENS));
        s.hand = super::super::options::LIGHT;
        s.now[s.hand] = 4;
        s.turn();
        assert_eq!((s.turned, s.is(s.hand)), (Some((super::super::options::LIGHT, 0)), "50 %"));
        s.turned = None;
        s.aside(-1.0);
        assert_eq!(s.turned, None, "no less than the least");
        s.aside(1.0);
        assert_eq!(s.is(s.hand), "75 %");
    }
    /// A name has room beside all it may be, and what is told of it is no wider than its row.
    #[test]
    fn its_words_have_room() {
        let mut p = Painter { letters: Some(ui::letters::made(&crate::hud::SIZES.map(|s| s as f32))), ..Painter::default() };
        p.begin(1.0);
        let (lens, _, _) = crate::hud::seated();
        let sheet = Sheet::flat(&lens, 1.0);
        let h = Hand::new(&mut p, &sheet);
        let wide = |w: &str, size: f64| h.wide(w, &Say::of(size, WHITE));
        for o in &ALL {
            assert!(o.told.iter().all(|l| wide(l, TOLD) < WIDE - IN - 20.0), "{}: too long", o.name);
            assert!(o.of.iter().all(|w| wide(o.name, NAME[1]) + wide(w, IS) + IN + 30.0 < WIDE), "{}: no room for what it is", o.name);
        }
    }
}
