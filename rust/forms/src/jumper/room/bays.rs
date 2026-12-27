//! A bay of the puddle jumper's inside, one side of it, and its ceiling (today's `ships/room.ts` `bay`, `shellOf`, `ceiling`).
use super::{BLACK, Bay, Open, RECESS, Run, STEEL, Side, VAULT, WALL, WARM, WIDE, groove, inner, out_at, run, slice, tray};
use crate::jumper::mesh::{Corner, How, Mesh, mat, mul, unit};
use crate::jumper::relief::{Surface, most};
use crate::jumper::{P2, V3};
use base::sums::length;

/// A lamp, from so high to so high, its face out to so far from the middle.
const LAMP: [f64; 3] = [1.5, 1.561, 0.997];
const BAR: V3 = [0.86, 0.78, 0.66];
/// A strut that steps in twice as it goes down, its steps' feet so high: its post's inner face and its own; then between the two, up its back from
/// the floor, down the post.
fn strut_of([low, high]: P2) -> ([P2; 6], [P2; 6]) {
    (
        [[0.9, 0.0], [0.9, low], [0.95, low + 0.05], [0.95, high], [1.0, high + 0.05], [1.0, 1.56]],
        [[0.945, 0.0], [0.945, low - 0.02], [0.995, low + 0.03], [0.995, high - 0.02], [1.043, high + 0.028], [1.043, 0.0]],
    )
}

/// One side of a bay.
pub fn bay(mesh: &Mesh, s: &Side, b: &Bay) {
    let Bay { post, shell, to, strut, wall, open } = *b;
    let aft = post - shell;
    if wall.is_none() {
        shell_of(mesh, s, post, shell, strut, open);
    }
    // Its groove up the vault; the recess under that, black, a ledge at its foot; its wall.
    let (groove, cabin) = (groove(), inner());
    let foot = [out_at(&groove, RECESS.high), RECESS.high];
    let mut up = vec![foot];
    up.extend(groove.iter().filter(|p| p[1] > RECESS.high));
    run(mesh, s, &up, to, aft, mul(cabin, 1.02), mat::CABIN, Run { smooth: true, every: 0.07, back: false });
    let back = WALL[1][0] + RECESS.deep;
    run(mesh, s, &[WALL[1], [back, RECESS.low]], to, aft, mul(cabin, 0.5), mat::CABIN, Run::default());
    run(mesh, s, &[[back, RECESS.low], [back, RECESS.high]], to, aft, BLACK, mat::GAP, Run::default());
    run(mesh, s, &[[back, RECESS.high], foot], to, aft, BLACK, mat::GAP, Run::default());
    // (Its ends clear of the posts' and the shells' own faces there.)
    for (z, way) in [(to + 0.001, 1.0), (aft - 0.001, -1.0)] {
        slice(mesh, s, &[[foot[0] - 0.004, RECESS.low], [back, RECESS.low], [back, RECESS.high], [foot[0] - 0.004, RECESS.high]], z, way, BLACK, mat::GAP);
    }
    let end = wall.unwrap_or(post - WIDE);
    let col = mul(cabin, 0.98);
    let Some(open) = open.filter(|o| !(o.z[0] >= end || o.z[1] <= to)) else {
        return run(mesh, s, &WALL, to, end, col, mat::CABIN, Run::default());
    };
    // (Over the opening all along; beside it, down to the floor.)
    let (foot, head) = (WALL[0], WALL[1]);
    let top = [out_at(&WALL, open.up - s.floor), open.up - s.floor];
    run(mesh, s, &[top, head], to, end, col, mat::CABIN, Run::default());
    if open.z[0] > to {
        run(mesh, s, &[foot, top], to, open.z[0], col, mat::CABIN, Run::default());
    }
    if open.z[1] < end {
        run(mesh, s, &[foot, top], open.z[1], end, col, mat::CABIN, Run::default());
    }
}
/// Its post, the shell of the vault over it, its lamp under that.
fn shell_of(mesh: &Mesh, s: &Side, post: f64, shell: f64, strut: Option<P2>, open: Option<Open>) {
    let aft = post - shell;
    let (groove, cabin) = (groove(), inner());
    // Their faces fore and aft, their inner sides; a strut's back, the post behind it. (Their feet cut off where the wall is open behind the bench.)
    let foot = open.filter(|o| o.z[0] < post && o.z[1] > post - WIDE).map_or(0.0, |o| o.up - s.floor);
    let raise = |line: &[P2]| -> Vec<P2> { line.iter().map(|&[x, h]| [x, most([h, foot])]).collect() };
    let (within, gap) = match strut {
        Some(strut) => {
            let (within, gap) = strut_of(strut);
            (raise(&within), Some(raise(&gap)))
        }
        None => (raise(&[[1.0, 0.0], [1.0, 1.56]]), None),
    };
    let deep = WALL[0][0] + 0.015;
    for (z, way) in [(post, 1.0), (post - WIDE, -1.0)] {
        let mut face = within.clone();
        face.extend([[deep, 1.566], [deep, foot]]);
        face.extend(gap.iter().flatten().rev());
        slice(mesh, s, &face, z, way, mul(STEEL, if way > 0.0 { 1.0 } else { 0.8 }), mat::CABIN);
    }
    run(mesh, s, &within, post - WIDE, post, mul(STEEL, 1.15), mat::CABIN, Run::default());
    if let Some(gap) = &gap {
        run(mesh, s, &gap[..5], post - WIDE, post, mul(STEEL, 0.6), mat::CABIN, Run { back: true, ..Run::default() });
        run(mesh, s, &[gap[5], gap[4]], post - WIDE, post, mul(STEEL, 0.75), mat::CABIN, Run::default());
    }
    for (z, way) in [(post, 1.0), (aft, -1.0)] {
        for i in 0..VAULT.len() - 1 {
            slice(mesh, s, &[VAULT[i], VAULT[i + 1], groove[i + 1], groove[i]], z, way, mul(STEEL, if way > 0.0 { 0.95 } else { 0.7 }), mat::CABIN);
        }
    }
    run(mesh, s, &VAULT, aft, post, mul(cabin, 1.08), mat::CABIN, Run { smooth: true, ..Run::default() });
    run(mesh, s, &[groove[0], VAULT[0]], aft, post, mul(cabin, 0.7), mat::CABIN, Run::default());
    run(mesh, s, &[WALL[1], [WALL[0][0] + 0.003, 1.566]], aft, post, mul(cabin, 0.7), mat::CABIN, Run::default());
    run(mesh, s, &[VAULT[8], groove[8]], aft, post, mul(cabin, 0.6), mat::CABIN, Run::default());
    mesh.rounded(35.0, || lamp(mesh, s, post, shell));
}
/// A bay's lamp: a sheet bent over its front, shut at its ends. (Where it is on that: along it, round it; how long it is.)
fn lamp(mesh: &Mesh, s: &Side, post: f64, shell: f64) {
    let [low, high, face] = LAMP;
    let long = shell - WIDE - 0.004;
    let round = [[WALL[0][0], low - 0.004], [1.05, low - 0.003], [1.028, low], [1.009, low + 0.009], [1.0, low + 0.023], [face, low + 0.04], [face, high]];
    let mut up = 0.0;
    for l in round.windows(2) {
        let (p, q) = (l[0], l[1]);
        let tall = length([q[0] - p[0], q[1] - p[1]]);
        let n = unit([-s.side * (q[1] - p[1]), q[0] - p[0], 0.0]);
        let on = |c: P2, u: f64, l: f64| Corner { p: s.at(c, post - WIDE - u), n, l: Some([u, l]), lit: None };
        mesh.poly(
            &[on(p, 0.0, up), on(p, long, up), on(q, long, up + tall), on(q, 0.0, up + tall)],
            WARM,
            mat::GRILLE,
            How { facing: Some(n), size: Some([long, 1.0]), edges: None },
        );
        up += tall;
    }
    let mut end = round.to_vec();
    end.push([WALL[0][0], high]);
    for (z, way) in [(post - WIDE, 1.0), (post - WIDE - long, -1.0)] {
        slice(mesh, s, &end, z, way, mul(STEEL, 0.8), mat::CABIN);
    }
}

