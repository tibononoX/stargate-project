// What the characters throw up and leave behind (docs/CHARACTER_PLAN.md), from their cues (cues.ts): dust, snow and ash
// under running feet and landings, drops out of puddles and mud, silt on the sea's floor, their breath in the cold; the
// prints of their boots, in what keeps them. Drawn by glEffects.ts. Pure but for what is there now.
import type { CharacterCue, SurfaceKind } from './cues.ts';
import type { Ground } from './ground.ts';

type Rgb = readonly [number, number, number];
/** Something in the air: a puff that widens and thins, a drop or a chip that falls. Places m, colours 0 to 1. */
export type Puff = { x: number; y: number; z: number; vx: number; vy: number; vz: number; r: number; grows: number; age: number; lasts: number; alpha: number; color: Rgb; falls: number; slows: number; seed: number };
/** A boot's print: its ankle's place on the ground, the way it points, its side, how deep it shows. */
export type Print = { x: number; y: number; z: number; heading: number; side: 0 | 1; size: number; age: number; lasts: number; alpha: number };

/** How a ground answers a foot: how much it throws up (0 to 1) and what; how deep a print shows and how long it stays, s. */
type Answer = { throws: number; what: 'dust' | 'powder' | 'drops' | 'chips' | 'silt'; print?: number; lasts?: number };
const ANSWERS: Partial<Record<SurfaceKind, Answer>> = {
  sand: { throws: 0.9, what: 'dust', print: 0.27, lasts: 60 },
  soil: { throws: 0.5, what: 'dust', print: 0.18, lasts: 30 },
  ash: { throws: 1, what: 'dust', print: 0.36, lasts: 75 },
  salt: { throws: 0.35, what: 'dust', print: 0.2, lasts: 40 },
  gravel: { throws: 0.3, what: 'dust' },
  rock: { throws: 0.12, what: 'dust' },
  crystal: { throws: 0.15, what: 'chips' },
  leaves: { throws: 0.5, what: 'chips' },
  grass: { throws: 0.12, what: 'chips' },
  snow: { throws: 1, what: 'powder', print: 0.32, lasts: 120 },
  ice: { throws: 0.15, what: 'powder' },
  mud: { throws: 0.7, what: 'drops', print: 0.36, lasts: 70 },
  puddle: { throws: 1, what: 'drops' },
  seabed: { throws: 0.8, what: 'silt', print: 0.16, lasts: 25 },
};
const MOST_PUFFS = 260;
const MOST_PRINTS = 180;
/** Below this warmth a breath shows, °C; wholly from this. */
const BREATH_SHOWS = 7;
const BREATH_WHITE = -6;

/** A world's air and colours for them: the ground's, its dust's (it catches more light) and the snow's as the light has them now. */
export type Traced = { ground: Rgb; dust: Rgb; snow: Rgb; water: Rgb; air: Rgb; celsius: number; wind: { x: number; z: number }; gravity: number; /** Thick air or water slows things more. */ thick: number; snowing: number };

export class Traces {
  puffs: Puff[] = [];
  prints: Print[] = [];
  /** Goes up each time a print is made or one is gone. */
  printed = 0;
  private n = 1;

  private random() {
    this.n = (Math.imul(this.n, 1664525) + 1013904223) >>> 0;
    return this.n / 4294967296;
  }

