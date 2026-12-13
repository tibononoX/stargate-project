# Render tricks, section 11: the ground in relief near

A part of [RENDER_TRICKS.md](../RENDER_TRICKS.md), its index. What was done: docs/land-up-close-plan/16-the-ground-in-relief.md (the owner, 2026-12-13:
"parallax/displacement mapping for the close ground in general").

## 11.1 Displacement: the mesh itself moved

What it is: the ground's points raised by a height field, so its shapes have real silhouettes, cast real shadows and stand in front of what lies behind them.
Games tessellate the ground near the camera (hull and domain shaders, or a mesh made finer near the eye: CDLOD, Strugar 2009) and move each point by a
height texture.

What it costs: points. To show a stone a hand wide, points some 5 cm apart: tens of thousands of triangles a square metre would be too many, so only the
nearest metres. And whatever stands on the ground (feet, grass, rocks) must stand on the moved ground: the processor must know the same heights.

Its limit with WebGL2: no tessellation shaders; finer pieces must be made and kept like any other (our quadtree's, glTerrain.ts).

Where we stand: tried and taken out (the owner, 2026-12-13: "pure displacement should be avoided as it tanks framerate"). The terrain drew five depths finer
than its 2.4 m pieces (to 7.5 cm) round the gate, their heights the finest triangles plus the berms, the same on the card and the processor. Nor for the
textures' stones: what a pixel's ground is made of (grass, scree, sand...) is chosen
in the land's pixel shader alone, partly by how far off it is; copying that choice into the height maker would cost compile time at every world's load and
still not match pixel for pixel.

## 11.2 Parallax: the texture read where the view meets its relief

What it is: the surface stays flat; each pixel follows the view under it through the texture's height field, in a few steps, and reads the texture where
the view first meets the relief (parallax occlusion mapping: Brawley and Tatarchuk, 2004; Tatarchuk, "Dynamic parallax occlusion mapping with approximate
soft shadows", 2006). Stones and ripples then stand out and hide what lies behind them as one moves. No silhouette: the ground's edge stays flat.

What it costs: a texture read per step and material. Ours: the land's two strongest materials at their middle size (its stones some 30 cm), 14 steps
(6 looking straight down), then 6 towards the sun for its own shadows (the sun followed back up through the relief), within a setting's reach (detail.ts
parallax: none in Low, 6, 10 and 15 m). What stands up from the ground (the gate's berm, the rocks' lips) in the same march, which starts as high as
they reach: parallax can rise over the surface where the view starts over it.

Its limits: at a grazing view the steps go far sideways (ours: no farther than 50 cm, the relief flattened there); on steep ground it reads the texture's
plane, not the slope's; the hexagons the textures are laid in (groundPaint.ts) must be read the same way as for the colour, or the depth and the stones
disagree (groundHeight mirrors groundRead).
