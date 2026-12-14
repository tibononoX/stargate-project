# Flying it from planet to planet: the plan (2026-12-14)

The owner: "make the jumper work seamlessly with the new system, so we can use it to travel from planet to planet (it currently has a cap on how fast it
can go)". The new system is the other planets' phases 6 to 8 ([real-sky-plan/10](../real-sky-plan/10-going-to-the-other-planets.md)), done for the free
camera alone:
- the eye out in the system, kept from the body whose pull holds it (space.ts);
- Supercruise;
- each planet's page made ahead, unseen, and the ship handed to it (voyage.ts `approach`, `follow`).

This is that plan's phase 9, "Only by ship", for the jumper. How it flies today is [11-flown.md](11-flown.md).

## What holds it to its planet now

- **A cap on its speed.** In flight mode, each way's speed is held under the world's orbital speed, √(g·R) (jumperFly.ts `orbitOf`; some 7.9 km/s on an
  Earth). It is also held under what the air there lets it go (airSpeed.ts `airLimit`).
- **The chart.** It is a body on the chart: metres from the gate's land, flat as one walks it, moved along as one goes (`carried`). Some 100 km up the
  chart no longer holds a place true: the free camera leaves it there for its own frame from the planet's middle (flight.ts `craft`). At 10 km/s the
  chart moved six times a second and the frame rate halved.
- **Its drawing.** It is drawn and seen from in the chart's metres, on the graphics card's 32-bit numbers. Far up, its height alone is millions of metres,
  and it would shake.
- **Only one page has it.** It is parked by the gate, on the gate's world alone (CameraTrial.tsx `GATED`).

## What it does, phase by phase

Each phase waits for the owner's word before the next.

1. **Out of the air.**
   - Its orbital cap goes. In flight mode its speeds go on growing with its altitude (`wellAt`, as now), held only by the air (`airLimit`, as now). The
     air's limit fades as the air thins, and is gone in space. Past the air, it is held only at light's speed, as the free camera is.
   - From 100 km up (mapLevels.ts `ORBIT_FROM`, where the free camera leaves the chart), it is kept from the planet's middle instead, in true metres.
     Its place, its speed, its turn and its turning are carried over as it crosses, and back as it comes down.
   - It and its eye are drawn from each other (the jumper the scene's middle), so nothing shakes however far it goes.
   - Its HUD says where it is in space: its height, its speed, no air.
   - The map's "you" mark follows it (CameraTrial.tsx `eyeNow`, maps/you.ts), as it follows the free camera's eye.
   - Seen: from the gate straight up in flight mode, out of the air to some 30 of the planet's radii, and back down to land.
2. **Out in space, and Supercruise.**
   - Past `FAR_FROM` (30 radii) it is kept in the space frames, as the free camera's eye is (`FarEye`, `farFrom`, `craftFrom`): still among the stars,
     the planet turning under it.
   - Supercruise is a new action, `cruise` in binds.ts, on the Controls page with the others. By default it is J, as for the free camera. A controller's
     button is not given yet: the owner picks among the free ones.
   - It goes into Supercruise in flight mode, clear of every body's edge, as the free camera does (space.ts `withinEdge`, `mostAt`, `cruised`). Its own
     throttle is Supercruise's.
   - It drops out at the edge of the body it comes to, or with the key again, still in flight mode, at the speed flight mode allows there.
   - Its HUD shows Supercruise: its speed, the most it may go and what holds it. The hints and the "?" texts name the action by its binding.
3. **To another planet, and back.**
   - Heading for a rocky planet in the jumper, that planet's page is made ahead and the jumper handed to it each beat, as the free camera is now.
   - What is handed:
     - the jumper's place, speed, turn and turning;
     - its power and its flight mode, its pods, its throttle;
     - its lamps and its ramp;
     - who sits in it and where;
     - the view, from the cockpit or outside, and the outside view's angle.
   - It goes over while the planet is a disc on both pages. No fade and no cover (the owner's standing rule).
   - The jumper is on any planet it was flown to: `GATED` no longer keeps it to the gate's world. On a world it has come to, none is parked by the gate
     there, since it is the same jumper.
   - Landed there, it takes off again and flies back to the gate's world the same way.
   - Seen: from the gate's world to another planet in the jumper, landed there, stood up and walked out, back in, and back to the gate's world.

## Not in it

- Its own Supercruise look (the streaks, the sound, the cockpit's light).
- Docking, other ships, and heat or air on its hull coming down.
- Flying it through the gate, as on the show: the gate's own plan.
