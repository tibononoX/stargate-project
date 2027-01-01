//! What a page needs of the game's sources, read as text: no card is opened.
use std::path::Path;

/// What waits for the card, and where it may: runs of our own that are no page's, and what a page does another way.
const WAITS: [&str; 6] = ["wait_indefinitely", "PollType::Wait", "pictures::read", "read_layer(", "read_layer_at(", "read_layers_at("];
const MAY: [&str; 17] = [
    // Runs with no window: timed, pictured, flown for the tests.
    "desk/src/bench.rs", "desk/src/live.rs", "desk/src/pops.rs", "desk/src/tour.rs", "desk/src/flown.rs", "desk/src/views/alone.rs",
    // A driven copy's pictures: a page's are its browser's.
    "desk/src/driven/pictured.rs",
    // Waited for on a computer alone, and asked for in a page.
    "desk/src/canopy.rs",
    // What waits, and what the tests alone ask of the scene.
    "draw/src/pictures.rs", "draw/src/globed.rs", "draw/src/rings.rs", "draw/src/afar.rs", "draw/src/weather_map.rs", "draw/src/by_itself.rs", "draw/src/ran.rs",
    // A card given up, waited for so that what it held is gone before the next is asked for: in a page the wait returns at once, and the browser lets go of it.
    "desk/src/card.rs",
    // A copy with no screen, held back by its card as a window is by its pictures: a page always has its canvas.
    "desk/src/window/screen.rs",
];

fn sources(folder: &Path, to: &mut Vec<(String, String)>) {
    for f in std::fs::read_dir(folder).expect("a folder").map(|f| f.expect("a file").path()) {
        if f.is_dir() {
            sources(&f, to);
        } else if f.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&f).expect("its text");
            to.push((f.display().to_string().replace('\\', "/").replacen("../", "", 1), text.split("#[cfg(test)]").next().unwrap_or_default().to_string()));
        }
    }
}

/// A page cannot wait for its card: what it asks for comes between two frames, so what is waited for is never there, and nothing says so (its far
/// woods were greener than a computer's, their colours never read: 2026-12-23). Ask, and take it once it has come (`draw::pictures::Asked`).
#[test]
fn nothing_of_the_game_waits_for_the_card() {
    let mut all = Vec::new();
    for folder in ["../desk/src", "../draw/src"] {
        sources(Path::new(folder), &mut all);
    }
    let waits = |text: &str| text.lines().any(|l| !l.trim_start().starts_with("//") && WAITS.iter().any(|w| l.contains(w)));
    let met: Vec<&str> = all.iter().filter(|(_, text)| waits(text)).map(|(name, _)| name.as_str()).collect();
    let wrong: Vec<&&str> = met.iter().filter(|name| !MAY.contains(name)).collect();
    assert!(wrong.is_empty(), "these wait for the card, which a page cannot: {wrong:?}");
    let gone: Vec<&&str> = MAY.iter().filter(|name| !met.contains(name)).collect();
    assert!(gone.is_empty(), "these wait no more: out of the list with them: {gone:?}");
}
