//! What each answer of a session was at, read from its record; the titles the records tell; the sums of before kept.
use std::collections::BTreeMap;

use overview::read::acts::{Act, act};
use overview::read::place::Place;
use overview::read::tokens::Reading;
use serde_json::{Value, json};

fn call(name: &str, input: &Value) -> Value {
    json!([{"type": "text", "text": "now"}, {"type": "tool_use", "name": name, "input": input}])
}

#[test]
fn an_answer_is_told_by_the_heaviest_of_what_it_did() {
    let shell = |c: &str| act(&call("Bash", &json!({ "command": c })));
    let all = [
        ("sed -n 1,20p a.rs | cut -c1-200", Act::Look),
        ("git show origin/dev:a.ts | head", Act::Look),
        ("git status --short; git commit -qam x", Act::Git),
        ("cat a.txt; node F:/x/scripts/turn.mjs --who=a --for=\"b\" -- cargo test", Act::Build),
        ("npx vitest run a.test.ts", Act::Build),
        ("node F:/x/scripts/turn.mjs --who=a", Act::Notes),
        ("python - <<'EOF'\nopen('a','w').write('b')\nEOF", Act::Write),
        ("node tools/drive.mjs F:/b/drive go", Act::Drive),
        ("sleep 5", Act::Other),
    ];
    for (command, is) in all {
        assert_eq!(shell(command), is, "{command}");
    }
    let read = |f: &str| act(&call("Read", &json!({ "file_path": f })));
    assert_eq!([read("a.rs"), read("a.PNG"), act(&call("Agent", &json!({}))), act(&json!([{"type": "thinking"}]))], [Act::Look, Act::Picture, Act::Help, Act::Talk]);
    assert!(Act::ALL.iter().enumerate().all(|(k, a)| a.0 as usize == k && Act::of(k as i64) == a.0) && Act::of(99) == Act::Unknown, "kept by their number");
}

/// What did not compile, seen while it waited in line, is read once each; what was right, or could not be told, is not.
#[test]
fn slips_caught_in_line_are_read() {
    let dir = std::env::temp_dir().join(format!("caught-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("made");
    let now = overview::clock::now();
    let line = |who: &str, wrong: i64| json!({"at": now - 5, "who": who, "root": "r", "took": 9, "wrong": wrong}).to_string() + "\n";
    let mut turns = overview::read::turns::Reading::default();
    std::fs::write(dir.join("checks.jsonl"), line("sea", 0) + &line("land", 2)).expect("written");
    assert_eq!(*turns.read(&dir, now).caught, [(now - 5, "land".to_string())]);
    std::fs::write(dir.join("checks.jsonl"), line("sea", 0) + &line("land", 2) + &line("sea", 1)).expect("written");
    assert_eq!((turns.read(&dir, now).caught.len(), turns.read(&dir, now).caught.len()), (2, 2));
    std::fs::remove_dir_all(&dir).ok();
}

/// An answer is a line for each thing it holds: counted once, under the heaviest, in one look or two. A session is named by its record where the app no longer
/// lists it. Sums kept before this was told stay as they were, for sessions whose records are gone.
#[test]
fn what_was_done_is_read_with_the_tokens() {
    let dir = std::env::temp_dir().join(format!("acts-{}", std::process::id()));
    let write = |f: &str, words: &str| {
        let f = dir.join(f);
        std::fs::create_dir_all(f.parent().expect("in a folder")).expect("made");
        std::fs::write(f, words).expect("written");
    };
    let repo = dir.join("repo");
    let project: String = repo.to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let place = Place { records: dir.join("records"), told: dir.join("told"), ..Place::of(&repo) };
    let line = |id: &str, content: Value| {
        let usage = json!({"input_tokens": 1, "cache_read_input_tokens": 50, "output_tokens": 5});
        json!({"type": "assistant", "timestamp": "2026-12-23T05:16:38.809Z", "message": {"id": id, "model": "claude-opus-5-6", "content": content, "usage": usage}}).to_string() + "\n"
    };
    let title = |id: &str, t: &str| json!({"type": "custom-title", "customTitle": t, "sessionId": id}).to_string() + "\n";
    let first = title("one", "World - Old") + &title("one", "World - Suns") + &line("m1", json!([{"type": "thinking"}])) + &line("m1", call("Read", &json!({"file_path": "a.rs"})));
    write(&format!("records/{project}/one.jsonl"), &first);
    write(&format!("records/{project}/two.jsonl"), &title("two", "Told by the app otherwise"));
    write("told/tokens.json", &json!({
        "made": 2, "names": {}, "read": {}, "seen": "",
        "by": [[0, "one", "claude-opus-5-6", false, "high", false, false, false, 1, 1, 1, 1, 1, 9], [0, "gone", "claude-opus-5-6", false, "high", false, false, false, 1, 2, 3, 4, 5, 6]],
    }).to_string());
    let names = BTreeMap::from([("two".to_string(), "UI - Two".to_string())]);
    let now = overview::clock::now();
    let mut reading = Reading::default();
    let acts = |r: &overview::read::tokens::Tokens| r.by.iter().map(|(o, s)| (o.who.clone(), o.act, s.answers, o.old)).collect::<Vec<_>>();
    let told = reading.read(&place, &names, now);
    assert_eq!(acts(told), [("gone".into(), Act::Unknown, 6, false), ("one".into(), Act::Look, 1, false)]);
    assert_eq!([told.names["one"].as_str(), told.names["two"].as_str()], ["World - Suns", "UI - Two"]);
    // (Its last line comes later; another answer after it.)
    write(&format!("records/{project}/one.jsonl"), &(first + &line("m1", call("Bash", &json!({"command": "cargo test"}))) + &line("m2", json!([]))));
    let told = reading.read(&place, &names, now + 20 * overview::clock::MINUTE).clone();
    assert_eq!(acts(&told)[1..], [("one".into(), Act::Talk, 1, false), ("one".into(), Act::Build, 1, false)]);
    let again = Reading::default().read(&place, &names, now).clone();
    assert_eq!((acts(&again), again.names["one"].as_str()), (acts(&told), "World - Suns"), "kept, and read back");
    std::fs::remove_dir_all(&dir).ok();
}
