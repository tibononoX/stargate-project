//! The cabin's shell (today's `ships/cabin.ts` `cabin`, its first part, and `rim`): its rear wall, the doorway cut in it; the face's inside, the
//! window cut out of it; its floor; from far off its skin's inside alone; the windshield's rim, seen from inside.
use super::{Rooms, WELL, floor};
use crate::jumper::laid::every;
use crate::jumper::mesh::{Corner, Half, How, Mesh, add, colour, cross, dot, mat, mul, sub, unit, with_hole};
use crate::jumper::ramp::{REAR_SUNK, doorway, hinge, rear_surface};
use crate::jumper::relief::{Surface, inset, keep_side, least, most};
use crate::jumper::shape::{Round, Shape, ends};
use crate::jumper::{P2, V3};

/// How thick its skin is round the cabin, m; how far behind the rear's plane the inside of its rear wall is; how far behind the nose's plane the
/// inside of its face is, and lower down, behind the pocket and its slot (from so far up the plane).
const WALL_IN: f64 = 0.15;
const REAR_IN: f64 = 0.157;
const FACE_IN: f64 = 0.2;
const LOW_IN: [f64; 2] = [1.705, 0.3];
/// The windshield's rim, seen from inside: from behind its pane its opening flares out round (so far, how deep behind the nose's plane), to a crisp
/// edge standing out of the face's inside, the last of it pale.
const RIM: [P2; 5] = [[0.0, 0.177], [0.016, 0.212], [0.045, 0.245], [0.081, 0.2632], [0.085, 0.265]];
/// Beside the pods' bays, which begin just behind its walls, its floor goes so far out from its middle, up to so far along the hull (z).
const BAYS: [f64; 2] = [1.1, 0.6];

/// A line of the windshield's rim round it, and how deep behind the nose's plane.
pub(super) struct Flare {
    line: Vec<P2>,
    deep: f64,
}
/// What the rest of the cabin is made from: the face's inside as a surface, the windshield's rim, what keeps behind the face and before the rear
/// wall, where the floor ends aft and fore, the skin's inside as an outline.
pub(super) struct Shell {
    pub surf: Surface<'static>,
    pub flare: Vec<Flare>,
    pub behind_face: Half,
    pub behind_rear: Half,
    pub za: f64,
    pub zf: f64,
    pub pts: Vec<P2>,
}
pub(super) fn shell(rooms: &Rooms, s: &Shape, half: &[Round], glass: &[P2]) -> Shell {
    let Rooms { fore, aft } = rooms;
    let (e, cabin, floor) = (ends(s), colour(mat::CABIN), floor());
    // (The skin's inside: the section moved in, over the floor.)
    let arch: Vec<P2> = half.iter().filter(|c| c.p[1] - c.n[1] * WALL_IN >= floor).map(|c| [c.p[0] - c.n[0] * WALL_IN, c.p[1] - c.n[1] * WALL_IN]).collect();
    let mut pts = vec![[arch[0][0], floor]];
    pts.extend(&arch);
    pts.extend(arch[..arch.len() - 1].iter().rev().map(|&[x, y]| [-x, y]));
    pts.push([-arch[0][0], floor]);
    let rear = rear_surface(s);
    // Its rear wall, the doorway cut in it; the doorway's sides and head, from the rear's face in to it.
    let v = |y: f64| (y - rear.at(0.0, 0.0, -REAR_IN)[1]) / (rear.at(0.0, 1.0, 0.0)[1] - rear.at(0.0, 0.0, 0.0)[1]);
    let way = doorway(v(floor));
    let mut wall: Vec<P2> = beside_the_bays(&pts).iter().map(|&[x, y]| [x, v(y)]).collect();
    wall.push(way[0]);
    wall.extend(way[2..].iter().rev());
    wall.push(way[1]);
    aft.laid(&rear, &wall, -REAR_IN, mul(cabin, 0.9), mat::CABIN, true, None);
    aft.wall(&rear, &way, [-REAR_IN, -REAR_SUNK], mul(colour(mat::DECK), 0.7), mat::CABIN, true, &|i| i != 0);
    // The face's inside, the window cut out of it.
    let up_face = unit([0.0, s.tall - s.lip, -s.nose_run]);
    let (out, lip, front) = (e.face_out, s.lip, e.front);
    let surf = Surface::new(move |x, w, h| [x + out[0] * h, lip + up_face[1] * w + out[1] * h, front + up_face[2] * w + out[2] * h], move |_, _| out, Vec::new());
    let within = |deep: f64| -> Vec<P2> { pts.iter().filter(|p| p[1] >= s.lip).map(|&[x, y]| [x, (y - s.lip + deep * out[1]) / up_face[1]]).collect() };
    let [to, deep] = LOW_IN;
    let high = keep_side(&within(FACE_IN), |[_, w]| w - to);
    let low = keep_side(&within(deep), |[_, w]| to - w);
    let flare: Vec<Flare> = RIM.iter().map(|&[out, deep]| Flare { line: inset(glass, -out), deep }).collect();
    fore.laid(&surf, &with_hole(&high, &flare[flare.len() - 1].line), -FACE_IN, mul(cabin, 0.5), mat::CABIN, true, None);
    fore.laid(&surf, &low, -deep, mul(cabin, 0.9), mat::CABIN, true, None);
    let wide = most(low.iter().map(|p| p[0]));
    fore.flat(&[surf.at(-wide, to, -deep), surf.at(wide, to, -deep), surf.at(wide, to, -FACE_IN), surf.at(-wide, to, -FACE_IN)], up_face, mul(cabin, 0.9), mat::CABIN);
    // (What is in it keeps behind both, a centimetre into them, so that nothing shows between.)
    let behind_face = Half { n: out, d: dot(out, surf.at(0.0, 0.0, 0.0)) - FACE_IN + 0.01 };
    let behind_rear = Half { n: rear.out(0.0, 0.0), d: dot(rear.out(0.0, 0.0), rear.at(0.0, 0.0, 0.0)) - REAR_IN + 0.01 };
    // The floor, out through the doorway to the hinge.
    let level = Surface::new(move |x, z, h| [x, floor + h, z], |_, _| [0.0, 1.0, 0.0], Vec::new());
    let (za, xw, xf) = (e.rear_at(floor) - REAR_IN / e.rear_out[2], way[1][0], pts[0][0].abs());
    let zf = least([front + (-deep - (floor - s.lip) * out[1]) / out[2], e.chin_at(floor) - WALL_IN]);
    // (Cut back under the bench where a pod's arm slides back into its well.)
    let [bays_out, bays_to] = BAYS;
    let port = [
        [xw, hinge()[1]],
        [xw, za],
        [bays_out, za],
        [bays_out, WELL.aft],
        [WELL.back, WELL.aft],
        [WELL.back, WELL.fore],
        [bays_out, WELL.fore],
        [bays_out, bays_to],
        [xf, bays_to],
        [xf, zf],
    ];
    let all: Vec<P2> = port.iter().copied().chain(port.iter().rev().map(|&[x, z]| [-x, z])).collect();
    fore.laid(&level, &all, 0.0, colour(mat::FLOOR), mat::FLOOR, false, None);
    Shell { surf, flare, behind_face, behind_rear, za, zf, pts }
}
/// Its rear wall's outline: no further out than its floor beside the pods' bays, which are open at the hull's rear, up to over their heads.
fn beside_the_bays(pts: &[P2]) -> Vec<P2> {
    const OVER: f64 = 1.3;
    let [out, _] = BAYS;
    let half: Vec<P2> = pts.iter().copied().filter(|p| p[0] > -1e-9).collect();
    let Some(k) = half.iter().position(|p| p[1] > OVER) else { return pts.to_vec() };
    let (a, b) = (half[k - 1], half[k]);
    let mut port = vec![[out, half[0][1]], [out, OVER], [a[0] + ((b[0] - a[0]) * (OVER - a[1])) / (b[1] - a[1]), OVER]];
    port.extend(&half[k..]);
    let star = port.iter().rev().filter(|p| p[0] > 1e-9).map(|&[x, y]| [-x, y]).collect::<Vec<P2>>();
    [port, star].concat()
}
/// Its skin's inside alone, dark, from the rear wall to the face.
pub(super) fn skin(fore: &Mesh, pts: &[P2], behind_face: &Half, za: f64, zf: f64) {
    let (n, d) = (behind_face.n, behind_face.d - 0.01);
    let end = |[x, y]: P2| least([zf, (d - n[0] * x - n[1] * y) / n[2]]);
    for l in pts.windows(2) {
        let (a, b) = (l[0], l[1]);
        let inward = unit([-(b[1] - a[1]), b[0] - a[0], 0.0]);
        let facing = if dot(inward, [-a[0], 1.0 - a[1], 0.0]) > 0.0 { inward } else { mul(inward, -1.0) };
        fore.flat(&[[a[0], a[1], za], [b[0], b[1], za], [b[0], b[1], end(b)], [a[0], a[1], end(a)]], facing, mul(colour(mat::CABIN), 0.3), mat::CABIN);
    }
}

