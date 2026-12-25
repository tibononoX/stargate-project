//! What the game is heard through (docs/systems/what-is-heard.md): what the device says it is, headphones or how many speakers; the player's choice over it;
//! which of its channels each speaker is.
use cpal::traits::DeviceTrait;
use cpal::{Device, DeviceType};
use sound::ears::{Ears, HEADS, Layout};
use ui::settings::Through;

/// The head headphones are heard by, of `HEADS`, until another is chosen.
pub const HEAD: usize = 1;
/// What headphones are named that a system takes for speakers (those with a sound card of their own, on a USB port, often are).
const NAMED: [&str; 11] = ["headphone", "headset", "earphone", "earbud", "airpods", " buds", "casque", "écouteur", "ecouteur", "kopfhörer", "auricular"];

/// A device: its channels, and whether it is worn on the ears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Found {
    pub ch: usize,
    pub worn: bool,
}
impl Found {
    /// No device: as headphones would have it.
    pub const NONE: Found = Found { ch: 2, worn: true };

    pub fn of(dev: &Device, ch: usize) -> Found {
        let worn = dev.description().is_ok_and(|d| worn(d.device_type(), &[d.name(), d.driver().unwrap_or("")]));
        Found { ch, worn }
    }
}
/// By what it says it is, else by its names.
fn worn(kind: DeviceType, names: &[&str]) -> bool {
    match kind {
        DeviceType::Headphones | DeviceType::Headset | DeviceType::Earpiece | DeviceType::HearingAid => true,
        _ => names.iter().any(|n| NAMED.iter().any(|w| n.to_lowercase().contains(w))),
    }
}

/// What it is to be heard through.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum By {
    /// As the device was found.
    Auto,
    /// By which head, of `HEADS`.
    Headphones(usize),
    /// These, or the device's own.
    Speakers(Option<Layout>),
}
impl By {
    /// The player's choice.
    pub fn chosen(t: Through) -> By {
        match t {
            Through::Auto => By::Auto,
            Through::Headphones => By::Headphones(HEAD),
            Through::Stereo => By::Speakers(Some(Layout::Stereo)),
            Through::Two1 => By::Speakers(Some(Layout::Two1)),
            Through::Quad => By::Speakers(Some(Layout::Quad)),
            Through::Five1 => By::Speakers(Some(Layout::Five1)),
            Through::Seven1 => By::Speakers(Some(Layout::Seven1)),
        }
    }
    /// The ears that makes on a device: speakers it has not are never played to, its own are.
    pub fn ears(self, on: Found) -> Ears {
        let own = Layout::of(on.ch);
        match self {
            By::Headphones(head) => Ears::Headphones(HEADS[head.min(HEADS.len() - 1)]),
            By::Auto if on.worn => Ears::Headphones(HEADS[HEAD]),
            By::Speakers(Some(l)) if l.on(on.ch).is_some() => Ears::Speakers(l),
            By::Auto | By::Speakers(_) => Ears::Speakers(own),
        }
    }
}
/// The same, as the options name it.
pub fn named(e: Ears) -> Through {
    match e {
        Ears::Headphones(_) => Through::Headphones,
        Ears::Speakers(Layout::Stereo) => Through::Stereo,
        Ears::Speakers(Layout::Two1) => Through::Two1,
        Ears::Speakers(Layout::Quad) => Through::Quad,
        Ears::Speakers(Layout::Five1) => Through::Five1,
        Ears::Speakers(Layout::Seven1) => Through::Seven1,
    }
}

/// Which of `Through::ALL` a device can play, for the options to list.
pub fn offered(on: Found) -> [bool; Through::ALL.len()] {
    Through::ALL.map(|t| t == Through::Auto || named(By::chosen(t).ears(on)) == t)
}

