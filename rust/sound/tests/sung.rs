//! Birds, owls and far beasts by real notes (`sung.rs`): each singer's notes all there, each kind as loud as the made voice it takes the place of, a bird known by
//! its song and never singing it twice alike, begun and ended with no click.
use std::path::Path;

use sound::RATE;
use sound::beasts::Beast;
use sound::calls::{Phrase, SongKind};
use sound::clips::Clips;
use sound::flock::Flock;
use sound::life::song;
use sound::made::Gen;
use sound::songs::Song;
use sound::sung::{Sung, asked};

use SongKind::*;
const DAY: [SongKind; 8] = [Whistle, Trill, Warble, Chirps, Coo, Caw, Cry, Pipe];
const NIGHT: [SongKind; 2] = [Hoot, Churr];
const FAR: [SongKind; 3] = [Howl, Bugle, Bellow];

fn read() -> Clips {
    let (clips, wrong) = Clips::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("recordings"));
    assert!(wrong.is_empty(), "{wrong:?}");
    clips
}
fn pitch(k: SongKind) -> f32 {
    let (a, b) = song(k).0;
    (a * b).sqrt()
}
fn played(mut g: Gen, clips: &Clips) -> Vec<f32> {
    let (mut all, mut out) = (Vec::new(), [0.0; 128]);
    while all.len() < (25.0 * RATE) as usize {
        let on = g.fill(&mut out, clips, RATE);
        all.extend(out);
        if !on {
            break;
        }
    }
    all
}
/// Its loudest so many s, dBFS.
fn calling(x: &[f32], long: f32) -> f32 {
    let n = (long * RATE) as usize;
    let of = |k: usize| x[k..].iter().take(n).map(|v| v * v).sum::<f32>() / n as f32;
    10.0 * (0..x.len()).step_by(n / 8).map(of).fold(1e-12, f32::max).log10()
}
fn made(k: SongKind, seed: u32) -> Gen {
    match k {
        _ if Song::is(k) => Gen::Song(Song::new(k, pitch(k), (seed, 7 * seed))),
        _ if Beast::is(k) => Gen::Beast(Beast::new(k, pitch(k), (seed, 7 * seed))),
        _ => Gen::Phrase(Phrase::new(k, pitch(k), seed)),
    }
}

#[test]
fn every_singer_has_the_notes_asked_of_it() {
    let clips = read();
    for (name, most) in asked() {
        let k = clips.find(name).unwrap_or_else(|| panic!("{name}: no such recording"));
        let has = clips.takes[k].parts.len();
        println!("{name}: {has} notes, up to the {most}th asked");
        assert!(has > usize::from(most), "{name}: {has} notes, the {most}th asked");
    }
}

#[test]
fn each_singer_is_as_loud_as_the_made_voice_it_takes_the_place_of() {
    let clips = read();
    let mut wrong = Vec::new();
    for k in DAY.into_iter().chain(NIGHT).chain(FAR) {
        let long = if Beast::is(k) { 0.5 } else { 0.2 };
        let old = (1..9).map(|s| calling(&played(made(k, s), &clips), long)).sum::<f32>() / 8.0;
        // (By singer: a species is one of them.)
        let mut by: std::collections::BTreeMap<usize, Vec<f32>> = std::collections::BTreeMap::new();
        let (mut longest, mut peak) = (0.0f32, 0.0f32);
        for bird in 1..40u32 {
            let s = Sung::new(&clips, k, pitch(k), (bird, 7 * bird)).unwrap_or_else(|| panic!("{k:?}: nobody"));
            longest = longest.max(s.length());
            let x = played(Gen::Sung(s), &clips);
            peak = x.iter().fold(peak, |a, b| a.max(b.abs()));
            by.entry(s.by()).or_default().push(calling(&x, long));
        }
        for (clip, all) in by {
            let off = all.iter().sum::<f32>() / all.len() as f32 - old;
            println!("{k:?} by {}: {off:+.1} dB from the made one's {old:.1}, {} songs", clips.names[clip], all.len());
            if off.abs() > 2.5 {
                wrong.push((k, clips.names[clip].clone(), off));
            }
        }
        println!("{k:?}: the longest {longest:.1} s, peak {peak:.2}");
        assert!((0.1..14.0).contains(&longest), "{k:?}: {longest:.1} s");
    }
    assert!(wrong.is_empty(), "{wrong:.1?}");
}

