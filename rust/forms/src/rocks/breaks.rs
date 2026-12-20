//! How a rock breaks: blocks as cracks cut them, their corners and edges broken off; beds piled on one another; basalt's columns; rock that splinters;
//! each form's pieces in a bedrock's style, and the bedrock itself where it shows.
use core::f64::consts::PI;

use base::stream::Stream;
use base::sums::{cos, length, sin, sqrt};
use rules::environment::Rock;

use super::solid::Side;
use super::{Form, Style, V3, dot, spun, style_of, unit};

/// One solid piece of a rock: its sides and the way across its beds; how worn (0: as it broke, its edges' rims alone), how uneven then; how wide its
/// edges' rim; its own tone.
#[derive(Clone, Debug)]
pub struct Piece {
    pub sides: Vec<Side>,
    pub up: V3,
    pub wear: u32,
    pub rough: f64,
    pub rim: f64,
    pub tone: f64,
}
/// A solid not yet a piece: its sides, its beds' way.
type Solid = (Vec<Side>, V3);
/// A whole turn, as today's writes it: not the round number, and its rocks hang on it.
#[allow(clippy::approx_constant)]
const ROUND: f64 = 6.283;
const UP: V3 = [0.0, 1.0, 0.0];
const ALONG: V3 = [0.0, 0.0, 1.0];

fn between(r: &mut Stream, a: f64, b: f64) -> f64 {
    a + (b - a) * r.share()
}
fn sign(r: &mut Stream) -> f64 {
    if r.share() < 0.5 { 1.0 } else { -1.0 }
}
/// (As today's: nothing of nothing.)
fn sign_of(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        v
    }
}

/// A block as cracks cut it: three pairs of sides, nearly square to one another (`askew`), `size` its halves along x, y and z; then some of its
/// corners and edges broken off, and its broad sides in two, one part at a slant to the other.
fn block(r: &mut Stream, size: V3, (askew, corners, chips): (f64, u32, u32), deep: f64) -> Solid {
    let least = size[0].min(size[1]).min(size[2]);
    let mut sides: Vec<Side> = Vec::new();
    for (k, long) in size.iter().enumerate() {
        for s in [1.0, -1.0] {
            let mut way = [0.0; 3];
            for (i, w) in way.iter_mut().enumerate() {
                *w = if i == k { s } else { (r.share() - 0.5) * 2.0 * askew };
            }
            let n = unit(way);
            sides.push(Side { n, d: long * between(r, 0.9, 1.06) });
        }
    }
    let off = |sides: &mut Vec<Side>, way: V3, at: V3, depth: f64| {
        let n = unit(way);
        sides.push(Side { n, d: dot(n, at) - depth });
    };
    for _ in 0..corners {
        let s = [sign(r), sign(r), sign(r)];
        let mut way = [0.0; 3];
        for k in 0..3 {
            way[k] = s[k] * between(r, 0.55, 1.25) * least / size[k];
        }
        let at: V3 = core::array::from_fn(|k| s[k] * size[k]);
        let depth = least * between(r, 0.12, 0.62) * deep;
        off(&mut sides, way, at, depth);
    }
    for _ in 0..chips {
        let k = (r.share() * 3.0).floor() as usize;
        let s = [sign(r), sign(r), sign(r)];
        let mut way = [0.0; 3];
        for j in 0..3 {
            way[j] = if j == k { (r.share() - 0.5) * 0.5 } else { s[j] * between(r, 0.45, 1.2) };
        }
        let at: V3 = core::array::from_fn(|j| if j == k { 0.0 } else { s[j] * size[j] });
        let depth = least * between(r, 0.04, 0.22) * deep;
        off(&mut sides, way, at, depth);
    }
    for i in 0..4 {
        let k = (r.share() * 3.0).floor() as usize;
        let s = if i > 0 { sign(r) } else { 1.0 };
        let which = if i > 0 { k } else { 1 };
        let mut tilt = [0.0; 3];
        for (j, t) in tilt.iter_mut().enumerate() {
            *t = if j == which { s } else { (r.share() - 0.5) * 0.7 };
        }
        let at: V3 = core::array::from_fn(|j| if j == which { s * size[j] } else { 0.0 });
        let depth = least * between(r, 0.0, 0.1);
        off(&mut sides, tilt, at, depth);
    }
    (sides, UP)
}
fn cracks(s: &Style) -> (f64, u32, u32) {
    (s.askew, s.corners, s.chips)
}

