//! The DHD used by hand in Play in 3D (today's `web/src/tuner/camera/dhdUse.ts`): what its key asks (tapped beside it, the camera goes over its
//! dial; through his eyes, what is in the middle of the view is pressed; held, the mouse appears and the view follows it a little), which of its
//! parts is at a point of the view, where the camera goes over its dial, where the address book goes and what becomes of it (`view`). In metres, y
//! up, z towards the viewer from the gate's plane. Held to today's: `tests/dhd_use.rs`.
//! Its hints are told as which they are, not by their words. Not here: the hand's own motion (today's `dhdHand.ts`).
pub mod view;

use forms::dhd::layout::DhdKey;
use forms::dhd::place::DhdPlace;
pub use forms::dhd::told::Spot;
use rules::gate::{Direction, GateEvent, GatePhase, GateState};

pub use view::{Eye, Place, Size, aside_of, between, book_aside, book_beside, over_dial, part_at, part_on, pressed_at, seen_at, way_at};

/// Held longer than this, its key asks for the mouse where one is; let go sooner, it is tapped, ms.
pub const HOLD: f64 = 220.0;
/// How the DHD is used: not; the mouse there while its key is held; the camera over its dial, until one leaves it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Using {
    #[default]
    No,
    Held,
    Dial,
}
/// `since`: when its key went down (ms), none: it isn't, or that press is spent; `there`: the DHD was within reach as it did; `taps`: tapped this
/// very beat through his eyes, to press what is in the middle of the view.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Use {
    pub using: Using,
    pub since: Option<f64>,
    pub there: bool,
    pub taps: bool,
}
pub const UNUSED: Use = Use { using: Using::No, since: None, there: false, taps: false };
/// How far from it one is, beside it: within reach, or near enough to stay over its dial.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Near {
    Reach,
    Beside,
}
/// Its key since the last beat, and now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Key {
    pub pressed: bool,
    pub down: bool,
}

/// Its key, each beat; how near the DHD is; `eyes`: one sees through his eyes, and the camera never goes over the dial.
pub fn used(u: Use, now: f64, key: Key, near: Option<Near>, eyes: bool) -> Use {
    // Over the dial, its key takes the camera back at once.
    if u.using == Using::Dial {
        return if near.is_some() && !key.pressed { u } else { UNUSED };
    }
    let (since, there) = if key.pressed { (Some(now), near == Some(Near::Reach)) } else { (u.since, u.there) };
    let Some(since) = since else { return UNUSED };
    if key.down {
        let using = if u.using == Using::Held || now - since >= HOLD { Using::Held } else { Using::No };
        return Use { using, since: Some(since), there, taps: false };
    }
    if u.using == Using::Held {
        return UNUSED;
    }
    if eyes {
        return if near.is_some() || there { Use { there, taps: true, ..UNUSED } } else { UNUSED };
    }
    if there { Use { using: Using::Dial, ..UNUSED } } else { UNUSED }
}

/// Its key tapped through his eyes, within reach, on its red button, the DHD wholly idle: the address book opens; else what is looked at is pressed.
pub fn opens_book(u: Use, part: Option<Spot>, idle: bool, reached: bool) -> bool {
    u.taps && part == Some(Spot::Dome) && idle && reached
}
/// Whether the view turns a little after the mouse: only while its key is held with nothing open over the view.
pub fn follows(u: Use, menu: bool) -> bool {
    u.using == Using::Held && !menu
}
/// The DHD wholly idle: the gate shut and nothing pressed on it (today's `CameraTrial.tsx`, of the state's phase and `pressedSoFar`).
pub fn idle(gate: Option<&GateState>) -> bool {
    gate.is_none_or(|g| g.phase == GatePhase::Idle && (g.direction != Some(Direction::Outbound) || g.dialed.is_empty()))
}
/// What pressing a part of it asks of the gate's rules, by one who came through the wormhole that stands there or not (`came`: he may shut it) (today's `useDialling.ts` `press`): its red button, or a key's symbol. None: no such key.
pub fn pressed(part: Spot, keys: &[DhdKey], planet_id: u32, came: bool) -> Option<GateEvent> {
    match part {
        Spot::Dome => Some(GateEvent::PressActivate { planet_id, can_close_inbound: came }),
        Spot::Key(k) => keys.get(k).map(|key| GateEvent::PressGlyph { planet_id, glyph: key.glyph.id }),
    }
}

/// How a hint's key is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    Press,
    Hold,
}
/// What it does: "to use the DHD", "for the address book", "to press the red button", "to press the symbol", "for the mouse".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    UseDhd,
    AddressBook,
    RedButton,
    Symbol,
    Mouse,
}
/// A control hint (today's `Hint`, its key's name and its words left to who shows it; on a controller, X).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hint {
    pub how: How,
    pub what: What,
}
/// What its key would do beside the DHD now, and only that: from behind him, the DHD used; through his eyes, what is `aimed` at, else the mouse.
pub fn dhd_hint(eyes: bool, idle: bool, aimed: Option<Spot>) -> Hint {
    let press = |what| Hint { how: How::Press, what };
    match aimed {
        _ if !eyes => press(What::UseDhd),
        Some(Spot::Dome) => press(if idle { What::AddressBook } else { What::RedButton }),
        Some(Spot::Key(_)) => press(What::Symbol),
        None => Hint { how: How::Hold, what: What::Mouse },
    }
}

/// Its key held, the view follows the mouse a little: this much of the way from where it looks to what the mouse is on, in so many seconds.
pub const STICKS_SHARE: f64 = 0.28;
pub const STICKS_TAKES: f64 = 0.5;

/// The address book: shut; open by its key, anywhere, until that is pressed again; by itself over the dial, until one leaves it; or by the
/// interaction key at a DHD wholly idle, through his eyes, until one goes out of its reach.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Book {
    #[default]
    Shut,
    Key,
    Dial,
    Dhd,
}
/// What happens to it: its key pressed; the camera goes over the dial; leaves it; the DHD's key opens it; one goes out of its reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    Key,
    Over,
    Left,
    Dhd,
    Away,
}
pub fn book_after(was: Book, what: Does) -> Book {
    let shut = was == Book::Shut;
    match what {
        Does::Key => {
            if shut {
                Book::Key
            } else {
                Book::Shut
            }
        }
        Does::Over => {
            if shut {
                Book::Dial
            } else {
                was
            }
        }
        Does::Dhd => {
            if shut {
                Book::Dhd
            } else {
                was
            }
        }
        Does::Away => {
            if was == Book::Dhd {
                Book::Shut
            } else {
                was
            }
        }
        Does::Left => {
            if was == Book::Dial {
                Book::Shut
            } else {
                was
            }
        }
    }
}

/// Whether whoever stands beside the DHD (`who`: x, z) is on that eye's side of it (`eye`: x, z): in the way of its dial, or too big beside it.
pub fn in_the_way(eye: [f64; 2], place: &DhdPlace, who: [f64; 2]) -> bool {
    (who[0] - place.x) * (eye[0] - place.x) + (who[1] - place.z) * (eye[1] - place.z) > 0.0
}
