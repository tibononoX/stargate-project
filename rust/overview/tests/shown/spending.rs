//! What changed in the tokens, and that the page they are told on never writes one thing over another (the owner, 2026-12-25: "Text issue on the tokens tab /
//! Also I'd like to have trends for tokens too").
use egui::Shape;
use overview::clock::DAY;
use overview::read::tokens::{Of, Spent};
use overview::read::told::Limit;
use overview::view::spending::{Trend, trend};

use super::*;

/// $20 a million written: `millions` of them in one answer, `hours` ago.
fn spend(all: &mut All, who: &str, hours: i64, millions: i64, answers: i64) {
    let hour = NOW.div_euclid(HOUR) * HOUR - hours * HOUR;
    all.tokens.by.insert(
        Of { hour, who: who.into(), model: "claude-opus-5-6".into(), ..Of::default() },
        Spent { written: millions * 1_000_000, again: 1000 * answers, answers, ..Spent::default() },
    );
}
fn ends(t: &Trend) -> Vec<[Option<i64>; 2]> {
    t.measures.iter().map(|m| [m.before, m.after].map(|v| v.map(|v| v.round() as i64))).collect()
}

/// The day against the one before it, each figure by the day; what moved it, those that moved the most first; its marks make up the whole.
#[test]
fn a_time_is_held_against_as_long_a_time_before_it() {
    let mut all = All::made();
    for (id, title) in [("a", "World - Suns"), ("b", "Tool - Merging")] {
        all.tokens.names.insert(id.into(), title.into());
    }
    spend(&mut all, "a", 60, 1, 1);
    for k in 1..=48 {
        spend(&mut all, "a", k, if k <= 24 { 1 } else { 3 }, 2);
    }
    spend(&mut all, "b", 3, 6, 4);
    let of = |all: &All, span| trend(&all.read(None), span, Clock::default(), NOW);
    let t = of(&all, Span::Day).expect("two days are kept");
    assert_eq!(ends(&t)[1], [Some(48), Some(52)], "answers: {t:?}");
    let [before, after] = [t.measures[0].before, t.measures[0].after].map(|v| v.expect("known"));
    assert!((before - 1440.0).abs() < 0.1 && (after - 600.0).abs() < 0.5, "{before} {after}");
    assert_eq!(
        t.lists[2].iter().map(|m| (m.name.as_str(), m.before.round() as i64, m.after.round() as i64)).collect::<Vec<_>>(),
        [("World - Suns", 1440, 480), ("Tool - Merging", 0, 120)]
    );
    assert_eq!(t.lists[0].iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["World", "Tool"]);
    assert!(t.measures.iter().all(|m| m.each.len() == t.marks.len()) && t.marks.len() - 2 * t.earlier <= 1, "{:?}", t.marks);
    assert_eq!(t.measures[4].after, None, "no piece merged: not told");
    // Three pieces a side, all since the first one known.
    all.trunk.merges = [40, 35, 30, 47, 20, 10, 5].map(|h| (NOW - h * HOUR, "claude/x".to_string())).to_vec();
    assert_eq!(ends(&of(&all, Span::Day).expect("told"))[4], [Some(360), Some(200)]);
    // Too little kept before it: its own later half against its earlier half. Nothing kept: nothing told.
    let t = of(&all, Span::Month).expect("told");
    assert!(t.told.contains("later half") && t.measures[0].before > t.measures[0].after, "{t:?}");
    assert_eq!(of(&All::made(), Span::Day), None);
}

/// The plan's week is held against the last one up to the same hour, not against all of it.
#[test]
fn the_plan_s_week_is_held_against_the_last_one_up_to_the_same_hour() {
    let mut all = All::made();
    for k in 0..=12 * 24 {
        spend(&mut all, "a", k, 1, 1);
    }
    all.told.limits = vec![Limit { at: NOW, of: String::new(), used: 20.0, resets: NOW.div_euclid(HOUR) * HOUR + 5 * DAY }];
    let t = trend(&all.read(None), Span::Plan, Clock::default(), NOW).expect("told");
    assert_eq!((t.earlier, t.marks.len()), (8, 17), "two days each, by six hours, and the hour in hand: {:?}", t.marks);
    assert!((t.measures[0].before.expect("known") - 480.0).abs() < 0.1, "{t:?}");
}

