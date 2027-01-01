//! A world's trees grown: each of its species at its seven ages, grown and meshed on the pool's threads, put on the card as it comes, its year's look told
//! as the season moves.
use base::jobs::{Asked, Need, Pool, State};
use base::num::{Pad, V2, V3, V4};
use base::bytemuck::Zeroable;
use std::sync::Arc;

use draw::bound::made::{Afar, Dots, Tree};
use draw::pictured::{NEAR_LAYERS, Room};
use draw::trees::Levels;

use crate::laying::{Closing, Laying, beside, gives_way};
use crate::groups::{CONIFERS, PAGES};
use draw::scene::Scene;
use forms::age::AGES;
use forms::mesh::packed::Packed;
use forms::mesh::tree::made_in;
use forms::species::Whole;
use crate::glowing::Glow;
use world::worlds::Placed;

/// One of the pool as its standing ones are listed: its ball in its own frame, whether it lies, how thick its trunk is at its foot (its radius, m), its
/// numbers but for its year's.
pub struct Model {
    pub centre: [f64; 3],
    pub radius: f64,
    pub lies: bool,
    /// Where the far end of what lies of it is, in its own frame, and where a young tree may grow on it (a dead one's: `forms::mesh::packed`).
    pub end: Option<[f64; 3]>,
    pub perch: Option<[f64; 3]>,
    /// How high its top is; how its larger pictures are stretched to fill them.
    pub top: f64,
    pub squash: [f64; 3],
    pub foot: f64,
    /// Where it stands on its ground, each foot's x, z and radius in its own frame, m: a bamboo's clump, each culm of a grove; none: its one trunk
    /// (`foot`), at its middle.
    pub feet: Vec<[f64; 3]>,
    /// Its leaves' box: its middle and half its size each way (none of it finite, it has none).
    pub crown: [f64; 3],
    pub crown_size: [f64; 3],
    numbers: Tree,
}
/// Whether a tree's pictures, made while it bore so many of its leaves, are to be made again now that it bears so many: a twentieth of them more or less, or
/// its first or its last ones.
fn turned(were: f32, are: f32) -> bool {
    (were - are).abs() > 0.05 || (were != are && (were.min(are) <= 0.0 || were.max(are) >= 1.0))
}
/// What a tree's pictures on their way are of: those every tree of the pool has, or the larger ones, in the place of another's (`was`); its layer.
enum Its {
    Small { which: usize, layer: u32 },
    Larger { which: usize, layer: usize, was: Option<usize> },
}
/// A world's pool: each kind's species and the kind whose trees it is drawn as (its own, or another's that has the same); those still being grown; each of
/// the pool that is there, by its kind times seven and its age.
pub struct Grown {
    species: Vec<Option<(Whole, usize)>>,
    asked: Vec<(usize, Laying<Packed, (Packed, Levels)>)>,
    /// The room for its pictures, being made on a job's thread.
    room: Option<Asked<Room>>,
    /// The room another world's had, for these.
    left: Option<Room>,
    models: Vec<Option<Model>>,
    /// The year's moment its looks were last told at.
    told: Option<f64>,
    /// The next of them to be told it, as many as there are once all are; those there since; whether the woods' crowns were read since they were told.
    next: usize,
    fresh: Vec<usize>,
    crowned: bool,
    /// Those whose pictures are still to be made, and each one's layer of them once it has one.
    unpictured: Vec<usize>,
    layers: Vec<Option<u32>>,
    /// Those written, on their way to the card: none is drawn by its own before they go.
    closing: Closing<Its>,
    /// What those drawn by their pictures are told: each of the pool's ball, layer and stretch, each kind's year.
    afar: Box<Afar>,
    /// The larger pictures' layers: which of the pool each holds, the beat it was last wanted at, and how many of its leaves it bears there.
    near: [(Option<usize>, u64, f32); NEAR_LAYERS as usize],
    beat: u64,
    /// Which kind each kind's trees are drawn as; none (the most a number holds) where the world has no such kind.
    own: Arc<[usize]>,
    /// What of each kind glows by night (`world::numbers::glows`).
    glows: Vec<Option<Glow>>,
    /// Its blossoming trees' flowers' colour, its world's own.
    blossom: [f32; 3],
    dots: Box<Dots>,
    /// How many layers the small pictures have for its trees: the groups' pages come after them. How many of those are made; whether all are.
    all: u32,
    pages: usize,
    grouped: bool,
    /// The woods' crowns as its trees' own pictures have them.
    canopy: crate::canopy::Canopy,
    /// How thick each kind's grown trunk is at its foot, its world's own species' (`world::woods::trunk_of`).
    feet: Vec<f32>,
}

