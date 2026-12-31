//! A world's pieces of land round an eye: kept as long as they are of use, each in a slot of its own, on the card too.
use core::cmp::Ordering::Equal;

use base::cache::{Cache, Found, Place, Told};
use base::num::{Pad, V2, V3 as Three, V4};
use base::sums::round;

use super::bounds::{Bounds, LIFT};
use super::nodes::{Choice, Detail, Drawn, GRID, Held, Hiding, LEAF, Node, Ranges, Shapes, share_for, side_of, spacing_of};
use super::shade::{FINEST, chosen};
use crate::given::{Frame, Lattices};
use crate::map::ways::{V3, aside, dot, long};
use crate::patch::held::under_at;
use crate::patch::read::exact_of;
use crate::patch::{Globe, Middle, fires};
use crate::tiles::{LEVELS, TileKey};
use crate::worlds::{Placed, Squares};

/// How many pieces are held, at most as many as the card's lists have room for.
pub const ROOM: usize = 1024;
/// How many a world drawn beside another's holds room for at first (`Land::beside`): seed 107's moons, seen from 28 to 3,000 km, used 50 to 227.
pub const BESIDE_ROOM: usize = 256;
/// How long a new piece takes to come from its parent's shape to its own, s.
const FADE: f64 = 0.6;
/// The most a wall hangs from a quarter's edge, m.
const HUNG_MOST: f64 = 5500.0;
/// How many pieces and pages an eye on the ground has, about (world 3000's: 593 and 514).
const USUAL: usize = 1000;
/// The most the land rises or falls from a piece's middle on the sphere, m: for how near it may come.
const REACHES: f64 = 12_000.0;
/// The finest piece whose slopes hold no more than its big forms, m: coarser ones are drawn by the far part of the land's program.
const BIG_FORMS: f64 = 70.0;
/// From this depth on, a piece's places on the map are worked out here, in 64 bits: what is walked on is what is drawn.
const EXACT_FROM: usize = 13;
/// How many pieces that wait are looked at in a beat.
const LOOKED: usize = 24;
/// Pages held at the most (`Detail::pages`), as many as the card has layers for; one more finely cut than this, m between its slopes, has nothing left to be kept (a pixel's relief fades in
/// from 70 m: pages.wgsl).
pub const PAGES: usize = 1024;
const PAGED: f64 = 79.0;
/// Drawn so many times finer than on the ground by today's detail (from high up, `FINER_FROM`; by the player's own setting), a page holds a whole piece, not one of
/// its quarters: each is then about half as wide on the screen, so its half of a page's points are as many to a pixel. Four times fewer are wanted: a page a
/// quarter, twice as many as there is room for were from 12 km up, and the ground under the eye had none. Back to the quarters' a little under.
const WHOLE_FROM: f64 = 1.75;
const WHOLE_TO: f64 = 1.6;
/// So coarse pieces are as wide as the screen's third from space: a page of theirs would be coarser than its pixels.
const COARSE: usize = 2;
/// From high up its mesh is finer than its detail says, by as many times as the eye is higher than this, m, up to `Detail::high`: from there the land's light and
/// shade are those of its mesh, whose points were some ten pixels apart; near the ground its pixels have slopes of their own.
const FINER_FROM: f64 = 500.0;
/// One drawn beside another's is not, till it has all its room: then a little more each beat, so that no step shows.
const FINER_BY: f64 = 1.01;
/// How much what stands in the light's way out of sight is worth holding: less than all that is seen.
const SHADES: f32 = 1.0;
/// Pages are made whole for an eye within so many times the reach of the coarsest depth that has them (`Land::pages_soon`): ahead.
const SOON: f64 = 1.25;
/// How far from under the eye a volcano's lava is painted, m.
const FIRES_SEEN: f64 = 600_000.0;

impl Place for Node {
    fn above(self) -> Option<Node> {
        self.parent()
    }
}

/// The ground a page holds: a quarter's of a piece, told by the piece that would be drawn in its place, were it cut; or a piece's whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Paged {
    at: Node,
    whole: bool,
}
impl Paged {
    /// The piece over whose mesh its relief is told.
    fn over(self) -> Option<Node> {
        if self.whole { Some(self.at) } else { self.at.parent() }
    }
    /// Those a quarter (`part`) reads: over its own piece's mesh, and over the one that piece turns into.
    fn read_by(part: Node, whole: bool) -> [Option<Paged>; 2] {
        let n = part.parent();
        let up = n.and_then(Node::parent);
        if whole { [n, up].map(|at| at.map(|at| Paged { at, whole })) } else { [Some(part), n.filter(|_| up.is_some())].map(|at| at.map(|at| Paged { at, whole })) }
    }
}
impl Place for Paged {
    fn above(self) -> Option<Paged> {
        Some(Paged { at: self.at.parent()?, ..self })
    }
}

/// A quarter of a piece as it is drawn: its piece's middle on the cube and its depth (with its fires); a step along and which quarter; a step across and how far
/// it has come; from the eye to its middle on the sphere, m, and its slot with its parent's.
pub type Quarter = [f32; 16];

/// A piece's own frame: its middle on the cube, a step along and across, the gate's frame.
#[derive(Clone, Copy, Debug)]
struct Piece {
    middle: V3,
    along: V3,
    across: V3,
    /// When it was made, s; which of the fires that are near lie on it, of which list.
    since: f64,
    fires: (u32, u32),
}
impl Piece {
    fn new(globe: &Globe, n: Node, since: f64) -> Piece {
        let h = f64::from(GRID / 2);
        let middle = n.point(h, h);
        let step = |a, b| globe.from_map(core::array::from_fn(|k| n.point(a, b)[k] - middle[k]));
        Piece { middle: globe.from_map(middle), along: step(h + 1.0, h), across: step(h, h + 1.0), since, fires: (0, 0) }
    }
}

