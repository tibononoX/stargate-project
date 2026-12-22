//! The tube, from the rear's cut to the nose's (today's `ships/jumper.ts` `make`, its first part): the base its sides' plates stand on, sunk under
//! its surface, dark in the channels between them, the pods' and the weapon bays cut in it (the pods' open at the rear); the same under its floor's edge, down to its side's foot.
use super::super::P2;
use super::super::mesh::{Corner, How, Mesh, colour, mat, mul};
use super::super::pods::{SIDE_DEEP, open_at};
use super::super::relief::{least, most};
use super::super::shape::Round;
use super::super::weapons::opening;
use super::measures::{Hull, NoseZone};

fn sunk(c: &Round) -> (P2, P2) {
    ([c.p[0] - c.n[0] * SIDE_DEEP, c.p[1] - c.n[1] * SIDE_DEEP], c.n)
}
/// Round the whole section (`ring`: its port half, then its starboard half back down): to the face at the nose, forward to the cheeks' front where
/// they are. The floor is the belly's.
pub fn tube(solid: &Mesh, hull: &Hull, ring: &[Round]) {
    let (e, base) = (hull.e, mul(colour(mat::HULL), 0.62));
    let weapons = opening();
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        if a.p[1] == 0.0 && b.p[1] == 0.0 {
            continue;
        }
        // (Higher up the cheeks are thinner than it is sunk, and no channel runs out at their front.)
        let zone = if hull.nose_zone(a.p, b.p) == NoseZone::Cheek && most([a.p[1], b.p[1]]) < 0.7 { NoseZone::Cheek } else { NoseZone::Face };
        let (p, q) = (sunk(&a), sunk(&b));
        let at = |c: &(P2, P2), z: f64| Corner::at([c.0[0], c.0[1], z], [c.1[0], c.1[1], 0.0]);
        let strip = |from: P2, to: P2| solid.poly(&[at(&p, from[0]), at(&q, from[1]), at(&q, to[1]), at(&p, to[0])], base, mat::ROUGH, How::default());
        let (rear, nose) = ([e.rear_at(p.0[1]), e.rear_at(q.0[1])], [hull.nose_end(p.0[1], zone), hull.nose_end(q.0[1], zone)]);
        let (lo, hi) = (least([a.s, b.s]), most([a.s, b.s]));
        let mut opens: Vec<_> = [open_at(lo, hi), weapons.open_at(lo, hi)].into_iter().flatten().collect();
        opens.sort_by(|o, q| (o.fore[0] - q.fore[0]).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal));
        let edge = |u: P2| if a.s < b.s { [e.rear + u[0], e.rear + u[1]] } else { [e.rear + u[1], e.rear + u[0]] };
        let mut from = rear;
        for open in opens {
            // (Open at the rear, there is none of it aft.)
            if let Some(aft) = open.aft {
                strip(from, edge(aft));
            }
            from = edge(open.fore);
        }
        strip(from, nose);
    }
}
/// The same under its floor's edge, down to its side's foot. `flank`: the side's corners, from its foot up.
pub fn skirt(solid: &Mesh, hull: &Hull, flank: &[Round]) {
    let (e, base) = (hull.e, mul(colour(mat::HULL), 0.62));
    for side in [1.0, -1.0] {
        for i in 0..flank.len().saturating_sub(1) {
            if !(flank[i].p[1] < 0.0) {
                break;
            }
            let (a, b) = (flank[i], flank[i + 1]);
            let (p, q) = (sunk(&a), sunk(&b));
            let at = |c: &(P2, P2), z: f64| Corner::at([side * c.0[0], c.0[1], z], [side * c.1[0], c.1[1], 0.0]);
            let ends = [at(&p, e.rear_at(p.0[1])), at(&q, e.rear_at(q.0[1])), at(&q, hull.skirt_end(b.p[1])), at(&p, hull.skirt_end(a.p[1]))];
            solid.poly(&ends, base, mat::HULL, How::default());
            // (At its foot straight down to the sides' flat underside, whose other face a channel running down to it shows.)
            if i > 0 {
                continue;
            }
            let [x, y0] = a.p;
            let (za, zb) = (e.rear_at(y0), hull.skirt_end(y0));
            let q0 = p.0;
            solid.flat(&[[side * q0[0], q0[1], e.rear_at(q0[1])], [side * q0[0], q0[1], zb], [side * q0[0], y0, zb], [side * q0[0], y0, za]], [side, 0.0, 0.0], base, mat::HULL);
            solid.flat(&[[side * q0[0], y0, za], [side * x, y0, za], [side * x, y0, zb], [side * q0[0], y0, zb]], [0.0, 1.0, 0.0], base, mat::HULL);
            // (And at its rear end the rear's other face, which shows over that underside's edge from low down in front.)
            solid.flat(&[[side * q0[0], q0[1], e.rear_at(q0[1])], [side * q0[0], y0, za], [side * x, y0, za]], mul(e.rear_out, -1.0), base, mat::HULL);
        }
    }
}
