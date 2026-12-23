//! The things' numbers (`forms::things`): each its name, its size and its room; a plant's year between its four moments.
#![allow(clippy::unwrap_used)]
use forms::flora::year::{BLOOMS, Look, look_now, mean_leaf};
use forms::things::{KINDS, STONES, name, room, size_in, size_of, sized, stone_of};

/// Each number has a name of its own; its stones are told apart; all but the stones, whose sizes are their world's, have a size, and only what is big
/// takes room round it.
#[test]
fn each_number_has_its_name_and_size() {
    let names: std::collections::BTreeSet<&str> = KINDS.into_iter().collect();
    assert_eq!((names.len(), name(KINDS.len())), (KINDS.len(), ""));
    assert!((0..64).all(|k| stone_of(k).is_some() == STONES.contains(&k)) && STONES.iter().enumerate().all(|(n, k)| stone_of(*k) == Some(n)));
    for (k, kind) in KINDS.into_iter().enumerate() {
        let [least, more] = sized(k);
        assert_eq!(least > 0.0 && more > 0.0, stone_of(k).is_none(), "{kind}: {least} and {more} more");
        assert!(room(k).is_none_or(|r| (0.3..2.0).contains(&r) && least >= 0.3), "{kind}");
        assert!(size_of(k, 0) == least && (size_of(k, 127) - least - more).abs() < 1e-12 && size_of(k, 64) == size_in([least, more], 64), "{kind}");
    }
}
/// A year is its four moments, each blended into the next, round and round; its flowers keep their colour while they come and go; a plant with no leaf
/// has a green of its own.
#[test]
fn a_year_goes_through_its_four_moments() {
    let look = |k: f64, bloom: Option<f64>| Look { tone: [[k; 3], [0.5 * k; 3]], leaves: k, bloom: bloom.map(|b| (BLOOMS[0][1], b)), fruit: None, on_buds: bloom.is_some() };
    let year = [look(0.2, Some(0.4)), look(1.0, None), look(0.6, None), look(0.0, None)];
    for (k, l) in year.iter().enumerate() {
        for turn in [-1.0, 0.0, 3.0] {
            let now = look_now(&year, turn + 0.25 * k as f64);
            assert!((now.leaves - l.leaves).abs() < 1e-9 && (now.tone_b[0] - l.tone[1][0]).abs() < 1e-9 && (now.bloom[3] - l.bloom.map_or(0.0, |b| b.1)).abs() < 1e-9, "moment {k}, year {turn}");
        }
    }
    let half = look_now(&year, 0.125);
    assert!((half.leaves - 0.6).abs() < 1e-9 && (half.bloom[3] - 0.2).abs() < 1e-9 && half.bloom[..3] == BLOOMS[0][1]);
    assert_eq!((look_now(&year, 0.1).buds, look_now(&year, 0.2).buds), (1.0, 0.0));
    assert_eq!(mean_leaf(&[]), [0.3, 0.4, 0.2]);
}
