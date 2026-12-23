//! The numbers under the Nature Viewer's pages (docs/ascended-editor-plan/03-tabs.md §3, §4): what the grass's page shows is what the game makes
//! from the forms as tried; a bar moved is its row's number; what is tried is kept; a thing Saved is written whole and read again as the game
//! reads it.
use ascended::families::grass::made;
use ascended::families::recipes::{Recipes, moved};
use forms::grass::{HIGH, PER_KIND, WIDE, card_sizes, seen_of};
use world::numbers::grass::{FORM_ROWS, FORMS, NAMES, grass_with};
use world::saved::{CODE, Saved};
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

fn world_3000(pool: &base::jobs::Pool) -> Placed {
    let crew = || world::map::crew::Crew(Some(pool));
    Placed::new(std::sync::Arc::new(Mapped::new(std::sync::Arc::new(Facts::new(Which::gate(3000)).expect("world 3000")), crew())), Stand::Drawn, crew())
}

/// The grass's page's grass, its forms untouched, is the world's own as the game makes it, its kinds seen far off as measured on their pictures,
/// those pictures the card's; a form tried, the game's maker given the same forms makes the same, and that form's kinds alone are changed.
#[test]
fn the_grass_page_makes_what_the_game_makes() {
    let pool = base::jobs::Pool::for_this_computer();
    let p = world_3000(&pool);
    let own = p.mapped.grass().expect("world 3000's grass");
    let (g, sizes) = made(&p, &CODE.grass).expect("its grass");
    assert_eq!((g.kinds.clone(), g.slots, g.shade), (own.kinds.clone(), own.slots, own.shade), "the world's own");
    assert_eq!(sizes, card_sizes(&own.kinds), "its pictures the card's");
    let each = WIDE * HIGH * 4 * PER_KIND;
    for (k, kind) in own.kinds.iter().enumerate() {
        assert_eq!(g.seen[k], seen_of(kind, &sizes[0][k * each..(k + 1) * each]), "kind {k} seen as measured");
    }
    // (Laid in the view's block whole, its grass is the game's block's, seen as the game first has it.)
    let mut first = g.clone();
    first.seen = vec![[[1.0, 0.0]; 3]; first.kinds.len()];
    let (many, kinds, slots, shade) = first.rows();
    let game = p.mapped.numbers();
    let mut bare = game;
    bare.grassMany_ = 0.0;
    for v in bare.grassKinds_.iter_mut().chain(bare.grassSlots_.iter_mut()).chain(bare.grassShade_.iter_mut()) {
        (v.x, v.y, v.z, v.w) = (0.0, 0.0, 0.0, 0.0);
    }
    let laid = ascended::families::sown::laid(bare, Some(&(many, kinds.to_vec(), slots.to_vec(), shade.to_vec())));
    let rows = |w: &world::given::World_| -> Vec<[f32; 4]> { w.grassKinds_.iter().chain(&w.grassSlots_).chain(&w.grassShade_).map(|v| [v.x, v.y, v.z, v.w]).collect() };
    assert_eq!((laid.grassMany_, rows(&laid)), (game.grassMany_, rows(&game)), "the game's block");
    // (Tall bunches tried a third taller: the game's maker given those forms makes the same; its kinds alone taller.)
    let k = NAMES.iter().position(|n| *n == "tall bunches").expect("a form");
    let mut tried = Saved::default();
    let [lo, hi] = FORMS[k].tall;
    assert!(tried.lay("grass", NAMES[k], &[("tall".into(), vec![lo * 1.3, hi * 1.3])]).is_empty());
    let began = std::time::Instant::now();
    let (t, _) = made(&p, &tried.grass).expect("its grass");
    println!("made again and painted in {:.2} s", began.elapsed().as_secs_f64());
    let f = &p.mapped.facts;
    let world = forms::place::TreeWorld::of(&f.env, &f.system, &f.body);
    let game = grass_with(&p.mapped.map, &world::numbers::covers::covers_of(&p.mapped.map), f.seed, &world, &tried.grass).expect("the game's");
    assert_eq!((t.kinds.clone(), t.slots), (game.kinds, game.slots), "the game's maker, the same forms");
    let of: Vec<usize> = (0..own.kinds.len()).filter(|j| own.form_of_kind(*j, f.seed) == Some(k)).collect();
    assert!(!of.is_empty(), "world 3000 has tall bunches");
    for j in 0..own.kinds.len() {
        let taller = t.kinds[j].tall > own.kinds[j].tall + 1e-9;
        assert_eq!(taller, of.contains(&j), "kind {j}: {} m, {} m before", t.kinds[j].tall, own.kinds[j].tall);
    }
}

