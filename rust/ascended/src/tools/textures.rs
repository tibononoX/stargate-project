//! The Texture Viewer's tab (docs/ascended-editor-plan/09-the-texture-viewer.md): which kind of ground the View shows, today's beside which
//! propositions, by which light, from how far, on what shape of ground, what of it.
use egui::RichText;
use ui::help::{Key, Page, Part, Verb};
use ui::look;

use crate::families::rows::{buttons, fact, number, pick, ticks};
use crate::tab::{Group, Host, Tab};
use crate::textures::Textures as Viewed;
use crate::textures::fallen::{FALLEN, SEASONS, lie};
use crate::textures::figures::{Face, Figures};
use crate::textures::kinds::{BY_HAND, FROM, KINDS, SHAPES, SHOWN, SIZES, STONES, THINGS, lands, lights};
use crate::textures::look::Eye;

pub struct Textures {
    /// How it was last shown: kept for next time.
    shown: serde_json::Value,
    /// Its figures' part open.
    open: bool,
}

/// How it is shown, as kept, by its words; and shown so again.
fn shown_of(t: &Viewed) -> serde_json::Value {
    let l = &t.look;
    serde_json::json!({
        "kind": KINDS[l.kind].name, "land": l.land.map(|c| lands().swap_remove(c)), "stone": l.stone.map(|k| STONES[k].0), "meets": l.meets.map(|k| KINDS[k].name), "border": l.border, "on": l.on.map(|k| THINGS[k].0), "much": l.much, "deep in": l.deep_in, "fell": l.fell.map(|k| FALLEN[k].0), "under": l.under, "season": l.season.map(|k| SEASONS[k]), "light": l.light, "sun": l.sun, "shape": l.shape,
        "shown": l.shown, "size": l.size, "edges": l.edges, "metre": l.metre, "grey": l.grey, "deep": l.deep,
        "eye": [l.eye.round, l.eye.lift, l.eye.far], "today": t.today, "out": t.out,
    })
}
fn shown_as(t: &mut Viewed, k: &serde_json::Value) {
    let l = &mut t.look;
    let kind = |n: &str| k.get(n).and_then(|v| v.as_str()).and_then(crate::textures::kinds::named);
    let one = |n: &str, of: usize| k.get(n).and_then(serde_json::Value::as_u64).map_or(0, |v| (v as usize).min(of - 1));
    let on = |n: &str, own: bool| k.get(n).and_then(serde_json::Value::as_bool).unwrap_or(own);
    let numbers = |n: &str| k.get(n).and_then(|v| serde_json::from_value::<Vec<f64>>(v.clone()).ok()).unwrap_or_default();
    (l.kind, l.meets) = (kind("kind").unwrap_or(l.kind), kind("meets"));
    l.land = k.get("land").and_then(|v| v.as_str()).and_then(|n| lands().iter().position(|c| c == n));
    l.stone = k.get("stone").and_then(|v| v.as_str()).and_then(|n| STONES.iter().position(|s| s.0 == n));
    l.border = k.get("border").and_then(serde_json::Value::as_f64).unwrap_or(l.border).clamp(BORDER[0], BORDER[1]);
    (l.light, l.shape, l.shown, l.size) = (one("light", lights().len()), one("shape", SHAPES.len()), one("shown", SHOWN.len()), one("size", SIZES.len()));
    l.on = k.get("on").and_then(|v| v.as_str()).and_then(|n| THINGS.iter().position(|t| t.0 == n));
    if let [small, large] = numbers("much")[..] {
        l.much = [small.clamp(0.0, 1.0), large.clamp(0.0, 1.0)];
    }
    l.deep_in = k.get("deep in").and_then(serde_json::Value::as_f64).unwrap_or(0.0).clamp(0.0, DEEP);
    l.fell = k.get("fell").and_then(|v| v.as_str()).and_then(|n| FALLEN.iter().position(|t| t.0 == n));
    l.under = k.get("under").and_then(serde_json::Value::as_f64).unwrap_or(1.0).clamp(0.0, 1.0);
    l.season = k.get("season").and_then(|v| v.as_str()).and_then(|n| SEASONS.iter().position(|s| *s == n));
    (l.edges, l.metre, l.grey, l.deep) = (on("edges", false), on("metre", false), on("grey", false), on("deep", true));
    if let [high, round] = numbers("sun")[..] {
        l.sun = [high.clamp(HIGH[0], HIGH[1]), round.rem_euclid(360.0)];
    }
    if let [round, lift, far] = numbers("eye")[..] {
        l.eye = Eye { round, lift: lift.clamp(0.03, 1.55), far: far.clamp(Eye::FAR[0], Eye::FAR[1]), at: [0.0; 2] };
    }
    t.today = on("today", true);
    t.out = k.get("out").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
    t.arrived();
}

