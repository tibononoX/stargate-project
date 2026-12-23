use base::sums::{self, smooth};

use super::belts::{Belt, Edge, Pair};
use super::coasts::{OLDEST, floor_depth, trench};
use super::plates::{CRUST_LAND, CRUST_SEA, Ground, Meet, Plate, Round, off_of, push_of};
use super::ways::{V3, bell, dot};

/// A place, its way aside as its plates see it; how deep its ocean's floor lies for its age, m; its crust's noise, how much of it is a continent's; how far the
/// belts' lines stray there, km.
pub(super) struct Place<'a> {
    pub ground: &'a Ground,
    pub d: V3,
    pub deep: f64,
    pub grain: f64,
    pub continent: f64,
    pub stray: f64,
}
/// What its plates' edges make of a place, added up: how high, m; how mountainous; how much its land is bent down beside them, for its plains; how much deeper
/// its parting floor lies, m; how its nearest edge's plates move, and what that makes; its two continents' collisions near it.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Made {
    pub high: f64,
    pub rough: f64,
    pub bent: f64,
    pub parted: f64,
    pub push: f64,
    pub meet: Meet,
    hits: [Hit; 3],
}
/// A collision of two continents by a place: how hard and how high, how far behind it the place is, km, the way across it there.
#[derive(Clone, Copy, Debug, Default)]
struct Hit {
    much: f64,
    behind: f64,
    across: V3,
}
/// An edge of two plates by a place, how much of its land is theirs, how much of a continent each brings there.
struct Meeting {
    belt: Belt,
    edge: Edge,
    part: f64,
    /// 1 on the first listed's side, -1 on the other's.
    side: f64,
    brought: [f64; 2],
}