/// A bar moved sets its row's number on its step within its ends, a range's other end pushed along; every row is one of the forms' numbers,
/// told in the Helpbook under the Nature Viewer's page, each family's, the only tab with any.
#[test]
fn the_grass_rows_are_its_maker_s_numbers() {
    assert_eq!(FORM_ROWS.map(|r| r.key), world::numbers::grass::Form::NUMBERS);
    let tall = FORM_ROWS[0];
    assert_eq!(moved(&tall, &[0.2, 0.5], 1, 0.0), vec![tall.ends[0], tall.ends[0]], "the most pulled below the least takes it along");
    assert_eq!(moved(&tall, &[0.2, 0.5], 0, 1.0), vec![tall.ends[1], tall.ends[1]]);
    let v = moved(&tall, &[0.2, 0.5], 0, 0.1234);
    assert!(tall.holds(&v) && v[1] == 0.5, "{v:?}");
    let stiff = FORM_ROWS.iter().find(|r| !r.range).expect("a row of one");
    assert!(stiff.holds(&moved(stiff, &[1.0], 0, 0.5)));
    // (The Helpbook's tables under the Nature Viewer's page: each family's rows, each its ends and its step; no other tab's.)
    use ascended::tabs::Which;
    let told: Vec<_> = Which::Nature.rows().into_iter().map(|(_, rows)| rows).collect();
    assert_eq!(told, world::saved::FAMILIES.map(|(f, _)| world::saved::rows_of(f)), "every family the game saves");
    assert!(told.iter().all(|r| !r.is_empty()) && Which::ALL.iter().filter(|w| **w != Which::Nature).all(|w| w.rows().is_empty()));
    let said = ascended::helpbook::row_said(&tall);
    assert!(said.starts_with(tall.help) && said.contains("From 0.01 to 2 m, by 0.005") && said.contains("a range"), "{said}");
}

/// A form Saved is written whole, on its rows' steps, its keys sorted, and read again as the game reads it (`desk::saved`), the others the code's;
/// written again the same, the file is the same.
#[test]
fn a_form_saved_is_read_again_as_the_game_reads_it() {
    let root = std::env::temp_dir().join(format!("ascended-saved-{}", std::process::id()));
    let mut tried = Saved::default();
    assert!(tried.lay("grass", "hay meadow", &[("tall".into(), vec![0.3001, 0.62]), ("stiff".into(), vec![1.43])]).is_empty());
    let to = ascended::saved::write(&root, "grass", "hay meadow", &tried).expect("written");
    assert!(to.ends_with("saved/grass/hay-meadow.json"), "{}", to.display());
    let text = std::fs::read_to_string(&to).expect("its file");
    let (read, refused) = ascended::saved::on_disk(&root);
    let again = ascended::saved::write(&root, "grass", "hay meadow", &read).expect("written again");
    let text_again = std::fs::read_to_string(&again).expect("its file");
    std::fs::remove_dir_all(&root).ok();
    assert!(refused.is_empty(), "{refused:?}");
    let keys: Vec<&str> = text.lines().filter_map(|l| l.trim().strip_prefix('"')?.split('"').next()).collect();
    assert!(keys.windows(2).all(|w| w[0] < w[1]) && keys.len() == 10, "{keys:?}");
    let k = NAMES.iter().position(|n| *n == "hay meadow").expect("a form");
    assert_eq!((read.grass[k].tall, read.grass[k].stiff), ([0.3, 0.62], 1.45), "on their steps");
    assert!((0..FORMS.len()).filter(|j| *j != k).all(|j| read.grass[j] == FORMS[j]), "the others the code's");
    assert_eq!(text, text_again);
}

