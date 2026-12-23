# Render tricks, section 15: light in true amounts, toned once at the end

A part of [RENDER_TRICKS.md](../RENDER_TRICKS.md), its index. Written for the Rust game's new light (2026-12-23, the owner: "The new light";
[rust-plan 15](../rust-plan/15-the-new-light.md)): how engines and papers meter the light, bring it to a screen, mix things in it, smooth it over frames
and keep it free of bands. For the Rust game alone: wgpu 31 on Direct3D 12 and Vulkan, one sample a pixel smoothed over 16 frames, a frame of 10 ms on
the card at 2560 × 1440 on an RTX 4060 Ti, a painterly look. Section 16 has the one light for every material, the lamps and the shade in the air.

**Read**: I read the text itself (a PDF's text, or the code). **Told**: a page-reading helper read the page and reported it; its figures are as it gave
them. **Not read**: the page could not be opened; what is said of it is from other pages, or is left out. **Our sum**: worked out here on the game's own
curve (`world/rules/made/globe.wgsl` `asSeen`, by day), by a small throwaway script, not kept: its figures are below. A guess says so.

## 15.1 The eye: how much light is let in

| Way | What it is | Its limit | Source |
|---|---|---|---|
| The mean of the picture's logarithm | One number from the frame just drawn, brought to a middle grey (18 %); the key itself falling with the light, 1.03 − 2 / (log10(L + 1) + 2), so that a night stays dark | Fooled by what is in view: a dark wood brightens, snow goes grey | Narkowicz 2016 (told) |
| A histogram of the picture | 64 bins over 16 stops; the darkest 50 to 80 % and the brightest 2 to 20 % left out (Unreal: 70 to 80 and 80 to 95), the mean of the rest | The same, less; one frame late; a pass and a read | Narkowicz 2016, Unreal's manual (told) |
| A camera's exposure value | EV100 = log2(L × 100 / 12.5); white at 9.6 × the mean (so the exposure is 1 / (1.2 × 2^EV100): our sum) | A convention, not an eye | Opsenica, after Lagarde and de Rousiers 2014 (told) |
| **The light itself, metered** | What falls on the scene and what the sky gives, known before anything is drawn | Has to be told of every source: a lamp in a cave, a lit room | Narkowicz's own advice, after Hoffman 2013: adapt to the light that falls, not to the pixels (told); **ours** |

- **Ours is the fourth, and stays** (`world/src/sky/eye.rs`): worked out on the processor from the sun, the sky, the ground and the land in view, by day
  (0.2 / light)^0.9, below 10^1.9 cd/m² by thresholds of cones and rods; 0.3 s to close, 0.9 s to open. No pass, no frame of lag, no flicker when a bright
  thing enters the view, the same for every player. What it needs with the new light: to be told of the lamps near (section 16.2).
- **The exposure is applied before the picture is written** (ours: in the light's own numbers; Unreal calls it pre-exposure and gives its reason: a float
  picture of few bits does not overflow). A 16-bit float tops at 65,504 (Opsenica, told): a sun's disc exposed, some 690,000 (section 12), does not fit.
  **Whatever is written is held under a ceiling**, and never infinite: one infinite pixel turns every later average into no number at all.
- **A picture kept from the frame before was written at that frame's exposure**: it is multiplied by this frame's exposure over the last one's before it
  is used (DLSS asks for that very number, 15.4). Left out, the kept picture lags when the eye opens: ghosts and bands, in NVIDIA's words.
- A real eye: to light in some 5 minutes, to the dark in 20 to 30 (Narkowicz, told). Games take seconds; ours are a choice already made.

## 15.2 The curve at the end

What each does, above all to a strong colour as it gets brighter (the painterly look lives there: a sunlit leaf must stay green).

| Curve | What it is | Bright strong colours | Cost, terms | |
|---|---|---|---|---|
| **Ours** (`asSeen`) | 1 − e^−x, no toe, no added contrast; mixed 25 to 85 % with the same curve taken on the brightest of the three and the others scaled with it, which keeps the hue; a night's blue-grey first (rods under 3.16 cd/m²) | **Kept longest of all** (below) | an exponential and four roots a pixel | read |
| Reinhard | x / (1 + x) on each colour | Wash out early, and white is never reached (our sum) | least | Taylor (told) |
| Hable (Uncharted 2) | A film's toe and shoulder; A 0.15, B 0.50, C 0.10, D 0.20, E 0.02, F 0.30, white 11.2 | A film's look: hue and saturation shift as film's do, on purpose (Hoffman, in Taylor) | small | Taylor (told) |
| ACES, Narkowicz's fit | x (2.51x + 0.03) / (x (2.43x + 0.59) + 0.14), the exposure × 0.6 | Its author: a fit of the brightness alone, which over-saturates brights (fitted again in 2017 to do so less); strong contrast | least | told |
| ACES, Hill's fit | The same between two matrices, which bring bright colours to white | Wash to white: bright greens, blues and a canary yellow cannot be reached (Khronos's page on it) | two matrices; MIT | told |
| AgX (Sobotka; Blender since 4.0; three.js) | Into a wider set of colours, drawn inward, a logarithm over 16.5 stops, an S curve, back out | Washed as ACES's are (Khronos's page); less saturated by design, a look meant to be added after (forums, in search results only) | a 6th-degree polynomial; three.js is MIT | code told; Blender's own pages not read |
| Khronos PBR Neutral | Nothing changed from 0.08 to 0.8 (but 0.04 taken off), then the brightest squeezed to 1 and the colour drawn 15 % of the way to white | Hue kept exactly; made so that a product's colour is its catalogue's | least; Apache 2.0 | told, the page and its code |
| Tony McMapface (Stachowiak) | A table of 48³ made offline, read with x / (x + 1) | "Boring" on purpose: no contrast, no saturation added, hue kept but for the eye's own shift | a table read; 0.4 MB; MIT or Apache | told |
| Gran Turismo, 2017 (Uchimura) | A toe, a straight middle, a shoulder, each a number | A curve on each colour apart | small | **not read** |
| Gran Turismo 7, 2025 | The same curve on the brightness alone in ICtCp, the colour scaled with it, 60 % of that with 40 % of the curve on each colour; one set of numbers for a plain screen and an HDR one (paper white 250 cd/m²) | Kept, let go only between 0.98 and 1.16 of the brightness aimed at | several matrices and powers; MIT | code told; the talk's slides not read |

