//! The frame tiles as a tab (docs/ascended-editor-plan/03-tabs.md §5): their own program's tool through its door, `frames::FrameTiles`; their
//! code stays in `rust/frames/`, its settings in their own file. Their pictures on the card held under 16 million pixels beside a world.
use frames::FrameTiles;

use crate::tab::{Bare, Group, Host, Tab};

/// The pixels their pictures may hold on the card beside the world's (their door's advice).
const BUDGET: u64 = 16_000_000;

pub struct Frames(FrameTiles);

impl Frames {
    fn new(ctx: &egui::Context) -> Frames {
        let mut f = FrameTiles::new(ctx, frames::probe::Tools::default(), None);
        f.set_budget(BUDGET);
        f.hints_behind();
        Frames(f)
    }
}

impl Tab for Frames {
    const NAME: &'static str = "Frame tiles";
    const GROUP: Group = Group::Tools;
    /// Their own page's parts and keys; what it is for in the editor's two lines (theirs is longer).
    const HELP: ui::help::Page = ui::help::Page {
        about: "A video's frames as tiles, to find a shot of the show quickly, and the show's resources, tagged by subject. Nothing leaves this computer.",
        ..frames::HELP
    };

    fn opened(host: &mut Host<'_>, _: Option<&serde_json::Value>) -> Frames {
        Frames::new(host.ctx)
    }
    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        self.0.ui(ui, host.keyed);
    }
    fn bare(bare: &Bare<'_>) -> Option<Frames> {
        Some(Frames::new(bare.ctx))
    }
    fn ui_bare(&mut self, ui: &mut egui::Ui, bare: &Bare<'_>) {
        self.0.ui(ui, bare.keyed);
    }
    fn dropped(&mut self, file: &std::path::Path) -> bool {
        frames::is_video(file) && {
            self.0.open(file.to_path_buf());
            true
        }
    }
}
