//! A mushroom's shapes (`super`): an outline for each age, from an egg to a cap turned up, blended with the one its kind leans to; its cap and its stem
//! turned from it, each part told apart for the paint (draw/shaders/fungi.wgsl): a corner's u is its part (0 its stem, 1 its cap's top, 2 what is
//! under it) twice over with how far round it is, its v what is painted there twice over with how far along: up its stem, from its rim to its top, from
//! its stem to its rim. A few together, none in another.
use std::f64::consts::TAU;

use base::stream::Stream;
use base::sums::{cos, length, sin, sqrt};

use super::{Form, LAID, Mushroom, Outline};
use crate::flora::{Level, Mesh, Uv, V3, add, mat, mul, unit};
use crate::place::lerp;

/// A cap's outline, its half width 1: its rim, two places over it and its top, [out, up]; how far up its stem's top meets it, how far out.
type Lines = ([[f64; 2]; 4], f64);
const EGG: Lines = ([[0.62, -0.28], [1.0, 0.32], [0.72, 0.9], [0.0, 1.14]], -0.18);
const TURNED_UP: Lines = ([[1.0, 0.24], [0.74, 0.12], [0.38, 0.06], [0.0, 0.06]], -0.05);
fn open(of: Outline) -> Lines {
    match of {
        Outline::Convex => ([[1.0, -0.04], [0.86, 0.32], [0.5, 0.55], [0.0, 0.63]], 0.04),
        Outline::Flat => ([[1.0, -0.02], [0.82, 0.12], [0.42, 0.19], [0.0, 0.22]], 0.02),
        Outline::Funnel => ([[1.0, 0.42], [0.74, 0.27], [0.36, 0.0], [0.0, -0.12]], -0.5),
        Outline::Conical => ([[1.0, -0.05], [0.7, 0.42], [0.36, 0.84], [0.0, 1.12]], 0.1),
        Outline::Bell => ([[1.0, -0.1], [0.86, 0.6], [0.6, 1.15], [0.0, 1.45]], 0.2),
        Outline::Bun => ([[0.96, 0.0], [1.0, 0.34], [0.64, 0.7], [0.0, 0.84]], 0.06),
    }
}
/// An ink cap's before it opens: a tall cylinder, close about its stem.
const INK_BUD: Lines = ([[0.62, -0.9], [0.9, 0.3], [0.68, 1.5], [0.0, 1.95]], -0.2);

fn blend(a: Lines, b: Lines, t: f64) -> Lines {
    (core::array::from_fn(|i| core::array::from_fn(|k| lerp(a.0[i][k], b.0[i][k], t))), lerp(a.1, b.1, t))
}
/// Its cap's outline at an age, 0 its bud to 1 its oldest.
fn outline(k: &Mushroom, age: f64) -> Lines {
    let mut own = blend(open(k.opens), open(k.leans), k.by);
    own.0[3][1] += k.boss;
    let bud = if k.form == Form::InkCap { INK_BUD } else { EGG };
    // (Its bud till a fifth of its age, open by three quarters; its rim turned up at the last, one that does.)
    // (An ink cap never opens wide: it wastes away from its rim.)
    let opened = ((age - 0.15) / 0.6).clamp(0.0, 1.0) * if k.form == Form::InkCap { 0.6 } else { 1.0 };
    let old = ((age - 0.8) / 0.2).clamp(0.0, 1.0) * k.turned_up;
    let turns = !matches!(k.form, Form::InkCap | Form::Bolete | Form::Puffball | Form::Funnel);
    blend(blend(bud, own, opened * opened * (3.0 - 2.0 * opened)), TURNED_UP, if turns { 0.8 * old } else { 0.0 })
}

