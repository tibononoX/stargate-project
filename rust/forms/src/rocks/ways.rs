//! A kind's stones as the way they came shaped them (docs/plant-maker-plan/06, "How it came where it lies"): one stone, a heap of a few, or the bedrock
//! standing in place; their pieces cut as its rock breaks (`breaks.rs`), laid as they came to rest, so much of them under their ground.
use core::f64::consts::PI;

use base::stream::Stream;
use base::sums::{cos, sin};

use super::breaks::{Cut, Piece, Solid, bedded, between, block, column, laid, lump, moved, moved_piece, sign, splinter, turned, turned_piece, whole};
use super::families::{Breaks, Family};
use super::kinds::{SHOWN, Stone, Way};
use super::solid::{Side, solid};
use super::{SUNK, V3, unit};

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
        // (Every third a heap: a few come to rest together, one model.)
        w if w.heaps() && nth % 3 == 2 => Laid { pieces: heap(k, r), buried: 0.0, dip: 0.0 },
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
const BAND: f64 = 0.12;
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
    let (raised, top) = stands(&pieces, k.lean, BAND);
    let up = high * (1.0 - 2.0 * buried);
    let up = if whole || dip > 0.5 { up } else { up.min((-raised).max(-0.8 * size[1] * cos(dip))) };
    let up = up.max(SHOWN - top);
    // (A thin plate by its very edge: tipped, half of it is under its ground, and what is left of it is a stone twice as big, its edge undercut.)
    let raised = if k.thick < 0.2 { stands(&pieces, k.lean, 0.5 * BAND).0 } else { raised };
    let pieces = pieces.into_iter().map(|p| moved_piece(p, [0.0, up, 0.0])).collect();
    // (`stands` tells it a little more than it is. One worn round lies as it did.)
    (Laid { pieces, buried: 0.5 * (1.0 - up / high), dip }, if whole { 0.0 } else { raised - 0.02 + up })
}
/// A few come to rest together: the biggest, then others against it, each some way down in the ground.
fn heap(k: &Stone, r: &mut Stream) -> Vec<Piece> {
    let many = 3 + (r.share() * 3.0).floor() as usize;
    let from = r.share() * ROUND;
    let mut out = Vec::new();
    for i in 0..many {
        let part = if i == 0 { 0.62 } else { between(r, 0.26, 0.44) };
        let size = halves(k, r).map(|v| v * part);
        let a = from + i as f64 * ROUND / (many - 1).max(1) as f64 + 0.5 * (r.share() - 0.5);
        let out_by = if i == 0 { 0.0 } else { 0.31 + 0.36 * part };
        let (lean, about) = (if i == 0 { 0.24 } else { 0.5 }, r.share() * ROUND);
        let (way, by) = (unit([r.share() - 0.5, 0.0, r.share() - 0.5]), lean * (r.share() - 0.5));
        let own: Vec<Piece> = stone(k, r, size).into_iter().map(|p| moved_piece(turned_piece(turned_piece(p, UP, about), way, by), [cos(a) * out_by, 0.0, sin(a) * out_by])).collect();
        // (As deep as its raised end needs, the whole heap leaning too: as `one`.)
        let (raised, top) = stands(&own, k.lean, BAND);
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

/// How one spire stands: how high, how wide at its foot; how many times narrower one way than the other; which way that is, radians; how far it leans,
/// along x and z, a slope.
struct Spire {
    high: f64,
    wide: f64,
    thin: f64,
    about: f64,
    lean: [f64; 2],
}
/// A spire of ice (docs/rust-plan/20, part 15, I5), its foot's middle at `at`: seven flat broken sides that lean in, most hardly, one or two much; its top
/// broken off aslant, twice.
fn spire(r: &mut Stream, s: &Spire, at: [f64; 2]) -> Solid {
    // (A side that faces by `a` in its own measure, where it is as wide each way: `out` from its middle there, leaning in by `up`; narrowed, turned, leant.)
    let side = |a: f64, up: f64, out: f64| {
        let (u, v) = (cos(a), s.thin * sin(a));
        let (x, z) = (u * cos(s.about) - v * sin(s.about), u * sin(s.about) + v * cos(s.about));
        let raw = [x, up - s.lean[0] * x - s.lean[1] * z, z];
        let k = 1.0 / base::sums::length(raw);
        Side { n: raw.map(|v| v * k), d: (out + x * at[0] + z * at[1]) * k }
    };
    let (keen, from) = (s.thin > 2.0, r.share() * ROUND);
    let steep = if keen { 1.1 } else { between(r, 0.5, 0.85) };
    let mut sides = Vec::new();
    for i in 0..7 {
        let a = from + (f64::from(i) + 0.8 * (r.share() - 0.5)) * ROUND / 7.0;
        let own = r.share();
        let up = s.wide / s.high * (0.05 + (steep - 0.05) * own * own);
        sides.push(side(a, up, s.wide * between(r, 0.72, 1.06)));
    }
    for _ in 0..2 {
        let (a, up) = (r.share() * ROUND, if keen { 0.5 } else { between(r, 1.0, 3.0) });
        sides.push(side(a, up, up * s.high * between(r, 0.78, 0.98)));
    }
    (sides, UP)
}
/// One cracked aslant across, its upper part slid a little down along the crack: no gap opens.
fn slid(r: &mut Stream, (sides, up): Solid, s: &Spire) -> [Solid; 2] {
    let (a, by) = (r.share() * ROUND, s.wide * between(r, 0.1, 0.22));
    let n = unit([0.3 * cos(a), 1.0, 0.3 * sin(a)]);
    let d = n[1] * s.high * between(r, 0.28, 0.6);
    let (mut low, mut top) = (sides.clone(), sides);
    low.push(Side { n, d });
    top.push(Side { n: n.map(|v| -v), d: -d });
    let way = [cos(a), -0.3, sin(a)].map(|v| v * by);
    [(low, up), moved((top, up), way)]
}
/// Whether solids together stand about as tall over their ground as they are wide, or taller: what is drawn of them, their foot in the ground too.
fn tall(all: &[Solid]) -> bool {
    let mut held = [[f64::INFINITY, f64::NEG_INFINITY]; 3];
    for (sides, _) in all {
        let over: Vec<Side> = sides.iter().copied().chain([Side { n: [0.0, -1.0, 0.0], d: SUNK + 0.12 }]).collect();
        for p in solid(&over).iter().flat_map(|f| &f.round) {
            held = core::array::from_fn(|k| [held[k][0].min(p[k]), held[k][1].max(p[k])]);
        }
    }
    let [x, y, z] = held;
    y[1] > 0.95 * (x[1] - x[0]).max(z[1] - z[0])
}
/// A tower: one spire, on most of its forms cracked across and slid, thin on some; what split from it beside it, lower, leaning on it or away, as near it as the whole
/// must have it to stay tall, or not at all.
fn tower(k: &Stone, nth: usize, r: &mut Stream) -> Vec<Piece> {
    let mut wide = between(r, 0.2, 0.36);
    let mut main = Spire { high: 1.0, wide, thin: if nth % 3 == 1 { between(r, 2.1, 2.8) } else { between(r, 1.05, 1.5) }, about: r.share() * ROUND, lean: [between(r, -0.13, 0.13), between(r, -0.13, 0.13)] };
    let draws = r.clone();
    let mut out: Vec<Solid> = loop {
        let whole_ = spire(r, &main, [0.0; 2]);
        let made: Vec<Solid> = if nth % 4 != 3 { slid(r, whole_, &main).into() } else { vec![whole_] };
        if wide < 0.15 || tall(&made) {
            break made;
        }
        // (The same again, slimmer.)
        (wide, *r) = (0.9 * wide, draws.clone());
        main.wide = wide;
    };
    let (from, many) = (r.share() * ROUND, 1 + (r.share() * 2.6).floor() as usize);
    for i in 0..many {
        let a = from + (i as f64 + 0.4 * (r.share() - 0.5)) * ROUND / many.max(2) as f64;
        let high = between(r, 0.18, 0.56);
        let lean = -between(r, -0.3, 0.34);
        let one = Spire { high, wide: 0.3 * high + 0.03, thin: between(r, 1.0, 1.9), about: r.share() * ROUND, lean: [lean * cos(a), lean * sin(a)] };
        let beside = spire(r, &one, [cos(a) * wide, sin(a) * wide]);
        for step in 0..4 {
            let nearer = -0.22 * wide * f64::from(step);
            out.push(moved((beside.0.clone(), beside.1), [cos(a) * nearer, 0.0, sin(a) * nearer]));
            if tall(&out) {
                break;
            }
            out.pop();
        }
    }
    out.into_iter().map(|s| whole(s, k, 0, between(r, 0.96, 1.04))).collect()
}
/// Blades: three to five thin ones side by side, all leaning one way, as the sun cut them; the closer together the row must be to stand tall.
fn blades(k: &Stone, r: &mut Stream) -> Vec<Piece> {
    let (many, lean) = (3 + (r.share() * 3.0).floor() as usize, between(r, 0.1, 0.34));
    let tallest = (r.share() * many as f64).floor() as usize;
    let (draws, mut apart) = (r.clone(), 0.17);
    loop {
        let row: Vec<Solid> = (0..many).map(|i| blade(r, (i, many), i == tallest, lean, apart)).collect();
        if apart < 0.09 || tall(&row) {
            return row.into_iter().map(|s| whole(s, k, 0, between(r, 0.96, 1.04))).collect();
        }
        (apart, *r) = (apart - 0.02, draws.clone());
    }
}
/// One blade of a row, the `i`th of so many.
fn blade(r: &mut Stream, (i, many): (usize, usize), tallest: bool, lean: f64, apart: f64) -> Solid {
    let high = if tallest { 1.0 } else { between(r, 0.3, 0.85) };
    // (Its broad sides to the sun, all alike within a few degrees.)
    let one = Spire { high, wide: between(r, 0.2, 0.3) * (0.3 + 0.7 * high), thin: between(r, 2.8, 4.2), about: between(r, -0.12, 0.12), lean: [between(r, -0.05, 0.05), lean] };
    let at = [between(r, -0.12, 0.12), apart * (i as f64 - 0.5 * (many - 1) as f64) + between(r, -0.03, 0.03)];
    spire(r, &one, at)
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
