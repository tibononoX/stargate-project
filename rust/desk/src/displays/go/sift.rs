//! What is listed in WHERE TO GO (rust/docs/systems/the-jumpers-hud-displays.md; the owner, 2027-01-01: "one single navigation tab, listing the whole system, and the POIs of the
//! planet you're on/close to only / That nav tab needs a filter option to tick/untick each types listed"): the types there are, each ticked or not on the filter's page; of the
//! places, the nearest few of each kind.
use world::tiles::sights::Kind as Sight;

use super::super::hand::Kind;

/// Each type, by its sign and its name, in the filter's order: a type's place here is its place in what is kept (`ui`'s `Game::unlisted`), so a new one goes last.
pub const ALL: [(Kind, &str); TYPES] = [
    (Kind::Gate, "Stargate"),
    (Kind::Mark, "Your marks"),
    (Kind::Star, "Stars"),
    (Kind::Planet, "Planets"),
    (Kind::Moon, "Moons"),
    (Kind::Place, "Volcanoes"),
    (Kind::Place, "Craters"),
    (Kind::Place, "Canyons"),
    (Kind::Place, "Peaks"),
    (Kind::Place, "Glaciers"),
    (Kind::Place, "Deltas"),
    (Kind::Place, "Fjords"),
    (Kind::Place, "Lakes"),
    (Kind::Place, "Salt flats"),
    (Kind::Place, "Hot springs"),
    (Kind::Place, "Caves"),
];
pub const TYPES: usize = 16;
pub const GATE: usize = 0;
pub const MARKS: usize = 1;
/// The filter's first row: all of them at once.
pub const EVERY: usize = TYPES;
pub const EVERY_NAME: &str = "All";

/// Which type a body is of.
pub fn of_body(k: Kind) -> usize {
    match k {
        Kind::Star => 2,
        Kind::Moon => 4,
        _ => 3,
    }
}
/// Which a place of the land is of.
pub fn of_sight(k: Sight) -> usize {
    match k {
        Sight::Burning | Sight::Volcano | Sight::Caldera => 5,
        Sight::Crater | Sight::Basin => 6,
        Sight::Canyon => 7,
        Sight::Peak => 8,
        Sight::Glacier => 9,
        Sight::Delta => 10,
        Sight::Fjord => 11,
        Sight::Lake | Sight::SaltLake | Sight::FrozenLake => 12,
        Sight::SaltFlat => 13,
        Sight::Springs => 14,
        Sight::Cave => 15,
    }
}
/// Whether a type is ticked, `off` being those that are not, a bit each; `EVERY`: whether all are.
pub fn ticked(off: u32, k: usize) -> bool {
    if k == EVERY { off == 0 } else { off & (1 << k) == 0 }
}
/// Those not ticked, one of them turned over; `EVERY`: all ticked, or, if all were, none.
pub fn turned(off: u32, k: usize) -> u32 {
    match (k, off) {
        (EVERY, 0) => (1 << TYPES) - 1,
        (EVERY, _) => 0,
        _ => off ^ (1 << k),
    }
}

/// How many of those listed each body of the system is under, whatever it goes round being listed or not.
#[derive(Default)]
pub struct Under([usize; 8]);
impl Under {
    /// The next in the system's order, `deep` under others, listed or not: how deep it is in the list, and how deep what is on it.
    pub fn next(&mut self, deep: usize, listed: bool) -> [usize; 2] {
        let k = deep.min(self.0.len() - 2);
        self.0[k + 1] = self.0[k] + usize::from(listed);
        [self.0[k], self.0[k + 1]]
    }
}

