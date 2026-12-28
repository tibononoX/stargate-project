#[test]
fn ways() {
    for seed in (1000..1040).chain([3000, 114, 41, 6, 86, 161, 107, 66]) {
        let how = base::stream::Stream::new(seed, 2931).share();
        let mut g = base::stream::Stream::new(seed, 2932);
        let (_, _, wooded) = (g.share(), g.share(), g.share() < 0.15);
        println!("{seed} {}", if how < 0.7 { if wooded { "wood" } else { "sight" } } else if how < 0.9 { "cover" } else { "anywhere" });
    }
}
