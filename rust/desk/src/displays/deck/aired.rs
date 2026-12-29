//! The air of a ship's rooms on its map (docs/rust-plan/16-flying-better/09-the-air-in-a-ship.md, step 3): each room's pressure in it; the room striped as its air is too thin, or as the door
//! asked for would leave it so; by each opening arrows the way the air rushes; under the map, before a door is opened, which rooms it would empty.
use core::fmt::Write;

use sim::airs::{ROOMS, thin};

use super::super::called::eased;
use super::super::hand::{Hand, Look, P2, Say};
use super::map::{LAID, View};
use super::{Deck, Row};
use crate::hud_painter::{Align, Words};
use crate::hud_signs::Sign;

/// So many points from one stripe to the next.
const APART: f64 = 11.0;
/// A room that would be emptied is striped so much of how one without air is.
const WOULD: f64 = 0.55;
/// It is told in so many steps: the map is drawn again only as one is gone past.
const STEPS: f64 = 24.0;
/// Behind a room's pressure as its air is bad.
const DARK: [f32; 3] = [0.03, 0.02, 0.03];
/// So much goes through an opening, kg/s, before arrows say so, and with so much they are whole (two airs that mix are no rush); they come and go in so long, s.
const RUSH: [f64; 2] = [0.3, 1.0];
const COMES: [f64; 2] = [0.04, 0.45];

