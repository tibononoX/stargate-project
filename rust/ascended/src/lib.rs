//! The Ascended Editor (docs/ASCENDED_EDITOR_PLAN.md; rust/docs/systems/the-ascended-editor.md): the owner's own program that runs the Rust
//! game inside, through `desk` as a library, to see and set what it makes. Never shipped, served nor installed.
pub mod by_hand;
pub mod aim;
pub mod bounded;
pub mod brought;
pub mod coming;
pub mod dock;
pub mod editor;
pub mod families;
pub mod helpbook;
pub mod host;
pub mod layout;
pub mod models;
pub mod orbit;
pub mod outs;
pub mod overlaid;
pub mod planet;
pub mod textures;
pub mod saved;
pub mod settings;
pub mod ships;
pub mod sounds;
pub mod state;
pub mod stood;
pub mod strip;
pub mod tab;
pub mod tabs;
pub mod tools;
pub mod view;
pub mod views;
pub mod whose;
pub mod wormhole;

pub const HELP: &str = "ascended [told]: the Ascended Editor, the game's world in a view, flying first (F6 on foot)
  --world=3000      the world opened (3000 if none, and no --resume)
  --resume          where the game was last (resume.txt), flying; never written by the editor
  --at=25.871,41.296, --from=0,12,60,0,5, --hour=10   where and when, as the game takes them
  --who=<name>      whose copy it is, in the window's heading, with what its turn at the computer is for
  --quiet           no sound
  --vulkan          by Vulkan, not Direct3D 12
  --logs=<folder>   where reports of faults go; logs/ascended/ if none
  --drive=<folder>  given orders by files written there, while open: rust/docs/recipes/driving-an-open-copy.md; its window behind the others,
                    silent, its state file read, never written
  --open=<world>    that world opened in place once the first is shown, as the Worlds tab opens one (3000, 3000,2, ...)
  --shot=<file>     the window's picture written there (four bytes a pixel, its size told), some frames after the world is shown, then it shuts;
                    the state file read, never written
  --hear=<file> \"Woods\" Dawn \"30 s\"   no window: a cover heard as the order `sound` has it, a minute of it (or so long) written: its sound, its
                    picture in time and by pitch, its figures, which are said too
  --size=<w>x<h>    the window's first size, pixels
  --state=<file>    the state file read and written; ascended.json in rust/ if none";
