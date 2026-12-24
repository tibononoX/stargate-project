# Render tricks, section 21: where things meet the ground

A part of [RENDER_TRICKS.md](../RENDER_TRICKS.md), its index. For the Rust game, researched 2026-12-23 for [the ground's plan, part 8](../rust-plan/20-the-ground/08-what-stands-and-what-crosses.md)
(the owner: "how the ground affects the objects on it too ... what are good technics to make it visually good"). The ground's own pictures are
[section 19](11-the-grounds-textures.md); wet, frost and prints in the ground are [section 20](12-the-ground-wet-and-moving.md).

**How each was read**: [R] the page read through the web-fetch agent; [F] the page failed or came back empty, and was not tried elsewhere; [M] from memory,
unchecked. **"Ours"** is what the game does today, read in its shaders that day. Costs of ours are guesses: none was timed.

## 21.1 The problem

A thing set on the ground shows a hard line where its faces cut the ground's, in another colour and another grain: it looks put there a minute ago. Real
things carry their ground up their foot, and the ground gathers against them. Every trick below hides that line or tells that story; they differ in what they
need kept and in whether they hold from a boot's distance to a kilometre.

## 21.2 The tricks

| Trick | What it does | Needs | Cost | Near to far |
|---|---|---|---|---|
| **A layer by height over the ground** | The ground's colour laid on the thing, whole at its base, thinning upward with a ragged edge at several sizes, a few flecks higher | The height of the ground under the thing | A few noises a pixel of the thing's foot | Holds: the band shrinks to nothing; its mean goes into the thing's far colour |
| **By facing** | What settles (dust, snow) on what faces the sky; what is thrown (splash, blown sand, rime) on the side it comes from | The surface's own tilt, and a direction | A product: free | Holds |
| **By hollows** | Dirt stays where nothing reaches it: grooves, corners, glyphs. How open each point is to the sky, worked out once and kept with the model's corners | A number a corner, made with the model | None in a frame | Holds, at the model's levels that keep the number |
| **By edges** | Wear, and what is knocked off: edges cleaner and paler than faces | A number a corner | None | Holds |
| **The ground read under the thing** | The thing's foot takes the very colour the ground has under that point, from the ground's kept picture: its kinds, its patches, its wet | A kept picture of the ground's colour | One read a pixel of the foot | Holds while the picture reaches; past it, the ground's mean there |
| **The ground's grain laid on the thing** | The ground's own texture read on three planes, mixed by the surface's tilt, so mud on stone has mud's grain | The ground's layers | Six reads for colour and bumps [R, GPU Gems 3, ch. 1, from the tool's summary] | Near only: faded out by distance |
| **A softened meeting** | The thing's lowest pixels faded or dithered into the ground behind, or its depth pushed back, so no ruled line shows | The depth of what is behind | A read of the depth picture, or a dither | Near; far the line is under a pixel |
| **Darker where they touch** | The ground under and the thing just above made darker: the light that cannot get in | The distance to the other | A few sums | Near; far it is the mean |
| **The ground raised round it** | A low ragged lip of ground against the foot, seen in depth by the ground's parallax | The thing's place told to the ground | In the ground's own relief | Near: within the parallax's reach |
| **Projected marks** (decals) | A box that lays a picture on whatever is inside it: a scorch, a stain, a tyre's track. Changes colour, tilt, roughness; not height | A list of boxes, sorted into the screen's squares, or the depth picture | By how much of the screen they cover, then by how many; one engine allows 512 such things in view, another 8 a mesh on its cheaper path [R, Godot's documentation] | Faded out by distance and by facing, then left out |
| **A picture of marks round the player** | A small height picture that follows the player; feet and wheels are stamped into it; the ground's relief reads it as a dent | The picture and its stamping | One read near; some 1 MB | Near only: prints are under a pixel past some 50 m |
| **A volume of distances to the thing** | Kept beside a model: how far any point is from its surface. Read for soft shade and for mixing at the meeting | Made beforehand, up to 256 points a side in one engine [R, Unreal's documentation] | Memory a model; reads of a volume | Holds, but dear |

## 21.3 Which suit us

**Ours already** (`foot.wgsl` since 2026-12-24, trunks and plants too then; before, `footed_gate` and `aged`; `made/bulges.wgsl`), for the gate, the DHD and the rocks: the layer
by height, ragged at three sizes with flecks higher, darker where thickest and where it meets the ground; dust on what faces up; grime, moss and lichen by
hollows kept with the model; the ground raised round the foot. **Trunks, plants, the jumper and the walker have none of it.**

What is worth taking, in this order:

1. **The ground read under the thing.** Our rings are that kept picture, and they are there already: a thing's lowest half metre reads the ring's colour
   under it in place of one colour for the whole thing (the gate's) or a kind guessed from the cover (a rock's). One read, on few pixels. It is what makes the
   foot follow the ground's own patches, and its wet and its snow when those are laid on. Unreal mixes meshes into its land the same way, from its kept
   picture of the land [M: its page came back empty].
2. **One rule for every thing**: the same layer, by height, facing, hollows and side, told what the thing is made of. The masks are free where a model keeps
   them; a trunk has none and needs only its height over its foot.
3. **A side.** Facing alone gives "up"; a direction more gives the wind's side and the shaded side. Free.
4. **The ground's grain on the foot**, near alone, where the layer is thick: it is the look rule's "its colour and grain".
5. **A picture of marks round the player**, the day prints are built: it suits a ground whose relief is by parallax, since a print is a dent in the height the
   view already follows. Not deeper than the relief reaches: a trench in knee-deep snow would need the mesh moved, which the owner ruled out.

Not for us now: **projected marks** in number (the land's pass has no time for a list of boxes a pixel; a rare large mark, a landing's scorch, could be one
later); **volumes of distances** (a thing knows its height over its own foot, and the ground knows the things near it: nothing more is needed).

## 21.4 Without a line or a pop

- **Every layer has a mean, and the far drawing uses it.** A tree's pictures from all sides and its dot take their foot's share of ground colour, and of
  snow, as the near tree does: or a wood changes colour at the distance where trees become pictures.
- **Layers come and go by amounts**, never by a switch: splash by the rain that fell, dust by the dry days, each eased over minutes at the fastest.
- **Ragged at several sizes, straight at none**: an edge at one size reads as a painted line; noise alone at one size reads as a stain.
- **No bands**: a damp line or a tide mark is one broken line at one height, never contours one above the other.

## Sources

- Godot's documentation, "Using decals"; Unreal Engine's documentation, "Mesh distance fields"; GPU Gems 3, chapter 1 (its part on texturing without
  coordinates, from the tool's summary); Wikipedia's "Ambient occlusion". Read on 2026-12-23.
- Unreal's pages on mixing meshes with the land through its kept picture and on colours kept at corners came back empty; Unity's page on decals was an index
  alone. No copy was looked for.
