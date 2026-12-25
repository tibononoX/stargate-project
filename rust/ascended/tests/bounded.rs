//! A viewer's view bounded to its patch (the owner, 2026-12-22: "nature viewer should show only the patch of forest/grass/any vegetation
//! shown, not the far distant horizon, make it like the webgl viewer").
#![allow(clippy::unwrap_used)]
use ascended::bounded::{BACKDROP, ground};
use ascended::orbit::Aim;
use ascended::view::{Grown, View};
use base::jobs::Pool;
use desk::card::Card;
use desk::told::{By, Told};

const SIZE: [u32; 2] = [320, 184];
/// One of these at a time: each loads a world's view whole, several times.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The view drawn with its patch `reach` m round its spot, or the whole world, `grown` in it, once it has settled.
fn settled(card: &Card, pool: &Pool, (reach, grown): (Option<f64>, Grown)) -> View {
    settled_panned(card, pool, (reach, grown), [0.0; 2])
}
/// The same, its eye slid by the mouse held, px, before it settles.
fn settled_panned(card: &Card, pool: &Pool, (reach, grown): (Option<f64>, Grown), panned: [f64; 2]) -> View {
    let root = desk::files::root().unwrap();
    let reports = desk::reports::Reports::start(&std::env::temp_dir().join("ascended-tests"), &Told::default());
    let told = Told::of(["--world=3000", "--quiet", "--hour=12", "--now=0", "--clear"].into_iter().map(String::from)).unwrap();
    let at = Aim { at: [0.0, 60.0], high: 4.0, round: 0.0, lift: 0.6, far: 300.0 };
    let mut v = ascended::view::View::open(card, pool, (&told, &root), (SIZE, wgpu::TextureFormat::Rgba8Unorm), Some(at)).expect("a viewer's view");
    (v.rect, v.reach, v.grown) = (Some([0, 0, SIZE[0], SIZE[1]]), reach, grown);
    let o = v.orbit.as_mut().unwrap();
    o.pan(panned);
    o.arrived();
    // (A few frames to put the eye and keep the world to its patch; then all it wants waited for, as a shot does; then a few more.)
    let frames = |v: &mut View, n: usize| {
        for _ in 0..n {
            let mut encoder = card.device.create_command_encoder(&Default::default());
            v.frame((card, pool, &reports), &mut encoder).unwrap();
            card.queue.submit([encoder.finish()]);
            v.sent();
        }
    };
    frames(&mut v, 10);
    // (Most of it: on a busy machine some far pieces may still wait when it stops waiting.)
    if let Err(e) = v.flown.settled(card, pool, &mut v.scene) {
        eprintln!("settled in part: {e}");
    }
    frames(&mut v, 30);
    v
}
/// Its picture, its first row the lowest.
fn drawn(card: &Card, pool: &Pool, reach: Option<f64>) -> Vec<u8> {
    let v = settled(card, pool, (reach, Grown::ALL));
    draw::pictures::read(&card.device, &card.queue, v.scene.picture()).unwrap()
}

/// A world and its view are handed on by value as they are made, some ten copies of them on the stack at once, of which a test's thread has 2 MB (the
/// editor's own and the game's, 8): what makes either this large is boxed where it is held. (128 and 87 KB on 2026-12-25: the test below needs 1.5 to 1.75 MB.
/// At 208 and 130 it overflowed.)
#[test]
fn a_view_is_small_enough_to_be_handed_on() {
    let (view, flown) = (size_of::<View>() >> 10, size_of::<desk::flown::Flown>() >> 10);
    assert!(view < 144 && flown < 96, "a view of {view} KB, its world {flown} KB of it: box what grew");
}

/// Seen from 300 m off and high over it: bounded, the land past its patch and the sky are the web's tree maker's backdrop, its spot is not; the whole world, its sky is
/// its own. Its land reaches past its trees as the web's ground does.
#[test]
fn a_viewer_s_view_shows_its_patch_alone() {
    let _one = ONE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (Ok(card), pool) = (Card::new(By::default()), Pool::for_this_computer()) else { return };
    assert!(ground(250.0) == 380.0 && ground(10.0) == 70.0, "30 m and 1.4 times its trees' reach, 70 m at least");
    let backdrop = BACKDROP.map(|c| (c * 255.0).round() as u8);
    let is_backdrop = |p: &[u8]| (0..3).all(|k| p[k].abs_diff(backdrop[k]) <= 1);
    let at = |picture: &[u8], [x, y]: [u32; 2]| picture[((y * SIZE[0] + x) * 4) as usize..][..4].to_vec();
    let top = |picture: &[u8]| (0..SIZE[0]).step_by(16).map(|x| at(picture, [x, SIZE[1] - 2])).collect::<Vec<_>>();
    let bounded = drawn(&card, &pool, Some(40.0));
    assert!(top(&bounded).iter().all(|p| is_backdrop(p)), "past the patch, the backdrop: {:?}", top(&bounded));
    let middle = at(&bounded, [SIZE[0] / 2, SIZE[1] / 2]);
    assert!(!is_backdrop(&middle), "its spot drawn: {middle:?}");
    let whole = drawn(&card, &pool, None);
    assert!(top(&whole).iter().all(|p| !is_backdrop(p)), "the whole world: its own sky {:?}", top(&whole));
}

