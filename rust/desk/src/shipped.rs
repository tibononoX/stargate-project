//! A ship drawn where it is (`sim::craft`): its model at the level of detail its size on the screen asks for, given to the scene
//! once a level; each frame today's draw list (`told::Room`: its own picture from the sun when that has changed, its shadow in the sun's near
//! map, its solid parts, its panes, its glows) laid in the scene's blocks, a block a draw.
use std::path::PathBuf;
use std::sync::Arc;

use base::jobs::{Asked, Need, Pool, State};
use draw::scene::Scene;
use draw::ship::{Given, Onto, with_smaller};
use forms::jumper::hull::{Jumper, level_for};
use forms::jumper::mesh::{STRIDE, indexed};
use forms::jumper::told::{Eye, Look, Parked, Part, Pass, Room, Step, WorldLight, glows, head_glow};
use forms::nooks::Nooks;
use sim::craft::sole::{Sole, sole};
use sim::craft::{Craft, ShipId};

use crate::card::Card;
use crate::laying::Laying;

/// How it is seen this frame: the eye on the chart, its axes there (right, up, back), a metre's pixels a metre away, the window.
pub struct Seen {
    pub eye: [f64; 3],
    pub axes: [[f64; 3]; 3],
    pub px: f64,
    pub size: (f64, f64),
}
/// A level worked out: its model, it seen from under, its meshes as the card is given them, the glyphs' picture's bytes where the scene had none.
type Made = ((Jumper, Sole), Vec<(usize, Vec<f32>, Vec<u32>)>, Option<Vec<u8>>);
/// The same on the card.
type Ready = (Arc<(Jumper, Sole)>, Given);
/// A level the jobs are at: worked out first, then put on the card (`laying::beside`). A frame does neither, unless all is asked now: a whole Tel'tak given to the card in one
/// was a quarter of a second (2026-12-28).
enum Coming {
    /// (The scene's picture of the glyphs, if it had one, waits here: in a page the card's things stay with the thread that made them.)
    Made(Asked<Made>, Option<wgpu::TextureView>),
    Laid(Asked<Ready>),
}
pub struct Shipped {
    /// Which ship is drawn here; none any more, its craft's meshes kept for the next.
    pub(crate) who: Option<ShipId>,
    craft: Craft,
    /// Its levels on the card, kept for whichever scene is drawn; whether this one has each.
    ready: [Option<Ready>; 4],
    given: [bool; 4],
    coming: [Option<Coming>; 4],
    /// How open the places by it are, on the card; the same on its way there.
    nooks: (Option<wgpu::TextureView>, Option<Laying<Nooks, wgpu::TextureView>>),
    /// How far their shade has come on it, 0 to 1; none: it was not drawn yet.
    nooked: Option<f64>,
    /// The level its size on the screen asks for.
    level: usize,
    /// The level it is asked to be drawn at, whatever its size (`posed.rs`).
    pub(crate) pinned: Option<usize>,
    /// Drawn at each of its levels in turn till it had them all: for a test, whose frames then ask for nothing.
    pub(crate) every: bool,
    room: Room,
    /// Where it stood when it was last drawn into the sun's near map, and the frame before; how surely it stands there now, 0 to 1.
    cast: Option<Parked>,
    before: Option<Parked>,
    still: f32,
    /// Told before each beat: in space, where nothing stands between it and its sun but itself, which its own picture has.
    pub alone: bool,
}
impl Default for Shipped {
    fn default() -> Shipped {
        Shipped {
            who: None,
            craft: Craft::Jumper,
            ready: Default::default(),
            given: [false; 4],
            coming: Default::default(),
            nooks: (None, None),
            nooked: None,
            level: 3,
            pinned: None,
            every: false,
            room: Room::new(),
            cast: None,
            before: None,
            still: 0.0,
            alone: false,
        }
    }
}
/// A mesh's own number among the scene's: its level's two hundred, then its part.
pub(crate) fn number(level: usize, part: Part) -> usize {
    200 * level
        + match part {
            Part::Outside => 0,
            Part::Fore => 1,
            Part::Aft => 2,
            Part::Ramp => 3,
            Part::Glass => 4,
            Part::Pod(k) => 10 + k,
            Part::Leaf(k) => 40 + k,
            Part::Weapon(k) => 50 + k,
            Part::Glow(k) => 60 + k,
            Part::HeadGlow => 70,
            Part::Moved(k) => 80 + k,
        }
}
/// Its meshes as the card is given them, by their numbers.
fn meshes(level: usize, j: &Jumper) -> Vec<(usize, Vec<f32>, Vec<u32>)> {
    let mut all: Vec<(Part, &[f32])> = vec![(Part::Outside, &j.outside), (Part::Fore, &j.fore), (Part::Aft, &j.aft), (Part::Ramp, &j.ramp), (Part::Glass, &j.glass)];
    all.extend(j.pods.iter().enumerate().map(|(k, p)| (Part::Pod(k), &p.data[..])));
    all.extend(j.leaves.iter().enumerate().map(|(k, l)| (Part::Leaf(k), &l.data[..])));
    all.extend(j.weapons.iter().enumerate().map(|(k, w)| (Part::Weapon(k), &w.data[..])));
    all.extend(j.moved.iter().enumerate().map(|(k, m)| (Part::Moved(k), &m.data[..])));
    let (glows, head) = (glows(), head_glow());
    all.extend(glows.iter().enumerate().map(|(k, g)| (Part::Glow(k), &g[..])));
    all.push((Part::HeadGlow, &head));
    all.into_iter()
        .map(|(part, data)| {
            // (A glow's corners stand at one place, spread out as it is drawn: left out as having no area, the engines' never showed. The headlight's is left as it was, unseen.)
            let (c, t) = if let Part::Glow(_) = part { (data.to_vec(), (0..(data.len() / STRIDE) as u32).collect()) } else { indexed(data) };
            (number(level, part), c, t)
        })
        .collect()
}
fn worked_out(craft: Craft, level: usize, had: bool) -> Made {
    let ship = (craft.spec().model)(level);
    let meshes = meshes(level, &ship);
    let under = sole(craft, &ship);
    ((ship, under), meshes, (!had).then(|| with_smaller(&glyph_picture())))
}
fn laid(card: (&wgpu::Device, &draw::writes::Queue), (ship, meshes, bytes): Made, had: Option<wgpu::TextureView>) -> Ready {
    (Arc::new(ship), Given::made(card, &meshes, had.ok_or(bytes.as_deref().unwrap_or_default())))
}
/// The windshield's signs' picture (`told::GLYPH_BOX`), its rows as the outlines' places give them: each sign filled by the
/// even-odd rule, its edges as much as they cover (four rows of samples a pixel, its ends where they fall), as a browser's canvas fills them.
/// After each such byte, one of the Tel'tak's writing (`forms::teltak::writing`), as large: one picture does for both.
fn glyph_picture() -> Vec<u8> {
    use forms::jumper::told::{GLYPH_BOX, glyph_px, glyphs};
    let [w, h] = GLYPH_BOX.px;
    let mut cover = vec![0f32; w * h];
    for g in glyphs() {
        let rings: Vec<Vec<[f64; 2]>> = std::iter::once(&g.outline).chain(g.hole.as_ref()).map(|r| r.iter().map(|p| glyph_px(*p)).collect()).collect();
        let lo = rings.iter().flatten().map(|p| p[1]).fold(f64::INFINITY, f64::min).max(0.0) as usize;
        let hi = (rings.iter().flatten().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max).ceil() as usize).min(h);
        for row in lo..hi {
            for s in 0..4 {
                let y = row as f64 + (f64::from(s) + 0.5) / 4.0;
                let mut xs: Vec<f64> = rings
                    .iter()
                    .flat_map(|r| {
                        (0..r.len()).filter_map(move |i| {
                            let (a, b) = (r[i], r[(i + 1) % r.len()]);
                            ((a[1] <= y) != (b[1] <= y)).then(|| a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]))
                        })
                    })
                    .collect();
                xs.sort_by(f64::total_cmp);
                for pair in xs.chunks_exact(2) {
                    let (from, to) = (pair[0].clamp(0.0, w as f64), pair[1].clamp(0.0, w as f64));
                    for x in from.floor() as usize..(to.ceil() as usize).min(w) {
                        let part = (to.min(x as f64 + 1.0) - from.max(x as f64)).max(0.0);
                        cover[row * w + x] += part as f32 / 4.0;
                    }
                }
            }
        }
    }
    cover.iter().zip(forms::teltak::writing::picture()).flat_map(|(c, written)| [(c.min(1.0) * 255.0).round() as u8, written]).collect()
}
/// Whether it stands as it did, within so much, m, and a third of that by its turn.
fn as_it_stood(was: &Parked, now: &Parked, by: f64) -> bool {
    (0..3).all(|k| (was.at[k] - now.at[k]).abs() < by) && was.turn.iter().zip(&now.turn).all(|(a, b)| (a - b).abs() < by / 3.0)
}
/// Within what the sun's near map can tell (its pixels some 2 cm wide); and from one frame to the next, no more than its own shiver.
const AS_CAST: f64 = 0.03;
const AT_REST: f64 = 0.002;
/// How many frames that near shade takes to come on it, once it stands.
const COMES: f32 = 24.0;
/// The same for the shade in its corners, where it was drawn before that was worked out.
const NOOKED: f64 = 60.0;
/// Today's view matrix, columns first: from the chart to the window, by the eye's place and axes and a metre's pixels a metre off.
fn see_of(s: &Seen) -> [f64; 16] {
    let [right, up, back] = s.axes;
    let (sx, sy) = (2.0 * s.px / s.size.0, 2.0 * s.px / s.size.1);
    let dot = |a: [f64; 3]| a[0] * s.eye[0] + a[1] * s.eye[1] + a[2] * s.eye[2];
    let mut m = [0.0; 16];
    for c in 0..3 {
        (m[c * 4], m[c * 4 + 1], m[c * 4 + 2], m[c * 4 + 3]) = (sx * right[c], sy * up[c], -back[c], -back[c]);
    }
    (m[12], m[13], m[14], m[15]) = (-sx * dot(right), -sy * dot(up), dot(back) - 0.2, dot(back));
    m
}

