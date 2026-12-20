//! The puddle jumper's inside (today's `ships/cabin.ts`): a room (room.rs) narrower than its hull, the hull's pods in their bays either side of it;
//! its cockpit (cockpit.rs), seen through the windshield; behind a bulkhead that leans (bulkhead.rs) its aft cabin, seen with its ramp down: padded
//! benches down both sides (`cabin/bench.rs`), over them a raised band, a lamp, the vault; its rear wall with the doorway in it. In the hull's own
//! frame, m; heights over its floor, which is level with the ramp's hinge. Sums in today's order, to the bit.
mod bench;
mod shell;

use super::bulkhead::{aft_face, bulkhead, leaf, sides_of};
use super::cockpit::{HUNG, LONG, cockpit};
use super::laid::every;
use super::mesh::{Mesh, Tube, colour, mat, mul};
use super::ramp::{TILE, hinge};
use super::relief::Surface;
use super::room::{Bay, Open, Side, bay, ceiling, hung, tray, tubes_of};
use super::shape::{Round, Shape};
use super::{P2, V3};

pub(crate) use super::pods::WELL;

/// How high its floor is in the hull: level with the hinge, so that the ramp, down, carries on from it (today's `FLOOR`).
pub fn floor() -> f64 {
    hinge()[0]
}
/// Forward of the hinge: its aft cabin's posts; its shells so long. Where the bulkhead is along the ship, its fore face at its doorway's head
/// (today's `BULKHEAD`).
pub(crate) const POSTS: [f64; 3] = [0.49, 1.206, 1.922];
pub(crate) const SHELL: f64 = 0.345;
pub fn bulkhead_at() -> f64 {
    hinge()[1] + 2.36
}
/// Its struts' steps, lower than the cockpit's.
const STRUT: P2 = [0.88, 1.16];
/// The handles overhead: so far out from the middle, so long, hung so far down, so thick (half of it).
const HANDLE: [f64; 4] = [0.31, 0.24, 0.075, 0.007];
const CHROME: V3 = [0.56, 0.56, 0.57];

