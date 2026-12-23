//! The namer every family names its own by (`forms::names::named`; the plant maker, 2026-12-22: "lay it out so other families can add their
//! own names later").
use forms::names::{Family, PLAINEST, Told, named};

fn told(genus: u32, traits: &[(&'static str, &'static str)]) -> Told {
    Told { genus, ending: "ora", noun: "wood", traits: traits.iter().enumerate().map(|(k, (l, p))| (*l, *p, 1.0 - 0.1 * k as f64)).collect() }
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
