//! A ship drawn where it is (`sim::craft`): its model at the level of detail its size on the screen asks for, given to the scene
//! once a level; each frame today's draw list (`told::Room`: its own picture from the sun when that has changed, its shadow in the sun's near
//! map, its solid parts, its panes, its glows) laid in the scene's blocks, a block a draw.
use std::sync::Arc;

use base::jobs::{Asked, Need, Pool, State};
use draw::scene::Scene;
use draw::ship::Onto;
use forms::jumper::hull::{Jumper, level_for};
use forms::jumper::mesh::indexed;
use forms::jumper::told::{Eye, Look, Parked, Part, Pass, Room, Step, WorldLight, glows, head_glow};
use sim::craft::{Craft, ShipId};

use crate::card::Card;

/// How it is seen this frame: the eye on the chart, its axes there (right, up, back), a metre's pixels a metre away, the window.
pub struct Seen {
    pub eye: [f64; 3],
    pub axes: [[f64; 3]; 3],
    pub px: f64,
    pub size: (f64, f64),
}
/// A level made on a thread of the jobs: its model, its meshes as the card is given them, the windshield's signs' picture.
type Made = (Jumper, Vec<(usize, Vec<f32>, Vec<u32>)>, Vec<u8>);
pub struct Shipped {
    /// Which ship is drawn here; none any more, its craft's meshes kept for the next.
    pub(crate) who: Option<ShipId>,
    craft: Craft,
    made: [Option<Arc<Jumper>>; 4],
    given: [bool; 4],
    /// The level its size on the screen asks for.
    level: usize,
    /// The level it is asked to be drawn at, whatever its size (`posed.rs`).
    pub(crate) pinned: Option<usize>,
    room: Room,
    /// Those levels being made by the jobs, and what each brought not given to the card yet: a frame makes none itself, unless all is asked now.
    asked: [Option<Asked<Made>>; 4],
    brought: [Option<(Vec<(usize, Vec<f32>, Vec<u32>)>, Vec<u8>)>; 4],
    /// Where it stood when it was last drawn into the sun's near map, and the frame before; how surely it stands there now, 0 to 1.
    cast: Option<Parked>,
    before: Option<Parked>,
    still: f32,
    /// Told before each beat: in space, where nothing stands between it and its sun but itself, which its own picture has.
    pub alone: bool,
}
impl Default for Shipped {
    fn default() -> Shipped {
        Shipped { who: None, craft: Craft::Jumper, made: Default::default(), given: [false; 4], level: 3, pinned: None, room: Room::new(), asked: Default::default(), brought: Default::default(), cast: None, before: None, still: 0.0, alone: false }
    }
}
/// A mesh's own number among the scene's: its level's two hundred, then its part.
fn number(level: usize, part: Part) -> usize {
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
    all.into_iter().map(|(part, data)| { let (c, t) = indexed(data); (number(level, part), c, t) }).collect()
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
                let mut xs: Vec<f64> = rings.iter().flat_map(|r| (0..r.len()).filter_map(move |i| {
                    let (a, b) = (r[i], r[(i + 1) % r.len()]);
                    ((a[1] <= y) != (b[1] <= y)).then(|| a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]))
                })).collect();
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
    /// The levels another of its craft has on the card, had by this one too (`Scene::ship_shares`): whether there were any it had not.
    pub(crate) fn shares(&mut self, of: &Shipped) -> bool {
        let mut any = false;
        for k in (0..4).filter(|k| of.given[*k] && of.made[*k].is_some()) {
            if !self.given[k] {
                (self.made[k], self.given[k], self.asked[k], self.brought[k], any) = (of.made[k].clone(), true, None, None, true);
            }
        }
        any
    }
    /// A frame: where it is parked and how it is shown, the sun's way on the chart, the light where it is, the view of the sun's map drawn this frame, the near one or the other
    /// sun's (none: it casts nothing there), the eye (none: out of the view).
    #[allow(clippy::too_many_arguments)]
    pub fn beat(&mut self, (card, pool, now): (&Card, &Pool, bool), scene: &mut Scene, (parked, look): (&Parked, &Look), sun: [f64; 3], lit: &WorldLight, map: Option<(usize, &[f32; 16])>, seen: Option<&Seen>) -> Result<(), String> {
        let by = (&card.device, &card.queue);
        scene.ship_begun();
        if let Some(s) = seen {
            let far = (0..3).map(|k| (s.eye[k] - parked.at[k]).powi(2)).sum::<f64>().sqrt().max(0.1);
            self.level = level_for(s.px / far, self.level);
        }
        if let Some(k) = self.pinned {
            self.level = k.min(3);
        }
        // (The levels made meanwhile taken; the one asked for made, here if all is asked now, else by the jobs.)
        for (k, asked) in self.asked.iter_mut().enumerate() {
            match asked.as_mut().map(Asked::take) {
                Some(State::Done((ship, meshes, glyphs))) => (self.made[k], self.brought[k], *asked) = (Some(Arc::new(ship)), Some((meshes, glyphs)), None),
                Some(State::Failed) => *asked = None,
                Some(State::Waiting) | None => {}
            }
        }
        let wanted = self.level;
        if self.made[wanted].is_none() {
            if now {
                self.made[wanted] = Some(Arc::new((self.craft.spec().model)(wanted)));
            } else if self.asked[wanted].is_none() {
                let craft = self.craft;
                self.asked[wanted] = Some(pool.ask(Need::Ahead, move |_| {
                    let ship = (craft.spec().model)(wanted);
                    let meshes = meshes(wanted, &ship);
                    (ship, meshes, glyph_picture())
                }));
            }
        }
        // (Drawn at the level asked for, or meanwhile at the nearest made; not yet, where none is.)
        let Some(level) = (0..4).filter(|k| self.made[*k].is_some()).min_by_key(|k| k.abs_diff(wanted)) else { return Ok(()) };
        let Some(ship) = self.made[level].as_deref() else { return Ok(()) };
        if !self.given[level] || !scene.ship_has() {
            let (all, glyphs) = self.brought[level].take().unwrap_or_else(|| (meshes(level, ship), glyph_picture()));
            let given: Vec<(usize, &[f32], &[u32])> = all.iter().map(|(k, c, t)| (*k, &c[..], &t[..])).collect();
            scene.ship_put(by, &given, &glyphs)?;
            self.given[level] = true;
        }
        if map.is_some_and(|m| m.0 == draw::suns::NEAR) {
            self.cast = Some(*parked);
        }
        // (Drawn into the map as it moves, it stands there for that frame alone: what shades it from near by would blink.)
        let rests = self.before.replace(*parked).is_some_and(|was| as_it_stood(&was, parked, AT_REST));
        let still = rests && !self.alone && self.cast.as_ref().is_some_and(|was| as_it_stood(was, parked, AS_CAST));
        self.still = if !still { 0.0 } else if now { 1.0 } else { (self.still + 1.0 / COMES).min(1.0) };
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
