//! What a seat is called, and which one a name means.
use sim::craft::{ALL, Craft};
use sim::seated::{flies_from, pilot_of};

/// A place to sit by a name of its own: the game's own hint says the same of two.
pub fn seat(craft: Craft, k: usize) -> String {
    let Some(p) = craft.seats().get(k) else { return "no seat".into() };
    let (side, own) = (if p.hips[0] > 0.0 { "left" } else { "right" }, whose(craft));
    match k {
        _ if k == pilot_of(craft) => format!("{own}pilot's seat"),
        _ if flies_from(craft, k) => format!("{own}co-pilot's seat"),
        0..4 => format!("{own}{side} rear seat"),
        _ => format!("{own}{side} bench, {}", ["at the back", "in the middle", "at the front"][(k - 4) % 3]),
    }
}
/// How a thing of a ship's is begun to be named: the first's as its own hints say it ("the ramp"), another's by whose it is ("the Tel'tak's hatch").
pub fn whose(craft: Craft) -> String {
    if craft == ALL[0] { "the ".into() } else { format!("{}'s ", craft.spec().name) }
}
/// The one so named: the name whole, else the one that begins with it, else the one that has it.
pub fn pick<T: Copy>(all: &[(String, T)], what: &str) -> Result<T, String> {
    let bare = |s: &str| {
        let s = s.trim().to_lowercase();
        s.strip_prefix("the ").or(s.strip_prefix("its ")).unwrap_or(&s).to_string()
    };
    let want = bare(what);
    let of = |is: &dyn Fn(&str) -> bool| all.iter().filter(|(n, _)| is(&bare(n))).collect::<Vec<_>>();
    let found = [of(&|n| n == want), of(&|n| n.starts_with(&want)), of(&|n| n.contains(&want))].into_iter().find(|v| !v.is_empty()).unwrap_or_default();
    let names = |v: &[&(String, T)]| v.iter().map(|(n, _)| format!("\"{n}\"")).collect::<Vec<_>>().join(", ");
    match found[..] {
        [(_, thing)] => Ok(*thing),
        [] if all.is_empty() => Err(format!("no \"{what}\" here: neither the gate nor a ship is near")),
        [] => Err(format!("no \"{what}\" here: {}", names(&all.iter().collect::<Vec<_>>()))),
        _ => Err(format!("\"{what}\" is several: {}", names(&found))),
    }
}

/// The code a world of the show is known by beside its name, which what is said of it begins with: "P4X-636", Velona.
pub fn code(about: Option<&str>) -> Option<&str> {
    let first = about?.split_whitespace().next()?.trim_end_matches(['.', ',', ':']);
    let mut c = first.chars();
    (c.next() == Some('P') && c.next().is_some_and(|d| d.is_ascii_digit()) && first.contains('-')).then_some(first)
}