**Our sum: no published curve is ours under another name.** Greys from 6 stops under the metered mean to 6 over, as the screen's numbers of 255:

| Stops | −6 | −4 | −2 | −1 | 0 | +1 | +2 | +3 | +4 | +6 |
|---|---|---|---|---|---|---|---|---|---|---|
| **Ours** | 10 | 29 | 62 | 87 | 118 | 155 | 196 | 231 | 250 | 255 |
| Reinhard | 10 | 29 | 62 | 85 | 113 | 146 | 178 | 206 | 226 | 247 |
| ACES (Narkowicz) | 3 | 16 | 59 | 99 | 149 | 194 | 225 | 242 | 250 | 255 |
| ACES (Hill) | 0 | 5 | 31 | 58 | 98 | 149 | 195 | 225 | 241 | 253 |
| AgX | 2 | 23 | 70 | 100 | 133 | 165 | 194 | 217 | 235 | 252 |
| PBR Neutral | 0 | 3 | 34 | 69 | 111 | 162 | 226 | 249 | 253 | 254 |

With each curve's exposure set to come nearest ours, the worst grey still differs by 19 (AgX) to 36 (PBR Neutral) of 255, the mean by 8 to 15: all but
Reinhard darken the deep shade (a toe ours has not); ACES and PBR Neutral add contrast, AgX and Reinhard flatten the brights. And how much colour is left (1 − least / most of the three, on the screen)
in a leaf green, a sky blue and a red sand, at the mean and 2 and 4 stops over:

| | Leaf green | Sky blue | Red sand |
|---|---|---|---|
| **Ours** | 0.85, 0.83, **0.76** | 0.85, 0.82, **0.50** | 0.83, 0.81, **0.64** |
| Reinhard | 0.82, 0.74, 0.53 | 0.79, 0.65, 0.38 | 0.79, 0.67, 0.42 |
| ACES (Narkowicz) | 0.92, 0.73, 0.30 | 0.86, 0.50, 0.15 | 0.88, 0.58, 0.19 |
| ACES (Hill) | 0.92, 0.75, 0.31 | 0.92, 0.58, 0.18 | 0.90, 0.71, 0.28 |
| AgX | 0.75, 0.56, 0.32 | 0.73, 0.50, 0.24 | 0.73, 0.54, 0.30 |
| PBR Neutral | 0.96, 0.87, 0.59 | 0.92, 0.74, 0.39 | 0.93, 0.79, 0.47 |

