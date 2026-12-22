//! The Light and layers tab (docs/ascended-editor-plan/02-the-program.md §6, phase A4): the frame's layers hidden on the card, the lamp as asked,
//! all of it kept.
#![allow(clippy::unwrap_used)]
use ascended::editor::lit::{FROM_EYE, Lamped, Lit};
use ascended::view::View;
use base::jobs::Pool;
use desk::card::Card;
use desk::told::{By, Told};
use draw::layers::{Layer, Layers};

const SIZE: [u32; 2] = [320, 184];

/// World 3000's view by its gate, drawn till it has settled.
fn settled(card: &Card, pool: &Pool) -> View {
    let root = desk::files::root().unwrap();
    let told = Told::of(["--world=3000", "--quiet", "--hour=12", "--now=0", "--clear"].into_iter().map(String::from)).unwrap();
    let mut v = View::open(card, pool, (&told, &root), (SIZE, wgpu::TextureFormat::Rgba8Unorm), None).expect("the world's view");
    v.rect = Some([0, 0, SIZE[0], SIZE[1]]);
    drawn(card, pool, &mut v, 10);
    if let Err(e) = v.flown.settled(card, pool, &mut v.scene) {
        eprintln!("settled in part: {e}");
    }
    drawn(card, pool, &mut v, 30);
    v
}
/// Its reports, started once: each start chains another hook for a fault.
fn reports() -> &'static std::sync::Arc<desk::reports::Reports> {
    static ONE: std::sync::OnceLock<std::sync::Arc<desk::reports::Reports>> = std::sync::OnceLock::new();
    ONE.get_or_init(|| desk::reports::Reports::start(&std::env::temp_dir().join("ascended-tests"), &Told::default()))
}
fn drawn(card: &Card, pool: &Pool, v: &mut View, n: usize) {
    for _ in 0..n {
        let mut encoder = card.device.create_command_encoder(&Default::default());
        v.frame((card, pool, reports()), &mut encoder).unwrap();
        card.queue.submit([encoder.finish()]);
        v.sent();
    }
}
/// Its picture with these layers hidden, once it has settled to them.
fn with(card: &Card, pool: &Pool, v: &mut View, hidden: Layers) -> Vec<u8> {
    v.scene.hide(hidden);
    drawn(card, pool, v, 24);
    draw::pictures::read(&card.device, &card.queue, v.scene.picture()).unwrap()
}

/// A layer hidden changes only what it drew: the sky hidden, its pixels alone; the land hidden, its own alone, the sky drawn where it was (the two
/// sets apart, but for the horizon's smoothed edge: 4 % of the land's on world 3000, where the frame drifts by 1 % of its pixels, its far woods' pictures still coming, with nothing
/// changed); all shown again, the picture as it was.
#[test]
fn a_layer_hidden_changes_only_what_it_drew() {
    let (Ok(card), pool) = (Card::new(By::default()), Pool::for_this_computer()) else { return };
    let mut v = settled(&card, &pool);
    let all = with(&card, &pool, &mut v, Layers::ALL);
    let changed = |p: &[u8]| -> Vec<usize> { (0..all.len() / 4).filter(|k| (0..3).any(|c| all[4 * k + c].abs_diff(p[4 * k + c]) > 8)).collect() };
    let no_sky = with(&card, &pool, &mut v, Layers::ALL.with(Layer::Sky, true));
    let no_land = with(&card, &pool, &mut v, Layers::ALL.with(Layer::Land, true));
    let again = with(&card, &pool, &mut v, Layers::ALL);
    let (sky, land) = (changed(&no_sky), changed(&no_land));
    let both = sky.iter().filter(|k| land.binary_search(k).is_ok()).count();
    println!("{} pixels: the sky's {}, the land's {}, both {both}; again {}", all.len() / 4, sky.len(), land.len(), changed(&again).len());
    assert!(sky.len() > 100 && land.len() > 100, "each drew some: {} and {}", sky.len(), land.len());
    assert!(both * 100 < 6 * sky.len().min(land.len()), "apart: {both} changed by both");
    let lit = land.iter().filter(|k| (0..3).any(|c| no_land[4 * *k + c] > 20)).count();
    assert!(lit * 10 > land.len() * 9, "the sky drawn where the land was: {lit} of {}", land.len());
    assert!(changed(&again).len() * 50 < all.len() / 4, "all shown, as it was: {}", changed(&again).len());
}

/// The lamp from the eye stands 35° to its left of the way back to it, as high as asked; by hand, where it is turned; unlit, none. All of the tab's
/// is kept and read back.
#[test]
fn the_lamp_stands_as_asked_and_is_kept() {
    let l = Lamped { on: true, from_eye: true, high: 30.0, ..Lamped::default() };
    let yaw = 1.0_f64;
    let way = l.lamp(yaw).expect("lit").way;
    let back = [yaw.sin(), yaw.cos()];
    let flat = way[0].hypot(way[2]);
    let off = ((way[0] * back[0] + way[2] * back[1]) / flat).acos().to_degrees();
    assert!((off - FROM_EYE).abs() < 1e-6 && (way[1].asin().to_degrees() - 30.0).abs() < 1e-6, "{off}° off the way back, {way:?}");
    // (To its left: the eye looks along (-sin, -cos); its left is (-cos, sin).)
    assert!(way[0] * -yaw.cos() + way[2] * yaw.sin() > 0.0, "to its left");
    let by_hand = Lamped { from_eye: false, turn: 90.0, ..l }.lamp(yaw).unwrap().way;
    assert!((by_hand[0] - 30f64.to_radians().cos()).abs() < 1e-9 && by_hand[2].abs() < 1e-9, "{by_hand:?}");
    assert!(Lamped { on: false, ..l }.lamp(yaw).is_none());
    let lit = Lit { hidden: Layers::ALL.with(Layer::TreesFar, true).0, northern: false, clear: Some(true), lamp: Lamped { colour: 2, strength: 0.5, ..l }, ..Lit::default() };
    assert_eq!(Lit::of(Some(&lit.kept())), lit);
    assert_eq!(Lit::of(None), Lit::default());
}