/// So many trees' looks told a beat, as the season goes on; how much of a year in one beat is a jump of it.
const A_BEAT: usize = 6;
const JUMPS: f64 = 0.01;
/// Where a dot's picture's cover ends: with one sample a pixel (today's `cut`).
const CUT: f32 = 0.4;

/// A model's numbers, as the card holds them.
pub type Numbers = Tree;

fn three(v: [f64; 3]) -> V3<f32> {
    V3::from(v.map(|c| if c.is_finite() { c as f32 } else { 0.0 }))
}
fn four(v: &[f64]) -> V4<f32> {
    V4::new(v[0] as f32, v[1] as f32, v[2] as f32, v[3] as f32)
}
/// A tree's numbers on the card from its model, but for its year's look (`Grown::looks`): the editor's trees take them so too.
pub fn numbers_of(p: &Packed) -> Tree {
    let none = [V4::new(1.0, 1.0, 1.0, 0.0); 2];
    Tree {
        u_bark: three(p.bark),
        pad0: [0; 1],
        u_barkA: four(&p.barks[0..4]),
        u_barkB: four(&p.barks[4..8]),
        u_barkC: four(&p.barks[8..12]),
        u_blooms: none,
        u_budsOf: [V4::new(0.0, 0.0, 0.0, 0.0); 2],
        u_crown: three(p.crown),
        pad1: [0; 1],
        u_crownSize: three(p.crown_size.map(|v| if v.is_nan() { 0.3 } else { v.max(0.3) })),
        pad2: [0; 1],
        u_fit: four(&p.fit),
        u_fruits: none,
        u_leafA: four(&p.leaf[0..4]),
        u_leafB: four(&p.leaf[4..8]),
        u_leafC: four(&p.leaf[8..12]),
        u_shares: [V4::new(1.0, 0.0, 0.0, 0.0); 2],
        u_toneAs: [Pad { v: V3::from([1.0; 3]), pad: 0.0 }; 2],
        u_toneBs: [Pad { v: V3::from([1.0; 3]), pad: 0.0 }; 2],
    }
}

