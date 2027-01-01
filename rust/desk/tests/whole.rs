//! A world drawn whole from its seed.
mod common;

use common::shared::on_3000;
use desk::flown::Hands;
use desk::start::From;
use draw::smooth::Edges;

/// A size of a layered picture, four bytes a point.
fn read(card: &desk::card::Card, t: &wgpu::Texture, size: u32) -> Vec<u8> {
    let (side, layers) = (t.width() >> size, t.depth_or_array_layers());
    let row = (side * 4).next_multiple_of(256);
    let usage = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ;
    let b = card.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: u64::from(row * side * layers), usage, mapped_at_creation: false });
    let mut encoder = card.device.create_command_encoder(&Default::default());
    let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(side) };
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { mip_level: size, ..t.as_image_copy() },
        wgpu::TexelCopyBufferInfo { buffer: &b, layout },
        wgpu::Extent3d { width: side, height: side, depth_or_array_layers: layers },
    );
    card.queue.submit([encoder.finish()]);
    b.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    card.device.poll(wgpu::PollType::wait_indefinitely()).expect("read");
    let data = b.slice(..).get_mapped_range().expect("there");
    data.chunks_exact(row as usize).flat_map(|r| &r[..side as usize * 4]).copied().collect()
}

#[test]
fn the_ground_s_looks_are_all_painted() {
    on_3000(From { hour: Some(10.0), now: Some(0.0), ..From::default() }, [320, 180], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        let whole = read(card, scene.painted().expect("painted"), 0);
        // (Each its two faces, its tone and its height: none left flat, by a number no paint goes by, nor two alike, one painted in another's place.)
        let layers: Vec<&[u8]> = whole.chunks(whole.len() / world::moment::LAYERS).collect();
        for (l, layer) in layers.iter().enumerate() {
            let range = |c: usize| layer.chunks_exact(4).fold((255u8, 0u8), |(lo, hi), p| (lo.min(p[c]), hi.max(p[c])));
            let ((dark, light), (low, high)) = (range(0), range(1));
            assert!(light - dark > 2 && high - low > 20, "layer {l}: tones {dark} to {light}, heights {low} to {high}");
            assert!(!layers[..l].contains(layer), "layer {l} is another's");
        }
    });
}

/// How far two pictures are apart: on average, of 255; the share of their pixels further than so much.
fn apart(ours: &[u8], theirs: &[u8], by: u8) -> (f64, f64) {
    let (mut sum, mut over, pixels) = (0u64, 0usize, theirs.len() / 4);
    for (a, b) in ours.chunks_exact(4).zip(theirs.chunks_exact(4)) {
        let apart = [0, 1, 2].map(|k| a[k].abs_diff(b[k]));
        sum += apart.iter().map(|v| u64::from(*v)).sum::<u64>();
        over += usize::from(apart.iter().any(|v| *v > by));
    }
    (sum as f64 / (3 * pixels) as f64, over as f64 / pixels as f64)
}

/// Flying fast and turning, low over hills against the sky: the frame as it is smoothed over those before is the frame drawn alone, but for its edges
/// and a pixel's grain. A past carried to the wrong place, or kept where it should not be, would show as trails. Measured, of 255, over the bare land:
/// 0.9 on average standing still, and the same flying. With its wood under the eye (2026-12-20), whose far trees are dots a pixel or two wide: 2.4
/// standing still (the lone frame's dots are jagged, the smoothed ones not) and 4.4 flying, where the past is read between its points and what is a
/// pixel fine is softened (5.2 before the past was read sharply, `pass/smooth.wgsl` `before_`); the two pictures looked at, no trail in them. With the clean
/// air and haze by place (plan part 11, B2, 2026-12-21) the woods show more of their crowns' edges through it: 2.7 to 3.1 standing still, 4.6 to 5.3
/// flying, of their pixels over 24 2.3 % to 3.4 % and 5.6 % to 7.9 %; the difference looked at, the crowns' edges everywhere alike, no trail.
#[test]
fn a_moving_eye_leaves_no_trail() {
    on_3000(From { place: [0.0, 0.0, 300.0, 30.0, 12.0], hour: Some(10.0), now: Some(0.0), clear: true, ..From::default() }, [640, 360], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        let mut told = Vec::new();
        for (name, hands, turn) in [("still", Hands::default(), 0.0), ("flying", Hands { go: [1.0, 0.0, 0.6], fast: 1.0 }, 6.0)] {
            scene.smoothing().edges = Edges::Frames;
            for _ in 0..40 {
                f.go(&hands, 0.5, 1.0 / 60.0);
                f.at.yaw -= turn * 2.0 * f64::from(f.wide()) / 640.0;
                let mut encoder = card.device.create_command_encoder(&Default::default());
                let there = f.beat(card, pool, scene, &mut encoder, 1.0 / 60.0).expect("a beat");
                assert!(there && scene.draw(&card.queue, &mut encoder, None, None));
                card.queue.submit([encoder.finish()]);
                scene.sent(&mut f.over.back);
                card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
            }
            let smoothed = desk::bench::seen(card, scene).expect("seen");
            scene.smoothing().edges = Edges::Off;
            let alone = desk::bench::picture(card, scene).expect("a picture");
            let (mean, share) = apart(&smoothed, &alone, 24);
            println!("{name}: {mean:.3} of 255 from the frame alone, {:.3} % of its pixels over 24", 100.0 * share);
            told.push((mean, share));
        }
        let [still, flying] = [told[0], told[1]];
        assert!(still.0 < 3.5 && flying.0 < still.0 + 2.5 && flying.1 < still.1 + 0.05, "{told:?}");
    });
}