/// Sides turned round a way, then moved.
fn turned((sides, up): Solid, axis: V3, a: f64) -> Solid {
    (sides.into_iter().map(|s| Side { n: spun(s.n, axis, a), d: s.d }).collect(), spun(up, axis, a))
}
fn moved((sides, up): Solid, to: V3) -> Solid {
    (sides.into_iter().map(|s| Side { n: s.n, d: s.d + dot(s.n, to) }).collect(), up)
}
fn turned_piece(p: Piece, axis: V3, a: f64) -> Piece {
    let (sides, up) = turned((p.sides, p.up), axis, a);
    Piece { sides, up, ..p }
}
fn moved_piece(p: Piece, to: V3) -> Piece {
    let (sides, up) = moved((p.sides, p.up), to);
    Piece { sides, up, ..p }
}
/// A block laid: leaning a little any way, turned about the up way, its middle there.
fn laid(r: &mut Stream, solid: Solid, lean: f64, at: V3) -> Solid {
    let way = [cos(r.share() * ROUND), 0.0, sin(r.share() * ROUND)];
    let about = r.share() * ROUND;
    let by = lean * (r.share() - 0.5) * 2.0;
    moved(turned(turned(solid, UP, about), unit(way), by), at)
}
fn whole((sides, up): Solid, style: &Style, wear: u32, tone: f64) -> Piece {
    Piece { sides, up, wear, rough: if wear > 0 { style.rough } else { 0.0 }, rim: style.rim, tone }
}

/// A block in its beds: piled on one another, each a little wider or narrower than the next, its own corners broken.
fn bedded(r: &mut Stream, size: V3, style: &Style, wear: u32, thick: f64) -> Vec<Piece> {
    let (all, _) = block(r, size, (style.askew, style.corners, 1), 1.0);
    let mut out = Vec::new();
    let mut y = -size[1];
    while y < size[1] - 0.02 {
        let top = size[1].min(y + thick * between(r, 0.65, 1.45));
        let high = if size[1] - top < 0.4 * thick { size[1] } else { top };
        let (x, z) = ((r.share() - 0.5) * 0.06, (r.share() - 0.5) * 0.06);
        let k = between(r, 0.88, 1.04);
        let mut own: Vec<Side> = all.iter().filter(|s| s.n[1].abs() < 0.8).map(|s| Side { n: s.n, d: s.d * k + s.n[0] * x + s.n[2] * z }).collect();
        for _ in 0..4 {
            let a = r.share() * ROUND;
            let n = unit([cos(a), (r.share() - 0.5) * 0.7, sin(a)]);
            own.push(Side { n, d: dot(n, [sign_of(n[0]) * size[0], (y + high) / 2.0, sign_of(n[2]) * size[2]]) - between(r, 0.05, 0.3) * size[2] });
        }
        own.push(Side { n: UP, d: high });
        own.push(Side { n: [0.0, -1.0, 0.0], d: -y + 0.01 });
        let tone = between(r, 0.95, 1.05);
        out.push(Piece { sides: own, up: UP, wear, rough: if wear > 0 { style.rough * 0.5 } else { 0.0 }, rim: style.rim.min(0.3 * (high - y)), tone });
        y = high;
    }
    out
}
/// A basalt column: five or six sides, `long` its half length along y.
fn column(r: &mut Stream, radius: f64, long: f64, at: V3) -> Solid {
    let many = if r.share() < 0.35 { 5 } else { 6 };
    let from = r.share();
    let mut sides: Vec<Side> = Vec::new();
    for i in 0..many {
        let a = ((f64::from(i) + from + (r.share() - 0.5) * 0.28) / f64::from(many)) * 2.0 * PI;
        sides.push(Side { n: [cos(a), 0.0, sin(a)], d: radius * between(r, 0.9, 1.08) });
    }
    for s in [1.0, -1.0] {
        let n = unit([(r.share() - 0.5) * 0.3, s, (r.share() - 0.5) * 0.3]);
        sides.push(Side { n, d: long });
    }
    for _ in 0..3 {
        let a = r.share() * ROUND;
        let n = unit([cos(a), between(r, 0.5, 1.6), sin(a)]);
        sides.push(Side { n, d: dot(n, [cos(a) * radius, long, sin(a) * radius]) - radius * between(r, 0.08, 0.4) });
    }
    moved((sides, UP), at)
}
/// Rock that splinters: no pair of sides alike, a dozen flat ones any way.
fn splinter(r: &mut Stream, size: V3) -> Solid {
    let mut sides = Vec::new();
    for i in 0..13 {
        let up = 1.0 - (2.0 * (f64::from(i) + 0.5)) / 13.0;
        let a = f64::from(i) * 2.4 + (r.share() - 0.5) * 0.9;
        let flat = sqrt(1.0 - up * up);
        let n = unit([cos(a) * flat + (r.share() - 0.5) * 0.3, up, sin(a) * flat + (r.share() - 0.5) * 0.3]);
        sides.push(Side { n, d: length([n[0] * size[0], n[1] * size[1], n[2] * size[2]]) * between(r, 0.72, 1.0) });
    }
    let up = unit([r.share() - 0.5, r.share(), r.share() - 0.5]);
    (sides, up)
}

