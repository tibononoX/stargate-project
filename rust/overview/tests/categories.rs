//! "Finishing the game" is the sum of every plan left, in nine categories; the gate has a chevron locked for each ninth of a plan that is done.
use std::path::PathBuf;

use overview::read::plans::{INDEX, categories, phases, plans};
use overview::read::record::At;
use overview::read::told::{Gone, Phase, Plan, Step, Sum, Under, WHOLE, percent};
use overview::view::Doing;
use overview::view::plans::{Of, Planned, all, first, standing};

/// The plans' own page, as it is in this checkout.
#[test]
fn every_plan_of_the_docs_is_in_one_of_nine_categories() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let page = |f: &str| std::fs::read_to_string(root.join(f)).unwrap_or_default().replace("\r\n", "\n");
    let index = page(INDEX);
    let cats = categories(&index);
    assert_eq!(cats.iter().map(|c| c.n).collect::<Vec<_>>(), (1..=9).collect::<Vec<_>>(), "{INDEX}: always nine");
    let read = plans(&index, |files| files.iter().map(|f| page(f)).collect());
    for p in &read {
        assert_ne!(p.under, Under::Nothing, "{INDEX}: {:?} stands under none of the nine headings, nor \"Finished before\"", p.name);
    }
    for c in &cats {
        assert!(!c.name.is_empty() && !c.line.is_empty(), "{INDEX}: category {} says nothing of itself", c.n);
        assert!(read.iter().any(|p| p.under == Under::Category(c.n)), "{INDEX}: no plan under {:?}", c.name);
    }
}

fn index(more: &str) -> String {
    let mut out = String::from("# Plans\n\nWords.\n");
    for n in 1..=9 {
        out += &format!("\n## {n}. Part {n}\n\nWhat part {n} is.\n\n| Plan | In plain words | Its phases | How it stands |\n|---|---|---|---|\n");
        out += &format!("| Plan {n} | Words | [steps](p{n}.md) | |\n");
        if n == 3 {
            out += more;
        }
    }
    out + "\n## Finished before\n\n| Plan | In plain words | Its phases | How it stands |\n|---|---|---|---|\n| Old | Words | [steps](old.md) | |\n\n## Who works on them\n\nNobody.\n"
}
/// Part 1 is done; of part 2 a step is in hand; of each other one, 2 h are left, and a step nobody guessed.
fn page(file: &str) -> String {
    let row = |n: usize, name: &str, time: &str| format!("| {n} | {name} | seen | {time} |\n");
    let head = "| | Step | Ends when | Time |\n|---|---|---|---|\n";
    match file {
        "docs/p1.md" | "docs/old.md" => head.to_string() + &row(1, "One", "2 h. **Done**") + &row(2, "Two", "4 h. **Built**"),
        "docs/p2.md" => head.to_string() + &row(1, "One", "2 h. **In hand**") + &row(2, "Two", "4 h") + &row(3, "Three", "9 h. **Moved** to part 3") + &row(4, "**Dropped**. Four", "9 h"),
        "docs/new.md" => head.to_string() + &row(1, "One", "10 h. **Begun**") + &row(2, "Two", "5 to 7 h") + &row(3, "Three", "not known"),
        _ => head.to_string() + &row(1, "One", "2 h") + &row(2, "Two", "not known"),
    }
}
fn made(more: &str) -> Vec<Planned> {
    let index = index(more);
    let read: Vec<Plan> = plans(&index, |files| files.iter().map(|f| page(f)).collect());
    all(&Of { told: &[], read: &read, categories: &categories(&index), hands: &[] }, None, |_| (Doing::Quiet, String::new()))
}