/// An eye on a world: the way to it (the gate's frame), how high over the gate's ground, m, over what ground; its axes there (right, up, back), and the sides of
/// what it sees (inside where a·x + b·y + c·z + d is not under 0, from the eye, in its axes).
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub up: V3,
    pub high: f64,
    pub ground: f64,
    pub axes: [V3; 3],
    pub sides: [[f64; 4]; 4],
    /// How wide a pixel is in the middle of what it sees, radians.
    pub pixel: f64,
}
/// A piece to be made, in which slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Making {
    pub node: Node,
    pub slot: u32,
}

/// A page to be made: a quarter of a piece, as it would be drawn, or its four, a fourth of the page each; its place among the pages.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paging {
    pub quarters: [Quarter; 4],
    pub parts: u32,
    pub layer: u32,
}
/// Where a quarter reads its finer relief: its own page and its parent's, each one number: the page, counted from 1 (0: none yet), how many times larger than
/// the quarter the ground it holds (3 bits: 2 to that), whether it is told over that very mesh, its own or its parent's (1 bit: else a coarser one's, till it is
/// made), and which part of it the quarter is, across and up (8 bits each). `bound.wgsl` `pagedAt_` reads it.
pub type Pages = [u32; 2];

/// Which program draws a quarter first: the near part's, the far part's, the coarsest pieces'.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Near,
    Far,
    Coarse,
}

pub struct Land {
    /// Its lowest and its highest ground, by the piece.
    pub bounds: Bounds,
    held: Cache<Node, Piece>,
    /// A quarter's finer relief, kept once worked out (docs/rust-plan/03, The land's surface): by the piece that would be drawn in its place, were it cut.
    pages: Cache<Paged, ()>,
    /// Whether a piece's whole a page, not a quarter's (`WHOLE_FROM`).
    whole: bool,
    /// How many depths have any, for their slopes: past them a piece's own hold all that can be seen. One more has them for its height, its mesh's
    /// points being twice as far apart as its slopes.
    paged: usize,
    /// Whether its scene holds its pages (`hold_pages`); how high over the ground under it an eye may want one soon, m (`pages_soon`).
    pages_held: bool,
    pages_from: f64,
    /// Beats it would have wanted a page it did not hold: none, if `pages_soon` is told in time.
    pages_missed: u32,
    detail: Detail,
    share: f64,
    /// Held there, whatever room it wants (`hold_share`).
    share_held: Option<f64>,
    /// How many times finer from so high (`FINER_FROM`), and at the most for now.
    finer: f64,
    finest: f64,
    ranges: (f64, Ranges),
    drawn: Vec<Drawn>,
    shapes: Shapes,
    missing: Vec<(Node, f64)>,
    boxed: Vec<Drawn>,
    /// All its shadow goes through to come to them, they among them: a piece not held on is made again, and what comes from it.
    through: Vec<Node>,
    /// What its shadow lacks, out of the eye's sight.
    shading: Vec<(Node, f64)>,
    reads: Vec<TileKey>,
    sorted: Vec<(Part, f64, Node)>,
    /// The pieces drawn, as they come: which quarters, their numbers but for which it is; and their order, the nearest first.
    placed: Vec<(Drawn, Quarter)>,
    order: Vec<(Part, f64, [f32; 3], u32)>,
    /// What is drawn this beat, the near part of the land's program first, `near` of them; each part's nearest first.
    pub quarters: Vec<Quarter>,
    pub near: usize,
    /// How many of them, from the first, have pages of their finer relief.
    pub fine: usize,
    /// How far round the ground under the eye none of the coarsest pieces lies, m (under 0: they are under it): what is painted of the near ground
    /// is painted from the others alone.
    pub clear: f64,
    /// How far walls hang from its quarters' edges, m: over any gap between a fine one and a coarse one that stands in for what is not made yet, or one that still turns into its own shape
    /// (ticket 162). None once all has come.
    pub hung: f64,
    /// How far off the eye its water is drawn apart from its bed, m (`moment::waves::Waves::reach`).
    pub apart: f64,
    /// Where each of them reads its finer relief, in the same order.
    pub pages_of: Vec<Pages>,
    /// Goes up as a piece is made that its own shadow is drawn from.
    pub broad: u32,
    /// The same, of those the far air's shadow is drawn from (`in_wide_box`).
    pub(super) wide: u32,
    /// What is to be made before it is drawn: pieces, then pages.
    pub making: Vec<Making>,
    pub paging: Vec<Paging>,
    /// Whether the card lacks what makes them yet (a page's programs come one by one: draw's `Scene::lacks_land`): none is to be made till then. Told to
    /// it and not made, one was held as made for good: flat white ground (2026-12-23).
    pub lacks: bool,
    /// Whether a beat may take as long as it needs, nothing of it being seen (a loading screen's): more made in each.
    pub hurried: bool,
    /// How many pages one that is seen may have made (`PAGING`; fewer where the card cannot follow).
    pub paged_most: usize,
    /// No room left for the pieces its shadow lacks: they are not asked for.
    crowded: bool,
    /// How many pieces the eye goes through, and its shadow past those or lacks, the last beat.
    asked_for: [usize; 2],
    /// To what share of the distances it has near the ground its shadow asks for pieces out of sight, for want of room.
    shade_share: f64,
    /// Its last beat's time, s: when its pieces were made is told by the same clock, and by no other.
    now: f64,
    /// The map's squares the pieces that wait are made from.
    pub wanted: Vec<TileKey>,
    /// The land baked for afar: which pages, baked from which squares, this beat (afar.rs).
    pub afar: super::afar::Afar,
    burning: Burning,
}
/// The fires whose ground is seen, the nearest, till the eye is far from where they were looked for.
#[derive(Default)]
struct Burning {
    near: fires::Few,
    from: V3,
    reach: f64,
    count: u32,
}