/// Drawn at a quarter of its points, the frames together show the view as it is with all of them: nearer to it by far than one such frame made larger. The world as
/// it was told for the whole view, so that nothing but the points differs.
#[test]
fn a_quarter_of_the_points_is_brought_up_to_the_window() {
    on_3000(From { place: [0.0, 0.0, 2.0, 30.0, 4.0], hour: Some(10.0), now: Some(0.0), clear: true, ..From::default() }, [640, 360], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        let mut seen = |name: &str, most: Option<u32>, edges: Edges| {
            scene.drawn_as(&card.device, &card.queue, most).expect("drawn so");
            scene.smoothing().edges = edges;
            let p = desk::bench::picture(card, scene).expect("a picture");
            if let Ok(to) = std::env::var("STARGATE_LOOK") {
                std::fs::write(format!("{to}-{name}.rgba"), &p).expect("written");
            }
            (p, scene.size(), scene.drawn_size())
        };
        let (all, window, drawn) = seen("all", None, Edges::Frames);
        assert_eq!([window, drawn], [[640, 360]; 2]);
        let (brought, window, drawn) = seen("brought", Some(320 * 180), Edges::Frames);
        assert_eq!([window, drawn], [[640, 360], [320, 180]]);
        let (larger, ..) = seen("larger", Some(320 * 180), Edges::Off);
        let _ = seen("again", None, Edges::Frames);
        let (ours, one) = (apart(&brought, &all, 24), apart(&larger, &all, 24));
        println!("of 255 from the whole view, and % of its pixels over 24: the frames together {:.3} {:.3}, one alone {:.3} {:.3}", ours.0, 100.0 * ours.1, one.0, 100.0 * one.1);
        assert!(ours.0 < 0.7 * one.0 && ours.1 < 0.6 * one.1, "{ours:?} {one:?}");
    });
}

/// Walking, the near ground is read from the rings it is kept in, painted a tile at a time as one goes: after a hundred metres of it the picture is the one
/// drawn with every ring painted afresh at that place, but for what the land's own detail was where each tile came in (measured: 0.065 of 255, six pixels
/// in a thousand over 3). A tile left where it should have been painted again, or read from the wrong place, would show.
#[test]
fn the_ground_kept_on_the_way_is_the_ground_painted_afresh() {
    on_3000(From { place: [0.0, 20.0, 2.0, 30.0, 8.0], hour: Some(10.0), now: Some(0.0), clear: true, ..From::default() }, [640, 360], |card, pool, f, scene| {
        scene.smoothing().edges = Edges::Off;
        f.settled(card, pool, scene).expect("settled");
        f.walk();
        let hands = Hands { go: [0.4, 0.0, 1.0], fast: 5.0 };
        for _ in 0..1200 {
            f.go(&hands, 0.0, 1.0 / 60.0);
            let mut encoder = card.device.create_command_encoder(&Default::default());
            let there = f.beat(card, pool, scene, &mut encoder, 1.0 / 60.0).expect("a beat");
            assert!(there && scene.draw(&card.queue, &mut encoder, None, None));
            card.queue.submit([encoder.finish()]);
            scene.sent(&mut f.over.back);
            card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
        }
        f.settled(card, pool, scene).expect("settled");
        let walked = desk::bench::picture(card, scene).expect("a picture");
        scene.ground_anew();
        f.settled(card, pool, scene).expect("settled");
        let afresh = desk::bench::picture(card, scene).expect("a picture");
        let (mean, share) = apart(&walked, &afresh, 3);
        println!("{mean:.4} of 255 from the ground painted afresh, {:.3} % of its pixels over 3", 100.0 * share);
        assert!(mean < 0.2 && share < 0.02, "{mean} of 255, {share} over 3");
    });
}

/// The frame as the window writes it, in parts of a few passes (`draw::cuts`), closed by its own thread or by others too, is the frame written in one, to the last pixel.
#[test]
fn a_frame_in_parts_is_the_frame_in_one() {
    on_3000(From { hour: Some(10.0), now: Some(0.0), ..From::default() }, [640, 360], |card, pool, f, scene| {
        scene.smoothing().edges = Edges::Off;
        f.settled(card, pool, scene).expect("settled");
        let one = desk::bench::picture(card, scene).expect("a picture");
        for hands in [0, 2].map(draw::cuts::Hands::new) {
            let mut encoder = card.device.create_command_encoder(&Default::default());
            scene.cuts = Some(draw::cuts::Cuts::by(&card.device, &hands));
            assert!(scene.draw(&card.queue, &mut encoder, None, None));
            let parts = scene.cuts.take().expect("still its").ended(encoder);
            assert!(parts.len() > 2, "{} parts", parts.len());
            card.queue.send_all(parts);
            let cut = desk::bench::seen(card, scene).expect("seen");
            assert_eq!(apart(&one, &cut, 0), (0.0, 0.0));
        }
    });
}

