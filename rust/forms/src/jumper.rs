//! Today's puddle jumper as it is drawn (today's `web/src/tuner/ships/`): its model, every mesh its makers build, at each level of detail; what the
//! card is told as Play in 3D draws it (`told`); what one walks on in it (`solid`). Held to today's: `tests/jumper_told.rs`.
pub mod bodies;
pub mod bulkhead;
pub mod cabin;
pub mod cells;
pub mod cockpit;
pub mod controls;
pub mod dash;
pub mod engine;
pub mod hull;
pub mod laid;
pub mod lit;
pub mod mesh;
pub mod nooks;
pub mod pods;
pub mod ramp;
pub mod relief;
pub mod room;
pub mod seat;
pub mod shape;
pub mod sheet;
pub mod side;
pub mod solid;
pub mod told;
pub mod trig;
pub mod weapons;
pub mod windshield;

pub type V3 = [f64; 3];
pub type P2 = [f64; 2];
