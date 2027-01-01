//! The words that show over a thing pointed at: a job's facts, an icon each (`view/tips.rs`); anything else's, its first words and its names told apart.
use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::{jobs, laptop};
use crate::clock::now;
use crate::parts::{laid, say};
use crate::view::tips::{Fact, Mark, Tip, Tone};

/// As wide as it gets, and the room of a fact's icon; units.
const WIDE: f32 = 34.0;
const ICON: f32 = 1.7;
/// A first line longer than this is no title; nor is a longer one a name before its figure. Letters.
const TITLE: usize = 90;
const NAME: usize = 26;

/// Words of several parts: the first stands out as a title, and a name from what is said of it.
pub fn tip(ui: &mut Ui, text: &str) {
    ui.set_max_width(WIDE * UNIT);
    let mut job = LayoutJob { wrap: egui::text::TextWrapping::wrap_at_width(WIDE * UNIT), ..LayoutJob::default() };
    for (words, font, colour) in parts(text) {
        job.append(words, 0.0, TextFormat::simple(font, colour));
    }
    ui.label(job);
}
fn parts(text: &str) -> Vec<(&str, FontId, Color32)> {
    let title = text.split_once("\n\n").map(|t| t.0).filter(|t| t.chars().count() <= TITLE && !t.contains('\n'));
    let (first, rest) = text.split_at(title.map_or(0, str::len));
    let mut out = vec![(first, look::strong(1.0), look::WHITE)];
    for line in rest.split_inclusive('\n') {
        let name = line.split_once(": ").map(|n| n.0).filter(|n| n.chars().count() <= NAME && n.starts_with(char::is_uppercase) && !n.contains(['.', ',']));
        let (name, says) = line.split_at(name.map_or(0, |n| n.len() + 1));
        out.extend([(name, look::read(0.95), look::SECOND), (says, look::read(0.95), look::TEXT)]);
    }
    out.retain(|p| !p.0.is_empty());
    out
}

/// The colour of a fact's icon, and of its words.
fn tones(of: Tone) -> [Color32; 2] {
    let both = |c| [c, c];
    match of {
        Tone::Plain => [look::SECOND, look::TEXT],
        Tone::Minds => [look::AMBER, look::TEXT],
        Tone::Soon => both(look::LIME),
        Tone::Warns => both(look::AMBER),
        Tone::Well => both(look::GREEN),
        Tone::Far => both(look::CYAN),
    }
}

