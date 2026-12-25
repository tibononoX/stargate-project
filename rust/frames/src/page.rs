//! The tool's help (`ui::help`, docs/ascended-editor-plan part 03 §1): what it is for, its parts (each one's "?"), its keys (the large
//! view's hints, `VIEW_KEYS`, then the tiles', `TILE_KEYS`): the editor's Helpbook shows the same. And the videos it opens, by their
//! files' kinds.
use ui::help::{Key, Page, Part, Verb};

pub const HELP: Page = Page {
    about: "A video's frames as tiles, to find a shot of the show quickly, and the show's resources: pictures tagged by subject. ffmpeg \
            reads any codec; nothing leaves this computer.",
    parts: &[
        Part { name: "Spacing", does: "Which frames become tiles. Each shot: the first frame after each cut, by ffmpeg's scene score of every frame." },
        Part {
            name: "Shots",
            does: "Threshold: how much a frame must change from the one before to be a cut (ffmpeg's scene score; lower finds more). Moved at once, no new scan.",
        },
        Part {
            name: "Tiles",
            does: "Their width on the screen. The frame rate: the video's own, as ffprobe reads it; pick another if frame numbers seem off. Every \
                   tile is made, those in view first, the rest in the background (Made), kept in the system's temporary folder while the tool is \
                   open (2 GB at most, those farthest from the view let go first) and removed when it closes. Frames kept or saved go \
                   first: the background waits for them.",
        },
        Part {
            name: "Chosen",
            does: "Click a tile anywhere, Ctrl held or not, to choose it, again to let it go; Shift+click: the tiles from the one last clicked, \
                   in place of those chosen, Ctrl+Shift+click: added, either: let go if all were chosen (as Windows' Explorer); K in the large \
                   view. Deselect all, or Esc. Marked on the scroll bar: green, chosen; amber, the tile last opened; the bar dragged onto a green mark shows its tile in the \
                   middle. Saved as PNG at the video's \
                   full size, named short with no space (the show and episode, the time, the tags picked: sg1-s01e02_12-34.000_gate-dhd.png), \
                   in a folder beside the video, or another one (kept for the next videos), four at once, a bar saying how far.",
        },
        Part {
            name: "Tags",
            does: "Subjects (the DHD, the gate room, the jumper's cockpit, a light) for the work to come. Those picked are the ones the frames \
                   chosen are kept in the resources with (F in the large view, the frame shown), those given to the pictures chosen, and those \
                   the resources show (Picked tags); the note goes with what is kept: four frames at once, a bar saying how far. Amber: a \
                   tag a session asked for, no picture yet; its words on hover say what to find.",
        },
        Part { name: "Pictures", does: "Every picture in the show's resources, those put in by hand too; or those with every tag picked, or those with no tag." },
        Part {
            name: "Chosen pictures",
            does: "Chosen as the tiles are (Ctrl, Shift), marked green on the scroll bar (dragged onto a mark, its picture in the middle); double click: opened. The tags picked added to them, \
                   or taken from them. Deselect all, or Esc.",
        },
        Part {
            name: "Folder",
            does: "The show's resources: F:\\Stargate\\shows-refs, or the folder chosen, out of the repository (it is public). Paste a picture: \
                   a screen taken (Win+Shift+S) or picture files copied, kept with the tags picked. Choose another: the pictures kept and \
                   tagged move there with their tags (none written over), the frames given their short names; the same folder again: its \
                   frames renamed. Read it again: the pictures put in by hand since.",
        },
        Part {
            name: "Large view",
            does: "A tile double-clicked, seen large: stepped a frame or a second at a time, or to the tile before or after; chosen, tagged, \
                   saved, its time copied.",
        },
    ],
    keys: &KEYS,
};

/// The large view's keys, then the tiles' (the video's and the resources' pictures).
const KEYS: [Key; 13] = [
    Key { key: "Left, Right", verb: Verb::Press, does: "a frame" },
    Key { key: "Shift + Left, Right", verb: Verb::Press, does: "a second" },
    Key { key: "Up, Down", verb: Verb::Press, does: "the tile before, after" },
    Key { key: "K", verb: Verb::Press, does: "choose" },
    Key { key: "F", verb: Verb::Press, does: "tag with the tags picked" },
    Key { key: "S", verb: Verb::Press, does: "save" },
    Key { key: "C", verb: Verb::Press, does: "copy the time" },
    Key { key: "Esc", verb: Verb::Press, does: "the tiles" },
    Key { key: "Click, Ctrl + Click", verb: Verb::Press, does: "choose one, or let it go" },
    Key { key: "Shift + Click", verb: Verb::Press, does: "choose the run, or let it go" },
    Key { key: "Ctrl + Shift + Click", verb: Verb::Press, does: "add the run" },
    Key { key: "Double click", verb: Verb::Press, does: "open" },
    Key { key: "Esc", verb: Verb::Press, does: "deselect all" },
];

/// The large view's keys, hinted in its bottom right.
pub const VIEW_KEYS: &[Key] = KEYS.split_at(8).0;

/// The tiles' keys, the video's and the resources' pictures, hinted in their bottom right.
pub const TILE_KEYS: &[Key] = KEYS.split_at(8).1;

/// The videos' kinds, by their files' extensions (those Windows' dialog offers to open).
pub const VIDEOS: [&str; 10] = ["mkv", "mp4", "avi", "m4v", "mov", "webm", "ts", "vob", "mpg", "wmv"];

/// Whether a file is a video the tool opens, by its extension.
pub fn is_video(file: &std::path::Path) -> bool {
    file.extension().is_some_and(|x| VIDEOS.iter().any(|v| x.eq_ignore_ascii_case(v)))
}
