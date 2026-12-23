//! The Nature Viewer's cacti (docs/ascended-editor-plan/04-the-phases.md, A6): the column cacti it grows are the game's.
use ascended::families::cacti::{read, whole_of};
use ascended::families::trees::grown;
use forms::age::AGES;
use forms::flora::ribbed::COLUMN_FORMS;
use forms::species::Build;

/// A world's own column cactus, grown by the viewer, is the cactus the game's pool grows: the same whole, the same mesh corner by corner on its
/// world's gravity. Every one of the five forms grows on it at each of its seven ages, of its form, its own world's seed; another form is another
/// cactus.
#[test]
fn the_viewer_s_cacti_are_the_game_s() {
    let pool = base::jobs::Pool::for_this_computer();
    let mut seen = 0;
    for seed in [6, 66, 1, 2, 3, 4, 5, 7, 8, 9, 10] {
        let facts = std::sync::Arc::new(world::worlds::Facts::new(world::worlds::Which::gate(seed)).expect("its facts"));
        let mapped = world::worlds::Mapped::new(facts, world::map::crew::Crew(Some(&pool)));
        let Some(r) = read(&mapped) else { continue };
        let Some((form, own)) = r.own.clone() else { continue };
        let trees = mapped.trees().expect("its trees");
        let at = trees.wholes.iter().position(|w| w.seed == own.seed && w.genes == own.genes).expect("its own column among its species");
        let game = forms::mesh::tree::made_in(&trees.wholes[at], 0, AGES[2], trees.world.gravity).packed();
        let (f, ours) = grown(&whole_of(&r, form), 0, 2, r.world.gravity);
        assert!(ours.full.corners == game.full.corners && ours.full.index == game.full.index, "world {seed}: not the game's column");
        println!("world {seed}: its own {form:?}, {:.1} m, {} triangles", f.tall, f.triangles[0]);
        let mut tops = Vec::new();
        for (name, other) in COLUMN_FORMS {
            let whole = whole_of(&r, other);
            assert!(matches!(whole.build, Build::Ribbed { ribbed } if ribbed.form == other), "world {seed}: {name} is another form");
            for (k, age) in AGES.iter().enumerate() {
                let (f, p) = grown(&whole, 0, k, r.world.gravity);
                assert!(f.tall > 0.1 && f.triangles[0] > 50 && !p.full.index.is_empty(), "world {seed}: {name} at {age:?}: {f:?}");
            }
            tops.push(grown(&whole, 0, 2, r.world.gravity).0.tall);
        }
        assert!(tops.iter().enumerate().all(|(k, t)| tops[..k].iter().all(|o| o != t)), "world {seed}: two forms of one height {tops:?}");
        seen += 1;
        if seen == 2 {
            break;
        }
    }
    assert!(seen > 0, "no world of these with a column cactus of its own");
}

/// The viewer's low cacti: the four forms, the world's own where it has the form (seed 1), another of each at another seed; each its model; one,
/// twelve of it, the four forms, a cholla's four plants or its five ways of growing laid out with room between them, twelve at the heights it stands at
/// in the world. A cholla grows in the way asked, the world's own in its own.
#[test]
fn the_viewer_s_low_cacti_are_the_world_s_and_stand_apart() {
    use ascended::families::cacti_low::{SHOWN, WAYS, lows_of, shown_of, ways_of};
    use ascended::families::little::{Show, laid_out};
    let pool = base::jobs::Pool::for_this_computer();
    let facts = std::sync::Arc::new(world::worlds::Facts::new(world::worlds::Which::gate(66)).expect("its facts"));
    let mapped = world::worlds::Mapped::new(facts, world::map::crew::Crew(Some(&pool)));
    let r = read(&mapped).expect("world 66 grows");
    assert!(!r.low.is_empty(), "world 66 has low cacti of its own");
    let (own, other) = (lows_of(&r, 0, None), lows_of(&r, 1, None));
    assert_eq!(own.len(), 4);
    for k in &r.low {
        assert!(own.contains(k), "its own {:?} shown as the game makes it", k.form);
        assert!(!other.contains(k), "another seed, another {:?}", k.form);
    }
    for (i, k) in own.iter().enumerate() {
        assert_eq!(k.form, forms::flora::cacti::LOW_FORMS[i].1);
        assert!(!k.made().full.is_empty() && k.tall > 0.0 && k.wide > 0.0, "{:?}", k.form);
    }
    let ways = ways_of(&r, 0);
    assert!(ways.iter().enumerate().all(|(i, k)| k.cholla.is_some_and(|c| c.habit == i)), "each way asked, in its place");
    assert!(r.low.iter().filter(|k| k.cholla.is_some()).all(|k| ways.contains(k)), "the world's own in its own way");
    assert!(lows_of(&r, 1, Some(3))[2] == ways_of(&r, 1)[3] && lows_of(&r, 1, Some(3))[1] == other[1], "a way asked is the cholla's alone");
    for chosen in 0..4 {
        for (nth, many) in [1, 12, 4, 4, 5].into_iter().enumerate().take(shown_of(chosen)) {
            let (shown, own) = (SHOWN[nth].1, if nth == WAYS { &ways } else { &own });
            let laid = laid_out(own, chosen, shown);
            assert_eq!(laid.len(), many);
            for (a, (ka, pa, sa, _)) in laid.iter().enumerate() {
                let half = |k: usize, s: f64| 0.5 * own[k].wide * s / own[k].tall;
                for (kb, pb, sb, _) in &laid[..a] {
                    let apart = (pa[0] - pb[0]).hypot(pa[1] - pb[1]);
                    assert!(apart > half(*ka, *sa) + half(*kb, *sb), "{chosen} {shown:?}: two overlap");
                }
                if shown == Show::Twelve {
                    let k = &own[*ka];
                    assert!(*sa >= k.sized[0] - 1e-9 && *sa <= k.sized[0] + k.sized[1] + 1e-9, "a height it stands at");
                }
            }
        }
    }
}

