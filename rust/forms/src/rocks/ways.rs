//! A kind's stones as the way they came shaped them (docs/plant-maker-plan/06, "How it came where it lies"): one stone, a heap of a few, or the bedrock
//! standing in place; their pieces cut as its rock breaks (`breaks.rs`), laid as they came to rest, so much of them under their ground.
use core::f64::consts::PI;

use base::stream::Stream;
use base::sums::{cos, sin};

use super::breaks::{Cut, Piece, Solid, bedded, between, block, column, laid, lump, moved, moved_piece, sign, splinter, turned, turned_piece, whole};
use super::families::{Breaks, Family};
use super::kinds::{SHOWN, Stone, Way};
use super::solid::{Side, solid};
use super::{SUNK, V3, spun, unit};

const UP: V3 = [0.0, 1.0, 0.0];
const ALONG: V3 = [0.0, 0.0, 1.0];
const ROUND: f64 = 2.0 * PI;

/// A form's pieces, and how it lies: how much of its height is under its ground, how far it is dipped (radians, its upper end towards its x).
pub struct Laid {
    pub pieces: Vec<Piece>,
    pub buried: f64,
    pub dip: f64,
}

/// A kind's form, the `nth`: its longest some metre long, its ground at y 0.
pub fn laid_out(k: &Stone, nth: usize, r: &mut Stream) -> Laid {
    // (Each of its forms to a depth of its own, the first the deepest: chance alone could leave a kind with none that is well down.)
    let buried = k.buried[1] - (k.buried[1] - k.buried[0]) * (nth as f64 + r.share()) / k.forms.max(nth + 1) as f64;
    match k.way {
        Way::InPlace => Laid { pieces: outcrop(k, r), buried, dip: 0.0 },
        Way::Tower => Laid { pieces: tower(k, nth, r), buried, dip: 0.0 },
        Way::Blade => Laid { pieces: blades(k, r), buried, dip: 0.0 },
        Way::Arch => Laid { pieces: super::arches::arched(k, nth, r), buried, dip: 0.0 },
        Way::Shelter => Laid { pieces: super::arches::hollowed(k, nth, r), buried, dip: 0.0 },
        // (Every third a heap: a few come to rest together, one model.)
        w if w.heaped(nth) => Laid { pieces: heap(k, r), buried: 0.0, dip: 0.0 },
        _ => {
            let dip = if k.dip[1] > 0.0 { between(r, k.dip[0], k.dip[1]) } else { 0.0 };
            one(k, r, dip, buried)
        }
    }
}

