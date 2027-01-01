//! What is known of what is in hand in WHERE TO GO, told on a screen at the glass's other side (rust/docs/systems/the-jumpers-hud-displays.md; the owner,
//! 2026-12-26: "When highlighting one of the destination entries, it should show informations about the body on a screen on the right of the HUD"): its name,
//! what it is, itself in small, its figures as the star map tells them. The key that goes right puts it away and brings it back.
use core::fmt::Write;

use rules::bodies::{BodyWorld, Role, SystemBodies, SystemBody};
use rules::moons::MoonSurface;
use rules::sky::BodyAir;
use rules::stars::StellarKind;
use rules::system::PlanetKind;

use super::super::come;
use super::super::hand::{Hand, Kind, Look, P2, Say, mix, soft};
use super::super::sheet::ship_spine;
use super::super::small::Ball;
use super::{Near, Of, Row, State, length, options, words};
use crate::hud_painter::{AMBER, BLUE, CYAN, GREEN, PALE, WHITE, Words};
use crate::hud_places::distance;
use crate::hud_signs::Sign;

/// So many figures of one at the most, two on a line.
pub(super) const FIGURES: usize = 10;
/// Its name, what it is, the middle of its picture, its first figures and how far each two are under the last; how wide it is: points.
const NAME: f64 = 206.0;
const WHAT: f64 = 222.0;
const PICTURE: f64 = 282.0;
const FIRST: f64 = 356.0;
const EACH: f64 = 23.0;
const WIDE: f64 = 232.0;
/// What an option does: its first line, how far each is under the last, how large.
const TOLD: f64 = 250.0;
const LINE: f64 = 17.0;
const SMALL: f64 = 12.0;
/// How far into its half of the line a figure is, past its sign.
const PAST: f64 = 14.0;
/// A figure: its sign, what that says where the cursor is on it, itself.
pub(super) type Figure = (Option<Sign>, &'static str, Words);

/// What is known of a body for good: its kind, how it looks in small, its name and its fact; what it is, its figures.
#[derive(Clone, Copy)]
pub struct Known {
    pub kind: Kind,
    pub ball: Ball,
    pub name: Words,
    pub fact: Words,
    what: Words,
    figures: [Figure; FIGURES],
}
fn air(a: BodyAir) -> &'static str {
    match a {
        BodyAir::None => "no air",
        BodyAir::Thin => "thin air",
        BodyAir::Earthlike => "Earth-like air",
        BodyAir::Thick => "thick air",
        BodyAir::Hazy => "a haze",
        BodyAir::Giant | BodyAir::IceGiant => "no ground",
    }
}
/// What is said of a body: what it is of, its air, its pull or its moons; and all its figures. Once a world.
pub fn known(all: &SystemBodies, b: &SystemBody, name: &str) -> Known {
    let world = b.world.as_ref().map(BodyWorld::world);
    let giant = b.planet.as_ref().filter(|p| p.kind.giant()).map(|p| (p.kind, p.moons));
    let ball = match (b.role, b.surface, giant, world.map(|w| w.air)) {
        (Role::Star, ..) => Ball::Star,
        (_, _, Some(_), _) => Ball::Gas,
        (_, Some(MoonSurface::Ice), ..) => Ball::Ice,
        (_, None, _, Some(BodyAir::Earthlike | BodyAir::Thick)) => Ball::World,
        _ => Ball::Rock,
    };
    let is = ui::body_kind(b);
    let mut fact = Words::default();
    let _ = match (giant, world) {
        _ if b.role == Role::Star => write!(fact, "{is}"),
        (Some((kind, moons)), _) => {
            let of = if kind == PlanetKind::IceGiant { "ice giant" } else { "gas" };
            write!(fact, "{of} · {moons} moon{}", if moons == 1 { "" } else { "s" })
        }
        (None, Some(w)) => write!(fact, "{} · {:.*} g", air(w.air), ui::pull_decimals(w.gravity), w.gravity),
        (None, None) => Ok(()),
    };
    let mut what = Words::default();
    let mut letters = is.chars();
    let first = letters.next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    let rings = world.is_some_and(|w| w.rings.is_some());
    let _ = write!(what, "{first}{}{}", letters.as_str(), if rings { " · rings" } else { "" });
    let mut k = Known {
        kind: match b.role {
            Role::Star => Kind::Star,
            Role::Planet => Kind::Planet,
            Role::Moon => Kind::Moon,
        },
        ball,
        name: words(name),
        fact,
        what,
        figures: [(None, "", Words::default()); FIGURES],
    };
    let mut n = 0;
    let mut put = |sign: Sign, label: &'static str, said: core::fmt::Arguments<'_>| {
        if n < FIGURES {
            (k.figures[n].0, k.figures[n].1) = (Some(sign), label);
            let _ = k.figures[n].2.write_fmt(said);
            n += 1;
        }
    };
    if let Some(s) = &b.star {
        // (A black hole has no ground of its own that shines: only its disc.)
        if s.kind != StellarKind::BlackHole || s.disc == Some(true) {
            let mut w = Words::default();
            w.grouped(s.temperature);
            put(Sign::Warmth, if s.kind == StellarKind::BlackHole { "How hot its disc is" } else { "How hot it is" }, format_args!("{} K", w.as_str()));
        }
        put(Sign::Across, "How wide it is", format_args!("{} km", thousands(2.0 * ui::body_radius_km(b)).as_str()));
        put(Sign::Mass, "Its mass", format_args!("{:.2} suns", s.mass));
        put(Sign::Light, "The light it gives", format_args!("{:.3} suns", s.luminosity));
        put(Sign::Age, "How old it is", format_args!("{:.1} billion y", s.age));
        put(Sign::Planets, "Its planets", format_args!("{}", all.bodies.iter().filter(|p| p.role == Role::Planet && p.parent.as_ref().is_none_or(|of| *of == b.id)).count()));
        return k;
    }
    if let Some(o) = &b.orbit {
        let mut w = Words::default();
        distance(o.distance * rules::heavens::AU_M, &mut w);
        let moon = b.role == Role::Moon;
        put(Sign::Far, if moon { "How far from its planet" } else { "How far from its star" }, format_args!("{}", w.as_str()));
        let round = if moon { "How long once round" } else { "Its year" };
        if o.days < 730.0 { put(Sign::Round, round, format_args!("{:.1} days", o.days)) } else { put(Sign::Round, round, format_args!("{:.1} years", o.days / 365.25)) }
    }
    if b.gate {
        put(Sign::Day, "Its day", format_args!("{:.1} h", sim::clock::day_hours(all.env.day.minutes)));
    } else if let Some(w) = world {
        match w.day {
            Some(h) => put(Sign::Day, "Its day", format_args!("{h:.1} h")),
            None => put(Sign::Day, if b.role == Role::Moon { "One face always to its planet" } else { "One side always dark" }, format_args!("locked")),
        }
    }
    put(Sign::Across, "How wide it is", format_args!("{} km", thousands(2.0 * ui::body_radius_km(b)).as_str()));
    if let Some(w) = world {
        put(Sign::Pull, "Its gravity", format_args!("{:.*} g", ui::pull_decimals(w.gravity), w.gravity));
        match (&w.atmosphere, w.air) {
            (Some(a), BodyAir::Thin | BodyAir::Earthlike | BodyAir::Thick | BodyAir::Hazy) => put(Sign::Air, "Its air", format_args!("{:.2} bar", a.pressure)),
            (_, BodyAir::None) => put(Sign::NoAir, "No air", format_args!("")),
            // (No ground under it to tell it at.)
            _ => {}
        }
        put(Sign::Warmth, if giant.is_some() { "How warm its cloud tops are" } else { "How warm it is" }, format_args!("{:.0} °C", w.temperature));
        if let Some(why) = &w.people {
            let lives = why.is_empty();
            put(if lives { Sign::People } else { Sign::NoPeople }, if lives { "People could live there" } else { "No one lives there without help" }, format_args!(""));
        }
    }
    let moons = all.bodies.iter().filter(|m| m.parent.as_ref() == Some(&b.id)).count() + b.small as usize;
    if moons > 0 {
        put(Sign::Moons, "Its moons", format_args!("{moons}"));
    }
    k
}
fn thousands(v: f64) -> Words {
    let mut w = Words::default();
    w.grouped(v);
    w
}

