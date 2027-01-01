# Backlog: what the older sessions left

A part of [BACKLOG.md](../BACKLOG.md), its index.

Five sessions that worked on the web game were closed on 2026-12-23 (the owner: "Save the older sessions' unfinished ideas, then delete them"): the sound, the character and the
wormhole, the maps and menus, the scenarios, the terrain's science. Each wrote down what it had left. What another doc already holds is only pointed at. The code they
speak of is the web's; the ideas are for the Rust game. **Nothing here is started or decided.**

## The sound

- **The biomes heard in 3D**, phases 2 to 5 ([sound-plan/08](../sound-plan/08-the-biomes-heard-in-3d.md)): a chorus from its own spot, frogs from their pond, leaves from their
  tree; lakes, rivers, falls and the surf's line from where they are; rain and snow on each cover; a forest's own echo. Phase 1 was made on the web and nobody has listened to it.
- **The place's sound, what is next** ([sound-plan/06](../sound-plan/06-the-spatial-sound-engine.md), "Next, to build on it"): other players' steps and each thunder from where they are, the beds turned
  with the head, the land's answers taken again as the ear moves, a cave's walls from its shape, slopes answering by their face; puddles and snow under the feet.
- **The open air is dry** (the owner's ear, 2026-12-13): never a copy of the sound off the ground, never a late echo in the open.
- **The steady wind stands in** for a true weather ("not dynamic (we don't have 3d weather engine yet)", the owner).
- **The wormhole's last two sounds** (the gate's own sound for the arrival, the white flash with it) were never judged by the owner.
- **People who speak** (the owner, 2027-01-01, of VoiceStudio: "note somewhere if we can use it later on"; not from an older session): we can, as a tool that makes the files ahead,
  with a model whose terms are free. What for, which, the terms, a first try: [the sound, 13](../rust-plan/21-the-sound/13-spoken-voices.md). Waits on: a mission that needs voices, or the owner's word.
- To know when making it: the gate's recorded travels (teleport_1 to 7) are silent for their first 0.15 to 0.22 s, so start them that much ahead; at the gate's own level
  they were 5 to 18 dB under the tunnel. Chrome's compressor adds some 6 dB of its own. Measure a recording at the rate its file says, 44,100 or 48,000.

## The character

- **A body moved by muscles** (the owner, 2026-12-07: "can you simulate actual body muscles behavior like euphoria does?"): balance by physics was tried, then recorded motion took its
  place. Never started: back, neck, shoulders and arms as weights moved by muscles of limited strength, that lag, swing, brace and tense; pushed by the wind and by bumps;
  losing one's balance ([character-plan/02](../character-plan/02-phase-4-better-people-done-2026-12-07-fo.md), "To come"): stumbling, windmilling at an edge, hands out in a fall, going limp, getting up.
- **What still moves by formula**: standing, stairs, slopes' edges, crouching, jumps, climbs (character-plan/02). Also: no recording of a sharp turn back, and they no longer look
  round while walking or running.
- **Another's model** ("make it modular so it can be built upon later and compatible with future assets"): any humanoid glTF was meant to load; none was ever tried.
- Why recorded motion won: by formula the figure was off balance for 58 % of a steady walk, 75 % of a run and nearly all of a turn back, which braked at 22 m/s² (a fit person: some 6 to 8).
- Free motion: CMU's, used and credited; 100STYLE (CC BY 4.0) runs at 1.3 m/s only, no good for a run; the Quaternius Universal Animation Library (CC0) could give jumps and climbs.
- **The wormhole trip** ([WORMHOLE_PLAN](../WORMHOLE_PLAN.md), 10 and 11): players' gates, one tunnel travelled together, one's own steps and breath in it. The owner never judged its last look.

## The maps and the menus

In hand since 2026-12-29 in [the maps made anew](../rust-plan/31-the-maps.md): the one movement down to the ground (MP5), places marked on a planet (MPS, built), marks as icons (MP15). Kept here for how the web did it.