  /** What a cue leaves; `facing`: the way he goes or faces; `size`: his, in the average man's. */
  take(c: CharacterCue, w: Traced, heading: number, size: number, ground: Ground) {
    if (c.kind === 'exhale') this.breathe(c, w, heading);
    if (!['step', 'push', 'land', 'skid', 'jump', 'scuff'].includes(c.kind)) return;
    // (A walk's sole, coming down after its heel: the same step.)
    if (c.kind === 'step' && c.part === 'ball' && c.force < 0.45) return;
    const answer = ANSWERS[c.surface];
    if (!answer) return;
    // (Wet sand and soil keep a print and throw nothing.)
    const dry = answer.what === 'dust' ? Math.max(0, 1 - 1.6 * c.wet) : 1;
    if (c.kind === 'step' && answer.print && c.y < ground.earth(c.x, c.z) + 0.06) {
      this.prints.push({ x: c.x, y: ground.earth(c.x, c.z), z: c.z, heading, side: c.side, size, age: 0, lasts: answer.lasts!, alpha: answer.print * Math.min(1, 0.75 + 0.35 * c.force) * (1 + 0.4 * (answer.what === 'dust' ? c.wet : 0)) });
      if (this.prints.length > MOST_PRINTS) this.prints.shift();
      this.printed++;
    }
    const hard = c.kind === 'land' ? 1.2 + c.force * 2.2 : c.kind === 'skid' ? 1.6 : c.kind === 'jump' ? 0.8 : c.kind === 'push' ? 0.9 : c.kind === 'scuff' ? 0.15 : 0.7;
    const much = answer.throws * dry * hard * Math.max(0, (c.kind === 'push' ? 0.6 : 1) * c.force - (answer.what === 'drops' ? 0.12 : 0.28)) * 1.5;
    let count = Math.floor(much * (answer.what === 'drops' ? 13 : answer.what === 'chips' ? 6 : 8) + this.random());
    const color = answer.what === 'drops' ? (c.surface === 'mud' ? w.ground : w.water) : answer.what === 'powder' ? w.snow : answer.what === 'chips' ? w.ground : w.dust;
    const speed = Math.hypot(c.vx, c.vz);
    while (count-- > 0 && this.puffs.length < MOST_PUFFS) {
      const round = this.random() * Math.PI * 2;
      const out = (0.25 + 0.5 * this.random()) * (c.kind === 'land' ? 1.5 : 0.6);
      const back = c.kind === 'skid' ? -0.35 : 0.16;
      const base = { x: c.x + (this.random() - 0.5) * 0.14, y: c.y + 0.02, z: c.z + (this.random() - 0.5) * 0.14, age: 0, color, seed: this.random() };
      const along = { vx: Math.cos(round) * out - c.vx * back, vz: Math.sin(round) * out - c.vz * back };
      if (answer.what === 'drops') this.puffs.push({ ...base, ...along, vx: along.vx * 1.6, vz: along.vz * 1.6, vy: 1 + this.random() * (1 + 1.6 * c.force), r: 0.008 + this.random() * 0.012, grows: 0, lasts: 0.8, alpha: 0.85, falls: 1, slows: 0.4 });
      else if (answer.what === 'chips') this.puffs.push({ ...base, ...along, vy: 0.7 + this.random() * 1.3, r: 0.01 + this.random() * 0.014, grows: 0, lasts: 0.9 + this.random() * 0.5, alpha: 0.9, color: [color[0] * 0.8, color[1] * 0.78, color[2] * 0.7], falls: 0.55, slows: 2.2 });
      else if (answer.what === 'silt') this.puffs.push({ ...base, ...along, vy: 0.1 + this.random() * 0.15, r: 0.05 + this.random() * 0.05, grows: 0.1, lasts: 3 + this.random() * 2, alpha: 0.22, falls: 0.004, slows: 3 });
      else this.puffs.push({ ...base, ...along, vy: 0.22 + this.random() * 0.5 * Math.min(1, speed / 4 + c.force), r: 0.035 + this.random() * 0.045 * (0.7 + c.force), grows: answer.what === 'powder' ? 0.14 : 0.22, lasts: 0.5 + this.random() * 0.7, alpha: answer.what === 'powder' ? 0.46 : 0.34, falls: 0.07, slows: 3.4 });
    }
  }

  private breathe(c: CharacterCue, w: Traced, heading: number) {
    const shows = Math.min(1, Math.max(0, (BREATH_SHOWS - w.celsius) / (BREATH_SHOWS - BREATH_WHITE)));
    if (shows <= 0.02 || w.thick > 10) return;
    const [fx, fz] = [Math.sin(heading), Math.cos(heading)];
    for (let i = 0; i < 4 && this.puffs.length < MOST_PUFFS; i++) {
      const on = 0.5 + 0.35 * this.random() + 0.5 * c.force;
      this.puffs.push({ x: c.x + fx * 0.14, y: c.y + 0.03, z: c.z + fz * 0.14, vx: fx * on + c.vx * 0.7, vy: -0.05 + 0.1 * this.random(), vz: fz * on + c.vz * 0.7, r: 0.018 + 0.008 * i, grows: 0.11, age: -i * 0.07, lasts: 0.9 + 0.5 * c.force, alpha: 0.3 * shows * (0.6 + 0.4 * c.force), color: w.air, falls: -0.008, slows: 2.8, seed: this.random() });
    }
  }

  /** `dt` s later; whether anything is still in the air. */
  step(dt: number, w: Traced, ground: Ground): boolean {
    const keep = this.puffs.filter((p) => p.age + dt < p.lasts);
    for (const p of keep) {
      p.age += dt;
      if (p.age < 0) continue;
      const k = Math.exp(-p.slows * (p.slows > 1 ? Math.max(0.2, w.thick) : 1) * dt);
      // (What hangs in the air goes with it.)
      const blown = p.slows > 1 ? 1 - k : 0;
      p.vx = p.vx * k + w.wind.x * 0.5 * blown;
      p.vz = p.vz * k + w.wind.z * 0.5 * blown;
      p.vy = p.vy * k - 9.81 * w.gravity * p.falls * dt;
      p.x += p.vx * dt;
      p.y += p.vy * dt;
      p.z += p.vz * dt;
      const floor = ground.earth(p.x, p.z);
      if (p.y < floor + 0.004) {
        p.y = floor + 0.004;
        p.vy = 0;
        if (p.falls > 0.5) p.age = Math.max(p.age, p.lasts - 0.05);
      }
    }
    this.puffs = keep;
    const prints = this.prints.filter((p) => (p.age += dt * (1 + 3 * w.snowing + 0.04 * Math.hypot(w.wind.x, w.wind.z))) < p.lasts);
    if (prints.length !== this.prints.length) this.printed++;
    this.prints = prints;
    return keep.length > 0;
  }

  clear() {
    this.puffs = [];
    this.prints = [];
    this.printed++;
  }
}