/// A form's pieces, in a bedrock of that style. Longest along x, its middle near the ground's own level: how deep it lies is its own.
pub fn pieces_of(rock: Rock, form: Form, r: &mut Stream) -> Vec<Piece> {
    let style = style_of(rock);
    let (wide, thick, wear) = (style.wide, style.thick, style.wear);
    let long = 0.56;
    let w = long * wide * between(r, 0.9, 1.1);
    let t = long * thick * between(r, 0.9, 1.12);
    let slate = rock == Rock::Slate;
    // (In its beds where it has some, a ledge each; worn, one boulder: its beds are painted on it.)
    let beds_in = |r: &mut Stream, size: V3, lean: f64, at: V3| -> Vec<Piece> {
        let way = unit([r.share() - 0.5, 0.0, r.share() - 0.5]);
        let a = r.share() * ROUND;
        let b = lean * (r.share() - 0.5) * 2.0;
        let all = if style.bed != 0.0 { bedded(r, size, &style, 0, style.bed) } else { vec![whole(block(r, size, cracks(&style), 1.0), &style, 0, 1.0)] };
        all.into_iter().map(|p| moved_piece(turned_piece(turned_piece(p, UP, a), way, b), at)).collect()
    };
    let boulder = |r: &mut Stream, size: V3, lean: f64, at: V3, tone: f64| {
        let cut = block(r, size, cracks(&style), 1.4);
        whole(laid(r, cut, lean, at), &style, wear, tone)
    };
    match form {
        // A boulder; one standing on its end; one lying long and low, most of it in the ground; a great one and a small one against it.
        Form::Rock => vec![boulder(r, [long, if slate { 0.24 } else { t.max(0.3) }, w], 0.3, [0.0, 0.15, 0.0], 1.0)],
        Form::Rock2 => {
            // (On its end: its beds upright.)
            let size = [0.54, if slate { 0.14 } else if rock == Rock::Sandstone { 0.27 } else { 0.36 }, 0.4 * between(r, 0.9, 1.1)];
            let cut = block(r, size, cracks(&style), 1.4);
            let on_end = between(r, 1.2, 1.5);
            let about = r.share() * ROUND;
            vec![whole(moved(turned(turned(cut, ALONG, on_end), UP, about), [0.0, 0.28, 0.0]), &style, wear, 1.0)]
        }
        Form::Rock3 => vec![boulder(r, [0.72, 0.25, 0.46], 0.16, [0.0, 0.07, 0.0], 1.0)],
        Form::Rock4 => {
            let great = boulder(r, [0.44, if slate { 0.22 } else { 0.34 }, 0.38], 0.35, [-0.16, 0.15, 0.0], 1.0);
            let side = if r.share() < 0.5 { 1.0 } else { -1.0 };
            let small = boulder(r, [0.24, if slate { 0.1 } else { 0.17 }, 0.2], 0.6, [0.42, 0.08, 0.14 * side], 0.96);
            vec![great, small]
        }
        // A block as it broke; a slab lying at a slant; a few tumbled together; the bedrock itself showing.
        Form::Rock5 => match rock {
            Rock::Basalt => {
                let lying = turned(column(r, 0.32, 0.54, [0.0; 3]), ALONG, 1.45);
                vec![whole(laid(r, lying, 0.2, [0.0, 0.2, 0.0]), &style, 0, 1.0)]
            }
            Rock::Quartz => {
                let sharp = splinter(r, [0.5, 0.42, 0.4]);
                vec![whole(laid(r, sharp, 0.5, [0.0, 0.16, 0.0]), &style, 0, 1.0)]
            }
            _ => beds_in(r, [long, t.max(0.28), w], 0.3, [0.0, 0.17, 0.0]),
        },
        Form::Rock6 => {
            if slate {
                beds_in(r, [0.62, 0.12, 0.42], 0.5, [0.0, 0.1, 0.0])
            } else {
                let slab = block(r, [0.62, 0.15, 0.44], cracks(&style), 1.0);
                vec![whole(laid(r, slab, 0.42, [0.0, 0.12, 0.0]), &style, 0, 1.0)]
            }
        }
        Form::Rock7 => [[0.36, 0.26, 0.28, -0.22, 0.14, 0.06], [0.24, 0.2, 0.2, 0.34, 0.1, 0.16], [0.2, 0.12, 0.16, 0.2, 0.07, -0.36]]
            .into_iter()
            .map(|[a, b, c, x, y, z]| {
                let one = match rock {
                    Rock::Quartz => splinter(r, [a, b, c]),
                    Rock::Basalt => {
                        let stood = column(r, 0.85 * b, a, [0.0; 3]);
                        let by = between(r, 1.2, 1.7);
                        turned(stood, ALONG, by)
                    }
                    _ => block(r, [a, if slate { b * 0.45 } else { b }, c], cracks(&style), 1.0),
                };
                let lying = laid(r, one, 0.7, [x, y, z]);
                let tone = between(r, 0.93, 1.05);
                whole(lying, &style, 0, tone)
            })
            .collect(),
        Form::Rock8 => bedrock(rock, &style, r),
        Form::Stone | Form::Stone2 => {
            // Stones: a few, the biggest first, worn or broken.
            let broken = form == Form::Stone2;
            [[0.0, 0.0, 0.3], [0.44, 0.2, 0.17], [-0.32, 0.38, 0.13], [0.1, -0.44, 0.1]]
                .into_iter()
                .map(|[x, z, radius]| {
                    let size = [radius, radius * between(r, if slate { 0.25 } else { 0.5 }, if slate { 0.4 } else { 0.72 }), radius * wide];
                    let cut = block(r, size, (style.askew, 4, 2), 1.3);
                    let lying = laid(r, cut, 0.5, [x, radius * 0.2, z]);
                    let its = Style { rough: style.rough * radius * 2.0, rim: style.rim * 0.5, ..style };
                    let tone = between(r, 0.88, 1.1);
                    whole(lying, &its, if broken { 0 } else { wear.min(4) }, tone)
                })
                .collect()
        }
    }
}

