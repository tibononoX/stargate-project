//! What the owner's friends see of the page Game, on the web (scripts/progress.mjs sends it; the owner, 2026-12-26): what is written for it, and when it is sent.
use overview::read::friends::{Telling, Web, cards, hide, web};
use overview::read::git::commits;
use overview::read::released::Released;
use overview::view::came::Picture;
use overview::view::{Area, Knot, Live, Tree};

fn tree() -> Tree {
    let of = |id: &str, at: i64, front: bool| Knot {
        id: id.into(),
        at,
        front,
        named: true,
        features: vec!["Clear ice".into()],
        says: "The ground's `near` layer (ticket 171)".into(),
        ..Knot::default()
    };
    let first = Knot {
        area: Some(1),
        friends: "Ice is clear now.".into(),
        pictures: vec![Picture { file: "F:/kept/a-1.jpg".into(), size: [1600, 900], words: "Tell me which you like".into() }],
        ..of("a", 9, true)
    };
    let areas = ["The sky", "The land"].map(|name| Area { name: name.into(), ..Area::default() }).to_vec();
    Tree { knots: vec![first, of("b", 8, false), of("c", 7, true), of("d", 6, false)], areas, ..Tree::default() }
}

/// What changes the game alone; its names, its sentence for them, its pictures: never what was said to the owner, nor by whom.
#[test]
fn they_are_told_what_came_in_and_nothing_said_to_the_owner() {
    let mut t = tree();
    let told = cards(&t).expect("git has answered");
    assert_eq!((&told["since"], &told["cards"][0]["area"], &told["cards"][0]["says"]), (&6.into(), &"The land".into(), &"Ice is clear now.".into()));
    assert_eq!(told["cards"].as_array().map(|c| c.iter().map(|c| c["id"].as_str().unwrap_or("")).collect::<Vec<_>>()), Some(vec!["a", "c"]));
    let text = told.to_string();
    assert!(!["which you like", "ticket", "near"].iter().any(|w| text.contains(w)), "{text}");
    t.web.hidden.insert("a".into());
    let told = cards(&t).expect("one is hidden");
    assert_eq!((told["cards"].as_array().map(Vec::len), &told["hidden"][0]), (Some(1), &"a".into()));
    assert_eq!(cards(&Tree::default()), None, "before git has said anything");
    assert!(told["live"].is_null() && told["cards"][0]["live"] == false, "no release known");
    (t.knots[2].live, t.knots[2].version) = (true, "a0.2.0".into());
    t.live = Some(Live { all: vec![(Released { version: "a0.2.0".into(), at: 20, lacks: 2, till: 7 }, String::new())], ..Live::default() });
    let told = cards(&t).expect("a release is known");
    assert_eq!((&told["live"]["at"], &told["live"]["all"][0], &told["cards"][0]["live"], &told["cards"][0]["version"]), (&20.into(), &serde_json::json!({ "version": "a0.2.0", "at": 20, "till": 7 }), &true.into(), &"a0.2.0".into()));
}

/// A commit's own sentence for them, beside the features it names.
#[test]
fn a_commit_says_it_for_them() {
    let all = commits("abc\u{1f}5\u{1f}p\u{1f}Ice\u{1f}Clear ice,Snow\u{1f}You see through the ice. \nabd\u{1f}4\u{1f}p\u{1f}Old\u{1f}\n");
    assert_eq!(all.iter().map(|c| (c.features.len(), c.friends.as_str())).collect::<Vec<_>>(), [(2, "You see through the ice."), (0, "")]);
}

/// Written once it has stood half a minute, only where there is a site; sent until it is there, not at every look; its link is told once something is.
#[test]
fn it_is_sent_once_it_stands_and_where_there_is_a_site() {
    let dir = std::env::temp_dir().join(format!("overview-friends-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let (t, mut tells) = (tree(), Telling::default());
    let due = |tells: &mut Telling, t: &Tree, s: i64| tells.due(&dir, t, 1_000_000_000 + s * 1000);
    assert!(!due(&mut tells, &t, 0) && !due(&mut tells, &t, 60) && !dir.join("cards.json").exists(), "no site");
    std::fs::write(dir.join("site.json"), r#"{"url":"https://friends.example/progress","key":"k"}"#).expect("a site");
    assert!(!due(&mut tells, &t, 60) && !due(&mut tells, &t, 80));
    assert!(due(&mut tells, &t, 91));
    assert!(dir.join("cards.json").exists() && !due(&mut tells, &t, 100), "it is being sent");
    assert!(due(&mut tells, &t, 300), "it did not get there: again");
    assert_eq!(web(&dir), Web::default(), "nothing is there yet to give a link to");
    std::thread::sleep(std::time::Duration::from_millis(30));
    std::fs::write(dir.join("sent.json"), "{}").expect("sent");
    assert!(!due(&mut tells, &t, 600), "it is there");
    assert_eq!(web(&dir).link.as_deref(), Some("https://friends.example/progress"));
    // (What is written next is newer than what was sent, by the clock of the files.)
    std::thread::sleep(std::time::Duration::from_millis(30));
    hide(&dir, "a", true).expect("hidden");
    hide(&dir, "c", true).expect("hidden");
    hide(&dir, "a", false).expect("shown");
    let t = Tree { web: web(&dir), ..t };
    assert_eq!(t.web.hidden.iter().collect::<Vec<_>>(), ["c"]);
    assert!(!due(&mut tells, &t, 610) && due(&mut tells, &t, 641), "one hidden is told at once");
    std::fs::remove_dir_all(&dir).ok();
}
