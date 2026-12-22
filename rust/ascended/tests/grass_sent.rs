//! The Nature Viewer's view sent where a grass grows (docs/ascended-editor-plan/01-the-tree-viewer.md §10), on the card.
#![allow(clippy::unwrap_used)]
use ascended::families::grass::{IN_GRASS, PLACES};

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Sent where a kind grows, thousands of km from the gate, the viewer's view stands there: as far from its spot as asked, looking at it, over
/// the ground.
#[test]
fn a_viewer_sent_where_a_kind_grows_stands_there() {
    use desk::told::{By, Told};
    let (Ok(card), pool) = (desk::card::Card::new(By::default()), base::jobs::Pool::for_this_computer()) else { return };
    let root = desk::files::root().unwrap();
    let reports = desk::reports::Reports::start(&std::env::temp_dir().join("ascended-tests"), &Told::default());
    let told = Told::of(["--world=3000", "--quiet", "--hour=12", "--now=0"].into_iter().map(String::from)).unwrap();
    let mut v = ascended::view::View::open(&card, &pool, (&told, &root), ([320, 184], wgpu::TextureFormat::Rgba8Unorm), Some(IN_GRASS)).expect("a world");
    v.rect = Some([0, 0, 320, 184]);
    let frames = |v: &mut ascended::view::View, n: usize| {
        for _ in 0..n {
            let mut encoder = card.device.create_command_encoder(&Default::default());
            v.frame((&card, &pool, &reports), &mut encoder).unwrap();
            card.queue.submit([encoder.finish()]);
            v.sent();
        }
    };
    frames(&mut v, 30);
    let p = v.flown.over.place().clone();
    let grass = p.mapped.grass().expect("World 3000 grows grass");
    let map = &p.mapped.map;
    let places = world::numbers::grass::where_grows(map, &world::numbers::covers::covers_of(map), &grass, p.mapped.facts.seed, 0, PLACES);
    let [lat, lon] = places[0];
    let way = p.globe.from_map(world::other_world::way_on_planet(p.mapped.facts.seed, lat, lon));
    let radius = p.globe.radius;
    // (The gate's own way is the land's up.)
    assert!(way[1].clamp(-1.0, 1.0).acos() * radius > 100_000.0, "far from the gate");
    v.orbit.as_mut().unwrap().sent(way, IN_GRASS);
    frames(&mut v, 400);
    let at = v.flown.at;
    let off = dot(at.up, way).clamp(-1.0, 1.0).acos() * radius;
    assert!((off - IN_GRASS.far * IN_GRASS.lift.cos()).abs() < 0.3, "as far off as asked: {off}");
    let [right, _, back] = v.flown.over.under.chart.frame(at.up);
    let to = [way[0] - at.up[0], way[1] - at.up[1], way[2] - at.up[2]];
    let (r, b) = (dot(to, right), dot(to, back));
    let looks = [-at.yaw.sin(), -at.yaw.cos()];
    let cos = (looks[0] * r + looks[1] * b) / r.hypot(b);
    assert!(cos > 0.9998, "looking at its spot: {} rad off", cos.clamp(-1.0, 1.0).acos());
    assert!(v.flown.high() >= 1.5, "over the ground: {}", v.flown.high());
}