/// The windshield's rim from inside: from line to line round it, smooth where those are; from its edge back to the face's inside.
#[allow(clippy::needless_range_loop)]
pub(super) fn rim(mesh: &Mesh, surf: &Surface, flare: &[Flare]) {
    let n = flare[0].line.len();
    let on = |i: usize, k: usize| {
        let [x, v] = flare[k].line[i % n];
        surf.at(x, v, -flare[k].deep)
    };
    let ways: Vec<Vec<V3>> = (0..flare.len() - 1)
        .map(|k| {
            (0..n)
                .map(|i| {
                    let (a, b, c) = (on(i, k), on(i + 1, k), on(i, k + 1));
                    let way = unit(cross(sub(b, a), sub(c, a)));
                    // (Into the cabin.)
                    if dot(way, surf.out(0.0, 0.0)) > 0.0 { mul(way, -1.0) } else { way }
                })
                .collect()
        })
        .collect();
    // (A corner's normal: its own edge's, and the next one's unless the line turns there.)
    let corner = |e: usize, i: usize, k: usize| {
        let of = |edge: usize| {
            let both = [k.checked_sub(1).and_then(|k| ways.get(k)), ways.get(k)];
            let mut all = both.iter().flatten().map(|w| w[edge % n]);
            let first = all.next().unwrap_or([0.0; 3]);
            unit(all.fold(first, add))
        };
        let (own, beside) = (of(e), of(if i == e { e + n - 1 } else { e + 1 }));
        Corner::at(on(i, k), if dot(own, beside) > 0.86 { unit(add(own, beside)) } else { own })
    };
    let (last, cabin) = (&flare[flare.len() - 1], colour(mat::CABIN));
    for e in 0..n {
        for k in 0..flare.len() - 1 {
            let quad = [corner(e, e, k), corner(e, e + 1, k), corner(e, e + 1, k + 1), corner(e, e, k + 1)];
            mesh.poly(&quad, mul(cabin, if k + 2 < flare.len() { 1.1 } else { 1.6 }), mat::CABIN, How::facing(ways[k][e]));
        }
    }
    mesh.wall(surf, &last.line, [-last.deep, -FACE_IN], mul(cabin, 0.4), mat::CABIN, false, &every);
}