/// Its leaves' two tones and how many are on, in one half of the planet.
pub(crate) fn toned(numbers: &mut Tree, h: usize, tone: [[f64; 3]; 2], leaves: f64) {
    numbers.u_toneAs[h] = Pad { v: three(tone[0]), pad: 0.0 };
    numbers.u_toneBs[h] = Pad { v: three(tone[1]), pad: 0.0 };
    numbers.u_shares[h].x = leaves as f32;
}
/// What of it glows by night told into its numbers, for both halves of the planet: its year's look leaves it as it is.
pub(crate) fn glowing(numbers: &mut Tree, glow: Option<&Glow>) {
    let [parts, hue] = glow.map_or([0.0; 2], Glow::told);
    for s in &mut numbers.u_shares {
        (s.z, s.w) = (parts, hue);
    }
}
/// A tree's look at this moment of its year told into its numbers (`Grown::looks`; the Ascended Editor's trees stood in rows too): its leaves'
/// tones and how many are on, the north's at `phase` and the south's `later` more; a blossoming tree's flowers, of `blossom`'s colour, a short
/// while before its leaves.
pub fn dress(numbers: &mut Tree, (whole, age): (&Whole, forms::age::Age), (phase, later): (f64, f64), blossom: Option<[f32; 3]>) {
    for (h, at) in [phase, phase + later].into_iter().enumerate() {
        let look = whole.look(at, age);
        // (A palm's fronds are waxed as a kept leaf is, a tree fern's hardly.)
        let wax = match &whole.matter.frond {
            Some(f) if f.make == forms::builds::FrondMake::Lace => 0.1,
            Some(_) => 0.45,
            None => whole.matter.leaf.waxed(whole.matter.kept),
        };
        toned(numbers, h, look.tone, look.leaves);
        numbers.u_shares[h].y = wax as f32;
        // (The small blossoming trees stand in flower a short while, before their leaves, on their buds.)
        if let Some(b) = blossom {
            let share = crate::blossom::flowering(at);
            numbers.u_blooms[h] = V4::new(b[0], b[1], b[2], share);
            numbers.u_budsOf[h] = V4::new(if share > 0.0 { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0);
        }
    }
}

/// A tree grown with its levels on the card.
fn laid(device: &wgpu::Device, _: &draw::writes::Queue, p: Packed) -> (Packed, Levels) {
    let levels = Levels::of(device, [&p.full, &p.mid, &p.far].map(|l| (&l.corners[..], &l.index[..], l.twigs)));
    (p, levels)
}
impl Grown {
    /// Its world's trees asked for, the oldest first: they take the longest.
    pub fn new(p: &Placed, pool: &Pool) -> Grown {
        let trees = p.mapped.trees();
        // (Their broad boughs sag by their world's pull, g: docs/seeded-trees-plan/10, phase 2.)
        let gravity = trees.as_ref().map_or(1.0, |t| t.world.gravity);
        let feet = trees.as_ref().map_or_else(Vec::new, |t| t.foot.to_vec());
        let mut species: Vec<Option<(Whole, usize)>> = Vec::new();
        for (k, (kind, _)) in trees.iter().flat_map(|t| t.species.iter()).enumerate() {
            let Some(whole) = trees.as_ref().and_then(|t| t.wholes.get(k)) else { continue };
            let of = *kind as usize;
            if species.len() <= of {
                species.resize(of + 1, None);
            }
            // (Two kinds may share a species: grown once.)
            let own = species.iter().position(|s| s.as_ref().is_some_and(|s| s.0 == *whole)).unwrap_or(of);
            species[of] = Some((whole.clone(), own));
        }
        let mut asked = Vec::new();
        for age in AGES.iter().rev() {
            for (kind, s) in species.iter().enumerate() {
                let Some((whole, own)) = s else { continue };
                if *own == kind {
                    let (whole, age) = (whole.clone(), *age);
                    asked.push((kind * AGES.len() + age as usize, Laying::Made(pool.ask(Need::Ahead, move |_| made_in(&whole, 0, age, gravity).packed()))));
                }
            }
        }
        let models = (0..species.len() * AGES.len()).map(|_| None).collect();
        let layers = vec![None; species.len() * AGES.len()];
        let mut afar = Box::new(Afar::zeroed());
        afar.u_pool.fill(V4::new(-1.0, -1.0, 0.0, 0.0));
        afar.u_squashes.fill(Pad { v: V3::from([1.0; 3]), pad: 0.0 });
        // (No flower, no fruit: a kind's own are not told yet.)
        afar.u_kindYears.fill(V4::new(1.0, 1.0, 1.0, 0.0));
        let own = species.iter().map(|s| s.as_ref().map_or(usize::MAX, |s| s.1)).collect();
        let blossom = crate::blossom::colour(p);
        // (What glows of them by night, on the worlds where some of what grows does.)
        let glows: Vec<Option<Glow>> = p.mapped.glows().map_or_else(Vec::new, |g| {
            let most = trees.iter().flat_map(|t| &t.shares).reduce(|a, b| if b.1 > a.1 { b } else { a }).map(|s| s.0);
            let of = |kind: usize, w: &Whole| trees.iter().flat_map(|t| &t.species).find(|s| s.0 as usize == kind).and_then(|s| g.tree(s.0, w, most == Some(s.0)));
            // (Two kinds of one species are the one's models: that one's.)
            species.iter().map(|s| s.as_ref().and_then(|(w, own)| of(*own, w))).collect()
        });
        for (kind, g) in glows.iter().enumerate() {
            if let (Some(g), Some(both)) = (g, afar.u_glows.get_mut(2 * kind..2 * kind + 2)) {
                both.fill(V4::from(g.afar()));
            }
        }
        Grown { glows, blossom, species, asked, room: None, left: None, pages: 0, models, told: None, next: 0, fresh: Vec::new(), crowned: false, unpictured: Vec::new(), layers, closing: Closing::default(), afar, near: [(None, 0, 1.0); NEAR_LAYERS as usize], beat: 0, own, dots: Box::new(Dots::zeroed()), all: 0, grouped: false, canopy: Default::default(), feet }
    }
    /// Whether some of its trees are still being grown.
    /// Which layer of the trees' pictures one of the pool has, once made.
    pub fn layer(&self, which: usize) -> Option<u32> {
        self.layers.get(which).copied().flatten()
    }
    /// Whether some of them are still to be grown.
    pub fn grows(&self) -> bool {
        !self.asked.is_empty()
    }
    /// Whether its world has no tree at all, none growing either.
    pub fn treeless(&self) -> bool {
        self.asked.is_empty() && self.models.iter().all(Option::is_none)
    }
    /// How much of them is there (their models, their pictures), how many are growing.
    pub fn come(&self) -> (usize, usize) {
        (self.there(), self.asked.len())
    }
    pub fn waits(&self) -> bool {
        !self.asked.is_empty() || !self.unpictured.is_empty() || !self.closing.is_empty() || (!self.grouped && self.layers.iter().any(Option::is_some)) || self.canopy.waits()
    }
    /// What of it is still to come: which are growing (as `kind * ages + age`), which have no picture yet, whether their groups have theirs.
    pub fn waits_for(&self) -> String {
        let growing: Vec<usize> = self.asked.iter().map(|a| a.0).collect();
        format!("growing {growing:?}, no picture yet {:?}, grouped {}, their colours from afar asked for {}", self.unpictured, self.grouped, self.canopy.waits())
    }
    /// Those grown since it was last asked, onto the card, one of them pictured (`played`: a frame is to be kept, what goes there made on the pool's
    /// threads), or all of them.
    pub fn taken(&mut self, card: (&wgpu::Device, &draw::writes::Queue), scene: &mut Scene, played: Option<&Pool>) {
        // (Played on, one of them put there at a time: a world's thirty at once kept a frame 20 ms from the card's memory.)
        let mut laying = played.is_some() && self.asked.iter().any(|a| a.1.is_laid());
        let mut k = 0;
        while k < self.asked.len() {
            if laying && !self.asked[k].1.is_laid() {
                k += 1;
                continue;
            }
            let (which, state) = (self.asked[k].0, self.asked[k].1.take(card, played.map(|p| (p, Need::Ahead)), laid));
            match state {
                State::Waiting => {
                    laying |= played.is_some() && self.asked[k].1.is_laid();
                    k += 1;
                }
                State::Failed => {
                    self.asked.swap_remove(k);
                }
                State::Done((p, levels)) => {
                    self.asked.swap_remove(k);
                    let mut numbers = numbers_of(&p);
                    glowing(&mut numbers, self.glows.get(which / AGES.len()).and_then(Option::as_ref));
                    scene.tree_given(card.1, which, levels, &numbers);
                    if let Some(Some((whole, _))) = self.species.get(which / AGES.len()) {
                        scene.supple_told(card.1, which, whole.supple(p.top, p.foot, AGES[which % AGES.len()].dead()));
                    }
                    let (centre, radius, crown, crown_size, end, perch) = (p.centre, p.radius, p.crown, p.crown_size, p.end, p.perch);
                    self.models[which] = Some(Model { centre, radius, lies: end.is_some(), end, perch, top: p.top, squash: p.squash, foot: p.foot, feet: p.feet, crown, crown_size, numbers });
                    self.fresh.push(which);
                    self.unpictured.push(which);
                    // (Played on, one a beat: a whole pool grown ahead, a world gone over to by ship's, took 40 ms put there in one.)
                    if played.is_some() {
                        break;
                    }
                }
            }
        }
        // (Its pictures from all sides: one tree's a call in play, once what makes them is there.)
        self.closed(card.1);
        while self.pictured(card, scene, played) && played.is_none() {}
        self.group(card, scene, played.is_some());
        self.crowned |= self.canopy.taken(card, scene, played);
    }
    /// Those of its pictures that are closed sent with this frame, and drawn by from it on.
    fn closed(&mut self, queue: &draw::writes::Queue) {
        while let Some(its) = self.closing.sent(queue) {
            match its {
                Its::Small { which, layer } => {
                    self.layers[which] = Some(layer);
                    if which < self.afar.u_pool.len()
                        && let Some(Some(m)) = self.models.get(which)
                    {
                        self.afar.u_spheres[which] = V4::new(m.centre[0] as f32, m.centre[1] as f32, m.centre[2] as f32, m.radius as f32);
                        self.afar.u_pool[which] = V4::new(layer as f32, -1.0, m.top as f32, if m.lies { 1.0 } else { 0.0 });
                        self.afar.u_squashes[which] = Pad { v: three(m.squash), pad: 0.0 };
                    }
                }
                Its::Larger { which, layer, was } => {
                    if let Some(was) = was {
                        self.afar.u_pool[was].y = -1.0;
                    }
                    self.afar.u_pool[which].y = layer as f32;
                }
            }
        }
    }
    /// One tree's pictures made, if one has none and they can be.
    fn pictured(&mut self, card: (&wgpu::Device, &draw::writes::Queue), scene: &mut Scene, played: Option<&Pool>) -> bool {
        if let Some(which) = self.unpictured.last().copied().filter(|_| played.is_none() || !self.closing.is_full())
            && let Some(Some(m)) = self.models.get(which)
        {
            let layer = (self.layers.iter().flatten().count() + self.closing.of().filter(|i| matches!(i, Its::Small { .. })).count()) as u32;
            self.all = (self.species.iter().flatten().count() * AGES.len()) as u32;
            // (The room for them all first: some 400 MB of the card's; the world left had it already, or it is made.)
            if !scene.has_trees_room() && let Some(room) = self.left.take().filter(|r| r.holds(self.all + PAGES as u32)) {
                scene.trees_room(card.0, room);
                if played.is_some() {
                    return false;
                }
            }
            if let Some(pool) = played.filter(|_| !scene.has_trees_room()) {
                let (device, queue, layers) = (card.0.clone(), card.1.clone(), self.all + PAGES as u32);
                match self.room.get_or_insert_with(|| beside(pool, Need::Ahead, move || Room::of(&device, layers, gives_way).blank(&device, &queue, gives_way))).take() {
                    State::Waiting => {}
                    State::Done(room) => {
                        self.room = None;
                        scene.trees_room(card.0, room);
                    }
                    State::Failed => self.room = None,
                }
                return false;
            }
            if let Some(orders) = scene.tree_pictured(card.0, (which, layer, false), self.all + PAGES as u32, (m.centre, m.radius), ([1.0; 3], 1.0)) {
                self.closing.ask(played, Its::Small { which, layer }, orders);
                self.unpictured.pop();
                if played.is_none() {
                    self.closed(card.1);
                }
                return true;
            }
        }
        false
    }
    /// The room the world left had for its trees' pictures, its scene drawing no more; that room, where these never needed it.
    pub fn room_given(&mut self, room: Option<Room>) {
        self.left = room;
    }
    pub fn room_spare(&mut self) -> Option<Room> {
        self.left.take()
    }
    /// Each tree's look at this moment of its year, the north's and the south's `later` more: told again as the season goes on, a few a beat (`all`: at
    /// once), all of them in one beat where the year jumps. (Every tree was told anew as one more was there: 13 to 24 ms of a frame, 2026-12-25.)
    pub fn looks(&mut self, queue: &draw::writes::Queue, scene: &Scene, (phase, later): (f64, f64), all: bool) {
        let gone = self.told.map_or(0.0, |t| (t - phase).abs());
        let (begins, jumps) = (self.told.is_none() || gone >= 1e-4 && self.next >= self.models.len(), gone > JUMPS);
        if begins || jumps {
            (self.told, self.next) = (Some(phase), 0);
        }
        let most = if all || jumps { usize::MAX } else { A_BEAT };
        for which in self.fresh.split_off(self.fresh.len().saturating_sub(most)) {
            self.dressed(queue, scene, which, (phase, later));
        }
        let to = self.next.saturating_add(most).min(self.models.len());
        for which in self.next..to {
            self.dressed(queue, scene, which, (phase, later));
        }
        self.next = to;
        if !(begins || jumps || core::mem::take(&mut self.crowned)) {
            return;
        }
        let species = &self.species;
        let look = |at: f64, kind: usize| species.get(kind).and_then(Option::as_ref).map(|s| s.0.look(at, AGES[2]));
        self.canopy.tell(&look, phase, later);
    }
    /// One of its trees told its look then.
    fn dressed(&mut self, queue: &draw::writes::Queue, scene: &Scene, which: usize, (phase, later): (f64, f64)) {
        let (Some(Some(m)), Some(Some((whole, _)))) = (self.models.get_mut(which), self.species.get(which / AGES.len())) else { return };
        let blossoms = which / AGES.len() == self.own.get(crate::blossom::KIND).copied().unwrap_or(usize::MAX);
        dress(&mut m.numbers, (whole, AGES[which % AGES.len()]), (phase, later), blossoms.then_some(self.blossom));
        scene.tree_told(queue, which, &m.numbers);
    }
    /// The far trees' groups' pictures, once every tree of the pool has its own: made from them, all of them or, played on, a page a beat.
    fn group(&mut self, card: (&wgpu::Device, &draw::writes::Queue), scene: &mut Scene, played: bool) {
        if self.grouped || !self.asked.is_empty() || !self.unpictured.is_empty() || self.closing.of().any(|i| matches!(i, Its::Small { .. })) || self.layers.iter().all(Option::is_none) {
            return;
        }
        let tree = |kind: usize, age: usize| {
            let which = self.own.get(kind).copied().filter(|o| *o != usize::MAX)? * AGES.len() + age;
            let (m, layer) = (self.models.get(which)?.as_ref()?, self.layers.get(which).copied().flatten()?);
            Some((m.centre, m.radius, layer))
        };
        let to = if played { (self.pages + 1).min(PAGES) } else { PAGES };
        let pages: Vec<_> = (self.pages..to).map(|p| crate::groups::page(p, &tree)).collect();
        if scene.trees_grouped(card, self.all + self.pages as u32, &pages) {
            self.pages = to;
        }
        self.grouped = self.pages >= PAGES;
        if self.grouped {
            self.canopy.ask(card, scene, self.living(), !played);
        }
    }
    /// Each kind's living trees for the crowns' reading: its kind, its ball's radius, its layer of the small pictures.
    fn living(&self) -> Vec<(usize, f64, u32)> {
        let mut trees = Vec::new();
        for (kind, own) in self.own.iter().enumerate().filter(|(_, o)| **o != usize::MAX) {
            for age in AGES.iter().filter(|a| !a.dead()) {
                let which = own * AGES.len() + *age as usize;
                if let (Some(Some(m)), Some(Some(layer))) = (self.models.get(which), self.layers.get(which)) {
                    trees.push((kind, m.radius, *layer));
                }
            }
        }
        trees
    }
    /// How many of the pool are there, with their pictures: a number that changes as they come.
    pub fn there(&self) -> usize {
        self.models.iter().flatten().count() + self.layers.iter().flatten().count() + usize::from(self.grouped)
    }
    /// The woods' crowns as its trees' pictures have them.
    pub fn canopy(&mut self) -> &mut crate::canopy::Canopy {
        &mut self.canopy
    }
    /// Whether one of the pool has its larger pictures now: only then is it drawn by them.
    pub fn near(&self, which: usize) -> bool {
        self.afar.u_pool.get(which).is_some_and(|p| p.y >= 0.0)
    }
    /// Those of the pool standing nearest among the trees past their middle level, nearest first (no more than there are layers): each wanted this beat;
    /// the first that has no larger pictures given the layer wanted least lately, and made (`all`: every one of them now), or made again once it bears
    /// others of its leaves than they show (`south`: the half of the planet one is on, by whose season they are).
    pub fn want(&mut self, card: (&wgpu::Device, &draw::writes::Queue, &Pool), scene: &mut Scene, wanted: &[usize], (all, south): (bool, bool)) {
        self.beat += 1;
        for which in wanted.iter().take(NEAR_LAYERS as usize) {
            if let Some(l) = self.near.iter_mut().find(|l| l.0 == Some(*which)) {
                l.1 = self.beat;
            }
        }
        let played = (!all).then_some(card.2);
        if played.is_some() && self.closing.is_full() {
            return;
        }
        for which in wanted.iter().copied().take(NEAR_LAYERS as usize) {
            let Some(leaves) = self.leaves(which, south).filter(|_| self.layers.get(which).copied().flatten().is_some()) else { continue };
            let its = self.near.iter().position(|l| l.0 == Some(which));
            if its.is_some_and(|l| !turned(self.near[l].2, leaves)) {
                continue;
            }
            let Some(Some(m)) = self.models.get(which) else { continue };
            let Some(layer) = its.or_else(|| (0..self.near.len()).min_by_key(|l| self.near[*l].1).filter(|l| self.near[*l].1 < self.beat)) else { return };
            let Some(orders) = scene.tree_pictured(card.0, (which, layer as u32, true), 0, (m.centre, m.radius), (m.squash, leaves)) else { return };
            self.closing.ask(played, Its::Larger { which, layer, was: self.near[layer].0 }, orders);
            self.near[layer] = (Some(which), self.beat, leaves);
            if all {
                self.closed(card.1);
            }
            if !all {
                return;
            }
        }
    }
    /// How many of its leaves one of the pool bears now, those that are flowers among them, in the north or the south (a dead one, no leaf); not told yet, none.
    fn leaves(&self, which: usize, south: bool) -> Option<f32> {
        if AGES[which % AGES.len()].dead() {
            return Some(0.0);
        }
        let at = which / AGES.len() * 2 + usize::from(south);
        let look = self.afar.u_looks.get(at).filter(|l| l.x + l.y + l.z > 0.0)?;
        let years = self.afar.u_kindYears.get(at * 2..at * 2 + 2)?;
        Some(look.w.max(years[0].w + years[1].w).min(1.0))
    }
    /// How high over its foot each of the pool reaches at the most, in its size's metres (its ball's top); not grown yet, NaN.
    pub fn tops(&self) -> Arc<[f64]> {
        self.models.iter().map(|m| m.as_ref().map_or(f64::NAN, |m| m.centre[1] + m.radius)).collect()
    }
    /// How tall each of the pool stands, as its bend is drawn (`bent.rs` `tall`), in its size's metres: its top; one that lies, 0; not grown yet, NaN.
    pub fn heights(&self) -> Arc<[f64]> {
        self.models.iter().map(|m| m.as_ref().map_or(f64::NAN, |m| if m.lies { 0.0 } else { m.top })).collect()
    }
    pub fn own(&self) -> Arc<[usize]> {
        self.own.clone()
    }
    /// What those seen as dots are told of their own: the window's size, px; each kind's crown's colour on the whole, its firs' or its broadleaves' as
    /// the land has them from a little up (till they are read off its own pictures).
    pub fn dots(&mut self, queue: &draw::writes::Queue, scene: &Scene, window: [f32; 2]) {
        (self.dots.u_window, self.dots.u_cut, self.dots.u_groupPage) = (V2::new(window[0], window[1]), CUT, self.all.cast_signed());
        for (kind, tone) in self.dots.u_kindTones.iter_mut().enumerate() {
            // (Its crown's colour on the whole from a little up, off its own pictures; before they are read, its sort's as the land has it.)
            *tone = self.canopy.kind(kind).map_or(scene.numbers().u_crowns[if CONIFERS.contains(&kind) { 1 } else { 5 }], V4::from);
        }
        scene.trees_dots(queue, &self.dots);
    }
    /// What those drawn by their pictures are told this beat: `zoom`, how big a tree is seen; `reach`, how far trees are drawn, `models`, how far as their models, m; each kind's look at
    /// this moment of its year.
    pub fn afar(&mut self, queue: &draw::writes::Queue, scene: &Scene, (zoom, reach, models): (f64, f64, f64), (phase, later): (f64, f64)) {
        (self.afar.u_zoom, self.afar.u_reach, self.afar.u_models) = (zoom as f32, reach as f32, models as f32);
        for (kind, s) in self.species.iter().enumerate() {
            let Some((whole, _)) = s else { continue };
            for (h, at) in [phase, phase + later].into_iter().enumerate() {
                // (A living one's: the dead of its kind have no leaf in their pictures.)
                let look = whole.look(at, AGES[AGES.len() / 2]);
                let mean: [f64; 3] = core::array::from_fn(|k| (look.tone[0][k] + look.tone[1][k]) / 2.0);
                if let Some(l) = self.afar.u_looks.get_mut(kind * 2 + h) {
                    *l = V4::new(mean[0] as f32, mean[1] as f32, mean[2] as f32, look.leaves as f32);
                }
                // (Its flowers now, for its pictures and its dots: so many of its leaves' pixels.)
                if let Some(l) = self.afar.u_kindYears.get_mut((kind * 2 + h) * 2).filter(|_| kind == crate::blossom::KIND) {
                    *l = V4::new(self.blossom[0], self.blossom[1], self.blossom[2], crate::blossom::flowering(at));
                }
            }
        }
        scene.trees_afar(queue, &self.afar);
    }
    /// Whether a tree of the pool is a dead one.
    pub fn dead(&self, tree: usize) -> bool {
        forms::age::AGES[tree % forms::age::AGES.len()].dead()
    }
    /// Whether one of its kinds glows by night, and what of a tree of the pool does.
    pub fn glows(&self) -> bool {
        self.glows.iter().any(Option::is_some)
    }
    pub fn glow(&self, tree: usize) -> Option<&Glow> {
        self.glows.get(tree / AGES.len())?.as_ref()
    }
    /// How thick each kind's grown trunk is at its foot, its world's own species' (none: by hand): `world::woods::trunk_of`.
    pub fn feet(&self) -> &[f32] {
        &self.feet
    }
    /// The one of the pool a standing tree is drawn as (its kind's species may be another kind's), and its model, once it is there.
    pub fn model(&self, tree: usize) -> Option<(usize, &Model)> {
        let (_, own) = self.species.get(tree / AGES.len())?.as_ref()?;
        let which = own * AGES.len() + tree % AGES.len();
        Some((which, self.models.get(which)?.as_ref()?))
    }
}

#[cfg(test)]
mod tests {
    use super::turned;

    #[test]
    fn a_trees_pictures_follow_its_leaves() {
        // (In full leaf all year, or as bare as before, or some hundredth of its leaves fewer: as they are.)
        assert!([(1.0, 1.0), (0.0, 0.0), (0.5, 0.52)].iter().all(|(a, b)| !turned(*a, *b)));
        // (Its first leaves turned, a good part of them fallen, the last one gone, the first one out.)
        assert!([(1.0, 0.99), (0.5, 0.42), (0.03, 0.0), (0.0, 0.01)].iter().all(|(a, b)| turned(*a, *b)));
    }
}