/// What the choice of pieces asks of those held.
struct Asked<'a> {
    held: &'a mut Cache<Node, Piece>,
    missing: &'a mut Vec<(Node, f64)>,
    used: usize,
}
impl Held for Asked<'_> {
    fn ready(&mut self, n: Node, near: f64) -> bool {
        if !matches!(self.held.get(n), Found::Own(_)) {
            self.missing.push((n, near));
            return false;
        }
        self.used += 1;
        self.held.want(n, f32::MAX);
        true
    }
}

impl Land {
    pub fn new(p: &Placed, detail: Detail) -> Land {
        Land::made(p, detail, ROOM)
    }
    /// One drawn only beside another world's (desk's `beside.rs`): room for `BESIDE_ROOM` pieces, all its room once one more is wanted (the
    /// card's lists for them grown with it: `room`), or once it is made whole (`whole_room`); no pages held (`hold_pages`).
    pub fn beside(p: &Placed, detail: Detail) -> Land {
        let mut land = Land::made(p, detail, BESIDE_ROOM);
        land.pages_held = false;
        land
    }
    fn made(p: &Placed, detail: Detail, room: usize) -> Land {
        let radius = p.globe.radius + p.globe.land[0];
        let ranges = Ranges::new(radius, detail);
        Land {
            bounds: Bounds::new(&p.mapped.map),
            held: Cache::growing("pieces of land", room, ROOM),
            pages: Cache::new("pages", detail.pages),
            whole: false,
            paged: (0..LEAF).take_while(|d| spacing_of(*d, p.globe.radius) / 2.0 > PAGED).count(),
            pages_held: true,
            pages_from: SOON * ranges.range[COARSE + 1],
            pages_missed: 0,
            detail,
            share: 1.0,
            share_held: None,
            finer: 1.0,
            finest: if room == ROOM { detail.high.max(1.0) } else { 1.0 },
            ranges: (1.0, ranges),
            drawn: Vec::with_capacity(ROOM),
            shapes: Shapes::with_room(),
            missing: Vec::with_capacity(4 * ROOM),
            boxed: Vec::with_capacity(ROOM),
            through: Vec::with_capacity(ROOM),
            shading: Vec::with_capacity(ROOM / 4),
            reads: Vec::with_capacity(32),
            sorted: Vec::with_capacity(4 * ROOM),
            placed: Vec::with_capacity(ROOM),
            order: Vec::with_capacity(ROOM),
            quarters: Vec::with_capacity(4 * ROOM),
            near: 0,
            fine: 0,
            clear: f64::NEG_INFINITY,
            hung: 0.0,
            apart: 0.0,
            pages_of: Vec::with_capacity(4 * ROOM),
            paging: Vec::with_capacity(PAGING_HURRIED),
            lacks: false,
            hurried: false,
            paged_most: PAGING,
            crowded: false,
            asked_for: [0; 2],
            shade_share: 1.0,
            now: 0.0,
            broad: 0,
            wide: 0,
            making: Vec::with_capacity(64),
            wanted: Vec::with_capacity(256),
            afar: super::afar::Afar::default(),
            burning: Burning::default(),
        }
    }
    /// How its mesh is, in words: its pieces drawn, their quarters, those in its shadow; how many times finer it is drawn than its detail says, and to what share
    /// of that for want of room.
    pub fn told(&self) -> String {
        let held = self.held.told();
        format!("its land: {} pieces drawn ({} quarters), {} held of {}, {} in its shadow, {} it lacks there; {:.2} times finer from so high, {:.2} of it", self.drawn.len(), self.quarters.len(), held.ready, held.room, self.boxed.len(), self.shading.len(), self.finer, self.share)
    }
    /// To what share of its detail it is drawn for want of room (`share_for`).
    pub fn share(&self) -> f64 {
        self.share
    }
    /// Grown again from this share, by its own steps: it stays where room was wanting last, which is another place by the order its pieces came in (a picture's).
    pub fn share_from(&mut self, share: f64) {
        self.share = share;
    }
    /// Held at this share of its detail, whatever room it wants (a picture's, never play's); none: by its own steps again.
    pub fn hold_share(&mut self, share: Option<f64>) {
        (self.share, self.share_held) = (share.unwrap_or(self.share), share);
    }
    /// As if no eye had been over it yet: none of its pieces, its pages, its far bakes. What an eye before this one left is drawn wherever it is finer than what this one
    /// asks for (its shadow from high up), and stays laid into its far bakes (a picture's: `Over::afresh`).
    pub fn afresh(&mut self) {
        (self.held, self.pages) = (Cache::growing("pieces of land", self.held.room(), ROOM), Cache::new("pages", self.detail.pages));
        self.afar.afresh();
        self.boxed.clear();
        self.through.clear();
        self.shading.clear();
        self.burning = Burning::default();
    }
    /// Whether it has all that its eye and its shadow want, and had room for it.
    pub fn all_there(&self) -> bool {
        self.missing.is_empty() && self.shading.is_empty() && !self.crowded
    }
    /// How many pieces wait to be made.
    pub fn waiting(&self) -> usize {
        self.missing.len() + usize::from(self.pages.worth_waiting().is_some())
    }
    /// How many of its pieces and pages are made, and how many wait of as many as an eye on the ground has at the least (`USUAL`): each piece made asks for
    /// finer ones, so those that wait now are not all there is to come.
    pub fn come(&self) -> (usize, usize) {
        let (pieces, pages) = (self.held.told().ready, self.pages.told());
        let made = pieces + pages.ready;
        (made, (self.missing.len() + pages.waiting).max(USUAL.saturating_sub(made)))
    }
    /// Whether all the pieces its own shadow is drawn from are made: those in sight drawn, or none in sight and none asked for (an eye turned to the sky was
    /// owed its shadow for ever).
    pub(super) fn broad_whole(&self) -> bool {
        let waits = self.missing.iter().chain(&self.shading).any(|(n, _)| usize::from(n.depth) <= FINEST && !self.held.has(*n));
        !waits && (!self.quarters.is_empty() || self.missing.is_empty())
    }
    /// Its quarters in a box told from the eye, as `Seen::sides` are, whatever the eye sees of them: those that are made; those it lacks out of the eye's sight, as
    /// fine as they would be near the ground, asked for (`shading`), or a mountain behind one's back would throw a coarse one's shade.
    /// Each as far come from its parent's shape as in sight; true, if some are still to come.
    pub(super) fn in_box(&mut self, p: &Placed, eye: &Seen, see: &[f64; 16], out: &mut Vec<Quarter>) -> bool {
        let (g, sea, now) = (&p.globe, p.globe.land[0], self.now);
        let at = eye.up.map(|v| v * (g.radius + eye.high));
        let sides = sides_of(g, eye, see);
        let bounds = &self.bounds;
        let hiding = Hiding { heights: &|n| bounds.of(n), lowest: bounds.lowest + LIFT[0], sides: &sides };
        let (held, shading, through, making, hurried) = (&mut self.held, &mut self.shading, &mut self.through, &self.making, self.hurried);
        self.shade_share = super::shade::asks(self.shade_share, self.asked_for, (self.crowded && !shading.is_empty(), self.missing.is_empty()));
        shading.clear();
        through.clear();
        let near_ground = Ranges::new(g.radius + sea, self.detail.nearer(self.share * self.shade_share));
        // (Nothing at all at a share of 0: the coarsest reach any distance, and one of them 1,200 km off was lacked for ever by world 7's gate, ticket 213.)
        let asks = self.shade_share > 0.0;
        let mut coming = false;
        let mut there = |n: Node, near: f64| {
            // (One made this very beat is on the card from the next: its parent stands in, as in sight.)
            let made = if let Found::Own(piece) = held.get(n) { Some(piece.since < now && !(hurried && making.iter().any(|m| m.node == n))) } else { None };
            if let Some(there) = made {
                if through.len() < through.capacity() {
                    held.want(n, SHADES);
                    through.push(n);
                }
                coming |= !there;
            } else if asks && near <= near_ground.range[usize::from(n.depth)] && shading.len() < shading.capacity() {
                shading.push((n, near));
            }
            made == Some(true)
        };
        chosen((g.to_map(at), g.radius + sea, eye.ground - sea, &self.ranges.1, FINEST), &hiding, &mut there, &mut self.boxed);
        for d in &self.boxed {
            let (Found::Own(piece), Some(slot)) = (self.held.get(d.node), self.held.slot(d.node)) else { continue };
            let fade = ((now - piece.since) / FADE).min(1.0);
            coming |= fade < 1.0;
            out.extend((0..4).filter(|k| d.quarters & (1 << k) != 0).map(|k| quarter_of(p, piece, d.node, k, [at, [fade, 0.0, slot as f64]])));
        }
        coming
    }
    /// Its quarters in a box as wide as the far air asks (`air_shade`), no finer than that: those that are made, none asked for, their parents standing in.
    /// True, if one of them is still to come: made this very beat, or turning from its parent's shape into its own.
    pub(super) fn in_wide_box(&self, p: &Placed, eye: &Seen, see: &[f64; 16], (finest, boxed): (usize, &mut Vec<Drawn>), out: &mut Vec<Quarter>) -> bool {
        let (g, sea, now) = (&p.globe, p.globe.land[0], self.now);
        let at = eye.up.map(|v| v * (g.radius + eye.high));
        let sides = sides_of(g, eye, see);
        let hiding = Hiding { heights: &|n| self.bounds.of(n), lowest: self.bounds.lowest + LIFT[0], sides: &sides };
        let mut coming = false;
        let mut there = |n: Node, _: f64| {
            let Found::Own(piece) = self.held.get(n) else { return false };
            let there = piece.since < now && !self.making.iter().any(|m| m.node == n);
            coming |= !there;
            there
        };
        chosen((g.to_map(at), g.radius + sea, eye.ground - sea, &self.ranges.1, finest), &hiding, &mut there, boxed);
        for d in boxed.iter() {
            let (Found::Own(piece), Some(slot)) = (self.held.get(d.node), self.held.slot(d.node)) else { continue };
            let fade = ((now - piece.since) / FADE).min(1.0);
            coming |= fade < 1.0;
            out.extend((0..4).filter(|k| d.quarters & (1 << k) != 0).map(|k| quarter_of(p, piece, d.node, k, [at, [fade, 0.0, slot as f64]])));
        }
        coming
    }
    /// How far apart the points of the land drawn may be, for each metre off the eye (today's quadtree.ts `apartOf`, glTerrain.ts `apart`): a piece gives way to
    /// one half as fine K times its side off.
    pub fn apart(&self) -> f64 {
        2.0 / (self.detail.nearer(self.share * self.finer).k * f64::from(GRID))
    }
    /// How its pages are.
    pub fn paged(&self) -> Told {
        self.pages.told()
    }
    /// Whether its scene holds its pages: none, while it is drawn only beside another's (draw's `Scene::new_beside`), from so far that no
    /// quarter that has one is drawn (`pages_soon`). Not held, it wants none, and those it had are forgotten: made in another scene's, they
    /// are not in this one's.
    pub fn hold_pages(&mut self, held: bool) {
        let had = self.pages.told();
        if !held && had.ready + had.waiting > 0 {
            self.pages = Cache::new("pages", self.detail.pages);
        }
        self.pages_held = held;
    }
    /// How many pages it holds at the most, its scene made with as many.
    pub fn pages_room(&self) -> usize {
        self.detail.pages
    }
    /// How many pieces it has room for now: `ROOM`, or fewer drawn beside (`beside`), the card's lists for them as long.
    pub fn room(&self) -> usize {
        self.held.room()
    }
    /// All its room, now (`beside`).
    pub fn whole_room(&mut self) {
        self.held.grow();
    }
    /// How many beats it would have wanted a page it did not hold (`hold_pages`): none, if `pages_soon` was asked before each.
    pub fn pages_missed(&self) -> u32 {
        self.pages_missed
    }
    /// Whether an eye (`eye`) is near enough that a quarter with a page may be drawn soon: within `SOON` times the reach of the coarsest
    /// depth that has them, as high over the ground under it as `Choice` measures the pieces' nearness from (each one's on the ball through
    /// that ground: none nearer than that). Any finer detail of the land, nearer. An eye that is no place (its way unknown) wants none.
    pub fn pages_soon(&self, eye: &Seen) -> bool {
        eye.up.iter().all(|c| c.is_finite()) && eye.high - eye.ground < self.pages_from
    }