#[test]
fn a_bird_keeps_its_few_tunes_and_never_sings_one_twice_alike() {
    let clips = read();
    for k in DAY {
        let order = |bird: u32, take: u32| Sung::new(&clips, k, pitch(k), (bird, take)).map(|s| (s.by(), s.notes().iter().map(|n| n.take).collect::<Vec<_>>(), s.notes().to_vec()));
        let (mut others, mut birds) = (0, std::collections::HashSet::new());
        for bird in 1..13u32 {
            let all: Vec<_> = (0..12).filter_map(|t| order(bird, 900 + 31 * t)).collect();
            assert!(all.iter().all(|s| s.0 == all[0].0), "{k:?}: a bird is one singer");
            assert!(all.windows(2).all(|p| p[0].2 != p[1].2), "{k:?}: twice alike");
            let tunes: std::collections::HashSet<_> = all.iter().map(|s| s.1.iter().take(2).copied().collect::<Vec<_>>()).collect();
            others += usize::from(!birds.insert((all[0].0, all[0].1.clone())));
            assert!(!matches!(k, Whistle | Warble) || tunes.len() <= 5, "{k:?}: {} beginnings in 12 songs", tunes.len());
        }
        println!("{k:?}: {others} of 12 birds begin with a song another had");
    }
}

#[test]
fn a_song_begins_and_ends_with_no_click_whatever_the_blocks() {
    let clips = read();
    for k in DAY.into_iter().chain(NIGHT).chain(FAR) {
        for bird in 1..9u32 {
            let Some(s) = Sung::new(&clips, k, 1.2 * pitch(k), (bird, 3)) else { continue };
            let x = played(Gen::Sung(s), &clips);
            let top = x.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            assert!(x[0].abs() < 0.05 * top && x[x.len() - 32..].iter().all(|v| v.abs() < 0.02 * top), "{k:?} {bird}");
            assert!((x.len() as f32 / RATE - s.length()).abs() < 0.05, "{k:?} {bird}: {} s, told {}", x.len() as f32 / RATE, s.length());
        }
    }
}

#[test]
fn the_birds_afar_sing_by_real_notes_too() {
    let clips = read();
    let mut f = Flock::new([Some((Whistle, pitch(Whistle), 3)), Some((Warble, pitch(Warble), 8)), None, None], 5, RATE);
    let mut x = vec![0.0; 30 * 48_000 / 128 * 128];
    let mut none = f;
    x.chunks_mut(128).for_each(|c| {
        f.fill(c, &clips, RATE);
    });
    let level = |x: &[f32]| 10.0 * (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).log10();
    let real = level(&x);
    x.chunks_mut(128).for_each(|c| {
        none.fill(c, &Clips::default(), RATE);
    });
    println!("afar: {real:.1} dBFS by real notes, {:.1} made", level(&x));
    assert!((real - level(&x)).abs() < 3.0);
}

#[test]
fn a_real_frog_is_as_loud_as_the_made_one_and_calls_in_its_own_time() {
    use base::stream::Stream;
    use sound::calls::{ChorusKind, call_of};
    use sound::nights::{Caller, Voice, nature};
    let clips = read();
    let heard = |c: Caller| {
        let (mut g, mut x) = (Gen::Caller(c), vec![0.0; 40 * 48_000 / 128 * 128]);
        x.chunks_mut(128).for_each(|o| {
            g.fill(o, &clips, RATE);
        });
        x
    };
    let (mut all, mut same) = (Vec::new(), 0);
    for seed in 1..25u32 {
        let call = call_of(ChorusKind::Frogs, &mut Stream::new(seed, 1));
        let made = Caller::new((Voice::Frog, nature(Voice::Frog)), call, (seed, 0), 0.0, 1.0);
        let (old, new) = (heard(made), heard(made.real(&clips)));
        if old == new {
            same += 1;
            continue;
        }
        let (a, b) = (calling(&old, 0.1), calling(&new, 0.1));
        println!("a frog at {:.0} Hz, {} beats: made {a:.1} dBFS, real {b:.1}", call.hz, call.pulses);
        if a > -60.0 && b > -60.0 {
            all.push(b - a);
        }
    }
    let mean = all.iter().sum::<f32>() / all.len() as f32;
    println!("{} of 24 are real, {mean:+.1} dB from the made ones; {same} stay made", all.len());
    assert!(all.len() > 6 && mean.abs() < 2.0);
}
