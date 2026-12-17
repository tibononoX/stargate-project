# A view of today's game

What its card is given at one place, drawn by ours and compared. **A new machine has none**: the eight there are ([their names](../systems/benches-and-pictures.md)) are written out by steps 2 to 4.

1. Its place: a line in `VIEWS` (`tools/today/game.mjs`): the page's address, the eye.
2. A dev server of today's game (`npm run dev` at the root, or the desktop app's preview), no other copy of the game open.
3. From the root, in PowerShell: `$env:STARGATE_DEV_APP = '<Stargate 3D Dev.exe>'; node rust/tools/today/writeOut.mjs http://localhost:5191 <view>`.
4. `node rust/tools/today/cards.mjs rust/worlds/<view>`: laid out for ours. Again after any change to `Frame`.
5. From `rust/`: `cargo run --release -p desk -- <view> --shot=out/<view>.rgba`, then `node tools/today/compare.mjs <view>`: the figures, and `out/<view>-side.png`, theirs on the left. Before a change and after it, with and without `--vulkan`, at all five.

Views are out of git, some 300 MB each.
