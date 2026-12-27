//! The tool's help (`ui::help`, docs/ascended-editor-plan part 03 §1): what it is for, its parts (each one's "?"), its keys (the large
//! view's hints, `VIEW_KEYS`, a picture's, `PICTURE_KEYS`, then the tiles', `TILE_KEYS`): the editor's Helpbook shows the same. And the videos it opens, by their
//! files' kinds.
use ui::help::{Key, Page, Part, Verb};

pub const HELP: Page = Page {
    about: "A video's frames as tiles, to find a shot of the show quickly, and the show's resources: pictures tagged by subject. ffmpeg \
            reads any codec; nothing leaves this computer.",
    parts: &[
        Part {
            name: "Spacing",
            does: "Which frames become tiles. Every tile is made, those in view first, the rest in the background (the thin amber line says how \
                   far), kept in the system's temporary folder while the tool is open (2 GB at most) and removed when it closes. A small lime \
                   tag marks a tile whose frames are kept already.",
        },
        Part {
            name: "Shots",
            does: "Each shot: the first frame after each cut, by ffmpeg's scene score of every frame. Threshold: how much a frame must change \
                   from the one before to be a cut; lower finds more. Moved at once, no new scan.",
        },
        Part {
            name: "Tags",
            does: "Subjects (the DHD, the gate room, a light) for the work to come. Those picked are given to the frames chosen as they are kept in \
                   the resources (Keep, or F in the large view), four frames at once; frames kept are then no longer chosen. Last used: the last sets of tags, picked whole at a \
                   click. Amber: a tag a session asked for, no picture yet; its words on hover say what to find.",
        },
        Part {
            name: "Saving",
            does: "Frames saved are PNG files at the video's full size, named short with no space: the show and episode, the time, the tags \
                   picked (sg1-s01e02_12-34.000_gate-dhd.png). In a folder beside the video, or another one, kept for the next videos.",
        },
        Part {
            name: "Pictures",
            does: "Every picture in the show's resources, those put in by hand too. Pick tags to see those that have them all: each tag's figure is \
                   then of the pictures shown. From: those of one video, or of elsewhere.",
        },
        Part {
            name: "Chosen pictures",
            does: "The tags of the pictures chosen, or of the one seen large. A full square: all have it, a click takes it from them; half: some \
                   have it, a click gives it to all; empty: none. Written at once; the arrow at the bottom right undoes the last change. Esc: nothing chosen, the tags \
                   pick what is shown again.",
        },
        Part {
            name: "Folder",
            does: "The show's resources: F:\\Stargate\\shows-refs, or the folder chosen, out of the repository (it is public). Moved elsewhere: the \
                   pictures kept and tagged go there with their tags (none written over), the frames given their short names; the same folder \
                   again: its frames renamed.",
        },
        Part {
            name: "Chosen",
            does: "Click a tile anywhere to choose it, again to let it go; Shift+click: the tiles from the one last clicked, in place of those \
                   chosen; Ctrl+Shift+click: added. On the scroll bar: green, chosen; amber, the tile last opened; lime at its left, kept already; the bar dragged onto a green \
                   mark shows its tile in the middle.",
        },
        Part {
            name: "Large view",
            does: "A tile double-clicked, seen large: stepped a frame or a second at a time, or to the tile before or after; the line under it is the \
                   whole video, a click goes there. A picture of the resources too: V opens its video at its frame.",
        },
    ],
    keys: &KEYS,
};

/// The keys of the large view, then of a picture seen large, then of the tiles (the video's and the resources' pictures).
const KEYS: [Key; 19] = [
    Key { key: "Left, Right", verb: Verb::Press, does: "a frame" },
    Key { key: "Shift + Left, Right", verb: Verb::Press, does: "a second" },
    Key { key: "Up, Down", verb: Verb::Press, does: "a tile" },
    Key { key: "K", verb: Verb::Press, does: "choose" },
    Key { key: "F", verb: Verb::Press, does: "keep" },
    Key { key: "S", verb: Verb::Press, does: "save" },
    Key { key: "C", verb: Verb::Press, does: "copy the time" },
    Key { key: "Esc", verb: Verb::Press, does: "the tiles" },
    Key { key: "Left, Right", verb: Verb::Press, does: "a picture" },
    Key { key: "K", verb: Verb::Press, does: "choose" },
    Key { key: "V", verb: Verb::Press, does: "its video there" },
    Key { key: "Esc", verb: Verb::Press, does: "the pictures" },
    Key { key: "Click", verb: Verb::Press, does: "choose" },
    Key { key: "Shift + Click", verb: Verb::Press, does: "all between" },
    Key { key: "Ctrl + Shift + Click", verb: Verb::Press, does: "add all between" },
    Key { key: "Double click", verb: Verb::Press, does: "open" },
    Key { key: "Ctrl + A", verb: Verb::Press, does: "all" },
    Key { key: "T", verb: Verb::Press, does: "find a tag" },
    Key { key: "Esc", verb: Verb::Press, does: "deselect" },
];

/// The large view's keys, hinted in the bottom right.
pub const VIEW_KEYS: &[Key] = KEYS.split_at(8).0;

/// The keys of a picture of the resources seen large.
pub const PICTURE_KEYS: &[Key] = KEYS.split_at(8).1.split_at(4).0;

/// The tiles' keys, the video's and the resources' pictures.
pub const TILE_KEYS: &[Key] = KEYS.split_at(12).1;

/// The videos' kinds, by their files' extensions (those Windows' dialog offers to open).
pub const VIDEOS: [&str; 10] = ["mkv", "mp4", "avi", "m4v", "mov", "webm", "ts", "vob", "mpg", "wmv"];

/// Whether a file is a video the tool opens, by its extension.
pub fn is_video(file: &std::path::Path) -> bool {
    file.extension().is_some_and(|x| VIDEOS.iter().any(|v| x.eq_ignore_ascii_case(v)))
}
