//! The Tree viewer grows what the game grows and saves nothing (docs/ascended-editor-plan/01-the-tree-viewer.md §9).
#![allow(clippy::unwrap_used)]
use ascended::families::trees::{GENES, grown};

/// A world's own species, grown by the viewer, is the tree the game's pool grows: the same mesh from the same species, tree and age.
#[test]
fn the_tree_viewer_grows_what_the_game_grows() {
    let pool = base::jobs::Pool::for_this_computer();
    let facts = std::sync::Arc::new(world::worlds::Facts::new(world::worlds::Which::gate(3000)).unwrap());
    let mapped = world::worlds::Mapped::new(facts, world::map::crew::Crew(Some(&pool)));
    let trees = mapped.trees().expect("World 3000 grows trees");
    let whole = &trees.wholes[0];
    let f = grown(whole, 0, 2);
    let game = forms::mesh::tree::made(whole, 0, forms::age::AGES[2]);
    assert_eq!(f.tall, game.tall);
    assert_eq!(f.triangles[0], game.tree.full.len() / (forms::mesh::STRIDE * 3));
    assert!(f.tall > 1.0 && f.triangles[0] > 100, "{f:?}");
}

/// Every number the viewer tries is one of its species', and moving it moves that number alone.
#[test]
fn every_number_tried_is_its_own() {
    let mut g = forms::species::Genes { tall: 1.0, wide: 2.0, ..bare() };
    for (name, of) in GENES.iter() {
        let before = g;
        *of(&mut g) += 1.0;
        assert_ne!(g, before, "{name}");
        assert_eq!(GENES.iter().filter(|(n, _)| n == name).count(), 1, "{name} once");
    }
}

fn bare() -> forms::species::Genes {
    serde_json::from_value(serde_json::json!({
        "tall": 0.0, "wide": 0.0, "base": 0.0, "foot": 0.0, "widest": 0.0, "under": 0.0, "over": 0.0, "flat": 0.0, "lead": 0.0, "angle": 0.0,
        "space": 0.0, "rise": 0.0, "riseSide": 0.0, "shed": 0.0, "stems": 1, "bottle": 0.0, "stilts": 0.0, "planks": 0.0, "wander": 0.0,
        "crook": 0.0, "lop": 0.0, "years": 0.0, "vigour": 0.0
    }))
    .unwrap()
}