/// How wide the border of two kinds is, m; how high the sun is set by hand, degrees.
const BORDER: [f64; 2] = [0.1, 8.0];
const HIGH: [f64; 2] = [3.0, 90.0];
/// How much deeper a ground may lie over what is laid on it, m, at the most.
const DEEP: f64 = 0.06;

impl Tab for Textures {
    const NAME: &'static str = "Texture Viewer";
    const GROUP: Group = Group::Tools;
    const HELP: Page = Page {
        about: "A piece of ground alone in the View, one kind at a time, drawn by the game's own rules: today's, beside propositions of the editor's own. It changes nothing in the game.",
        parts: &[
            Part { name: "Kind", does: "Which of the eleven kinds of ground the game paints, or ice, which it paints as snow today." },
            Part { name: "Colours of", does: "The land it is seen in: the game paints a kind in light and dark, and its colours are those of the land it lies in, of the world opened. To begin with, a land where the kind is much of the ground." },
            Part { name: "Its stone", does: "Which of the six stones a world may be made of: it changes how rock breaks and wears, the shape of the stones on a ground, their grain, and their colour. To begin with, that of the world opened. The propositions alone follow it: today's ground is one rock for all, in its stone's colour." },
            Part { name: "It meets", does: "Another kind beside it, and how wide their border is: they mix there by their heights, as in the game." },
            Part {
                name: "Laid on it",
                does: "Stones, each a painted piece laid at a place, a turn, a size and a depth of its own, on whichever kind is shown; how many of the small ones and of the large, the share of places that have one: few gather in groups with bare ground between, many lie everywhere; how much deeper the ground lies over them, which hides the small ones first. They are the editor's: nothing of them is in the game.",
            },
            Part {
                name: "Season",
                does: "The colours its land has at that time of year, and its woods' leaves; to begin with, those of the world opened, now.",
            },
            Part {
                name: "Fallen on it",
                does: "Leaves of three kinds the world's woods shed, or needles, each laid by itself: as many as that season leaves under a wood, in the colours the trees have then. How much of a wood stands over the place: none, and nothing falls. They are the editor's: nothing of them is in the game.",
            },
            Part {
                name: "Side by side",
                does: "Today's, and the propositions the kind has, up to four at once, turned and lit together. A proposition is a file of the editor's, ascended/textures/<kind>/a.wgsl, painted again as it is saved; one that is wrong stays as it last was, what is wrong with it said here.",
            },
            Part {
                name: "Light",
                does: "The sun at 35° from the side to begin with, under an open sky; noon, a low sun, overcast, in the shade; or turned by hand. Level ground is made as light for the eye by each of them. The world's own is that of the world's view as it was last seen, its eye's too.",
            },
            Part { name: "From", does: "How far the eye is. The mouse turns it, slides it and brings it nearer from there." },
            Part { name: "Shape", does: "Flat, a slope of 30°, or a hollow and a rise some 0.9 m deep and high." },
            Part { name: "Shown", does: "As the game draws it; its colours before any light; its height, dark low and light high; or its tone, what its painting makes of its colours, grey where it changes nothing." },
            Part { name: "Sizes", does: "The game lays each kind three times over itself, repeated each 1.7, 7.3 and 31 m, that no repeat be seen: all three, or one alone." },
            Part { name: "Drawn", does: "In depth: its relief hides and shades itself, as in the game near the eye. Grey: one plain colour in place of the world's, to judge the relief alone. Hexagons: the edges of the pieces it is laid in, each turned its own way. A metre: a square a metre wide on it." },
            Part {
                name: "In figures",
                does: "Each of those side by side, its first face and its second. Even, to: how far the lightness of the worst of 64 squares of it is from the whole's. Along one way: how much stronger its strongest direction is than the others (1: none is; ripples have one). Sizes of shapes: how many sizes, each twice the last, have a twentieth of it or more. Like itself, moved: 60 m of it from above laid over itself moved, how alike the two are at the worst, and moved how far.",
            },
        ],
        keys: &[
            Key { key: "Left mouse", verb: Verb::Hold, does: "In its view: turns round the spot looked at" },
            Key { key: "Right mouse", verb: Verb::Hold, does: "In its view: slides the ground" },
            Key { key: "Wheel", verb: Verb::Turn, does: "In its view: nearer, farther" },
        ],
    };

    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> Textures {
        let t = host.views.want_textures();
        if let Some(k) = kept.filter(|_| !t.asked) {
            shown_as(t, k);
        }
        Textures { shown: shown_of(t), open: false }
    }