/// What of the world's own grows in a viewer's patch, as its boxes are ticked (the owner, 2026-12-22: "Only that middle tree should be there"):
/// none ticked, none of its trees, near, by their pictures or as dots, none of its things, near or far, none of its grass; all ticked, its trees,
/// fewer as dots than the whole world's (the tiles across its rim copied with those within alone).
#[test]
fn a_viewer_s_patch_grows_what_is_ticked() {
    let _one = ONE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (Ok(card), pool) = (Card::new(By::default()), Pool::for_this_computer()) else { return };
    let counted =
        |v: &View| (v.scene.trees.count().0, v.scene.trees.dots().0, v.scene.things.count().0, v.scene.sown_far.count().0, v.scene.grass.count(), v.scene.meadow.count().0);
    let none = counted(&settled(&card, &pool, (Some(250.0), Grown::NONE)));
    assert!(none == (0, 0, 0, 0, 0, 0), "none ticked, nothing of the world's (near, dots, things, far things, grass, meadow): {none:?}");
    let in_patch = settled(&card, &pool, (Some(250.0), Grown::ALL));
    let patch = counted(&in_patch);
    // (Its measures: the trees the forest stands in it, all within its reach of its middle.)
    let (stands, waits) = ascended::families::measures::stands_of(&in_patch);
    assert!(stands.len() + waits > 0 && stands.iter().all(|s| s.at[0].hypot(s.at[1]) <= 250.0), "its trees measured: {} and {waits} waiting", stands.len());
    let m = ascended::families::measures::measured(&stands, 250.0);
    assert!(stands.is_empty() || (m.many > 0.0 && m.kinds.iter().map(|k| k.1).sum::<usize>() == stands.len()), "{m:?}");
    drop(in_patch);
    let whole = counted(&settled(&card, &pool, (None, Grown::ALL)));
    assert!(patch.0 + patch.1 > 0, "all ticked, its trees: {patch:?}");
    assert!(patch.1 < whole.1, "as dots, fewer than the whole world's: {} and {}", patch.1, whole.1);
}

/// The eye slid 150 m to the left of a patch 40 m round leaves the patch where it was framed (the owner, 2026-12-22: "The actual displayed circled
/// should stay on the tree/patch whatever, shouldn't follow the camera"): the spot looked at is the backdrop, the patch is drawn to its right.
#[test]
fn a_viewer_s_patch_stays_where_it_was_framed() {
    let _one = ONE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (Ok(card), pool) = (Card::new(By::default()), Pool::for_this_computer()) else { return };
    let backdrop = BACKDROP.map(|c| (c * 255.0).round() as u8);
    let is_backdrop = |p: &[u8]| (0..3).all(|k| p[k].abs_diff(backdrop[k]) <= 1);
    // (A pixel slides the spot 0.0012 of how far off the eye is: 300 m.)
    let v = settled_panned(&card, &pool, (Some(40.0), Grown::ALL), [150.0 / (0.0012 * 300.0), 0.0]);
    let o = v.orbit.as_ref().unwrap();
    assert!((o.off[1] - 150.0).abs() < 1.0 && o.off[0].abs() < 1.0, "the patch 150 m to the right of the spot: {:?}", o.off);
    let picture = draw::pictures::read(&card.device, &card.queue, v.scene.picture()).unwrap();
    let at = |[x, y]: [u32; 2]| picture[((y * SIZE[0] + x) * 4) as usize..][..4].to_vec();
    let middle = at([SIZE[0] / 2, SIZE[1] / 2]);
    assert!(is_backdrop(&middle), "the spot looked at, 150 m from the patch: the backdrop {middle:?}");
    let right = (SIZE[0] / 2..SIZE[0]).filter(|x| !is_backdrop(&at([*x, SIZE[1] / 2]))).count();
    let left = (0..SIZE[0] / 2).filter(|x| !is_backdrop(&at([*x, SIZE[1] / 2]))).count();
    assert!(right > 0 && left == 0, "the patch to the right of it, none to the left: {right} and {left} pixels");
}