    /// A beat: the pieces an eye sees chosen, those it lacks to be made, `budget` at most, the coarsest first, then the nearest, each once its squares are there.
    /// What is made this beat is drawn from the next. `now`: s.
    pub fn beat(&mut self, p: &Placed, squares: &Squares, eye: &Seen, now: f64, budget: usize) {
        let (g, sea) = (&p.globe, p.globe.land[0]);
        let radius = g.radius + sea;
        self.now = now;
        if self.pages_held && self.held.room() == ROOM {
            self.finest = (self.finest * FINER_BY).min(self.detail.high);
        }
        self.finer = ((eye.high - eye.ground) / FINER_FROM).clamp(1.0, self.finest);
        let share = self.share * self.finer;
        if self.ranges.0 != share {
            self.ranges = (share, Ranges::new(radius, self.detail.nearer(share)));
        }
        let at = eye.up.map(|v| v * (g.radius + eye.high));
        self.burn(p, eye);
        let sides = eye.sides.map(|s| side_in(g, &eye.axes, s, at));
        let bounds = &self.bounds;
        let hiding = Hiding { heights: &|n| bounds.of(n), lowest: bounds.lowest + LIFT[0], sides: &sides };
        let choice = Choice { eye: g.to_map(at), radius, ground: eye.ground - sea, ranges: &self.ranges.1, finest: LEAF, hiding: Some(&hiding) };
        self.held.beat();
        self.missing.clear();
        let mut asked = Asked { held: &mut self.held, missing: &mut self.missing, used: 0 };
        choice.choose(&mut self.shapes, &mut asked, &mut self.drawn);
        let used = asked.used;
        // (By the coarsest that stands in for another: the parent of what is missing.)
        self.hung = self.missing.iter().map(|(n, _)| hung_by(usize::from(n.depth), g.radius)).fold(0.0, f64::max);
        // (What stands in the light's way out of sight: held on, and what it lacks made once all in sight is, while there is room.)
        // (Counted once where it is in sight as well: ticket 130. With what it goes through to come to it: let go between two of its pictures where room was
        // short, that was made again in the place of what had just been, for ever at some gates: ticket 168.)
        let mut aside = self.shading.len();
        for n in &self.through {
            aside += usize::from(!self.held.wanted(*n));
            if matches!(self.held.get(*n), Found::Own(_)) {
                self.held.want(*n, SHADES);
            }
        }
        self.asked_for = [used, aside];
        self.crowded = self.missing.is_empty() && used + aside >= ROOM;
        if self.missing.is_empty() && !self.crowded {
            self.missing.extend(self.shading.iter().filter(|(n, _)| !matches!(self.held.get(*n), Found::Own(_))));
        }
        self.place(p, at, now);
        self.page(p, at);
        self.afar.hurried = self.hurried;
        self.afar.beat(p, squares, (&sides, eye.pixel), g.to_map(at), now);
        let full = self.ask(p, squares, now, if self.lacks { 0 } else { budget });
        let waiting = self.missing.len() - self.making.len();
        self.share = self.share_held.unwrap_or(share_for(self.share, self.detail.k, [ROOM as f64, used as f64, waiting as f64], full));
    }

