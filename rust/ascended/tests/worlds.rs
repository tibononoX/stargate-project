//! What the Worlds tab offers to open in place (docs/ascended-editor-plan/02-the-program.md §3).
use ascended::editor::worlds::{bodies_of, place_of};
use world::worlds::{Body, Which};

/// The bodies of World 3000's system it lists each have ground, its gate's world among them, each once; a place is read as `--at` takes it.
#[test]
fn the_worlds_tab_lists_a_system_s_grounds_and_reads_a_place() {
    let bodies = bodies_of(3000);
    assert!(bodies.iter().any(|(_, w)| *w == Which::gate(3000)), "its gate's world: {bodies:?}");
    assert!(bodies.iter().any(|(_, w)| w.body != Body::Gate), "another of its worlds: {bodies:?}");
    for (k, (name, w)) in bodies.iter().enumerate() {
        assert!(world::worlds::Facts::new(*w).is_some(), "{name} has ground");
        assert!(bodies[..k].iter().all(|(_, v)| v != w), "{name} once");
    }
    assert_eq!(place_of("-45.952, -43.094"), Some([-45.952, -43.094]));
    assert_eq!(place_of("95, 0"), None, "no latitude past a pole");
    assert_eq!(place_of("3000"), None);
}
