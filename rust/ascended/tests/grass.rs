//! The Nature Viewer's grass page shows the world's own kinds as the game makes them (their numbers: `families.rs`; the owner,
//! 2026-12-22: "I want a tool to explore grass variation, make it part of the tree viewer, that we can rename "Nature Viewer" from now on").
#![allow(clippy::unwrap_used)]
use ascended::families::sown::block;
use base::bytemuck::{Zeroable, bytes_of};
use world::given::World_;

/// In the view, one kind alone: every cover's first slot it at every summer, the others empty, it under every wood, the kinds' own numbers
/// kept; nothing asked, the world's own block whole.
#[test]
fn the_view_shows_a_kind_alone() {
    let mut own = World_::zeroed();
    for (i, v) in own.grassKinds_.iter_mut().enumerate() {
        v.x = i as f32;
    }
    for v in &mut own.grassSlots_ {
        (v.x, v.y, v.z, v.w) = (2.0, 0.5, 10.0, 20.0);
    }
    let w = block(own, Some(3));
    for (i, v) in w.grassKinds_.iter().enumerate() {
        assert_eq!(v.x, i as f32, "row {i}");
    }
    for (s, v) in w.grassSlots_.iter().enumerate() {
        let want = if s % 4 == 0 { [4.0, 1.0, -100.0, 100.0] } else { [0.0; 4] };
        assert_eq!([v.x, v.y, v.z, v.w], want, "slot {s}");
    }
    assert!(w.grassShade_.iter().all(|v| [v.x, v.y, v.z, v.w] == [4.0; 4]), "it under every wood");
    assert_eq!(bytes_of(&block(own, None)), bytes_of(&own), "nothing asked: its own whole");
}

/// The grass page's pictures stand upright: each tuft's blades thickest at its foot, at the bottom of its picture (forms keeps them bottom row
/// first, as the card reads them; read from the top, the tufts hung from the top: the plant maker, 2026-12-22).
#[test]
fn the_grass_page_s_pictures_stand_upright() {
    use forms::grass::{HIGH, KINDS, PER_KIND, WIDE, card_pictures};
    let kinds = forms::grass::todays();
    let own = card_pictures(&kinds, 0, PER_KIND);
    let sheet = ascended::families::grass::sheet(&kinds[0], &own);
    let (pixels, wide) = (sheet.pixels(), sheet.resolution()[0]);
    let ground = pixels[0];
    for ring in 0..KINDS.len() {
        // (A band of the picture: how many of its pixels are not the bare ground.)
        let grown = |rows: std::ops::Range<usize>| rows.flat_map(|y| (0..WIDE).map(move |x| (ring * HIGH + y) * wide + x)).filter(|&k| pixels[k] != ground).count();
        let (top, foot) = (grown(0..HIGH / 4), grown(HIGH - HIGH / 4..HIGH));
        assert!(foot > top, "ring {ring}: {foot} pixels grown at its foot, {top} at its top");
    }
}

/// The grass page's pictures are coloured as the cards are: by the kind's own green under its star (`Grass::green`), its tint (how far that is
/// from its cover's green) no longer (the plant maker's 2218ea2c, 2026-12-22).
#[test]
fn the_grass_page_s_pictures_take_the_kind_s_own_green() {
    use forms::grass::{PER_KIND, card_pictures};
    let kinds = forms::grass::todays();
    let own = card_pictures(&kinds, 0, PER_KIND);
    let sheet = |g: &forms::grass::genes::Grass| ascended::families::grass::sheet(g, &own).pixels().to_vec();
    let was = sheet(&kinds[0]);
    let tinted = forms::grass::genes::Grass { tint: [3.0, 0.2, 0.2], ..kinds[0] };
    assert_eq!(sheet(&tinted), was, "its tint changes nothing on the page");
    let red = forms::grass::genes::Grass { green: [0.8, 0.05, 0.05], ..kinds[0] };
    let reds = sheet(&red);
    let redder = was.iter().zip(&reds).filter(|(a, b)| b.r() > a.r() && b.g() < a.g()).count();
    assert!(redder > was.len() / 20, "its own green coloured them: {redder} of {} redder", was.len());
}
