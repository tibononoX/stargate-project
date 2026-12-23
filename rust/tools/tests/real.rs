use std::path::Path;

use tools::docs::checked;
use tools::tree::Tree;

/// This very tree: its pages, its limits, its laws.
#[test]
fn the_tree_as_it_stands_holds() {
    let tree = Tree::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..")).expect("read");
    if let Err(wrong) = checked(&tree) {
        panic!("{wrong}");
    }
}
