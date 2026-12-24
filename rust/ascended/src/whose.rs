//! Whose copy of the editor this is, where a session opened it, and what for: in every window's heading, by its three buttons, as the game's own
//! window says it in its title (the owner, 2026-12-24: "Have the AE window tell which session is running it and why"). The owner's own says nothing.
use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Rect, Sense, pos2, vec2};
use ui::look;

/// Said in `r`, the heading's row past its menus: the session's name, then what it does; cut short where there is no room, whole as it is pointed at.
pub fn ui(ui: &mut egui::Ui, r: Rect, [who, what]: &[String; 2]) {
    let mut job = LayoutJob::default();
    job.append(who, 0.0, TextFormat::simple(look::strong(0.95), look::TEXT));
    if !what.is_empty() {
        job.append(&format!(": {what}"), 0.0, TextFormat::simple(look::read(0.95), look::SECOND));
    }
    let whole = job.text.clone();
    job.wrap = TextWrapping::truncate_at_width(r.width().max(0.0));
    let said = ui.painter().layout_job(job);
    let at = Rect::from_min_size(pos2(r.right() - said.size().x, r.center().y - said.size().y / 2.0), vec2(said.size().x, said.size().y));
    let cut = said.elided;
    ui.painter_at(r).galley(at.min, said, look::TEXT);
    let seen = ui.interact(at, ui.scope_id().with("whose"), Sense::hover());
    seen.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &whole));
    if cut {
        seen.on_hover_ui(|ui| {
            ui.set_max_width(30.0 * look::UNIT);
            ui.label(egui::RichText::new(&whole).font(look::read(0.95)).color(look::TEXT));
        });
    }
}
/// The title of a window out, for the screen's list of windows: its tab's name, after whose it is.
pub fn titled(tab: &str, whose: Option<&[String; 2]>) -> String {
    whose.map_or_else(|| format!("Ascended Editor: {tab}"), |[who, what]| desk::told::title("Ascended Editor", Some(who), Some(what), tab))
}
