//! The overview (docs/systems/the-overview.md): the owner's own window on the whole Rust project, what goes on now, what waits for them, what is
//! ahead, what came in. It reads what is kept already (the turns, the Claude app's sessions and their task lists, git, the docs) and draws it by the
//! processor alone, only when something it shows has changed.
pub mod clock;
pub mod handed;
pub mod live;
pub mod opens;
pub mod pages;
pub mod parts;
pub mod pictures;
pub mod read;
pub mod reader;
pub mod renew;
pub mod view;
pub use painted::{gate, paint};
