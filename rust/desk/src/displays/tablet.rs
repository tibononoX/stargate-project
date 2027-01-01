//! The HUD on a sheet of light in a ship's cockpit (docs/teltak-plan/hud.md, its mockup; the owner, 2026-12-27: "It needs to look different than the Jumper's hud, maybe
//! different layout too, but overall same functionalities"): a band of figures over the console; called, its plates open over it on one black screen or two, or, as the
//! player has it, those stand at its sides. What it shows, how it is called and what its keys do are the jumper's displays' own (`displays.rs`): here, where each screen is,
//! what the cursor is on, the order they are laid in. Nothing here asks the computer for memory.
pub mod ahead;
pub mod band;
mod shown;

use web_time::Instant;

use super::called::{eased, gone};
use super::hand::{Hand, Icon, Look, P2, mix, soft};
use super::plates::{CREAM, GOLD};
use super::ring::wrong;
use super::sheet::{PICTURE, Sheet};
use super::ship::Spot;
use super::ship::pages::{SETTINGS, STATUS};
use super::{Displays, FAINTER, Flown, LONGEST, Over, Told, deck, go, ship, under};
use crate::controls::Shown;
use crate::hud_edge::Mode;
use crate::hud_painter::Painter;
use band::{BAND, Figures};

/// A screen: so wide, so high; as high where it shows by itself what is under the ship; between two of them; how far in from the picture's side one is that stands there.
const WIDE: f64 = 404.0;
const HIGH: f64 = 252.0;
const PEEK: f64 = 150.0;
const GAP: f64 = 12.0;
const SIDE: f64 = 42.0;
/// Its title's height.
pub(super) const TITLE: f64 = 25.0;
/// How soon a screen comes, they part, one grows to its whole height, s.
const COMES: f64 = 0.22;
const PARTS: f64 = 0.35;
const GROWS: f64 = 0.2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Go,
    Under,
    Ship,
    About,
    /// The ship's inside seen from above, beside its systems (`deck/plated.rs`).
    Map,
}
pub(super) const MANY: usize = 5;
const SCREENS: [Screen; MANY] = [Screen::Go, Screen::Under, Screen::Ship, Screen::About, Screen::Map];
impl Screen {
    fn icon(self) -> Icon {
        match self {
            Screen::Go | Screen::About => Icon::Go,
            Screen::Under => Icon::Under,
            Screen::Ship | Screen::Map => Icon::Ship,
        }
    }
}
/// Where one is: its left side, how far it has come, how far it has grown.
#[derive(Clone, Copy, Debug, Default)]
struct At {
    x: f64,
    v: f64,
    full: f64,
}
/// What it keeps from frame to frame.
#[derive(Debug, Default)]
pub struct Tablet {
    /// The HUD in use is this one; its screens at its sides, as the player has it; how far they have parted.
    pub on: bool,
    pub parted: bool,
    apart: f64,
    at: [At; MANY],
    /// How far the ship's has grown, its map's beside it, for its systems (`deck/plated.rs`).
    grown: f64,
}
/// Which are out, from the left: where to go with what tells of its row, alone; the ship's systems with their map; else those called; none, what is under it where that shows by itself.
fn slots(out: [bool; 3], [details, systems]: [bool; 2], peeks: bool) -> ([Screen; 3], usize) {
    let of = |k: Icon| out[k as usize];
    let mut l = ([Screen::Under; 3], 0);
    let mut put = |s: Screen| {
        l.0[l.1] = s;
        l.1 += 1;
    };
    if of(Icon::Ship) && systems {
        put(Screen::Map);
        put(Screen::Ship);
        return l;
    }
    if of(Icon::Go) && details && !of(Icon::Under) && !of(Icon::Ship) {
        put(Screen::Go);
        put(Screen::About);
        return l;
    }
    for s in [Screen::Go, Screen::Under, Screen::Ship] {
        if of(s.icon()) {
            put(s);
        }
    }
    if l.1 == 0 && peeks {
        (l.0[0], l.1) = (Screen::Under, 1);
    }
    l
}
/// Where the one so many from the left is to stand, of so many.
fn place(s: Screen, i: usize, n: usize, parted: bool) -> f64 {
    if parted {
        let left = if n == 1 { s == Screen::Go } else { i == 0 };
        return if left { SIDE } else { PICTURE[0] - SIDE - WIDE };
    }
    BAND.x + (i as f64 - 0.5 * n as f64) * (WIDE + GAP) + 0.5 * GAP
}
impl Tablet {
    fn step(&mut self, dt: f64, (out, more): ([bool; 3], [bool; 2]), peeks: bool) {
        let (l, n) = slots(out, more, peeks);
        for (k, s) in SCREENS.iter().enumerate() {
            let a = &mut self.at[k];
            let nth = l[..n].iter().position(|o| o == s);
            if let Some(i) = nth {
                let x = place(*s, i, n, self.parted);
                a.x = if a.v < 0.02 { x } else { eased(a.x, x, dt, 0.09) };
            }
            a.v = gone(a.v, if nth.is_some() { 1.0 } else { 0.0 }, dt, COMES);
            let whole = *s != Screen::Under || out[Icon::Under as usize];
            a.full = gone(a.full, if whole { 1.0 } else { 0.0 }, dt, GROWS);
        }
        self.apart = gone(self.apart, if self.parted { 1.0 } else { 0.0 }, dt, PARTS);
    }
    /// How far its ends come in to one.
    pub fn bent(&self) -> f64 {
        soft(self.apart)
    }
    /// How far a screen is out; its box.
    fn out(&self, s: Screen) -> f64 {
        soft(self.at[s as usize].v)
    }
    fn at(&self, s: Screen) -> [f64; 4] {
        let (a, apart) = (&self.at[s as usize], soft(self.apart));
        let foot = BAND.y - 14.0 - 26.0 * apart;
        let own = [a.x, foot - mix(PEEK, HIGH, soft(a.full)), a.x + WIDE, foot];
        let k = match s {
            Screen::Map => 0,
            Screen::Ship => 1,
            _ => return own,
        };
        let to = |i: usize| mix(deck::plated::TOGETHER[k][i], deck::plated::APART[k][i], apart);
        [mix(own[0], to(0), self.grown), mix(own[1], foot - deck::plated::HIGH, self.grown), mix(own[2], to(1), self.grown), foot]
    }
    /// How high its screens stand over the band while they are together.
    fn open(&self) -> f64 {
        SCREENS.iter().map(|s| self.out(*s) * (self.at(*s)[3] - self.at(*s)[1])).fold(0.0, f64::max)
    }
    /// How much of the way ahead they cover: what is on the glass there gives way to them.
    pub fn over(&self) -> f64 {
        SCREENS.iter().map(|s| self.out(*s)).fold(0.0, f64::max) * (1.0 - soft(self.apart))
    }
    /// Whether a point of the picture is under one of them, or under the band.
    pub fn covers(&self, [x, y]: P2) -> bool {
        let band = (x - BAND.x).abs() < BAND.half + 10.0 && y > BAND.y - 40.0 && y < BAND.foot + 14.0;
        band || SCREENS.iter().any(|s| {
            let [x0, y0, x1, y1] = self.at(*s);
            self.out(*s) > 0.4 && x > x0 - 44.0 && x < x1 + 44.0 && y > y0 - 44.0 && y < y1 + 12.0
        })
    }
    /// Where they are on the window, and the band (left, top, right, bottom; px), the plates over the highest with them: kept clear of the names of the world.
    pub fn boxes(&self, sheet: &Sheet<'_>) -> impl Iterator<Item = [f64; 4]> {
        let band = [BAND.x - BAND.half, BAND.y - 38.0, BAND.x + BAND.half, BAND.foot + 11.0];
        let all: [Option<[f64; 4]>; MANY + 1] = core::array::from_fn(|k| {
            let [x0, y0, x1, y1] = SCREENS.get(k).map_or(Some(band), |s| (self.out(*s) > 0.3).then(|| self.crowned(*s)))?;
            [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].iter().try_fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |b, p| {
                sheet.on(*p).map(|[x, y]| [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)])
            })
        });
        all.into_iter().flatten()
    }
    /// A screen's place with what stands over it in the middle (`band::crown`).
    fn crowned(&self, s: Screen) -> [f64; 4] {
        let [x0, y0, x1, y1] = self.at(s);
        [x0, y0 - band::CROWN, x1, y1]
    }
    /// The screens that are there, each with its box and how far it is out.
    fn there(&self) -> impl Iterator<Item = (Screen, [f64; 4], f64)> + use<'_> {
        SCREENS.into_iter().map(|s| (s, self.at(s), self.out(s))).filter(|s| s.2 > 0.01)
    }
}

