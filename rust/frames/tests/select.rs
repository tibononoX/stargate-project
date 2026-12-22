//! What a click on tiles does to those chosen, as Windows' Explorer does: the rules alone, on tiles that are their own numbers.
use std::collections::BTreeSet;

use frames::select::{Clicks, Held};

/// Tiles 0 to 9, each its own item.
fn of(k: u64) -> Option<u64> {
    (k < 10).then_some(k)
}

fn set(a: &[u64]) -> BTreeSet<u64> {
    a.iter().copied().collect()
}

#[test]
fn a_click_ctrl_held_or_not_chooses_one_or_lets_it_go_the_others_kept() {
    let (mut c, mut chosen) = (Clicks::default(), BTreeSet::new());
    c.click(&mut chosen, 2, Held::No, of);
    c.click(&mut chosen, 5, Held::Ctrl, of);
    assert_eq!(chosen, set(&[2, 5]));
    c.click(&mut chosen, 2, Held::No, of);
    assert_eq!(chosen, set(&[5]));
    c.click(&mut chosen, 5, Held::Ctrl, of);
    assert_eq!(chosen, set(&[]));
}

#[test]
fn shift_chooses_the_run_from_the_last_tile_clicked_in_place_ctrl_shift_adds_it_either_lets_a_whole_run_go() {
    let (mut c, mut chosen) = (Clicks::default(), BTreeSet::new());
    c.click(&mut chosen, 8, Held::No, of);
    c.click(&mut chosen, 2, Held::No, of);
    c.click(&mut chosen, 4, Held::Shift, of);
    assert_eq!(chosen, set(&[2, 3, 4]), "in place of 8");
    c.click(&mut chosen, 0, Held::Shift, of);
    assert_eq!(chosen, set(&[0, 1, 2]), "from the same tile, 2, the other way");
    c.click(&mut chosen, 7, Held::Ctrl, of);
    c.click(&mut chosen, 9, Held::CtrlShift, of);
    assert_eq!(chosen, set(&[0, 1, 2, 7, 8, 9]), "added, from 7");
    c.click(&mut chosen, 8, Held::CtrlShift, of);
    assert_eq!(chosen, set(&[0, 1, 2, 9]), "all chosen: let go");
    c.click(&mut chosen, 0, Held::No, of);
    c.click(&mut chosen, 2, Held::Shift, of);
    assert_eq!(chosen, set(&[0, 1, 2]), "0 let go, then the run from it");
    c.click(&mut chosen, 2, Held::Shift, of);
    assert_eq!(chosen, set(&[]), "the same run again: let go");
    c.click(&mut chosen, 12, Held::Shift, of);
    assert_eq!(chosen, set(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]), "none past the last tile");
}

#[test]
fn a_double_click_undoes_its_first_click_and_a_run_starts_where_nothing_was_clicked_at_the_tile_itself() {
    let (mut c, mut chosen) = (Clicks::default(), set(&[1]));
    c.click(&mut chosen, 4, Held::Shift, of);
    assert_eq!(chosen, set(&[4]), "no tile clicked before: the run is the tile");
    c.click(&mut chosen, 6, Held::No, of);
    c.opened(&mut chosen, 6);
    assert_eq!(chosen, set(&[4]), "opened, chosen as before");
    c.click(&mut chosen, 8, Held::Shift, of);
    assert_eq!(chosen, set(&[6, 7, 8]), "a run starts at the tile opened");
    c.reset();
    c.click(&mut chosen, 3, Held::Shift, of);
    assert_eq!(chosen, set(&[3]));
}

#[test]
fn the_keys_held_are_read_as_ctrl_shift_or_both() {
    use egui::Modifiers;
    assert_eq!(Held::of(Modifiers::NONE), Held::No);
    assert_eq!(Held::of(Modifiers::CTRL), Held::Ctrl);
    assert_eq!(Held::of(Modifiers::COMMAND), Held::Ctrl);
    assert_eq!(Held::of(Modifiers::SHIFT), Held::Shift);
    assert_eq!(Held::of(Modifiers::CTRL | Modifiers::SHIFT), Held::CtrlShift);
}
