# The jumper's HUD, research 2: what makes a HUD readable

Part of [14-hud.md](../14-hud.md). Gathered 2026-12-21, for the brainstorm on the jumper's new HUD (first person, a small ship, wgpu, day and night, planet to space).
Sources: human factors research (NASA Ames, Illinois, Southampton), aviation standards and guides (FAA, SAE as quoted by others, MIL-STD, NUREG),
game practice (Xbox accessibility guidelines, flight sims, Star Citizen). Each point has its URL. Where a figure could not be checked in the source itself, it says so.
"Our reading" marks what is our own deduction for the game, not a finding.

Units: 1 mrad = 3.44 arc-minutes. 60 arc-minutes = 1°. On a 27" 1080p monitor seen from 70 cm, one pixel is about 1.5 arc-minutes (our arithmetic).

---

## 1. Depth and focus

**Why real HUDs are collimated.** The HUD's optics send out parallel rays, so its picture sits at optical infinity: the pilot need not refocus between the symbols and the
world, and a symbol drawn over a runway stays on it when the head moves inside the eye box.
- Collimation, "focal point perceived at infinity", and why it matters on landing: https://en.wikipedia.org/wiki/Head-up_display
- Without well corrected optics "conformal symbology will not properly overlay the outside world" and will not stay fixed on it as the head moves; parallax between the two
  eyes is held to 1.0 mrad (dipvergence) and 2.5 mrad (divergence), symbol accuracy to 3 to 7 mrad (Avionics Handbook, ch. 4, Rockwell Collins):
  http://helitavia.com/avionics/TheAvionicsHandbook_Cap_4.pdf
- Optical infinity starts roughly 6 m away for the eye: https://learn.microsoft.com/en-us/windows/mixed-reality/design/comfort

**What refocusing costs.** The eye's focus (accommodation) starts to change some 300 ms after the target changes, then takes more time to settle.
- Heron, Charman and Schor: near-to-far latency about 301 ± 126 ms, far-to-near 317 ± 142 ms: https://pmc.ncbi.nlm.nih.gov/articles/PMC2367152
- Other work: 300 to 700 ms latency depending on conditions: https://researchrepository.ucd.ie/rest/bitstreams/43651/retrieve
- So "about half a second" to look from a near panel to the far world and see it sharp is a fair round figure, but the 0.5 s itself was not found stated as such.
- A whole head-down glance (look away, focus, read, look back, refocus at infinity) is put at about 2 s of "dead time" in a HUD patent's rationale (an estimate,
  not a measurement), from one of the HUD patents the search returned (e.g. https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/4729634 ;
  which patent exactly was not confirmed)
- In Ververs and Wickens' simulator, the HUD made detecting symbol changes 0.71 s faster and traffic 0.66 s faster than head down (HDD at 65 cm, world at 3.2 m), as
  summarised in NASA/TM-2004-213000: https://ntrs.nasa.gov/api/citations/20040065771/downloads/20040065771.pdf

**But eyes do not always focus at infinity on a collimated image.** From the late 1970s it was found that the eye tends to drift toward its resting focus (about 1 m)
on a collimated image ("misaccommodation", Roscoe). Sanford et al. (1993) supported this; Sheehy and Gish (1991) found no shift.
- NASA/TM-2004-213000, "Eye accommodation and attention capture": https://ntrs.nasa.gov/api/citations/20040065771/downloads/20040065771.pdf
- DTIC report: large individual differences in focusing on HUDs: https://apps.dtic.mil/sti/pdfs/ADA327913.pdf

**Stereo and VR.** A headset has one fixed focus (1.25 to 2.5 m for most), but the eyes converge wherever the object is drawn: the vergence-accommodation conflict.
- Microsoft: keep things looked at near the focal distance; best zone 1.25 to 5 m; never closer than 40 cm; content moving in depth is the worst; and HUDs "rigidly
  locked to the user's head orientation are likely to produce discomfort", use body locking instead: https://learn.microsoft.com/en-us/windows/mixed-reality/design/comfort