/// The cacti's page makes what the game makes from the forms as tried: the world's cacti from forms as tried are its own maker's (`trees_of_in`), its
/// own column and low ones among them, another form grown from the same tables; the world's own, nothing tried; under each form of its list, that form's numbers.
#[test]
fn the_cacti_page_makes_what_the_game_makes() {
    use ascended::families::cacti::read_in;
    use ascended::families::cacti_low::lows_of;
    use forms::flora::ribbed::ColumnForm;
    let pool = base::jobs::Pool::for_this_computer();
    let mapped = world::worlds::Mapped::new(std::sync::Arc::new(world::worlds::Facts::new(world::worlds::Which::gate(66)).expect("world 66")), world::map::crew::Crew(Some(&pool)));
    let own = read(&mapped).expect("world 66 grows");
    let same = read_in(&mapped, &world::saved::CODE).expect("world 66 grows");
    assert!(own.own == same.own && own.low == same.low, "nothing tried, the world's own");
    let mut tried = world::saved::Saved::default();
    assert!(tried.lay("column-cacti", "woolly column", &[("tall".into(), vec![6.0, 9.0])]).is_empty());
    assert!(tried.lay("column-cacti", "saguaro", &[("stems".into(), vec![3.0, 5.0])]).is_empty());
    assert!(tried.lay("low-cacti", "cholla", &[("parts".into(), vec![30.0, 50.0])]).is_empty());
    let r = read_in(&mapped, &tried).expect("world 66 grows");
    let f = &mapped.facts;
    let forms = world::numbers::own_forms::forms_of(66);
    let game = world::numbers::trees::trees_of_in(&mapped.map, forms, 66, (&f.env, &f.system, &f.body), &tried).expect("its trees");
    let woolly = whole_of(&r, ColumnForm::Woolly);
    assert!(game.wholes.contains(&woolly), "its own column, the game's from the forms as tried");
    let before = whole_of(&own, ColumnForm::Woolly).genes.tall;
    println!("its woolly column {before:.1} m, {:.1} m tried taller", woolly.genes.tall);
    assert!(woolly.genes.tall > before);
    let lows = lows_of(&r, 0, None);
    assert!(game.low.iter().all(|k| lows.contains(k)), "its own low ones, the game's from the forms as tried");
    let seed = r.own.as_ref().map_or(r.seed, |o| o.1.seed);
    let want = forms::species::Want::a(forms::species::Sort::Ribbed);
    let saguaro = forms::flora::ribbed::whole_in(seed, &r.place, &r.world, want, Some(ColumnForm::Saguaro), &tried.columns);
    assert!(whole_of(&r, ColumnForm::Saguaro) == saguaro, "another form from the same tables");
    // (Its list: the five columns, then the four low ones, each its own recipe.)
    let things: Vec<&str> = (0..9).map(ascended::families::cacti::Cacti::thing).map(|(f, k)| ascended::families::recipes::things_of(f)[k]).collect();
    assert_eq!(things, ["saguaro", "cardon", "organ pipe", "tree cactus", "woolly column", "barrel", "globes", "cholla", "pads"]);
}
