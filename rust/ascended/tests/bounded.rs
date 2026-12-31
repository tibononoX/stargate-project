//! A viewer's view bounded to its patch (the owner, 2026-12-22: "nature viewer should show only the patch of forest/grass/any vegetation
//! shown, not the far distant horizon, make it like the webgl viewer").
#![allow(clippy::unwrap_used)]
use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::mpsc::{Sender, channel};
use std::sync::{LazyLock, Mutex};

use ascended::bounded::{BACKDROP, ground};
use ascended::orbit::{Aim, Orbit};
use ascended::view::{Grown, View};
use base::jobs::Pool;
use desk::card::Card;
use desk::told::{By, Told};

const SIZE: [u32; 2] = [320, 184];
/// Where a view is framed.
const FRAMED: Aim = Aim { at: [0.0, 60.0], high: 4.0, round: 0.0, lift: 0.6, far: 300.0 };
/// The one view of all these tests, its world opened once (it was five times, 10 min, till 2026-12-31): each sets its patch and what grows in it as the viewer's own
/// boxes do, on the view as the last left it.
struct Shared {
    card: Card,
    pool: Pool,
    view: View,
}
type Test = Box<dyn FnOnce(&mut Option<Shared>) + Send>;

/// The thread it is on.
static ON: LazyLock<Mutex<Sender<Test>>> = LazyLock::new(|| {
    let (to, asked) = channel::<Test>();
    std::thread::spawn(move || {
        let mut shared = None;
        asked.into_iter().for_each(|test| test(&mut shared));
    });
    Mutex::new(to)
});
fn opened() -> Option<Shared> {
    let (card, pool) = (Card::new(By::default()).ok()?, Pool::for_this_computer());
    let root = desk::files::root().unwrap();
    let told = Told::of(["--world=3000", "--quiet", "--hour=12", "--now=0", "--clear"].into_iter().map(String::from)).unwrap();
    let view = View::open(&card, &pool, (&told, &root), (SIZE, wgpu::TextureFormat::Rgba8Unorm), Some(FRAMED)).expect("a viewer's view");
    Some(Shared { card, pool, view })
}
/// A test on it; none where there is no such card. Opened anew after one that fails.
fn on_the_view(test: impl FnOnce(&Card, &Pool, &mut View) + Send + 'static) {
    let (done, said) = channel::<Result<(), Box<dyn Any + Send>>>();
    let run = move |shared: &mut Option<Shared>| {
        let ran = catch_unwind(AssertUnwindSafe(|| {
            if shared.is_none() {
                *shared = opened();
            }
            if let Some(s) = shared {
                test(&s.card, &s.pool, &mut s.view);
            }
        }));
        if ran.is_err() {
            *shared = None;
        }
        let _ = done.send(ran);
    };
    ON.lock().expect("the view's thread").send(Box::new(run)).expect("the view's thread");
    if let Err(why) = said.recv().expect("a test's end") {
        let told = why.downcast_ref::<String>().map(String::as_str).or(why.downcast_ref::<&str>().copied());
        println!("on the shared view: {}", told.unwrap_or("it failed, without a word"));
        resume_unwind(why);
    }
}

/// The view with its patch `reach` m round its spot, or the whole world, `grown` in it, framed anew, once it has settled.
fn settled(card: &Card, pool: &Pool, v: &mut View, (reach, grown): (Option<f64>, Grown)) {
    settled_panned(card, pool, v, (reach, grown), [0.0; 2]);
}
/// The same, its eye slid by the mouse held, px, before it settles.
fn settled_panned(card: &Card, pool: &Pool, v: &mut View, (reach, grown): (Option<f64>, Grown), panned: [f64; 2]) {
    let reports = desk::reports::Reports::start(&std::env::temp_dir().join("ascended-tests"), &Told::default());
    (v.rect, v.reach, v.grown) = (Some([0, 0, SIZE[0], SIZE[1]]), reach, grown);
    let o = v.orbit.insert(Orbit::new(FRAMED));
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
    frames(v, 10);
    // (Most of it: on a busy machine some far pieces may still wait when it stops waiting.)
    if let Err(e) = v.flown.settled(card, pool, &mut v.scene) {
        eprintln!("settled in part: {e}");
    }
    frames(v, 30);
}
/// Its picture, its first row the lowest.
fn drawn(card: &Card, pool: &Pool, v: &mut View, reach: Option<f64>) -> Vec<u8> {
    settled(card, pool, v, (reach, Grown::ALL));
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
    on_the_view(|card, pool, v| {
        assert!(ground(250.0) == 380.0 && ground(10.0) == 70.0, "30 m and 1.4 times its trees' reach, 70 m at least");
        let backdrop = BACKDROP.map(|c| (c * 255.0).round() as u8);
        let is_backdrop = |p: &[u8]| (0..3).all(|k| p[k].abs_diff(backdrop[k]) <= 1);
        let at = |picture: &[u8], [x, y]: [u32; 2]| picture[((y * SIZE[0] + x) * 4) as usize..][..4].to_vec();
        let top = |picture: &[u8]| (0..SIZE[0]).step_by(16).map(|x| at(picture, [x, SIZE[1] - 2])).collect::<Vec<_>>();
        let bounded = drawn(card, pool, v, Some(40.0));
        assert!(top(&bounded).iter().all(|p| is_backdrop(p)), "past the patch, the backdrop: {:?}", top(&bounded));
        let middle = at(&bounded, [SIZE[0] / 2, SIZE[1] / 2]);
        assert!(!is_backdrop(&middle), "its spot drawn: {middle:?}");
        let whole = drawn(card, pool, v, None);
        assert!(top(&whole).iter().all(|p| !is_backdrop(p)), "the whole world: its own sky {:?}", top(&whole));
    });
}

