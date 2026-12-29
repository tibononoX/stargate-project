//! The Model Viewer (docs/ascended-editor-plan/06-the-model-viewer.md): each model drawn alone before its backdrop, seen from its views, its parts
//! where they are asked.
#![allow(clippy::unwrap_used)]
use ascended::models::shown::Shown;
use ascended::models::{Model, kinds, plain};
use ascended::orbit::Aim;
use ascended::tools::models::{kept_of, shown_as};
use ascended::view::View;
use base::jobs::Pool;
use desk::card::Card;
use desk::told::{By, Told};

const SIZE: [u32; 2] = [640, 400];

struct Bench {
    card: Card,
    pool: Pool,
    reports: std::sync::Arc<desk::reports::Reports>,
    view: View,
    shown: Shown,
}
impl Bench {
    fn new() -> Option<Bench> {
        let (card, pool) = (Card::new(By::default()).ok()?, Pool::for_this_computer());
        let root = desk::files::root().unwrap();
        let reports = desk::reports::Reports::start(&std::env::temp_dir().join("ascended-tests"), &Told::default());
        let told = Told::of(["--world=3000", "--quiet", "--hour=12", "--now=0", "--clear"].into_iter().map(String::from)).unwrap();
        let at = Aim { at: [0.0, 0.0], high: 6.0, round: 0.0, lift: 0.2, far: 40.0 };
        let mut view = View::open(&card, &pool, (&told, &root), (SIZE, wgpu::TextureFormat::Rgba8Unorm), Some(at)).expect("a view");
        view.rect = Some([0, 0, SIZE[0], SIZE[1]]);
        let mut b = Bench { card, pool, reports, view, shown: Shown::default() };
        b.frames(20);
        b.view.flown.settled(&b.card, &b.pool, &mut b.view.scene).ok();
        Some(b)
    }
    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.shown.beat(&mut self.view);
            self.view.lit.unwrap().told(&mut self.view);
            let mut encoder = self.card.device.create_command_encoder(&Default::default());
            self.view.frame((&self.card, &self.pool, &self.reports), &mut encoder).unwrap();
            self.card.queue.submit([encoder.finish()]);
            self.view.sent();
        }
    }
    /// Its picture once its level is made and its edges are smooth, its first row the lowest.
    fn drawn(&mut self) -> Vec<u8> {
        self.shown.arrived();
        // (Its level of detail made on the pool meanwhile: waited for till something is there, some ten seconds at most; then for its edges.)
        let backdrop = self.view.backdrop.map(|c| (c * 255.0).round() as u8);
        for _ in 0..100 {
            self.frames(2);
            if self.picture().chunks_exact(4).any(|q| (0..3).any(|c| q[c].abs_diff(backdrop[c]) > 1)) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        for _ in 0..12 {
            self.frames(2);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        self.picture()
    }
    fn picture(&self) -> Vec<u8> {
        draw::pictures::read(&self.card.device, &self.card.queue, self.view.scene.picture()).unwrap()
    }
}

/// Each model is drawn alone, whole in its first view: the backdrop all round the picture's edge, the model in its middle; the views of a part all
/// show it.
#[test]
fn every_model_is_drawn_alone_before_its_backdrop() {
    // (A view is more than a test's own thread has room for.)
    std::thread::Builder::new().stack_size(8 << 20).spawn(each_model).expect("a thread").join().expect("passed");
}
fn each_model() {
    let Some(mut b) = Bench::new() else { return };
    drawn_over_its_ship(&mut b);
    let all = kinds(&b.view);
    println!("its things: {all:?}");
    assert!(all.iter().any(|k| k.0 == b.shown.kind) && all.iter().any(|k| forms::things::stone_of(k.0).is_none()), "{all:?}");
    // (A stone, and a stump, which its view leaves out with all that grows but for the one asked for.)
    let stump = world::numbers::remains::kind_of(forms::flora::remains::Form::Stump);
    assert!(all.iter().any(|k| k.0 == stump), "{all:?}");
    let first = b.shown.kind;
    for (model, kind) in Model::ALL.map(|m| (m, first)).into_iter().chain([(Model::Thing, stump)]) {
        b.shown.kind = kind;
        // (Its first view; of the jumper those that ask a part out too.)
        for (k, seen) in model.views().iter().enumerate() {
            if k > 0 && std::env::var("MODELS_SHOTS").is_err() && seen.asks == Default::default() {
                continue;
            }
            b.shown.look(model, k);
            let p = b.drawn();
            let backdrop = b.view.backdrop.map(|c| (c * 255.0).round() as u8);
            let empty = |x: u32, y: u32| (0..3).all(|c| p[((y * SIZE[0] + x) * 4) as usize + c].abs_diff(backdrop[c]) <= 1);
            let share = p.chunks_exact(4).filter(|q| (0..3).any(|c| q[c].abs_diff(backdrop[c]) > 1)).count() as f64 / f64::from(SIZE[0] * SIZE[1]);
            println!("{} · {}: {:.0} % of the picture", model.name(), seen.name, share * 100.0);
            if let Ok(to) = std::env::var("MODELS_SHOTS") {
                std::fs::write(std::path::Path::new(&to).join(format!("{model:?}-{k:02}.rgba")), &p).unwrap();
            }
            assert!(share > 0.005, "{} · {}: nothing there", model.name(), seen.name);
            if k == 0 {
                let [w, h] = SIZE;
                let edge = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)]));
                let there: Vec<_> = edge.filter(|&(x, y)| !empty(x, y)).collect();
                assert!(
                    there.is_empty(),
                    "{}: whole in its first view, nothing else drawn: {} px at its edge, the first {:?}",
                    model.name(),
                    there.len(),
                    &there[..there.len().min(3)]
                );
            }
        }
    }
}

