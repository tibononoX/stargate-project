use std::path::Path;
use std::process::ExitCode;

use tools::docs;
use tools::tree::Tree;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let done = match args[..] {
        ["docs"] => Tree::read(&root).and_then(|t| docs::made::write(&t, &root)),
        ["docs", "--check"] => Tree::read(&root).and_then(|t| docs::checked(&t)),
        ["docs", "--door", page] => Tree::read(&root).and_then(|t| docs::door_of(&t, page)),
        _ => Err("tools docs [--check | --door <page>]: the pages made from the code, every page held to it, a door's sum".into()),
    };
    match done {
        Ok(said) => {
            println!("{said}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
