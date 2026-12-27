# 06. The Model Viewer

**Asked**, the owner, 2026-12-22: "Port the 3D viewer model into the new AE". The web's page (`/tools/models`, `web/src/tuner/models/ModelViewer.tsx`) is the list
of what to offer, as the Tree maker was for the Nature Viewer (W4: nothing held to it).

## What it is

- **Its view**: a fourth choice over the View, "Models": another copy of the world, its gate's, where every one of these models stands. The game's own passes draw
  them; all else is hidden and a plain backdrop laid, dark or pale, or the world is left round them.
- **Its tab**, in Tools: the model, the side it is seen from, what is behind it, its light, its states, its facts.

| Of the web's page | In AE |
|---|---|
| The gate, its 8 views; chevrons lit, ring turned, top chevron locked | the same |
| The gate's iris | not yet: the Rust game makes its blades and does not draw them |
| The gate's textures panel; a real world's light, hour and weather on it | no panel; its world's own light, the hour on the day bar, the weather by the editor's |
| The DHD, its 4 views, lit | the same |
| The SGC's keyboard; the woman | not yet: the Rust game has neither |
| The man, his 3 views | the same |
| The puddle jumper, its 19 views, its boxes | the same, two more views (a weapon bay, its drones), its level of detail picked |
| (not of the web's) | the Tel'tak, since 2026-12-27 ([its plan](../TELTAK_PLAN.md)): nineteen views, in flight, landed and inside; its wings out, its hatch open, its lamps, its level of detail |
| The rocks | each stone, plant and thing left on the ground that its world has, one at a time |
| The trees, the flora | the Nature Viewer has them |
| The light: from left or right, how high, going along with one | a lamp going along or held, how high; or the world's own |
| Turning by itself, a pale background | the same |

What was built and how: [the Model Viewer](../../rust/docs/systems/the-model-viewer.md).

## Its phase

| Phase | What | Done when |
|---|---|---|
| AM1, built 2026-12-22 | The view, the tab, the five models and their states | each model is drawn alone, its parts go where asked |

Left for when the game has them: the iris, the woman, the keyboard, each a line in `Model` or a state in `Posed`.
