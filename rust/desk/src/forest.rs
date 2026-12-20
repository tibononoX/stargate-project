//! A world's trees in its view: its pool grown (`pool.rs`); each beat, those standing near enough to be drawn by their corners, each at the level its size on
//! the screen asks for.
use base::jobs::Pool;
use draw::scene::Scene;
use draw::trees::{Run, Stood};
use world::moment::{At, Chart};
use world::pieces::Seen;
use world::woods::Woods;
use world::worlds::Placed;

use crate::card::Card;
use crate::pool::Grown;

/// A tree's level goes by its size on the screen: these are a grown tree's own, some 10 m from its middle to its ends, seen so many pixels to a metre a
/// metre away: in full to so far, m, then its middle level, each fading into the next over so much.
const SEEN_AT: f64 = 900.0;
const LEVEL_AT: [f64; 2] = [18.0, 60.0];
const FADE_OVER: [f64; 2] = [6.0, 12.0];
/// How big a tree is seen at its own size: of so many m, no less and no more than these.
const SEEN_BIG: [f64; 3] = [10.0, 0.4, 1.1];
/// A tree's own size at the most: its model's times this.
const BIGGEST: f64 = 0.75 + 0.45;
/// Past its middle level a tree is drawn by its pictures, till it is a dot: from so far, over so much (today's `DOTS`).
const PICTURED: [f64; 2] = [400.0, 80.0];
/// How far trees are drawn, m (today's `detail.trees`); those the processor lists, no farther than its tiles are kept.
const REACH: f64 = 6500.0;

pub struct Forest {
    grown: Grown,
    woods: Woods,
    stood: Vec<Stood>,
    runs: Vec<Run>,
    /// Those listed this beat, before they are sorted by tree and level: kept from beat to beat, so that none asks for memory.
    lists: Vec<(usize, bool, Stood)>,
    /// Those farther, drawn by their pictures.
    far: Vec<Stood>,
    /// How near the nearest of each of the pool stands among them, m; and those, the nearest first.
    nearest: Vec<f64>,
    wanted: Vec<usize>,
}

impl Forest {
    pub fn new(p: &Placed, pool: &Pool) -> Forest {
        Forest { grown: Grown::new(p, pool), woods: Woods::new(p.mapped.map.size), stood: Vec::new(), runs: Vec::new(), lists: Vec::new(), far: Vec::new(), nearest: Vec::new(), wanted: Vec::new() }
    }
    /// Whether some of its trees are still being grown; those grown since, onto the card.
    pub fn waits(&self) -> bool {
        self.grown.waits()
    }
    pub fn layer(&self, which: usize) -> Option<u32> {
        self.grown.layer(which)
    }
    pub fn taken(&mut self, card: &Card, scene: &mut Scene) {
        self.grown.taken((&card.device, &card.queue), scene);
    }

