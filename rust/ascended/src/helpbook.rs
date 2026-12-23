//! The Helpbook (W5): what is pointed at, in any tab, and the page of the tab in front, made from its `HELP`: what it is for, its parts, its
//! keys. Short entries, never a block of text.
use ui::help::Page;
use ui::look;

use crate::tab::{Bare, Group, Host, Tab};

pub struct Helpbook;

impl Tab for Helpbook {
    const NAME: &'static str = "Helpbook";
    const GROUP: Group = Group::Editor;
    const HELP: Page = Page {
        about: "What is pointed at, and the page of the tab in front: what it is for, its parts, its keys.",
        parts: &[ui::help::Part { name: "Pointed at", does: "What the pointer is on, in any tab, told as it is pointed at and kept till another." }],
        keys: &[],
    };

    fn opened(_: &mut Host<'_>, _: Option<&serde_json::Value>) -> Helpbook {
        Helpbook
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        Helpbook::of(ui, host.front);
    }
    fn bare(_: &Bare<'_>) -> Option<Helpbook> {
        Some(Helpbook)
    }
    fn ui_bare(&mut self, ui: &mut egui::Ui, bare: &Bare<'_>) {
        Helpbook::of(ui, bare.front);
    }
}

impl Helpbook {
    /// What is pointed at, then the page of the tab in front.
    fn of(ui: &mut egui::Ui, front: crate::tabs::Which) {
        egui::ScrollArea::vertical().id_salt("helpbook").show(ui, |ui| {
            if let Some((name, does)) = look::told(ui) {
                look::heading(ui, "Pointed at");
                entry(ui, &name, &does);
                ui.add_space(0.5 * look::UNIT);
            }
            look::heading(ui, front.name());
            page(ui, &front.help());
            for (family, rows) in front.rows() {
                ui.add_space(0.5 * look::UNIT);
                look::heading(ui, &format!("{family}: a form's numbers"));
                for row in rows {
                    entry(ui, row.name, &row_said(row));
                }
            }
        });
    }
}

/// A tab's page: its words, its parts, its keys.
pub fn page(ui: &mut egui::Ui, p: &Page) {
    ui.label(egui::RichText::new(p.about).font(look::read(0.95)).color(look::TEXT));
    for part in p.parts {
        entry(ui, part.name, part.does);
    }
    for k in p.keys {
        entry(ui, &format!("{} {}", k.verb.word(), k.key), k.does);
    }
}

/// A family's row as the Helpbook tells it: what it does, its bar's ends, its step, whether it is a range.
pub fn row_said(r: &world::saved::Row) -> String {
    let unit = if r.unit.is_empty() { String::new() } else { format!(" {}", r.unit) };
    let range = if r.range { "; a range, its least and its most" } else { "" };
    format!("{}. From {} to {}{unit}, by {}{range}.", r.help, r.ends[0], r.ends[1], r.step)
}

fn entry(ui: &mut egui::Ui, name: &str, does: &str) {
    ui.add_space(0.3 * look::UNIT);
    ui.label(egui::RichText::new(name.to_uppercase()).font(look::strong(0.8)).color(look::CYAN));
    ui.label(egui::RichText::new(does).font(look::read(0.9)).color(look::SECOND));
}
