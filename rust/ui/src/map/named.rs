//! The names of a star system's bodies on its map: each beside its own ball, over no other ball, no other name and no panel, and pressed as its ball is (ticket 219).
use egui::{Pos2, Rect, Vec2, pos2, vec2};
use rules::bodies::Role;

use super::marked::Places;
use super::stands::Stood;
use super::system::{Sys, Told};
use super::view::Seen;
use crate::look::{self, CYAN, GREEN, SECOND, TEXT, UNIT};

/// From a ball's edge to its name; how much room is kept round one.
const APART: f32 = 5.0;
const ROOM: f32 = 2.0;
/// A ball no more px round its middle than this may lie under a name: a dot, that hides no letter.
const DOT: f32 = 3.0;

/// Where a body's name stands: at its ball's right, its left, under it, over it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Side {
    #[default]
    Right,
    Left,
    Under,
    Over,
}
/// The names as they were last drawn: which side of its ball each stood; whose is where, for the pointer.
#[derive(Default)]
pub(super) struct Named {
    sides: Vec<Side>,
    at: Vec<(usize, Rect)>,
}
impl Named {
    /// Whose name is there.
    pub fn under(&self, q: Pos2) -> Option<usize> {
        self.at.iter().find(|(_, r)| r.expand(ROOM).contains(q)).map(|(i, _)| *i)
    }
}
/// Where the screen's own words stand over a map as big as `screen`: its tools with the line under them, at its left; at its right the world's name, its hour, where one is.
pub(super) fn written(screen: Rect) -> [Rect; 2] {
    let right = vec2((24.0 * UNIT).min(0.4 * screen.width()), 9.5 * UNIT);
    [Rect::from_min_size(screen.min, vec2(0.5 * screen.width(), 10.5 * UNIT)), Rect::from_min_size(pos2(screen.right() - right.x, screen.top()), right)]
}
/// Where a name so big stands by a ball, on a side of it.
fn beside((at, px): (Pos2, f32), size: Vec2, side: Side) -> Rect {
    let min = match side {
        Side::Right => pos2(at.x + px + APART, at.y - 0.5 * size.y),
        Side::Left => pos2(at.x - px - APART - size.x, at.y - 0.5 * size.y),
        Side::Under => pos2(at.x - 0.5 * size.x, at.y + px + APART),
        Side::Over => pos2(at.x - 0.5 * size.x, at.y - px - APART - size.y),
    };
    Rect::from_min_size(min, size)
}
/// Whether a disc lies under a box.
fn meets(r: Rect, (at, px): (Pos2, f32)) -> bool {
    (r.clamp(at) - at).length() < px
}
/// The side of its ball a name is put on: the one it was on while that is free, so that it does not go from side to side as the bodies move; else the first
/// free. None free: `must`, over a ball rather than not at all, but over no other name.
fn placed(ball: (Pos2, f32), size: Vec2, last: Side, (taken, balls, all): (&[Rect], &[(Pos2, f32)], Rect), must: bool) -> Option<(Side, Rect)> {
    let sides = [last, Side::Right, Side::Left, Side::Under, Side::Over].map(|s| (s, beside(ball, size, s)));
    let clear = |r: &Rect| all.contains_rect(*r) && !taken.iter().any(|t| t.expand(ROOM).intersects(*r));
    let free = |(_, r): &&(Side, Rect)| clear(r) && !balls.iter().any(|b| b.1 > DOT && meets(*r, *b));
    let found = sides.iter().find(free).or_else(|| sides.iter().find(|(_, r)| must && clear(r)));
    found.copied()
}