/// Every cactus form Saved, all its numbers moved to their rows' ends, is read again as the game reads it: the same table, none refused.
#[test]
fn a_cactus_saved_is_read_again_as_the_game_reads_it() {
    let root = std::env::temp_dir().join(format!("ascended-saved-cacti-{}", std::process::id()));
    let mut tried = Saved::default();
    for (family, things) in world::saved::FAMILIES.iter().filter(|f| f.0 != "grass") {
        for thing in *things {
            let ends: Vec<(String, Vec<f64>)> =
                world::saved::rows_of(family).iter().map(|r| (r.key.to_string(), if r.range { r.ends.to_vec() } else { vec![r.ends[1]] })).collect();
            assert!(tried.lay(family, thing, &ends).is_empty(), "{family} {thing}");
            ascended::saved::write(&root, family, thing, &tried).expect("written");
        }
    }
    let there = |f: &str| root.join("saved").join(f).is_file();
    let named = there("column-cacti/organ-pipe.json") && there("low-cacti/pads.json");
    let (read, refused) = ascended::saved::on_disk(&root);
    std::fs::remove_dir_all(&root).ok();
    assert!(named && refused.is_empty(), "{refused:?}");
    assert!(tried != CODE && read == tried, "the same table");
}

/// What is tried and not saved is kept, by family and thing, tried again as it is opened again, and counted; no plant is made from it while a
/// bar is still moving. What the families' tabs kept, till they were one with the Nature Viewer (2026-12-22), is taken in with it.
#[test]
fn what_is_tried_is_kept_and_what_the_old_tabs_tried_is_taken_in() {
    let root = std::env::temp_dir().join(format!("ascended-tried-{}", std::process::id()));
    let mut r = Recipes::opened(&root, None);
    assert!(r.unsaved() == 0 && r.rested().is_some_and(|s| *s == CODE), "nothing saved nor tried, the code's");
    let row = &world::saved::rows_of("low-cacti")[0];
    r.tried(("low-cacti", 3), row, vec![0.5, 2.0]);
    assert!(r.unsaved() == 1 && r.is_tried(("low-cacti", 3)) && !r.is_tried(("low-cacti", 2)));
    assert!(r.rested().is_none(), "a bar still moving");
    let again = Recipes::opened(&root, Some(&r.kept()));
    assert!(again.unsaved() == 1 && again.rested().is_some_and(|s| s.lows[3].tall == [0.5, 2.0]), "tried again");

    let old = serde_json::json!({
        "Nature Viewer": { "page": "Cacti", "species": 4 },
        "Grass": { "thing": "hay meadow", "tried": { "hay meadow": { "tall": [0.3, 0.7] } } },
        "Column cacti": { "tried": { "cardon": { "stems": [2.0, 4.0] } } },
        "Low cacti": { "tried": {} },
    });
    let mut tabs = old.as_object().cloned().expect("tabs");
    ascended::families::nature::taken_in(&mut tabs);
    assert_eq!(tabs.keys().collect::<Vec<_>>(), ["Nature Viewer"], "one tab's now");
    let nature = &tabs["Nature Viewer"];
    assert!(nature["page"] == "Cacti" && nature["species"] == 4, "what it kept itself left as it was: {nature}");
    let r = Recipes::opened(&root, nature.get("recipes"));
    let k = NAMES.iter().position(|n| *n == "hay meadow").expect("a form");
    assert!(r.unsaved() == 2 && r.rested().is_some_and(|s| s.grass[k].tall == [0.3, 0.7] && s.columns[1].stems == [2, 4]), "{nature}");
}
