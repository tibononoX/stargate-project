//! The Nature Viewer's list (the web's tree maker's, TreeMaker.tsx `maker-facts`): each tree shown, its names, what it is, its figures and its
//! check's verdict; in a patch, how many of its trees stand there. One clicked is chosen.
use egui::{Color32, RichText, Ui};
use forms::bark::BarkSort;
use forms::leaf::NeedleMake;
use forms::species::{Form, Whole};
use forms::year::Habit;
use ui::look;

use crate::families::trees::Facts;

/// A line of the list: its title (a species' plain name, an age, a tree's number) and its Latin name; how many of the patch's trees it is; what it
/// is; its figures once grown (none: still growing); whether it is the one chosen.
pub struct Entry {
    pub title: String,
    pub latin: Option<String>,
    pub here: Option<String>,
    pub about: String,
    pub figures: Option<String>,
    pub chosen: bool,
}

/// What it is, in words: its form, its trunk, its leaves, its bark (the web's line).
pub fn about(w: &Whole) -> String {
    let form = match w.form {
        Form::Broad => "broad",
        Form::Column => "column",
        Form::Flat => "umbrella",
        Form::Giant => "a giant",
        Form::Small => "small",
        Form::Spire => "a spire",
        Form::Palm => "a palm",
        Form::Fern => "a tree fern",
        Form::Forked => "forked, tufts of swords",
        Form::Clump => "a clump of culms",
    };
    let g = &w.genes;
    let mut s = form.to_string();
    for (on, said) in [(g.bottle > 0.0, "its trunk swollen"), (g.stilts > 0.0, "on props"), (g.planks > 0.0, "plank roots")] {
        if on {
            s += &format!(", {said}");
        }
    }
    if g.stems > 1 {
        s += &format!(", {} trunks", g.stems);
    }
    if let Some(n) = w.matter.leaf.needles {
        s += match n.make {
            NeedleMake::Comb => ", needles",
            NeedleMake::Tuft => ", brushes of needles",
            NeedleMake::Knot => ", soft needles in tufts",
            NeedleMake::Cord => ", scales",
        };
    }
    s += match w.habit {
        Habit::Keeps => ", keeps its leaves",
        Habit::Cold => ", bare in winter",
        Habit::Dry => ", bare in the dry",
    };
    let bark = match w.matter.bark.kind {
        BarkSort::Ridged => "ridged",
        BarkSort::Plated => "plated",
        BarkSort::Corky => "corky",
        BarkSort::Paper => "papery",
        BarkSort::Shedding => "shedding",
        BarkSort::Smooth => "smooth",
        BarkSort::Ringed => "ringed",
        BarkSort::Shaggy => "shaggy",
    };
    s + &format!(", {bark} bark")
}

/// Its figures, as the web's list has them: how high and across, its triangles in full and at the middle level, how long it took, its check's verdict.
pub fn figures(f: &Facts) -> String {
    let n = |v: usize| {
        let s = v.to_string();
        let mut out = String::new();
        for (k, c) in s.chars().enumerate() {
            if k > 0 && (s.len() - k).is_multiple_of(3) {
                out.push(',');
            }
            out.push(c);
        }
        out
    };
    let verdict = if f.tries <= 1 { "good".to_string() } else { format!("good at try {}", f.tries) };
    format!("{:.1} m high, {:.1} across · {} triangles, {} mid, {} far · {:.1} s · {verdict}", f.tall, f.across, n(f.triangles[0]), n(f.triangles[1]), n(f.triangles[2]), f.took / 1000.0)
}

/// The list; gives the one clicked.
pub fn ui(ui: &mut Ui, entries: &[Entry]) -> Option<usize> {
    let mut clicked = None;
    for (k, e) in entries.iter().enumerate() {
        let frame = egui::Frame::new().inner_margin(egui::Margin::symmetric(4, 3)).fill(if e.chosen { look::faded(look::CYAN, 0.12) } else { Color32::TRANSPARENT });
        let r = frame
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.4 * look::UNIT;
                    ui.label(RichText::new(&e.title).font(look::read(0.9)).color(if e.chosen { look::CYAN } else { look::TEXT }).strong());
                    if let Some(latin) = &e.latin {
                        ui.label(RichText::new(latin).font(look::read(0.9)).color(look::SECOND).italics());
                    }
                });
                let line = |ui: &mut Ui, text: &str, colour: Color32| {
                    ui.add(egui::Label::new(RichText::new(text).font(look::read(0.8)).color(colour)).wrap());
                };
                if let Some(here) = &e.here {
                    line(ui, here, look::TEXT);
                }
                line(ui, &e.about, look::SECOND);
                match &e.figures {
                    Some(f) => line(ui, f, look::SECOND),
                    None => line(ui, "growing…", look::AMBER),
                }
            })
            .response;
        if r.interact(egui::Sense::click()).clicked() {
            clicked = Some(k);
        }
        ui.painter().hline(r.rect.x_range(), r.rect.bottom() + 0.5, egui::Stroke::new(1.0, look::faded(look::LINE, 0.5)));
    }
    clicked
}
