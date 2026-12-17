# Benches and pictures

## Job

Today's game and ours at the same views: written out, drawn, compared pixel by pixel, timed.
**Not its job**: today's rules' answers ([today's answers](todays-answers.md)).

## Owns

- `desk/src/bench.rs`
- `tools/today/game.mjs`
- `tools/today/inPage.js`
- `tools/today/writeOut.mjs`
- `tools/today/cards.mjs`
- `tools/today/compare.mjs`
- `tools/today/compare.test.mjs`
- `tools/today/png.mjs`
- `tools/today/timeGame.mjs`
- `tools/today/compileGame.mjs`

**Door**: `bench::timed`, `bench::picture`; the scripts, each told at its head.

Door sum: `95224745`

## In and out

A view is a folder of `rust/worlds/`: what the game gave its card (`frame.json`, its textures), the picture it made, and `card/`, the same laid out for ours. Out of git: some 300 MB each. The trial's five: `1km`, `1500m`, `2500m`, `37km`, `moon` (what is compared and timed). Three seen wide, to fly in: `fly-1km`, `fly-5km`, `fly-37km`. The phases' 30 views are to come (phase 9).

## How it is built

`writeOut.mjs` opens today's game at a view and takes down each call it makes to its card; `cards.mjs` lays them out by the shaders' own block; `desk --shot` draws; `compare.mjs` tells how far apart, and writes the two side by side. `timed`:
so many frames, two on their way at once, the middle time of each pass.

## What is modular

A view: [its recipe](../recipes/a-view-of-today.md). When the land is made in Rust, the frozen views go, and the 30 views of phase 9 take their place.

## What must hold

- How far apart two pictures are is told right: `how far two pictures are apart`.
- A PNG is written whole: `a picture begins and ends as a PNG does`.

## Why so

The calls taken down, not the game's code asked: the same for any of its passes, and nothing in the game is changed for it.

**How much is too much?** `compare.mjs` only tells. Until phase 3: the figures of [land](land.md), "State", are to be had again at all five, by both cards. Bounds of the plan for what comes: 0.2 of 255 on average, 3 for 99.9 % of the pixels.

## Cost

A view written out: some 20 s. Compared: 1 s. One copy of either game at a time when anything is timed.

## State

Works. Eight views written at today's commit 8423800a, the rules' answers at a later one (43fd97a1): between them trees and their shadows changed, which are not drawn here. Views are written again when phase 3 starts.
