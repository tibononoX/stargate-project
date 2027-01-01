mod common;

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use std::sync::{Arc, Mutex};

use base::jobs::Pool;
use common::{PLAIN, card, scene, scene_soon};
use desk::told::By;
use desk::{bench, open};
use draw::dxil::Dxil;
use draw::programs::Trust;
use packet::Packet;

/// The card lost on purpose, another asked for, all made again on it: the same picture, from where the eye had gone. By Direct3D, whose code is kept, with all its
/// programs before; by Vulkan, which makes each anew, with those that stand in before as after.
#[test]
fn a_lost_card_is_met() {
    let pool = Pool::for_this_computer();
    for a in [true, false].into_iter().filter_map(card) {
        let mut s = if a.name.contains("Vulkan") { scene_soon(&a, &pool, Trust::default()) } else { scene(&a, &pool) };
        let mut eye = s.first_eye();
        draw::eye::go(&mut eye, 20.0, 5.0, 30.0);
        s.look(&a.queue, &Packet { eye });
        let before = bench::picture(&a, &mut s).expect("a picture");
        assert!(before.iter().any(|v| *v > 0), "nothing is drawn");
        a.lose();
        assert!(a.lost());
        let b = card(a.name.contains("Vulkan")).expect("the card again");
        let trust = open::trust(&b, By::default(), Path::new("../cache"));
        let mut s = s.again(&b.device, &b.queue, &pool, (PLAIN, trust)).expect("all made again");
        // (Its ground drawn by the two kinds that stand in for the others, theirs not asked for yet: the same picture to a bit, `Programs::more`.)
        open::waited(&mut s, &pool).expect("its programs");
        assert!(bench::picture(&b, &mut s).expect("a picture") == before, "another picture by {}", b.name);
    }
}

/// What a frame writes by memory kept from frame to frame, as the window's do (`draw::writes::Queue`), lands as the queue's own writes do: each there for the
/// orders sent after it and not for those before, short ones and long ones in the order they were put, frame after frame.
#[test]
fn what_is_written_by_kept_memory_is_the_same() {
    // (Over two megabytes, which goes the queue's own way.)
    const SHORT: usize = 256;
    const LONG: usize = 5 << 19;
    let Some(card) = card(false) else { return };
    let (device, queue) = (&card.device, &card.queue);
    let buffer = |usage| device.create_buffer(&wgpu::BufferDescriptor { label: None, size: LONG as u64, usage, mapped_at_creation: false });
    let read_back = |from: &wgpu::Buffer| {
        from.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("mapped"));
        device.poll(wgpu::PollType::wait_indefinitely()).expect("sent");
        from.slice(..).get_mapped_range().expect("read").to_vec()
    };
    let goes = |kept: bool| -> Vec<Vec<u8>> {
        if kept {
            queue.open(device);
        }
        let to = buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC);
        let seen: Vec<_> = (0..12u8)
            .map(|k| {
                // (A long one over all of it now and then, before or after the short ones; two short ones on the same place, the last wins.)
                let long = vec![100 + k; LONG];
                if k % 4 == 1 {
                    queue.put(&to, 0, &long);
                }
                let at = u64::from(k) * SHORT as u64 / 2;
                queue.put(&to, at, &[200 + k; SHORT]);
                queue.put(&to, at, &[k; SHORT / 2]);
                if k % 4 == 3 {
                    queue.put(&to, 0, &long);
                }
                let there = buffer(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
                let mut encoder = device.create_command_encoder(&Default::default());
                encoder.copy_buffer_to_buffer(&to, 0, &there, 0, LONG as u64);
                queue.send(encoder.finish());
                there
            })
            .collect();
        queue.shut();
        seen.iter().map(read_back).collect()
    };
    let (own, kept) = (goes(false), goes(true));
    assert!(own.windows(2).all(|w| w[0] != w[1]), "nothing is written");
    for (k, (a, b)) in own.iter().zip(&kept).enumerate() {
        assert!(a == b, "frame {k}: {} bytes apart", a.iter().zip(b).filter(|(a, b)| a != b).count());
    }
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
            times.opens(&card.queue.laps, &mut encoder);
        }
        card.queue.laps.lap(&mut encoder, "one");
        card.queue.laps.whole(&mut encoder, "whole", |encoder| card.queue.laps.lap(encoder, "within"));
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

