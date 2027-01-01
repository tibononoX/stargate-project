//! The whole uniform on somebody, sheet by sheet: the sewn pieces light, what is laid on them, what is carried.
use crate::body::Body;
use crate::flat::Side;
use crate::jacket;
use crate::measured::Measured;
use crate::pouch::outs;
use crate::sewn::{Pattern, Sampled, Sewn};
use crate::sheet::{Fine, Shape, Sheet, Stuff, Tells, Told, from_edge};
use crate::stitched::{Sewing, Stitched, over, stitch};
use crate::v::{P, Q, add_k, scale, soft};

/// Olive as the show's is, and where it is worn; its ribs, lighter.
pub const OLIVE: [P; 2] = [[0.222, 0.246, 0.176], [0.335, 0.354, 0.268]];
const RIBS: [P; 2] = [[0.288, 0.296, 0.19], [0.39, 0.392, 0.272]];
const VELCRO: [P; 2] = [[0.262, 0.268, 0.142], [0.36, 0.362, 0.21]];
const BLACK: [P; 2] = [[0.05, 0.05, 0.055], [0.62, 0.63, 0.64]];

/// A sewn garment light: its places evened from the fine one's, and which way out they look.
pub struct Light {
    pub sewn: Sewn,
    pub out: Vec<P>,
}
/// Its triangles, by the garment's own numbers.
pub fn triangles(s: &Sewn) -> Vec<[u32; 3]> {
    s.panels.iter().flat_map(|p| p.flat.triangles.iter().map(|t| t.map(|i| p.of[i as usize]))).collect()
}
impl Light {
    pub fn of(pattern: &Pattern, fine: &Fine, each: f32, held: &dyn Fn(&str) -> Vec<Q>) -> Light {
        let mut sewn = Sewn::of(pattern, each, Some(fine.sewn), held);
        let mut sums = vec![([0.0f32; 3], 0.0f32); sewn.at.len()];
        for (k, p) in sewn.panels.iter().enumerate() {
            for (q, i) in p.flat.at.iter().zip(&p.of) {
                let (at, _) = fine.even(k, *q, each * 0.45);
                let s = &mut sums[*i as usize];
                *s = (add_k(s.0, at, 1.0), s.1 + 1.0);
            }
        }
        sewn.at = sums.into_iter().map(|(p, n)| scale(p, 1.0 / n)).collect();
        let out = crate::drape::outs(&sewn.at, &triangles(&sewn));
        Light { sewn, out }
    }
}
/// How a garment's sides are sewn, by the piece and the side.
type Sews = fn(&str, &str) -> Option<Sewing>;
/// What is laid on a garment: on which piece, its shape, of what, what is told on it besides its height.
pub struct Laid<'a> {
    pub panel: &'static str,
    pub shape: Shape,
    pub stuff: Stuff,
    pub colours: [P; 2],
    pub tells: Tells<'a>,
    /// Whether it goes over the piece's outer seam onto the back.
    pub crosses: bool,
}
/// Which of the jacket's sheets are laid on its fronts: after its nine pieces.
pub const ON_FRONTS: std::ops::Range<usize> = 9..16;
/// A line that ends a front: past it, so far aside, the back goes on.
struct Over {
    side: f32,
    front: Vec<Q>,
    back: Vec<Q>,
    panel: usize,
}
impl Over {
    fn of(pattern: &Pattern, front: usize) -> Over {
        let left = pattern.pieces[front].name.ends_with("left");
        let panel = pattern.piece(if left { "back left" } else { "back right" });
        let line = |k: usize| pattern.pieces[k].sides.iter().find(|s| s.name == "out").expect("an outer seam").line.clone();
        Over { side: if left { 1.0 } else { -1.0 }, front: line(front), back: line(panel), panel }
    }
    fn aside(line: &[Q], y: f32) -> f32 {
        let at = line.windows(2).find(|w| (w[0][1] - y) * (w[1][1] - y) <= 0.0).unwrap_or(&line[..2]);
        crate::v::lerp(at[0][0], at[1][0], ((y - at[0][1]) / (at[1][1] - at[0][1])).clamp(0.0, 1.0)).abs()
    }
    fn to(&self, k: usize, q: Q) -> (usize, Q) {
        let past = q[0] * self.side - Over::aside(&self.front, q[1]);
        if past <= 0.0 { (k, q) } else { (self.panel, [-self.side * (Over::aside(&self.back, q[1]) - past), q[1]]) }
    }
}
/// A garment's sheets: its pieces, then what is laid on them. `hidden`: where another garment covers it for good.
#[allow(clippy::too_many_arguments)]
pub fn sheets<'a>(of: &'static str, pattern: &Pattern, fine: &'a Fine<'a>, light: &'a Light, sews: Sews, stuff: impl Fn(&str) -> (Stuff, [P; 2]), laid: Vec<Laid<'a>>, seed: u32) -> Vec<Sheet<'a>> {
    let mut out = Vec::new();
    for (k, p) in light.sewn.panels.iter().enumerate() {
        let sides: &[Side] = &pattern.pieces[k].sides;
        let stitched = Stitched::of(sides, |s| sews(p.name, s), seed + k as u32);
        let over_it: Vec<Vec<Q>> = laid.iter().filter(|l| l.panel == p.name && !l.crosses).map(|l| l.shape.line.clone()).collect();
        // (What lies wholly under something laid on it is not drawn.)
        let under = |q: Q| over_it.iter().any(|l| from_edge(l, q) < -0.007);
        let triangles = p.flat.triangles.iter().filter(|t| !t.iter().all(|i| under(p.flat.at[*i as usize]))).copied().collect();
        let (stuff, colours) = stuff(p.name);
        let tells: Tells = Box::new(move |q| {
            let mut to = stitched.at(q);
            for l in &over_it {
                let d = from_edge(l, q);
                to.open *= 1.0 - 0.5 * (-d.max(0.0) / 0.004).exp();
            }
            to
        });
        let flat = crate::flat::Flat { at: p.flat.at.clone(), sides: p.flat.sides.clone(), triangles };
        let (at, ways) = (p.of.iter().map(|i| light.sewn.at[*i as usize]).collect(), p.of.iter().map(|i| light.out[*i as usize]).collect());
        out.push(Sheet { of, stuff, colours, flat, at, out: ways, on: Box::new(move |q| fine.at(k, q)), tells, stiff: None });
    }
    for l in laid {
        let k = light.sewn.panels.iter().position(|p| p.name == l.panel).expect("a piece to lay it on");
        let over = l.crosses.then(|| Over::of(pattern, k));
        let found: Vec<Sampled> = light.sewn.panels.iter().map(|p| Sampled::of(&p.flat)).collect();
        let on = |q: Q| {
            let (k, q) = over.as_ref().map_or((k, q), |o| o.to(k, q));
            let p = &light.sewn.panels[k];
            let Some((t, by)) = found[k].find(q) else { return ([0.0; 3], [0.0, 1.0, 0.0]) };
            let mix = |list: &[P]| (0..3).fold([0.0; 3], |s, j| add_k(s, list[p.of[t[j] as usize] as usize], by[j]));
            (mix(&light.sewn.at), crate::v::unit(mix(&light.out)))
        };
        let flat = l.shape.filled(0.017);
        let at: Vec<P> = flat.at.iter().map(|q| { let (p, n) = on(*q); add_k(p, n, l.shape.high(*q)) }).collect();
        let ways = outs(&flat, &at);
        let (shape, tells) = (l.shape, l.tells);
        let tells: Tells = Box::new(move |q| { let t = tells(q); Told { high: t.high + shape.high(q), ..t } });
        out.push(Sheet { of, stuff: l.stuff, colours: l.colours, flat, at, out: ways, on: Box::new(move |q| { let (k, q) = over.as_ref().map_or((k, q), |o| o.to(k, q)); fine.at(k, q) }), tells, stiff: None });
    }
    out
}
/// A pocket or a flap of cloth: stitched in from its edge, its edge worn.
fn patch<'a>(line: Vec<Q>, seed: u32, twice: bool) -> Tells<'a> {
    let sides: Vec<Side> = (0..line.len()).map(|i| Side { name: "", line: vec![line[i], line[(i + 1) % line.len()]] }).collect();
    let cloth = Stitched::of(&sides, |_| None, seed);
    Box::new(move |q| {
        let mut to = cloth.at(q);
        let d = -from_edge(&line, q);
        for a in if twice { &[0.0025, 0.0085][..] } else { &[0.003][..] } {
            let (deep, thread) = stitch(d - a, q[0] + q[1]);
            to.high -= deep;
            to.tone += 0.15 * thread;
        }
        to.high += 0.0014 * (-d.max(0.0) / 0.012).exp() * (over([q[0] / 0.01, q[1] / 0.01], seed) - 0.5);
        to.tone += 0.35 * soft(0.0025, 0.0, d);
        to
    })
}
fn oblong([x, y]: Q, w: f32, h: f32, r: f32) -> Vec<Q> {
    let mut line = Vec::new();
    for (k, (cx, cy)) in [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)].into_iter().enumerate() {
        for i in 0..=3 {
            let a = (k as f32 - 1.0 + i as f32 / 3.0) * std::f32::consts::FRAC_PI_2;
            line.push([x + cx * (w * 0.5 - r) + r * a.cos(), y + cy * (h * 0.5 - r) + r * a.sin()]);
        }
    }
    line
}
/// A flap: its upper side level, its lower one to a point.
fn flap([x, top]: Q, w: f32, h: f32, point: f32) -> Vec<Q> {
    vec![[x - w * 0.5, top], [x - w * 0.5, top - h], [x, top - h - point], [x + w * 0.5, top - h], [x + w * 0.5, top]]
}
fn cloth<'a>(panel: &'static str, line: Vec<Q>, thick: f32, full: f32, seed: u32) -> Laid<'a> {
    Laid { panel, tells: patch(line.clone(), seed, full > 0.0), shape: Shape { line, thick, rim: 0.0035, full, hangs: None }, stuff: Stuff::Cotton, colours: OLIVE, crosses: false }
}
/// A flap over a pocket that stands out so far: its shape, how thick it is, and a stud so near its lower side at each of these places.
fn flapped<'a>(all: &mut Vec<Laid<'a>>, panel: &'static str, ([x, top], [w, h, point]): (Q, P), over: f32, seed: u32, studs: &[f32], crosses: bool) {
    let mut one = cloth(panel, flap([x, top], w, h, point), 0.0045, 0.0015, seed);
    one.shape.hangs = Some([top, h, over]);
    let shape = one.shape.clone();
    all.push(Laid { crosses, ..one });
    for s in studs {
        let at = [x + s, top - h - 0.6 * point + 0.013];
        all.push(Laid { crosses, ..stud(panel, at, shape.high(at) + 0.0025) });
    }
}
fn stud<'a>(panel: &'static str, at: Q, thick: f32) -> Laid<'a> {
    let line = oblong(at, 0.013, 0.013, 0.006);
    let tells: Tells = Box::new(move |q| Told { high: -0.0008 * soft(0.0042, 0.003, (q[0] - at[0]).hypot(q[1] - at[1])), tone: 0.3, open: 1.0 });
    Laid { panel, tells, shape: Shape { line, thick, rim: 0.0016, full: 0.0, hangs: None }, stuff: Stuff::Hard, colours: [[0.2, 0.21, 0.15], [0.36, 0.37, 0.28]], crosses: false }
}
/// A round badge: black, a pale ring round it; in it, for one shoulder the Earth under the gate's sign for it, for the other a chevron and its number. Drawn by its own few shapes.
fn badge<'a>(panel: &'static str, at: Q, r: f32, earth: bool) -> Laid<'a> {
    let line: Vec<Q> = (0..28).map(|i| i as f32 / 28.0 * std::f32::consts::TAU).map(|a| [at[0] + r * a.cos(), at[1] + r * a.sin()]).collect();
    let tells: Tells = Box::new(move |q| {
        let (x, y) = ((q[0] - at[0]) / r, (q[1] - at[1]) / r);
        let d = x.hypot(y);
        let soft_ = |edge: f32, v: f32| soft(edge + 0.025, edge - 0.025, v);
        // (A leg of a sign: a line so wide.)
        let leg = |a: Q, b: Q, w: f32| soft_(w, crate::v::off_line([x, y], a, b).0);
        let ring = soft(0.03, 0.0, (d - 0.93).abs());
        let tone = if earth {
            let ball = soft_(0.44, (x).hypot(y + 0.14));
            let land = soft(0.45, 0.62, over([x * 3.1 + 7.0, y * 3.1], 12));
            let sign = leg([-0.36, -0.62], [0.0, 0.42], 0.055).max(leg([0.36, -0.62], [0.0, 0.42], 0.055));
            let o = soft(0.05, 0.015, ((x).hypot(y - 0.62) - 0.1).abs());
            let stars = (0..9).map(|k| { let a = k as f32 * 2.4 + 0.5; let s = 0.62 + 0.13 * ((k * 5 % 7) as f32 / 7.0); soft(0.035, 0.012, (x - s * a.cos()).hypot(y - s * a.sin())) }).fold(0.0, f32::max);
            let under = ball * (0.42 + 0.2 * land);
            (under * (1.0 - sign) + 0.95 * sign).max(o).max(stars * (1.0 - ball))
        } else {
            let v = |high: f32, w: f32| leg([-0.55, high + 0.5], [0.0, high - 0.42], w).max(leg([0.55, high + 0.5], [0.0, high - 0.42], w));
            let bars = [0.62f32, 0.74].iter().map(|b| soft(0.04, 0.015, (d - b).abs()) * soft(-0.05, 0.05, y)).fold(0.0, f32::max);
            let one = leg([0.0, -0.05], [0.0, 0.34], 0.06).max(leg([0.0, 0.34], [-0.09, 0.25], 0.05));
            (0.75 * v(0.02, 0.1)).max(bars * 0.6).max(one)
        };
        let tone = tone.max(0.8 * ring);
        // (Embroidered: thread beside thread, its rim thicker.)
        let threads = 0.00018 * ((q[0] + q[1] * 0.6) / 0.0019 * std::f32::consts::TAU).sin();
        Told { high: 0.0005 * tone + threads + 0.0009 * soft(0.86, 0.9, d), tone, open: 1.0 }
    });
    Laid { panel, tells, shape: Shape { line, thick: 0.0022, rim: 0.002, full: 0.0, hangs: None }, stuff: Stuff::Sewn, colours: BLACK, crosses: false }
}
/// What is laid on the jacket.
pub fn on_jacket<'a>(c: &jacket::Cut, s: f32) -> Vec<Laid<'a>> {
    let mut all = Vec::new();
    for (k, (panel, side)) in [("front left", 1.0f32), ("front right", -1.0)].into_iter().enumerate() {
        let n = 200 + 20 * k as u32;
        let (x, top) = (side * 0.142 * s, c.under + 0.05 * s);
        let foot = 0.026 * s;
        all.push(cloth(panel, oblong([x, (top - 0.012 + foot) * 0.5], 0.158 * s, top - 0.012 - foot, 0.008), 0.003, 0.005, n));
        flapped(&mut all, panel, ([x, top], [0.166 * s, 0.05 * s, 0.02 * s]), 0.0065, n + 1, &[0.0], false);
    }
    let velcro = oblong([0.145 * s, c.under + 0.084 * s], 0.118 * s, 0.036 * s, 0.002);
    all.push(Laid { panel: "front left", tells: patch(velcro.clone(), 230, false), shape: Shape { line: velcro, thick: 0.0032, rim: 0.0018, full: 0.0, hangs: None }, stuff: Stuff::Velcro, colours: VELCRO, crosses: false });
    let top = c.sleeve + c.cap;
    // (His left arm's pocket, and the badges.)
    all.push(cloth("sleeve left", oblong([0.0, top - 0.235 * s], 0.108 * s, 0.125 * s, 0.008), 0.003, 0.004, 240));
    flapped(&mut all, "sleeve left", ([0.0, top - 0.168 * s], [0.114 * s, 0.045 * s, 0.0]), 0.005, 241, &[], false);
    all.push(badge("sleeve left", [0.0, top - 0.105 * s], 0.043 * s, true));
    all.push(badge("sleeve right", [0.0, top - 0.105 * s], 0.043 * s, false));
    all
}
/// The cargo pockets: over the outer seam a pocket is of two pieces; here on the back's, set forward, as large as goes on it.
pub fn on_trousers<'a>(h: [&crate::trousers::Half; 2], s: f32) -> Vec<Laid<'a>> {
    let mut all = Vec::new();
    for (k, (front, side)) in [("front left", 1.0f32), ("front right", -1.0)].into_iter().enumerate() {
        let n = 300 + 20 * k as u32;
        let top = h[0].crotch - 0.075 * s;
        let x = side * (h[0].hip - 0.022 * s);
        all.push(Laid { crosses: true, ..cloth(front, oblong([x, top - 0.105 * s], 0.165 * s, 0.19 * s, 0.008), 0.004, 0.013, n) });
        flapped(&mut all, front, ([x, top], [0.173 * s, 0.056 * s, 0.0]), 0.0145, n + 1, &[-0.055 * s, 0.055 * s], true);
        // The knee, doubled.
        let c = side * h[0].middle();
        all.push(cloth(front, oblong([c, h[0].knee + 0.005], h[0].at_knee * 1.5, 0.24 * s, 0.006), 0.0028, 0.0, n + 5));
    }
    for (k, (back, side)) in [("back left", -1.0f32), ("back right", 1.0)].into_iter().enumerate() {
        let n = 350 + 20 * k as u32;
        let (x, top) = (side * h[1].hip * 0.52, h[1].waist - 0.075 * s);
        all.push(cloth(back, oblong([x, top - 0.075 * s], 0.13 * s, 0.14 * s, 0.01), 0.0025, 0.002, n));
        flapped(&mut all, back, ([x, top], [0.136 * s, 0.045 * s, 0.012 * s]), 0.003, n + 1, &[], false);
    }
    all
}
pub fn jacket_sews(piece: &str, side: &str) -> Option<Sewing> {
    use Sewing::{Drawn, Felled, Hem, Plain};
    match (piece, side) {
        ("back", "hem") | ("front left" | "front right", "hem") | ("sleeve left" | "sleeve right", "wrist") => Some(Drawn),
        ("back", s) if s.starts_with("shoulder") || s.starts_with("hole") => Some(Felled),
        ("back", _) => Some(Plain),
        ("front left" | "front right", "zip" | "open") => Some(Hem),
        ("front left" | "front right", _) => Some(Plain),
        ("sleeve left" | "sleeve right", "under a") => Some(Felled),
        ("sleeve left" | "sleeve right", _) => Some(Plain),
        ("collar", "top" | "end a" | "end b") => Some(Hem),
        ("collar", _) => Some(Plain),
        ("band", "bottom") | (_, "bottom") => Some(Hem),
        _ => Some(Plain),
    }
}
pub fn trouser_sews(piece: &str, side: &str) -> Option<Sewing> {
    use Sewing::{Drawn, Felled, Hem, Plain};
    match (piece, side) {
        ("front left" | "front right", "out" | "rise") | ("back left" | "back right", "in") => Some(Felled),
        ("front left" | "front right" | "back left" | "back right", "hem") => Some(Drawn),
        ("front left" | "front right" | "back left" | "back right", _) => Some(Plain),
        ("waistband", "top") => Some(Hem),
        _ => Some(Plain),
    }
}
pub fn vest_sews(_: &str, side: &str) -> Option<Sewing> {
    match side {
        s if s.starts_with("side") => Some(Sewing::Felled),
        _ => Some(Sewing::Hem),
    }
}
pub fn jacket_stuff(piece: &str) -> (Stuff, [P; 2]) {
    if ["cuff left", "cuff right"].contains(&piece) { (Stuff::Rib, RIBS) } else { (Stuff::Cotton, OLIVE) }
}
/// The collar's inner side: ribbed, lighter.
pub fn lining<'a>(fine: &'a Fine<'a>, light: &'a Light) -> Sheet<'a> {
    const OFF: f32 = 0.003;
    let k = light.sewn.panels.iter().position(|p| p.name == "collar").expect("a collar");
    let p = &light.sewn.panels[k];
    let flat = crate::flat::Flat { at: p.flat.at.clone(), sides: p.flat.sides.clone(), triangles: p.flat.triangles.iter().map(|t| [t[0], t[2], t[1]]).collect() };
    let at = p.of.iter().map(|i| add_k(light.sewn.at[*i as usize], light.out[*i as usize], -OFF)).collect();
    let out = p.of.iter().map(|i| scale(light.out[*i as usize], -1.0)).collect();
    let on = move |q: Q| { let (at, out) = fine.at(k, q); (add_k(at, out, -OFF), scale(out, -1.0)) };
    let tells: Tells = Box::new(|q| Told { high: 0.0003 * (over([q[0] / 0.01, q[1] / 0.01], 61) - 0.5), tone: 0.3, open: 1.0 });
    Sheet { of: "jacket", stuff: Stuff::Rib, colours: RIBS, flat, at, out, on: Box::new(on), tells, stiff: None }
}
/// Which front a place across from the zip is on.
fn front(s: &Sewn, x: f32) -> usize {
    let name = if x >= 0.0 { "front left" } else { "front right" };
    s.panels.iter().position(|p| p.name == name).expect("a front")
}
/// The zip: teeth on a dark tape, over the line where two fronts meet.
pub fn zip<'a>(of: &'static str, fine: &'a Fine<'a>, light: &'a Light, [low, high]: Q) -> Sheet<'a> {
    let found: Vec<Sampled> = light.sewn.panels.iter().map(|p| Sampled::of(&p.flat)).collect();
    let on = move |[x, y]: Q| fine.at(front(fine.sewn, x), [x, y]);
    let many = ((high - low) / 0.02) as usize;
    let vs: Vec<f32> = (0..=many).map(|i| crate::v::lerp(low, high, i as f32 / many as f32)).collect();
    let flat = crate::pouch::grid(&[-0.0095, -0.007, 0.0, 0.007, 0.0095], &vs);
    let lift = |x: f32| if x.abs() > 0.008 { -0.001 } else { 0.0026 };
    let at: Vec<P> = flat.at.iter().map(|q| {
        let p = front(&light.sewn, q[0]);
        let Some((t, by)) = found[p].find(*q) else { return [0.0; 3] };
        let mix = |l: &[P]| (0..3).fold([0.0; 3], |s, j| add_k(s, l[light.sewn.panels[p].of[t[j] as usize] as usize], by[j]));
        add_k(mix(&light.sewn.at), crate::v::unit(mix(&light.out)), lift(q[0]))
    }).collect();
    let out = outs(&flat, &at);
    let tells: Tells = Box::new(|[x, y]: Q| {
        let teeth = soft(0.0032, 0.0026, x.abs());
        let each = ((y / 0.0032).fract() - 0.5).abs() * 2.0;
        let (deep, thread) = stitch(x.abs() - 0.0058, y);
        Told { high: 0.0011 * teeth * soft(0.75, 0.45, each) - deep, tone: 0.15 + 0.55 * teeth * soft(0.75, 0.45, each) + 0.2 * thread, open: 1.0 - 0.4 * soft(0.0006, 0.0, (x.abs() - 0.0034).abs()) }
    });
    Sheet { of, stuff: Stuff::Hard, colours: [[0.1, 0.105, 0.09], [0.34, 0.34, 0.29]], flat, at, out, on: Box::new(on), tells, stiff: None }
}
/// His head's places and his hair's, for a cap to go round.
pub fn head(b: &Body, hair: &[P]) -> Vec<P> {
    let brow = b.joint("leftEye")[1];
    b.stood.part("head").iter().map(|i| b.at[usize::from(*i)]).filter(|p| p[1] > brow - 0.02).chain(hair.iter().copied().filter(|p| p[1] > brow)).collect()
}
/// The shirt under it all, black, as much of it as an open collar can show: his own, round his neck's foot.
pub fn shirt<'a>(b: &Body, m: &Measured) -> Sheet<'a> {
    let (low, middle) = (m.neck_at[1] - 0.17 * m.size, m.neck_at[2]);
    let mut number = std::collections::HashMap::new();
    let (mut flat, mut at, mut out, mut triangles) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for t in b.stood.part("shirt").as_chunks::<3>().0 {
        let p = t.map(|i| b.at[usize::from(i)]);
        // (Laid out round him: none that goes over the line behind him.)
        let turn = p.map(|p| p[0].atan2(p[2] - middle));
        if p.iter().any(|p| p[1] < low || p[0].abs() > 0.085 * m.size) || (turn.iter().any(|a| *a > 2.0) && turn.iter().any(|a| *a < -2.0)) {
            continue;
        }
        triangles.push(std::array::from_fn(|k| {
            *number.entry(t[k]).or_insert_with(|| {
                let i = usize::from(t[k]);
                flat.push([turn[k] * 0.09, p[k][1] + 0.4 * p[k][0].hypot(p[k][2] - middle)]);
                at.push(b.at[i]);
                out.push(b.out[i]);
                at.len() as u32 - 1
            })
        }));
    }
    let flat = crate::flat::Flat { at: flat, sides: Vec::new(), triangles };
    let own = crate::flat::Flat { at: flat.at.clone(), sides: Vec::new(), triangles: flat.triangles.clone() };
    let (places, ways) = (at.clone(), out.clone());
    let on = move |q: Q| {
        // (Few enough to look at each.)
        let near = (0..own.at.len()).min_by(|a, b| {
            let d = |i: usize| (own.at[i][0] - q[0]).hypot(own.at[i][1] - q[1]);
            d(*a).total_cmp(&d(*b))
        });
        near.map_or(([0.0; 3], [0.0, 1.0, 0.0]), |i| (places[i], ways[i]))
    };
    let tells: Tells = Box::new(|q| Told { high: 0.0004 * (over([q[0] / 0.012, q[1] / 0.012], 3) - 0.5), tone: 0.2, open: 1.0 });
    Sheet { of: "undershirt", stuff: Stuff::Knit, colours: [[0.075, 0.075, 0.08], [0.15, 0.15, 0.155]], flat, at, out, on: Box::new(on), tells, stiff: None }
}
