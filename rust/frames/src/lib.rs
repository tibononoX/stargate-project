//! The frame tiles (the owner's request, 2026-12-21): a video on this computer as tiles of its frames, to find a shot of the show quickly.
//! A program of its own, for the kit of tools to come: `frames [video] [--ffmpeg=<folder>]` (docs/systems/frame-tiles.md). Its door for
//! the Ascended Editor's Tools (docs/ascended-editor-plan, part 03 §5): `FrameTiles` (`new`, `open`, `ui`, `set_budget`), `HELP`, `is_video`.
mod act;
mod app;
pub mod bar;
pub mod decode;
pub mod gallery;
mod grid;
mod head;
mod icons;
mod large;
mod layout;
pub mod names;
pub mod outside;
mod page;
pub mod probe;
pub mod resources;
pub mod scan;
pub mod select;
pub mod settings;
pub mod spacing;
pub mod store;
mod tags;
pub mod transfer;
mod viewer;

use std::path::PathBuf;
use std::sync::Arc;

pub use app::{BUDGET, Choice, FrameTiles, TILE, shares};
pub use layout::{TALL, WIDE};
pub use page::{HELP, PICTURE_KEYS, TILE_KEYS, VIDEOS, VIEW_KEYS, is_video};

/// What the threads beside the window send the tool; each wakes the window.
pub enum Msg {
    /// The settings kept, the resources' folder and their tags, read as the tool opens.
    Started(Box<settings::Started>),
    Probed(Result<probe::Video, String>),
    /// A picture from the decoder of this number (one made again for another video or rate decodes under a new one).
    Picture(u32, decode::Picture),
    /// Frames ffmpeg never gave (past the video's end, a broken file); for the view or not.
    Missing(u32, Vec<u64>, bool),
    /// More tiles made in the background by the decoder of this number (on disk: `store`).
    Made(u32),
    /// Scores of the scan of this number (one started again sends under a new one).
    Scores(u32, Vec<spacing::Score>),
    /// How far the scan of this number is, 0 to 1.
    Scanned(u32, f32),
    /// Frames kept or saved, of the job of this number: so many made of so many (all: it is done, the background goes on).
    Step(u32, usize, usize),
    Saved(Result<String, String>),
    /// Frames or pictures tagged in the show's resources, or why not.
    Kept(Result<String, String>),
    /// These frames, kept: no longer chosen.
    Framed(Vec<u64>),
    /// A picture of the resources read at this size, for its tile or large (none: it can't be).
    Thumb(String, [u32; 2], Option<Vec<u8>>),
    /// The videos in the folder of the one opened, by name.
    Beside(Vec<PathBuf>),
    /// The tags and the index of the resources in this folder, read (or why they can't be).
    Shelf(PathBuf, Result<resources::Read, String>),
    /// A tag added, by the name it is kept under; or why not.
    Added(Result<String, String>),
    /// The pictures in the resources of this folder.
    Listed(PathBuf, Vec<String>),
    /// Something to say: a file not written, a folder not opened.
    Note(String),
    Opened(Option<PathBuf>),
    Folder(Option<PathBuf>),
    /// The folder the show's resources are kept in, chosen.
    Resources(Option<PathBuf>),
    /// The resources moved to this folder (or renamed in it), what was done said; or why not.
    Moved(PathBuf, Result<String, String>),
    Copied(bool),
}

/// How a thread sends to the tool.
pub type Sent = Arc<dyn Fn(Msg) + Send + Sync>;