    fn kept(&self) -> Option<serde_json::Value> {
        Some(self.shown.clone())
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        look::heading(ui, "The ground");
        if host.views.textures.is_none() || host.views.shown != crate::views::Shown::Textures {
            if look::button(ui, "Show the ground", true, false).clicked() {
                host.views.want_textures();
            }
            return;
        }
        let Some(t) = &mut host.views.textures else { return };
        let help = |name: &str| Textures::HELP.part(name);
        let kinds: Vec<String> = KINDS.iter().map(|k| k.name.to_string()).collect();
        if let Some(k) = pick(ui, ("textures kind", "Kind"), &kinds, t.look.kind, help("Kind")) {
            t.look.kind = k;
        }
        let own = KINDS[t.look.kind].cover as usize;
        let mut land = lands();
        land.insert(0, format!("Usual: {}", land[own].to_lowercase()));
        if let Some(k) = pick(ui, ("textures land", "Colours of"), &land, t.look.land.map_or(0, |c| c + 1), help("Colours of")) {
            t.look.land = k.checked_sub(1);
        }
        let mut stones: Vec<String> = STONES.iter().map(|s| s.0.to_string()).collect();
        stones.insert(0, format!("Its world's: {}", STONES[t.stone].0.to_lowercase()));
        if let Some(k) = pick(ui, ("textures stone", "Its stone"), &stones, t.look.stone.map_or(0, |k| k + 1), help("Its stone")) {
            t.look.stone = k.checked_sub(1);
        }
        let meets: Vec<String> = std::iter::once("Nothing".to_string()).chain(kinds).collect();
        if let Some(k) = pick(ui, ("textures meets", "It meets"), &meets, t.look.meets.map_or(0, |k| k + 1), help("It meets")) {
            t.look.meets = k.checked_sub(1);
        }
        if t.look.meets.is_some() {
            let along = (t.look.border / BORDER[0]).ln() / (BORDER[1] / BORDER[0]).ln();
            if let Some(to) = number(ui, "Their border", (&format!("{:.1} m", t.look.border), "", look::TEXT), along) {
                t.look.border = (BORDER[0] * (BORDER[1] / BORDER[0]).powf(to) * 10.0).round() / 10.0;
            }
        }
        let things: Vec<String> = std::iter::once("Nothing").chain(THINGS.iter().map(|t| t.0)).map(String::from).collect();
        if let Some(k) = pick(ui, ("textures on", "Laid on it"), &things, t.look.on.map_or(0, |k| k + 1), help("Laid on it")) {
            t.look.on = k.checked_sub(1);
        }
        if t.look.on.is_some() {
            for (name, much) in ["Small ones", "Large ones"].into_iter().zip(&mut t.look.much) {
                if let Some(to) = number(ui, name, (&format!("{:.0} %", 100.0 * *much), "", look::TEXT), *much) {
                    *much = (100.0 * to).round() / 100.0;
                }
            }
            if let Some(to) = number(ui, "Deeper by", (&format!("{:.1} cm", 100.0 * t.look.deep_in), "", look::TEXT), t.look.deep_in / DEEP) {
                t.look.deep_in = (1000.0 * DEEP * to).round() / 1000.0;
            }
        }
        fell(ui, t);
        beside(ui, t);
        lit(ui, t);
        let l = &mut t.look;
        look::heading(ui, "How it is seen");
        let mut from: Vec<String> = FROM.iter().map(|f| f.0.to_string()).collect();
        let at = FROM.iter().position(|(_, far, down)| l.eye.far == *far && l.eye.lift == down.to_radians()).unwrap_or(FROM.len());
        if at == FROM.len() {
            from.push(format!("By hand, {}", far(l.eye.far)));
        }
        if let Some(k) = pick(ui, ("textures from", "From"), &from, at, help("From"))
            && let Some((_, far, down)) = FROM.get(k)
        {
            l.eye = Eye { round: l.eye.round, ..Eye::from(*far, *down) };
        }
        let names = |all: &[&str]| all.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        for (id, name, all, at) in [("textures shape", "Shape", &SHAPES[..], &mut l.shape), ("textures shown", "Shown", &SHOWN[..], &mut l.shown), ("textures size", "Sizes", &SIZES[..], &mut l.size)] {
            if let Some(k) = pick(ui, (id, name), &names(all), *at, help(name)) {
                *at = k;
            }
        }
        let mut boxes = [("In depth", Some(&mut l.deep)), ("Grey", Some(&mut l.grey)), ("Hexagons", Some(&mut l.edges)), ("A metre", Some(&mut l.metre))];
        ticks(ui, "Drawn", &mut boxes, help("Drawn"));
        t.measures = look::section(ui, "In figures", &mut self.open);
        if t.measures {
            numbers(ui, t);
        }
        self.shown = shown_of(t);
    }
}

