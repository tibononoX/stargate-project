//! The far grass's pictures against today's (`cards.jsonl`, `tools/today/answers/grass.ts`): each of the 288, to the byte. Where today's answers are
//! not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use forms::grass::{HIGH, LAYERS, WIDE, card_pictures};
use today::lines;

fn hash(a: &[u8]) -> u32 {
    a.iter().fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(*b)).wrapping_mul(0x0100_0193))
}

#[test]
fn the_grass_s_pictures_are_today_s() {
    let Some(all) = lines("cards.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    assert_eq!(all.len(), LAYERS, "as many pictures as today's");
    let began = std::time::Instant::now();
    let ours = card_pictures(0, LAYERS);
    let took = began.elapsed().as_secs_f64();
    let each = WIDE * HIGH * 4;
    let mut wrong = Vec::new();
    for (layer, line) in all.iter().enumerate() {
        let bytes = &ours[layer * each..(layer + 1) * each];
        if line["hash"].as_u64() != Some(u64::from(hash(bytes))) {
            let sum: u64 = bytes.iter().map(|b| u64::from(*b)).sum();
            let row = line["row"].as_array().map(|r| r.iter().zip(&bytes[20 * WIDE * 4..]).filter(|(a, b)| a.as_u64() != Some(u64::from(**b))).count());
            wrong.push(format!("{layer}: its bytes' sum {sum}, today's {}; of its row 20, {row:?} differ", line["sum"]));
        }
    }
    println!("{} of {} pictures are not today's to the byte; all painted in {:.0} ms", wrong.len(), all.len(), 1000.0 * took);
    assert!(wrong.is_empty(), "{}", wrong.iter().take(8).cloned().collect::<Vec<_>>().join("\n"));
}