/// Every word written on a page, and where, within what is seen of it.
pub(super) fn texts(v: &View, shown: &mut Shown, size: [f32; 2], mouse: Option<Pos2>) -> Vec<(String, Rect)> {
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut out = Vec::new();
    for k in 0..if mouse.is_some() { 7 } else { 3 } {
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(size[0], size[1]))),
            time: Some(k as f64),
            events: mouse.filter(|_| k == 0).map(egui::Event::PointerMoved).into_iter().collect(),
            ..RawInput::default()
        };
        let of = ctx.run_ui(raw, |ui| pages::draw(ui, v, shown, false));
        out.clear();
        for one in of.shapes {
            let mut left = vec![one.shape];
            while let Some(shape) = left.pop() {
                match shape {
                    Shape::Vec(all) => left.extend(all),
                    Shape::Text(t) => {
                        let r = t.galley.rect.translate(t.pos.to_vec2()).intersect(one.clip_rect);
                        if r.is_positive() && !t.galley.text().trim().is_empty() {
                            out.push((t.galley.text().to_string(), r));
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    out
}

/// At any height of the window, the summary and the trends: what stood past its foot was all written on its last line.
#[test]
fn nothing_on_the_tokens_page_is_written_over_another() {
    let mut all = All::made();
    let kinds = ["World - Suns", "Tool - Merging", "Game - Sound", "Debug - Tickets", "UI - Jumper HUD", "Doc - Research and plans"];
    for (k, title) in kinds.iter().enumerate() {
        all.tokens.names.insert(k.to_string(), title.to_string());
        (0..14 * 24).step_by(5).for_each(|h| spend(&mut all, &k.to_string(), h, 1 + k as i64 + h % 3, 40));
    }
    all.trunk.merges = (0..14 * 24).step_by(7).map(|h| (NOW - h * HOUR, "claude/x".to_string())).collect();
    for used in [0, 4] {
        let mut read = all.read(None);
        read.spent = Some(overview::view::past::OVER[used].0);
        let v = overview::view::view(&read, Clock::default(), NOW);
        for trends in [false, true] {
            for size in [[1700.0, 620.0], [1700.0, 900.0], [2300.0, 1300.0]] {
                let mut shown = Shown { page: Page::Tokens, used, trends, ..Shown::default() };
                let words = texts(&v, &mut shown, size, None);
                assert!(words.len() > 40, "{}", words.len());
                for (k, (a, ra)) in words.iter().enumerate() {
                    for (b, rb) in &words[k + 1..] {
                        let both = ra.shrink(2.0).intersect(rb.shrink(2.0));
                        assert!(!both.is_positive(), "{size:?}, trends {trends}, {used}: \"{a}\" over \"{b}\", {ra:?} {rb:?}");
                    }
                }
            }
        }
    }
}

/// A day where an hour stands otherwise ("What failed", "What took the longest") leaves its room to the icon after it, all of a list one under the other.
#[test]
fn a_day_is_not_written_over_the_icon_beside_it() {
    let mut all = All::made();
    let day = 24 * 60;
    all.turns.past = Arc::new((0..6).map(|k| Past { good: k % 2 == 0, ..turn("plants", 40 + k * day / 2, 30 + k * day / 2, 10 + k * day / 2) }).collect());
    let mut read = all.read(None);
    read.over = Some(Span::Week);
    let v = overview::view::view(&read, Clock::default(), NOW);
    let mut shown = Shown { page: Page::Turns, over: 4, down: Some(1500.0), ..Shown::default() };
    let words = texts(&v, &mut shown, [2300.0, 1400.0], None);
    let days: Vec<Rect> = words.iter().filter(|w| w.0.ends_with(" Jan") || w.0.ends_with(" Dec")).map(|w| w.1).collect();
    let mut seen = 0;
    for d in days {
        let Some(name) = words.iter().filter(|w| w.0 == "Plants" && w.1.y_range().contains(d.center().y) && w.1.left() > d.left()).map(|w| w.1.left()).min_by(f32::total_cmp) else { continue };
        assert!(name - d.right() > overview::pages::jobs::ROOM * ui::look::UNIT, "{d:?}, its name from {name}");
        seen += 1;
    }
    assert!(seen > 3, "{seen}: {words:?}");
}

/// Each part of a bar pointed at says what it is, in a line: what ran, what failed of it, what was waited; beside the bar, all of it.
#[test]
fn a_part_of_a_bar_says_what_it_is() {
    let mut all = All::made();
    let one = |asked, started, ended, good| Past { good, ..turn("plants", asked, started, ended) };
    all.turns.past = Arc::new(vec![one(100, 80, 50, true), one(60, 40, 20, false), one(20, 15, 5, true)]);
    let v = all.view(NOW);
    let b = v.past.as_ref().expect("looked back on");
    assert_eq!((b.sessions[0].ran, b.sessions[0].lost), (60 * MINUTE, 20 * MINUTE));
    let mut shown = Shown { page: Page::Turns, ..Shown::default() };
    // (Under what goes on now, that takes the window's height.)
    let mut look = |mouse| {
        shown.down = Some(500.0);
        texts(&v, &mut shown, [2300.0, 1400.0], mouse)
    };
    let words = look(None);
    let row = words.iter().filter(|w| w.0 == "Plants").map(|w| w.1).min_by(|a, b| (a.left() + a.top() * -0.001).total_cmp(&(b.left() + b.top() * -0.001))).expect("its row");
    let mut told: Vec<String> = Vec::new();
    for x in (0..60).map(|k| row.left() + 12.0 * k as f32) {
        for (w, _) in look(Some(Pos2::new(x, row.center().y))) {
            if ["Ran: ", "Failed: ", "Waited: "].iter().any(|s| w.starts_with(s)) && !told.contains(&w) {
                told.push(w);
            }
        }
    }
    assert_eq!(told, ["Ran: 40 min, 2 jobs that went well", "Failed: 20 min, 1 job", "Waited: 45 min in line, 3 jobs"], "{row:?} {words:?}");
}