/// Its season; what fell on it, under how much of a wood.
fn fell(ui: &mut egui::Ui, t: &mut Viewed) {
    let help = |name: &str| Textures::HELP.part(name);
    let named = |first: String, all: &[&str]| std::iter::once(first).chain(all.iter().map(|n| n.to_string())).collect::<Vec<_>>();
    let now = SEASONS[((t.season * SEASONS.len() as f64).round() as i64).rem_euclid(SEASONS.len() as i64) as usize].to_lowercase();
    if let Some(k) = pick(ui, ("textures season", "Season"), &named(format!("Its world's: {now}"), &SEASONS), t.look.season.map_or(0, |k| k + 1), help("Season")) {
        t.look.season = k.checked_sub(1);
    }
    if let Some(k) = pick(ui, ("textures fell", "Fallen on it"), &named("Nothing".into(), &FALLEN.map(|f| f.0)), t.look.fell.map_or(0, |k| k + 1), help("Fallen on it")) {
        t.look.fell = k.checked_sub(1);
    }
    if let Some(kind) = t.look.fell {
        let [much, _] = lie(kind, t.look.season.map_or(t.season, |k| k as f64 / SEASONS.len() as f64), t.look.under);
        if let Some(to) = number(ui, "Under a wood", (&format!("{:.0} %", 100.0 * t.look.under), &format!("shed over {:.0} % of it", 100.0 * much), look::TEXT), t.look.under) {
            t.look.under = (100.0 * to).round() / 100.0;
        }
    }
}

fn far(m: f64) -> String {
    if m < 10.0 { format!("{m:.1} m") } else { format!("{m:.0} m") }
}

/// Today's and the kind's propositions, each shown or not; what is wrong with one.
fn beside(ui: &mut egui::Ui, t: &mut Viewed) {
    let help = Textures::HELP.part("Side by side");
    let names: Vec<String> = t.proposed.iter().map(|p| p.name.clone()).collect();
    let mut on: Vec<bool> = std::iter::once(t.today).chain(names.iter().map(|n| !t.out.contains(n))).collect();
    let mut boxes: Vec<(&str, Option<&mut bool>)> = std::iter::once("Today's").chain(names.iter().map(String::as_str)).zip(on.iter_mut().map(Some)).collect();
    if ticks(ui, "Side by side", &mut boxes, help) {
        t.today = on[0] || !on.contains(&true);
        t.out.retain(|n| !names.contains(n));
        t.out.extend(names.iter().zip(&on[1..]).filter(|(_, on)| !**on).map(|(n, _)| n.clone()));
    }
    if names.is_empty() {
        fact(ui, "Propositions", "none of this kind", look::SECOND);
    }
    for (who, what) in t.faults() {
        ui.label(RichText::new(format!("{who}: {what}")).font(look::read(0.85)).color(look::AMBER));
    }
}

