//! The grass far off: rings of cells round the eye, each twice as far out as the last, their cards made a few cells a beat (the rings taking turns,
//! each one's nearest first, on the pool's threads) and told to the card, which works their numbers out once; each beat those in view are drawn. Today's
//! `camera/grassCards.ts` `FarGrass`.
use std::sync::Arc;

use base::jobs::{At, Hand, Need, Pool, State, Wanted};
use draw::meadow::{ACROSS, CELLS, Pictures, RINGS, each, first};
use draw::scene::Scene;
use forms::grass::{EACH, HIGH, KINDS, PER_KIND, WIDE, card_sizes, seen_of};
use forms::place::TreeWorld;
use world::moment::Chart;
use world::numbers::covers::covers_of;
use world::numbers::grass::{Forms, WorldGrass, grass_with};
use world::turf::{CARD, Turf, ring};
use world::worlds::Placed;

use crate::card::Card;
use crate::laying::Laying;
use crate::loading::Haste;
use crate::sight::Sight;
use crate::turfed::ALOFT;

/// How far grass is drawn at all, m; where the next ones come (shares of where a ring begins) and from where a ring goes (of where it ends).
const REACH: f64 = 750.0;
const COMES: [f64; 2] = [0.5, 0.8];
const GOES: f64 = 0.7;
/// From how high to how high over the ground, m, the first ring's come in right under the eye too, the near tufts leaving there once they have (grass/tuft.wgsl, 45 to 70 m): by how far
/// off along the ground alone there was a hole under one who flew, a few thin blades in it.
const OVER: [f64; 2] = [10.0, 24.0];
/// How deep each kind of picture's patch is, m; under how much cover a pixel of a card is left out (with one sample a pixel).
const DEEP: [f32; 4] = [0.0, 1.0, 3.0, 7.0];
const CUT: f32 = 0.45;
/// How many hands make its cells, and how many cells each makes at a time.
const HANDS: usize = 3;
const AT_ONCE: usize = 24;

/// A cell kept: its place in its ring's rows; its middle and how far round it its cards reach; whether their numbers are worked out, whether it
/// is in view.
#[derive(Clone, Copy)]
struct Cell {
    at: (i32, i32),
    round: [f64; 4],
    done: bool,
    seen: bool,
}
/// Where cells are made, by a hand of the pool's: the world and the chart they are asked on, which (each its ring and its place); those made, their middle
/// and reach, their cards one after another.
#[derive(Default)]
struct Mowing {
    of: Option<(Arc<Placed>, Chart)>,
    turf: Option<Turf>,
    asks: Vec<Spot>,
    made: Vec<(Spot, [f64; 4])>,
    cards: Vec<f32>,
    one: Vec<f32>,
}
type Spot = (usize, (i32, i32));
fn mown(room: &mut Mowing, wanted: &Wanted<'_>) {
    (room.made.clear(), room.cards.clear());
    let Some((p, chart)) = &room.of else { return };
    let turf = room.turf.get_or_insert_with(|| Turf::new(p.mapped.map.size));
    for (r, at) in room.asks.iter().take_while(|_| wanted.still()) {
        if let Some(round) = turf.cell(p, chart, *r, *at, &mut room.one) {
            room.made.push(((*r, *at), round));
            room.cards.extend_from_slice(&room.one);
        }
    }
}

