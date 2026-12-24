//! The day's birds (`songs.rs`), held to what a bird's song is: one can know the bird by it, it is never sung twice the same, it keeps to its band, and is as
//! loud as the phrase it takes the place of.
use sound::RATE;
use sound::calls::{Phrase, SongKind};
use sound::clips::Clips;
use sound::life::song;
use sound::made::Gen;
use sound::songs::Song;

const DAY: [SongKind; 8] = [SongKind::Whistle, SongKind::Trill, SongKind::Warble, SongKind::Chirps, SongKind::Coo, SongKind::Caw, SongKind::Cry, SongKind::Pipe];

/// The middle of what its kind may sing at, Hz.
fn pitch(k: SongKind) -> f32 {
    let (a, b) = song(k).0;
    0.5 * (a + b)
}
fn played(mut g: Gen) -> Vec<f32> {
    let mut all = Vec::new();
    let (clips, mut out) = (Clips::default(), [0.0; 64]);
    while all.len() < (20.0 * RATE) as usize {
        let on = g.fill(&mut out, &clips, RATE);
        all.extend(out);
        if !on {
            break;
        }
    }
    all
}
/// Its loudest fifth of a second, dBFS.
fn calling(x: &[f32]) -> f32 {
    let n = (0.2 * RATE) as usize;
    let of = |k: usize| x[k..].iter().take(n).map(|v| v * v).sum::<f32>() / n as f32;
    10.0 * (0..x.len()).step_by(n / 8).map(of).fold(1e-12, f32::max).log10()
}
/// How a song goes, whatever it is sung at: each note's pitch against the song's own middle, and how long it is.
fn shape(s: &Song) -> Vec<[f32; 2]> {
    let mean = s.notes().iter().map(|n| n.hz[1].ln()).sum::<f32>() / s.notes().len() as f32;
    s.notes().iter().map(|n| [n.hz[1].ln() - mean, (n.lasts).ln()]).collect()
}
/// How far from it the notes of another lie, each from the nearest it has.
fn apart(a: &[[f32; 2]], b: &[[f32; 2]]) -> f32 {
    let near = |n: &[f32; 2]| b.iter().map(|m| (n[0] - m[0]).hypot(0.3 * (n[1] - m[1]))).fold(f32::MAX, f32::min);
    a.iter().map(near).sum::<f32>() / a.len() as f32
}

#[test]
fn each_sings_as_loud_as_the_phrase_it_takes_the_place_of() {
    let mut off = Vec::new();
    for k in DAY {
        let (mut new, mut old, mut long, mut peak) = (0.0, 0.0, 0.0f32, 0.0f32);
        for seed in 1..13 {
            let song = Song::new(k, pitch(k), (seed, 7 * seed));
            long = long.max(song.length());
            let x = played(Gen::Song(song));
            assert!(x.iter().all(|v| v.is_finite()));
            peak = x.iter().fold(peak, |a, b| a.max(b.abs()));
            new += calling(&x) / 12.0;
            old += calling(&played(Gen::Phrase(Phrase::new(k, pitch(k), seed)))) / 12.0;
        }
        println!("{k:?}: {new:.1} dBFS as it sings, the phrase's {old:.1}; the longest {long:.1} s, peak {peak:.2}");
        assert!((0.1..9.0).contains(&long) && peak < 1.6);
        off.push((k, new - old));
    }
    assert!(off.iter().all(|o| o.1.abs() < 2.5), "{off:.1?}");
}

/// Two songs of one bird lie nearer to each other than those of two birds of a kind: it can be known by ear. Never the same twice for all that.
#[test]
fn a_bird_is_known_by_its_song_and_never_sings_it_twice_alike() {
    for k in DAY {
        let (mut own, mut others) = (0.0, 0.0);
        for bird in 1..25u32 {
            let sung = |bird: u32, take: u32| Song::new(k, pitch(k), (bird, take));
            let all: Vec<Vec<[f32; 2]>> = (0..6).map(|t| shape(&sung(bird, 90 + t))).collect();
            // (Its nearest among a few: a bird has several tunes.)
            own += all[1..].iter().map(|b| apart(&all[0], b)).fold(f32::MAX, f32::min);
            others += (0..5).map(|t| apart(&all[0], &shape(&sung(bird + 100 + t, 90 + t)))).fold(f32::MAX, f32::min);
            assert_ne!(sung(bird, 90).notes(), sung(bird, 91).notes());
        }
        println!("{k:?}: its own songs {:.3} apart, another bird's {:.3}", own / 24.0, others / 24.0);
        assert!(own < 0.75 * others, "{k:?}: {own:.2} for its own, {others:.2} for another's");
    }
}

#[test]
fn each_keeps_to_a_birds_band_and_begins_and_ends_in_silence() {
    for k in DAY {
        let ((lo, hi), _, _, _) = song(k);
        for bird in 1..60u32 {
            for p in [lo, hi] {
                let s = Song::new(k, p, (bird, bird * 3));
                assert!(!s.notes().is_empty());
                for n in s.notes() {
                    assert!(n.lasts > 0.01 && n.gain > 0.0 && n.gain <= 1.0, "{k:?}: {n:?}");
                    assert!(n.hz.iter().all(|f| (0.4 * lo..2.6 * hi).contains(f) && *f < 11_000.0), "{k:?}: {n:?}");
                }
                assert!(s.notes().windows(2).all(|w| w[1].at >= w[0].at + w[0].lasts), "one note at a time");
            }
        }
        let x = played(Gen::Song(Song::new(k, pitch(k), (3, 4))));
        let most = x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(x[0].abs() < 0.02 && x[x.len() - 1].abs() < 0.02 && most < 1.4, "{k:?}: {most:.2}");
    }
}