    /// Those that wait asked for, if their squares are there: true, if one was left out for want of room.
    fn ask(&mut self, p: &Placed, squares: &Squares, now: f64, budget: usize) -> bool {
        self.missing.sort_unstable_by(|a, b| a.0.depth.cmp(&b.0.depth).then(a.1.total_cmp(&b.1)));
        self.making.clear();
        self.wanted.clear();
        let mut ready = 0;
        for k in 0..self.missing.len().min(LOOKED.max(budget)) {
            let (n, near) = self.missing[k];
            reads_of(p, n, &mut self.reads);
            if self.reads.iter().any(|k| squares.get(*k).is_none()) {
                let room = self.wanted.capacity() - self.wanted.len();
                self.wanted.extend(self.reads.iter().take(room));
                continue;
            }
            ready += 1;
            self.held.want(n, 1e6 - 1e4 * f32::from(n.depth) - (near / side_of(n.depth.into(), p.globe.radius)) as f32);
        }
        self.held.settle();
        while self.making.len() < budget {
            let Some(node) = self.held.to_make() else { break };
            let Some(slot) = self.held.slot(node) else { break };
            self.making.push(Making { node, slot: slot as u32 });
            // (Nobody sees it come: its own shape at once.)
            self.held.made(node, Piece::new(&p.globe, node, if self.hurried { now - FADE } else { now }));
            self.broad += u32::from(usize::from(node.depth) <= FINEST);
            self.wide += u32::from(usize::from(node.depth) <= super::air_shade::FINEST);
        }
        self.making.len() < ready.min(budget)
    }

