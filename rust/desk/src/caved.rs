//! The caves near the eye (docs/rust-plan/27-caves.md, C3): each square of ground round it asked of the jobs for its cave, the nearest first, a few at a time where they are waited for; its walls
//! kept on the card, and the few nearest told to it each beat, where they lie on the chart now and what they are painted as.
pub(crate) mod met;
mod snowed;

use std::sync::Arc;

use base::jobs::{At, Hand, Need, Pool, Wanted};
use base::sums::{exp, length, log, pow, smooth};
use draw::caves::{Corner, ENDS, MOST, Told, Walls, small};
use draw::scene::Scene;
use forms::rocks::families::Family;
use world::caves::walled::{Gap, Opening, Rubble, Walled};
use world::caves::{Cell, Site, cells_round};
use world::moment::{Chart, Moment, Over};
use world::worlds::{Ground, Here, Own, Placed, Which};

use crate::card::Card;
use crate::flown::Flown;
use crate::laying::{Held, Put};

type V = [f64; 3];
/// The squares so near the eye are asked for their caves, m; those farther than the second let go.
const REACH: [f64; 2] = [2000.0, 4000.0];
/// A cave is drawn from so near its mouth, m.
const DRAWN: f64 = 1500.0;
/// A world is ready once the squares whose middles are so near are known, m: no mouth opens before one's eyes.
const READY: f64 = 1200.0;
/// So many squares are looked in at once: those a world is waited for (`READY`); one at a time past them.
const HANDS: usize = 3;
/// None is looked for from higher over the ground than this, m.
const LOW: f64 = 3000.0;
/// So many squares known at the most.
const KNOWN: usize = 128;
/// The eye opens to a cave's dark so much of the way (in its log): it stays a dark place, and a lamp is worth having.
const OPENS: f64 = 0.9;
/// What it looks at there is met along five ways, so far to each side of the middle (a tangent), as far as so many m.
const ASIDE: f64 = 0.5;
const FAR: f64 = 40.0;
/// A share of the day's light no darker than which its rock is told to be: a deep cave's eye is as open as it goes long before.
const NONE: f64 = 1e-6;
/// Whoever is so near its floor or its roof, m, is in it.
const IN: f64 = 0.3;
/// Old lava's colour, as the eye has it, and how much of its ground's lies on its floor; how glazed its walls are.
const LAVA: [f32; 3] = [0.33, 0.305, 0.29];
const DUST: f32 = 0.85;
const GLAZE: f32 = 0.5;
/// Limestone's, inside, and the clay on its floor.
const LIME: [f32; 3] = [0.66, 0.61, 0.52];
const CLAY: [f32; 3] = [0.40, 0.30, 0.21];
/// The same rock bare, where its own pictures lie over it.
const BARE: [f32; 3] = [0.69, 0.665, 0.62];
const BLACK: [f32; 3] = [0.41, 0.385, 0.365];
/// Its walls' triangles have no side longer than this, m, where one stands near; seen from so far past the ball they lie in, m, they are as they were cut.
const SIDE: f32 = 0.17;
const AFAR: f64 = 40.0;
/// A face is a chip under the first share of all that meets at its corner, and stands for itself from the second.
const CHIP: [f64; 2] = [0.05, 0.35];
const BRIGHTER: f32 = 1.7;
/// Its stones that dripped are told from its walls by so much land over them, m: more than those are ever told (`cave.wgsl`). So many in one: it drips all over.
const DRIPPED: f32 = 100.0;
const ROOTED: f32 = 50.0;
const DEEPEST: f32 = 50.0;
const ALL_OVER: f32 = 80.0;

