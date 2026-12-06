# Backlog

Work the owner has put off for later: each item with what it is, why it waits, and what doing it would change.

## The coolest red dwarfs as they really are (put off by the owner, 2026-12-06)

**What is wrong.** The main sequence's own law in `packages/shared/src/stars.ts` (`mainSequence`: T ∝ M^0.505, L ∝ M^4
above 0.43 Suns, 0.23 M^2.3 below, the radius from L and T) fits the stars from the hottest down to about 3,300 K, but
makes the coolest red dwarfs far too big and bright: a 3,000 K one 0.40 Suns' radius and 0.012 Suns' light (real M5
dwarfs: 0.20 and 0.003), a 2,400 K one 0.37 and 0.004 (real M9 dwarfs: 0.10 and 0.0003, fourteen times dimmer).
Every other kind of star follows its physics since 2026-12-06 (docs/PLANET_PLAN.md, the pyramid).

**The fix.** Below 3,900 K, a red dwarf's mass and radius from the measured main sequence (Pecaut and Mamajek's table:
M0V 3,850 K 0.57 Suns' mass and 0.59 radius, M1V 3,660 K 0.50 and 0.50, M2V 3,560 K 0.44 and 0.45, M3V 3,430 K 0.37 and
0.36, M4V 3,210 K 0.23 and 0.27, M5V 3,060 K 0.16 and 0.20, M6V 2,810 K 0.10 and 0.14, M7V 2,680 K 0.09 and 0.12,
M8V 2,570 K 0.085 and 0.11, M9V 2,380 K 0.079 and 0.10), read between its rows (log mass and log radius against the
temperature), the light from them (Stefan-Boltzmann); blended into the power law above it so nothing jumps at 3,900 K
(the law gives 0.46 Suns there, the table 0.59). A test: `pyramid.test.ts`, every red dwarf within some 10 % of the
table.

**Why it waits.** It changes many players' worlds. A trial on 100,000 seeds (2026-12-06) changed 16,717 worlds'
environments: 3,954 become tidally locked (dimmer red dwarfs bring their worlds nearer, where their tides stop the
spin: the sun stands still over them), and 12,698 change their biome, look or light, mostly close pairs whose red dwarf
companion, dimmer, weighs less in the light's colour. Some 31,000 orbits move. To decide with the owner: whether that
change is worth it, and whether to keep some of what the players have (the light's colour of a close pair, say).
