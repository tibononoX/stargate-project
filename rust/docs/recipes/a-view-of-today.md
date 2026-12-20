# A view of today's game

What its card is given at one place, drawn by ours and compared. **A new machine has none**: those there are ([their names](../systems/benches-and-pictures.md)) are written out by steps 2 to 4.

1. Its place: a line in `VIEWS` (`tools/today/game.mjs`): the page's address, the eye.
2. A dev server of today's game (`npm run dev` at the root, or the desktop app's preview), no other copy of the game open.
3. From the root, in PowerShell: `$env:STARGATE_DEV_APP = '<Stargate 3D Dev.exe>'; node rust/tools/today/writeOut.mjs http://localhost:5191 <view>`.
4. `node rust/tools/today/cards.mjs rust/worlds/<view>`: laid out for ours. Again after any change to `Frame`.
5. From `rust/`, `desk` built (`cargo build --release -p desk`): `node tools/today/whole.mjs <view>,<view>` (or `all`; `--vulkan`, `--time=200` after): each made from its seed and compared, the figures told, and `out/<view>-side.png`, theirs on the left; `node tools/today/told.mjs <view>`: the numbers that differ. Before a change and after it.
6. To hold the passes alone, on the view's own numbers: `desk <view> --shot=out/<view>.rgba`, then `node tools/today/compare.mjs <view>`.

7. With its trees: `node rust/tools/today/shots.mjs http://localhost:5191 <view>,<view> trees,all` writes `trees.rgba` and `all.rgba` beside its `picture.rgba` (a view written out first: steps 3 and 4).

Views are out of git, some 300 MB each.