/// What the inside is made in, apart from the hull: `fore` what can be seen through the windshield, the bulkhead and its door shut; `aft` the rest,
/// the aft cabin.
pub struct Rooms {
    pub fore: Mesh,
    pub aft: Mesh,
}
/// The cabin: the face's inside, its floor, the cockpit, the bulkhead, the aft cabin, its rear wall with the doorway in it. `half`: the hull's
/// section, its port half from the middle of its floor; `glass`: the windshield's outline on the face; `leaves`: what the bulkhead's two doors are
/// made in, port and starboard, shut.
pub fn cabin(rooms: &Rooms, s: &Shape, half: &[Round], glass: &[P2], leaves: Option<&[Mesh; 2]>) {
    let Rooms { fore, aft } = rooms;
    let (floor, wall, hinge) = (floor(), bulkhead_at(), hinge()[1]);
    let at = |d: f64| hinge + d;
    let shell::Shell { surf, flare, behind_face, behind_rear, za, zf, pts } = shell::shell(rooms, s, half, glass);
    // (From as far as the coarsest level of detail serves, a few pixels through its windshield: its skin's inside alone, dark, from the rear wall
    // to the face.)
    if fore.level == 3 {
        return shell::skin(fore, &pts, &behind_face, za, zf);
    }
    let level = Surface::new(move |x, z, h| [x, floor + h, z], |_, _| [0.0, 1.0, 0.0], Vec::new());
    let (mx, mz) = (1.5 * TILE, aft_face(wall, 0.0) - 0.002);
    let rubber = [[-mx, za + 0.02], [mx, za + 0.02], [mx, mz], [-mx, mz]];
    aft.laid(&level, &rubber, 0.012, colour(mat::RUBBER), mat::RUBBER, false, Some(&|x, z| [x + mx, z - za - 0.02]));
    aft.wall(&level, &rubber, [0.0, 0.012], mul(colour(mat::RUBBER), 0.5), mat::CABIN, false, &every);
    // The cockpit, up to the bulkhead; aft of that the cabin's bays, the last one cut short by it as it leans.
    let inside = sides_of(floor, wall);
    let ahead = cockpit(fore, floor, wall, behind_face, inside.fore);
    shell::rim(&fore.inside(Vec::new(), ahead.tubes()), &surf, &flare);
    let sides = [1.0, -1.0].map(|side| Side::new(side, floor, |_| 0.0));
    let open = Some(Open { z: [WELL.aft, WELL.fore], up: WELL.high });
    let bays: [Bay; 3] = std::array::from_fn(|i| Bay {
        post: at(POSTS[i]),
        shell: SHELL,
        to: if i > 0 { at(POSTS[i - 1]) } else { at(-1.3) },
        strut: (i % 2 == 0).then_some(STRUT),
        wall: None,
        open,
    });
    let last = Bay { post: at(POSTS[2]) + 0.8, shell: 0.2, to: at(POSTS[2]), strut: None, wall: Some(at(POSTS[2]) + 1.2), open };
    // (Its grooves' lamps, lighting its vault from under it, kept with its lamps overhead; its bays' lamps its side lamps.)
    let roofed = |t: Tube| if t.up { Tube { roof: true, ..t } } else { t };
    let tubes = |q: &Side| bays.iter().flat_map(|b| tubes_of(q, b)).chain(tubes_of(q, &Bay { post: wall + 0.1, ..last })).map(roofed).collect::<Vec<_>>();
    let mesh = aft.inside(vec![behind_rear, inside.aft], sides.iter().flat_map(tubes).collect());
    for q in &sides {
        for b in bays.iter().chain([&last]) {
            bay(&mesh, q, b);
        }
    }
    ceiling(&mesh, floor, at(-1.4), wall + 0.2, &bays);
    handles(&mesh, &bays, floor + tray().over);
    for [x, y, z] in &spots()[2..] {
        hung(&mesh, [*x, *y, *z], floor + tray().over - y);
    }
    bulkhead(&ahead, &mesh, &fore.inside(Vec::new(), [ahead.tubes(), mesh.tubes()].concat()), floor, wall);
    // (Its doors, each face lit by the lamps of the room it faces.)
    for (k, side) in [1.0, -1.0].into_iter().enumerate() {
        if let Some(leaves) = leaves {
            leaf(&leaves[k].inside(Vec::new(), ahead.tubes()), &leaves[k].inside(Vec::new(), mesh.tubes()), side, floor, wall);
        }
    }
    for q in &sides {
        bench::benches(&mesh, q, &bays);
    }
}
/// A handle to hold on to either side between its trays, hung from the black over them, a small box behind it.
fn handles(mesh: &Mesh, bays: &[Bay], top: f64) {
    let [out, long, down, thick] = HANDLE;
    for &Bay { post, .. } in bays {
        let z = post - SHELL - 0.195;
        for side in [1.0, -1.0] {
            let (x, reach, low) = (side * out, long / 2.0, top - down);
            mesh.rod([x, low, z - reach], [x, low, z + reach], thick, CHROME, mat::CABIN);
            for end in [z - reach, z + reach] {
                mesh.block([x - thick, low - thick, end - thick], [x + thick, top, end + thick], CHROME, mat::CABIN);
            }
            mesh.block([x - 0.03, top - 0.022, z - 0.06], [x + 0.03, top, z + 0.06], mul(colour(mat::CABIN), 0.55), mat::CABIN);
        }
    }
}

/// The small lamps hung overhead, each a beam straight down: the cockpit's two by the bulkhead, then two by the ramp (today's `SPOTS`).
pub fn spots() -> [V3; 4] {
    let up = |h: f64| floor() + h;
    let (ahead, behind) = (|side: f64| [side * HUNG.x, up(HUNG.high), bulkhead_at() + HUNG.d], |side: f64| [side * 0.36, up(1.95), hinge()[1] - 0.7]);
    [ahead(1.0), ahead(-1.0), behind(1.0), behind(-1.0)]
}
/// Where its cabin's lamps are overhead, fore and aft, for the light in it (today's `LAMPS`).
pub fn lamps() -> [V3; 2] {
    [[0.0, floor() + 1.9, bulkhead_at() + LONG * 0.3], [0.0, floor() + 1.9, hinge()[1] + POSTS[1]]]
}
