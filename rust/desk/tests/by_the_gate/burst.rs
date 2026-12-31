//! The gate's burst got ready before it comes out: not a pixel of the view is changed by it, and it is there as it bursts.

use crate::common::shared::on_3000;
use base::jobs::Pool;
use desk::card::Card;
use desk::gated::Seen;
use desk::kawooshed::Kawooshed;
use desk::start::From;
use draw::scene::Scene;
use draw::smooth::Edges;
use forms::gate::told::{Foot, Light};
use sim::vortex::behind::Vortex;
use sim::vortex::{Kind, Passage, WHEN};

const SIZE: [u32; 2] = [960, 540];

/// The view as it is now, nothing gone on in it but what the burst's own told it.
fn drawn(card: &Card, s: &mut Scene) -> Vec<u8> {
    let mut encoder = card.device.create_command_encoder(&Default::default());
    s.draw(&card.queue, &mut encoder, None, None);
    card.queue.send(encoder.finish());
    card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
    draw::pictures::read(&card.device, &card.queue, s.picture()).expect("read")
}

#[test]
fn got_ready_it_changes_nothing_seen() {
    // (On foot, twelve metres before it, looking at it.)
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), clear: true, place: [0.0, 12.0, 1.7, 0.0, 0.0], ..From::default() };
    on_3000(from, SIZE, |card: &Card, pool: &Pool, f, s| {
        f.settled(card, pool, s).expect("settled");
        // (Each view by itself, nothing of those before in it.)
        s.smoothing().edges = Edges::Off;
        // (As the window has it: its small orders wait for the frame's.)
        card.queue.open(&card.device);
        // (Its horizon is there before it, laid as its passage opens, and none of it shown here.)
        let (corners, triangles) = sim::horizon::told::sheet();
        s.horizon_put((&card.device, &card.queue), &corners, &triangles, 256).expect("its horizon");
        let light = Light { from: [0.0, 1.0, 0.0], direct: [1.0; 3], ambient: [0.2; 3] };
        let foot = Foot { foot: [0.3; 3], high: 0.0, aged: [0.0; 3], moss: [0.3; 3] };
        let seen = Seen { eye: [0.0, 2.0, 12.0], axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], px: 600.0, size: (960.0, 540.0), light, foot };
        let mut burst = Kawooshed::default();
        let mut at = |s: &mut Scene, ms: f64| {
            let open = (Passage { kind: Kind::Opening, at: 0.0 }, Some(Vortex { at: 0.0, clear: true }));
            burst.beat(card, s, Some(open), ms, Some(&seen), [0.0, 0.0, 1.0]);
        };
        let off = |a: &[u8], b: &[u8]| a.iter().zip(b).filter(|(a, b)| a != b).count();
        // (What some of it keeps from the frame before comes to rest: the same twice.)
        let mut bare = drawn(card, s);
        let still = (0..8).find(|k| {
            let was = std::mem::replace(&mut bare, drawn(card, s));
            println!("drawn again, {} numbers of it changed, the {k}th time", off(&was, &bare));
            was == bare
        });
        assert!(still.is_some(), "the view drawn again and again is never the same");
        for k in 0..6 {
            at(s, 100.0 + 16.0 * f64::from(k));
            assert_eq!(off(&bare, &drawn(card, s)), 0, "its step {k}");
        }
        assert!(s.kawoosh_has());
        at(s, WHEN.burst + 400.0);
        let out = off(&bare, &drawn(card, s));
        assert!(out > 20_000, "it bursts: {out} numbers of the view changed");
        at(s, 60_000.0);
        assert_eq!(off(&bare, &drawn(card, s)), 0, "and is gone");
        card.queue.shut();
    });
}
