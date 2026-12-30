mod common;

use base::jobs::Pool;
use common::{PLAIN, card, scene};
use desk::{bench, open};
use draw::programs::Trust;
use packet::Packet;

/// The card lost on purpose, another asked for, all made again on it: the same picture, from where the eye had gone.
#[test]
fn a_lost_card_is_met() {
    let pool = Pool::for_this_computer();
    for a in [true, false].into_iter().filter_map(card) {
        let mut s = scene(&a, &pool);
        let mut eye = s.first_eye();
        draw::eye::go(&mut eye, 20.0, 5.0, 30.0);
        s.look(&a.queue, &Packet { eye });
        let before = bench::picture(&a, &mut s).expect("a picture");
        assert!(before.iter().any(|v| *v > 0), "nothing is drawn");
        a.lose();
        assert!(a.lost());
        let b = card(a.name.contains("Vulkan")).expect("the card again");
        let mut s = s.again(&b.device, &b.queue, &pool, PLAIN).expect("all made again");
        // (Its ground drawn by the two kinds that stand in for the others, theirs not asked for yet: the same picture to a bit, `Programs::more`.)
        open::waited(&mut s, &pool).expect("its programs");
        assert!(bench::picture(&b, &mut s).expect("a picture") == before, "another picture by {}", b.name);
    }
}

/// What a frame writes by memory kept from frame to frame, as the window's do (`draw::writes`), is what the queue's own way writes: the same picture, frame
/// after frame, the eye gone on between them.
#[test]
fn what_is_written_by_kept_memory_is_the_same() {
    let pool = Pool::for_this_computer();
    let Some(card) = card(false) else { return };
    let gone = |kept: bool| {
        let mut s = scene(&card, &pool);
        if kept {
            draw::writes::open(&card.device, &card.queue);
        }
        let mut eye = s.first_eye();
        let pictures: Vec<_> = (0..4)
            .map(|_| {
                s.look(&card.queue, &Packet { eye });
                let p = bench::picture(&card, &mut s).expect("a picture");
                // (A few steps, its little land in view all along.)
                draw::eye::go(&mut eye, 2.0, 1.0, 4.0);
                p
            })
            .collect();
        draw::writes::shut();
        pictures
    };
    // (How many bytes are apart, picture by picture; the queue's own way twice, to know its own word first.)
    let apart = |a: &[Vec<u8>], b: &[Vec<u8>]| a.iter().zip(b).map(|(a, b)| a.iter().zip(b).filter(|(a, b)| a != b).count()).collect::<Vec<_>>();
    let (own, again, kept) = (gone(false), gone(false), gone(true));
    assert!(own.windows(2).all(|w| w[0] != w[1]), "the eye does not go on: {:?}", apart(&own[1..], &own));
    assert_eq!(apart(&own, &again), [0; 4], "the queue's own way is not its own word");
    assert_eq!(apart(&own, &kept), [0; 4], "another picture by the memory kept");
}

/// What a frame's orders hold besides its passes is told by stretches (`draw::laps`): each by its name, in their order, a stretch told whole as one, none
/// where nobody opened them.
#[test]
fn a_frame_s_other_work_is_told_by_stretches() {
    let pool = Pool::for_this_computer();
    let Some(card) = card(false) else { return };
    let mut s = scene(&card, &pool);
    let eye = s.first_eye();
    s.look(&card.queue, &Packet { eye });
    let Some(mut times) = draw::times::Times::new(&card.device, &card.queue) else { return };
    let mut told = |opened: bool| {
        let read = times.read;
        let mut encoder = card.device.create_command_encoder(&Default::default());
        if opened {
            times.opens(&mut encoder);
        }
        draw::laps::lap(&mut encoder, "one");
        draw::laps::whole(&mut encoder, "whole", |encoder| draw::laps::lap(encoder, "within"));
        s.draw(&card.queue, &mut encoder, None, Some(&mut times));
        card.queue.submit([encoder.finish()]);
        for _ in 0..3 {
            times.sent();
            card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
        }
        assert!(times.read > read && !times.last.is_empty() && times.all.starts_with(&times.last));
        times.all[times.last.len()..].to_vec()
    };
    let all = told(true);
    assert_eq!(all.iter().map(|a| a.0).collect::<Vec<_>>(), ["one", "whole", "the grass's numbers"]);
    assert!(all.iter().all(|a| (0.0..1000.0).contains(&a.1)), "{all:?}");
    assert_eq!(told(false), []);
}

/// Direct3D's code kept in a folder, made for the registers we take wgpu to have: the same picture as by wgpu's own way, but for a step of a colour in under a byte of a thousand.
#[test]
fn kept_code_draws_the_same() {
    let pool = Pool::for_this_computer();
    let Some(card) = card(false) else { return };
    let mut kept = scene(&card, &pool);
    if kept.trust.dxil.is_none() {
        return println!("no compiler here to keep code of");
    }
    let mut by_text = open::opened(&card, &pool, common::view(), PLAIN, Trust::default()).expect("a scene");
    let (a, b) = (bench::picture(&card, &mut kept).expect("a picture"), bench::picture(&card, &mut by_text).expect("a picture"));
    // (The two compilers round a sum here and there the other way: a step of a colour in a few bytes of a thousand, never more.)
    let apart: Vec<u8> = a.iter().zip(&b).filter(|(a, b)| a != b).map(|(a, b)| a.abs_diff(*b)).collect();
    println!("{} bytes of {} are a step apart", apart.len(), a.len());
    assert!(a.len() == b.len() && apart.iter().all(|d| *d == 1) && apart.len() * 1000 < a.len(), "{} bytes apart, the farthest by {:?}", apart.len(), apart.iter().max());
}