- **One movement from the planet to the ground and back** (the owner, 2026-12-13: "the ground to planet transition needs to be worked on, current way you implemented it is perfectly fine but
  needs to be smoother"). Made on the web, not found in the Rust game. How: each frame the map tells where it drew the planet (its middle, its radius r in pixels, its axes); the
  3D camera is put at `R / sin(atan(r / f))` from its middle, turned by those axes, `f = min(h, 0.95 w) / 2 / tan(fov / 2)`, so both draw it the same; the map fades out in 0.3 s; down in
  1.7 s, back up in 2.4 s with the map in over its last 0.6 s; the height eased by its logarithm, the turn made in the 55 % nearest the ground. What the map tells is ignored while r is
  20 px or less (its first frame is partial). Both must show the same moment, or the light jumps. Going down through a cloud deck gave a few pale frames.
- **A ship opens the star system** ("if in space or in a ship, open the star system map, or open the planet map if in orbit"): the Rust map picks its level by the height alone
  (`Level::fitting`), whatever one flies.
- **More places marked on the planet** than the gate ("togglable markers showing the location of POIs"), and the moons' own ground ([03](03-the-3d-game.md), "Play in 3D's map").
- **A server list in a development build's pause menu** (2026-12-11): on the web, not in the Rust game.
- **Marks over a map or a view are icons, their names in a legend** (the owner, 2026-12-13: "Prefer symbols/icons with a menu for legends instead, text like this is too much"); a level's name
  shows under the current one's icon alone, and these icons have no background.
- **A map never shows a ground arriving** ("so it doesn't just pop in view after a while"): made ahead, unseen.
- The 2D game's star map still cuts the orbits at a planet's halo (web/src/lib/glMap.ts writes each world's depth over its whole square); mended in Play in 3D only.

## The missions

- **What they would be part of**, since 2027-01-01: [a proper Stargate RPG](../STARGATE_RPG.md).
- **Whether there will be missions, and which first**: 126 ideas and fifteen rules for writing one are ready ([SCENARIOS](../SCENARIOS.md), [STORY_STUDY](../STORY_STUDY.md)); none was ever chosen. The session's own
  five: Somewhere cold, The same ten minutes, The castle in the storm, The stolen weather, The second sunrise.
- **What to build first for any of them** ([scenarios/01](../scenarios/01-the-patterns.md), "What is worth building first"): a mission's frame (the group, its steps, a clock, how it ends, kept by the
  server), then a gate or DHD that can fail and be mended. The soonest to make: a relay race through several gates.
- **To read more of the show**: the 146 other SG-1 episodes were read in extracts only, Atlantis, Universe and the films not at all. The way:
  [story-study/04](../story-study/04-the-side-stories-measured.md).

## The land

- **Findings not used yet, and figures of ours less sure than they look**: [terrain/15](../terrain/15-found-not-used.md).
- **What the rules ask and the game has not**: [terrain/14](../terrain/14-code-status.md), "Not started", and [03](03-the-3d-game.md), "The terrain rules not yet carried out". The owner asked first for what is seen on
  foot (2026-12-10: "human perspective views and visuals now, the end result of why we built this whole thing").
- In no plan until now: a salt marsh's zones by their height in the tide, a forest's edge built up through its shrubs (terrain/5.4's rules).

## Asked of the owner, never answered

| The question | What was done meanwhile |
|---|---|
| Is the climb from the ground to the planet smooth enough? | Left as made, on the web |
| The star map's and the galaxy map's own Close buttons: back, or gone? | Gone: Esc and the corner's hint shut them |
| Which button of a controller shuts the map? | View (Back); B stays for crouching |
| The walk's key: Left Alt with Shift held changes the keyboard's language on a Windows with several. Another key? | Left Alt |
| One stops 1.1 m out of the arrival gate, so in third person the camera is held close by the horizon. A step farther? | 1.1 m |
| The character's ankles, feet and slimmer figures: good? | Left as made |
| Where a gate stands: places people could live in count 4 times, land near water twice. Right? | As proposed ([terrain/0-1](../terrain/0-1-gate-and-inputs.md)) |
| The planet map's size | "let's decide later, but keep note of the options" (terrain/10-13, decision 9) |
| A page showing many worlds side by side, to judge the rules on hundreds of seeds (in the Ascended Editor now, not the hub) | Not made |
| A test that fails when a doc is missing from KNOWLEDGE: every docs/**/*.md reached from it by the indexes it links, every link finding its file and heading | None |
| Two of the owner's rules of art in LOOK_RULES: the sun must always read as a light, brighter than the sky round it; life only on worlds whose air and climate allow it | Written here only |