/// A cave known: where it is, its opening, its walls on the card, and the ball they lie in, in its own places.
pub(crate) struct Cave {
    pub site: Arc<Site>,
    /// The land at its mouth, for the season's snow.
    here: Here,
    pub openings: [Opening; 2],
    gaps: [Gap; 2],
    /// How much of its ground lies under ice the year round; how light it is so far along it (`Walled::day`).
    ice: f32,
    day: Vec<(f64, f32)>,
    walls: Walls,
    /// How fast its beds climb along its x and its z, and where each begins.
    beds: ([f32; 2], [f32; 4 * ENDS]),
    middle: V,
    round: f64,
}
/// Its walls and its lid as they are made: their corners, their faces, its walls' cut finer too.
type Shell = ((Vec<Corner>, Vec<[u32; 3]>, Vec<[u32; 3]>), (Vec<[f32; 3]>, Vec<[u32; 3]>));
fn walls(device: &wgpu::Device, ((corners, faces, fine), (over, lid)): &Shell) -> Walls {
    Walls::of(device, (corners, faces, fine), (over, lid))
}
/// A way out so far turned to another.
fn toward(a: [f32; 3], b: [f32; 3], by: f32) -> [f32; 3] {
    let v: [f32; 3] = core::array::from_fn(|k| a[k] + (b[k] - a[k]) * by);
    let long = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if long > 1e-3 { v.map(|c| c / long) } else { b }
}
/// Its walls cut finer, where they wander.
fn finer(corners: &mut Vec<Corner>, faces: &[[u32; 3]]) -> Vec<[u32; 3]> {
    let all = std::cell::RefCell::new(corners);
    let long = |s: &[u32; 2]| {
        let all = all.borrow();
        let [a, b] = s.map(|k| all[k as usize]);
        if a.out[3].max(b.out[3]) > 0 { (0..3).map(|k| (a.at[k] - b.at[k]) * (a.at[k] - b.at[k])).sum::<f32>().sqrt() } else { 0.0 }
    };
    forms::caves::finer::finer(faces.to_vec(), (SIDE, 3), long, |s| {
        let mut all = all.borrow_mut();
        let [a, b] = s.map(|k| all[k as usize]);
        let mid = |a: [i8; 4], b: [i8; 4]| core::array::from_fn(|k| ((i32::from(a[k]) + i32::from(b[k])) / 2) as i8);
        all.push(Corner { at: core::array::from_fn(|k| (a.at[k] + b.at[k]) / 2.0), out: mid(a.out, b.out), soft: mid(a.soft, b.soft), sky: (a.sky + b.sky) / 2.0, over: (a.over + b.over) / 2.0 });
        all.len() as u32 - 1
    })
}
/// A cave as its job leaves it, but for its walls, on the card already or not (`laying::Put`).
struct Made {
    walls: Put<Shell, Walls>,
    rest: Box<dyn FnOnce(Walls) -> Cave + Send>,
}
/// Where a square's cave is looked for and made.
struct Room {
    of: Option<(Arc<Placed>, Cell, Held)>,
    ground: Option<(usize, Ground, Own)>,
    rubble: Rubble,
    made: Option<Made>,
}
pub struct Caved {
    world: Option<Arc<Placed>>,
    /// Who makes them, from the first beat on; none in what stands here while they are lent, as making one asks for memory.
    hands: Option<[Hand<Room>; HANDS]>,
    /// The square each is at.
    asked: [Option<Cell>; HANDS],
    /// Those whose job fell once.
    fallen: crate::fallen::Fallen<Cell>,
    /// Squares known, each with its cave if it has one.
    known: Vec<(Cell, Option<Cave>)>,
    round: Vec<Cell>,
    /// Those near this beat, and how far off their mouths are, m.
    near: Vec<(Cell, f64)>,
    /// How many have been found, on this world and those before.
    pub(crate) found: u32,
    /// Which is drawn at each of the card's numbers.
    shown: [Option<Cell>; MOST],
}
impl Default for Caved {
    fn default() -> Caved {
        Caved { fallen: Default::default(), world: None, hands: None, asked: [None; HANDS], known: Vec::new(), round: Vec::new(), near: Vec::new(), found: 0, shown: [None; MOST] }
    }
}