/// A job's: whose, what its kind does, what it is for; under a line, its facts; under another, what the computer did meanwhile.
pub fn over(ui: &mut Ui, t: &Tip) {
    let (p, now) = (ui.painter().clone(), now());
    let icon = if t.job.is_some() { jobs::ROOM * UNIT } else { 0.0 };
    let who = laid(&p, &t.who, look::strong(1.05), look::CYAN, WIDE * UNIT - icon, 1);
    let kind = (!t.kind.is_empty()).then(|| laid(&p, t.kind, look::read(0.9), look::SECOND, WIDE * UNIT - icon, 1));
    let what = (!t.what.is_empty()).then(|| laid(&p, &t.what, look::read(1.0), look::WHITE, WIDE * UNIT, 8));
    // (One column of names for both, as wide as the widest.)
    let name = |f: &Fact| laid(&p, f.name, look::read(0.95), look::SECOND, WIDE * UNIT, 1);
    let names = t.facts.iter().chain(&t.meanwhile).map(|f| name(f).size().x).fold(0.0, f32::max) + 1.0 * UNIT;
    let row = |f: &Fact| {
        let [icon, words] = tones(f.tone);
        (f.mark, icon, name(f), laid(&p, &f.says.words(now), look::strong(0.95), words, WIDE * UNIT - ICON * UNIT - names, 4))
    };
    let (facts, meanwhile): (Vec<_>, Vec<_>) = (t.facts.iter().map(row).collect(), t.meanwhile.iter().map(row).collect());
    let caption = laid(&p, "The whole computer meanwhile", look::read(0.85), look::HEADING, WIDE * UNIT, 1);

    const EDGE: egui::Vec2 = vec2(0.35 * UNIT, 0.25 * UNIT);
    const GAP: f32 = 0.55 * UNIT;
    const BETWEEN: f32 = 0.35 * UNIT;
    let head = who.size().y + kind.as_ref().map_or(0.0, |k| k.size().y);
    let rows = |all: &[(Mark, Color32, _, std::sync::Arc<egui::Galley>)]| all.iter().map(|f| f.3.size().y + BETWEEN).sum::<f32>();
    let mut high = head + what.as_ref().map_or(0.0, |w| GAP + w.size().y);
    for (all, above) in [(&facts, 0.0), (&meanwhile, caption.size().y + BETWEEN)] {
        high += if all.is_empty() { 0.0 } else { 2.0 * GAP + above + rows(all) - BETWEEN };
    }
    let wide = facts.iter().chain(&meanwhile).map(|f| ICON * UNIT + names + f.3.size().x);
    let wide = wide.chain([icon + who.size().x, icon + kind.as_ref().map_or(0.0, |k| k.size().x), what.as_ref().map_or(0.0, |w| w.size().x)]).fold(0.0, f32::max);
    let (r, _) = ui.allocate_exact_size(vec2(wide, high) + 2.0 * EDGE, Sense::hover());
    let r = r.shrink2(EDGE);

    if let Some(job) = t.job {
        jobs::before(&p, job, r.min, head, false);
    }
    let mut y = r.top() + say(&p, r.min + vec2(icon, 0.0), who);
    if let Some(kind) = kind {
        y += say(&p, pos2(r.left() + icon, y), kind);
    }
    if let Some(what) = what {
        y += GAP + say(&p, pos2(r.left(), y + GAP), what);
    }
    for (all, caption) in [(facts, None), (meanwhile, Some(caption))] {
        if all.is_empty() {
            continue;
        }
        p.hline(r.x_range(), y + GAP, Stroke::new(1.0, look::faded(look::LINE, 0.35)));
        y += 2.0 * GAP;
        if let Some(c) = caption {
            y += BETWEEN + say(&p, pos2(r.left(), y), c);
        }
        for (mark, colour, name, says) in all {
            // (Beside its first line of words.)
            let middle = y + name.size().y / 2.0;
            icon_of(&p, mark, pos2(r.left() + 0.55 * UNIT, middle), 0.48 * UNIT, colour);
            say(&p, pos2(r.left() + ICON * UNIT, y), name);
            y += BETWEEN + say(&p, pos2(r.left() + ICON * UNIT + names, y), says);
        }
        y -= BETWEEN;
    }
}