/// One of a kind's mushrooms: where it stands, m, how old, how big against a grown one (its cap's width), which way it leans and by how much.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct One {
    pub at: [f64; 2],
    pub age: f64,
    pub cap: f64,
    pub lean: [f64; 2],
}
/// How they stand together: the biggest first, in the middle; the rest of every age round it, each clear of those before it, or left out where none is
/// left it. A tuft's all from one foot, leaning out.
pub fn laid(k: &Mushroom) -> Vec<One> {
    let mut r = Stream::new(k.seed, LAID);
    let reach = 0.5 * k.spread * k.cap;
    let mut all: Vec<One> = Vec::with_capacity(k.many as usize);
    for i in 0..k.many {
        let first = i == 0;
        let age = if first { r.between(0.65, 0.85) } else { r.between(0.05, 1.0) };
        // (A bud a third of a grown one's width; and none quite the size of the next.)
        let cap = k.cap * lerp(0.34, 1.0, (age / 0.7).min(1.0)) * if first { 1.0 } else { r.between(0.7, 1.0) };
        for _ in 0..12 {
            let (a, d) = (r.share() * TAU, if first { 0.0 } else { sqrt(r.share()) });
            let tuft = k.form == Form::WoodTuft;
            let at = [cos(a) * d * reach, sin(a) * d * reach];
            // (A tuft's caps crowd, their stems from one foot; the others' stand clear.)
            let near = if tuft { 0.36 } else { 0.52 };
            let clear = |o: &One| length([o.at[0] - at[0], o.at[1] - at[1]]) >= near * (o.cap + cap);
            if !all.iter().all(clear) {
                continue;
            }
            let lean = if tuft { [0.55 * at[0], 0.55 * at[1]] } else { [0.1 * cap * (r.share() - 0.5), 0.1 * cap * (r.share() - 0.5)] };
            all.push(One { at, age, cap, lean });
            break;
        }
    }
    all
}

/// All of a kind's model.
pub(super) fn together(k: &Mushroom, l: &mut Level) -> Mesh {
    let mut m = Mesh { bark: k.foot, ..Mesh::default() };
    for one in laid(k) {
        let its = l.own(mat::FUNGUS);
        if k.form == Form::Puffball { puffball(&mut m, k, &one, (l.mid, its)) } else { mushroom(&mut m, k, &one, (l.mid, its)) }
    }
    m
}

/// What a part is told the paint by: its part's number, what is painted on it.
#[derive(Clone, Copy)]
struct Part {
    is: f64,
    how: f64,
    colour: V3,
    mat: f64,
}
/// A part turned round its own axis: `rings`, each its middle, how far out, how far along the part it is; its way out worked out along it. A ring of no
/// width is one point: a triangle a side.
fn turned(m: &mut Mesh, rings: &[(V3, f64, f64)], sides: usize, part: Part) {
    let ring = |i: usize| -> Vec<(V3, V3, Uv)> {
        let (c, out, along) = rings[i];
        let (a, b) = (rings[i.saturating_sub(1)], rings[(i + 1).min(rings.len() - 1)]);
        let (tr, ty) = (b.1 - a.1, b.0[1] - a.0[1]);
        (0..=sides)
            .map(|s| {
                let u = s as f64 / sides as f64;
                let (x, z) = (cos(u * TAU), sin(u * TAU));
                let n = if length([tr, ty]) < 1e-9 { [0.0, 1.0, 0.0] } else { unit([x * ty, -tr, z * ty]) };
                (add(c, [x * out, 0.0, z * out]), n, [2.0 * part.is + u, 2.0 * part.how + along])
            })
            .collect()
    };
    let mut from = ring(0);
    for (i, last) in rings.iter().enumerate().skip(1) {
        let to = ring(i);
        for s in 0..sides {
            let (a, b, c, d) = (from[s], from[s + 1], to[s + 1], to[s]);
            if last.1 <= 0.0 {
                m.tri([a.0, d.0, b.0], [a.2, d.2, b.2], part.colour, part.mat, Some([a.1, d.1, b.1]), None);
            } else {
                m.quad([a.0, d.0, c.0, b.0], [a.2, d.2, c.2, b.2], part.colour, part.mat, Some([a.1, d.1, c.1, b.1]));
            }
        }
        from = to;
    }
}

