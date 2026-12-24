//! The Nature Viewer's pages in one tab (`ascended::families::nature`; the owner, 2026-12-22: "Yes, one place"), turned on the card.
use ascended::families::nature::{Nature, Side};
use ascended::tab::{Host, Tab};
use ascended::view::View;
use ascended::views::Views;
use base::jobs::Pool;
use desk::card::Card;
use desk::told::{By, Told};

/// Each page turned to shows its own in the one view, wherever the last one had sent the eye: the grass, laid in whole, the eye down where it
/// grows, far from the gate; the four low cacti by the gate, on the card; the trees' row, dressed; a mushroom from near, the eye down by it, the world's
/// grass out of its way; the stones' five; the bushes' five; a climber's twelve trees, each turned its own way; the bamboo; the grass again where it was. What was tried on a page is
/// still tried after the others.
#[test]
fn a_page_turned_to_shows_its_own() {
    // (On as much stack as the editor's own thread has, `build.rs`: a test's has a quarter, which two worlds' views have outgrown.)
    let runs = std::thread::Builder::new().stack_size(8 << 20).spawn(each_page).expect("a thread");
    if let Err(e) = runs.join() {
        std::panic::resume_unwind(e);
    }
}
fn each_page() {
    let (Ok(card), pool) = (Card::new(By::default()), Pool::for_this_computer()) else { return };
    let root = desk::files::root().expect("its files");
    let reports = desk::reports::Reports::start(&std::env::temp_dir().join("ascended-tests"), &Told::default());
    let told = Told::of(["--world=66", "--quiet", "--hour=12", "--now=0"].into_iter().map(String::from)).expect("told");
    let aim = ascended::orbit::Aim { at: [0.0, 0.0], high: 6.0, round: 0.0, lift: 0.2, far: 40.0 };
    let open = |orbit| View::open(&card, &pool, (&told, &root), ([64, 64], wgpu::TextureFormat::Rgba8Unorm), orbit).expect("a world");
    let mut views = Views::new(open(None));
    views.trees = Some(open(Some(aim)));
    let ctx = egui::Context::default();
    ui::look::set(&ctx);

    // (A pass of the tab, then a frame of its view, as the editor runs them; till it is so, a minute at most.)
    let mut nature: Option<Nature> = None;
    let mut until = |views: &mut Views, what: &str, to: Option<Side>, so: &dyn Fn(&View) -> bool| {
        let (from, mut to) = (std::time::Instant::now(), to);
        loop {
            let mut toast = None;
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                let mut host = Host { views: &mut *views, pool: &pool, toast: &mut toast, keyed: true, ctx: &ctx, root: &root, front: ascended::tabs::Which::Nature };
                let kept = serde_json::json!({
                    "page": "Grass", "shows": "Its ages", "cacti": { "form": 7, "shown": 2 }, "stones": { "form": 0, "shown": 3 }, "climbers": { "shown": 2 },
                    "recipes": { "tried": { "low-cacti": { "cholla": { "parts": [30.0, 50.0] } } } },
                });
                let n = nature.get_or_insert_with(|| Nature::opened(&mut host, Some(&kept)));
                if let Some(page) = to.take() {
                    n.turned(&mut host, page);
                }
                n.ui(ui, &mut host);
                assert_eq!(n.unsaved(), 1, "{what}: the cholla tried, on every page");
            });
            out.textures_delta.clear();
            let v = views.trees.as_mut().expect("its view");
            v.rect = Some([0, 0, 64, 64]);
            let mut encoder = card.device.create_command_encoder(&Default::default());
            v.frame((&card, &pool, &reports), &mut encoder).expect("a frame");
            card.queue.submit([encoder.finish()]);
            v.sent();
            if so(v) {
                println!("{what}: {:.1} s", from.elapsed().as_secs_f64());
                return;
            }
            assert!(from.elapsed().as_secs() < 60, "{what}: not in a minute");
        }
    };
    let eye = |v: &View| v.orbit.as_ref().map(|o| (o.away(), o.asked.far)).expect("a viewer's");
    let grass = |v: &View| v.sown.given() && eye(v) == (true, ascended::families::grass::IN_GRASS.far);
    until(&mut views, "the grass where it grows", None, &grass);
    let cacti = |v: &View| !eye(v).0 && v.flown.shown_kinds().len() == 4 && v.flown.over.under.chart.at_gate && eye(v).1 != 8.0;
    until(&mut views, "the cacti by the gate", Some(Side::Cacti), &cacti);
    let trees = |v: &View| !eye(v).0 && v.stood.told(0).is_some() && v.stood.waits().is_none();
    until(&mut views, "the trees' row", Some(Side::Trees), &trees);
    // (What is small: five kinds on the card, the eye let within a metre of it and of its ground, no grass over it.)
    let small = |v: &View| !eye(v).0 && v.flown.shown_kinds().len() == 5 && v.orbit.as_ref().is_some_and(|o| o.close) && v.stood.waits().is_none();
    let near = |v: &View| small(v) && eye(v).1 < 1.5 && !v.grown.grass && v.flown.high() < 1.0;
    until(&mut views, "a mushroom from near", Some(Side::Mushrooms), &near);
    until(&mut views, "the stones", Some(Side::Stones), &|v: &View| small(v) && eye(v).1 > 1.5);
    until(&mut views, "the bushes", Some(Side::Bushes), &small);
    let stood = |n: usize| move |v: &View| !v.orbit.as_ref().is_some_and(|o| o.close) && (0..n).all(|k| v.stood.told(k).is_some()) && v.stood.waits().is_none();
    until(&mut views, "a climber's twelve trees", Some(Side::Climbers), &stood(12));
    until(&mut views, "the bamboo", Some(Side::Bamboo), &stood(1));
    until(&mut views, "the grass again", Some(Side::Grass), &grass);
}
