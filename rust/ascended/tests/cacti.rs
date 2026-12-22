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
