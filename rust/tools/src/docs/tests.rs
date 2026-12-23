use super::code::Code;
use super::{checked, pages};
use crate::tree::Tree;

const FILE: &str = "pub fn opened(n: u32) -> u32 {\n    n + shut()\n}\nfn shut() -> u32 {\n    1\n}\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn it_opens() {}\n}\n";

fn tree(changes: &[(&str, &str)]) -> Tree {
    let mut t = Tree::default();
    let mut put = |p: &str, s: String| t.files.insert(p.into(), s);
    put("base/Cargo.toml", "[package]\nname = \"base\"\n".into());
    put("base/src/lib.rs", FILE.into());
    put("docs/MAP.md", "# Map\n\n## The crates\n\n| Crate | Holds | May use |\n|---|---|---|\n| `base` | all | |\n".into());
    let door = Code::read(&t).expect("read").door(&["base/src/lib.rs".into()]);
    let page = pages::HEADINGS.iter().fold(String::from("# One\n"), |s, h| {
        let body = match *h {
            "Owns" => format!("- `base/src/lib.rs`\n\nDoor sum: `{door}`. `opened()`.\n"),
            "What must hold" => "- It opens: `it_opens`.\n".into(),
            _ => "Told.\n".into(),
        };
        format!("{s}\n## {h}\n\n{body}")
    });
    t.files.insert("docs/systems/one.md".into(), page);
    for (path, text) in changes {
        t.files.insert((*path).into(), (*text).into());
    }
    for (path, text) in super::made::pages(&t) {
        t.files.insert(path, text);
    }
    t
}

fn wrong(changes: &[(&str, &str)], with: &str) {
    let e = checked(&tree(changes)).expect_err("it should not hold");
    assert!(e.contains(with), "{e}");
}

#[test]
fn a_good_tree_holds() {
    checked(&tree(&[])).expect("it holds");
}

#[test]
fn a_file_too_long_fails() {
    wrong(&[("base/src/lib.rs", &(FILE.to_string() + &"// more\n".repeat(800)))], "811 lines, over 800");
}

#[test]
fn a_function_too_long_fails() {
    let long = FILE.replace("    n + shut()", &format!("{}    n + shut()", "    shut();\n".repeat(100)));
    wrong(&[("base/src/lib.rs", &long)], "opened is 103 lines, over 100");
}

#[test]
fn a_file_without_a_page_fails() {
    wrong(&[("base/src/more.rs", "fn f() {}\n")], "base/src/more.rs: no page has it");
}

#[test]
fn a_door_changed_without_its_page_fails() {
    wrong(&[("base/src/lib.rs", &FILE.replace("opened(n: u32)", "opened(n: u64)"))], "its door changed");
    checked(&tree(&[("base/src/lib.rs", &FILE.replace("n + shut()", "n + shut() + 1"))])).expect("what is behind the door may change");
}

#[test]
fn a_rule_without_a_test_fails() {
    let t = tree(&[]);
    let page = t.files["docs/systems/one.md"].replace("`it_opens`", "nothing");
    wrong(&[("docs/systems/one.md", &page)], "no test holds");
}

#[test]
fn a_name_that_is_not_there_fails() {
    let t = tree(&[]);
    let page = t.files["docs/systems/one.md"].replace("`opened()`", "`closed()` in `base/src/shut.rs`");
    wrong(&[("docs/systems/one.md", &page)], "names closed()");
    wrong(&[("docs/systems/one.md", &page)], "names base/src/shut.rs");
}

#[test]
fn a_crate_that_uses_one_it_may_not_fails() {
    wrong(
        &[("world/Cargo.toml", "[dependencies]\nbase = { path = \"../base\" }\n"), ("docs/MAP.md", "\n## The crates\n\n| `base` | all | |\n| `world` | more | |\n")],
        "world uses base",
    );
}

#[test]
fn a_global_that_changes_fails() {
    wrong(&[("base/src/lib.rs", &(FILE.to_string() + "static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);\n"))], "N is a global that changes");
    // (What a thread keeps as its own in a page, in its two files alone.)
    let own = "thread_local! {\n    static MINE: u32 = const { 1 };\n}\n";
    wrong(&[("base/src/lib.rs", &(FILE.to_string() + own))], "thread_local! is a global that changes");
    let e = checked(&tree(&[("base/src/held.rs", own)])).expect_err("no page has it");
    assert!(!e.contains("global"), "{e}");
}

#[test]
fn a_made_page_out_of_date_fails() {
    let mut t = tree(&[]);
    t.files.insert("docs/made/crates.md".into(), "old".into());
    assert!(checked(&t).expect_err("old").contains("not what the code gives today"));
}
