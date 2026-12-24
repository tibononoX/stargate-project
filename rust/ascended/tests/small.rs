//! The Nature Viewer's pages of small things (`ascended::families::small`: its mushrooms, its small plants, its stones, its bushes; docs/
//! ascended-editor-plan/04-the-phases.md, A8 to A11): what they stand is what the game makes, its own or from the forms as tried.
use ascended::families::bushes::Bushes;
use ascended::families::herbs::SmallPlants;
use ascended::families::little::{Little, Show, laid_out};
use ascended::families::mushrooms::Mushrooms;
use ascended::families::recipes::things_of;
use ascended::families::small::{Family, Made, SEEDS, made};
use ascended::families::stones::Stones;
use world::saved::{CODE, Saved};
use world::worlds::{Facts, Mapped, Which};

fn mapped(seed: u32, pool: &base::jobs::Pool) -> Mapped {
    Mapped::new(std::sync::Arc::new(Facts::new(Which::gate(seed)).expect("its facts")), world::map::crew::Crew(Some(pool)))
}

/// A family's page on a world: nothing tried, `game`'s own kinds, the first form theirs, its first seed the world's own kind whole; its next seeds
/// others, of the form asked; every form (and how it came) made, whether the world has it or not, its facts told; what is stood stands apart, twelve
/// from the least it stands at to the most.
fn holds<F: Family>(m: &Mapped, game: &[F::Kind]) -> (F::Read, Made<F::Kind>) {
    let (what, read, table) = (F::WHAT, F::read(m), F::table(&CODE));
    let of = (m.facts.seed, 0);
    let first = made::<F>(&read, table, None, of);
    assert!(first.own == game && !game.is_empty(), "{what}: nothing tried, the world's own");
    assert!(first.which == F::which(&game[0]) && first.kinds[0] == game[0], "{what}: the world's first, whole");
    assert!(first.kinds.len() == SEEDS as usize && (1..first.kinds.len()).all(|k| !first.kinds[..k].contains(&first.kinds[k])), "{what}: each seed another");
    for k in game {
        let shown = made::<F>(&read, table, Some(F::which(k)), of);
        let its = game.iter().find(|o| F::which(o) == F::which(k));
        assert!(Some(&shown.kinds[0]) == its, "{what}: its own of that form, as the game makes it");
    }
    for form in 0..things_of(F::FAMILY).len() {
        for second in 0..F::SECOND.map_or(1, |s| s.2.len()) {
            let shown = made::<F>(&read, table, Some((form, second)), of);
            assert!(shown.kinds.iter().all(|k| F::which(k) == (form, second)), "{what}: {form} {second} asked");
            assert!(shown.facts.iter().all(|(n, v)| !n.is_empty() && !v.is_empty() && !v.contains("NaN")), "{what}: {:?}", shown.facts);
            for (_, show) in F::SHOWN {
                let looks = if *show == Show::Looks { F::looks(&shown.kinds[0]) } else { Vec::new() };
                let laid = laid_out(if looks.is_empty() { &shown.kinds } else { &looks }, 0, *show);
                assert_eq!(
                    laid.len(),
                    match show {
                        Show::One => 1,
                        Show::Twelve => 12,
                        Show::Side => 5,
                        // (Two at the least of every rock.)
                        Show::Looks => looks.len().max(2),
                        Show::Forms => shown.kinds[0].forms(),
                    }
                );
                for (a, (ka, pa, sa, _)) in laid.iter().enumerate() {
                    assert!(*sa > 0.0, "{what}: a size");
                    let half = |k: usize, s: f64| 0.5 * shown.kinds[k].across(s);
                    let apart = |b: &(usize, [f64; 2], f64, f64)| (pa[0] - b.1[0]).hypot(pa[1] - b.1[1]) > half(*ka, *sa) + half(b.0, b.2);
                    assert!(laid[..a].iter().all(apart), "{what}: {form} {second} {show:?}: two overlap");
                }
                if *show == Show::Twelve {
                    let (least, most) = laid.iter().fold((f64::INFINITY, 0f64), |(l, m), k| (l.min(k.2), m.max(k.2)));
                    let ends = [0.0, 1.0].map(|s| shown.kinds[0].at(s));
                    assert!((least - ends[0]).abs() < 1e-9 && (most - ends[1]).abs() < 1e-9, "{what}: from its least to its most");
                }
            }
        }
    }
    (read, first)
}

