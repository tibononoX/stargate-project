# Leaving today's game, on purpose

While the game is moved, what differs from today's is a fault. Where the owner asks for a difference:

1. Say it in the system's page, "Why so": what, since when, asked by whom.
2. **The rules**: the kept answers are the TypeScript's, and writing them again changes nothing. The test that holds the rule to them (each page's "What must hold" names its own; search `world/tests` and `rules/tests` for what the rule makes) leaves out what changed, by world or by function, and the rule gets a test of its own: what must be true of it,
   or a copy of the Rust's own answers. Both sides of the rule are still held to each other.
   A copy: a test reads its file as `today::Kept` and compares through it (`differs`, `apart`, `found`), ending with `if kept.keep() { return }`
   (the rules' tests do it in `common`). `STARGATE_KEEP=1 cargo test -p <crate> --test <file> -- --test-threads=1 <test>` then writes the Rust's own
   to `given/ours/<file>` (the map's lists: `given/map/ours`), which the tests hold from then on. Run it once more where a test reads a kept line to
   make what it holds (the plants' roles from its covers), and see that a third changes nothing. Keep only tests that pass before the change:
   one already failing would keep a fault unseen.
   Two branches that both keep: the one merged second makes its copies again on top (`STARGATE_KEEP=1`), never merges them by hand.
3. **The picture**: `compare.mjs` then measures the change too. Compare first without it, so that nothing else moved; then draw the new one under another name (`--shot=out/<view>-new.rgba`), and compare the next ones with it: `compare.mjs <view> <file>` takes the file that is ours; theirs is `worlds/<view>/picture.rgba`, replaced by it.
4. A change to the land moves every world: free while the game is in development (the owner's rule); the commit says what moved.

Better: move first, match, then change. Two causes in one wrong pixel cannot be told apart.