- Meta: about 1 m is comfortable for menus read for long; head-locked content to be kept to a minimum; HUD-style overlay is wrong for menus but may suit
  reticles and cockpits: https://developers.meta.com/horizon/design/display/ , https://developers.meta.com/horizon/design/mr-design-guideline/
- Star Citizen projects its vehicle HUD elements (gun pips, aiming cross) at a set distance, 100 m by default, separate from the visor's elements:
  https://starcitizen.tools/Guide:Star_Citizen_VR_settings
- DCS and Falcon BMS players report eye strain when a HUD in VR is not at infinity (it "pops out" nearer than its glass): https://forum.dcs.world/topic/335392-f1-be-rear-seat-hud-and-vr ,
  https://forum.falcon-bms.com/post/360146?page=3

**How a game fakes it on a flat screen.** On a monitor there is no focus or vergence at all: everything is at the screen's distance. What "collimated" still means
in a game is *parallax*: a symbol drawn as a direction (at infinity) keeps to its target when the camera moves inside the cockpit (head bob, leaning, head tracking),
while a symbol drawn on the glass at 60 cm slides across the world.
- Our reading. In wgpu terms: transform HUD symbols with the view's rotation only (w = 0, or the camera's position removed), and draw the glass frame with the full
  view. Only in a VR or stereo mode do the eyes care about the depth.

## 2. Attention

**Cognitive tunnelling.** With symbols laid over the world, pilots can process the symbols and the world inefficiently together, and miss what they do not expect.
- Definition and cause (limits of visual-spatial attention), Foyle et al.: https://human-factors.arc.nasa.gov/groups/HCSL/publications/Foyle_AvPsyc01.pdf
- Fadden, Ververs and Wickens' meta-analysis: the HUD helps tracking and expected events, its cost appears only for wholly unexpected events, and conformal imagery
  beats non-conformal: https://saemobilus.sae.org/content/2000-01-5542 ; details (Z scores, expectancy effect) in https://ntrs.nasa.gov/api/citations/20040065771/downloads/20040065771.pdf
- Wickens and Long (1995): conformal HUD symbols cut flight path deviation by 30%; a runway incursion was answered in 5.5 to 6.7 s head down, but 7.2 s with a
  conformal HUD and 9.1 s with a non-conformal one: same NASA TM.
- Under high workload the HUD narrows attention to the symbols (Larish and Wickens): https://www.faa.gov/sites/faa.gov/files/data_research/research/med_humanfacs/oamtechreports/AM98-28.pdf

**Why conformal (scene-linked) wins.** The tunnelling comes largely from *differential motion*: fixed symbols stand still while the world moves, so the eye treats
them as a separate layer. Symbols drawn as if they were objects in the world (scene-linked) remove that cue.
- Shelden, Foyle and McCann (1997): scene-linked symbology avoided the altitude/path trade-off and improved both: https://rosap.ntl.bts.gov/view/dot/12824
- McCann et al. (1993): differential motion between the HUD and the scene lengthens the switch of attention: https://human-factors.arc.nasa.gov/groups/HCSL/publications/McCann_AvPsyc93.pdf
- Ververs: attention spread wider with a fully conformal tunnel-in-the-sky than with partly conformal ILS symbols: https://apps.dtic.mil/sti/pdfs/ADA359344.pdf

**Distance from what is watched.** Moving non-conformal symbols more than about 8° from the path being flown removed the tunnelling and improved tracking
(Dowell, Foyle, Hooey and Williams, 2002; abstract only): https://human-factors.arc.nasa.gov/groups/HCSL/publications/Dowell_HFES02.pdf

**Clutter and declutter.**
- Clutter hurt detection of both commanded changes and traffic, head up and head down; "lowlighting" (dimming) the task-irrelevant items helped traffic detection:
  Ververs and Wickens (1998), https://www.faa.gov/data_research/research/med_humanfacs/oamtechreports/1990s/1998/9828 and the NASA TM above.