/// The code kept, and what was asked of it: each text's number, its code's sum.
struct Heard(Arc<dyn Dxil>, Mutex<BTreeMap<u64, u64>>);
impl Heard {
    fn hears(&self, key: u64, code: &[u8]) {
        self.1.lock().expect("heard").insert(key, sum(code));
    }
}
impl Dxil for Heard {
    fn kept(&self, key: u64) -> Option<Vec<u8>> {
        self.0.kept(key).inspect(|c| self.hears(key, c))
    }
    fn made(&self, key: u64, hlsl: &str, stage: &str, entry: &str) -> Result<Option<Vec<u8>>, String> {
        let code = self.0.made(key, hlsl, stage, entry)?;
        code.iter().for_each(|c| self.hears(key, c));
        Ok(code)
    }
    fn took(&self, name: &str) -> Option<f64> {
        self.0.took(name)
    }
    fn told_took(&self, name: &str, s: f64) {
        self.0.told_took(name, s);
    }
}
fn sum(of: &(impl Hash + ?Sized)) -> u64 {
    let mut h = DefaultHasher::new();
    of.hash(&mut h);
    h.finish()
}

/// Direct3D's code kept in a folder, made for the registers we take wgpu to have: the same picture as by wgpu's own way, but for a step of a colour in under a byte of a thousand.
/// By wgpu's own way every program is compiled anew, minutes of it: not done again where the same texts, the same code, card, wgpu and picture passed before (`cache/same`,
/// a file a pass, in any checkout), as it could only draw what it drew then.
#[test]
fn kept_code_draws_the_same() {
    let pool = Pool::for_this_computer();
    let Some(card) = card(false) else { return };
    let trust = open::trust(&card, By::default(), Path::new("../cache"));
    let Some(dxil) = trust.dxil.clone() else { return println!("no compiler here to keep code of") };
    let heard = Arc::new(Heard(dxil, Mutex::default()));
    let mut kept = open::opened(&card, &pool, common::view(), PLAIN, Trust { dxil: Some(heard.clone()), ..trust }).expect("a scene");
    let a = bench::picture(&card, &mut kept).expect("a picture");
    let lock = std::fs::read_to_string("../Cargo.lock").expect("what it is built with");
    let with: Vec<&str> = lock.split("[[package]]").filter(|p| p.contains("name = \"wgpu") || p.contains("name = \"naga")).collect();
    let codes = heard.1.lock().expect("heard").clone();
    assert!(codes.len() > 100 && !with.is_empty(), "{} codes heard of, {} of wgpu's crates", codes.len(), with.len());
    let folder = Path::new("../cache/same");
    std::fs::create_dir_all(folder).expect("a folder");
    let all = (&codes, &with, &card.name, &card.driver, &a, std::fs::read("tests/card.rs").expect("this test"));
    let pass = format!("{:016x}", sum(&all));
    let whole = std::path::absolute(folder).expect("its place");
    if [whole.clone()].into_iter().chain(desk::files::elsewhere(&whole)).any(|f| f.join(&pass).exists()) {
        return println!("the same {} codes and the same picture passed before", codes.len());
    }
    // (Those that stand in for the ground's other kinds draw it here, a picture the same to a bit: `a_lost_card_is_met`. The others were minutes more.)
    let mut by_text = scene_soon(&card, &pool, Trust::default());
    let b = bench::picture(&card, &mut by_text).expect("a picture");
    // (The two compilers round a sum here and there the other way: a step of a colour in a few bytes of a thousand, never more.)
    let apart: Vec<u8> = a.iter().zip(&b).filter(|(a, b)| a != b).map(|(a, b)| a.abs_diff(*b)).collect();
    println!("{} bytes of {} are a step apart", apart.len(), a.len());
    assert!(a.len() == b.len() && apart.iter().all(|d| *d == 1) && apart.len() * 1000 < a.len(), "{} bytes apart, the farthest by {:?}", apart.len(), apart.iter().max());
    std::fs::write(whole.join(pass), "").expect("told");
}

/// One that has no room for what is asked is lost, short, and says of what: 250 GB here.
#[test]
fn a_card_that_runs_short_says_of_what() {
    let Some(card) = common::card(false) else { return };
    card.met();
    assert!(!card.short() && card.words().is_empty());
    let _huge = card.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("a huge one"),
        size: wgpu::Extent3d { width: 8192, height: 8192, depth_or_array_layers: 256 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba32Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        texture_binding_view_dimension: None,
        view_formats: &[],
    });
    println!("{}", card.words());
    assert!(card.lost() && card.short() && !card.words().is_empty());
}