/// Each frame smoothed alone, none is kept for the next: back over several frames, the first is what it is where they begin, nothing older in it.
#[test]
fn edges_over_frames_begin_anew_after_frames_alone() {
    on_3000(From { hour: Some(10.0), now: Some(0.0), ..From::default() }, [320, 180], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        let drawn = |scene: &mut draw::scene::Scene, edges| {
            scene.smoothing().edges = edges;
            let mut encoder = card.device.create_command_encoder(&Default::default());
            assert!(scene.draw(&card.queue, &mut encoder, None, None));
            card.queue.send(encoder.finish());
        };
        drawn(scene, Edges::Frames);
        scene.smoothing().begins();
        drawn(scene, Edges::Frames);
        let first = desk::bench::seen(card, scene).expect("seen");
        for edges in [Edges::Simple, Edges::Off] {
            drawn(scene, edges);
            scene.smoothing().begins();
            drawn(scene, Edges::Frames);
            assert_eq!(apart(&first, &desk::bench::seen(card, scene).expect("seen"), 0), (0.0, 0.0), "after {edges:?}");
        }
    });
}

/// On foot over a world's land for a minute: always as high over the ground, never a jump; then the star map raised over him, and shut.
#[test]
fn one_walks_on_the_ground() {
    on_3000(From { hour: Some(10.0), now: Some(0.0), ..From::default() }, [320, 180], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        f.walk();
        let hands = Hands { go: [0.0, 0.0, 1.0], fast: 5.0 };
        f.go(&hands, 0.0, 1.0 / 60.0);
        let (first, mut most) = (f.at.up, 0f64);
        for _ in 0..3600 {
            let was = f.at.y;
            f.go(&hands, 0.0, 1.0 / 60.0);
            most = most.max((f.at.y - was).abs());
        }
        let gone = f.over.radius() * first.iter().zip(f.at.up).map(|(a, b)| (a - b) * (a - b)).sum::<f64>().sqrt();
        println!("{gone:.0} m gone, {:.1} cm up or down at most in a beat", 100.0 * most);
        // (A minute at a sprint, 6.2 m/s on the level, less what stops him on the way.)
        assert!((300.0..375.0).contains(&gone) && most < 0.15, "{gone} m, {most} m");
        // (The star map raised on foot, and shut: it stopped the game, 2026-12-24, the ground asked for twice at once.)
        f.walking.map = Some(900.0);
        for _ in 0..120 {
            f.go(&Hands::default(), 0.0, 1.0 / 60.0);
        }
        assert!(f.walking.map_eye.is_some_and(|(e, under, _)| e.at[1] > under + 100.0), "the map's view is over the ground");
        f.walking.map = None;
        for _ in 0..240 {
            f.go(&Hands::default(), 0.0, 1.0 / 60.0);
        }
        assert!(f.walking.map_eye.is_none(), "shut, his own eyes again");
    });
}

/// What is asked, kept beat by beat and played again from the same place, ends at the same place to the bit: a minute on foot among the rocks,
/// turning, jumping and sprinting, then a flight up and away.
#[test]
fn a_recorded_walk_and_flight_end_at_the_same_place() {
    on_3000(From { hour: Some(10.0), now: Some(0.0), ..From::default() }, [320, 180], |card, pool, f, scene| {
        f.settled(card, pool, scene).expect("settled");
        f.keep();
        f.walk();
        for k in 0..3600u32 {
            if k == 2700 {
                f.walk();
            }
            f.at.yaw += 0.004 * f64::from(k % 500) / 500.0;
            let hands = Hands { go: [if k % 700 < 100 { 0.6 } else { 0.0 }, if k % 240 < 3 || k > 2700 { 1.0 } else { 0.0 }, 1.0], fast: if k % 900 < 300 { 5.0 } else { 1.0 } };
            // (Slowly: not out into space, where the way it looks is its own, and a turn put in by hand is no hand's.)
            f.go(&hands, 0.05, 1.0 / 60.0);
        }
        let (kept, first) = (f.kept(), f.at);
        assert_eq!(kept.len(), 7200 * sim::beat::BYTES, "two beats a frame, kept");
        // (Begun again on the same world, as a run begins.)
        f.begun_as(&From { hour: Some(10.0), now: Some(0.0), ..From::default() }, card, scene);
        f.settled(card, pool, scene).expect("settled");
        f.play(&kept);
        println!("{:.1} m up at its end, {:.0} m from the gate", first.y, f.over.radius() * (1.0 - first.up[1] * first.up[1]).max(0.0).sqrt());
        assert_eq!((f.at.up.map(f64::to_bits), f.at.y.to_bits()), (first.up.map(f64::to_bits), first.y.to_bits()), "played again, it ends elsewhere");
        assert!(first.y > 20.0, "it flew up");
    });
}
