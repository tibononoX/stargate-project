//! The page round the game, read as text: what it says to a browser that cannot play, and the words of its address that are its own.
use std::path::Path;

fn page(name: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("page").join(name)).expect("the page's file")
}

#[test]
fn firefox_and_a_browser_without_webgpu_are_told_so() {
    let js = page("page.js");
    assert!(js.contains("/firefox|fxios/i.test(navigator.userAgent)"), "Firefox is known");
    assert!(js.contains("runs in Chromium browsers for now"), "Firefox is told");
    assert!(js.contains("if (firefox) {") && js.find("if (firefox) {") < js.find("load()"), "nothing is loaded in Firefox");
    assert!(js.contains("!navigator.gpu") && js.contains("has no WebGPU"), "a browser without WebGPU is told");
}

#[test]
fn the_page_s_own_words_are_not_the_game_s() {
    let js = page("page.js");
    assert!(js.contains("const OWN = ['faults', 'play'];"));
    assert!(js.contains(".filter(([k]) => !OWN.includes(k))"), "what the game is told leaves them out");
}

#[test]
fn the_server_serves_wasm_as_wasm_and_stays_in_its_folder() {
    let s = page("serve.mjs");
    assert!(s.contains("'.wasm': 'application/wasm'"), "streamed compilation needs its type");
    assert!(s.contains("if (!file.startsWith(root)) return res.writeHead(403).end();"));
    assert!(s.contains("'127.0.0.1'"), "this computer alone");
}