/// What was made for the ears put on the device's channels, nothing on the others; a device of one has the two of them together.
pub fn put(ears: Ears, made: &[f32], frame: &mut [f32]) {
    frame.fill(0.0);
    let to = match ears {
        Ears::Headphones(_) => Layout::Stereo,
        Ears::Speakers(l) => l,
    };
    match (to.on(frame.len()), frame) {
        (Some(on), frame) => on.iter().zip(made).for_each(|(c, v)| frame[*c] = *v),
        (None, [one]) => *one = 0.5 * made.iter().take(2).sum::<f32>(),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn device(ch: usize, worn: bool) -> Found {
        Found { ch, worn }
    }

    #[test]
    fn the_device_is_taken_for_what_it_is() {
        for (kind, name, is) in [
            (DeviceType::Headphones, "Headphones", true),
            (DeviceType::Headset, "Headset", true),
            (DeviceType::Speaker, "Speakers", false),
            (DeviceType::Unknown, "TV (HDMI)", false),
            (DeviceType::Speaker, "Casque (USB)", true),
            (DeviceType::Speaker, "Speakers (Gaming Headset)", true),
        ] {
            assert_eq!(worn(kind, &[name]), is, "{kind:?}, {name}");
        }
        let auto = |ch, worn| named(By::Auto.ears(device(ch, worn)));
        assert_eq!([auto(2, true), auto(8, true)], [Through::Headphones; 2]);
        let speakers = [(1, Through::Stereo), (2, Through::Stereo), (3, Through::Two1), (4, Through::Quad), (6, Through::Five1), (8, Through::Seven1)];
        for (ch, is) in speakers {
            assert_eq!(auto(ch, false), is, "{ch} channels");
        }
    }
    #[test]
    fn the_players_choice_wins_where_the_device_can() {
        for t in Through::ALL.into_iter().filter(|t| *t != Through::Auto) {
            for worn in [false, true] {
                assert_eq!(named(By::chosen(t).ears(device(8, worn))), t);
            }
        }
        // (Not on two channels: what is made for eight would be heard in two of them, the rest lost.)
        assert_eq!(named(By::chosen(Through::Seven1).ears(device(2, false))), Through::Stereo);
        assert_eq!(By::Headphones(2).ears(device(2, false)), Ears::Headphones(HEADS[2]));
    }
    #[test]
    fn only_what_the_device_can_play_is_offered() {
        let of = |ch| Through::ALL.into_iter().zip(offered(device(ch, false))).filter(|(_, can)| *can).map(|(t, _)| t).collect::<Vec<_>>();
        use Through::{Auto, Five1, Headphones, Quad, Seven1, Stereo, Two1};
        assert_eq!(of(2), [Auto, Headphones, Stereo]);
        assert_eq!(of(3), [Auto, Headphones, Stereo, Two1]);
        assert_eq!(of(6), [Auto, Headphones, Stereo, Two1, Quad, Five1]);
        assert_eq!(of(8), [Auto, Headphones, Stereo, Two1, Quad, Five1, Seven1]);
        assert_eq!(offered(device(2, true)), ui::settings::Sound::default().offered);
    }
    #[test]
    fn each_speaker_is_given_its_own_channel() {
        let of = |l: Layout, ch: usize| {
            let (made, mut frame) = ([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0], vec![9.0; ch]);
            put(Ears::Speakers(l), &made[..l.channels()], &mut frame);
            frame
        };
        assert_eq!(of(Layout::Two1, 6), [1.0, 2.0, 0.0, 3.0, 0.0, 0.0]);
        assert_eq!(of(Layout::Quad, 8), [1.0, 2.0, 0.0, 0.0, 3.0, 4.0, 0.0, 0.0]);
        assert_eq!(of(Layout::Five1, 6), [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(of(Layout::Stereo, 1), [1.5]);
        for l in [Layout::Stereo, Layout::Two1, Layout::Quad, Layout::Five1, Layout::Seven1] {
            for ch in 1..=8 {
                assert!(l.on(ch).is_none_or(|on| on.len() == l.channels() && on.iter().all(|c| *c < ch)), "{l:?} on {ch}");
            }
            assert!(Layout::of(l.channels()) == l && l.on(l.channels()).is_some());
        }
    }
    /// What each device plugged in here is taken for (nothing is played): `cargo test -p desk --lib what_this_machine_has -- --ignored --nocapture`.
    #[test]
    #[ignore = "tells of this machine alone"]
    fn what_this_machine_has() {
        use cpal::traits::HostTrait;
        let host = cpal::default_host();
        let tell = |which: &str, d: &Device| {
            let ch = d.default_output_config().map_or(0, |c| usize::from(c.channels()));
            let kind = d.description().map(|d| d.device_type());
            println!("{which}: {kind:?}, {ch} channels: {}", named(By::Auto.ears(Found::of(d, ch))).name());
        };
        host.default_output_device().iter().for_each(|d| tell("the one in use", d));
        host.output_devices().into_iter().flatten().for_each(|d| tell("another", &d));
    }
}