**What we take: the game's own curve stays the curve at the end.** It is why a sunlit crown stays green and a noon sand red where a film's curve would
bleach them; ACES and AgX would be the largest change of look this work could make, PBR Neutral the nearest in colour but far harder in contrast. A curve
is one function in one pass: another can be tried in an afternoon and shown beside ours, never taken unasked.

**Others, looked up the same day** (the owner: "What are some realistic tone mappings? Surely there's more than the ones you listed"):

| | What it is | For us | |
|---|---|---|---|
| ACES 2 | Its output made anew: less contrast in the middle, brights that roll off more gently, colours that keep their hue as they brighten (ACES 1 turns reds to orange, blues to magenta); flatter out of the box | A better film look than the ACES of the table above; heavier, its cost not found | told; the hue from search results |
| OpenDRT (Jed Smith) | A film maker's transform, for Resolve and Nuke | GPL 3.0: its code cannot simply be taken into the game | told |
| Lottes (AMD), Uchimura's of 2017 | A film's curve each, with numbers to set | One more curve of the same family | in search results only |
| **Local tone mapping** (Durand and Dorsey; Mertens; Wronski 2022; *God of War*, *Ghost of Tsushima*) | Not another curve: **each part of the picture gets its own exposure**, as the eye does, so a dark cabin and the bright land outside are both seen; the curve comes after | The one thing here that no curve can do. Its faults: halos round dark shapes, a flat "HDR photo" look when pushed. Wronski guesses under 1 ms on the consoles before, not measured; ours has about 1 ms left | Wronski told; the rest through him or search results |

Gran Turismo 7's talk is titled "Physically Based Tone Mapping"; its slides are too large for the page reader and are still not read. **"Realistic" has no single
owner**: a film's curve is true to film, AgX to a camera, ours to how colours keep their hue to the eye. The owner compared six of them on the game's own
pictures (a throwaway page, not kept), with contrast, colour and warmth set after the curve, as a LUT (a table of colours) does.

## 15.3 Mixing in light, and what moves when a mix leaves the screen's numbers

A thing laid over another in the screen's numbers (after the curve) and the same laid in light (before it) do not give the same picture. Our sums, greys:

| Today, in the screen's numbers | The same in light | What moves |
|---|---|---|
| A glare or an aurora laid by "screen", 1 − (1 − a)(1 − b) | Added. Under 1 − e^−x the two are **the same sum exactly**: screen(T(a), T(b)) = T(a + b). What differs is that today's is done on the numbers after the screen's own encoding (the roots) | Today's screen is worth **1.9 to 3.5 times** the glare's own light (a sky of 0.2 with a glare of 0.05 to 0.3: 152 and 193 of 255, where the sum in light gives 130 and 168). The true amount is weaker |
| Half one, half the other: a fade between two airs, a pane of glass, an edge's pixel | The lights mixed, then toned | Brighter where the two differ: 0.6 beside 0.05 gives 144 for 121; 2 beside 0.05, 210 for 151. A dark thing thinner than a pixel before a bright sky loses weight |
| A glow added after the curve (a chevron's on its stone) | Its light added before | 0.4 of the screen added to a stone of 0.1 reads 189; no one light gives that at every exposure: its amount has to be chosen (15.5) |

So the curve can stay and the picture still move, and it moves only there: **in what is mixed, never in what is plainly lit**. Each such place is a step
of its own in the plan, shown to the owner before and after.

## 15.4 Smoothing over frames, in light

- **Where** (Karis 2014, read, the slides' text): averaging light is the right sum, but one very bright sample then outweighs all the others and edges
  alias; averaging after the curve hides that, and then every effect after it (bloom above all) flickers. His order: the lit scene and what is seen
  through, **then the smoothing, then bloom and the rest**, the curve last. His sum: each sample weighted by 1 / (1 + its brightness), the box of
  neighbours taken in YCoCg and the old colour clipped to it, not clamped; what is seen through fits badly (one history, one motion).
- **Lottes 2016** (told): the weight on the largest of the three colours, c / (1 + max) and back by c / (1 − max): no hue skew on an edge between two
  colours, some ten simple operations a sample.
- **Our sum, an edge's pixel half one light and half another**, of 255: today's (the screen's numbers averaged) / plain light / weighted 1 / (1 + max) /
  through 1 − e^−x and back:

  | | Today | Plain light | Weighted | Through the curve |
  |---|---|---|---|---|
  | 0.6 beside 0.05 | 121 | 144 | 133 | 137 |
  | 2 beside 0.05 | 151 | 210 | 175 | 180 |
  | 8 beside 0.2 | 186 | 253 | 214 | 202 |
  | 1000 beside 0.2 (a glint, a lamp) | 187 | 255 | 225 | 202 |

  **Only today's own numbers give today's edges** (each sample through the curve *and* the screen's encoding, averaged, brought back). Twigs before a
  bright sky are where it shows: plain light thins them most. The weight is the cheapest that tames a glint; whether today's own numbers can be afforded
  on nine samples a pixel is to be measured (today's pass: 0.17 ms).
- **What DLSS needs** (NVIDIA's guide, revision 310.6.0 of 31 March 2026, read): it is called **before the curve**, as near the start of the effects as
  can be, on light, told so by a flag; given the picture, the depth, the motion (two 16-bit floats), the jitter (16 phases at least, Halton's) and
  **the exposure's own number each frame it is applied before** (else: ghosts, bands, a lag as the eye opens). The mask that told it
  to trust the new frame more is not to be used with its newest models. Alone, quarter of the pixels in, 2560 × 1440 out: an RTX 3070 0.68 ms with its older models (E, F), 1.53 ms with J and K, 3.03 with
  M, 4.01 with L; an RTX 3060 0.98, 2.39, 5.05, 6.53; an RTX 4070 Ti 0.45, 0.91, 1.18, 1.46. No row for a 4060 Ti: between the first two is a guess. Memory
  at that size: 95, 144, 204 and 201 MB. With wgpu it exists for Vulkan only (`dlss_wgpu`, its version 7 for wgpu 31; the library is NVIDIA's to give,
  not the crate's; told). A smoothing done in light, before the effects, with the exposure's number at hand, is all it asks of us.

## 15.5 Bloom, and the glare of the eye

- **What the big games do** (Jimenez, Call of Duty: Advanced Warfare, 2014, through Christensen's article of 2022, told, and Froyok's of 2021, told in
  half): **no threshold**: every pixel gives, the bright ones simply give more. The picture halved five or six times with 13 samples (the first
  halving weighted by 1 / (1 + brightness), against a single bright pixel flashing), brought back up with a tent of 9, each size added to the next; laid
  over the scene by a mix, some 4 % (3 to 15), never added. In 11-bit floats. Unreal's own adds a blurred picture of each size and is not a true amount.
- **Cost, published**: Froyok's, 0.72 ms against Unreal's 0.79 at 1920 × 1080 on a Radeon RX 5600 XT (told in summary, flares included). At 2560 × 1440 on
  the owner's card it has to be measured; the first halving is most of it, and beginning from a quarter of the size costs a quarter.
- **Ours today**: the sun's glare is a sum of the eye's own, 10/θ³ + 0.6/θ² of its light (section 12), added by every program; no bloom in the Rust game
  (the DHD's and the horizon's were told "not yet"). A bloom without a threshold **is** that glare for every source at once: a chevron, a lamp, lava, a
  glint on water, the horizon. Its share of the light and its width are then the eye's, one number each, not a taste for each thing.
- **A thing that glows needs a true amount of light**, since nothing is added after the curve any more: its luminance in cd/m², as the lamps already have
  (`sim/src/gate_light.rs`: the horizon 300 cd/m², a chevron 1.5 cd, after the owner's dimming of 2026-12-20). The same number then lights the ground,
  draws the thing and feeds the bloom: bright to an eye open in the dark, faint at noon, with no rule for the night.

## 15.6 Bands, and the float pictures

- **Gjøl, "Banding in Games"** (2016, read: the first third whole, the rest searched): add noise wherever numbers lose bits, to each of the three colours
  apart, moving from frame to frame; the noise **triangular, one step each way** (even noise leaves bands of noisier and calmer strips); **in the
  screen's own encoding, after the curve**; it needs a picture of many bits before it, which light in floats is. Blue noise shows least.
- **Ours today**: even noise of half a step each way, added by each program to an 8-bit picture, which is then smoothed and laid over again: the bands of
  soft skies come from there ([the weather waits for this](../rust-weather-plan/13-questions.md)). With one curve at the end: one noise, triangular, there.
- **Which float picture** (wgpu 31's own source, read; our sum for the step): 16-bit floats, 8 bytes a pixel, drawn into, blended and read smoothly on
  every card; one bit of them is 0.06 of a screen's step through our curve. The packed 11, 11 and 10 bits, 4 bytes a pixel, can be drawn into only where
  the card offers it (`RG11B10UFLOAT_RENDERABLE`), has no fourth number, and one bit is 0.9 of a screen's step, 1.8 in the blue: bands of its own.
  **16-bit floats for the scene**; the packed one at most for the bloom's small pictures, blurred as they are.

## 15.7 HDR screens: only so as not to shut the door

- **wgpu 31** (its source, read): a window's picture is given a colour space (`SurfaceColorSpace`): scRGB on 16-bit floats (Direct3D 12, Vulkan, Metal),
  HDR10 on 10 bits (Direct3D 12 on `Rgb10a2Unorm`; no mastering data is set), and `Surface::display_hdr_info` tells the screen's own.
- **Windows** (Microsoft's guide, updated 2026-12-07, told): in scRGB 1.0 is white at 80 nits; a plain picture is shown at the user's own white, some 200
  nits on a desk screen (read `SdrWhiteLevelInNits`, multiply by it over 80); on a plain screen all outside 0 to 1 is cut.
- **What to leave ready, at no cost**: the curve and the screen's encoding are two functions; only the last pass knows the screen; the scene stays in
  floats up to it; menus and the HUD are laid after it, at the screen's white. Gran Turismo 7's curve is the model of one that serves both kinds of
  screen from one set of numbers (its peak is a number). Frostbite's talk on it (Fry, GDC 2017) was not read: its page is gone.

## Sources

- Academy, [About ACES 2](https://docs.acescentral.com/background/about-aces-2/); Smith, [OpenDRT](https://github.com/jedypod/open-display-transform);
  Wronski, [Exposure fusion: local tone mapping for real-time rendering](https://bartwronski.com/2022/02/28/exposure-fusion-local-tonemapping-for-real-time-rendering/) (2022)
- Narkowicz, [ACES filmic tone mapping curve](https://knarkowicz.wordpress.com/2016/01/06/aces-filmic-tone-mapping-curve/) and
  [Automatic exposure](https://knarkowicz.wordpress.com/2016/01/09/automatic-exposure/) (2016); Hill's fit, [BakingLab](https://github.com/TheRealMJP/BakingLab/blob/master/BakingLab/ACES.hlsl)
- Taylor, [Tone mapping](https://64.github.io/tonemapping/); Opsenica, [Exposure](https://bruop.github.io/exposure/)
- Khronos, [PBR Neutral](https://github.com/KhronosGroup/ToneMapping/blob/main/PBR_Neutral/README.md), and [its page of comparisons](https://modelviewer.dev/examples/tone-mapping)
- three.js, [its tone curves](https://raw.githubusercontent.com/mrdoob/three.js/dev/src/renderers/shaders/ShaderChunk/tonemapping_pars_fragment.glsl.js) (AgX, Neutral, ACES)
- Stachowiak, [Tony McMapface](https://github.com/h3r2tic/tony-mc-mapface); Polyphony Digital, [Gran Turismo 7's curve](https://blog.selfshadow.com/publications/s2025-shading-course/pdi/supplemental/gt7_tone_mapping.cpp) (SIGGRAPH 2025)
- Karis, [High quality temporal supersampling](https://de45xmedrsdbp.cloudfront.net/Resources/files/TemporalAA_small-59732822.pdf) (SIGGRAPH 2014);
  Lottes, [Optimized reversible tonemapper for resolve](https://gpuopen.com/learn/optimized-reversible-tonemapper-for-resolve/) (2016)
- NVIDIA, [DLSS programming guide](https://github.com/NVIDIA/DLSS/blob/main/doc/DLSS_Programming_Guide_Release.pdf); [dlss_wgpu](https://github.com/bevyengine/dlss_wgpu)
- Christensen, [Physically based bloom](https://learnopengl.com/Guest-Articles/2022/Phys.-Based-Bloom); Froyok, [A custom bloom for Unreal](https://www.froyok.fr/blog/2021-12-ue4-custom-bloom/)
- Gjøl, [Banding in games: a noisy rant](https://loopit.dk/banding_in_games.pdf) (revision 5)
- Unreal's manual, [Auto exposure](https://dev.epicgames.com/documentation/en-us/unreal-engine/auto-exposure-in-unreal-engine);
  Microsoft, [DirectX with Advanced Color](https://learn.microsoft.com/en-us/windows/win32/direct3darticles/high-dynamic-range); wgpu, [HDR surfaces](https://github.com/gfx-rs/wgpu/issues/2920)
