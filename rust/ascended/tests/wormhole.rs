//! The Wormhole Viewer (docs/ascended-editor-plan/11-the-wormhole-viewer.md), drawn in the World's picture on a card.
#![allow(clippy::unwrap_used)]
use ascended::views::{Shown, Views};
use base::jobs::Pool;
use desk::card::Card;
use desk::told::{By, Told};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// The tunnel is in the picture one sees, the view of another size since the world was last drawn in it (the bar takes the day's place, a row comes over it):
/// told to be there only once it is; the same at the same moment, another at another; then the world again, its own screens over it.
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
    let mut held = |vs: &mut Views, at: &str| {
        vs.want_wormhole().ask(&["Earth", "Chulak", at].map(String::from)).unwrap();
        let mut frames = 0;
        while !vs.trip().unwrap().settled() && frames < 400 {
            frame(vs, [384, 216]);
            frames += 1;
        }
        assert!(vs.trip().unwrap().settled(), "{at}: never seen");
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
    vs.shown = Shown::World;
    (0..3).for_each(|_| frame(&mut vs, [384, 216]));
    assert_eq!(vs.world.lent, Some(([384, 216], vs.world.flown.switches(), true)), "the world's own screens over it again");
    assert!(most(&read(&vs), &tunnel) > 40, "the world, not the tunnel");
}

/// All of its tab stays in its column, however many groups come one under the other: past it, the figures beside the bars were cut.
#[test]
fn its_tab_is_no_wider_than_its_column() {
    use ascended::wormhole::numbers::{GROUPS, with};
    use egui::{Pos2, RawInput, Rect, vec2};
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut w = ascended::wormhole::Wormhole::default();
    // (One of each group tried: the way back to the game's shown too.)
    GROUPS.iter().for_each(|g| w.asked.numbers = with(&w.asked.numbers, g.1[0].at, g.1[0].ends[1]));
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
