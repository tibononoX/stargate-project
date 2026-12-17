# A system, a crate, a library

**A system**: its page first (`docs/systems/<name>.md`, the nine headings of any other): its job, what is not, its door, its data, what must hold. It shows at once when a thing belongs elsewhere. Then its files, each under "Owns"; its tests, each named by a rule;
`cargo run -p tools -- docs --check` says the rest, its door's sum among it. A line in [MAP](../MAP.md), under "I want to change".

**A crate**: only when what it holds must not know something others do. Its folder, its line in `Cargo.toml`, `[lints] workspace = true`, its row in MAP's table with those it may use. Never an empty one.

**A library**: free to use and to ship (MIT, Apache, BSD, zlib), doing one thing at an edge or in sums. Its reason in its system's page, under "Why so". One used by several crates has its version in `Cargo.toml`.

**A file near 800 lines, a function near 100**: cut along a line the page then shows. The limit is not raised.
