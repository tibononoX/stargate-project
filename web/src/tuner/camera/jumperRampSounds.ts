// When the puddle jumper's ramp is heard (the owner, 2026-12-14: "Add the ramp's sound", then "ramp needs rework too like this"): its run as it gets under
// way, its clunk as it comes to rest where it was sent. What they sound like: lib/ambience/craftShots.ts (the Carter Addon Pack's jumperreardoor.wav, made
// again finely and fitted), played as its drive is (engine.ts craftPlay). Pure.

/** What the ramp does this beat, from how it was to how it is: under way from rest, the run; come to rest where it was going, the clunk. */
export function rampSounds(was: { at: number; speed: number }, now: { at: number; speed: number }, to: number): ('run' | 'clunk')[] {
  const out: ('run' | 'clunk')[] = [];
  if (was.speed === 0 && now.speed !== 0) out.push('run');
  if ((was.speed !== 0 || was.at !== to) && now.speed === 0 && now.at === to) out.push('clunk');
  return out;
}