/// A square's cave found, its walls made and put on the card: the hand's work.
fn made(room: &mut Room, _: &Wanted<'_>) {
    room.made = None;
    let Some((p, cell, card)) = room.of.take() else { return };
    let size = p.mapped.map.size;
    if room.ground.as_ref().is_none_or(|g| g.0 != size) {
        room.ground = Some((size, Ground::new(size), Own::default()));
    }
    let Some((_, ground, own)) = &mut room.ground else { return };
    let Some(site) = p.cave(cell, ground, own) else { return };
    let Some(Walled { mesh, sky, over, openings, gaps, lid, blocks, drips, rooted, day }) = site.walled(&p, ground, own, &mut room.rubble) else { return };
    // (What wanders: its walls, where there is land enough over them; not its floor, nor what dripped, which hangs and stands straight.)
    let beds = site.beds();
    let free = |at: [f32; 3], over: f32| site.free(at, over);
    let [at, out]: [Vec<[f32; 3]>; 2] = [mesh.corners.iter().map(|c| c.at).collect(), mesh.corners.iter().map(|c| c.out).collect()];
    let soft = forms::caves::finer::worn(&at, (&out, &sky), &mesh.faces);
    // (A chip goes with the face it is on, in its light and in how it stands: alone, a row of them along a ledge was a row of white teeth.)
    let small_ = |k: usize| 1.0 - smooth(CHIP[0], CHIP[1], f64::from(soft[k].share)) as f32;
    // (Nor is a strip of them brighter than what is round it by more than so much.)
    let lit = |k: usize| (sky[k] + (soft[k].light - sky[k]) * small_(k)).min(BRIGHTER * soft[k].round);
    let mut corners: Vec<Corner> = (0..at.len()).map(|k| Corner { at: at[k], out: small(toward(out[k], soft[k].out, small_(k)), free(at[k], over[k])), soft: small(soft[k].out, 1.0), sky: lit(k), over: over[k].min(DEEPEST) }).collect();
    // (Its blocks with them: none of a block is left out for standing out of the land.)
    let mut faces = mesh.faces;
    for ((more, theirs), over) in [(&blocks, 1.0), (&drips, DRIPPED)] {
        let first = corners.len() as u32;
        corners.extend(more.iter().map(|(c, sky)| Corner { at: c.at, out: small(c.out, 0.0), soft: small(c.out, 0.0), sky: *sky, over }));
        faces.extend(theirs.iter().map(|f| f.map(|k| k + first)));
    }
    // (What dripped, near the rock it grew on: told with how much land lies over it, past what none has.)
    let first = corners.len() - rooted.len();
    corners[first..].iter_mut().zip(&rooted).for_each(|(c, by)| c.over += ROOTED * by);
    let low: V = core::array::from_fn(|k| corners.iter().map(|c| f64::from(c.at[k])).fold(f64::MAX, f64::min));
    let high: V = core::array::from_fn(|k| corners.iter().map(|c| f64::from(c.at[k])).fold(f64::MIN, f64::max));
    let middle = core::array::from_fn(|k| (low[k] + high[k]) / 2.0);
    let round = length(core::array::from_fn::<f64, 3, _>(|k| high[k] - middle[k]));
    let ice = ground.covers(&p, site.chart.turn[1], 0.0).shares[0];
    let here = ground.here(&p, site.chart.turn[1]);
    let fine = finer(&mut corners, &faces);
    let beds = (beds.climbs(), beds.from(&corners.iter().map(|c| c.at).collect::<Vec<_>>()));
    let rest = Box::new(move |walls| Cave { ice, day, walls, beds, here, site, openings, gaps, middle, round });
    room.made = Some(Made { walls: card.put(((corners, faces, fine), lid), walls), rest });
}