/// A stone's halves for its kind's axes, each form's its own by some tenth: its length, its height, its width.
fn halves(k: &Stone, r: &mut Stream) -> V3 {
    let own = |r: &mut Stream| between(r, 0.9, 1.1);
    let (w, t) = ((k.wide * own(r)).min(1.0), (k.thick * own(r)).min(0.95));
    [0.5, 0.5 * t, 0.5 * w]
}
/// One stone's solid pieces before it is laid, its middle at the middle.
fn stone(k: &Stone, r: &mut Stream, size: V3) -> Vec<Piece> {
    let cut: Cut = (k.askew, k.corners, k.chips);
    let wear = k.wear;
    match k.way {
        // (Rolled: nothing left of how it broke.)
        Way::River | Way::Shore => vec![whole(lump(r, size, 30, [0.93, 1.0]), k, wear, 1.0)],
        // (Rounded, then ground flat by the ice on two or three sides; polished by the wind on one to three, which meet in keels.)
        Way::Ice | Way::Wind => {
            let (mut sides, up) = if k.way == Way::Ice { lump(r, size, 26, [0.88, 1.0]) } else { lump(r, size, 22, [0.84, 1.0]) };
            let many = k.facets.max(1);
            let from = r.share() * ROUND;
            for i in 0..many {
                let a = from + (f64::from(i) + 0.3 * (r.share() - 0.5)) * ROUND / f64::from(many);
                let steep = between(r, 0.5, 1.1);
                let n = unit([cos(a), steep, sin(a)]);
                let reach = base::sums::length([n[0] * size[0], n[1] * size[1], n[2] * size[2]]);
                sides.push(Side { n, d: reach * between(r, 0.56, 0.74) });
            }
            vec![whole((sides, up), k, wear, 1.0)]
        }
        _ => match k.family.ranges().breaks {
            // (Lumps bubbling or knobbly; what splinters; a column's length; beds one on another where weather has not made them one.)
            Breaks::Lumps => vec![whole(lump(r, size, 24, [0.78, 1.0]), k, wear.max(2), 1.0)],
            Breaks::Splinters if wear < 5 => vec![whole(splinter(r, size), k, wear, 1.0)],
            Breaks::Columns if wear < 3 && r.share() < 0.55 => {
                let radius = 0.5 * (size[1] + size[2]);
                let stood = column(r, radius, size[0] * 0.96, [0.0; 3], k.sides);
                vec![whole(turned(stood, ALONG, PI / 2.0), k, wear, 1.0)]
            }
            Breaks::Beds | Breaks::Plates if wear < 3 && size[1] > 0.7 * k.bed => bedded(r, size, k, wear, k.bed),
            _ => vec![whole(block(r, size, cut, if wear > 0 { 1.4 } else { 1.0 }), k, wear, 1.0)],
        },
    }
}
/// How much of a stone is its end, m.
const BAND: f64 = 0.06;
/// A thin plate's: by its very edge, half of it would be under its ground.
const THIN: f64 = 0.12;
/// An end no higher over its ground than this lies on it, m.
const CLEAR: f64 = 0.03;
/// How high over the level of its middle its most raised end stands, were it to lean by `lean` that way: how low what is outermost comes, all round, and a little more; and its top.
fn stands(pieces: &[Piece], lean: f64, band: f64) -> (f64, f64) {
    let at: Vec<V3> = pieces.iter().flat_map(|p| solid(&p.sides)).flat_map(|f| f.round).collect();
    let raised = (0..16).map(|i| {
        let a = f64::from(i) * ROUND / 16.0;
        let out = |p: &V3| p[0] * cos(a) + p[2] * sin(a);
        let far = at.iter().map(out).fold(f64::NEG_INFINITY, f64::max);
        at.iter().filter(|p| out(p) > far - band).map(|p| p[1] + lean * out(p)).fold(f64::INFINITY, f64::min)
    });
    (raised.fold(f64::NEG_INFINITY, f64::max) + 0.02, at.iter().fold(f64::NEG_INFINITY, |t, p| t.max(p[1])))
}
/// One stone laid: turned about, leaning a little, dipped, its lowest so far under its ground.
/// A thin plate broken so aslant that its top reaches far out over its foot stands clear of its ground even flat: broken again, the lowest of six kept.
fn one(k: &Stone, r: &mut Stream, dip: f64, buried: f64) -> Laid {
    let mut best = tried(k, r, dip, buried);
    for _ in 0..5 {
        if best.1 < CLEAR || dip > 0.5 || k.thick >= 0.2 {
            break;
        }
        let next = tried(k, r, dip, buried);
        if next.1 < best.1 {
            best = next;
        }
    }
    best.0
}
/// One broken and laid; how high its most raised end stands over its ground.
fn tried(k: &Stone, r: &mut Stream, dip: f64, buried: f64) -> (Laid, f64) {
    let size = halves(k, r);
    let level = stone(k, r, size);
    let (way, by) = (unit([r.share() - 0.5, 0.0, r.share() - 0.5]), f64::min(0.12, 0.5 * k.thick) * (r.share() - 0.5));
    // (Turned less where, so turned, an end of it would stand clear of its ground and yet it may go no deeper: a thin plate, all of it gone.)
    let mut tilt = 1.0;
    loop {
        let laid = settled(k, size, &level, (way, by * tilt), dip * tilt, buried);
        if laid.1 < CLEAR || dip > 0.5 || tilt < 0.1 {
            return laid;
        }
        tilt *= 0.5;
    }
}
/// Its pieces so turned about `way` and dipped, down in its ground; how high its most raised end then stands over it.
fn settled(k: &Stone, size: V3, level: &[Piece], (way, by): (V3, f64), dip: f64, buried: f64) -> (Laid, f64) {
    let pieces: Vec<Piece> = level.iter().map(|p| turned_piece(turned_piece(p.clone(), way, by), ALONG, dip)).collect();
    // (How high its middle stands so dipped: an ellipsoid's.)
    let high = base::sums::length([size[0] * sin(dip), size[1] * cos(dip)]);
    // (A broken block is no ellipsoid: leaning, its raised end stood clear of its ground. As deep as that end needs, but for what is stood on end; a thin
    // plate half out at the least; and its top over its ground, always.)
    let whole = matches!(k.way, Way::River | Way::Shore | Way::Ice | Way::Wind);
    let (raised, top) = stands(&pieces, k.lean, if k.thick < 0.2 { THIN } else { BAND });
    let up = high * (1.0 - 2.0 * buried);
    let up = if whole || dip > 0.5 { up } else { up.min((-raised).max(-0.8 * size[1] * cos(dip))) };
    let up = up.max(SHOWN - top);
    // (A thin plate by its very edge: tipped, half of it is under its ground, and what is left of it is a stone twice as big, its edge undercut.)
    let raised = if k.thick < 0.2 { stands(&pieces, k.lean, 0.5 * THIN).0 } else { raised };
    let pieces = pieces.into_iter().map(|p| moved_piece(p, [0.0, up, 0.0])).collect();
    // (`stands` tells it a little more than it is. One worn round lies as it did.)
    (Laid { pieces, buried: 0.5 * (1.0 - up / high), dip }, if whole { 0.0 } else { raised - 0.02 + up })
}
/// A few come to rest together: the biggest, then others against it, each some way down in the ground.
fn heap(k: &Stone, r: &mut Stream) -> Vec<Piece> {
    // (Of broken ice more of them, none much the biggest.)
    let ice = k.way == Way::Block && k.family == Family::Ice;
    let many = if ice { 5 } else { 3 } + (r.share() * 3.0).floor() as usize;
    let from = r.share() * ROUND;
    let mut out = Vec::new();
    for i in 0..many {
        let part = if i == 0 { if ice { 0.5 } else { 0.62 } } else { between(r, if ice { 0.2 } else { 0.26 }, 0.44) };
        let size = halves(k, r).map(|v| v * part);
        let a = from + i as f64 * ROUND / (many - 1).max(1) as f64 + 0.5 * (r.share() - 0.5);
        let out_by = if i == 0 { 0.0 } else { 0.31 + 0.36 * part };
        let (lean, about) = (if i == 0 { 0.24 } else { 0.5 }, r.share() * ROUND);
        let (way, by) = (unit([r.share() - 0.5, 0.0, r.share() - 0.5]), lean * (r.share() - 0.5));
        let own: Vec<Piece> = stone(k, r, size).into_iter().map(|p| moved_piece(turned_piece(turned_piece(p, UP, about), way, by), [cos(a) * out_by, 0.0, sin(a) * out_by])).collect();
        // (As deep as its raised end needs, the whole heap leaning too: as `one`.)
        let (raised, top) = stands(&own, k.lean, if k.thick < 0.2 { THIN } else { BAND });
        let up = (size[1] * between(r, 0.3, 0.68)).min(-raised).max(0.06 - top);
        for p in own {
            let rim = (p.rim * (0.5 + part)).min(p.rim);
            let tone = p.tone * if i == 0 { 1.0 } else { 0.97 };
            let p = moved_piece(p, [0.0, up, 0.0]);
            out.push(Piece { rim, tone, ..p });
        }
    }
    out
}

