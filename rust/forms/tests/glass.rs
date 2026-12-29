//! The two ships' windshields as the paint of what lies on them has them (`draw/shaders/ship_glass.wgsl`): their rims where that has them.
use forms::jumper::hull::make_jumper;
use forms::jumper::mesh::STRIDE;
use forms::jumper::shape::SHAPE;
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
/// How far in from its rim the paint has a place of the jumper's glass, as the shader's `glassIn_` has it.
fn in_jumper([x, y, z]: [f64; 3]) -> f64 {
    let ([_, middle, half, high], [low, round]) = (numbers::<4>("JUMPER_PANE_"), numbers::<2>("JUMPER_ROUND_"));
    let up = y * 0.60704 - (z - 4.555) * 0.79467 - middle;
    let r = if up > 0.0 { round } else { low };
    let d = [x.abs() - half + r, up.abs() - high + r];
    r - d[0].max(0.0).hypot(d[1].max(0.0)) - d[0].max(d[1]).min(0.0)
}
/// Each corner of a pane lies on its rim: within a hand of it for the jumper's, whose foot and head are stepped; right on it for the Tel'tak's.
#[test]
fn the_glass_ends_where_its_paint_has_it() {
    let jumper = corners(&make_jumper(&SHAPE, 0).glass);
    assert!(jumper.len() > 90 && jumper.iter().all(|p| in_jumper(*p).abs() < 0.17), "{:?}", jumper.iter().map(|p| in_jumper(*p)).fold(0.0, |m: f64, v| if v.abs() > m.abs() { v } else { m }));
    let mean = jumper.iter().map(|p| in_jumper(*p).abs()).sum::<f64>() / jumper.len() as f64;
    assert!(mean < 0.06, "{mean}");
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