impl Cave {
    /// Its ways on a chart (its x and its z, level both), and where its mouth lies on it.
    fn laid(&self, chart: &Chart, radius: f64) -> ([V; 2], V) {
        let [right, up, back] = self.site.chart.turn;
        let dot = |a: V, b: V| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let on = |w: V| -> V {
            let (x, z) = (dot(w, chart.turn[0]), dot(w, chart.turn[2]));
            let l = length([x, z]).max(1e-9);
            [x / l, 0.0, z / l]
        };
        let [x, z] = chart.flat(up, radius);
        ([on(right), on(back)], [x, self.site.high, z])
    }
    /// What of the grass is left out over it (`tufts.wgsl` `Gap`).
    fn gapped(&self, chart: &Chart, radius: f64) -> [draw::caves::Gap; 2] {
        let ([right, back], at) = self.laid(chart, radius);
        self.gaps.map(|g| draw::caves::Gap { at: [at[0] as f32, at[2] as f32, g.from, g.step], way: [right[0], right[2], back[0], back[2]].map(|v| v as f32), sides: g.sides })
    }
    /// How much of the sky's light, and of the sun's (`to`: its way), comes to a place of the chart, if that is in it.
    fn lit(&self, (chart, radius): (&Chart, f64), p: V, to: V) -> Option<[f64; 2]> {
        let ([right, back], at) = self.laid(chart, radius);
        let own = |v: V| [v[0] * right[0] + v[2] * right[2], v[1], v[0] * back[0] + v[2] * back[2]];
        let q = own([p[0] - at[0], p[1] - at[1], p[2] - at[2]]);
        let cave = &self.site.cave;
        if length([q[0], q[2]]) > cave.line().long() + 2.0 * cave.widest() {
            return None;
        }
        let h = cave.at([q[0], q[2]])?;
        if q[1] < h.floor - IN || q[1] > h.roof + IN {
            return None;
        }
        let s = cave.line().beside([q[0], q[2]])[0];
        let n = self.day.partition_point(|d| d.0 < s).min(self.day.len().checked_sub(1)?);
        let [a, b] = [self.day[n.saturating_sub(1)], self.day[n]];
        let share = if b.0 > a.0 { ((s - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) } else { 0.0 };
        let day = f64::from(a.1) + f64::from(b.1 - a.1) * share;
        // (Before its mouth one stands in the open.)
        let open = (-s).clamp(0.0, 1.0);
        // (In the throat of a hole in its roof, the more so the higher.)
        let hole = cave.hole().filter(|h| length([q[0] - h.at[0], q[2] - h.at[1]]) < 1.2 * h.wide);
        let open = hole.map_or(open, |h| open.max(((q[1] - h.roof) / (h.top - 1.5 - h.roof).max(0.5)).clamp(0.0, 1.0)));
        Some([day + (1.0 - day) * open, self.openings.iter().map(|o| o.lets(q, own(to))).fold(0.0, f64::max)])
    }
}

/// How much of the day's light what an eye in a cave looks at has, on the whole: at the last place of each way still in the cave (`lit`), its rock or its mouth; the mean of their logs, as
/// an eye takes a view, or one place in the light outweighed all the dark round it. None is taken for less than `NONE`.
fn seen_from(eye: V, [right, up, back]: [V; 3], here: f64, lit: impl Fn(V) -> Option<f64>) -> f64 {
    let ways = [[0.0, 0.0], [ASIDE, 0.0], [-ASIDE, 0.0], [0.0, ASIDE], [0.0, -ASIDE]];
    let met = ways.map(|[a, b]| {
        let way: V = core::array::from_fn(|k| a * right[k] + b * up[k] - back[k]);
        let (mut t, mut last) = (0.0, here);
        while t < FAR {
            t += (0.15 * t).max(0.4);
            let Some(l) = lit(core::array::from_fn(|k| eye[k] + way[k] * t)) else { break };
            last = l;
        }
        last
    });
    exp(met.iter().map(|l| log(l.max(NONE))).sum::<f64>() / met.len() as f64)
}

/// How much a square so far off is needed, and how many may be looked in at once for it. Those a world is waited for go before the hundreds of tiles seen from
/// afar, and before what is only made for later: last in line, one at a time, they kept a loading screen, or a wormhole, up after all else was in, and on a
/// computer of few threads behind the shaders of other worlds.
fn needed(off: f64) -> (Need, usize) {
    if off < READY { (Need::UnderTheFeet, HANDS) } else { (Need::Idle, 1) }
}
/// How far a square's middle is, m.
fn off(p: &Placed, c: &Cell, up: V) -> f64 {
    let radius = p.globe.radius;
    length(core::array::from_fn::<f64, 3, _>(|k| p.globe.from_map(c.way([0.5, 0.5], radius))[k] - up[k])) * radius
}

impl Caved {
    /// Whether one near is still looked for.
    pub(crate) fn waits(&self, up: V) -> bool {
        let Some(p) = &self.world else { return true };
        self.known.len() < KNOWN && self.round.iter().any(|c| off(p, c, up) < READY && !self.known.iter().any(|k| k.0 == *c))
    }
    /// A beat's: the squares round the eye asked for, those far let go; the nearest caves' walls given to the scene.
    fn beat(&mut self, (card, scene, pool): (&Card, &mut Scene, &Pool), p: &Arc<Placed>, (up, low): (V, bool)) {
        let radius = p.globe.radius;
        if self.hands.is_none() {
            (self.known, self.round, self.near) = (Vec::with_capacity(KNOWN + HANDS), Vec::with_capacity(KNOWN), Vec::with_capacity(KNOWN + HANDS));
        }
        let room = |_| Hand::new(Room { of: None, ground: None, rubble: Rubble::default(), made: None }, made);
        let hands = self.hands.get_or_insert_with(|| core::array::from_fn(room));
        if self.world.as_ref().is_none_or(|w| !Arc::ptr_eq(w, p)) {
            hands.iter().for_each(Hand::stop);
            (self.world, self.asked) = (Some(p.clone()), [None; HANDS]);
            self.known.clear();
            self.fallen.clear();
            self.shown = [None; MOST];
            (0..MOST).for_each(|k| scene.cave_walls(k, None));
        }
        for (hand, asked) in hands.iter().zip(&mut self.asked) {
            match hand.take(|r| r.made.take()) {
                At::Done(cave) => {
                    if let Some(cell) = asked.take() {
                        self.found += u32::from(cave.is_some());
                        self.known.push((cell, cave.map(|m| (m.rest)(m.walls.taken(&card.device, walls)))));
                    }
                }
                At::Failed => self.known.extend(asked.take().filter(|c| !self.fallen.again(*c)).map(|c| (c, None))),
                _ => {}
            }
        }
        let off = |c: &Cell| off(p, c, up);
        self.known.retain(|(c, _)| off(c) < REACH[1]);
        self.round.clear();
        if low {
            cells_round(p, up, REACH[0], &mut self.round);
        }
        for (k, hand) in hands.iter().enumerate() {
            if self.asked[k].is_some() || self.known.len() >= KNOWN {
                continue;
            }
            let there = |c: &Cell| self.known.iter().any(|k| k.0 == *c) || self.asked.contains(&Some(*c));
            let next = self.round.iter().filter(|c| !there(c)).min_by(|a, b| off(a).total_cmp(&off(b)));
            let Some(c) = next.copied() else { break };
            let (need, most) = needed(off(&c));
            if self.asked.iter().flatten().count() < most && hand.ask(pool, need, |r| r.of = Some((p.clone(), c, Held::of(&card.device)))) {
                self.asked[k] = Some(c);
            }
        }
        // (Its walls stay at the number they were given while they are among those near.)
        let near = |k: &&(Cell, Option<Cave>)| k.1.as_ref().is_some_and(|c| length(core::array::from_fn::<f64, 3, _>(|i| c.site.chart.turn[1][i] - up[i])) * radius < DRAWN + c.round);
        for (k, at) in self.shown.iter_mut().enumerate() {
            if at.is_some_and(|c| !self.known.iter().filter(near).any(|n| n.0 == c)) {
                *at = None;
                scene.cave_walls(k, None);
            }
        }
        // (The nearest first: one of those shown gives way to one a good deal nearer.)
        let off_mouth = |c: &Cave| length(core::array::from_fn::<f64, 3, _>(|i| c.site.chart.turn[1][i] - up[i])) * radius;
        let all = &mut self.near;
        all.clear();
        all.extend(self.known.iter().filter(near).filter_map(|n| n.1.as_ref().map(|c| (n.0, off_mouth(c)))));
        all.sort_unstable_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((_, last)) = all.get(MOST - 1) {
            for (k, at) in self.shown.iter_mut().enumerate() {
                if at.is_some_and(|c| all.iter().any(|n| n.0 == c && n.1 > last + 100.0)) {
                    *at = None;
                    scene.cave_walls(k, None);
                }
            }
        }
        for n in all.iter().take(MOST).filter_map(|a| self.known.iter().find(|n| n.0 == a.0)) {
            if self.shown.contains(&Some(n.0)) {
                continue;
            }
            if let (Some(k), Some(c)) = (self.shown.iter().position(Option::is_none), &n.1) {
                self.shown[k] = Some(n.0);
                scene.cave_walls(k, Some(c.walls.clone()));
            }
        }
    }
    /// Those known on a world, near or not.
    pub(crate) fn on(&self, which: Which) -> impl Iterator<Item = &Site> {
        self.known.iter().filter(move |_| self.world.as_ref().is_some_and(|w| w.mapped.facts.which == which)).filter_map(|k| k.1.as_ref().map(|c| &*c.site))
    }
    /// Those drawn now as they lie on a chart, for whoever walks.
    pub(crate) fn laid_near<'a>(&'a self, chart: &'a Chart, radius: f64) -> impl Iterator<Item = (Arc<Site>, [V; 2], V)> + 'a {
        self.near().into_iter().flatten().map(move |c| {
            let (ways, at) = c.laid(chart, radius);
            (c.site.clone(), ways, at)
        })
    }
    /// How much of the sky's light and of the sun's comes to a place of the chart, if it is in one of them.
    fn lit(&self, p: V, over: &Over, moment: &Moment) -> Option<[f64; 2]> {
        let (on, to) = ((&over.under.chart, over.radius()), moment.frame.u_sunTo);
        self.near().into_iter().flatten().find_map(|c| c.lit(on, p, [to.x, to.y, to.z].map(f64::from)))
    }
    /// From in one, under the land, the walls that hang from its pieces' edges would stand before all else: none then. Nor is there more of the suns' glare,
    /// or of their rays, than comes in there: to an eye used to the dark, it was a white haze through the rock.
    pub(crate) fn from_under(&self, eye: V, over: &mut Over, moment: &mut Moment) {
        if let Some([_, sun]) = self.lit(eye, over, moment) {
            (over.land.hung, moment.frame.u_range[0].y) = (0.0, 0.0);
            let sun = sun.clamp(0.0, 1.0) as f32;
            moment.frame.u_glare.w *= sun;
            moment.shafts = moment.shafts.map(|c| c * sun);
            for s in &mut moment.frame.u_sunsGlare {
                (s.x, s.y, s.z) = (s.x * sun, s.y * sun, s.z * sun);
            }
        }
    }
    /// Those drawn now, each at the card's number.
    pub(crate) fn near(&self) -> [Option<&Cave>; MOST] {
        self.shown.map(|c| self.known.iter().find(|k| Some(k.0) == c).and_then(|k| k.1.as_ref()))
    }
}

impl Flown {
    /// How much of the sky's light and of the sun's comes to a place of the chart: all of it but in a cave.
    pub(crate) fn cave_lit(&self, p: V) -> Option<[f64; 2]> {
        self.caved.lit(p, &self.over, &self.moment)
    }
    /// The cave the eye is in, as it is metered: the darker what it looks at there, the more of what it sees is that. (By the light where it stands, the dark
    /// farther in stayed black before one's eyes, and a flashlight's light with it: ticket 232. At the mouth it is that light still, or it would jump there.)
    pub(crate) fn cave_seen(&self) -> Option<world::moment::Room> {
        let eye = self.eye_there();
        let [here, _] = self.cave_lit(eye)?;
        // (Its rock has the sky's light by how much of the sky comes there, the sun's only where that falls in: told by the sky's share as all the day's, walls ten metres in
        // were thought four times as light as they are.)
        let sky = self.sky_share();
        let seen = seen_from(eye, self.eye_axes(), here, |p| self.cave_lit(p).map(|l| sky * l[0] + (1.0 - sky) * l[1]));
        let day = pow(here.max(NONE), here) * pow(seen, 1.0 - here);
        Some(world::moment::Room { share: 1.0 - day, opens: OPENS * (1.0 - day), lux: 0.0, day, lighting: false })
    }
    /// The caves near: found, given to the card, and told to it as they lie now.
    pub(crate) fn caves_beat(&mut self, (card, scene, pool): (&Card, &mut Scene, &Pool), place: &Arc<Placed>) -> Result<(), String> {
        let eye = self.cave_lit(self.eye_there()).map_or(1.0, |l| l[0] as f32);
        let mut caved = std::mem::take(&mut self.caved);
        caved.beat((card, scene, pool), place, (self.at.up, self.high() < LOW));
        let near = caved.near();
        if near.iter().any(Option::is_some) && !scene.caves_has() {
            scene.caves_put(&card.device)?;
        }
        let (chart, radius) = (&self.over.under.chart, self.over.radius());
        // (No grass over their mouths: it grows on the land as it was.)
        if scene.caves_has() {
            scene.caves_gapped(&card.queue, &near.map(|c| c.map_or(Default::default(), |c| c.gapped(chart, radius))));
        }
        let stones = self.forest.things().stones();
        let worn = [[Family::Volcanic, Family::Pyroclastic], [Family::Carbonate; 2]].map(|of| stones.pictured(of));
        let (skin, mosses, eye_at) = (stones.cave(), stones.mosses().map(|m| m as f32), self.eye_there());
        let year = snowed::year_now(place, &self.over);
        let told = near.map(|c| {
            let c = c?;
            let ([right, back], at) = c.laid(chart, radius);
            let [x, y, z] = c.middle;
            let middle = [at[0] + right[0] * x + back[0] * z, at[1] + y, at[2] + right[2] * x + back[2] * z];
            let four = |v: V, w: f32| [v[0] as f32, v[1] as f32, v[2] as f32, w];
            let seen = self.sight.shows(middle, c.round);
            let lime = matches!(c.site.cave, forms::caves::sheets::Cave::Limestone(_));
            let (layers, wet) = (worn[usize::from(lime)], (c.site.cave.drips().len() as f32 / ALL_OVER).min(1.0));
            // (In its own rock's pictures, once they are painted.)
            let own = skin.map(|skin| (skin, &c.beds));
            let old = [1.21 * LAVA[0], 1.14 * LAVA[1], 1.06 * LAVA[2]];
            let (rock, dust) = match (lime, own.is_some()) { (true, true) => (BARE, CLAY), (true, _) => (LIME, CLAY), (_, true) => (BLACK, old), _ => (LAVA, old) };
            let near = length(core::array::from_fn::<f64, 3, _>(|k| middle[k] - eye_at[k])) < c.round + AFAR;
            seen.then(|| (Told {
                right: four(right, if lime { 1.0 } else { 0.0 }),
                up: [0.0, 1.0, 0.0, wet],
                back: four(back, c.site.cell.j as f32 * 0.618_034 % 1.0),
                at: four(at, snowed::snow_in(&c.here, year).max(c.ice)),
                rock: [rock[0], rock[1], rock[2], layers[0].or(layers[1]).unwrap_or(-1.0)],
                dust: [dust[0], dust[1], dust[2], DUST],
                beds: own.map_or([0.0, 0.0, -1.0, 0.0], |(skin, (climbs, _))| [climbs[0], climbs[1], skin, wet]),
                ends: own.map_or([[0.0; 4]; ENDS], |(_, (_, ends))| core::array::from_fn(|k| core::array::from_fn(|n| ends[4 * k + n]))),
                how: [layers[1].or(layers[0]).unwrap_or(-1.0), GLAZE, c.site.cell.i as f32 * 0.618_034 % 1.0, eye],
                open: c.openings.map(|o| [four(o.at, 0.0), four(o.axes[0], 0.0), four(o.axes[1], 0.0)]),
                land: [world::caves::ground(&c.here) as f32, if c.here.north < 0.0 { 1.0 } else { 0.0 }, mosses[0], mosses[1]],
                gaps: c.gapped(chart, radius),
            }, near && own.is_some()))
        });
        scene.caves_told(&card.queue, &told);
        self.caved = caved;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a world is waited for goes before the tiles seen from afar and before what is made for later, several at once; what is past it, after all else.
    #[test]
    fn the_caves_a_world_is_waited_for_go_first() {
        assert_eq!(needed(0.0), (Need::UnderTheFeet, HANDS));
        assert_eq!(needed(READY - 1.0), (Need::UnderTheFeet, HANDS));
        assert_eq!(needed(READY + 1.0), (Need::Idle, 1));
    }
    /// An eye half way down a cave opens for the dark it looks into, and closes for the mouth behind it.
    #[test]
    fn the_eye_is_metered_by_what_it_looks_at() {
        // (A straight one, 3 m wide and high, 30 m long: the day falls off from its mouth, at z 0, to none at its end.)
        let lit = |[x, y, z]: V| (x.abs() < 1.5 && (0.0..3.0).contains(&y) && (0.0..30.0).contains(&z)).then(|| (1.0 - z / 15.0).max(0.0));
        let eye = [0.0, 1.7, 13.0];
        let here = lit(eye).unwrap();
        let axes = |z: f64| [[-z, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, z]];
        let [inward, out] = [-1.0, 1.0].map(|z| seen_from(eye, axes(z), here, lit));
        assert!(inward < 0.1 * here && out > 2.0 * here, "{inward} and {out} for {here}");
    }
}