/// How a slab of ice stands (docs/rust-plan/20, part 15, I5): its foot's middle; half its foot, along its own two ways; how high; how far it is turned, radians;
/// how far it leans, along x and z, a slope.
struct Slab {
    at: [f64; 2],
    half: [f64; 2],
    high: f64,
    about: f64,
    lean: [f64; 2],
}
/// One: a single mass, or one in three of two, the upper set far down into the lower, a hand's breadth narrower, so that a ledge runs round it and no gap; its top broken off
/// aslant. (The owner, 2026-12-25, of the first ones, seven sides leaning in to a point: "Improve them first". They were crystals: thin, sharp, all alike; then, in beds laid
/// one on another, boulders balanced on boulders.)
fn slab(r: &mut Stream, s: &Slab) -> Vec<Solid> {
    let beds = 1 + usize::from(r.share() < 0.33 && s.high > 0.45);
    let mut out = Vec::new();
    let mut low = -(SUNK + 0.14);
    for j in 0..beds {
        let last = j + 1 == beds;
        let top = if last { s.high } else { s.high * between(r, 0.42, 0.7) };
        let narrower = 1.0 - j as f64 * between(r, 0.08, 0.2);
        let size = [s.half[0] * narrower, 0.5 * (top - low), s.half[1] * narrower];
        let (mut sides, up) = block(r, size, (0.05, u32::from(last), 1), 0.6);
        if last {
            let (a, steep) = (r.share() * ROUND, between(r, 0.8, 2.6));
            let n = unit([cos(a), steep, sin(a)]);
            sides.push(Side { n, d: n[1] * size[1] * between(r, 0.6, 0.96) });
        }
        let by = if j == 0 { 0.0 } else { 0.13 * s.half[0].min(s.half[1]) };
        let own = turned((sides, up), UP, s.about + if j == 0 { 0.0 } else { 0.07 * (r.share() - 0.5) });
        let mid = 0.5 * (low + top);
        out.push(moved(own, [s.at[0] + by * (r.share() - 0.5) + s.lean[0] * mid, mid, s.at[1] + by * (r.share() - 0.5) + s.lean[1] * mid]));
        low = top - 0.45 * (top - low);
    }
    out
}
/// From where to where solids reach, along x, y and z: what is drawn of them, their foot in the ground too.
fn reach(all: &[Solid]) -> [[f64; 2]; 3] {
    let mut held = [[f64::INFINITY, f64::NEG_INFINITY]; 3];
    for (sides, _) in all {
        let over: Vec<Side> = sides.iter().copied().chain([Side { n: [0.0, -1.0, 0.0], d: SUNK + 0.12 }]).collect();
        for p in solid(&over).iter().flat_map(|f| &f.round) {
            held = core::array::from_fn(|k| [held[k][0].min(p[k]), held[k][1].max(p[k])]);
        }
    }
    held
}
/// Whether what reaches so far stands about as tall over its ground as it is wide, or taller.
fn tall([x, y, z]: [[f64; 2]; 3]) -> bool {
    y[1] > 0.95 * (x[1] - x[0]).max(z[1] - z[0])
}
/// A tower: what stands of a field of ice that broke, broad: two or three slabs of it side by side, no two as high, one alone on every third of its forms; what split
/// from it beside it, lower, as near it as the whole must have it to stay tall, or not at all.
fn tower(k: &Stone, nth: usize, r: &mut Stream) -> Vec<Piece> {
    let (keen, about) = (nth % 3 == 1, r.share() * ROUND);
    let many = if keen { 1 + usize::from(r.share() < 0.4) } else { 2 + usize::from(r.share() < 0.55) };
    let mut long = if keen { between(r, 0.21, 0.28) } else { between(r, 0.36, 0.46) };
    let draws = r.clone();
    let mut out: Vec<Solid> = loop {
        *r = draws.clone();
        let tallest = (r.share() * many as f64).floor() as usize;
        let wide: Vec<f64> = (0..many).map(|_| between(r, 0.6, 1.4)).collect();
        let sum: f64 = wide.iter().sum();
        let mut from = -long;
        let mut made = Vec::new();
        for (i, w) in wide.iter().enumerate() {
            let half = long * w / sum;
            let at = spun([from + half, 0.0, 0.16 * long * (r.share() - 0.5)], UP, about);
            from += 2.0 * half;
            let high = if i == tallest { 1.0 } else { between(r, 0.42, 0.9) };
            let deep = long * if keen { between(r, 0.6, 0.95) } else { between(r, 0.5, 0.85) };
            let its = Slab { at: [at[0], at[2]], half: [1.08 * half, deep], high, about: about + 0.12 * (r.share() - 0.5), lean: [between(r, -0.05, 0.05), between(r, -0.05, 0.05)] };
            made.extend(slab(r, &its));
        }
        if long < 0.2 || tall(reach(&made)) {
            break made;
        }
        // (The same again, slimmer.)
        long *= 0.92;
    };
    let mut held = reach(&out);
    let from = r.share() * ROUND;
    for i in 0..1 + (r.share() * 2.6).floor() as usize {
        let a = from + (i as f64 + 0.4 * (r.share() - 0.5)) * 0.4 * ROUND;
        let high = between(r, 0.12, 0.42);
        let lean = between(r, -0.3, 0.3);
        let its = Slab { at: [cos(a) * long, sin(a) * long], half: [0.3 * high + 0.05, 0.2 * high + 0.05], high, about: r.share() * ROUND, lean: [lean * cos(a), lean * sin(a)] };
        let beside = slab(r, &its);
        let its = reach(&beside);
        for step in 0..5 {
            let nearer = -0.2 * long * f64::from(step);
            let to = [cos(a) * nearer, 0.0, sin(a) * nearer];
            let both = core::array::from_fn(|k| [held[k][0].min(its[k][0] + to[k]), held[k][1].max(its[k][1] + to[k])]);
            if tall(both) {
                held = both;
                out.extend(beside.into_iter().map(|s| moved(s, to)));
                break;
            }
        }
    }
    out.into_iter().map(|s| whole(s, k, 0, between(r, 0.96, 1.04))).collect()
}
/// Blades: two to four thin slabs side by side, all leaning one way, as the sun cut them; the closer together the row must be to stand tall.
fn blades(k: &Stone, r: &mut Stream) -> Vec<Piece> {
    let (many, lean) = (2 + (r.share() * 3.0).floor() as usize, between(r, 0.05, 0.26));
    let tallest = (r.share() * many as f64).floor() as usize;
    let (draws, mut apart) = (r.clone(), 0.2);
    loop {
        *r = draws.clone();
        let mut row = Vec::new();
        for i in 0..many {
            // (Its broad sides to the sun, all alike within a few degrees.)
            let high = if i == tallest { 1.0 } else { between(r, 0.34, 0.88) };
            let half = [between(r, 0.19, 0.29) * (0.45 + 0.55 * high), between(r, 0.055, 0.1)];
            let at = [between(r, -0.1, 0.1), apart * (i as f64 - 0.5 * (many - 1) as f64) + between(r, -0.03, 0.03)];
            let its = Slab { at, half, high, about: between(r, -0.12, 0.12), lean: [between(r, -0.04, 0.04), lean] };
            row.extend(slab(r, &its));
        }
        if apart < 0.1 || tall(reach(&row)) {
            return row.into_iter().map(|s| whole(s, k, 0, between(r, 0.96, 1.04))).collect();
        }
        apart -= 0.02;
    }
}

