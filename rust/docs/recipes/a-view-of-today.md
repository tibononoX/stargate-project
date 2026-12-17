# A view of today's game

What its card is given at one place, drawn by ours and compared.

1. Its place: a line in `VIEWS` (`tools/today/game.mjs`): the page's address, the eye.
2. A dev server of today's game (the preview tool's `stargate-rust-trial`, or `npm run dev`), no other copy of the game open.
3. From the root, in PowerShell: `$env:STARGATE_DEV_APP = '<Stargate 3D Dev.exe>'; node rust/tools/today/writeOut.mjs http://localhost:5191 <view>`.
4. `node rust/tools/today/cards.mjs rust/worlds/<view>`: laid out for ours. Again after any change to `Frame`.
5. From `rust/`: `cargo run --release -p desk -- <view> --shot=out/<view>.rgba`, then `node tools/today/compare.mjs <view>`: the figures, and `out/<view>-side.png`, theirs on the left.

Views are out of git, some 300 MB each.
