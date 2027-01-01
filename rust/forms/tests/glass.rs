//! The two ships' windshields as the paint of what lies on them has them (`draw/shaders/ship_glass.wgsl`): their rims where that has them.
#![allow(clippy::unwrap_used)]
use forms::jumper::hull::make_jumper;
use forms::jumper::mesh::STRIDE;
use forms::jumper::shape::SHAPE;
use forms::jumper::windshield::glass;
use forms::teltak::make_teltak;

const TOLD: &str = include_str!("../../draw/shaders/ship_glass.wgsl");
/// The numbers of one of its constants.
fn numbers<const N: usize>(name: &str) -> [f64; N] {
    let line = TOLD.lines().find(|l| l.starts_with(&format!("const {name}:"))).unwrap_or_else(|| panic!("no {name}"));
    let (from, to) = (line.rfind('(').unwrap() + 1, line.rfind(')').unwrap());
    let all: Vec<f64> = line[from..to].split(',').map(|w| w.trim().parse().unwrap()).collect();
    all.try_into().unwrap()
}
fn corners(glass: &[f32]) -> Vec<[f64; 3]> {
    glass.chunks_exact(STRIDE).map(|c| [0, 1, 2].map(|k| f64::from(c[k]))).collect()
}
/// The lines of the jumper's rim, as the shader's `jumperIn_` has them: each its two ends, across and up its face.
fn rim() -> Vec<[f64; 4]> {
    let told = TOLD.lines().filter_map(|l| l.split_once("besideLine_(q, vec4f("));
    told.map(|(_, l)| l.split(')').next().unwrap().split(',').map(|w| w.trim().parse().unwrap()).collect::<Vec<f64>>().try_into().unwrap()).collect()
}
/// How far a place is from the nearest of them.
fn beside(rim: &[[f64; 4]], [x, v]: [f64; 2]) -> f64 {
    let far = rim.iter().map(|l| {
        let (a, way) = ([x - l[0], v - l[1]], [l[2] - l[0], l[3] - l[1]]);
        let t = ((a[0] * way[0] + a[1] * way[1]) / (way[0] * way[0] + way[1] * way[1])).clamp(0.0, 1.0);
        (a[0] - t * way[0]).hypot(a[1] - t * way[1])
    });
    far.fold(f64::INFINITY, f64::min)
}
/// Over the middle of the jumper's windshield no moss and no thick dirt: most of it is that far in from its rim, and what is straight ahead of a pilot.
#[test]
fn nothing_big_lies_where_one_looks_out() {
    let (rim, [from, none_left]) = (rim(), numbers::<2>("AHEAD_"));
    assert!(0.0 < from && from < none_left);
    // (Its edge comes and goes by so much, `onGlass_`.)
    let clear = |x: f64, v: f64| beside(&rim, [x, v]) + 0.05 - 0.085 >= none_left;
    let all = (0..110).flat_map(|i| (0..90).map(move |k| [-1.1 + 0.02 * f64::from(i), 1.8 + 0.02 * f64::from(k)]));
    let within: Vec<[f64; 2]> = all.filter(|[x, v]| inside(&rim, [*x, *v])).collect();
    let share = within.iter().filter(|[x, v]| clear(*x, *v)).count() as f64 / within.len() as f64;
    assert!(share > 0.33, "{share} of it clear");
    assert!([-0.45, 0.0, 0.45].iter().all(|x| clear(*x, 2.65)), "not clear ahead");
}
/// Whether a place is within the opening: so many of its lines over it.
fn inside(rim: &[[f64; 4]], [x, v]: [f64; 2]) -> bool {
    let mut lines: Vec<&[f64; 4]> = Vec::new();
    // (Two of them are told twice, `jumperIn_`.)
    rim.iter().for_each(|l| if !lines.contains(&l) { lines.push(l) });
    lines.iter().filter(|l| (l[0] > x) != (l[2] > x) && l[1] + (x - l[0]) * (l[3] - l[1]) / (l[2] - l[0]) > v).count() % 2 == 1
}
/// Each corner of a pane lies on its rim, all round, every step of the jumper's foot and head too; and each line of that is its opening's.
#[test]
fn the_glass_ends_where_its_paint_has_it() {
    let (rim, jumper) = (rim(), corners(&make_jumper(&SHAPE, 0).glass));
    let off = jumper.iter().map(|[x, y, z]| beside(&rim, [*x, y * 0.60704 - (z - 4.555) * 0.79467])).fold(0.0, f64::max);
    assert!(jumper.len() > 90 && off < 0.012, "a corner {off} m off its rim");
    let opening = glass();
    assert!(rim.len() > 25 && rim.iter().all(|l| opening.iter().any(|p| (p[0] - l[0]).hypot(p[1] - l[1]) < 1e-3)), "a line that is not its opening's");
    let edges = ["TELTAK_POST_", "TELTAK_FOOT_", "TELTAK_OUT_", "TELTAK_HEAD_"].map(numbers::<4>);
    let teltak = corners(&make_teltak(0).glass);
    assert!(!teltak.is_empty());
    let mut on = [false; 4];
    for [x, y, z] in teltak {
        let far = edges.map(|e| x.abs() * e[0] + y * e[1] + z * e[2] + e[3]);
        assert!(far.iter().all(|f| *f > -0.01), "outside its rim: {far:?}");
        (0..4).for_each(|k| on[k] |= far[k].abs() < 0.01);
    }
    assert!(on.iter().all(|o| *o), "a rim nothing of it comes to: {on:?}");
}