    /// Each quarter drawn, placed from the eye: the near part's first, then by how near it may come.
    fn place(&mut self, p: &Placed, eye: V3, now: f64) {
        let r = p.globe.radius;
        let deep = (0..LEAF).take_while(|d| spacing_of(d + 1, r) > BIG_FORMS).count();
        (self.sorted.clear(), self.quarters.clear(), self.placed.clear(), self.order.clear());
        let (high, mut clear) = (long(eye), if self.drawn.is_empty() { f64::NEG_INFINITY } else { f64::INFINITY });
        for d in &self.drawn {
            let (n, depth) = (d.node, usize::from(d.node.depth));
            let Some((slot, piece)) = self.held.there_mut(n) else { continue };
            // (Looked for once, and kept with it: each piece's, each frame, were 3 % of the frame's work near a volcano.)
            if piece.fires.0 != self.burning.count {
                piece.fires = (self.burning.count, self.burning.on(p, piece, depth));
            }
            let (piece, mask) = (*piece, piece.fires.1);
            let l = long(piece.middle);
            let from: V3 = core::array::from_fn(|k| piece.middle[k] / l * r - eye[k]);
            let near = long(from) - side_of(depth, r) * 0.8 - REACHES;
            if depth <= COARSE {
                let up = (0..3).map(|k| from[k] * eye[k] / high).sum::<f64>();
                clear = clear.min((long(from).powi(2) - up * up).max(0.0).sqrt() - side_of(depth, r) * 0.8);
            }
            // (Its parent's slopes too, as it turns into it: gone through this beat, so it is there.)
            let parent = n.parent().and_then(|up| self.held.slot(up)).map_or(0, |s| s + 1);
            let fade = ((now - piece.since) / FADE).min(1.0);
            if fade < 1.0 {
                self.hung = self.hung.max(hung_by(depth, r));
            }
            let part = if depth <= COARSE {
                Part::Coarse
            } else if depth <= deep {
                Part::Far
            } else {
                Part::Near
            };
            let q = quarter_of(p, &piece, n, 0, [eye, [fade, f64::from(64 * mask), (slot + ROOM * parent) as f64]]);
            self.order.push((part, near, [q[0], q[1], q[2]], self.placed.len() as u32));
            self.placed.push((*d, q));
        }
        self.clear = clear;
        // (The pieces put in order, then each one's quarters in their own.)
        self.order.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.partial_cmp(&b.2).unwrap_or(Equal)));
        for (part, near, _, k) in &self.order {
            let (d, q) = &self.placed[*k as usize];
            for k in (0..4u32).filter(|k| d.quarters & (1 << k) != 0) {
                self.sorted.push((*part, *near, d.node.child(k)));
                self.quarters.push(*q);
                if let Some(q) = self.quarters.last_mut() {
                    q[7] += k as f32;
                }
            }
        }
        self.near = self.sorted.partition_point(|q| q.0 == Part::Near);
        self.fine = self.sorted.partition_point(|q| q.0 < Part::Coarse);
    }

    /// The pages of what is drawn: each quarter's own and, as it turns into its parent, the one that holds it there; the nearest of the coarsest made first.
    fn page(&mut self, p: &Placed, eye: V3) {
        self.pages.beat();
        let wanted = if self.pages_held { self.fine } else { 0 };
        if !self.pages_held && self.sorted[..self.fine].iter().any(|q| usize::from(q.2.depth) <= self.paged + 2) {
            self.pages_missed += 1;
        }
        let finer = self.detail.k * self.share * self.finer / Detail::default().k;
        self.whole = finer >= if self.whole { WHOLE_TO } else { WHOLE_FROM };
        // (Of fewer pages than an eye may want, a small card's, those the finest turn into come before any of the finest: with none of the two a piece has no relief.)
        let coarser = if self.detail.pages < PAGES { 200.0 } else { 10.0 };
        // (A piece's quarters come one after another, and most read the same page: asked for once.)
        let mut last = [None; 2];
        for (_, near, part) in &self.sorted[..wanted] {
            let depth = usize::from(part.depth) - 1;
            let worth = 1e3 - 10.0 * depth as f32 - (near / side_of(depth, p.globe.radius)).max(0.0) as f32;
            let [these, others] = [self.whole, !self.whole].map(|whole| Paged::read_by(*part, whole));
            for k in (0..2).filter(|k| depth <= self.paged + k) {
                let Some(at) = these[k].filter(|at| last[k] != Some(*at)) else { continue };
                last[k] = Some(at);
                let worth = worth + coarser * k as f32;
                self.pages.want(at, worth);
                // (The eye has just come past `WHOLE_FROM`: those of the other sort drawn till these are made.)
                if let Some(other) = others[k].filter(|o| !self.pages.has_made(at) && self.pages.has_made(*o)) {
                    self.pages.want(other, worth + 5.0);
                }
            }
        }
        self.pages.settle();
        self.paging.clear();
        while !self.lacks && self.paging.len() < if self.hurried { PAGING_HURRIED } else { self.paged_most } {
            let Some(page) = self.pages.to_make() else { break };
            let (Some(n), Some(layer)) = (page.over(), self.pages.slot(page)) else { break };
            let (Found::Own(piece), Some(slot)) = (self.held.get(n), self.held.slot(n)) else {
                self.pages.failed(page);
                break;
            };
            let (first, parts) = if page.whole { (0, 4) } else { ((page.at.i & 1) + 2 * (page.at.j & 1), 1) };
            let quarters = core::array::from_fn(|k| quarter_of(p, piece, n, (first + k as u32) & 3, [eye, [1.0, 0.0, slot as f64]]));
            self.paging.push(Paging { quarters, parts, layer: layer as u32 });
            self.pages.made(page, ());
        }
        let (pages, whole) = (&self.pages, self.whole);
        self.pages_of.clear();
        let mut last: [([Option<Paged>; 2], Option<(Paged, usize, bool)>); 2] = Default::default();
        self.pages_of.extend(self.sorted.iter().map(|(of, _, part)| {
            if *of == Part::Coarse {
                return [0; 2];
            }
            let depth = usize::from(part.depth) - 1;
            let [these, others] = [whole, !whole].map(|whole| Paged::read_by(*part, whole));
            [0, 1].map(|k| {
                if depth > self.paged + k {
                    return 0;
                }
                let of = [these[k], others[k]];
                if last[k].0 != of {
                    last[k] = (of, page_there(pages, of));
                }
                last[k].1.map_or(0, |there| page_told(there, *part))
            })
        }));
    }

    fn burn(&mut self, p: &Placed, eye: &Seen) {
        let (g, b) = (&p.globe, &mut self.burning);
        if g.fires.is_empty() {
            return;
        }
        let q = g.point(eye.up);
        let reach = FIRES_SEEN.min(1.15 * base::sums::sqrt(2.0 * g.radius * (eye.high - eye.ground + 400.0).max(60.0)));
        let off = long(core::array::from_fn::<f64, 3, _>(|k| q[k] - b.from[k]));
        if b.count > 0 && off < 0.04 * b.reach && (reach / b.reach - 1.0).abs() < 0.2 {
            return;
        }
        (b.from, b.reach) = (q, reach);
        b.near = fires::near(&g.fires, q, reach);
        b.count += 1;
    }

    /// What the land's programs are told of the eye, whatever the piece: from where its relief is read, its axes, its ranges, its fires.
    pub fn give(&self, p: &Placed, eye: &Seen, f: &mut Frame, l: &mut Lattices) {
        let g = &p.globe;
        let three = |v: V3| Three::from(v.map(|v| v as f32));
        g.lattices_at(g.point(eye.up), l);
        f.u_eyeFrame = eye.axes.map(|v| Pad { v: three(v), pad: 0.0 });
        f.u_lift = three(eye.up.map(|v| v * eye.high));
        f.u_up = three(eye.up);
        f.u_terrain = V2::new(eye.ground as f32, g.land[0] as f32);
        let four = |v: f64| V4::new(if v.is_finite() { v as f32 } else { 1e30 }, 0.0, 0.0, 0.0);
        (f.u_range, f.u_start) = (self.ranges.1.range.map(four), self.ranges.1.start.map(four));
        // (Beside the first range, which no piece reads: how far its walls hang, `pass/pack_corners.wgsl`.)
        (f.u_range[0].y, f.u_range[0].z) = (self.hung as f32, self.apart as f32);
        f.u_fireCount = fires::put(&g.fires, &self.burning.near, g.point(eye.up), &mut f.u_fires);
    }
}
impl Burning {
    /// Which of them lie on a piece, a bit each.
    fn on(&self, p: &Placed, piece: &Piece, depth: usize) -> u32 {
        let l = long(piece.middle);
        let q = p.globe.point(piece.middle.map(|v| v / l));
        let within = 0.9 * side_of(depth, p.globe.radius);
        self.near.iter().enumerate().fold(0, |m, (n, f)| if p.globe.fires[*f].off(q) < within { m | (1 << n) } else { m })
    }
}

