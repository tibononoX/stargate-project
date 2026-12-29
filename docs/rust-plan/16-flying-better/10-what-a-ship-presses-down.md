# 16, part 10: what a ship presses down

Part of [16. Flying better](../16-flying-better.md). **Asked by the owner on 2026-12-29**: "make sure that grass and vegetation flattens when ships land on it, taking the print of the bottle [bottom] of it. No grass should clip inside the ships (happens on the jumper when grass is long enough)". Begun the same day.

## What there was

- The Tel'tak alone pressed the near grass, by a box written in the shader (5.8 m by 15), with the gate's chart alone; the jumper pressed none. Tall grass came up through its floor.
- The grass farther off, the herbs, the bushes and their shadows knew of no ship.
- The ground itself keeps a mark where a ship lay ([26, T8](../26-tracks.md)), by its place on the planet, and lets it fade; but the Tel'tak left the jumper's.

## How it goes

**A ship's sole**: a small picture of each ship seen from under it, measured on its own model as that is made: how high its underside is over the ground at each place, how far that place is from its outline and which way is out; once with its way in shut, once with it open (the ramp lies on the grass too). A ship added later has its own with nothing written for it (`sim/src/craft/sole.rs`).

**What presses** (`desk/src/pressing.rs`, `draw/src/pressed.rs`), told each frame, sixteen at the most, the nearest: the ships that stand or hover low, where they are and as they lean; and the marks they left there, by how much is left of each.

**What grows gives way** (`draw/shaders/pressed.wgsl`), the same rule for all of it:

- nothing stands higher than the underside over it, so that nothing is ever in a room; as a ship comes down, the grass bends more and more;
- what is bent lies down at its own length, outwards near the outline, its own way farther in;
- what grows beside a ship does not lean in through its side;
- once the ship has gone, its print stays flat, then stands again as the ground's mark fades (some 18 hours of the world's time to a third: 18 minutes of ours).

**The ground's mark by each ship**: where it bears on the ground is told in its own file (`Spec::marks`): the jumper's belly; the Tel'tak's belly, its nose and its two skids (measured: it lies on all of them).

## The steps

Steps 1 to 4: **built, their tests passed**, 2026-12-29.

1. The sole, from the model; its tests.
2. The near grass and the far cards.
3. The herbs, the bushes, what lies among them, with their shadows and their pictures from afar.
4. The ground's mark, each ship's own.
5. Looked at in an open copy: **done for the jumper**, 2026-12-29, from inside and out and after it left; not yet the Tel'tak in tall grass, nor the ramp's print.

Not in it: trees, which a ship does not lie on; stones; the wind of its engines on the grass.

**A ship parked by its gate stands on the ground** (the owner, 2026-12-29: "the jumper spawns a bit too high and not on ground by default"): it was put level on the highest ground under its hull, and hung over the rest. Let down there on its feet instead, as one that has landed, whatever ship (`sim/src/craft.rs` `Body::by_gate`): **built and looked at**, both ships, on worlds 3000 and 27, 2026-12-29.
