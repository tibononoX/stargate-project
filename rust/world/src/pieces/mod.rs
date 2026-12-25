//! The land drawn: which pieces of it an eye sees, each as fine as it is near; which are to be made, and what their rule is given. The card makes them and draws
//! them: nothing here knows it.
pub mod afar;
pub mod air_shade;
pub mod bounds;
pub mod nodes;
pub mod round;
pub mod shade;

pub use nodes::{Detail, Node};
pub use round::{Land, Making, PAGES, Pages, Paging, Quarter, ROOM, Seen};