/// How many pages may be made in a beat; in one that nobody sees (`Land::hurried`): some 500 are made as one lands, and were waited for longer than all else.
pub const PAGING: usize = 4;
pub const PAGING_HURRIED: usize = 64;

/// The four sides of a box seen from the eye so (`see`), as `Seen::sides` are told.
fn sides_of(g: &Globe, eye: &Seen, see: &[f64; 16]) -> [[f64; 4]; 4] {
    let at = eye.up.map(|v| v * (g.radius + eye.high));
    let row = |r: usize| [0, 1, 2, 3].map(|c| see[4 * c + r]);
    [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)].map(|(axis, sign)| {
        let (w, a) = (row(3), row(axis));
        side_in(g, &eye.axes, core::array::from_fn(|k| w[k] + sign * a[k]), at)
    })
}
/// A quarter as it is drawn (`Quarter`): from where the eye is; how far it has come, which fires lie on it, its slots.
fn quarter_of(p: &Placed, piece: &Piece, n: Node, quarter: u32, [eye, [fade, fires, slots]]: [V3; 2]) -> Quarter {
    let l = long(piece.middle);
    let from: V3 = core::array::from_fn(|k| piece.middle[k] / l * p.globe.radius - eye[k]);
    let code = quarter + 4 * ((n.i & 1) + 2 * (n.j & 1));
    let row = |v: V3, last: f64| [v[0] as f32, v[1] as f32, v[2] as f32, last as f32];
    let rows = [row(piece.middle, f64::from(n.depth) + fires), row(piece.along, code.into()), row(piece.across, fade), row(from, slots)];
    let mut q: Quarter = [0.0; 16];
    q.chunks_exact_mut(4).zip(rows).for_each(|(to, r)| to.copy_from_slice(&r));
    q
}
/// The page there is for `of` (the one wanted; the other sort's, as good), itself or one that holds it: which, its slot, whether it is itself.
fn page_there(pages: &Cache<Paged, ()>, of: [Option<Paged>; 2]) -> Option<(Paged, usize, bool)> {
    let own = of.into_iter().flatten().find_map(|at| pages.there(at).map(|(slot, ())| (at, slot, true)));
    own.or_else(|| {
        of.into_iter().flatten().find_map(|at| match pages.get(at) {
            Found::Above(up, ()) => pages.slot(up).map(|slot| (up, slot, false)),
            _ => None,
        })
    })
}
/// The same as the card is told it, and which part of it `part` is (`Pages`).
fn page_told((at, slot, own): (Paged, usize, bool), part: Node) -> u32 {
    let by = part.depth - at.at.depth;
    if by > 7 {
        return 0;
    }
    let within = |v: u32| v & ((1 << by) - 1);
    (slot as u32 + 1) | (u32::from(by) << 12) | (u32::from(own) << 15) | (within(part.i) << 16) | (within(part.j) << 24)
}