    /// A beat: `eye`, where it is on the chart (x, its height, z); `focal`, a metre's pixels a metre away; `phase`, its north's year from its spring's
    /// equinox, the south's `later` more; `all`: every tile near made now, none left for later.
    pub fn beat(&mut self, (card, scene): (&Card, &mut Scene), p: &Placed, (at, chart, seen): (&At, &Chart, &Seen), focal: f64, (phase, later): (f64, f64), all: bool) {
        self.grown.taken((&card.device, &card.queue), scene);
        self.grown.looks(&card.queue, scene, phase, later);
        let zoom = SEEN_AT / focal.max(1.0);
        let most = (LEVEL_AT[1] + FADE_OVER[1] / 2.0) * BIGGEST * SEEN_BIG[2] / zoom;
        // (By their pictures as far as these are drawn, or as trees are: the nearer of the two.)
        let reach = REACH.min((PICTURED[0] + PICTURED[1]) * BIGGEST * SEEN_BIG[2] / zoom);
        self.woods.hold(p, at.up, reach + 2.0, if all { 99 } else { 1 });
        let [ex, ez] = chart.flat(at.up, p.globe.radius);
        let eye = [ex, at.y, ez];
        // (The eye's axes and the chart's there, both in the gate's land's frame: a ball of the chart told in the eye's.)
        let frame = chart.frame(at.up);
        let in_view = |c: [f64; 3], r: f64| {
            let rel: [f64; 3] = core::array::from_fn(|k| c[k] - eye[k]);
            let way: [f64; 3] = core::array::from_fn(|k| frame[0][k] * rel[0] + frame[1][k] * rel[1] + frame[2][k] * rel[2]);
            let local = seen.axes.map(|a| a[0] * way[0] + a[1] * way[1] + a[2] * way[2]);
            seen.sides.iter().all(|s| s[0] * local[0] + s[1] * local[1] + s[2] * local[2] + s[3] >= -r * (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt())
        };
        let mut lists = std::mem::take(&mut self.lists);
        lists.clear();
        self.far.clear();
        self.nearest.clear();
        for t in self.woods.standing() {
            let Some((which, m)) = self.grown.model(t.tree) else { continue };
            let ([x, z], lean) = t.on(p, chart);
            let (c, s) = (t.turn.cos(), t.turn.sin());
            let middle = [x + (m.centre[0] * c - m.centre[2] * s) * t.size, t.foot + m.centre[1] * t.size, z + (m.centre[0] * s + m.centre[2] * c) * t.size];
            let off = (0..3).map(|k| (middle[k] - eye[k]) * (middle[k] - eye[k])).sum::<f64>().sqrt();
            if off > reach || !in_view(middle, m.radius * t.size) {
                continue;
            }
            let far = off * zoom / (t.size * (m.radius / SEEN_BIG[0]).clamp(SEEN_BIG[1], SEEN_BIG[2]));
            let stood = |from: f64, to: f64| Stood {
                place: [x as f32, t.foot as f32, z as f32, t.size as f32],
                how: [t.turn as f32, t.light as f32, from as f32, to as f32],
                how2: [if m.lies { 1.0 } else { 0.0 }, if t.south { 1.0 } else { 0.0 }, lean[0] as f32, lean[1] as f32],
                which: which as u32,
            };
            // (By its pictures from where its middle level gives way: the card fades it in, and out where trees end.)
            if far > LEVEL_AT[1] - FADE_OVER[1] / 2.0 {
                if self.nearest.len() <= which {
                    self.nearest.resize(which + 1, f64::INFINITY);
                }
                self.nearest[which] = self.nearest[which].min(off);
            }
            if far > LEVEL_AT[1] - FADE_OVER[1] / 2.0 && self.grown.near(which) {
                let l = (lean[0] * lean[0] + 1.0 + lean[1] * lean[1]).sqrt();
                self.far.push(Stood {
                    place: [x as f32, t.foot as f32, z as f32, t.size as f32],
                    how: [t.turn as f32, t.light as f32, t.chance as f32, t.thick as f32],
                    how2: [(-lean[0] / l) as f32, (1.0 / l) as f32, (-lean[1] / l) as f32, if t.south { 1.0 } else { 0.0 }],
                    which: which as u32,
                });
            }
            if off > most {
                continue;
            }
            // (One level, or two through a fade: the one going and the one coming take the other's pixels.)
            let fades = |k: usize| ((far - (LEVEL_AT[k] - FADE_OVER[k] / 2.0)) / FADE_OVER[k]).clamp(0.0, 1.0);
            let (full, mid) = (fades(0), fades(1));
            if full < 1.0 {
                lists.push((which, false, stood(full, 1.0)));
            }
            if full > 0.0 && mid < 1.0 {
                lists.push((which, true, stood(if full < 1.0 { 0.0 } else { mid }, if full < 1.0 { full } else { 1.0 })));
            }
        }
        lists.sort_unstable_by_key(|l| (l.0, l.1));
        self.stood.clear();
        self.runs.clear();
        for (which, mid, s) in lists.iter().copied() {
            match self.runs.last_mut() {
                Some(r) if r.tree == which && r.mid == mid => r.count += 1,
                _ => self.runs.push(Run { tree: which, mid, first: self.stood.len() as u32, count: 1 }),
            }
            self.stood.push(s);
        }
        self.lists = lists;
        scene.trees.stand(&card.device, &card.queue, &self.stood, &self.runs);
        scene.trees.stand_far(&card.device, &card.queue, &self.far);
        // (Their larger pictures for those standing nearest: one more a beat; drawn by them from the beat after.)
        self.wanted.clear();
        self.wanted.extend((0..self.nearest.len()).filter(|w| self.nearest[*w].is_finite()));
        let nearest = &self.nearest;
        self.wanted.sort_unstable_by(|a, b| nearest[*a].total_cmp(&nearest[*b]));
        self.grown.want((&card.device, &card.queue), scene, &self.wanted, all);
        self.grown.afar(&card.queue, scene, zoom, REACH, (phase, later));
    }
}