fn mushroom(m: &mut Mesh, k: &Mushroom, one: &One, (mid, its): (bool, f64)) {
    let (lines, under) = outline(k, one.age);
    let half = 0.5 * one.cap;
    // (Its stem as high as its cap's width asks, a bud's not yet up: a parasol's before its cap opens, F180.)
    let up = if k.form == Form::Parasol { (one.age / 0.35).min(1.0) } else { (one.age / 0.6).min(1.0) };
    let grown = one.cap.max(0.6 * k.cap);
    let high = k.high * grown * lerp(0.4, 1.0, up);
    // (Never within its cap: a bud's cap low over its ground, its rim clear of it.)
    let high = high.max(half * (0.05 - lines[0][1]));
    let foot = [one.at[0], -0.01, one.at[1]];
    let top = [foot[0] + one.lean[0], high, foot[2] + one.lean[1]];
    let along = |t: f64| [lerp(foot[0], top[0], t * t), lerp(foot[1], top[1], t), lerp(foot[2], top[2], t * t)];
    let r = 0.5 * k.thick * grown;
    let (at_foot, middle) = match k.form {
        // (A bulb; a cep's club, fattest while young; a funnel's narrow foot.)
        Form::Agaric => (1.7, 1.0),
        Form::Bolete => (lerp(1.5, 1.05, one.age), 1.12),
        Form::Funnel => (0.62, 0.78),
        Form::Parasol => (1.6, 1.0),
        _ => (1.1, 1.0),
    };
    let neck = if k.form == Form::Funnel { 1.25 } else { 0.86 };
    let meets = under * half;
    let end = (high + meets).max(0.3 * high);
    let t_end = (end - foot[1]) / (high - foot[1]);
    let stem = Part { is: 0.0, how: f64::from(k.stem as u8), colour: k.foot, mat: its };
    // (A cep's stout stem and cap the rounder.)
    let (sides, round) = if k.form == Form::Bolete { (16, 12) } else { (14, 6) };
    let bulged = if matches!(k.form, Form::Agaric | Form::Parasol) { 0.22 } else { 0.5 };
    turned(m, &[(along(0.0), r * at_foot, 0.0), (along(bulged * t_end), r * middle, bulged), (along(t_end), r * neck, 1.0)], if mid { 4 } else { round }, stem);
    // (An ink cap blackens from its rim as it ages: its colour its age's.)
    let old = if k.form == Form::InkCap { ((one.age - 0.55) / 0.45).clamp(0.0, 1.0) } else { 0.0 };
    let colour: V3 = core::array::from_fn(|c| lerp(k.colour[c], [0.2, 0.17, 0.17][c], 0.55 * old));
    let cap_at = |out: f64, y: f64| -> (V3, f64) {
        let tip = mul([one.lean[0], 0.0, one.lean[1]], 2.0 * y * half / high.max(1e-3));
        (add([top[0], high + y * half, top[2]], tip), (out * half).max(0.0))
    };
    let sides = if mid { 6 } else { sides };
    let gills = Part { is: 2.0, how: f64::from(k.under as u8), colour: k.gills, mat: its };
    let (rim, rim_out) = cap_at(lines[0][0], lines[0][1]);
    let hub = along(t_end);
    turned(m, &[(hub, r * neck, 0.0), (rim, rim_out, 1.0)], sides, gills);
    let part = Part { is: 1.0, how: f64::from(k.top as u8), colour, mat: its };
    let mut rings = Vec::with_capacity(6);
    for i in 0..4 {
        if i > 1 && !mid {
            // (A ring more between two of its upper places, on the curve through them.)
            let p = |j: usize| if j > 3 { [-lines[2][0], lines[2][1]] } else { lines[j] };
            let on = |c: usize| (9.0 * (p(i - 1)[c] + p(i)[c]) - p(i - 2)[c] - p(i + 1)[c]) / 16.0;
            let (c, out) = cap_at(on(0), on(1));
            rings.push((c, out, (i as f64 - 0.5) / 3.0));
        }
        let (c, out) = cap_at(lines[i][0], lines[i][1]);
        rings.push((c, out, i as f64 / 3.0));
    }
    turned(m, &rings, sides, part);
}

/// A puffball: a pear on a short thick foot, all one skin.
fn puffball(m: &mut Mesh, k: &Mushroom, one: &One, (mid, its): (bool, f64)) {
    let half = 0.5 * one.cap;
    let high = k.high * one.cap;
    let c = |y: f64| [one.at[0] + one.lean[0] * y, y * high - 0.004, one.at[1] + one.lean[1] * y];
    let foot = Part { is: 0.0, how: f64::from(k.stem as u8), colour: k.foot, mat: its };
    let sides = if mid { 6 } else { 16 };
    turned(m, &[(c(-0.04), half * 1.1 * k.thick, 0.0), (c(0.24), half * 1.25 * k.thick, 1.0)], sides, foot);
    let skin = Part { is: 1.0, how: f64::from(k.top as u8), colour: k.colour, mat: its };
    turned(m, &[(c(0.24), half * 1.25 * k.thick, 0.0), (c(0.42), half * 0.9, 0.25), (c(0.64), half, 0.5), (c(0.87), half * 0.72, 0.78), (c(1.0), 0.0, 1.0)], sides, skin);
}
