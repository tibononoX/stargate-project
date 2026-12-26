//! The gate's meshes: its scales smooth but for their fold, its engraved curves smooth and joined; its legs as the
//! ground's shader has them the ring's own.
#![allow(clippy::unwrap_used)]
use forms::gate::{Build, CORNER, frame, sector_mesh, side_mesh, back_mesh, joined, JOINED, stone};

/// The frame's scales: over each side of its fold the way out turns little by little, never by a jump; at the fold it does, sharply.
#[test]
fn a_scale_is_smooth_but_for_its_fold() {
    let mut b = Build::default();
    frame::scale(&mut b, [[0.0, 0.0125, 0.0], [0.0377, 0.0125, 0.0], [0.0377, 0.0, 0.0], [0.0, 0.0, 0.0]], 0.0048, stone::RIDGE, [14, 4]);
    let mesh = b.done();
    let corners: Vec<&[f32]> = mesh.corners.chunks_exact(CORNER).collect();
    let dot = |a: &[f32], b: &[f32]| a[3] * b[3] + a[4] * b[4] + a[5] * b[5];
    let turned = |x: f32| x.min(1.0).acos().to_degrees();
    // (Four corners a piece, one side of the fold, then the other.)
    let (mut most, mut placed) = (1f32, std::collections::HashMap::<[u32; 2], Vec<&[f32]>>::new());
    for piece in corners.chunks_exact(4) {
        for (k, c) in piece.iter().enumerate() {
            most = most.min(dot(c, piece[(k + 1) % 4]));
            placed.entry([c[0].to_bits(), c[1].to_bits()]).or_default().push(c);
        }
    }
    let (mut folded, mut sharpest) = (0, 1f32);
    for met in placed.values() {
        let least = met.iter().map(|c| dot(met[0], c)).fold(1f32, f32::min);
        if least < 0.999 {
            folded += 1;
            sharpest = sharpest.min(least);
        }
    }
    println!("a piece turns by {:.0} degrees at most, the fold by {:.0}, at {folded} places", turned(most), turned(sharpest));
    assert!(most > 0.8 && (8..=15).contains(&folded) && sharpest < 0.3, "{most} {folded} {sharpest}");
    let whole = sector_mesh();
    println!("the ninth: {} corners, {} triangles, {} lines", whole.corners.len() / CORNER, whole.triangles.len() / 3, whole.count);
    assert!(whole.corners.len() / CORNER < usize::from(u16::MAX), "each corner has a number");
}

/// The engraved lines as they are drawn: a hole's six pieces go round a circle, a corner stays one, and what meets does so at one place, each told of the other.
#[test]
fn engraved_curves_are_smooth_and_meet() {
    let six = |k: u32| (f64::from(k % 6) * std::f64::consts::PI / 3.0).sin_cos();
    let mut b = Build::default();
    let (c, r) = ([0.1, 0.92], 0.002);
    b.line(&(0..=6).map(|k| [c[0] + r * six(k).0, c[1] + r * six(k).1, 0.05]).collect::<Vec<_>>(), -0.0005, 0.4, 0.0);
    let round = joined(&b.done().lines);
    assert!(round.len() / JOINED >= 18, "{} pieces of six", round.len() / JOINED);
    for l in round.chunks_exact(JOINED) {
        let off = (f64::from(l[0]) - c[0]).hypot(f64::from(l[1]) - c[1]) - r;
        assert!(off.abs() < 3e-6, "{off:e} off its circle");
        assert!([l[9], l[10]] != [l[0], l[1]] && [l[12], l[13]] != [l[2], l[3]], "it goes on at both ends");
    }
    // A square corner, and a line that is no curve: as they were.
    let mut b = Build::default();
    b.line(&[[0.0, 0.0, 0.0], [0.1, 0.0, 0.0], [0.1, 0.1, 0.0]], -0.0005, 0.4, 0.0);
    b.line(&[[0.5, 0.0, 0.0], [0.6, 0.0, 0.0], [0.7, 0.05, 0.0]], 0.0005, 0.4, 0.0);
    let kept = joined(&b.done().lines);
    assert_eq!(kept.len() / JOINED, 4);
    assert_eq!(kept[9..JOINED], [0.0, 0.0, 0.0, 0.1, 0.1, 0.0], "none before it, the corner's other side after it");
    // The gate's own: how many more, and none turning more than a little from one piece of a curve to the next.
    for (name, mesh) in [("sector", sector_mesh()), ("side", side_mesh()), ("back", back_mesh())] {
        let all = joined(&mesh.lines);
        println!("{name}: {} lines drawn as {}", mesh.count, all.len() / JOINED);
        assert!(all.iter().all(|x| x.is_finite()) && all.len() / JOINED >= mesh.count);
    }
}
/// The gate's legs, as the shader has them at the ground (`offLegs_`), are the ring's own there: from its inner edge to its outer one, as thin as it is.
#[test]
fn the_ground_meets_the_gate_s_legs_by_their_own_outline() {
    use forms::gate::layout::{BAND, RADIUS, RISE, frame_at, rim_at, ring_at, slope_at, tile_at};
    let shader = include_str!("../../draw/shaders/made/bulges.wgsl");
    let told = |name: &str| -> Vec<f64> {
        let line = shader.lines().find(|l| l.starts_with(&format!("const {name}:"))).and_then(|l| l.split_once(" = ")).expect("its line").1;
        let line = line.replace("vec2f", "").replace("vec3f", "").replace("array<, 5>", "");
        line.split(|c: char| !c.is_ascii_digit() && c != '.').filter_map(|n| n.parse().ok()).collect()
    };
    let (leg, thick) = (told("LEG_"), told("LEG_THICK_"));
    assert!(leg.len() == 3 && thick.len() == 10, "{leg:?} {thick:?}");
    let centre = forms::gate::told::centre_for(forms::gate::told::Footing::Buried);
    assert!((leg[2] - centre).abs() < 2e-3, "its middle {centre} m over its ground");
    for (x, r) in [(leg[0], BAND.opening), (leg[1], BAND.outer)] {
        assert!((x.hypot(leg[2]) - r * RADIUS).abs() < 1e-3, "{x}");
    }
    for k in 0..=50 {
        let r = BAND.opening + (BAND.outer - BAND.opening) * f64::from(k) / 50.0;
        let true_ = RADIUS
            * match r {
                r if r < BAND.tiles[0] => rim_at(r),
                r if r < BAND.rim => tile_at(r),
                r if r < BAND.lip => ring_at(r),
                r if r < BAND.scales[1] => slope_at(r),
                _ => frame_at(r),
            };
        let i = (1..4).find(|i| r * RADIUS < thick[2 * i]).unwrap_or(4);
        let [x0, y0, x1, y1] = [thick[2 * i - 2], thick[2 * i - 1], thick[2 * i], thick[2 * i + 1]];
        let its = y0 + (y1 - y0) * (r * RADIUS - x0) / (x1 - x0);
        assert!((its - true_).abs() < 0.04, "{r}: {its} m, not {true_}");
    }
    assert!((thick[1] - RISE.inside * RADIUS).abs() < 2e-3 && (thick[9] - RISE.edge * RADIUS).abs() < 2e-3);
}