/// What a piece's rule is given (`make.wgsl`): its middle, its steps, its spacing and its parent's, which of the map's levels they read.
pub fn give(p: &Placed, n: Node, f: &mut Frame, l: &mut Lattices) {
    let (g, depth) = (&p.globe, usize::from(n.depth));
    let h = f64::from(GRID / 2);
    let piece = Piece::new(g, n, 0.0);
    let ways: [V3; 9] = core::array::from_fn(|k| n.way((k % 3) as f64 * h, (k / 3) as f64 * h));
    let exact = if depth >= EXACT_FROM { exact_of(&ways, g.radius, &g.turn) } else { None };
    let unit = long(piece.middle);
    let high = round(p.high(piece.middle.map(|v| v / unit)));
    g.give(f);
    g.land_from(f, l, Middle { on: piece.middle, way: ways[4], exact: exact.as_ref(), reach: spacing_of(depth, g.radius) * f64::from(GRID), high });
    let three = |v: V3| Three::from(v.map(|v| v as f32));
    (f.u_along, f.u_across) = (three(piece.along), three(piece.across));
    let up = depth.saturating_sub(1);
    f.u_depth = V4::new(depth as i32, level_of(depth), level_of(up), 0);
    f.u_spacing = V2::new(spacing_of(depth, g.radius) as f32, spacing_of(up, g.radius) as f32);
    f.u_zero = 0;
}
/// How far a wall hangs that hides the gap by a piece's parent, in its place or in its shape: twice as far as its points are apart, no more than land is high.
fn hung_by(depth: usize, radius: f64) -> f64 {
    (2.0 * spacing_of(depth.saturating_sub(1), radius)).min(HUNG_MOST)
}
/// The map's level a piece is read from: never finer than it, never finer than the map has.
fn level_of(depth: usize) -> i32 {
    (depth / 2).min(LEVELS as usize) as i32
}
/// The squares a piece is made from: of its own level's and its parent's, round its edge, its border too, and through its middle.
pub fn reads_of(p: &Placed, n: Node, out: &mut Vec<TileKey>) {
    const EDGE: [f64; 11] = [-1.0, 0.0, 4.0, 8.0, 12.0, 16.0, 20.0, 24.0, 28.0, 32.0, 33.0];
    out.clear();
    let (own, up) = (level_of(n.depth.into()), level_of(usize::from(n.depth).saturating_sub(1)));
    let km = p.mapped.map.radius_km;
    for level in [own, up].into_iter().take(if own == up { 1 } else { 2 }).filter(|l| *l > 0) {
        under_at(level as u32, (0..121).map(|k| aside(n.way(EDGE[k / 11], EDGE[k % 11]), km)), out);
    }
}
/// A side of what the eye sees, from its own axes to the map's frame, from the planet's middle.
fn side_in(g: &Globe, axes: &[V3; 3], s: [f64; 4], eye: V3) -> [f64; 4] {
    let n: V3 = core::array::from_fn(|k| axes[0][k] * s[0] + axes[1][k] * s[1] + axes[2][k] * s[2]);
    let l = long(n);
    let m = g.to_map(n);
    [m[0] / l, m[1] / l, m[2] / l, (s[3] - dot(n, eye)) / l]
}
