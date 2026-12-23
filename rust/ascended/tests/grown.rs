//! The Nature Viewer's pages of what is grown as the trees are (docs/ascended-editor-plan/04-the-phases.md, A7, A12): its bamboos, and what climbs
//! its trees, shown on them, are the game's, its own or from the forms as tried.
use ascended::families::standing::row_of;
use ascended::families::trees::grown;
use forms::climbers::FORMS;
use forms::flora::culms::BAMBOO_FORMS;
use forms::species::{Build, Whole};
use world::saved::{CODE, Saved};
use world::worlds::{Facts, Mapped, Which};

/// The first of some worlds for which `of` gives something, and that.
fn first<T>(pool: &base::jobs::Pool, of: impl Fn(&Mapped) -> Option<T>) -> (Mapped, T) {
    let of = |seed: u32| {
        let m = Mapped::new(std::sync::Arc::new(Facts::new(Which::gate(seed)).expect("its facts")), world::map::crew::Crew(Some(pool)));
        of(&m).map(|t| (m, t))
    };
    [3000, 66].into_iter().chain(1..40).find_map(of).expect("one of forty worlds")
}

/// The bamboo's page on a world with one: its own form the world's own whole, nothing tried; from its form as tried, the game's maker's
/// (`trees_of_in`); each of the five forms grown, of its form, no two alike; rows of one, its seven ages, twelve of it.
#[test]
fn the_bamboo_page_grows_what_the_game_grows() {
    use ascended::families::bamboo::{read_in, whole_of};
    let pool = base::jobs::Pool::for_this_computer();
    let (m, r) = first(&pool, |m| read_in(m, &CODE).filter(|r| r.own.is_some()));
    let (form, own) = r.own.clone().expect("its own");
    let game = |s: &Saved| {
        let f = &m.facts;
        world::numbers::trees::trees_of_in(&m.map, world::numbers::own_forms::forms_of(f.seed), f.seed, (&f.env, &f.system, &f.body), s).expect("its trees").wholes
    };
    assert!(game(&CODE).contains(&own) && whole_of(&r, form) == own, "nothing tried, the world's own");
    let mut s = Saved::default();
    let name = world::numbers::family_rows::BAMBOO_NAMES[form as usize];
    assert!(s.lay("bamboo", name, &[("tall".into(), vec![40.0, 40.0])]).is_empty());
    let tried = read_in(&m, &s).expect("its bamboo");
    let whole = whole_of(&tried, form);
    println!("world {}: its {form:?} {:.1} m, {:.1} m tried", m.facts.seed, own.genes.tall, whole.genes.tall);
    assert!(game(&s).contains(&whole) && whole.genes.tall > own.genes.tall, "the game's, from the form as tried");
    let mut had: Vec<Whole> = Vec::new();
    for (name, f) in BAMBOO_FORMS {
        let w = whole_of(&r, f);
        assert!(matches!(w.build, Build::Culms { culms } if culms.form == f) && !had.contains(&w), "{name}: its form");
        let (facts, p) = grown(&w, 0, 2, r.world.gravity);
        assert!(facts.tall > 0.3 && !p.full.index.is_empty(), "{name}: {facts:?}");
        had.push(w);
    }
    let row = |shown| row_of(&own, shown, (2, 5)).iter().map(|w| (w.at, w.age, w.tree)).collect::<Vec<_>>();
    assert_eq!(row(0), [(0, 2, 5)]);
    assert_eq!(row(1), (0..7).map(|a| (a, a, 5)).collect::<Vec<_>>());
    assert_eq!(row(2), (0..12).map(|k| (k, 2, 5 + k as u32)).collect::<Vec<_>>());
}

/// The climbers' page on a world whose trees carry some: each of them, on the tree it is first shown on, the one the game made for that tree, its
/// share the world's; tried, the game's maker's; every form of the nine laid on a tree adds to its bare wood, all of it on a tree shown laden.
#[test]
fn the_climbers_page_shows_what_the_game_grows() {
    use ascended::families::climbers::read_in;
    let pool = base::jobs::Pool::for_this_computer();
    let (m, r) = first(&pool, |m| read_in(m, &CODE).filter(|r| r.trees.iter().any(|t| t.whole.matter.climbers.is_some())));
    let its: Vec<usize> = (0..FORMS.len()).filter(|k| r.trees.iter().any(|t| t.carries(FORMS[*k]).is_some())).collect();
    println!("world {}: {:?} on {} kinds of tree", m.facts.seed, its.iter().map(|k| FORMS[*k].name()).collect::<Vec<_>>(), r.trees.len());
    let wholes = m.trees().expect("its trees").wholes;
    for t in &r.trees {
        assert!(r.own && wholes.contains(&t.whole) && !t.name.is_empty(), "the world's own trees");
    }
    let mut s = Saved::default();
    for k in &its {
        let on = r.host(*k);
        assert_eq!(r.trees[on].carries(FORMS[*k]), Some(r.climber(*k, on)), "{}: the game's", FORMS[*k].name());
        assert!(s.lay("climbers", FORMS[*k].name(), &[("load".into(), vec![1.0, 1.0])]).is_empty());
    }
    let tried = read_in(&m, &s).expect("its trees");
    for k in &its {
        let on = tried.host(*k);
        assert_eq!(tried.trees[on].carries(FORMS[*k]), Some(tried.climber(*k, on)), "{}: the game's, tried", FORMS[*k].name());
        assert!(tried.climber(*k, on).load >= r.climber(*k, on).load, "carried by more");
    }
    for (k, f) in FORMS.iter().enumerate() {
        let on = r.host(k);
        let mut bare = r.trees[on].whole.clone();
        bare.matter.climbers = None;
        let (laden, alone) = (grown(&r.dressed(k, on, true), 0, 3, r.world.gravity).1, grown(&bare, 0, 3, r.world.gravity).1);
        // (What climbs is laid as materials 64 to 68, each corner with its own number, at its most where a tree is shown laden.)
        let own =
            |p: &forms::mesh::packed::Packed| p.full.corners.chunks_exact(20).filter(|c| (64..=68).contains(&c[11])).map(|c| i16::from_le_bytes([c[6], c[7]])).collect::<Vec<_>>();
        let (with, without) = (own(&laden), own(&alone));
        assert!(!with.is_empty() && without.is_empty(), "{} on {}: laid on it alone", f.name(), r.trees[on].name);
        assert!(with.iter().all(|k| *k > 32_600), "{}: all of it shown, whatever its tree draws", f.name());
    }
}
