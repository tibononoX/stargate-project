//! The Nature Viewer's view shared by the tabs that stand something in it (`ascended::stood::Turn`): one's at a time, brought back for it.
use ascended::families::cacti::{read, whole_of};
use ascended::families::trees::grown;
use forms::age::AGES;

/// The Nature Viewer's view is one tab's at a time: the one there keeps it while it is seen, till another is clicked or it is gone; what stood
/// is let go of with it. Sent far off by a tab before (the grass's, a biome's), it comes back to the gate for what is to stand there: low cacti,
/// a column's row. The eye is framed on a row once its new model came, not on the last one.
#[test]
fn the_view_is_one_tab_s_at_a_time_and_comes_back_for_it() {
    use ascended::families::cacti_low::Low;
    use ascended::orbit::Aim;
    use ascended::stood::{Dressed, Turn};
    use desk::told::{By, Told};
    let (Ok(card), pool) = (desk::card::Card::new(By::default()), base::jobs::Pool::for_this_computer()) else { return };
    let root = desk::files::root().expect("its files");
    let reports = desk::reports::Reports::start(&std::env::temp_dir().join("ascended-tests"), &Told::default());
    let told = Told::of(["--world=66", "--quiet", "--hour=12", "--now=0"].into_iter().map(String::from)).expect("told");
    let aim = Aim { at: [0.0, 60.0], high: 2.0, round: 0.5, lift: -0.3, far: 12.0 };
    let mut v = ascended::view::View::open(&card, &pool, (&told, &root), ([64, 64], wgpu::TextureFormat::Rgba8Unorm), Some(aim)).expect("a world");
    v.rect = Some([0, 0, 64, 64]);
    let frame = |v: &mut ascended::view::View| {
        let mut encoder = card.device.create_command_encoder(&Default::default());
        v.frame((&card, &pool, &reports), &mut encoder).expect("a frame");
        card.queue.submit([encoder.finish()]);
        v.sent();
    };
    // (Till it is so, a minute at most: its land read there, its models made on the pool.)
    let until = |v: &mut ascended::view::View, what: &str, so: &mut dyn FnMut(&mut ascended::view::View) -> bool| {
        let from = std::time::Instant::now();
        while !so(v) {
            assert!(from.elapsed().as_secs() < 60, "{what}: not in a minute");
            frame(v);
        }
        println!("{what}: {:.1} s", from.elapsed().as_secs_f64());
    };
    let r = read(&v.flown.over.place().mapped).expect("world 66 grows");

    // (Whose it is.)
    assert_eq!((v.turn("Low cacti", true), v.turn("Low cacti", false)), (Turn::Taken, Turn::Its));
    frame(&mut v);
    assert_eq!((v.turn("Low cacti", false), v.turn("Trees", false)), (Turn::Its, Turn::Anothers), "seen beside it, not clicked");
    v.stood.stand(&[0]);
    assert_eq!((v.turn("Trees", true), v.stood.waits()), (Turn::Taken, None), "clicked: the last one's rows let go of");
    frame(&mut v);
    frame(&mut v);
    assert_eq!(v.turn("Low cacti", false), Turn::Taken, "the one there no longer seen");

    // (Low cacti stood after a trip far off.)
    let far = |v: &mut ascended::view::View| {
        v.orbit.as_mut().expect("a viewer's").sent([0.0, 0.6, 0.8], aim);
        (0..3).for_each(|_| frame(v));
        assert!(v.orbit.as_ref().is_some_and(|o| o.away()) && !v.flown.over.under.chart.at_gate, "far off");
    };
    far(&mut v);
    let mut low = Low::default();
    low.ask(&pool, &r, 0);
    low.stand((0, 2), true);
    until(&mut v, "its low cacti stand", &mut |v| {
        low.beat(v, [0.0, 60.0]);
        !low.waits()
    });
    let eye = v.orbit.as_ref().map(|o| (o.away(), o.asked)).expect("a viewer's");
    assert!(!eye.0 && eye.1.at[0].hypot(eye.1.at[1] - 60.0) < 3.0, "back by the gate, on them: {eye:?}");
    // (Tried again: stood again, the eye left as it was turned.)
    v.orbit.as_mut().expect("a viewer's").wheel(3.0);
    let turned = v.orbit.as_ref().map(|o| o.asked);
    low.stand((1, 0), false);
    until(&mut v, "tried again", &mut |v| {
        low.beat(v, [0.0, 60.0]);
        !low.waits()
    });
    assert_eq!(v.orbit.as_ref().map(|o| o.asked), turned, "the eye left where it was");

    // (A column's row after another trip; then another form, the eye framed once its model came.)
    let model = |form| {
        let whole = whole_of(&r, form);
        let (f, p) = grown(&whole, 0, 2, r.world.gravity);
        (f.tall, p, Dressed { whole, age: AGES[2], blossoms: false })
    };
    let ((small, p, d), (tall, q, e)) = (model(forms::flora::ribbed::ColumnForm::Woolly), model(forms::flora::ribbed::ColumnForm::Cardon));
    assert!(tall > 1.5 * small, "{small} and {tall}");
    assert_eq!(v.turn("Column cacti", true), Turn::Taken);
    far(&mut v);
    v.stood.at([0.0, 60.0]);
    v.stood.stand(&[0]);
    v.stood.reframe();
    v.stood.model(0, p, d);
    until(&mut v, "its column stands", &mut |v| v.stood.waits().is_none());
    frame(&mut v);
    let on = |v: &ascended::view::View| v.orbit.as_ref().map(|o| (o.away(), o.asked.far)).expect("a viewer's");
    let first = on(&v);
    assert!(!first.0);
    v.stood.reframe();
    (0..5).for_each(|_| frame(&mut v));
    assert_eq!(on(&v), first, "not framed on the last form");
    v.stood.model(0, q, e);
    until(&mut v, "its other form stands", &mut |v| v.stood.waits().is_none());
    frame(&mut v);
    assert!(on(&v).1 > first.1, "framed on the taller one: {first:?}, {:?}", on(&v));
}
