//! The Sound Map (docs/ascended-editor-plan/10-the-audio-tuner.md, AS3): the Audio Tuner's map in a tab of its own, by the View or in a window. It opens on the
//! world as one flies or walks in it, heard and drawn by its own sound; what the tuner's tab asks is asked of it.
use ui::help::{Key, Page, Part, Verb};

use crate::tab::{Group, Host, Tab};

pub struct SoundMap;

impl Tab for SoundMap {
    const NAME: &'static str = "Sound Map";
    const GROUP: Group = Group::Tools;
    const HELP: Page = Page {
        about: "What one hears in the world, drawn from above as one flies or walks in it: each sound where it comes from, how loud, what comes out measured. Beside the View, or in a window.",
        parts: &[
            Part { name: "The map", does: "One's ear in its middle, what one looks at up it. A sound at a place is a dot, larger when louder; past the edge, a point at the rim. A sound of all round is a ring, brighter on the side it comes from." },
            Part { name: "The levels", does: "Each layer's, at the ear. Click one to hear it alone, in the world itself; again, all of them." },
            Part { name: "With the Audio Tuner", does: "One sound's bars are heard in the world as they are moved. Another place chosen there is heard in the world's stead, till The world opened is chosen again." },
            Part { name: "Where it is", does: "The icon by its \"?\" takes it out into a window, or puts it back beside the View. Shut, the world is heard as the game has it." },
        ],
        keys: &[
            Key { key: "Wheel", verb: Verb::Turn, does: "How far the map reaches" },
            Key { key: "Space", verb: Verb::Press, does: "Silenced, or heard again" },
        ],
    };

    fn opened(host: &mut Host<'_>, _: Option<&serde_json::Value>) -> SoundMap {
        host.views.sounds_aside();
        SoundMap
    }

    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) {
        // (Its window's place in the dock, or another card: still its own tab.)
        host.views.sounds_aside();
        let r = ui.max_rect();
        let crate::views::Views { sounds, world, .. } = &mut *host.views;
        let Some(s) = sounds else { return };
        s.laid = true;
        s.ui(ui, r, (&*world, host.keyed));
        crate::editor::seen::about(ui, s, r);
    }
}