/// What of the world's own grows in a viewer's patch, as its boxes are ticked (the owner, 2026-12-22: "Only that middle tree should be there"):
/// none ticked, none of its trees, near, by their pictures or as dots, none of its things, near or far, none of its grass; all ticked, its trees,
/// fewer as dots than the whole world's (the tiles across its rim copied with those within alone).
#[test]
fn a_viewer_s_patch_grows_what_is_ticked() {
    on_the_view(|card, pool, v| {
        let counted =
            |v: &View| (v.scene.trees.count().0, v.scene.trees.dots().0, v.scene.things.count().0, v.scene.sown_far.count().0, v.scene.grass.count(), v.scene.meadow.count().0);
        settled(card, pool, v, (Some(250.0), Grown::NONE));
        let none = counted(v);
        assert!(none == (0, 0, 0, 0, 0, 0), "none ticked, nothing of the world's (near, dots, things, far things, grass, meadow): {none:?}");
        settled(card, pool, v, (Some(250.0), Grown::ALL));
        let patch = counted(v);
        // (Its measures: the trees the forest stands in it, all within its reach of its middle.)
        let (stands, waits) = ascended::families::measures::stands_of(v);
        assert!(stands.len() + waits > 0 && stands.iter().all(|s| s.at[0].hypot(s.at[1]) <= 250.0), "its trees measured: {} and {waits} waiting", stands.len());
        let m = ascended::families::measures::measured(&stands, 250.0);
        assert!(stands.is_empty() || (m.many > 0.0 && m.kinds.iter().map(|k| k.1).sum::<usize>() == stands.len()), "{m:?}");
        settled(card, pool, v, (None, Grown::ALL));
        let whole = counted(v);
        assert!(patch.0 + patch.1 > 0, "all ticked, its trees: {patch:?}");
        assert!(patch.1 < whole.1, "as dots, fewer than the whole world's: {} and {}", patch.1, whole.1);
    });
}

/// The eye slid 150 m to the left of a patch 40 m round leaves the patch where it was framed (the owner, 2026-12-22: "The actual displayed circled
/// should stay on the tree/patch whatever, shouldn't follow the camera"): the spot looked at is the backdrop, the patch is drawn to its right.
#[test]
fn a_viewer_s_patch_stays_where_it_was_framed() {
    on_the_view(|card, pool, v| {
        let backdrop = BACKDROP.map(|c| (c * 255.0).round() as u8);
        let is_backdrop = |p: &[u8]| (0..3).all(|k| p[k].abs_diff(backdrop[k]) <= 1);
        // (A pixel slides the spot 0.0012 of how far off the eye is: 300 m.)
        settled_panned(card, pool, v, (Some(40.0), Grown::ALL), [150.0 / (0.0012 * 300.0), 0.0]);
        let o = v.orbit.as_ref().unwrap();
        assert!((o.off[1] - 150.0).abs() < 1.0 && o.off[0].abs() < 1.0, "the patch 150 m to the right of the spot: {:?}", o.off);
        let picture = draw::pictures::read(&card.device, &card.queue, v.scene.picture()).unwrap();
        let at = |[x, y]: [u32; 2]| picture[((y * SIZE[0] + x) * 4) as usize..][..4].to_vec();
        let middle = at([SIZE[0] / 2, SIZE[1] / 2]);
        assert!(is_backdrop(&middle), "the spot looked at, 150 m from the patch: the backdrop {middle:?}");
        let right = (SIZE[0] / 2..SIZE[0]).filter(|x| !is_backdrop(&at([*x, SIZE[1] / 2]))).count();
        let left = (0..SIZE[0] / 2).filter(|x| !is_backdrop(&at([*x, SIZE[1] / 2]))).count();
        assert!(right > 0 && left == 0, "the patch to the right of it, none to the left: {right} and {left} pixels");
    });
}