pub struct Meadowed {
    /// None drawn whatever the place (the Ascended Editor's Nature Viewer, its grass's box unticked).
    pub off: bool,
    /// Those that make its cells, and which each is at.
    hands: Vec<(Hand<Mowing>, Vec<Spot>)>,
    chart: Option<Chart>,
    /// Its pictures, painted on a job's thread, till they are given: each size's, and what each of its world's kinds is seen as far off.
    pictures: Option<Laying<Painted, Laid>>,
    pictured: bool,
    /// The grass's forms as last read again by a running copy (`Flown::saved_anew`): its grass made again from them, on another card too.
    forms: Option<Forms>,
    /// Each ring's cells, each kept where its place in rows, round and round, puts it.
    rings: Vec<Vec<Option<Cell>>>,
    /// The cells round the one the eye is in, the nearest first: their steps from it.
    steps: Vec<(i32, i32)>,
    /// Those to be made, each ring's, the nearest first; whether before the others (in the view).
    wanted: Vec<Vec<((i32, i32), bool)>>,
    /// What the cards' numbers were last worked out from, beside where they stand and its climate (`draw::meadow::Meadow::grown_old`): the year's moment, whether the ground's textures are read.
    from: Option<(f64, bool)>,
    work: Vec<[u32; 2]>,
    runs: Vec<[u32; 2]>,
}
/// A world's kinds of grass painted: their pictures with their smaller ones, and what each is seen as far off at three slants, measured on them.
struct Painted {
    sizes: Vec<Vec<u8>>,
    seen: Vec<[[f32; 2]; 3]>,
    /// Made again (`regrow`): the world's grass, laid in its block before its pictures are given (none: none grows).
    grass: Option<Option<WorldGrass>>,
}
fn painted(kinds: &[forms::grass::genes::Grass]) -> Painted {
    if kinds.is_empty() {
        return Painted { sizes: Vec::new(), seen: Vec::new(), grass: None };
    }
    let sizes = card_sizes(kinds);
    let each = PER_KIND * WIDE * HIGH * 4;
    let seen = kinds.iter().enumerate().map(|(k, g)| seen_of(g, &sizes[0][k * each..(k + 1) * each])).collect();
    Painted { sizes, seen, grass: None }
}
/// The same, its pictures on the card (none: a world where no grass grows).
struct Laid {
    pictures: Option<Pictures>,
    seen: Vec<[[f32; 2]; 3]>,
    grass: Option<Option<WorldGrass>>,
}
fn laid(device: &wgpu::Device, queue: &draw::writes::Queue, Painted { sizes, seen, grass }: Painted) -> Laid {
    let sizes: Vec<&[u8]> = sizes.iter().map(Vec::as_slice).collect();
    let layers = (seen.len() * PER_KIND) as u32;
    Laid { pictures: (layers > 0).then(|| Pictures::of(device, queue, (WIDE as u32, HIGH as u32, layers), &sizes)), seen, grass }
}
fn slot((i, j): (i32, i32)) -> usize {
    let a = ACROSS as i32;
    (i.rem_euclid(a) * a + j.rem_euclid(a)) as usize
}
impl Meadowed {
    pub fn new(p: &Placed, pool: &Pool) -> Meadowed {
        let half = (ACROSS / 2) as i32;
        let mut steps: Vec<(i32, i32)> = (0..CELLS as i32).map(|k| (k / ACROSS as i32 - half, k % ACROSS as i32 - half)).collect();
        steps.sort_by(|a, b| f64::from(a.0 * a.0 + a.1 * a.1).sqrt().total_cmp(&f64::from(b.0 * b.0 + b.1 * b.1).sqrt()));
        Meadowed {
            off: false,
            hands: (0..HANDS)
                .map(|_| {
                    let room = || Vec::with_capacity(AT_ONCE);
                    (Hand::new(Mowing { asks: room(), made: Vec::with_capacity(AT_ONCE), cards: Vec::with_capacity(AT_ONCE * 256 * 8), ..Mowing::default() }, mown), room())
                })
                .collect(),
            chart: None,
            pictures: Some(Laying::Made(pool.ask(Need::Ahead, {
                let mapped = p.mapped.clone();
                move |_| painted(&mapped.grass().map(|g| g.kinds).unwrap_or_default())
            }))),
            pictured: false,
            forms: None,
            rings: (0..RINGS).map(|_| vec![None; CELLS]).collect(),
            steps,
            wanted: (0..RINGS).map(|_| Vec::with_capacity(CELLS)).collect(),
            from: None,
            work: Vec::with_capacity(RINGS * CELLS),
            runs: Vec::with_capacity(RINGS * CELLS),
        }
    }
    /// Its grass made again from these forms (a Saved read again by a running copy, the code's with it laid over), on the pool: laid in the
    /// world's block, its pictures painted anew and given, its cells' cards worked out again. Kept, to be made again on another card (`again`).
    pub fn regrow(&mut self, p: &Placed, pool: &Pool, forms: Forms) {
        self.forms = Some(forms);
        let mapped = p.mapped.clone();
        self.pictures = Some(Laying::Made(pool.ask(Need::Ahead, move |_| {
            let (f, map) = (&mapped.facts, &mapped.map);
            let g = grass_with(map, &covers_of(map), f.seed, &TreeWorld::of(&f.env, &f.system, &f.body), &forms);
            Painted { grass: Some(g.clone()), ..painted(&g.map(|g| g.kinds).unwrap_or_default()) }
        })));
    }
    /// On another card: its grass made again from the forms last read again, if any (the new card's block has the world's as it was built).
    pub fn again(&mut self, p: &Placed, pool: &Pool) {
        if let Some(forms) = self.forms {
            self.regrow(p, pool, forms);
        }
    }
    /// Its pictures given to the card once they are painted (`played`: on the pool's threads).
    fn painted(&mut self, card: &Card, scene: &mut Scene, played: Option<&Pool>) {
        let Some(asked) = &mut self.pictures else { return };
        match asked.take((&card.device, &card.queue), played, laid) {
            State::Waiting => {}
            State::Failed => self.pictures = None,
            State::Done(Laid { pictures, seen, grass }) => {
                self.pictures = None;
                if let Some(g) = grass {
                    let mut w = *scene.world_block();
                    world::numbers::grass_laid(&mut w, g.as_ref());
                    scene.world_anew(&card.queue, w);
                    self.rings.iter_mut().flatten().flatten().for_each(|c| c.done = false);
                }
                // (A world where no grass grows has none: its grass is never drawn.)
                let Some(pictures) = pictures else { return };
                self.pictured = scene.meadow_pictured(&card.device, pictures).is_ok();
                scene.grass_seen(&card.queue, &seen);
            }
        }
    }
    /// A beat: `chart`, the grass's own, its cells laid on it, and `by`, how far they are moved onto the chart now (world::moment `Under::grass`; on
    /// the card by the frame's `u_unrolled`: shaders/pass/tufts.wgsl, cards_corners.wgsl); `eye`, where it is on the chart now; `high`, how high over its
    /// ground, m; `sight`: whether the eye sees a ball of the chart now; `from`: the year's moment and whether the ground's textures are read (the
    /// cards' numbers are worked out again as these change); `haste`: whether one plays (its pictures then laid on the pool).
    pub fn beat(&mut self, (card, scene, pool): (&Card, &mut Scene, &Pool), p: &Arc<Placed>, ((chart, by), eye, high): ((&Chart, [f64; 2]), [f64; 3], f64), sight: &Sight, (from, haste): ((f64, bool), Haste)) {
        let eye = [eye[0] - by[0], eye[1], eye[2] - by[1]];
        self.painted(card, scene, (haste == Haste::Played).then_some(pool));
        if self.chart != Some(*chart) {
            self.chart = Some(*chart);
            self.rings.iter_mut().for_each(|r| r.fill(None));
        }
        if scene.meadow.grown_old() || self.from.is_none_or(|was| (was.0 - from.0).abs() > 0.002 || was.1 != from.1) {
            self.from = Some(from);
            self.rings.iter_mut().flatten().flatten().for_each(|c| c.done = false);
        }
        // (None on a world where no plant grows, from so high, nor before its pictures are there.)
        let on = !self.off && self.pictured && high < REACH && p.numbers.kit_.y <= 0.5;
        let shown = if on { (0..RINGS).take_while(|r| ring(*r).inner < REACH).count() } else { 0 };
        let shows = |round: &[f64; 4]| sight.shows([round[0] + by[0], round[1], round[2] + by[1]], round[3]);
        let mut told = [[[0f32; 4]; 8]; 2];
        let over = ((high - OVER[0]) / (OVER[1] - OVER[0])).clamp(0.0, 1.0);
        for r in 0..RINGS {
            self.wanted[r].clear();
            self.rings[r].iter_mut().flatten().for_each(|c| c.seen = false);
            if r >= shown {
                continue;
            }
            let of = ring(r);
            let (cell, outer) = (of.cell, 2.0 * of.inner);
            let (i0, j0) = ((eye[0] / cell).floor() as i32, (eye[2] / cell).floor() as i32);
            let comes = if r == 0 { COMES.map(|c| c * (1.0 - over * over * (3.0 - 2.0 * over))) } else { COMES };
            let (near, far) = (of.inner * comes[0], outer.min(REACH));
            for (di, dj) in &self.steps {
                let at = (i0 + di, j0 + dj);
                // (Its nearest and its farthest place from the eye: none of it in the ring, not wanted.)
                let (dx, dz) = (f64::from(at.0) * cell - eye[0], f64::from(at.1) * cell - eye[2]);
                let nearest = (dx.max(0.0).max(-dx - cell).powi(2) + dz.max(0.0).max(-dz - cell).powi(2)).sqrt();
                let farthest = (dx.abs().max((dx + cell).abs()).powi(2) + dz.abs().max((dz + cell).abs()).powi(2)).sqrt();
                if nearest > far || farthest < near {
                    continue;
                }
                match &mut self.rings[r][slot(at)] {
                    Some(c) if c.at == at => c.seen = shows(&c.round),
                    _ => {
                        let middle = [dx + 0.5 * cell, dz + 0.5 * cell];
                        let there = [eye[0] + middle[0] + by[0], eye[2] + middle[1] + by[1]];
                        let first = high < ALOFT || sight.may_see(there, eye[1] - high, middle[0].hypot(middle[1]), 0.8 * cell);
                        self.wanted[r].push((at, first));
                    }
                }
            }
            let ends = if outer < REACH { [outer * GOES, outer] } else { [1e6, 2e6] };
            told[0][r] = [(of.inner * comes[0]) as f32, (of.inner * comes[1]) as f32, ends[0] as f32, ends[1] as f32];
            told[1][r] = [(EACH * r.min(KINDS.len() - 1)) as f32, DEEP[r.min(DEEP.len() - 1)], CUT, 0.0];
        }
        self.taken((card, scene), chart, eye, &shows);
        self.asked(pool, p, chart, shown);
        // (Those in view whose numbers are not worked out are, this frame; then all those in view are drawn, side by side ones together.)
        self.work.clear();
        self.runs.clear();
        for r in 0..shown {
            for (s, c) in self.rings[r].iter_mut().enumerate() {
                let Some(c) = c.as_mut().filter(|c| c.seen) else { continue };
                if !c.done {
                    self.work.push([first(r, s) as u32, each(r) as u32]);
                    c.done = true;
                }
                if !c.done {
                    continue;
                }
                let (at, many) = (first(r, s) as u32, each(r) as u32);
                match self.runs.last_mut() {
                    Some(run) if run[0] + run[1] == at => run[1] += many,
                    _ => self.runs.push([at, many]),
                }
            }
        }
        scene.meadow_told((&card.device, &card.queue), &self.work, &self.runs, &told);
    }
    /// The cells made since, put on the card, but those the eye has gone past or of another chart.
    fn taken(&mut self, (card, scene): (&Card, &mut Scene), chart: &Chart, eye: [f64; 3], shows: &impl Fn(&[f64; 4]) -> bool) {
        let half = (ACROSS / 2) as i32;
        for (hand, at_work) in &mut self.hands {
            let (rings, wanted) = (&mut self.rings, &mut self.wanted);
            let done = hand.take(|room| {
                if room.of.as_ref().is_none_or(|of| of.1 != *chart) {
                    return;
                }
                let mut from = 0;
                for ((r, at), round) in &room.made {
                    let cards = &room.cards[from..from + CARD * each(*r)];
                    from += cards.len();
                    let cell = ring(*r).cell;
                    let off = [(eye[0] / cell).floor() as i32 - at.0, (eye[2] / cell).floor() as i32 - at.1];
                    if off.iter().any(|d| d.abs() > half) {
                        continue;
                    }
                    scene.meadow_cell(&card.queue, (*r, slot(*at)), cards);
                    rings[*r][slot(*at)] = Some(Cell { at: *at, round: *round, done: false, seen: shows(round) });
                }
            });
            if done != At::Working {
                // (One that could not be made waits for no one this beat.)
                at_work.drain(..).for_each(|(r, at)| wanted[r].retain(|w| w.0 != at));
            }
        }
    }
    /// The next ones asked of whoever is free, the rings taking turns, each one's nearest first; those out of the view after all those in it.
    fn asked(&mut self, pool: &Pool, p: &Arc<Placed>, chart: &Chart, shown: usize) {
        let most = self.wanted.iter().map(Vec::len).max().unwrap_or(0);
        for n in 0..self.hands.len() {
            if !self.hands[n].1.is_empty() {
                continue;
            }
            let mut asks = std::mem::take(&mut self.hands[n].1);
            let (hands, wanted) = (&self.hands, &self.wanted);
            let turns = [true, false].into_iter().flat_map(|first| (0..most).flat_map(move |k| (0..shown).map(move |r| (first, k, r))));
            let next = turns.filter_map(|(first, k, r)| wanted[r].get(k).filter(|w| w.1 == first).map(|w| (r, w.0)));
            asks.extend(next.filter(|s| !hands.iter().any(|h| h.1.contains(s))).take(AT_ONCE));
            let told = !asks.is_empty()
                && hands[n].0.ask(pool, Need::UnderTheFeet, |room| {
                    room.of = Some((p.clone(), *chart));
                    room.asks.clone_from(&asks);
                });
            if !told {
                asks.clear();
            }
            self.hands[n].1 = asks;
        }
    }
    /// Whether some cells within reach are still to be made, or its pictures to come.
    pub fn waits(&self) -> bool {
        self.pictures.is_some() || self.wanted.iter().any(|w| !w.is_empty())
    }
}
