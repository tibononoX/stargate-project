//! The way a wormhole goes through the galaxy, against today's (`wormholeWay`): the ways of the trips the tunnel's answers were made with
//! (`tools/today/answers/tripDrawn.ts`; out of git: skipped without them).
#![allow(clippy::unwrap_used)]
use rules::galaxy::Galaxy;

#[test]
fn a_wormholes_way_is_todays() {
    let Ok(runs) = std::fs::read_to_string("../answers/tripDrawnRuns.jsonl") else { return };
    let galaxy = Galaxy::new();
    let (mut ways, mut worst): (u32, f64) = (0, 0.0);
    for line in runs.lines() {
        let run: serde_json::Value = serde_json::from_str(line).unwrap();
        let (Some(from), Some(to), Some(n)) = (run["from"].as_str(), run["to"].as_str(), run["run"].as_u64()) else { continue };
        let bytes = std::fs::read(format!("../answers/tripDrawn/way{n}.f64")).unwrap();
        let theirs: Vec<f64> = bytes.chunks_exact(8).map(|b| f64::from_le_bytes(b.try_into().unwrap())).collect();
        let ours = galaxy.wormhole_way(galaxy.place_of(from).unwrap(), to).unwrap();
        assert_eq!(ours.len() * 3, theirs.len(), "{from} to {to}: as many points");
        for (a, b) in ours.iter().flatten().zip(&theirs) {
            worst = worst.max((a - b).abs() / b.abs().max(1.0));
        }
        ways += 1;
    }
    println!("{ways} ways, the worst number {worst:e} of itself off");
    assert!(ways >= 4 && worst < 1e-9, "{ways} ways, {worst:e}");
}