/// So many of one kind of place at the least, where there are that many: a coast's ten river mouths would hide its one volcano. So many at the most, few kinds being ticked.
pub const EACH: usize = 3;
pub const ALONE: usize = 12;
/// So many kinds of place at the most.
const KINDS: usize = 20;
/// The nearest of all, in their order; how many.
pub fn nearest<const N: usize>(all: impl Iterator<Item = (f64, usize)>) -> ([(f64, usize); N], usize) {
    let (mut near, mut many) = ([(f64::INFINITY, 0); N], 0);
    for q in all {
        if q.0 >= near[N - 1].0 {
            continue;
        }
        let i = near.partition_point(|n| n.0 <= q.0);
        near.copy_within(i..N - 1, i + 1);
        near[i] = q;
        many = (many + 1).min(N);
    }
    (near, many)
}
/// How far the nearest few of each kind of place are.
pub struct Few<K>([(Option<K>, [f64; ALONE]); KINDS]);
impl<K: Copy + PartialEq> Few<K> {
    pub fn of(all: impl Iterator<Item = (f64, K)>) -> Few<K> {
        let mut few = Few([(None, [f64::INFINITY; ALONE]); KINDS]);
        for (far, what) in all {
            let Some(kind) = few.0.iter_mut().find(|k| k.0.is_none_or(|k| k == what)) else { continue };
            kind.0 = Some(what);
            let i = kind.1.partition_point(|f| *f <= far);
            if i < ALONE {
                kind.1.copy_within(i..ALONE - 1, i + 1);
                kind.1[i] = far;
            }
        }
        few
    }
    /// How many of each are listed, where there is room for so many in all: the fewer kinds there are, the more.
    pub fn each(&self, room: usize) -> usize {
        (room / self.0.iter().filter(|k| k.0.is_some()).count().max(1)).clamp(EACH, ALONE)
    }
    /// Whether one so far is among the nearest `each` of its kind (a kind too many: it is).
    pub fn holds(&self, far: f64, what: K, each: usize) -> bool {
        self.0.iter().find(|k| k.0 == Some(what)).is_none_or(|k| far <= k.1[each - 1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each type has a place among those kept, each its own name; one turned over and back is as it was, all at once too.
    #[test]
    fn each_type_is_ticked_by_itself_and_all_at_once() {
        for k in 0..TYPES {
            assert!(ticked(0, k) && !ticked(turned(0, k), k) && !ticked(turned(0, k), EVERY));
            assert!((0..TYPES).filter(|j| *j != k).all(|j| ticked(turned(0, k), j)), "{}", ALL[k].1);
            assert_eq!(turned(turned(0, k), k), 0);
            assert!(ALL[..k].iter().all(|a| a.1 != ALL[k].1));
        }
        let none = turned(0, EVERY);
        assert!((0..TYPES).all(|k| !ticked(none, k)) && turned(none, EVERY) == 0 && turned(turned(0, 3), EVERY) == 0);
        assert_eq!([Kind::Star, Kind::Planet, Kind::Moon].map(|k| ALL[of_body(k)].0), [Kind::Star, Kind::Planet, Kind::Moon]);
        assert_eq!([Sight::Caldera, Sight::SaltLake, Sight::Cave].map(|k| ALL[of_sight(k)].1), ["Volcanoes", "Lakes", "Caves"]);
    }
    /// A moon whose planet is not listed stands under its star; the next planet's own where they were.
    #[test]
    fn what_is_left_out_leaves_no_gap() {
        let of = |listed: [bool; 5]| {
            let mut under = Under::default();
            [0, 1, 2, 1, 2].into_iter().zip(listed).map(|(deep, on)| under.next(deep, on)[0]).collect::<Vec<_>>()
        };
        assert_eq!(of([true; 5]), [0, 1, 2, 1, 2]);
        assert_eq!(of([true, false, true, true, true]), [0, 1, 1, 1, 2]);
        assert_eq!(of([false, false, true, false, true])[2], 0);
    }
    /// The nearest of many, in their order; fewer than there is room for, all of them.
    #[test]
    fn the_nearest_are_in_their_order() {
        let far = [5.0, 1.0, 9.0, 3.0, 7.0, 2.0];
        let of = |v: &[f64]| nearest::<4>(v.iter().copied().zip(0..));
        let (near, many) = of(&far);
        assert_eq!((many, near.map(|n| n.1)), (4, [1, 5, 3, 0]));
        assert_eq!(of(&far[..2]).1, 2);
    }
    /// Three of a kind at the most, the nearest of it.
    #[test]
    fn a_kind_of_place_does_not_fill_the_list() {
        let what = ["River mouth", "River mouth", "Volcano", "River mouth", "River mouth", "Lake"];
        let far = [1.0, 5.0, 9.0, 3.0, 2.0, 8.0];
        let few = Few::of(far.into_iter().zip(what));
        assert_eq!([0, 1, 2, 3, 4, 5].map(|k| few.holds(far[k], what[k], EACH)), [true, false, true, true, true, true]);
        // (Three kinds: eight of each have room in a list of 24; one alone, as many as are told of.)
        assert_eq!([few.each(24), Few::of([(1.0, "Cave")].into_iter()).each(24)], [8, ALONE]);
    }
}