impl Sys {
    /// The names drawn; where nothing more may be written.
    pub(super) fn names(&mut self, p: &egui::Painter, seen: &Seen, shown: &[Option<(Pos2, f64, f32)>], (t, places, stood): (&Told, &Places, &Stood)) -> Vec<Rect> {
        let n = self.b.bodies.len();
        // (Their names, never over one another: the one picked, the one pointed at, the gate's world, those a ship is on, the stars; then, on a map big enough, the
        // planets, and the moons of a body drawn big or picked. The first of them, up to those with a ship, have one whatever ball lies behind.)
        let mut names: Vec<usize> = [self.picked, self.hovered, Some(self.gate())].into_iter().flatten().collect();
        names.extend((0..n).filter(|i| self.called[*i].as_deref().is_some_and(|b| t.stands.on(self.seed, b).next().is_some())));
        let must = names.len();
        let big = seen.r.width() > 700.0;
        for i in 0..n {
            let x = &self.b.bodies[i];
            let planet = big && self.of_a_star(i) && x.role != Role::Star;
            let moon = self.up[i].is_some_and(|q| self.b.bodies[q].role != Role::Star && (self.picked == Some(q) || shown[q].is_some_and(|s| s.2 > 24.0)));
            if planet || moon || x.role == Role::Star {
                names.push(i);
            }
        }
        // (Not under the tools, nor the panels as they last were.)
        let mut taken: Vec<Rect> = written(seen.r).to_vec();
        taken.extend(&self.held);
        let balls: Vec<(Pos2, f32)> = shown.iter().flatten().map(|(at, _, px)| (*at, *px)).collect();
        let mut named = core::mem::take(&mut self.named);
        named.sides.resize(n, Side::default());
        named.at.clear();
        for (k, i) in names.into_iter().enumerate() {
            if named.at.iter().any(|(j, _)| *j == i) {
                continue;
            }
            let Some((at, _, px)) = shown[i] else { continue };
            let gate = self.b.bodies[i].gate;
            let colour = if self.picked == Some(i) {
                CYAN
            } else if gate {
                GREEN
            } else if self.hovered == Some(i) {
                TEXT
            } else {
                SECOND
            };
            let galley = p.layout_no_wrap(self.name(i, t.world), look::read(if gate { 0.95 } else { 0.85 }), colour);
            let Some((side, place)) = placed((at, px), galley.size(), named.sides[i], (&taken, &balls, seen.r), k < must) else { continue };
            named.sides[i] = side;
            p.galley(place.min, galley, colour);
            taken.push(self.counted(p, place, (i, px), (t, places, stood)));
            named.at.push((i, place));
        }
        self.named = named;
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Rect = Rect { min: Pos2::ZERO, max: pos2(1000.0, 800.0) };
    const SIZE: Vec2 = vec2(80.0, 14.0);

    /// A name stands at its ball's right; where another ball or a name is there, on another side; where all are taken, only one that must be told is, over a ball
    /// and never over a name; and it stays where it was while that is free.
    #[test]
    fn a_name_lies_over_no_other_ball() {
        let own = (pos2(500.0, 400.0), 40.0);
        let of = |taken: &[Rect], others: &[(Pos2, f32)], last: Side, must: bool| {
            let balls: Vec<_> = others.iter().copied().chain([own]).collect();
            placed(own, SIZE, last, (taken, &balls, ALL), must)
        };
        assert_eq!(of(&[], &[], Side::Right, false).unwrap().0, Side::Right);
        let moon = (pos2(600.0, 410.0), 30.0);
        let (side, r) = of(&[], &[moon], Side::Right, false).unwrap();
        assert!(side == Side::Left && !meets(r, moon) && !meets(r, own));
        assert_eq!(of(&[], &[], Side::Left, false).unwrap().0, Side::Left, "it stays");
        assert_eq!(of(&[r], &[moon], Side::Right, false).unwrap().0, Side::Under);
        let behind = (pos2(520.0, 420.0), 300.0);
        assert_eq!(of(&[], &[behind], Side::Right, false), None);
        assert_eq!(of(&[], &[behind], Side::Right, true).unwrap().0, Side::Right);
        assert_eq!(of(&[ALL], &[behind], Side::Right, true), None);
        assert_eq!(of(&[], &[(moon.0, 2.0)], Side::Right, false).unwrap().0, Side::Right, "a dot hides nothing");
    }

    #[test]
    fn a_name_is_pressed_where_it_is() {
        let named = Named { sides: Vec::new(), at: vec![(3, Rect::from_min_size(pos2(10.0, 10.0), SIZE)), (5, Rect::from_min_size(pos2(10.0, 40.0), SIZE))] };
        assert_eq!([pos2(50.0, 47.0), pos2(50.0, 17.0), pos2(200.0, 17.0)].map(|q| named.under(q)), [Some(5), Some(3), None]);
    }
}
