use base::sums::{self, smooth};

use super::belts::{Belt, Edge, Pair};
use super::coasts::{OLDEST, floor_depth, trench};
use super::plates::{CRUST_LAND, CRUST_SEA, Ground, Meet, Plate, Round, push_of};
use super::ways::{V3, bell};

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
/// its parting floor lies, m; how its nearest edge's plates move, and what that makes.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Made {
    pub high: f64,
    pub rough: f64,
    pub bent: f64,
    pub parted: f64,
    pub push: f64,
    pub meet: Meet,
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
                self.together(&m, push, &mut out)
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
    fn together(&self, m: &Meeting, push: f64, out: &mut Made) -> Meet {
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
}