/// The bedrock where it shows: granite in round heaped blocks, basalt in columns, sandstone in ledges, limestone in blocks with gaps between, slate
/// on its edge, quartz in spires.
fn bedrock(rock: Rock, style: &Style, r: &mut Stream) -> Vec<Piece> {
    match rock {
        Rock::Granite => {
            // (A tor: blocks still in their places, their cracks opened by weather, one gone from the top.)
            let turn = r.share() * ROUND;
            let lean = between(r, 0.02, 0.09);
            let split = between(r, -0.12, 0.12);
            let high = between(r, 0.24, 0.32);
            [[split - 0.36, 0.0, 0.35, 0.4, high], [split + 0.33, 0.03, 0.32, 0.36, high - 0.05], [split - 0.16, high + 0.09, 0.38, 0.34, 0.2]]
                .into_iter()
                .enumerate()
                .map(|(i, [x, y, a, c, b])| {
                    let cut = block(r, [a, b, c], (0.07, style.corners, style.chips), 0.8);
                    let tone = between(r, 0.96, 1.05);
                    whole(turned(turned(moved(cut, [x, y, if i == 2 { 0.03 } else { 0.0 }]), ALONG, lean), UP, turn), style, 3, tone)
                })
                .collect()
        }
        Rock::Basalt => {
            let a = r.share() * ROUND;
            let lean = between(r, 0.05, 0.22);
            [[0.0, 0.0], [1.0, 0.0], [-1.0, 0.0], [0.5, 0.87], [-0.5, 0.87], [0.5, -0.87], [-0.5, -0.87], [1.5, 0.87]]
                .into_iter()
                .map(|[x, z]| {
                    let long = between(r, 0.3, 0.86);
                    let stood = column(r, 0.172, long, [x * 0.35, -0.05, z * 0.35]);
                    let tone = between(r, 0.94, 1.05);
                    whole(turned(stood, [cos(a), 0.0, sin(a)], lean), style, 0, tone)
                })
                .collect()
        }
        Rock::Slate => {
            let lean = between(r, 0.25, 0.5);
            let turn = r.share() * ROUND;
            (0..9)
                .map(|i| {
                    let from = f64::from(i - 4);
                    let x = from * 0.115 + (r.share() - 0.5) * 0.02;
                    let size = [0.055 + 0.015 * r.share(), between(r, 0.34, 0.7) * (1.0 - 0.05 * from.abs()), between(r, 0.26, 0.44)];
                    let (sides, _) = block(r, size, (0.05, style.corners, 2), 1.5);
                    let plate: (Vec<Side>, V3) = (sides, [1.0, 0.0, 0.0]);
                    let aside = (r.share() - 0.5) * 0.1;
                    let tone = between(r, 0.9, 1.08);
                    whole(turned(moved(turned(plate, ALONG, lean), [x, 0.02, aside]), UP, turn), style, 0, tone)
                })
                .collect()
        }
        Rock::Quartz => [[0.0, 0.0, 0.62, 0.22], [0.26, 0.12, 0.42, 0.18], [-0.26, 0.08, 0.48, 0.2], [0.06, -0.26, 0.34, 0.2], [-0.2, -0.22, 0.24, 0.16]]
            .into_iter()
            .map(|[x, z, tall, radius]| {
                let spire = splinter(r, [radius, tall, radius]);
                let by = between(r, 0.1, 0.45);
                let tone = between(r, 0.94, 1.06);
                whole(moved(turned(spire, unit([z + 0.01, 0.0, -x]), by), [x, 0.02, z]), style, 0, tone)
            })
            .collect(),
        Rock::Limestone => [[-0.36, -0.2, 0.3, 0.2], [0.3, -0.26, 0.32, 0.24], [-0.3, 0.3, 0.34, 0.22], [0.36, 0.26, 0.26, 0.2]]
            .into_iter()
            .map(|[x, z, a, b]| {
                let size = [a, between(r, 0.16, 0.3), b];
                let cut = block(r, size, (0.08, style.corners, style.chips), 0.9);
                let about = (r.share() - 0.5) * 0.25;
                let tone = between(r, 0.95, 1.05);
                whole(moved(turned(cut, UP, about), [x, 0.03, z]), style, 4, tone)
            })
            .collect(),
        Rock::Sandstone => {
            // Ledges, each bed set back from the one under it or jutting over it.
            let lean = between(r, 0.04, 0.14);
            bedded(r, [0.62, 0.36, 0.46], style, 0, 0.15).into_iter().map(|p| moved_piece(turned_piece(p, ALONG, lean), [0.0, 0.2, 0.0])).collect()
        }
    }
}