fn lit(ui: &mut egui::Ui, t: &mut Viewed) {
    look::heading(ui, "Its light");
    let l = &mut t.look;
    if let Some(k) = pick(ui, ("textures light", "Light"), &lights(), l.light, Textures::HELP.part("Light")) {
        // (By hand from where it was.)
        if let (BY_HAND, Some(was)) = (k, crate::textures::kinds::LIGHTS.get(l.light)) {
            l.sun = was.sun;
        }
        l.light = k;
    }
    if l.light == BY_HAND {
        let [high, round] = l.sun;
        if let Some(to) = number(ui, "How high", (&format!("{high:.0}°"), "over level ground", look::TEXT), (high - HIGH[0]) / (HIGH[1] - HIGH[0])) {
            l.sun[0] = (HIGH[0] + to * (HIGH[1] - HIGH[0])).round();
        }
        if let Some(to) = number(ui, "From which side", (&format!("{round:.0}°"), "0 from behind the eye as it opens, 90 from its right", look::TEXT), round / 360.0) {
            l.sun[1] = (to * 360.0).round().rem_euclid(360.0);
        }
    }
}

/// What is shown, in figures, each of those side by side from the left.
fn numbers(ui: &mut egui::Ui, t: &mut Viewed) {
    let all = t.figures();
    let told = |f: &dyn Fn(&Figures) -> String| all.iter().map(|x| x.as_ref().map_or("…".into(), f)).collect::<Vec<_>>().join("  ·  ");
    fact(ui, "Of", &t.parts().join("  ·  "), look::TEXT);
    let faces = |of: fn(&Face) -> String| told(&move |x| x.faces.each_ref().map(of).join(" and "));
    fact(ui, "Even, to", &faces(|f| format!("{:.0} %", 100.0 * f.even)), look::TEXT);
    fact(ui, "Along one way", &faces(|f| format!("{:.1}", f.along)), look::TEXT);
    fact(ui, "Sizes of shapes", &faces(|f| f.sizes.iter().filter(|s| **s >= 0.05).count().to_string()), look::TEXT);
    fact(ui, "Like itself, moved", &told(&|x| format!("{:.0} % by {:.0} m", 100.0 * x.repeat.0, x.repeat.1)), look::TEXT);
    let kind = t.look.kind;
    fact(ui, "Painted", "two faces, 512 points a side each", look::TEXT);
    let twice = kind == 5 || kind == 6;
    fact(ui, "Its first face", if twice { "laid each 1.7 m: a point 3.3 mm" } else { "laid each 1.7 m and each 31 m: a point 3.3 and 61 mm" }, look::TEXT);
    fact(ui, "Its second", if twice { "laid each 7.3 m and each 31 m: a point 14 and 61 mm" } else { "laid each 7.3 m: a point 14 mm" }, look::TEXT);
    if let Some(means) = t.means(kind) {
        for (name, k) in [("Mean tone", 0), ("Mean height", 1)] {
            fact(ui, name, &means.map(|m| format!("{:.2}", m[k])).join(" · "), look::TEXT);
        }
    }
    buttons(ui, |ui| {
        if look::button(ui, "Its middle", true, false).clicked() {
            t.look.eye.at = [0.0; 2];
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_shown_again_as_it_was_kept() {
        let mut t = Viewed::default();
        (t.look.kind, t.look.meets, t.look.light, t.look.sun, t.look.deep) = (6, Some(3), BY_HAND, [12.0, 200.0], false);
        (t.look.on, t.look.much, t.look.deep_in, t.look.stone) = (Some(0), [0.2, 0.7], 0.015, Some(4));
        (t.look.fell, t.look.under, t.look.season) = (Some(1), 0.35, Some(3));
        t.look.eye = Eye::from(4.0, 30.0);
        t.out = vec!["B".into()];
        let mut again = Viewed::default();
        shown_as(&mut again, &shown_of(&t));
        assert_eq!((again.look, &again.out), (t.look, &t.out));
        shown_as(&mut again, &serde_json::json!({ "kind": "Lava", "light": 99, "eye": [0.0, 9.0, 1e9] }));
        assert_eq!((again.look.light, again.look.eye.far), (lights().len() - 1, 400.0), "within its bounds");
    }
}