impl Displays {
    /// What the cursor is on, on its screens.
    pub(super) fn over_tablet(&self, p: P2) -> Option<Over> {
        let within = |[x0, y0, x1, y1]: [f64; 4]| p[0] > x0 && p[0] < x1 && p[1] > y0 && p[1] < y1;
        let (s, at, _) = self.tablet.there().find(|(_, at, v)| *v > 0.5 && within(*at))?;
        match s {
            Screen::Go => go::plated::spot(&self.go, at, p).map(Over::Go),
            Screen::Under => self.called.is_out(Icon::Under).then_some(Over::Under),
            Screen::Ship => match (ship::pages::at_plate(at, p), self.ship.page) {
                (Some(k), _) => Some(Over::Ship(Spot::Page(k))),
                (_, STATUS) => ship::plated::part_at(at, p).map(|i| Over::Ship(Spot::Part(i))),
                (_, SETTINGS) => ship::settings::at_plate(&self.ship.set, at, p).map(|i| Over::Ship(Spot::Set(i))),
                _ => Some(deck::plated::spot(&self.deck, at, p).map_or(Over::Details, Over::Deck)),
            },
            Screen::Map => Some(deck::plated::on_map(&self.deck, at, p).map_or(Over::Details, Over::Deck)),
            Screen::About => Some(Over::Details),
        }
    }
    /// A frame begun: what was asked done, all of it so long later; what is wrong.
    pub fn tablet_begun(&mut self, sheet: &Sheet<'_>, f: &Flown<'_>, asked: &Shown) {
        let now = Instant::now();
        let dt = self.last.replace(now).map_or(0.0, |was| (now - was).as_secs_f64()).min(LONGEST);
        self.tablet.on = true;
        self.ship.set.parts = true;
        (self.mode, self.side, self.moves) = (Some(f.mode), 1.0, [[0.0; 2]; 3]);
        self.asked(asked);
        self.pointing(sheet);
        self.wrong = wrong(f);
        self.called.wrong = self.wrong.is();
        let head = self.aim(sheet);
        for k in 0..=(core::mem::take(&mut self.hurry) * 60.0).round() as usize {
            let dt = if k == 0 { dt } else { 1.0 / 60.0 };
            self.later(dt, f, head);
            // (From outside, those alone that are asked for.)
            let peeks = !sheet.flat && (f.mode == Mode::Orbit || (f.mode == Mode::Hover && self.under.holo > 0.01));
            let out = [Icon::Go, Icon::Ship, Icon::Under].map(|k| self.called.is_out(k));
            // (The ship's systems have two, as large as they are open.)
            self.tablet.grown = soft(self.deck.out());
            self.tablet.step(dt, (out, [self.go.details_on(), self.deck.open]), peeks);
        }
    }
    /// Its plates, under all else of it.
    pub fn tablet_plates(&mut self, painter: &mut Painter, sheet: &Sheet<'_>) {
        let h = &mut Hand::new(painter, sheet);
        let hand = self.called.hand;
        shown::plates(h, &self.tablet, &|s| s.icon() == hand && self.called.is_out(hand));
    }
    /// Where what is right under the ship is shown as it hovers: the box of its screen under its title, how much of its whole height it has (0 to 1), how far out it is.
    pub fn tablet_floor(&self) -> Option<([f64; 4], f64, f64)> {
        let [x0, y0, x1, y1] = self.tablet.at(Screen::Under);
        Some(([x0, y0 + TITLE, x1, y1], soft(self.tablet.at[Screen::Under as usize].full), self.tablet.out(Screen::Under))).filter(|b| b.2 > 0.5)
    }
    /// On the land itself: what the cursor is on there, the marks of one's own; `ahead`, a sheet as far off as that is; the marks of the world laid since `from` fainter while
    /// the ring is out.
    pub fn tablet_land(&mut self, painter: &mut Painter, ahead: &Sheet<'_>, from: usize, (n, sea): (&go::Near<'_>, Option<f64>)) {
        let ring = soft(self.called.ring.v);
        if ring > 0.0 {
            painter.dimmed(from, (1.0 - FAINTER * ring) as f32);
        }
        let free = self.mode == Some(Mode::Flight) && ring == 0.0 && self.pointed.is_none_or(|p| self.over(p).is_none() && !self.tablet.covers(p));
        let cursor = self.pointer.filter(|_| free);
        self.radius = n.here.from.radius;
        self.land.at(cursor, n.here);
        let h = &mut Hand::new(painter, ahead);
        if let Some(p) = cursor.and_then(|w| ahead.point(w)) {
            self.land.lay(h, p, sea.unwrap_or(0.0));
        }
        h.alpha(1.0 - FAINTER * ring, |h| go::on_the_land(h, &self.go, n));
    }
    /// What its screens show, over their plates; the band; the ring.
    pub fn tablet_laid(&mut self, painter: &mut Painter, sheet: &Sheet<'_>, f: &Flown<'_>, (n, b): (&go::Near<'_>, &under::Below<'_>), figures: &Figures<'_>) {
        self.radius = n.here.from.radius;
        self.small.begin(if painter.own > 0.0 { painter.own } else { painter.unit });
        let h = &mut Hand::new(painter, sheet);
        let told =
            Told { mode: f.mode, body: f.body, throttle: f.throttle, parts: f.parts, air: f.air, day: f.day, wrong: self.wrong, keys: &self.keys, now: self.now, head: self.head };
        let forms = [Icon::Go, Icon::Under, Icon::Ship].map(|k| self.called.out[k as usize].form);
        let held = self.called.takes_keys().then_some(self.called.hand).filter(|k| self.called.is_out(*k));
        let (in_hand, pointed, called) = (|k: Icon| held == Some(k), self.pointed, self.called.is_out(Icon::Under));
        let comes = self.deck_comes();
        for s in SCREENS {
            let (at, v) = (self.tablet.at(s), self.tablet.out(s));
            // (What it shows comes as its plates have opened.)
            let v = soft(v * 2.2 - 1.2);
            // (Flying, what is ahead is read whether it is seen or not: what is met is told either way.)
            if s == Screen::Under {
                self.under.reads(b, v > 0.01, &mut self.go);
            }
            if v <= 0.01 {
                continue;
            }
            h.alpha(v, |h| match s {
                Screen::Go => go::plated::list(h, &mut self.go, at, in_hand(Icon::Go), n),
                Screen::About => go::plated::about(h, (&mut self.small, &mut self.heights), &mut self.go, (at, forms[0]), (&told, pointed), n),
                Screen::Ship => {
                    let hand = in_hand(Icon::Ship);
                    ship::pages::plate(h, at, &self.ship, hand);
                    h.there(self.ship.shows(STATUS), |h| ship::plated::shown(h, &mut self.small, &self.ship, (at, forms[2], hand), &told));
                    h.there(self.ship.shows(SETTINGS), |h| ship::settings::plate(h, &self.ship.set, at, hand));
                    h.there(comes, |h| deck::plated::list(h, &self.deck, at, hand));
                }
                Screen::Map => deck::plated::whole(h, &self.deck, at, f.body.craft.spec().name),
                Screen::Under => {
                    let whole = self.tablet.at[Screen::Under as usize].full > 0.5;
                    let form = if called { forms[1] } else { 1.0 };
                    under::plated::shown(h, &mut self.small, (&mut self.under, &self.go), (at, form, whole, in_hand(Icon::Under)), &told, (n, b));
                }
            });
        }
        let engine = self.ship.engine();
        let top = mix(BAND.y + 1.0, BAND.y - 25.0 - self.tablet.open(), if self.tablet.open() > 1.0 { 1.0 - soft(self.tablet.apart) } else { 0.0 });
        band::crown(h, top, figures, (&self.wrong, self.tablet.at.map(|a| a.v)), (engine, self.now));
        band::band(h, figures, (engine, self.now));
        shown::ring(h, &self.called, &self.wrong, f.body.craft.spec().sign);
    }
}
/// A screen's title: its name on a band of dark red, a line of gold under it.
pub(super) fn title(h: &mut Hand<'_>, [x0, y0, x1, _]: [f64; 4], name: &str, hand: bool) {
    let band = [x0 + 0.5, y0 + 0.5, x1 - 0.5, y0 + TITLE];
    h.plate(&super::plates::cut(band, [7.0, 7.0, 0.0, 0.0]), &super::plates::HEAD, 1.0);
    h.line(&[[x0, y0 + TITLE], [x1, y0 + TITLE]], &Look::of(GOLD, 1.2).glow(3.0));
    let say = super::hand::Say::of(11.0, if hand { super::plates::IVORY } else { CREAM }).ls(1.7).op(if hand { 1.0 } else { 0.7 });
    h.word([x0 + 13.0, y0 + 17.0], name, &say);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two at the most side by side over the band, none on another, all of each on the picture; at its sides, the list on the left.
    #[test]
    fn its_screens_have_their_places() {
        let all = [[true, false, false], [false, true, false], [false, false, true], [true, false, true], [false, true, true]];
        for (out, more, parted) in all.iter().flat_map(|o| [(o, [false; 2], false), (o, [true, false], false), (o, [true, false], true), (o, [true; 2], false)]) {
            let (l, n) = slots(*out, more, true);
            assert!((1..=2).contains(&n), "{out:?}");
            let xs: Vec<f64> = (0..n).map(|i| place(l[i], i, n, parted)).collect();
            assert!(xs.iter().all(|x| *x >= SIDE - 1e-9 && x + WIDE <= PICTURE[0] - SIDE + 1e-9), "{xs:?}");
            assert!(xs.windows(2).all(|x| x[1] >= x[0] + WIDE + GAP - 1e-9), "{xs:?}");
        }
        assert_eq!(slots([false; 3], [true, false], false).1, 0);
        assert_eq!(slots([false; 3], [false; 2], true).0[0], Screen::Under);
        assert_eq!(slots([false, true, false], [true; 2], true).0[..2], [Screen::Map, Screen::Ship], "its systems, their map on the left");
    }
    /// One called comes, those that were alone make room, and they part as the player asks.
    #[test]
    fn they_come_and_part() {
        let mut t = Tablet::default();
        let run = |t: &mut Tablet, out: [bool; 3]| (0..120).for_each(|_| t.step(1.0 / 60.0, (out, [false; 2]), false));
        run(&mut t, [true, false, false]);
        assert!(t.out(Screen::Go) > 0.999 && (t.at(Screen::Go)[0] - (BAND.x - 0.5 * WIDE)).abs() < 1.0, "{:?}", t.at(Screen::Go));
        run(&mut t, [true, false, true]);
        assert!(t.at(Screen::Go)[2] < t.at(Screen::Under)[0] && t.over() > 0.99);
        // (The ship's systems: both as large as they are open, none over the other.)
        t.grown = 1.0;
        (0..120).for_each(|_| t.step(1.0 / 60.0, ([false, true, false], [true; 2]), false));
        assert!(t.at(Screen::Map)[2] < t.at(Screen::Ship)[0] && t.out(Screen::Map) > 0.999 && t.out(Screen::Go) < 0.001);
        t.grown = 0.0;
        t.parted = true;
        run(&mut t, [true, false, true]);
        assert!(t.bent() > 0.99 && t.over() < 0.01 && t.at(Screen::Go)[0] - SIDE < 1.0);
        run(&mut t, [false; 3]);
        assert!(t.there().next().is_none());
    }
}
