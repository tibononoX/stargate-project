# The docs' check

## Job

Keeps these pages true and the code from knotting: each file has one page, each rule a test, no file or function past its length, no crate using one it may not.
**Not its job**: whether a page is clear: the fresh reader at each phase's end.

## Owns

- `tools/src/main.rs`
- `tools/src/lib.rs`
- `tools/src/tree.rs`
- `tools/src/docs/*`
- `tools/tests/real.rs`

**Door**: `cargo run -p tools -- docs` (makes `docs/made/`), `docs --check`, `docs --door docs/systems/<page>.md`.

Door sum: `91f65532`

## In and out

In: the files of `rust/` but what is made or kept (`target`, `worlds`, `answers`, `cache`, any folder `made`). Out: what is to be put right, a line each.

## How it is built

`code.rs` reads Rust by syn: functions, their lengths, public names, tests. A page's door is the sum of the public signatures of the files it owns: change one and the page must be read again and given the new sum. `laws.rs` reads who uses
whom in the crates' own files and holds it to the table of [MAP](../MAP.md). Limits: `limits.rs`.

## What is modular

A check: a function that adds to `wrong`, and a tree that fails it in `tests.rs`. A page made from the code: `made.rs`.

## What must hold

- The tree as it stands holds: `the_tree_as_it_stands_holds`.
- A file too long fails: `a_file_too_long_fails`.
- A function too long fails: `a_function_too_long_fails`.
- A file without a page fails: `a_file_without_a_page_fails`.
- A door changed without its page fails: `a_door_changed_without_its_page_fails`.
- A rule without a test fails: `a_rule_without_a_test_fails`.
- A name that is not in the code fails: `a_name_that_is_not_there_fails`.
- A crate that uses one it may not fails: `a_crate_that_uses_one_it_may_not_fails`.
- A global that changes fails: `a_global_that_changes_fails`.
- A made page out of date fails: `a_made_page_out_of_date_fails`.

## Why so

syn, quote, proc-macro2 (MIT or Apache) read Rust as its compiler does; words looked for in text had missed functions. They are in no program that ships.

## Cost

A second.

## State

Works. The JavaScript under `tools/today/` is held to its files' length alone: it goes with the phases.