/// World 3000's mushrooms, its small plants, its stones and its bushes: the pages' are the game's.
#[test]
fn the_small_pages_make_what_the_game_makes() {
    let pool = base::jobs::Pool::for_this_computer();
    let m = mapped(3000, &pool);
    let (_, mushrooms) = holds::<Mushrooms>(&m, &m.mushrooms());
    let (_, plants) = holds::<SmallPlants>(&m, &m.herbs().into_iter().map(|k| k.1).collect::<Vec<_>>());
    // (What has died back is said so for a part of its year, never all of it.)
    let gone = |k: &_| (0..48).filter(|i| SmallPlants::now(k, f64::from(*i) / 48.0).is_some()).count();
    let gone: Vec<usize> = plants.own.iter().map(gone).collect();
    assert!(gone.iter().any(|n| *n > 0) && gone.iter().all(|n| *n < 40), "{gone:?}");
    let (_, stones) = holds::<Stones>(&m, &m.stones());
    let (_, bushes) = holds::<Bushes>(&m, &m.bushes());
    println!("world 3000: {} mushrooms, {} small plants, {} stones, {} bushes", mushrooms.own.len(), plants.own.len(), stones.own.len(), bushes.own.len());
}

/// A form as tried: the page's own kinds are the game's maker's given the same forms (`mushrooms_in`, `herbs_in`, `stones_in`,
/// `shrubs_in`), that form's changed; its other seeds from the same numbers.
#[test]
fn a_small_form_tried_is_the_game_s_with_it() {
    let pool = base::jobs::Pool::for_this_computer();
    let m = mapped(3000, &pool);
    fn tried<F: Family>(m: &Mapped, key: &str, v: Vec<f64>) -> (F::Read, Saved, Made<F::Kind>, Made<F::Kind>) {
        let read = F::read(m);
        let of = (m.facts.seed, 0);
        let before = made::<F>(&read, F::table(&CODE), None, of);
        let mut s = Saved::default();
        assert!(s.lay(F::FAMILY, things_of(F::FAMILY)[before.which.0], &[(key.into(), v)]).is_empty());
        let after = made::<F>(&read, F::table(&s), Some(before.which), of);
        assert!(before.kinds.iter().zip(&after.kinds).all(|(a, b)| a != b), "{}: every seed of it made from them", F::WHAT);
        (read, s, before, after)
    }
    let (r, s, a, b) = tried::<Mushrooms>(&m, "cap", vec![0.2, 0.25]);
    assert!(b.own == forms::flora::fungi::mushrooms_in(3000, &r.grounds, &r.world, &s.fungi) && b.kinds[0].cap > a.kinds[0].cap, "the mushrooms");
    let (r, s, a, b) = tried::<SmallPlants>(&m, "tall", vec![3.0, 3.0]);
    assert!(b.own == forms::flora::herbs::herbs_in(3000, &r.grounds, &r.world, &s.herbs) && b.kinds[0].tall > a.kinds[0].tall, "the small plants");
    let (r, s, a, b) = tried::<Stones>(&m, "sheen", vec![1.0]);
    assert!(b.own == forms::rocks::kinds::stones_in(3000, &r.grounds, &s.rocks) && b.kinds[0] != a.kinds[0], "the stones");
    let (r, s, a, b) = tried::<Bushes>(&m, "tall", vec![7.0, 8.0]);
    assert!(b.own == forms::flora::shrubs::shrubs_in(3000, &r.grounds, &r.world, &s.shrubs) && b.kinds[0].tall > a.kinds[0].tall, "the bushes");
}