/// What the Spaceship editor draws over a ship is where that ship is seen: the box round its hull, in the picture, holds all that is drawn of it and little more.
fn drawn_over_its_ship(b: &mut Bench) {
    use sim::craft::Craft;
    for of in sim::craft::ALL {
        let k = Model::of(of).views().iter().position(|v| v.name == "Its side").unwrap();
        b.shown.look(Model::of(of), k);
        let p = b.drawn();
        let backdrop = b.view.backdrop.map(|c| (c * 255.0).round() as u8);
        let mut seen = egui::Rect::NOTHING;
        for (i, _) in p.chunks_exact(4).enumerate().filter(|(_, q)| (0..3).any(|c| q[c].abs_diff(backdrop[c]) > 1)) {
            seen.extend_with(egui::pos2((i % SIZE[0] as usize) as f32, (SIZE[1] as usize - 1 - i / SIZE[0] as usize) as f32));
        }
        let hull = (of.spec().model)(0);
        let r = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(SIZE[0] as f32, SIZE[1] as f32));
        let drawn = ascended::ships::over::Drawn::of(ascended::ships::Page::Specs, of, b.shown.stands(&b.view).unwrap(), None);
        let mut over = egui::Rect::NOTHING;
        for c in 0..8 {
            let at = core::array::from_fn(|k| if c >> k & 1 == 0 { hull.lo[k] } else { hull.hi[k] });
            over.extend_with(drawn.at(at, r, &b.view).expect("before the eye"));
        }
        println!("{of:?}: seen {seen:?}, its box {over:?}");
        // (The Tel'tak's wings, out, are in its box; a jumper's pods, in, too.)
        assert!(over.expand(3.0).contains_rect(seen), "{of:?}: {seen:?} in {over:?}");
        assert!(over.width() < 1.25 * seen.width() && (of == Craft::Teltak || over.height() < 1.4 * seen.height()), "{of:?}: {seen:?} in {over:?}");
    }
}

/// How it is shown is kept and read again the same, within its bounds; every model has a first view and every thing a name.
#[test]
fn how_a_model_is_shown_is_kept() {
    let mut s = Shown::default();
    s.look(Model::Jumper, 17);
    (s.before, s.light, s.lamp, s.spins, s.kind) = (1, 1, [-40.0, 30.0], true, 24);
    let mut again = Shown::default();
    shown_as(&mut again, &kept_of(&s));
    assert_eq!(kept_of(&again), kept_of(&s));
    assert_eq!((again.model, again.view, again.ship), (s.model, s.view, s.ship), "its parts out as its view asks");
    shown_as(&mut again, &serde_json::json!({ "model": "none such", "before": 99, "light": -1, "lamp": [900.0, -5.0] }));
    assert_eq!((again.model, again.before, again.lamp), (Model::Jumper, 2, [180.0, 5.0]));
    assert!(Model::ALL.iter().all(|m| m.views()[0].name == "Aslant"));
    assert_eq!([2, 24].map(|k| plain(forms::things::name(k))), ["Rock 2", "Grey shrub"]);
}

/// The jumper's parts go where they are asked in their own time, and its views put out the part they show; its pods out, it is lifted off its
/// ground.
#[test]
fn the_jumper_s_parts_go_where_a_view_asks() {
    let mut s = Shown::default();
    let named = |name: &str| Model::Jumper.views().iter().position(|v| v.name == name).unwrap();
    s.look(Model::Jumper, named("A weapon bay, out"));
    assert_eq!(s.look_of_ship().weapons, 0.0, "not there at once");
    s.arrived();
    let l = s.look_of_ship();
    assert!(l.weapons == 1.0 && l.pods == 0.0 && l.turn == 0.0 && l.drive == 0.0, "{l:?}");
    s.look(Model::Jumper, named("A pod, out"));
    s.arrived();
    let l = s.look_of_ship();
    assert!(l.pods == 1.0 && l.weapons == 0.0 && l.drive == 1.0 && l.lift > sim::ship::STANDS, "{l:?}");
    s.look(Model::Jumper, named("Its ramp"));
    s.arrived();
    let l = s.look_of_ship();
    assert!(l.turn > 1.0 && l.pods == 0.0 && l.lift == sim::ship::STANDS, "{l:?}");
}