impl Place<'_> {
    /// By the plates that move now.
    pub fn live(&self, r: &Round) -> Made {
        let mut out = Made::default();
        for (n, p) in Pair::three([r.first, r.second, r.third], [r.near, r.next, r.after], self.ground.radius_km).into_iter().enumerate() {
            if p.part <= 0.0 {
                continue;
            }
            let (one, two) = (&self.ground.plates[p.a], &self.ground.plates[p.b]);
            let (i, j) = (p.a.min(p.b), p.a.max(p.b));
            let m = Meeting {
                belt: self.ground.belts.of(i, j),
                edge: Edge::of([i, j].map(|k| self.ground.plates[k].at), r.way, p.more, self.ground.radius_km),
                part: p.part,
                side: if i == p.a { 1.0 } else { -1.0 },
                brought: [self.brings(one), self.brings(two)],
            };
            let push = push_of(one, two, self.d);
            let meet = if push > 0.05 {
                self.together(&m, push, n, &mut out)
            } else if push < -0.05 {
                self.apart(&m, -push, &mut out);
                if n == 0 {
                    out.parted = (1.0 - self.continent) * (floor_depth(OLDEST) - self.deep);
                }
                if self.continent > 0.5 { Meet::Rift } else { Meet::Ridge }
            } else {
                Meet::None
            };
            if n == 0 {
                (out.push, out.meet) = (push, meet);
            }
        }
        out
    }
    /// How much of a continent a plate brings to its edge there: its own crust, before it thins out.
    fn brings(&self, p: &Plate) -> f64 {
        smooth(0.3, 0.7, (if p.continent { CRUST_LAND } else { CRUST_SEA }) + self.grain)
    }
    /// Two continents: one rides over the other, its front over a plain bent down before it, its high land behind (the Himalaya and Tibet, the Alps). An ocean
    /// going under a continent: a range along its coast, high land and a second range behind it, their plain behind those (the Andes). Two oceans: islands in
    /// a row, never a wall of them, behind their trench.
    fn together(&self, m: &Meeting, push: f64, n: usize, out: &mut Made) -> Meet {
        let (belts, b, s, [here, there]) = (&self.ground.belts, &m.belt, m.edge.along, m.brought);
        let much = sums::sqrt(((push - 0.05) / 0.7).min(1.0));
        let stray = 150.0 * belts.along(b.id, s / 450.0, 0) + self.stray;
        // (How far over the plate that stays up, km, under 0 out on the one that dives.)
        let (edge, over) = (m.edge.off, m.side * b.over * m.edge.off);
        let (both, landward, seaward, seas) = (here * there, here * (1.0 - there), (1.0 - here) * there, (1.0 - here) * (1.0 - there));
        let mut lay = |share: f64, y: f64, far: f64, plain: &dyn Fn(f64) -> f64| {
            if share <= 0.0 {
                return;
            }
            let (x, k) = (belts.across(b, [s, y], far), m.part * share * much);
            out.high += k * self.ground.land.peak * x.high;
            out.rough += k * x.rough;
            out.bent += k * plain(x.end);
        };
        let y = over + stray - 50.0;
        lay(both, y, 1.0, &|_| bell(y + 340.0, 150.0));
        for (share, y) in [(landward, edge + stray - 150.0), (seaward, -edge + stray - 150.0)] {
            lay(share, y, 0.65, &|end| 0.8 * bell(y - end - 430.0, 190.0));
        }
        out.hits[n] = Hit { much: m.part * much * both * b.tall, behind: over + stray, across: m.edge.across };
        let isles = 0.7 * much * seas * (1.0 + 0.6 * belts.along(b.id, s / 190.0, 4)) * bell(over + stray - 140.0, 95.0);
        let sunk = 3500.0 * push.min(1.0) * (landward * trench(edge) + seaward * trench(-edge) + seas * trench(over));
        out.rough += m.part * isles;
        out.high += m.part * ((self.deep + 900.0) * 1.3 * isles - sunk);
        match (here > 0.5, there > 0.5) {
            (true, true) => Meet::Range,
            (true, false) => Meet::Coast,
            (false, true) => Meet::Trench,
            (false, false) => {
                if over < 0.0 {
                    Meet::Trench
                } else {
                    Meet::Arc
                }
            }
        }
    }
    /// Two plates parting, in a continent: a broad swell, its shoulders, a valley along it here and there, never from end to end (East Africa).
    fn apart(&self, m: &Meeting, push: f64, out: &mut Made) {
        let much = sums::sqrt(push.min(1.0)) * m.part * self.continent;
        let length = 0.5 + 0.5 * self.ground.belts.along(m.belt.id, m.edge.along / 420.0, 5);
        let shoulder = bell(m.edge.off - 190.0, 120.0) * (0.3 + 0.7 * length);
        let valley = bell(m.edge.off, 95.0) * smooth(0.25, 0.7, length);
        out.high += much * (500.0 * bell(m.edge.off, 420.0) * (0.4 + 0.6 * length) + 350.0 * shoulder - 900.0 * valley);
        out.rough += much * 0.4 * shoulder;
    }

    /// By its older plates, whose edges have healed: where two of them had come together, a low worn belt, broken along it, cut off at today's coasts (the
    /// Appalachians, the Urals); behind a live collision and along it, raised again, basins beside it (the Tian Shan, the Kunlun).
    pub fn old(&self, way: V3, out: &mut Made) {
        let (belts, km) = (&self.ground.belts, self.ground.radius_km);
        let (who, off) = nearest(&belts.olds, way);
        let hits = out.hits;
        for p in Pair::three(who, off, km) {
            let (i, j) = (p.a.min(p.b), p.a.max(p.b));
            let id = (4096 + i * 64 + j) as i32;
            let push = push_of(&belts.olds[i], &belts.olds[j], self.d);
            if p.part <= 0.0 || push <= 0.1 || belts.own(id, 5) > 0.7 {
                continue;
            }
            let e = Edge::of([i, j].map(|k| belts.olds[k].at), way, p.more, km);
            let (much, s) = (p.part * self.continent * smooth(0.1, 0.5, push), e.along);
            let y = (if i == p.a { e.off } else { -e.off }) + 110.0 * belts.along(id, s / 500.0, 0) + self.stray;
            let wide = (150.0 + 130.0 * belts.own(id, 1)) * (1.0 + 0.3 * belts.along(id, s / 700.0, 2));
            let ranges = 0.6 * belts.inside(id, [s / 480.0, y / 170.0], 0) + 0.4 * belts.inside(id, [s / 240.0 + 9.5, y / 100.0], 1);
            let (age, knot, ridge) = (0.15 + 0.21 * belts.own(id, 2), belts.along(id, s / 420.0, 1), much * bell(y, wide));
            let raised = hits.iter().fold(0.0, |sum, h| {
                let along = smooth(0.45, 0.8, dot(e.across, h.across).abs());
                sum + h.much * smooth(350.0, 700.0, h.behind) * (1.0 - smooth(1900.0, 2700.0, h.behind)) * along
            });
            out.high += self.ground.land.peak * ridge * (age * (1.0 + 0.5 * knot) + 0.42 * raised * (1.0 + 0.35 * knot)) * (1.0 + 0.55 * ranges);
            out.rough += ridge * (1.5 * age + 0.8 * raised) * (1.0 + 0.6 * ranges);
            out.bent += much * 1.4 * raised * bell(y.abs() - wide - 260.0, 170.0);
        }
    }
}
/// The three nearest of some plates, the nearest first, and how far off each is, radians.
fn nearest(plates: &[Plate], w: V3) -> ([usize; 3], [f64; 3]) {
    let (mut who, mut off) = ([0; 3], [f64::INFINITY; 3]);
    for (k, p) in plates.iter().enumerate() {
        let o = off_of(p, w);
        if let Some(at) = off.iter().position(|v| o < *v) {
            who.copy_within(at..2, at + 1);
            off.copy_within(at..2, at + 1);
            (who[at], off[at]) = (k, o);
        }
    }
    (who, off)
}
