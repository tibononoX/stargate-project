//! The editor's settings (the owner, 2026-12-22: "Add a settings menu to AE with an interface size slider"): a dropdown menu beside the
//! Windows menus, kept in the state file. Its interface's size: so many times the size Windows gives the screen it is on (`host::scale`),
//! whatever the window's size.
use egui::RichText;
use ui::look;

/// How every menu of the editor closes: by a click outside it, never one in it (`menu`).
pub const KEPT: egui::PopupCloseBehavior = egui::PopupCloseBehavior::CloseOnClickOutside;

/// What the haze's box does: while the game's look has no haze over the land (`world::sky::HAZE_ON_LAND` off, the owner, 2026-12-22: "no haze
/// until weather is being worked on"), and once it has it again.
pub const HAZE_HELP: [&str; 2] = [
    "The world's fog and dust near the ground, as its weather has them now; unticked, left out of both views, its clouds and rain kept. None in the game's look for now (no haze until the weather is worked on): the box changes the views only with --old-look. Kept in the state file. The rest of the weather comes to this menu later.",
    "The world's fog and dust near the ground, as its weather has them now; unticked, left out of both views, its clouds and rain kept. Kept in the state file. The rest of the weather comes to this menu later.",
];

/// The smallest and the largest interface, times Windows' own size; a step of the bar.
pub const SIZES: [f32; 2] = [0.6, 2.0];
const STEP: f32 = 0.05;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// The interface's size, times Windows' own.
    pub interface: f32,
    /// The size its bar is being dragged to: shown, then taken once the mouse is let go (taken at once, the bar would move under the mouse).
    dragged: Option<f32>,
    /// The Weather menu's: the ground's haze and fog shown in the views (the game's own weather), or left out, the rest of the weather kept.
    pub haze: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { interface: 1.0, dragged: None, haze: true }
    }
}

impl Settings {
    /// As kept; a size out of its bounds brought within them.
    pub fn read(v: Option<&serde_json::Value>) -> Settings {
        let interface = v.and_then(|v| v.get("interface")?.as_f64()).map_or(1.0, |s| (s as f32).clamp(SIZES[0], SIZES[1]));
        let haze = v.and_then(|v| v.get("haze")?.as_bool()).unwrap_or(true);
        Settings { interface, dragged: None, haze }
    }
    pub fn written(&self) -> serde_json::Value {
        serde_json::json!({ "interface": self.interface, "haze": self.haze })
    }
    /// A size the bar was dragged to, taken once the mouse is let go: whether it was.
    pub fn taken(&mut self, held: bool) -> bool {
        match self.dragged.filter(|_| !held) {
            Some(s) => {
                (self.interface, self.dragged) = (s, None);
                true
            }
            None => false,
        }
    }

    /// The Weather menu, in the menus' row (the owner, 2026-12-22: "Add an weather menu placeholder, and a single "show haze/fog" option"):
    /// what the views show of the world's weather; more to come.
    /// Gives its button and, while it is open, its box.
    pub fn weather_menu(&mut self, ui: &mut egui::Ui) -> (egui::Response, Option<egui::Response>) {
        let (button, inner) = menu(ui, "Weather", |ui| {
            ui.set_min_width(20.0 * look::UNIT);
            look::heading(ui, "In the views");
            ui.horizontal(|ui| {
                let ticked = ui.checkbox(&mut self.haze, RichText::new("Show haze/fog").font(look::read(0.95)).color(look::TEXT));
                look::help(ui, HAZE_HELP[usize::from(world::sky::HAZE_ON_LAND)]);
                ticked
            })
            .inner
        });
        (button, inner.map(|i| i.inner))
    }

    /// The Settings menu, in the menus' row.
    pub fn menu(&mut self, ui: &mut egui::Ui) {
        menu(ui, "Settings", |ui| {
            ui.set_min_width(20.0 * look::UNIT);
            look::heading(ui, "Interface size");
            let shown = self.dragged.unwrap_or(self.interface);
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{:.0} %", shown * 100.0)).font(look::strong(1.0)).color(if self.dragged.is_some() { look::AMBER } else { look::CYAN }));
                look::help(ui, "The editor's letters, bars, menus and tabs, so many times the size Windows gives this screen; the view takes the rest of the window. Taken as the mouse is let go.");
            });
            let share = f64::from((shown - SIZES[0]) / (SIZES[1] - SIZES[0]));
            if let Some(s) = crate::editor::light::bar(ui, Some(share)) {
                let size = SIZES[0] + s as f32 * (SIZES[1] - SIZES[0]);
                self.dragged = Some(((size / STEP).round() * STEP).clamp(SIZES[0], SIZES[1]));
            }
            ui.add_space(0.3 * look::UNIT);
            if (self.interface - 1.0).abs() > 1e-3 && look::button(ui, "Back to 100 %", true, false).clicked() {
                (self.interface, self.dragged) = (1.0, None);
            }
        });
    }
}

/// A menu of the editor's: open till a click outside it or its button again, never closed by what is ticked, dragged or clicked in it, only by
/// what it does closing it itself (`Ui::close`; the owner, 2026-12-22: "Weather fog box tick or untick shouldn't close the weather menu",
/// "should apply to all menus, ticking a box inside of them shouldnt close it"; egui's menus close on any click by default). Every menu of the
/// editor is one of these, or a right button's menu kept the same way (`KEPT`).
pub fn menu<R>(ui: &mut egui::Ui, name: &str, content: impl FnOnce(&mut egui::Ui) -> R) -> (egui::Response, Option<egui::InnerResponse<R>>) {
    use egui::containers::menu::{MenuButton, MenuConfig};
    let config = MenuConfig::new().close_behavior(KEPT);
    MenuButton::new(RichText::new(name).font(look::strong(0.9)).color(look::TEXT)).config(config).ui(ui, content)
}
