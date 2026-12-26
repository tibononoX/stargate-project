//! The Wormhole Viewer (docs/ascended-editor-plan/11-the-wormhole-viewer.md), drawn in the World's picture on a card.
#![allow(clippy::unwrap_used)]
use ascended::views::{Shown, Views};
use ascended::wormhole::Wormhole;
use base::jobs::Pool;
use desk::card::Card;
use desk::heard::Heard;
use desk::saved::WAY;
use desk::told::{By, Told};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// The tunnel is in the picture one sees, the view of another size since the world was last drawn in it (the bar takes the day's place, a row comes over it):
/// told to be there only once it is; the same at the same moment, another at another. At that world's gate one is in the pale place behind the water before it is taken,
/// and stands outside after, by one's own eyes or an eye put anywhere; then the world again, its own screens over it, the eye where it was.
#[test]
fn the_tunnel_is_seen_in_the_worlds_picture() {
    // (On as much stack as the editor's own thread has.)
    let ran = std::thread::Builder::new().stack_size(8 << 20).spawn(seen).expect("a thread");
    if let Err(e) = ran.join() {
        std::panic::resume_unwind(e);
    }
}
fn seen() {
    let (Ok(card), pool) = (Card::new(By::default()), Pool::for_this_computer()) else { return };
    let root = desk::files::root().unwrap();
    let reports = desk::reports::Reports::start(&std::env::temp_dir().join("ascended-tests"), &Told::default());
    let told = Told::of(["--world=3000", "--quiet", "--hour=12", "--now=0"].into_iter().map(String::from)).unwrap();
    let mut vs = Views::new(ascended::view::View::open(&card, &pool, (&told, &root), ([320, 184], FORMAT), None).expect("a world"));
    let mut painter = draw::screens::Screens::new(&card.device, FORMAT);
    let mut frame = |vs: &mut Views, size: [u32; 2]| {
        vs.world.rect = Some([0, 0, size[0], size[1]]);
        vs.wormhole.iter_mut().for_each(|w| w.rect = Some([0, 0, size[0], size[1]]));
        let mut encoder = card.device.create_command_encoder(&Default::default());
        vs.world.frame((&card, &pool, &reports), &mut encoder).unwrap();
        vs.world.lend(&mut painter, &card.device);
        vs.grounds((&card, &pool, &root), &mut encoder, &mut painter).unwrap();
        card.queue.submit([encoder.finish()]);
        vs.world.sent();
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    let began = std::time::Instant::now();
    while began.elapsed().as_secs() < 90 && (vs.world.flown.loading().is_some() || vs.world.lent.is_none()) {
        frame(&mut vs, [320, 184]);
    }
    let read = |vs: &Views| draw::pictures::read(&card.device, &card.queue, vs.world.scene.picture()).unwrap();
    let colours = |p: &[u8]| p.chunks_exact(4).map(|c| [c[0], c[1], c[2]]).collect::<std::collections::HashSet<_>>().len();
    let was = vs.world.flown.at;
    let mut held = |vs: &mut Views, at: &str| {
        let words = ["Earth", "Chulak"].into_iter().chain(at.split(", ")).map(String::from).collect::<Vec<_>>();
        vs.want_wormhole().ask(&words).unwrap();
        let began = std::time::Instant::now();
        while !vs.trip().unwrap().settled() && began.elapsed().as_secs() < 90 {
            frame(vs, [384, 216]);
        }
        let (there, waits) = (vs.trip().unwrap().settled(), vs.world.flown.waited().into_iter().filter(|w| w.0).map(|w| w.1).collect::<Vec<_>>());
        assert!(there, "{at}: never seen; the world waits for {waits:?}; {:?}", vs.world.flown.waded());
        assert_eq!((vs.world.lent.map(|l| l.0), vs.world.scene.size()), (Some([384, 216]), [384, 216]), "{at}: its picture, of the size asked, is the window's");
        read(vs)
    };
    let (tunnel, stars, again) = (held(&mut vs, "6.2 s"), held(&mut vs, "the stars"), held(&mut vs, "6.2 s"));
    assert!(colours(&tunnel) > 500, "a tunnel, not a blank: {} colours", colours(&tunnel));
    let most = |a: &[u8], b: &[u8]| a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
    assert!(most(&tunnel, &again) <= 1, "the same moment is the same picture, within a step: {}", most(&tunnel, &again));
    assert!(most(&tunnel, &stars) > 40, "another moment is another");
    let white = held(&mut vs, "all white");
    assert!(white.chunks_exact(4).all(|c| c[..3].iter().all(|v| *v > 230)), "all white");
    // (The place behind the water, all about one; the same however it was come to; not what an eye before the gate sees.)
    let within = held(&mut vs, "-0.1 s");
    let stood = *vs.trip().unwrap().stood.as_ref().unwrap();
    assert!(stood.eye.at[2] < 0.0 && stood.body < stood.eye.at[2] + 0.5, "past the water, the body with it: {stood:?}");
    let blue = |p: &[u8]| p.chunks_exact(4).filter(|c| c[2] > 150 && c[2] >= c[0]).count() as f64 / (p.len() / 4) as f64;
    assert!(blue(&within) > 0.95, "all of it pale: {:.2}", blue(&within));
    let before = held(&mut vs, "from behind, -3 s");
    assert!(vs.trip().unwrap().stood.is_some_and(|w| w.body > 0.0) && most(&before, &within) > 40, "before the water, from behind");
    let again = held(&mut vs, "-0.1 s");
    let apart = again.iter().zip(&within).map(|(a, b)| f64::from(a.abs_diff(*b))).sum::<f64>() / again.len() as f64;
    assert!(apart < 1.5, "gone back to, it is the same: {apart:.2} apart, {} at most", most(&again, &within));
    let aside = held(&mut vs, "the eye at 2.6 1.7 1.6, looking -58 0, out of the water");
    let (stood, m) = (*vs.trip().unwrap().stood.as_ref().unwrap(), vs.trip().unwrap().ways);
    assert!(stood.body > -1.3 && m[1].water < 1.6, "walked out, not further in: {stood:?}, {m:?}");
    assert!(stood.eye.at == [2.6, 1.7, 1.6] && most(&aside, &before) > 40, "the eye where it was put: {stood:?}");
    let end = vs.trip().unwrap().ways[1].all;
    assert!((1.0..5.0).contains(&end), "out and stood in {end:.2} s");
    let mut told = Heard::taped(&root);
    let mut beats = Beats::default();
    held(&mut vs, "-0.1 s");
    beats.on(&mut told, &vs);
    assert_eq!(behind(&mut told), [4, 2], "in the place behind the water: its four sides, the calm water's two");
    told.taken_elsewhere();
    beats.on(&mut told, &vs);
    assert_eq!(behind(&mut told), [4, 2], "taken elsewhere, none is left playing under those begun again");
    held(&mut vs, "-3 s");
    told.taken_elsewhere();
    assert!(!beats.on(&mut told, &vs) && behind(&mut told) == [0, 0], "taken back out of it, the water is not heard gone through");
    held(&mut vs, "-0.1 s");
    assert!(beats.on(&mut told, &vs), "gone through as one goes, it is");
    heard(&mut vs, &root, &mut frame);
    vs.shown = Shown::World;
    (0..3).for_each(|_| frame(&mut vs, [384, 216]));
    assert_eq!(vs.world.lent, Some(([384, 216], vs.world.flown.switches(), true)), "the world's own screens over it again");
    assert!(most(&read(&vs), &tunnel) > 40, "the world, not the tunnel");
    assert_eq!((vs.world.flown.at, vs.world.flown.waded()), (was, None), "the eye where it was before the water");
}

#[derive(Default)]
struct Beats(f64);
impl Beats {
    /// Half a second of what is heard there, no trip under way: whether the water was heard gone through.
    fn on(&mut self, h: &mut Heard, vs: &Views) -> bool {
        (0..30).fold(false, |went, _| {
            self.0 += 1.0 / 60.0;
            h.beat_by(&vs.world.flown, self.0, None);
            went | (many(h, "through") > 0)
        })
    }
}
fn many(h: &mut Heard, name: &str) -> usize {
    h.lent().hearing.told().iter().filter(|t| t.row.name == name).count()
}
fn behind(h: &mut Heard) -> [usize; 2] {
    ["behind the water", "horizon from behind"].map(|n| many(h, n))
}
/// The way in and the ride are heard while the bar plays as the game goes; nothing held, nor slower; then the world again.
fn heard(vs: &mut Views, root: &std::path::Path, frame: &mut impl FnMut(&mut Views, [u32; 2])) {
    let (file, began) = (std::env::temp_dir().join(format!("ascended-ride-{}.wav", std::process::id())), std::time::Instant::now());
    vs.world.heard_by(Heard::taped(root));
    // (So many s of it, how loud, dB: "2.0 s in ...: -20.1 dB on the left".)
    let mut played = |vs: &mut Views, till: &dyn Fn(&Views, u32) -> bool| {
        let from = std::time::Instant::now();
        for k in 0.. {
            if till(vs, k) || from.elapsed().as_secs() > 60 {
                break;
            }
            vs.world.screened.input.time = began.elapsed().as_secs_f64();
            frame(vs, [384, 216]);
        }
        let said = vs.world.hearing().unwrap().written(&file).unwrap();
        let (long, rest) = said.split_once(" s in ").unwrap();
        let loud = rest.rsplit_once(" dB on the left").and_then(|r| r.0.rsplit_once(' ')?.1.parse::<f64>().ok());
        (long.parse::<f64>().unwrap(), loud.unwrap_or(f64::NEG_INFINITY))
    };
    vs.want_wormhole().ask(&["Earth", "Chulak"].map(String::from)).unwrap();
    let into = played(vs, &|vs, _| vs.wormhole.as_ref().unwrap().clock.at > 0.0);
    let ride = played(vs, &|vs, _| vs.wormhole.as_ref().unwrap().clock.at > 2.0);
    assert!(into.0 > 0.5 && into.1 > -70.0, "going in: {into:?}");
    assert!(ride.0 > 1.0 && ride.1 > into.1.max(-45.0), "the ride: {ride:?}, after {into:?}");
    vs.trip().unwrap().clock.plays = false;
    assert_eq!(played(vs, &|_, k| k > 40).0, 0.0, "held, silent");
    let c = &mut vs.trip().unwrap().clock;
    (c.plays, c.pace) = (true, 1);
    assert_eq!(played(vs, &|_, k| k > 40).0, 0.0, "slower, silent");
    vs.shown = Shown::World;
    assert!(played(vs, &|_, k| k > 40).0 > 0.1, "the world again");
    let _ = std::fs::remove_file(&file);
}

/// A group of its numbers saved is the game's from then on, that group alone: the others stay as they are tried. An editor opened after starts from what was saved.
#[test]
fn a_group_is_saved_alone() {
    let root = std::env::temp_dir().join(format!("ascended-way-{}", std::process::id()));
    let mut w = Wormhole::default();
    w.begins(&root);
    assert_eq!((w.game, w.tries()), (WAY, WAY), "nothing saved there: the code's");
    w.ask(&["Speed 30", "All is lines at 2", "Its streaks #80ccea"].map(String::from)).unwrap();
    w.saves(&root, "the tube");
    assert_eq!(w.note, Some(("the tube", true, "in the game once it is built again".into())));
    assert_eq!((w.game.numbers.speed, w.game.lines, w.tries().lines.all), (30.0, WAY.lines, 2.0), "the lines still only tried");
    let text = std::fs::read_to_string(root.join("saved/wormhole/the-tube.json")).unwrap();
    assert!(text.contains("\"speed\": 30.0") && text.contains("\"leans\": 24.0") && !text.contains("glow"), "{text}");
    w.saves(&root, "the place behind the water");
    let mut other = Wormhole::default();
    other.begins(&root);
    assert_eq!((other.tries(), other.refused.len()), (other.game, 0));
    assert_eq!((other.game.numbers.speed, other.game.lines), (30.0, WAY.lines));
    assert_eq!(ascended::wormhole::numbers::colour_of(&other.game.look, 1), [0x80, 0xcc, 0xea]);
    std::fs::remove_dir_all(&root).unwrap();
}

/// All of its tab stays in its column, however many groups come one under the other: past it, the figures beside the bars were cut.
#[test]
fn its_tab_is_no_wider_than_its_column() {
    use ascended::wormhole::numbers::{GROUPS, with};
    use egui::{Pos2, RawInput, Rect, vec2};
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut w = Wormhole::default();
    // (One of each group tried: the way back to the game's shown too.)
    GROUPS.iter().for_each(|g| w.asked.numbers = with(&w.asked.numbers, g.1[0].at, g.1[0].ends[1]));
    // (An order's words try them all: the eye's three bars, the lines', the place's.)
    w.ask(&["the eye at -5.5 1.7 -3.5", "All is lines at 2.55", "Its streaks #80ccea", "The water, edge on 2.5"].map(String::from)).unwrap();
    w.gate = true;
    for wide in [374.0, 460.0, 620.0] {
        let mut to = 0.0;
        for _ in 0..3 {
            let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(wide, 2400.0))), ..Default::default() };
            let mut out = ctx.run_ui(raw, |ui| {
                ui.set_max_width(wide);
                ascended::tools::wormhole::laid(ui, &mut w);
                to = ui.min_rect().width();
            });
            out.textures_delta.clear();
        }
        assert!(to <= wide + 0.5, "{to} wide in a column of {wide}");
    }
}