/// The middle of its picture: its corner's, laid there in place of beside the list.
pub fn picture() -> P2 {
    [ship_spine(PICTURE) - 0.5 * WIDE, PICTURE]
}
/// Whether a point of the sheet is where it lies.
pub fn covers([x, y]: P2) -> bool {
    y > 180.0 && y < foot(FIGURES) + 10.0 && x < ship_spine(y) + 20.0 && x > ship_spine(y) - WIDE - 20.0
}
/// Where it lies, a box round it: points.
pub fn round() -> [f64; 4] {
    let end = foot(FIGURES);
    [ship_spine(end) - WIDE - 14.0, 180.0, ship_spine(186.0) + 14.0, end + 8.0]
}
fn foot(figures: usize) -> f64 {
    FIRST + EACH * figures.div_ceil(2) as f64
}
/// Where a figure's sign is, by its number.
fn cell(i: usize) -> P2 {
    let y = FIRST + EACH * (i / 2) as f64;
    [ship_spine(y) - WIDE + 6.0 + if i.is_multiple_of(2) { 0.0 } else { 0.5 * WIDE }, y]
}
/// Behind it.
pub fn behind(h: &mut Hand<'_>, v: f64) {
    h.pane([188.0, foot(FIGURES)], &|y| [ship_spine(y) - WIDE - 12.0, ship_spine(y) + 4.0], super::super::said(v), 17.0);
}
/// What is known of what a row is: what that is, its figures; none, nothing.
pub(super) fn figures(s: &State, r: &Row, n: &Near<'_>) -> Option<(Words, [Figure; FIGURES])> {
    if let Of::Body(id) = r.of {
        return s.known.get(id as usize).map(|k| (k.what, k.figures));
    }
    let mut own = [(None, "", Words::default()); FIGURES];
    let sea = n.here.from.sea;
    (own[0].0, own[0].1) = (Some(Sign::High), if sea.is_some() { "How high over the sea" } else { "How high it is" });
    own[0].2.grouped(length(r.at) - n.here.from.radius - sea.unwrap_or(0.0));
    // (Not where its own line has it: nothing twice.)
    let _ = own[0].2.write_str(" m");
    if r.fact.as_str().ends_with(own[0].2.as_str()) {
        own[0].0 = None;
    }
    Some((r.fact, own))
}
/// It, so far out, the cursor there if it is: what the row in hand is (its picture is `laid.rs`'s). What a sign says is told where the cursor is on it, in the
/// place of what the body is.
pub fn about(h: &mut Hand<'_>, s: &State, r: &Row, (v, on): (f64, Option<P2>), n: &Near<'_>) {
    let Some((what, figures)) = figures(s, r, n) else { return };
    let many = figures.iter().take_while(|f| f.0.is_some()).count();
    let there = |i: usize| on.is_some_and(|p| p[0] > cell(i)[0] - 10.0 && p[0] < cell(i)[0] + 0.5 * WIDE - 12.0 && (p[1] - cell(i)[1]).abs() < 0.5 * EACH);
    let pointed = (0..many).find(|i| there(*i));
    framed(h, r, (pointed.map_or(what.as_str(), |i| figures[i].1), foot(many) - 8.0), v, |h| {
        for (i, (sign, _, said)) in figures.iter().enumerate().take(many) {
            let (Some(sign), [x, y], lit) = (*sign, cell(i), pointed == Some(i)) else { continue };
            let colour = match sign {
                Sign::People => GREEN,
                Sign::NoPeople => AMBER,
                _ if lit => WHITE,
                _ => CYAN,
            };
            h.alpha(come(v, (i / 2) as f64, FIGURES / 2), |h| {
                h.sign([x, y], sign, &Look::of(colour, 1.3).glow(2.0), 1.0);
                h.word([x + PAST, y + 4.3], said.as_str(), &Say::of(12.5, WHITE));
            });
        }
    });
}
/// The screen itself, so far out: its line down to its end, the name of what is in hand, what is said under it, then what `rest` lays.
fn framed(h: &mut Hand<'_>, r: &Row, (what, end): (&str, f64), v: f64, rest: impl FnOnce(&mut Hand<'_>)) {
    let u = soft(v);
    h.moved([18.0 * (1.0 - u), 0.0], |h| {
        h.alpha(u, |h| {
            const N: usize = 32;
            let end = mix(190.0, end, u);
            let points: [P2; N] = core::array::from_fn(|k| {
                let y = mix(186.0, end, k as f64 / (N - 1) as f64);
                [ship_spine(y), y]
            });
            h.line_by(&points, &Look::of(BLUE, 1.8), &|k| ((end + 4.0 - points[k][1]) / 44.0).clamp(0.0, 1.0));
            h.mark([left(NAME), NAME - 5.5], r.kind, WHITE, 1.2, (1.0, 4.0));
            h.word([left(NAME) + 19.0, NAME], r.name.as_str(), &Say::of(17.0, WHITE));
            h.word([left(NAME) + 19.0, WHAT], what, &Say::of(12.0, CYAN));
            rest(h);
        });
    });
}
fn left(y: f64) -> f64 {
    ship_spine(y) - WIDE + 6.0
}
/// A type on the filter's page: whether it is listed.
pub(super) fn listed(ticked: bool) -> &'static str {
    if ticked { "In the list" } else { "Left out of the list" }
}
pub fn of_type(h: &mut Hand<'_>, r: &Row, ticked: bool, v: f64) {
    framed(h, r, (listed(ticked), TOLD), v, |_| {});
}
/// One of the jumper's options (its number, what it is now): what it does, in a few short lines.
pub fn option(h: &mut Hand<'_>, r: &Row, (k, now): (usize, u8), v: f64) {
    let o = &options::ALL[k];
    let end = TOLD + LINE * o.told.len() as f64 + 20.0;
    framed(h, r, (o.of[usize::from(now)], end), v, |h| {
        for (i, line) in o.told.iter().enumerate() {
            let y = TOLD + LINE * i as f64;
            h.alpha(come(v, i as f64, o.told.len()), |h| {
                h.word([left(y), y], line, &Say::of(SMALL, PALE));
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud_painter::Painter;

    /// Every body of several systems tells its figures, none cut short, none more than there is room for; and none of its words runs into another.
    #[test]
    fn every_body_tells_its_figures() {
        let mut p = Painter { letters: Some(ui::letters::made(&crate::hud::SIZES.map(|s| s as f32))), ..Painter::default() };
        p.begin(1.0);
        let (lens, _, _) = crate::hud::seated();
        let sheet = super::super::super::sheet::Sheet::flat(&lens, 1.0);
        let h = Hand::new(&mut p, &sheet);
        let wide = |w: &str, size: f64| h.wide(w, &Say::of(size, WHITE));
        let mut most = 0;
        for seed in [3000, 1, 7, 42, 114, 2024, 555, 90210] {
            let env = rules::environment::seeded_planet(seed);
            let b = rules::bodies::system_bodies(&rules::system::star_system(&env, seed), &env, seed);
            for x in &b.bodies {
                let k = known(&b, x, "Sgr 142083 4b");
                let many = k.figures.iter().take_while(|f| f.0.is_some()).count();
                most = most.max(many);
                assert!(many >= 5 && !k.what.as_str().is_empty(), "{}: {many} figures", x.id);
                for (sign, label, said) in &k.figures[..many] {
                    let says = !said.as_str().is_empty() || matches!(sign, Some(Sign::NoAir | Sign::People | Sign::NoPeople));
                    assert!(says && !label.is_empty(), "{}: {sign:?} says nothing", x.id);
                    let (figure, name) = (wide(said.as_str(), 12.5) + PAST + 14.0, wide(label, 12.0) + 25.0);
                    assert!(figure < 0.5 * WIDE && name < WIDE, "{}: {label} {} is too long", x.id, said.as_str());
                }
            }
        }
        println!("{most} figures at the most");
        // (An option's lines, its name beside what it is in the list.)
        for o in &options::ALL {
            assert!(o.told.len() < 5 && o.told.iter().all(|l| wide(l, SMALL) < WIDE - 8.0), "{}: too long", o.name);
            assert!(o.of.iter().all(|w| wide(o.name, 16.0) + wide(w, 14.0) + 34.0 < super::super::WIDE), "{}: no room for what it is", o.name);
            assert!(wide(o.fact, 11.0) + 25.0 < super::super::WIDE, "{}", o.name);
        }
    }
}