/// A fact's icon, `size` from its middle to its edge.
fn icon_of(p: &Painter, mark: Mark, c: Pos2, size: f32, colour: Color32) {
    let pen = Stroke::new(1.4, colour);
    let at = |x: f32, y: f32| c + size * vec2(x, y);
    let full = |points: &[[f32; 2]]| _ = p.add(Shape::convex_polygon(points.iter().map(|[x, y]| at(*x, *y)).collect(), colour, Stroke::NONE));
    let line = |points: &[[f32; 2]], pen: Stroke| _ = p.add(Shape::line(points.iter().map(|[x, y]| at(*x, *y)).collect(), pen));
    let frame = |x: f32, y: f32| _ = p.rect_stroke(Rect::from_min_max(at(-x, -y), at(x, y)), 0.0, pen, StrokeKind::Middle);
    let block = |a: [f32; 2], b: [f32; 2]| _ = p.rect_filled(Rect::from_min_max(at(a[0], a[1]), at(b[0], b[1])), 0.0, colour);
    match mark {
        // An hourglass.
        Mark::Waits => {
            line(&[[-0.75, -0.95], [0.75, -0.95]], pen);
            line(&[[-0.75, 0.95], [0.75, 0.95]], pen);
            line(&[[-0.55, -0.95], [0.55, 0.95]], pen);
            line(&[[0.55, -0.95], [-0.55, 0.95]], pen);
            full(&[[0.0, 0.25], [0.42, 0.95], [-0.42, 0.95]]);
        }
        Mark::Starts => full(&[[-0.6, -0.85], [0.85, 0.0], [-0.6, 0.85]]),
        Mark::Paused => {
            block([-0.7, -0.85], [-0.2, 0.85]);
            block([0.2, -0.85], [0.7, 0.85]);
        }
        // A clock.
        Mark::Takes => {
            p.circle_stroke(c, 0.92 * size, pen);
            line(&[[0.0, -0.55], [0.0, 0.0], [0.42, 0.25]], pen);
        }
        Mark::Now => {
            line(&[[-0.75, -0.7], [-0.05, 0.0], [-0.75, 0.7]], pen);
            line(&[[0.05, -0.7], [0.75, 0.0], [0.05, 0.7]], pen);
        }
        // One thing, then the other under it.
        Mark::After => {
            block([-0.9, -0.95], [0.1, -0.35]);
            line(&[[-0.4, -0.3], [-0.4, 0.55], [0.2, 0.55]], pen);
            _ = p.rect_stroke(Rect::from_min_max(at(0.2, 0.2), at(0.95, 0.9)), 0.0, pen, StrokeKind::Middle);
        }
        Mark::Heavy => jobs::weight(p, c, 0.95 * size, false),
        Mark::Laptop => laptop::icon(p, c, 1.05 * size, colour),
        Mark::Open => {
            frame(0.95, 0.8);
            line(&[[-0.95, -0.35], [0.95, -0.35]], pen);
        }
        Mark::Good => line(&[[-0.8, 0.05], [-0.2, 0.65], [0.85, -0.6]], Stroke::new(2.0, colour)),
        Mark::Bad => {
            line(&[[-0.65, -0.65], [0.65, 0.65]], Stroke::new(2.0, colour));
            line(&[[0.65, -0.65], [-0.65, 0.65]], Stroke::new(2.0, colour));
        }
        // A chip and its pins.
        Mark::Processor => {
            frame(0.62, 0.62);
            block([-0.25, -0.25], [0.25, 0.25]);
            for k in [-0.35, 0.35] {
                for side in [-1.0, 1.0] {
                    line(&[[k, 0.62 * side], [k, side]], pen);
                    line(&[[0.62 * side, k], [side, k]], pen);
                }
            }
        }
        // A card, its fan.
        Mark::Card => {
            frame(1.0, 0.6);
            p.circle_stroke(at(0.25, 0.0), 0.32 * size, pen);
            line(&[[-0.65, -0.25], [-0.65, 0.25]], pen);
        }
        // A bar of memory, its chips.
        Mark::Memory => {
            frame(1.0, 0.5);
            [-0.6, 0.0, 0.6].iter().for_each(|x| block([x - 0.16, -0.2], [x + 0.16, 0.2]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A title stands out, a name from its figure; words of one part are as they are.
    #[test]
    fn a_title_and_the_names_are_told_apart() {
        let of = |text: &'static str| parts(text).into_iter().map(|p| (p.0, p.2)).collect::<Vec<_>>();
        assert_eq!(of("No kind goes first."), [("No kind goes first.", look::TEXT)]);
        assert_eq!(of("Frames\n\nMeasured: 62\n\nThey hold, as said: yes"), [("Frames", look::WHITE), ("\n", look::TEXT), ("\n", look::TEXT), ("Measured:", look::SECOND), (" 62\n", look::TEXT), ("\n", look::TEXT), ("They hold, as said: yes", look::TEXT)]);
        assert!(of("").is_empty());
    }
}