/// The bedrock where it shows: granite and gneiss in heaped blocks still in their places (a tor, one to three tiers), basalt in columns of as many sides
/// as its own, sandstone in ledges, limestone in blocks with gaps between, slate on its edge, quartzite in spires, scoria and conglomerate in knolls.
fn outcrop(k: &Stone, r: &mut Stream) -> Vec<Piece> {
    let turn = r.share() * ROUND;
    let stood = |p: Piece| turned_piece(p, UP, turn);
    let cut: Cut = (k.askew * 0.4, k.corners, k.chips);
    match k.family {
        Family::Plutonic | Family::Gneiss => {
            let (lean, tiers) = (between(r, 0.02, 0.09), 1 + (r.share() * 2.6).floor() as usize);
            let mut out = Vec::new();
            let mut foot = -0.22;
            for tier in 0..tiers {
                let high = between(r, 0.15, 0.24) * if tier == 0 { 1.5 } else { 1.0 };
                let (reach, split) = (0.72 - 0.17 * tier as f64, between(r, -0.14, 0.14));
                // (Two or three abreast below, one or two on top; the gaps between them opened by weather.)
                let abreast = if tier + 1 == tiers && tiers > 1 && r.share() < 0.6 { 1 } else { 2 };
                for i in 0..abreast {
                    let (x, a) = if abreast == 1 { (split, reach * 0.52) } else if i == 0 { (split - reach * 0.51, reach * 0.48 + split * 0.4) } else { (split + reach * 0.49, reach * 0.48 - split * 0.4) };
                    let deep = between(r, 0.32, 0.42) * (1.0 - 0.12 * tier as f64);
                    let own = block(r, [a.max(0.14), high, deep], cut, 0.8);
                    let tone = between(r, 0.96, 1.05);
                    let at = [x, foot + high, between(r, -0.05, 0.05)];
                    out.push(stood(whole(turned(moved(own, at), ALONG, lean), k, k.wear.max(2), tone)));
                }
                foot += 1.94 * high;
            }
            out
        }
        Family::Volcanic => {
            let (a, lean, tall) = (r.share() * ROUND, between(r, 0.03, 0.28), between(r, 0.45, 0.9));
            [[0.0, 0.0], [1.0, 0.0], [-1.0, 0.0], [0.5, 0.87], [-0.5, 0.87], [0.5, -0.87], [-0.5, -0.87], [1.5, 0.87]]
                .into_iter()
                .take(6 + (r.share() * 3.0).floor() as usize)
                .map(|[x, z]| {
                    let long = tall * between(r, 0.35, 1.0);
                    let one = column(r, 0.172, long, [x * 0.35, -0.05, z * 0.35], k.sides);
                    let tone = between(r, 0.94, 1.05);
                    stood(whole(turned(one, [cos(a), 0.0, sin(a)], lean), k, k.wear.min(1), tone))
                })
                .collect()
        }
        Family::Foliated => {
            let (lean, many) = (between(r, 0.2, 0.55), 7 + (r.share() * 3.0).floor() as i32);
            (0..many)
                .map(|i| {
                    let from = f64::from(i) - 0.5 * f64::from(many - 1);
                    let x = from * 0.115 + (r.share() - 0.5) * 0.02;
                    let size = [0.055 + 0.015 * r.share(), between(r, 0.3, 0.7) * (1.0 - 0.05 * from.abs()), between(r, 0.26, 0.44)];
                    let (sides, _) = block(r, size, (0.05, k.corners, 2), 1.5);
                    let plate: Solid = (sides, [1.0, 0.0, 0.0]);
                    let aside = (r.share() - 0.5) * 0.1;
                    let tone = between(r, 0.9, 1.08);
                    stood(whole(moved(turned(plate, ALONG, lean), [x, 0.02, aside]), k, 0, tone))
                })
                .collect()
        }
        Family::Quartzite => [[0.0, 0.0, 0.62, 0.22], [0.26, 0.12, 0.42, 0.18], [-0.26, 0.08, 0.48, 0.2], [0.06, -0.26, 0.34, 0.2], [-0.2, -0.22, 0.24, 0.16]]
            .into_iter()
            .take(3 + (r.share() * 3.0).floor() as usize)
            .map(|[x, z, tall, radius]| {
                let high = tall * between(r, 0.7, 1.1);
                let spire = splinter(r, [radius, high, radius]);
                let by = between(r, 0.1, 0.45);
                let tone = between(r, 0.94, 1.06);
                stood(whole(moved(turned(spire, unit([z + 0.01, 0.0, -x]), by), [x, 0.02, z]), k, 0, tone))
            })
            .collect(),
        Family::Carbonate => [[-0.36, -0.2, 0.3, 0.2], [0.3, -0.26, 0.32, 0.24], [-0.3, 0.3, 0.34, 0.22], [0.36, 0.26, 0.26, 0.2]]
            .into_iter()
            .map(|[x, z, a, b]| {
                let size = [a * between(r, 0.85, 1.05), between(r, 0.14, 0.34), b];
                let own = block(r, size, cut, 0.9);
                let about = (r.share() - 0.5) * 0.25;
                let tone = between(r, 0.95, 1.05);
                stood(whole(moved(turned(own, UP, about), [x, 0.03, z]), k, k.wear.max(2), tone))
            })
            .collect(),
        Family::Clastic => {
            // Ledges, each bed set back from the one under it or jutting over it; from a third to over half of them under: higher, they lay on their grass
            // like a stack of cushions.
            let lean = between(r, 0.03, 0.2);
            let size = [0.62, between(r, 0.26, 0.42), 0.46];
            let up = size[1] * between(r, -0.2, 0.3);
            bedded(r, size, k, k.wear.min(2), k.bed).into_iter().map(|p| stood(moved_piece(turned_piece(p, ALONG, lean), [0.0, up, 0.0]))).collect()
        }
        // (Ice breaks through in lumps too, wherever a kind of it is asked for in place.)
        Family::Pyroclastic | Family::Conglomerate | Family::Ice => (0..3)
            .map(|i| {
                let part = 1.0 - 0.28 * f64::from(i);
                let own = lump(r, [0.42 * part, 0.34 * part, 0.36 * part], 24, [0.78, 1.0]);
                let at = [0.42 * f64::from(i - 1) * if i == 0 { 0.4 } else { 1.0 }, 0.04 * part, 0.16 * sign(r)];
                stood(whole(laid(r, own, 0.3, at), k, k.wear.max(2), 1.0))
            })
            .collect(),
    }
}