/// The owner, 2026-12-23: "a total of all the plans left, if new plan is made it should react accordingly".
#[test]
fn a_new_plan_changes_the_count_the_hours_and_the_chevrons() {
    let was = made("");
    let sum = first(&was).expect("the sum");
    assert_eq!((sum.plan.name.as_str(), sum.at, sum.count.as_str()), (WHOLE, At::Now, "2 of 18 phases"), "those moved, dropped or finished before count nowhere");
    assert_eq!(sum.left, "20 h, 7 not guessed", "6 h of part 2, 2 h of each of the seven others");
    assert_eq!(sum.plan.locked(), 1, "6 h of 40");

    let now = made("| New | Words | [steps](new.md) | |\n");
    let sum = first(&now).expect("the sum");
    assert_eq!((sum.count.as_str(), sum.left.as_str()), ("2 of 21 phases", "35 to 37 h, 8 not guessed"));
    assert_eq!((sum.plan.phases[2].at(), sum.plan.locked()), (At::Now, 0), "its category is in hand with it; 6 h of 64 are no ninth any more");
    // (A step weighs its hours; one nobody guessed, the mean of its plan's: 6 done, of 6 and 6 and seven times 4 and 24.)
    assert!((sum.plan.part() - 6.0 / 64.0).abs() < 1e-3, "{}", sum.plan.part());
    let steps = |n: usize, at: &[At]| {
        let mut p = sum.plan.phases[n].clone();
        let done = at.iter().filter(|a| **a == At::Done).count() as f32;
        p.sum = Some(Sum { done, all: at.len() as f32, none: 0 });
        standing(&p)
    };
    assert_eq!((steps(3, &[At::Done, At::Ahead]), steps(3, &[At::Ahead]), standing(&sum.plan.phases[1])), ("Part done", "Ahead", "In hand"), "ahead only where nothing is done");
    let third: Vec<&str> = now.iter().filter(|p| p.plan.under == Under::Category(3)).map(|p| p.plan.name.as_str()).collect();
    assert_eq!(third, ["New", "Plan 3"], "beside the others of its category, those in hand first");
}

/// The owner, 2026-12-24: "chevrons should light up base on percentage of total completion divided by 9 so that at each chevron thresholds, chevrons lights up".
#[test]
fn a_chevron_locks_at_each_ninth_of_the_whole_and_not_before() {
    let part = |n: i64, done: f32, all: f32| Phase { n, sum: Some(Sum { done, all, none: 0 }), ..Phase::default() };
    let locked = |done: f32, all: f32| Plan { phases: vec![part(1, done, all)], ..Plan::default() }.locked();
    for n in 1..=9 {
        let ninth = 100.0 * n as f32;
        assert_eq!((locked(ninth - 0.9, 900.0), locked(ninth, 900.0)), (n - 1, n), "{n} ninths, just under and on it");
    }
    assert_eq!([0.0, 11.1, 11.2, 48.0, 99.9, 100.0].map(|p| locked(p, 100.0)), [0, 0, 1, 4, 8, 9], "11.1 % is written of 11.08 too: by the exact share");
    assert_eq!([0.0, 0.004, 0.484, 0.989, 0.994, 0.996, 0.9999, 1.0].map(percent), [0, 0, 48, 99, 99, 99, 99, 100], "never 100 % with the ninth dark");
    // (Hours that add up to a ninth in many small steps, none of them a round number.)
    let many = |done: usize| Plan { phases: (0..900).map(|k| part(k, if (k as usize) < done { 0.7 } else { 0.0 }, 0.7)).collect(), ..Plan::default() }.locked();
    assert_eq!([99, 100, 499, 500, 899, 900].map(many), [0, 1, 4, 5, 8, 9]);
}

