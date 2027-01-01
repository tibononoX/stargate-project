//! The namer every family names its own by (`forms::names::named`; the plant maker, 2026-12-22: "lay it out so other families can add their
//! own names later").
use forms::names::{Family, PLAINEST, Told, named};

fn told(genus: u32, traits: &[(&'static str, &'static str)]) -> Told {
    Told { own: genus, genus, ending: "ora", noun: "wood", traits: traits.iter().enumerate().map(|(k, (l, p))| (*l, *p, 1.0 - 0.1 * k as f64)).collect() }
}

/// Kin share a genus, each by its own trait; one not of their kin has another; each Latin name is one's alone, its genus a stem and its ending.
#[test]
fn kin_share_a_genus_each_by_its_own_trait() {
    let names = named(Family::Trees, &[told(4, &[("alba", "White")]), told(4, &[("alba", "White"), ("nigra", "Black")]), told(9, &[("alba", "White")])], 3000);
    let genus = |k: usize| names[k].latin.split_once(' ').map(|(g, _)| g.to_string()).unwrap_or_default();
    assert_eq!(genus(0), genus(1), "{names:?}");
    assert!(names[0].latin.ends_with(" alba") && names[1].latin.ends_with(" nigra"), "{names:?}");
    assert_eq!((names[0].plain.as_str(), names[1].plain.as_str()), ("White wood", "Black wood"));
    assert_ne!(genus(2), genus(0), "another kin, another genus: {names:?}");
    assert!(genus(0).ends_with("ora") && genus(0).starts_with(|c: char| c.is_uppercase()));
}

/// However many of one kin share one trait, or tell none, each is named, each Latin name its own: their genus taken, another.
#[test]
fn every_one_is_named_its_own_way() {
    let many: Vec<Told> = (0..40).map(|k| if k % 2 == 0 { told(1, &[("alba", "White")]) } else { told(1, &[]) }).collect();
    let names = named(Family::Trees, &many, 66);
    let latin: std::collections::HashSet<&String> = names.iter().map(|n| &n.latin).collect();
    assert_eq!((names.len(), latin.len()), (40, 40), "{names:?}");
    assert!(names[1].latin.ends_with(PLAINEST.0) && names[1].plain.starts_with(PLAINEST.1), "one that tells nothing: {:?}", names[1]);
}

/// A name hangs on no place in a list: told in another order, or with others put before it, each keeps its own.
#[test]
fn a_name_stays_whatever_is_put_before_it() {
    let one = |own: u32| Told { own, ..told(own % 3, &[("alba", "White"), ("nigra", "Black"), ("rosea", "Pink")]) };
    let all: Vec<Told> = [40, 7, 19, 300, 22, 61].map(one).into();
    let names = named(Family::Bushes, &all, 3000);
    let back: Vec<Told> = all.iter().rev().cloned().collect();
    let mut turned = named(Family::Bushes, &back, 3000);
    turned.reverse();
    assert_eq!(names, turned);
    // (One more, of a kin of its own: none of the others changes.)
    let more: Vec<Told> = std::iter::once(Told { own: 1, noun: "reed", ..told(9, &[("alba", "White")]) }).chain(all).collect();
    assert_eq!(named(Family::Bushes, &more, 3000)[1..], names[..]);
}

/// No two families can meet on a name: each has its own endings and its own nouns; no genus is a real one.
#[test]
fn no_family_takes_anothers_names() {
    use forms::flora::{herbs, shrubs};
    use forms::names::{REAL, STEMS, bushes, cacti, climbers, fungi, grass, trees};
    let sorts = |all: Vec<&'static str>| all.into_iter().collect::<std::collections::BTreeSet<_>>();
    let families = [
        sorts(trees::ENDINGS.into()),
        sorts(grass::ENDINGS.into()),
        sorts(cacti::FORMS.iter().map(|f| f.0).collect()),
        sorts(fungi::FORMS.iter().map(|f| f.0).collect()),
        sorts(bushes::ENDINGS.into()),
        sorts(herbs_endings()),
        sorts(climbers::FORMS.iter().flatten().map(|f| f.0).collect()),
    ];
    let mut genera = std::collections::HashSet::new();
    for (ending, stem) in families.iter().flatten().flat_map(|e| STEMS.iter().map(move |s| (e, s))) {
        assert!(genera.insert(format!("{stem}{ending}")), "{stem}{ending}: two families'");
    }
    assert!(REAL.iter().all(|r| genera.contains(&r.to_lowercase())), "each real one is one that could be drawn");
    let nouns: Vec<&str> = (shrubs::FORMS.iter().map(|f| bushes::of_form(f.1).1))
        .chain(herbs::FORMS.iter().filter_map(|f| forms::names::herbs::of_form(f.1)).map(|f| f.1))
        .chain(cacti::FORMS.iter().chain(&fungi::FORMS).chain(climbers::FORMS.iter().flatten()).map(|f| f.1))
        .collect();
    assert_eq!(nouns.iter().collect::<std::collections::HashSet<_>>().len(), nouns.len(), "a noun for each form");
}
fn herbs_endings() -> Vec<&'static str> {
    forms::names::herbs::ENDINGS.into()
}

/// A rock is named by its world, however its stones came; a colour has its word.
#[test]
fn a_rock_has_one_name_a_world() {
    use forms::names::{hues::hue_of, stones::name_of};
    use forms::rocks::families::Family as Rock;
    use forms::rocks::kinds::{Place, Stone, Way};
    let place = Place { mean: 10.0, half: 8.0, wets: 0.6, share: 0.2 };
    let one = |way| name_of(&Stone::of(5, (Rock::Plutonic, way), &place, (true, true)), [0.72, 0.52, 0.52], 3000);
    let (river, fallen) = (one(Way::River), one(Way::Fallen));
    assert!(river.latin == fallen.latin && river.latin.ends_with(" Granite"), "{river:?}");
    assert!(river.plain == "Pink granite river stone" && fallen.plain == "Pink granite scree", "{river:?} {fallen:?}");
    let words = [[0.95, 0.83, 0.16], [0.93, 0.92, 0.88], [0.25, 0.38, 0.85], [0.8, 0.14, 0.12], [0.1, 0.1, 0.1], [0.42, 0.27, 0.16]].map(|c| hue_of(c).plain);
    assert_eq!(words, ["Yellow", "White", "Blue", "Scarlet", "Black", "Brown"]);
}