- Even relevant symbols cost something when non-conformal (Martin-Emerson and Wickens 1997), as summarised in the NASA TM.
- At least two declutter levels on a button (Newman 1995), cited in the NASA TM.
- A certified airliner HUD declutters on approach by replacing the speed and altitude tapes with digits; and an "unusual attitude" page replaces everything on its own
  when roll or pitch go past limits: Avionics Handbook ch. 4 (link above).
- FAA guide: text displays under 50% density, 25% or less preferable; nothing extraneous:
  https://hfcc.dot.gov/publications/docs/GeneralGuidance/zz_FAA_GeneralGuidanceDoc_Chapter_03_Section_01.html
- ONERA's review for the French DGAC: pilots say they hate clutter yet ask for many items; the advice is simple symbols, only what the current task needs, intuitive
  analogue formats and a declutter mode: https://www.ecologie.gouv.fr/sites/default/files/head_up_display_symbology.pdf

## 3. Contrast against sky and ground

**The aviation figure.** Contrast ratio is (symbol luminance + background) / background. The design case is a sunlit white cloud of 10,000 ft-L (34,000 cd/m²).
- "A contrast ratio (CR) of 1.2 is adequate for display viewing", 1.3 preferable; meeting 1.3 needs 2,400 ft-L at the eye: Avionics Handbook ch. 4 (link above).
- Same figure for the A-7's HUD, where the 10,000 ft-L cloud "is still the standard": https://rochesteravionicarchives.co.uk/items/a-7-head-up-display
- A military HUD spec's minimum of 1.15 was quoted in the search's extracts (source page not opened, possibly
  https://mil-spec.tpub.com/MIL-S/MIL-S-70442/MIL-S-7044200022.htm ); a Hughes patent aims higher, 1.8 against the same cloud:
  https://www.freepatentsonline.com/3915548.html
- The worst cases are flights over sunlit cloud or snow: https://archive.org/details/DTIC_AD0626657
- Our reading: a monitor cannot do this. On screen, white sky is already the display's maximum, so an additive green symbol over it adds nothing. The 1.2:1 rule
  only holds where the HUD is brighter than the world; in our game the symbol must instead carry its own dark edge (below).

**Why green.** The eye is most sensitive near 550 nm, and the narrow green phosphor (P43, about 544 nm) let the combiner reflect only that band and pass the rest,
keeping the world seen through it colourless and about 80% bright.
- https://www.radiantvisionsystems.com/node/273 ; https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5710668
- All certified reflective HUDs are monochrome green; the trouble with colour HUDs is that the world's colour *adds* to the symbol's and changes it, so warnings
  need care: Avionics Handbook ch. 4.

**Brightness that follows the world.** HUDs set their brightness from a light sensor looking forward at the scene, so contrast stays constant from day to night.
- Sample about 10 Hz and smooth with a time constant of about 1.9 s so it does not flicker: https://patents.google.com/patent/US5270818
- Forward-looking sensor, logarithmic response: https://s205.q4cdn.com/875277771/files/doc_downloads/technical-papers/Forward-Looking-Light-Sensor-Utilization-for-Automatic-Luminance-Control.pdf
- The other end matters too: a usable display on "a night approach to a sparsely lit runway" (Avionics Handbook): at night, a dim HUD.

**Outlines, halos, backing.** Games keep text readable over any background with an outline, a halo or a shadow, and offer a solid backing.
- Xbox: outline pixels count for size only above 2:1 contrast with the background; measure against the least contrasting part of a busy background; offer an
  adjustable-opacity background: https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/101 , https://devdocs.xbox.com/gaming/accessibility/xbox-accessibility-guidelines/102
- A TU Delft eye-tracking study: a drop shadow improved legibility of plain text: https://repository.tudelft.nl/file/File_15420783-93bb-4277-8305-e4f285d0ea27
- Elite Dangerous players asked for exactly this, a thin anti-aliased halo, for the HUD over bright planets: https://forums.frontier.co.uk/threads/text-halo-outline-to-improve-readability-against-bright-backgrounds.297712
- WCAG's 4.5:1 (text) and 3:1 (large text, UI parts) are the usual flat-screen baselines (Xbox XAG 102 above).

**Additive against alpha.** Additive glow disappears over white ("white + any color = white"); the fixes are a normal alpha-blended layer under the glow, a darkening
pass first, or a dark backing: https://fr.esotericsoftware.com/forum/d/16809-weird-alpha-issue , https://wiki.orx-project.org/en/tutorials/shaders/glow

**Colours.**
- FAA AC 25-11B: if colour codes meaning, six colours or fewer is good practice, each distinct in every light, and never colour alone (add shape, size or place):
  https://www.faa.gov/documentLibrary/media/Advisory_Circular/AC_25-11B.pdf (as quoted in search; the PDF refused us). People can name about ten colours reliably,
  six when the light changes: https://rosap.ntl.bts.gov/view/dot/87936/dot_87936_DS1.pdf
- Red for warnings, amber for cautions, green for safe (14 CFR 27.1322): https://www.law.cornell.edu/cfr/text/14/27.1322
- About 8% of men have a red-green deficiency; blue against orange stays distinct for them; vary lightness too, and always pair colour with a shape or text:
  https://dev.to/alphashark/8-of-your-male-users-cant-see-your-red-error-states-design-for-color-blindness-2ofa , https://www.smashingmagazine.com/2024/02/designing-for-colorblindness

## 4. Motion

**Shaking hurts reading most when the picture moves on the retina.**
- Southampton: reading under whole-body vertical vibration is worst near 11 Hz (2.8 to 63 Hz tested); below about 4 Hz, the display itself shaking does the most harm;
  the effect grows as the display gets nearer than 1.5 m: https://eprints.soton.ac.uk/52343/1/81111035.pdf , https://ui.adsabs.harvard.edu/abs/1980JSV%E2%80%A6.70..355L/abstract
- Stabilising a helmet display's picture against the head's motion brought the loss down to under 40% more reading time per m/s² RMS (Wells and Griffin):
  https://eprints.soton.ac.uk/430159/ ; larger characters and better contrast help too (same thesis).

**What should move with what.**
- Real HUDs are fixed to the airframe and the pilot's head moves with it; their *conformal* symbols are held to the world by the optics. Symbology lag
  should not pass 100 ms (ONERA, from the regulations it reviewed): https://www.ecologie.gouv.fr/sites/default/files/head_up_display_symbology.pdf
- Differential motion between symbols and world is what pulls attention into the symbols (section 2): symbols that point at the world belong to the world.
- In headsets: no 1:1 head-locked HUD; body-locked, turning only past a threshold (Microsoft, link in section 1).
- Rest frame: sickness comes from conflicting ideas of what is still; a background that agrees with the body's sense of stillness reduces it:
  https://www.faac.com/blog/2021/02/17/simulator-sickness-design-implications-of-the-rest-frame-hypothesis/ ; but a virtual nose did not reliably help:
  https://link.springer.com/article/10.1186/s41235-024-00593-3
- EA Motive (Star Wars Squadrons, VR) used an inertia system that shows the g-forces while smoothing the sudden changes of direction that disorient:
  https://www.ea.com/studios/motive/news/the-making-of-vr-part-1
- Star Citizen: we found no source describing its visor lag under G (the visor elements and the projected HUD are set apart; a camera-shake variable defaults to no
  rotation in VR): https://starcitizen.tools/Guide:Star_Citizen_VR_settings . Not confirmed.

**Comfort settings.** Xbox XAG 117: avoid camera shake, head bob and motion blur or let them be turned off; avoid repetitive side-to-side or up-and-down movement of
on-screen elements; Halo Infinite has 0 to 100% sliders for screen shake and blur: https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/117 .
Players do get sick from a bobbing HUD, and a "HUD shake off" switch does not help if the camera still shakes: https://forums.warframe.com/topic/302562-motion-sickness-still-a-problem/

## 5. Text and numbers

**Size.**
- MIL-STD-411F (aircrew displays): characters at least 20 arc-minutes from the design eye: https://aircraftandairframestructuralcompone.emilspec.com/MIL-STD-411/page19.html
- FHWA guidelines for in-vehicle displays: 16 arc-minutes for static or minor items, 20 for dynamic or critical ones, 30 for titles:
  https://www.fhwa.dot.gov/publications/research/safety/98057/ch03.cfm (from search; the site did not load)
- 20 to 22 arc-minutes assures legibility (Taylor & Francis handbook chapter): https://www.taylorfrancis.com/books/e/9781315098128/chapters/10.1201/b22361-52
- HUD line width 0.7 to 1.2 mrad (2.4 to 4 arc-minutes) at half intensity: Avionics Handbook ch. 4.
- Xbox: PC text at least 18 px of body height at 1080p (about 27 arc-minutes on a 27" screen at 70 cm), scalable to 200%; offer a sans-serif face:
  https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/101
- Vibration calls for larger characters (section 4).

**Tapes or digits.**
- FAA: qualitative (analogue) formats show rate and trend better; digits are better for precise values:
  https://hfcc.dot.gov/publications/docs/GeneralGuidance/zz_FAA_GeneralGuidanceDoc_Chapter_03_Section_01.html
- NASA (Abbott and Steinmetz, 1987): pilots rated moving tapes better than the round dials, preferred a fixed pointer with the current value in the middle, and high
  numbers at the top: https://ntrs.nasa.gov/citations/19870010832 ; tapes are now standard on glass cockpits.
- The usual answer is both: a tape with a digital box on it.

**Numbers that change.**
- NUREG-0700 (US nuclear control rooms): values that must be read exactly no more than once a second, in a fixed place; values used for rate or rough reading
  between 2 and 5 times a second: https://www.nrc.gov/docs/ML2602/ML26022A094.pdf
- Older counter research: digits should snap from one to the next rather than roll: https://apps.dtic.mil/sti/tr/pdf/AD0045991.pdf (OCR fragmentary)
- Tabular figures (every digit the same width) stop the number shifting sideways as it changes: https://www.mediaatelier.com/en-CH/Posts/Tabular-Figures
- Our reading: round to the precision the player acts on (speed to 1 m/s at landing, to 10 or 100 m/s high up), and add hysteresis so a value on a boundary does not
  flicker between two digits.

## 6. Placement

- FAA flight decks: normal line of sight 15° below horizontal; primary field of view ±15° (optimum), ±35° horizontally and +40°/-20° vertically at most; warnings
  within 15° of the line of sight: https://hfcc.dot.gov/publications/docs/GeneralGuidance/zz_FAA_GeneralGuidanceDoc_Chapter_02_Section_03.html
- Microsoft (headsets): the eyes rest 10 to 20° below the horizon; avoid looking more than 10° above it: https://learn.microsoft.com/en-us/windows/mixed-reality/design/comfort
- Acuity halves 2° from the centre of gaze and falls to a third at 4°: https://en.wikipedia.org/wiki/Peripheral_vision
- An airliner HUD's field: about 30 to 34° wide by 24 to 28° high; its eye box about 13 × 8 × 15 cm (one eye inside it is enough):
  Avionics Handbook ch. 4; https://en.wikipedia.org/wiki/Head-up_display . The NASA TM puts it at about 28° wide.
- Non-conformal items more than 8° from the path watched (Dowell et al., section 2).
- Eyes off the road: NHTSA's guideline for car screens, no single glance over 2 s, 12 s in all for a task:
  https://www.transportation.gov/briefing-room/us-dot-releases-guidelines-minimize-vehicle-distractions
- Glancing down costs the refocus (section 1) and the time away; looking up is the less comfortable direction (Microsoft); so: centre for the flight, a little below for
  readouts, the dashboard for what is rarely needed, never above the horizon line.

The rules drawn from it: [14-hud.md](../14-hud.md), "What the research says".