/// How a category stands, or which of them it is, is nothing to the gate; nor how many phases a plan has.
#[test]
fn no_category_has_a_chevron_of_its_own() {
    let nine = |change: &dyn Fn(&mut Phase)| {
        let mut phases: Vec<Phase> = (1..=9).map(|n| Phase { n, sum: Some(Sum { done: 0.0, all: 10.0, none: 0 }), ..Phase::default() }).collect();
        phases.iter_mut().for_each(change);
        Plan { phases, ..Plan::default() }.locked()
    };
    assert_eq!(nine(&|p| p.hand = true), 0, "all in hand, nothing done");
    for n in 1..=9 {
        assert_eq!(nine(&|p| p.closed = p.n == n), 1, "category {n} done, the eight others not begun: the first chevron");
    }
    assert_eq!(nine(&|p| (p.hand, p.sum) = (p.n < 3, Some(Sum { done: 4.0, all: 10.0, none: 0 }))), 3, "none done, two fifths of each");
    // (A plan pinned, of three phases and of nine: by the hours guessed, or each phase the same.)
    let done = |k: i64| vec![Step { id: String::new(), name: String::new(), at: if k == 1 { At::Done } else { At::Ahead }, note: String::new(), since: None }];
    let pinned = |of: i64, hours: &dyn Fn(i64) -> Option<(i64, i64)>| Plan { phases: (1..=of).map(|n| Phase { n, steps: done(n), hours: hours(n), ..Phase::default() }).collect(), ..Plan::default() }.locked();
    assert_eq!((pinned(3, &|_| None), pinned(9, &|_| None)), (3, 1));
    assert_eq!(pinned(9, &|n| Some(if n == 1 { (8, 8) } else { (1, 1) })), 4, "half of its hours");
}

#[test]
fn a_plan_in_no_category_is_shown_and_not_counted() {
    let lost = "\n## A tenth\n\n| Plan | In plain words | Its phases | How it stands |\n|---|---|---|---|\n| Lost | Words | [steps](lost.md) | |\n";
    let index = index("") + lost;
    let read = plans(&index, |files| files.iter().map(|f| page(f)).collect());
    let all = all(&Of { told: &[], read: &read, categories: &categories(&index), hands: &[] }, None, |_| (Doing::Quiet, String::new()));
    assert_eq!((all[0].count.as_str(), all[1].plan.name.as_str(), all[1].plan.under), ("2 of 18 phases", "Lost", Under::Nothing), "right under the sum");
    assert_eq!(all.last().map(|p| p.plan.name.as_str()), Some("Old"));
}

/// A phase another plan has now, or given up, stays in its plan's own list and counts nowhere, said in its row, its heading or a sentence.
#[test]
fn what_is_moved_or_dropped_counts_no_more() {
    let index = "| Plan | Plain | Its phases | Stands |\n|---|---|---|---|\n| Land | Words | [steps](land.md) | |\n";
    let land = "| | Step | Ends when |\n|---|---|---|\n| 1 | The hills | **Dropped** |\n| 2 | The rivers | seen |\n| 3 | The coasts | seen |\n| 4 | The dunes | seen |\n| 5 | The scree | seen |\n\n\
        Item 3 moved: the sea has it. Items 4 and 5 done. Step 2 moved the sea level.\n";
    let all = plans(index, |_| vec![land.into()]);
    let said = |of: &[overview::read::told::Phase]| of.iter().map(|p| (p.label.clone(), p.at(), p.gone)).collect::<Vec<_>>();
    assert_eq!(said(&all[0].phases), [("2".into(), At::Ahead, None), ("4".into(), At::Done, None), ("5".into(), At::Done, None)]);
    assert_eq!(all[0].gone.iter().map(|p| (p.label.as_str(), p.gone)).collect::<Vec<_>>(), [("1", Some(Gone::Dropped)), ("3", Some(Gone::Moved))]);
}

/// Where a phase stands is told by its square: its name is without it, and still names it whole where the word is part of it.
#[test]
fn a_phase_is_named_without_where_it_stands() {
    let page = "| | What | Time |\n|---|---|---|\n| **T2. The tools, and the first three** (**begun, 2026-12-24**: nine made ([how](a.md), so)) | x | 2 h |\n| **G1. What each part costs** (**Done**, 2026-12-23) | x | 2 h |\n\
        | **G2. One description of a sun**. **Begun**, 2026-12-24 | x | 2 h |\n| **G3. The land, built of tiles** | x | 2 h |\n| **G4. A house built (of stone)** | x | 2 h |\n";
    let all: Vec<_> = phases(page).into_iter().map(|p| (p.name.clone(), p.at())).collect();
    let is = |name: &str, at| (name.to_string(), at);
    assert_eq!(all[..3], [is("The tools, and the first three", At::Now), is("What each part costs", At::Done), is("One description of a sun", At::Now)]);
    assert_eq!([&all[3].0, &all[4].0], ["The land, built of tiles", "A house built (of stone)"]);
}