impl Deck {
    pub(super) fn rushes(&mut self, dt: f64) {
        let goes = self.now.map_or([0.0; _], |n| n.airs.goes);
        for (r, kg) in self.rush.iter_mut().zip(goes) {
            let to = ((kg.abs() - RUSH[0]) / (RUSH[1] - RUSH[0])).clamp(0.0, 1.0) * kg.signum();
            *r = eased(*r, to, dt, if to.abs() > r.abs() { COMES[0] } else { COMES[1] });
        }
    }
    /// The rooms the door in hand would leave without air, were it opened: told before it is asked for.
    fn would_empty(&self) -> Option<Words> {
        let (n, Row::Door(k)) = (self.now?, self.row()) else { return None };
        if n.doors[k].to || (k == 0 && n.warns.is_some()) {
            return None;
        }
        let mut w = Words::default();
        let rooms = n.plan.airs.rooms;
        let mut left = n.doors[k].empties.iter().filter(|e| **e).count();
        for (r, _) in rooms.iter().zip(n.doors[k].empties).filter(|(_, e)| *e) {
            _ = w.write_str(if w.as_str().is_empty() {
                "Would empty the "
            } else if left == 1 {
                " and the "
            } else {
                ", the "
            });
            r.name.chars().for_each(|c| _ = w.write_char(c.to_ascii_lowercase()));
            left -= 1;
        }
        (!w.as_str().is_empty()).then_some(w)
    }
}
/// What is told of the row in hand, ending there: what it is, or what it would do to the air.
pub fn says(h: &mut Hand<'_>, d: &Deck, at: P2, say: &Say) {
    match d.would_empty() {
        Some(w) => {
            let wide = h.word(at, w.as_str(), &Say { colour: d.style.wrong, ..*say });
            h.sign([at[0] - wide - 12.0, at[1] - 4.5], Sign::NoAir, &Look::of(d.style.wrong, 1.4).glow(3.0), 0.9);
        }
        None => _ = h.word(at, d.says(), say),
    }
}
/// How much each room is striped, as the card is told it (`cutaway.wgsl`, `airs`), so many points a metre.
pub fn striped(d: &Deck, metre: f64) -> [f64; 4] {
    let Some(n) = d.now else { return [0.0; 4] };
    let would: [bool; ROOMS] = core::array::from_fn(|r| n.doors.iter().any(|q| q.waits && q.empties[r]));
    let of = |r: usize| (STEPS * thin(n.airs.rooms[r].hpa()).max(if would[r] { WOULD } else { 0.0 })).round() / STEPS;
    [of(0), of(1), metre / APART, 0.0]
}
/// Its marks on the map: each room's pressure, the arrows.
pub fn lay(h: &mut Hand<'_>, d: &Deck, v: &View) {
    let (Some(n), st) = (d.now, d.style) else { return };
    for (at, air) in n.plan.air_at.iter().zip(n.airs.rooms) {
        let ([x, y], hpa) = (v.on([at[0], LAID, at[1]]).0, air.hpa());
        let bad = thin(hpa) > 0.0;
        let mut w = Words::default();
        _ = write!(w, "{hpa:.0} hPa");
        let say = Say::of(12.0, if bad { st.hand } else { st.dim }).to(Align::Middle).op(if bad { 1.0 } else { 0.85 });
        if bad {
            // (Read over the stripes: on a dark plate, the sign before it.)
            let half = 0.5 * h.wide(w.as_str(), &say) + 14.0;
            h.boxed([x, y], [half, 9.0], 4.0, &Look::of(DARK, 0.0).op(0.85).glow(0.0), 1.0);
            h.boxed([x, y], [half, 9.0], 4.0, &Look::of(st.wrong, 1.1).op(0.9).glow(3.0), 0.0);
            h.sign([x - (half - 8.0) * h.s.side, y], Sign::NoAir, &Look::of(st.wrong, 1.4).glow(3.0), 0.85);
        }
        h.word([x + if bad { 6.0 * h.s.side } else { 0.0 }, y + 4.0], w.as_str(), &say);
    }
    for (k, hole) in n.plan.airs.holes.iter().enumerate().take(n.doors.len()) {
        let much = d.rush[k].abs();
        if much < 0.02 {
            continue;
        }
        // (Across the way it is shut, out of the room it is in, or into it.)
        let (q, _) = v.door(d, k);
        let (room, _) = v.on([n.plan.air_at[hole.of][0], LAID, n.plan.air_at[hole.of][1]]);
        let half = n.plan.doors[k].shut.1;
        let way = |i: usize| (q[i] - room[i]).signum() * d.rush[k].signum();
        let to = if half[1] < half[0] { [way(0), 0.0] } else { [0.0, way(1)] };
        for i in 0..3 {
            let t = (1.6 * d.since + f64::from(i) / 3.0).fract();
            let far = 34.0 * t - 10.0;
            let (x, y) = (q[0] + far * to[0], q[1] + far * to[1]);
            let p = |back: f64, aside: f64| [x - back * to[0] - aside * to[1], y - back * to[1] + aside * to[0]];
            let look = Look::of(st.wrong, 2.4).op(much * (std::f64::consts::PI * t).sin()).glow(6.0);
            h.line(&[p(5.0, -7.0), p(0.0, 0.0), p(5.0, 7.0)], &look);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Door, now_of};
    use super::*;
    use sim::airs::VOID;
    use sim::craft::Craft;

    /// Before a door is opened its rooms are named that it would empty, in words that fit; asked once, those are striped; one without air is striped whole, one with its air not at all.
    #[test]
    fn what_a_door_would_empty_is_told_before() {
        for (craft, named) in [(Craft::Jumper, "Would empty the cockpit and the aft cabin"), (Craft::Teltak, "Would empty the pod room and the hold")] {
            let mut d = Deck { now: Some(now_of(craft)), ..Deck::default() };
            d.hand(13);
            assert!(d.holds(Row::Door(0)) && d.would_empty().is_none() && striped(&d, 11.0) == [0.0, 0.0, 1.0, 0.0]);
            let mut both = [false; ROOMS];
            both[..2].fill(true);
            let set = |d: &mut Deck, f: &dyn Fn(&mut super::super::Now)| d.now.as_mut().into_iter().for_each(f);
            set(&mut d, &|n| n.doors[0].empties = both);
            assert_eq!(d.would_empty().map(|w| w.as_str().to_string()).as_deref(), Some(named));
            assert_eq!(striped(&d, 11.0)[..2], [0.0; 2], "not asked for yet");
            set(&mut d, &|n| n.doors[0].waits = true);
            assert!(striped(&d, 11.0)[..2].iter().all(|v| (v - WOULD).abs() < 0.03));
            set(&mut d, &|n| (n.doors[0], n.airs.rooms[1]) = (Door { at: 1.0, to: true, ..Door::default() }, VOID));
            assert!(d.would_empty().is_none() && striped(&d, 11.0)[..2] == [0.0, 1.0]);
        }
    }
    /// The air rushing out is told by arrows that way, a little longer than it goes; two airs that mix are no rush.
    #[test]
    fn the_rush_is_told_a_little_longer_than_it_goes() {
        let mut d = Deck { now: Some(now_of(Craft::Jumper)), ..Deck::default() };
        let mut goes = |kg: f64, s: f64| {
            d.now.as_mut().into_iter().for_each(|n| n.airs.goes[0] = kg);
            (0..(s * 60.0) as usize).for_each(|_| d.step(1.0 / 60.0));
            d.rush[0]
        };
        assert_eq!(goes(0.1, 1.0), 0.0);
        assert!(goes(9.0, 0.3) > 0.9 && goes(0.0, 0.3) > 0.3 && goes(0.0, 5.0) < 0.02);
        assert!(goes(-9.0, 0.5) < -0.9, "in, from thicker air outside");
    }
}
