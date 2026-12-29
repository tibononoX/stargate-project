//! What lies over his walk: how he holds himself (`body::holds`: standing, going, crouched, in the air), changed by each of `OVER` in turn, always in this order. Each is given
//! him this moment (`Frame`) and his hold, and gives the hold back; what of it takes its time has a line in `body::follows`. After them his pose is made of the hold,
//! his feet kept where they hold (`body::finish`), and last of all what swings on him goes after his bones (`springs`).
//! His hand put out to a thing he uses is over all of it, on his bones themselves, whatever moves him (`reaches`).
//! To add one: its function in a file here, its line in `OVER`. Walking and running as recorded (`body::played`) he is posed by the recording: only `springs` is over that.
mod gazes;
pub mod gestures;
mod leans;
pub mod reaches;
mod sinks;
pub mod springs;

use super::body::steps::Frame;
use forms::person::pose::{Bend, Hold};

type Over = fn(&mut Frame<'_>, Hold) -> Hold;
/// (His hands' business last: it reaches for places on him, where the others have put him.)
const OVER: [Over; 4] = [leans::leans, gazes::gazes, sinks::sinks, gestures::does];

pub(super) fn over(him: &mut Frame<'_>, hold: Hold) -> Hold {
    OVER.iter().fold(hold, |hold, one| one(him, hold))
}
fn plus(b: Bend, forward: f64, left: f64, roll: f64) -> Bend {
    [b[0] + forward, b[1] + left, b[2] + roll]
}