fn rect(x0: f64, x1: f64, z0: f64, z1: f64) -> [P2; 4] {
    [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}
/// The ceiling from one place to another: black, at each bay a tray hung under it, its two pairs of bars of light, pale between them, the aft ones
/// shorter.
pub fn ceiling(mesh: &Mesh, floor: f64, from: f64, to: f64, bays: &[Bay]) {
    let level = |high: f64| Surface::new(move |x, z, o| [x, floor + high - o, z], |_, _| [0.0, -1.0, 0.0], Vec::new());
    let (t, cabin) = (tray(), inner());
    let (high, half, over) = (t.high, t.half, t.over);
    let (edge, top) = (VAULT[8], groove()[8]);
    mesh.laid(&level(over), &rect(-top[0] - 0.03, top[0] + 0.03, from, to), 0.0, mul(cabin, 0.16), mat::CABIN, false, None);
    for &Bay { post, shell, .. } in bays {
        let aft = post - shell - 0.015;
        mesh.shaded(&level(high), &rect(-half, half, aft, post), 0.0, mul(cabin, 0.46), mat::CABIN, &|_, _| 1.0, 0.16);
        for side in [1.0, -1.0] {
            run(mesh, &Side::new(side, floor, |_| 0.0), &[edge, [half, high]], aft, post, mul(cabin, 0.7), mat::CABIN, Run::default());
        }
        let end = [[-edge[0], edge[1]], [-half, high], [half, high], [edge[0], edge[1]], [top[0], over], [-top[0], over]];
        for (z, way) in [(post, 1.0), (aft, -1.0)] {
            let across = Surface::new(move |x, h, _| [x, floor + h, z], |_, _| [0.0, 0.0, 1.0], Vec::new());
            mesh.laid(&across, &end, 0.0, mul(cabin, if way > 0.0 { 0.75 } else { 0.5 }), mat::CABIN, way < 0.0, None);
        }
        let (fore, rear) = (post - 0.05, post - shell + 0.035);
        for side in [1.0, -1.0] {
            let bar = |z: f64, long: f64| {
                mesh.laid(&level(high), &rect(side * 0.03, side * (long + 0.012), z - 0.034, z + 0.034), 0.002, mul(cabin, 0.2), mat::GAP, false, None);
                mesh.laid(&level(high), &rect(side * 0.04, side * long, z - 0.022, z + 0.022), 0.004, BAR, mat::LAMP, false, None);
            };
            bar(fore, 0.498);
            bar(rear, 0.39);
            let pale = if side > 0.0 {
                [[0.03, rear + 0.045], [0.39, rear + 0.045], [0.39, fore - 0.045], [0.075, fore - 0.045]]
            } else {
                [[-0.39, rear + 0.045], [-0.045, rear + 0.045], [0.0, fore - 0.045], [-0.39, fore - 0.045]]
            };
            mesh.laid(&level(high), &pale, 0.003, mul(cabin, 0.85), mat::CABIN, false, None);
        }
    }
}