impl Shipped {
    /// One of a craft that will stand here, no ship's yet: how open the places by it are begun before it is seen, as its world's load begins (begun with its first frame, a load
    /// waited for that alone, 4 to 30 s after all the rest, 2027-01-01).
    pub(crate) fn ahead(craft: Craft, pool: &Pool, cache: Option<PathBuf>) -> Shipped {
        let made = craft.spec().nooks.map(|made| Laying::Made(pool.ask(Need::UnderTheFeet, move |_| crate::stood::nooks(cache.as_deref(), &format!("{craft:?}"), made))));
        Shipped { craft, nooks: (None, made), ..Shipped::default() }
    }
    /// No ship's any more, in another world's scene: what is on the card of its craft is kept for the next.
    pub(crate) fn free(&mut self) {
        let was = std::mem::take(self);
        *self = Shipped { craft: was.craft, ready: was.ready, coming: was.coming, nooks: was.nooks, ..Shipped::default() };
    }
    /// Its model at a level this scene has, and which: the nearest to the one it is drawn at, or the least there is.
    pub(crate) fn on_card(&self, least: bool) -> Option<(usize, &Jumper)> {
        let there = (0..4).filter(|k| self.ready[*k].is_some() && self.given[*k]);
        let level = if least { there.max() } else { there.min_by_key(|k| k.abs_diff(self.level)) }?;
        Some((level, &self.ready[level].as_ref()?.0.0))
    }
    /// Where its pods are, so far out.
    pub(crate) fn pods(&self, out: f64) -> [forms::jumper::pods::Place; forms::jumper::pods::PARTS] {
        self.room.pods(out)
    }
    pub fn level(&self) -> usize {
        self.level
    }
    /// The ship to draw from now on: another than before, all of it is made anew.
    pub(crate) fn shows(&mut self, craft: Craft) {
        if self.craft != craft {
            *self = Shipped { who: self.who, craft, pinned: self.pinned, alone: self.alone, ..Shipped::default() };
        }
    }
    pub(crate) fn craft(&self) -> Craft {
        self.craft
    }
    /// Another ship drawn here from now on: nothing is known of where it stood.
    pub(crate) fn taken_by(&mut self, who: ShipId) {
        (self.who, self.cast, self.before, self.still) = (Some(who), None, None, 0.0);
        self.shows(who.craft);
    }
    /// Whether it is not all there as it is seen now: the level it is asked at, and how open the places by it are, by the jobs yet.
    pub(crate) fn waits(&self) -> bool {
        self.ready[self.level].is_none() || self.nooks.0.is_none() && self.craft.spec().nooks.is_some()
    }
    /// Whether it was drawn at each of its levels, all of it there.
    pub(crate) fn had(&self) -> bool {
        self.given.iter().all(|g| *g) && !self.waits()
    }
    /// The levels another of its craft has on the card, had by this one too: there once, however many of a craft there are.
    pub(crate) fn shares(&mut self, of: &Shipped) {
        if self.nooks.0.is_none() && of.nooks.0.is_some() {
            self.nooks = (of.nooks.0.clone(), None);
        }
        for (k, theirs) in of.ready.iter().enumerate().filter(|(_, r)| r.is_some()) {
            if self.ready[k].is_none() {
                (self.ready[k], self.coming[k]) = (theirs.clone(), None);
            }
        }
    }
    /// The levels the jobs are done with taken, the one asked for made: here if all is asked now, else by them.
    fn comes(&mut self, (card, pool, now): (&Card, &Pool, bool), glyphs: impl FnOnce() -> Option<wgpu::TextureView>) {
        // (None of it there, it is not seen at all: before the trees, which are hundreds, worked out and put on the card too.)
        let need = if self.ready.iter().any(Option::is_some) { Need::Ahead } else { Need::UnderTheFeet };
        for (coming, ready) in self.coming.iter_mut().zip(&mut self.ready) {
            match coming {
                Some(Coming::Made(asked, had)) => match asked.take() {
                    State::Done(made) => {
                        let (device, queue, had) = (card.device.clone(), card.queue.clone(), had.take());
                        *coming = Some(Coming::Laid(crate::laying::beside(pool, need, move || laid((&device, &queue), made, had))));
                    }
                    State::Failed => *coming = None,
                    State::Waiting => {}
                },
                Some(Coming::Laid(asked)) => match asked.take() {
                    State::Done(level) => (*ready, *coming) = (Some(level), None),
                    State::Failed => *coming = None,
                    State::Waiting => {}
                },
                None => {}
            }
        }
        let (craft, wanted) = (self.craft, self.level);
        if self.ready[wanted].is_some() {
            return;
        }
        if now {
            let had = glyphs();
            self.ready[wanted] = Some(laid((&card.device, &card.queue), worked_out(craft, wanted, had.is_some()), had));
        } else if self.coming[wanted].is_none() {
            let had = glyphs();
            let there = had.is_some();
            self.coming[wanted] = Some(Coming::Made(pool.ask(need, move |_| worked_out(craft, wanted, there)), had));
        }
    }
    /// How open the places by it are, given this scene: whether it is there, or it has none.
    fn shaded(&mut self, (card, pool, now): (&Card, &Pool, bool), scene: &mut Scene) -> Result<bool, String> {
        let Some(made) = self.craft.spec().nooks else { return Ok(true) };
        let lay = |device: &wgpu::Device, queue: &draw::writes::Queue, n: Nooks| draw::ship::nooks((device, queue), n.size, &n.bytes);
        let (there, coming) = &mut self.nooks;
        if there.is_none() && now {
            (*there, *coming) = (Some(lay(&card.device, &card.queue, made())), None);
        }
        if there.is_none() {
            let asked = coming.get_or_insert_with(|| Laying::Made(pool.ask(Need::UnderTheFeet, move |_| made())));
            match asked.take((&card.device, &card.queue), Some((pool, Need::UnderTheFeet)), lay) {
                State::Done(v) => (*there, *coming) = (Some(v), None),
                State::Failed => *coming = None,
                State::Waiting => {}
            }
        }
        there.as_ref().map_or(Ok(false), |v| scene.ship_nooks(&card.device, v).map(|()| true))
    }
    /// A frame: where it is parked and how it is shown, the sun's way on the chart, the light where it is, the view of the sun's map drawn this frame, the near one or the other
    /// sun's (none: it casts nothing there), the eye (none: out of the view).
    #[allow(clippy::too_many_arguments)]
    pub fn beat(
        &mut self,
        (card, pool, now): (&Card, &Pool, bool),
        scene: &mut Scene,
        (parked, look): (&Parked, &Look),
        sun: [f64; 3],
        lit: &WorldLight,
        map: Option<(usize, &[f32; 16])>,
        seen: Option<&Seen>,
    ) -> Result<(), String> {
        let by = (&card.device, &card.queue);
        scene.ship_begun();
        if let Some(s) = seen {
            let far = (0..3).map(|k| (s.eye[k] - parked.at[k]).powi(2)).sum::<f64>().sqrt().max(0.1);
            self.level = level_for(s.px / far, self.level);
        }
        if let Some(k) = self.pinned {
            self.level = k.min(3);
        }
        if let Some(k) = self.given.iter().position(|g| self.every && !g) {
            self.level = k;
        }
        self.comes((card, pool, now), || scene.ship_glyphs());
        let shaded = self.shaded((card, pool, now), scene)?;
        // (Drawn at the level asked for, or meanwhile at the nearest made; not yet, where none is.)
        let Some(level) = (0..4).filter(|k| self.ready[*k].is_some()).min_by_key(|k| k.abs_diff(self.level)) else { return Ok(()) };
        let Some((ship, on_card)) = &self.ready[level] else { return Ok(()) };
        // (There as it is first drawn, it is all on it; come later, softly: a ship never waits for it to be seen.)
        let nooked = match self.nooked {
            _ if !shaded => 0.0,
            Some(was) if !now => (was + 1.0 / NOOKED).min(1.0),
            _ => 1.0,
        };
        (self.nooked, self.room.nooked) = (Some(nooked), nooked);
        let (ship, under): (&Jumper, &Sole) = (&ship.0, &ship.1);
        if !scene.ship_has() {
            self.given = [false; 4];
        }
        if !self.given[level] {
            scene.ship_put(by.0, on_card)?;
            scene.sole_given(by.1, (self.craft.number(), level), (under.from, under.cell), [&under.layers[0], &under.layers[1], &under.outline]);
            self.given[level] = true;
        }
        if map.is_some_and(|m| m.0 == draw::suns::NEAR) {
            self.cast = Some(*parked);
        }
        // (Drawn into the map as it moves, it stands there for that frame alone: what shades it from near by would blink.)
        let rests = self.before.replace(*parked).is_some_and(|was| as_it_stood(&was, parked, AT_REST));
        let still = rests && !self.alone && self.cast.as_ref().is_some_and(|was| as_it_stood(was, parked, AS_CAST));
        self.still = if !still {
            0.0
        } else if now {
            1.0
        } else {
            (self.still + 1.0 / COMES).min(1.0)
        };
        scene.ship_stands(ship.holds, self.still);
        let mut failed = None;
        let mut sun_drawn = false;
        // (Seen a hair aside as the land is this frame, its edges smoothed with the land's.)
        let shaken = scene.shaken();
        let mut sink = |step: Step| match step {
            Step::Sun => sun_drawn = true,
            Step::Draw(pass, part, table) => {
                let (program, onto) = match pass {
                    Pass::Sun => ("shipSun", Onto::Sun),
                    Pass::Cast => ("shipShade", Onto::Cast(map.map_or(0, |m| m.0))),
                    Pass::Solid => ("ship", Onto::View),
                    Pass::Glass => ("shipGlass", Onto::View),
                    Pass::Glow => ("shipGlow", Onto::View),
                };
                if let Err(e) = scene.ship_drawn(by, program, number(level, part), table, onto) {
                    failed = Some(e);
                }
            }
            _ => {}
        };
        self.room.prepare((level, ship), parked, sun, look, &mut sink);
        if let Some((_, m)) = map {
            self.room.cast(ship, &m.map(f64::from), &mut sink);
        }
        if let Some(s) = seen {
            let eye = Eye { at: s.eye, right: s.axes[0], up: s.axes[1] };
            let mut see = see_of(s);
            for k in 0..4 {
                see[4 * k] += f64::from(shaken[0]) * see[4 * k + 3];
                see[4 * k + 1] += f64::from(shaken[1]) * see[4 * k + 3];
            }
            self.room.draw_in(ship, &see, &eye, lit, None, &mut sink);
        }
        if let Some(e) = failed {
            return Err(e);
        }
        if sun_drawn {
            scene.ship_sent(by, Onto::Sun, true);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The engines' glows, whose corners all stand at one place, are given to the card whole.
    #[test]
    fn the_engines_glows_are_drawn() {
        let all = meshes(0, &(Craft::Jumper.spec().model)(0));
        for k in 0..4 {
            let (_, corners, order) = all.iter().find(|m| m.0 == number(0, Part::Glow(k))).expect("an engine's glow");
            assert_eq!((corners.len(), order.len()), (6 * STRIDE, 6), "the glow {k}");
        }
    }
}
