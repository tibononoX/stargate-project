// A trip through the wormhole, moment by moment (the owner's request, 2026-12-12, after a clip of "The Ark of Truth"; docs/WORMHOLE_PLAN.md): the flash as one
// steps in, one's last view bleached, breaking up into streaks; the eye turning into the tunnel; the tunnel, along the tube of the way dialled
// (tunnel.ts), bands of light running through its wall both ways; its mouth opening on the dark, the stars that close in to a slit (slit.ts), a band of cloud above and
// one below, then the tunnel again, as long as it takes; the light at its end, all white, then the world one comes out on.
// It hides that world's loading: how long that takes isn't known when one steps in. What is left of the way is always drawn as long as it should still take
// (`expect`), every bend of it there, opened or tightened; nobody arrives before that world is there (`ready`), nor later than it takes to see the end come.
// The same trip for the same address, whoever makes it. Pure: given the same calls it goes the same way.
import { seededRandom } from '@stargate/shared';
import kept from '../../defaults/wormhole.ts';
import { saved } from '../saved.ts';
import { SLIT } from './slit.ts';
import { RINGS, ROWS, aheadOf, cross, dot, less, placeAlong, ringAt, ringsOf, scaled, straighten, tunnelOf, unit, type Along, type Sway, type Tunnel } from './tunnel.ts';
import type { Vec3 } from '../galaxy/system.ts';

/** The trip's numbers, as the owner has them (the tool's sliders: src/tuner/wormhole). Lengths in the tube's radii. */
export const WORMHOLE_DEFAULTS = {
  /** How fast the wall goes by, radii a second. */
  speed: 13,
  /** The least time in the tunnel itself, s, however soon the world is there. */
  least: 8.8,
  /** The sharpest the tube bends, its bend's radius. */
  tightest: 15,
  /** Its own sway: how far, over how long. */
  swayFar: 1.2,
  swayLong: 44,
  /** How soon the eye turns after a bend, s. */
  turns: 0.32,
  /** How wide the view is, degrees, up and down. */
  wide: 62,
  /** The bands of light: from one passing the eye to the next, s at least and at most; how bright, how long; how fast they come at the eye, how fast they leave it behind, radii a second. */
  apartLeast: 0.8,
  apartMost: 1.7,
  bright: 1,
  long: 2,
  comes: 12,
  overtakes: 11,
  /** Its wall at rest: how much it glows, how thick it is, how much finer its clouds are along it than round it. */
  glow: 0.27,
  thick: 0.62,
  ribs: 1.2,
  /** How much the wall is drawn out by the speed: a camera's exposure, s. */
  exposure: 0.022,
  /** The stars outside it, how bright. */
  stars: 0.9,
  /** The stars that close in to a slit (slit.ts): when the first comes, s after one stepped in (0: never); how fast, of the show's pace; how bright, how thick. */
  slitAt: 5.6,
  slitPace: 1.1,
  slitBright: 1,
  slitThick: 1,
  /** The bands above and below that come with them: how long they last, s, the end not there yet; how wide; how bright; how pale a blue (0: the tunnel's own, 1: season 1's steel blue). */
  bandsLast: 4.5,
  bandsWide: 1,
  bandsGlow: 1,
  bandsPale: 0.8,
  /** While the world still isn't there: the stars again so long after the tunnel is whole again, s. */
  slitAgain: 14,
};
export type WormholeParams = typeof WORMHOLE_DEFAULTS;
export const WORMHOLE: WormholeParams = saved(WORMHOLE_DEFAULTS, kept);

/**
 * Stepping in, s from its first picture, all white (the page itself turned white the moment one touched the surface: tuner/camera/voyage.ts): white till when; wholly out of
 * it; one's last view all streaks, gone; the eye turns into the tunnel, from, to. **Nothing of it ever stands still** (the owner, 2026-12-12: "the effect should appear
 * immediately, right now we can see the screen freeze then the effect kicks in"): as the white goes, that view is rushing up and half broken up already.
 */
export const ENTRY = { held: 0.05, back: 0.5, drawn: 0.95, gone: 1.75, turnsFrom: 0.8, turnsTo: 2.05 } as const;
/** When one's last view began to break up, s: before anything of it is seen. */
const BREAKS = -0.35;
/** How fast it comes up at one, times bigger a second (to that power). */
const RUSHES = 0.9;
/** Where the eye looks at first, off the tunnel's own way, radians: at its wall going by. */
const ASIDE = 1.36;
/** Once the world is there: how long the end takes to come, s; the light at the end grows from so far, all white so near, radii; white for so long at least, s; then out of it, s. */
export const ARRIVAL = { comes: 2.6, from: 11, at: 1.4, held: 0.3, out: 0.85 } as const;
/** While it isn't: the end stays so far off at least, s. */
const HOLDS = 3.6;
/** How soon the way ahead takes another length, s: while waiting, once the world is there. */
const STRETCHES = [1.6, 0.5] as const;
/** How far ahead the eye looks for where the tube goes, radii. */
const LOOKS = 7;
/** How fast the stars outside go by, of the wall's own pace. */
const STARS_PACE = 0.7;
/**
 * Round the stars that close in: the tunnel's mouth comes into sight so long before the first of them, and goes by so long after it, s (they spring from its rim); the way ahead
 * is drawn nearer to straight meanwhile, by so much, and the tube flatter, so wide and so high (of its radius), so that a band of cloud is left above and one below; the tube
 * closes round one again in so long, s.
 */
export const MOUTH = { comes: 3.4, goes: 0.4, straight: 0.8, wide: 1.7, high: 0.95, closes: 1.6 } as const;
/** The wall goes on farther than anything is drawn. */
const WHOLE = 1e4;
/** Bands of light at a time. */
export const BANDS = 8;
/**
 * The most the whole view may go bright and dark again, times a second, for photosensitive players: a band passing the eye lights all of it. (The guidelines
 * for web pages allow three; the clip has about one and a half.)
 */
export const FLASHES = 1.5;

/** A band of light in the wall: when it passes the eye (s), which way and how fast past it (radii a second, above 0 going ahead of it), how long it is, how bright. */
export type Band = { at: number; goes: number; long: number; bright: number };

/** The trip's bands of light passing the eye up to a moment, one after the other, by its seed. */
export function bandsOf(p: WormholeParams, seed: number, until: number): Band[] {
  const random = seededRandom(seed, 4101);
  const out: Band[] = [];
  const least = Math.max(1 / FLASHES, p.apartLeast);
  // (The first leaves the eye behind as it begins to turn into the tunnel: its ring goes by, then runs ahead of it, as in the clip.)
  for (let at = ENTRY.turnsFrom + 0.2; at < until; at += least + (Math.max(least, p.apartMost) - least) * random()) {
    const [which, fast, long, strong] = [random(), random(), random(), random()];
    const ahead = out.length === 0 || which < 0.42;
    out.push({
      at,
      goes: ahead ? p.overtakes * (0.8 + 0.5 * fast) : -p.comes * (0.7 + 0.6 * fast),
      // (Now and then a long one: a whole stretch of the tube alight, its folds seen.)
      long: p.long * (long > 0.78 ? 2.2 + 1.6 * fast : 0.6 + 0.8 * long),
      bright: p.bright * (0.6 + 0.4 * strong),
    });
  }
  return out;
}

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

/** What is drawn of it at a moment (glWormhole.ts). */
export type TripView = {
  /** The tube's rings round the eye (tunnel.ts ringsOf). */
  rings: Float32Array;
  /** The eye's right, up and ahead, in the galaxy's axes as the rings are. */
  eye: Float32Array;
  /** Seconds since one stepped in; how much of the tube has gone by; how far its end is, radii. */
  time: number;
  gone: number;
  left: number;
  /** How far one has gone among the stars, which way one goes there (the galaxy's axes). */
  travelled: Float32Array;
  goes: Float32Array;
  /** How much light comes from its end; how much of that end is seen straight, no bend in the way; how much of its light floods the whole view. */
  light: number;
  seen: number;
  flood: number;
  /** Where that end is, as the eye has it: to its right, up, ahead, radii. */
  end: [right: number, up: number, ahead: number];
  /** How long the streaks are on its wall, radii. */
  drawn: number;
  /** The bands of light now: how far ahead, how long, how bright (3 numbers each, BANDS of them). */
  bands: Float32Array;
  /** One's last view, bleached: how much of it is left, how far it has broken up into streaks, how many times bigger it has come. */
  picture: number;
  smear: number;
  closer: number;
  /** How far the eye has turned from it towards the tunnel, radians. */
  turned: number;
  /** The light's own streaks, running into the tunnel. */
  streaks: number;
  /** The stars that close in to a slit: how long since the first, s at the show's pace (below 0: none); which stars they are, others for each address and each time. */
  slit: number;
  which: number;
  /** How far ahead the tunnel's wall goes, radii, and how bright that edge of it is. */
  edge: number;
  rim: number;
  /** How much of it is only a band above and one below (0: all the way round); how wide and how high it is then, of its radius. */
  open: number;
  flat: [wide: number, high: number];
  /** Which way round it the eye's up is: its side, its over. */
  top: [side: number, over: number];
  /** How much of the stars outside is seen. */
  night: number;
  /** All white: 1. */
  white: number;
  /** How much of all this is there, over the world one comes out on: 1, then 0 once out. */
  there: number;
};

export type TripEnds = 'going' | 'white' | 'out';

export class Trip {
  readonly tunnel: Tunnel;
  /** Seconds since one stepped in. */
  time = 0;
  /** How much of the way is behind, 0 to 1; how much is left of the tube, as long as it is drawn, and how much has gone by, radii. */
  along = 0;
  left: number;
  gone = 0;
  /** When the world was there, when all was white at the end (s), if they are. */
  readyAt: number | null = null;
  whiteAt: number | null = null;
  private due: number;
  /** When the first of the stars closing in comes, s (null: never); whether they come for sure; when the tube began to close again after them. */
  private slit: number | null;
  private comes = true;
  private closes: number | null = null;
  private times = 0;
  private bands: Band[];
  private ahead: Vec3;
  private up: Vec3;
  private readonly travelled = new Float32Array(3);
  private readonly goes = new Float32Array(3);
  private readonly rings = new Float32Array(4 * ROWS * RINGS.many);
  private readonly eye = new Float32Array(9);
  private readonly lit = new Float32Array(3 * BANDS);

  /**
   * `way`: the way through the galaxy (system.ts wormholeWay); `seed`: its address's; `expected`: how long the world should take to be there, s; `calm`: for who asks
   * for less motion: slower, no band of light passing, no sway.
   */
  constructor(
    way: readonly Vec3[],
    private readonly seed: number,
    expected: number,
    private readonly params: WormholeParams = WORMHOLE,
    private readonly calm = false,
  ) {
    const { speed, least, tightest } = this.p;
    this.due = expected;
    this.slit = !calm && params.slitAt > 0 ? Math.max(ENTRY.turnsTo + 1, params.slitAt) : null;
    const lasts = Math.max(least, this.slitDone - ENTRY.turnsTo, expected + ARRIVAL.comes - ENTRY.turnsTo);
    this.left = speed * (lasts + ENTRY.turnsTo - ENTRY.turnsFrom);
    // (Bent for the shortest it may be drawn: longer, its bends only open.)
    this.tunnel = tunnelOf(way, tightest / (speed * least));
    this.bands = calm ? [] : bandsOf(params, seed, 120);
    // (Its first up by its address: the disc the way lies in across the view at a slant, so that its turns aren't all to the left and right.)
    const turn = 0.45 + 0.5 * ((seed % 89) / 89);
    const here = new Float64Array(12);
    placeAlong(this.tunnel, 0, here);
    const [side, over] = [6, 9].map((o) => [here[o]!, here[o + 1]!, here[o + 2]!] as Vec3) as [Vec3, Vec3];
    this.ahead = unit(this.tubeAhead());
    this.up = [0, 1, 2].map((j) => over[j]! * Math.cos(turn) + side[j]! * Math.sin(turn)) as unknown as Vec3;
    this.look(0);
  }

  private get where(): Along {
    return { u: this.along, left: Math.max(0.5, this.left), gone: this.gone };
  }
  private get sway(): Sway {
    return { far: this.p.swayFar, long: this.p.swayLong };
  }
  private tubeAhead(): Vec3 {
    return aheadOf(this.tunnel, this.where, this.sway, this.seed, LOOKS);
  }
  /** The eye turned a little after where the tube goes. */
  private look(dt: number): void {
    const to = unit(this.tubeAhead());
    this.ahead = unit(less(to, scaled(less(to, this.ahead), Math.exp(-dt / this.p.turns))));
    this.up = unit(less(this.up, scaled(this.ahead, dot(this.up, this.ahead))));
  }

  private get p(): WormholeParams {
    return this.calm ? { ...this.params, speed: this.params.speed * 0.4, swayFar: 0 } : this.params;
  }

  /** The world should still take that long, s: the way ahead is drawn as long. */
  expect(seconds: number): void {
    if (this.readyAt === null) this.due = this.time + Math.max(0, seconds);
  }
  /** The world is there: the end of the tunnel comes. */
  ready(): void {
    this.readyAt ??= this.time;
  }

  get state(): TripEnds {
    return this.whiteAt === null ? 'going' : this.time < this.whiteAt + ARRIVAL.held ? 'white' : 'out';
  }
  /** Out of it: nothing more to draw. */
  get over(): boolean {
    return this.whiteAt !== null && this.time > this.whiteAt + ARRIVAL.held + ARRIVAL.out;
  }
  /** When one comes out, s from now (null: the world isn't there yet). */
  get arrivesIn(): number | null {
    return this.readyAt === null ? null : Math.max(0, (this.whiteAt ?? this.arrives()) + ARRIVAL.held - this.time);
  }
  /** When all turns white at the end, the trip's time, as soon as the world is there (null till then): what is heard of it begins before (sound.ts). */
  get whiteFrom(): number | null {
    return this.whiteAt ?? (this.readyAt === null ? null : this.arrives() - ARRIVAL.at / this.p.speed);
  }
  /** The stars closing in, as their sound needs it (tunnelSound.ts): when the first comes, once that is sure (s; null: none to come), and when the tube began to close round one again after them (null: not). */
  get slitHeard(): { first: number | null; closes: number | null } {
    return { first: this.slit !== null && this.comes ? this.slit : null, closes: this.closes };
  }
  /** How far to a side the tunnel goes off ahead, as one sees it: -1 to 1, the view's right. */
  get leans(): number {
    return dot(unit(aheadOf(this.tunnel, this.where, this.sway, this.seed, 2 * LOOKS)), [this.eye[0]!, this.eye[1]!, this.eye[2]!]);
  }
  /** How much of its end is seen straight from the eye: none once the tube's wall, at its farthest aside of the way there, hides its middle. */
  private get seen(): number {
    const { where, sway } = this;
    const far = where.left;
    const end = unit(aheadOf(this.tunnel, where, sway, this.seed, far));
    let aside = 0;
    for (let k = 1; k < 12; k++) {
      const at = aheadOf(this.tunnel, where, sway, this.seed, (far * k) / 12);
      aside = Math.max(aside, Math.hypot(...less(at, scaled(end, dot(at, end)))));
    }
    return 1 - smooth(0.45, 1.15, aside * (1 - this.straight));
  }
  /** How long since the first of the stars closing in, s at the show's pace (below 0: before it; null: none to come). */
  private get since(): number | null {
    return this.slit === null || !this.comes ? null : (this.time - this.slit) * this.params.slitPace;
  }
  /** Nobody arrives before they are through, if they come. */
  private get slitDone(): number {
    return this.slit === null || !this.comes || this.closes !== null ? 0 : this.slit + SLIT.ends / this.params.slitPace;
  }
  /** How far the tube has closed round one again after them, 0 to 1. */
  private get closed(): number {
    return this.closes === null ? 0 : smooth(0, MOUTH.closes, this.time - this.closes);
  }
  /** How straight the way ahead is drawn. */
  private get straight(): number {
    return this.since === null ? 0 : MOUTH.straight * smooth(0, 2.6, this.since) * (1 - this.closed);
  }
  /** On with the stars that close in: whether they come, when the tube closes again, when they come again. */
  private slitOn(): void {
    if (this.slit === null) return;
    const { slitPace, bandsLast, slitAgain } = this.params;
    if (!this.comes) {
      // (Again only while there is time for all of it: never to hold up one's arrival.)
      if (this.time < this.slit - MOUTH.comes) return;
      if (this.readyAt === null && this.arrives() - this.time > MOUTH.comes + SLIT.ends / slitPace) this.comes = true;
      else this.slit += 1;
    } else if (this.closes === null) {
      // (The world there already: the bands stay, the light at the end between them, as in the show.)
      if (this.readyAt === null && this.time > this.slit + SLIT.bands / slitPace + bandsLast) this.closes = this.time;
    } else if (this.time > this.closes + MOUTH.closes) {
      this.slit = this.time + Math.max(MOUTH.comes + 1, slitAgain);
      [this.comes, this.closes] = [false, null];
      this.times++;
    }
  }
  private arrives(): number {
    const least = Math.max(ENTRY.turnsTo + this.params.least, this.slitDone);
    if (this.readyAt !== null) return Math.max(least, this.readyAt + ARRIVAL.comes);
    return Math.max(least, this.due + ARRIVAL.comes, this.time + HOLDS);
  }

  /** On by `dt` seconds. */
  step(dt: number): void {
    const { speed } = this.p;
    this.time += dt;
    this.gone += speed * dt;
    const here = new Float64Array(12);
    placeAlong(this.tunnel, this.along, here);
    for (let j = 0; j < 3; j++) {
      this.goes[j] = here[3 + j]!;
      this.travelled[j] = this.travelled[j]! + here[3 + j]! * speed * STARS_PACE * dt;
    }
    this.look(dt);
    this.slitOn();
    if (this.whiteAt !== null || this.time < ENTRY.turnsFrom) return;
    const should = speed * Math.max(0, this.arrives() - this.time);
    const was = this.left;
    this.left = Math.max(0, was - speed * dt + (should - was) * (1 - Math.exp(-dt / STRETCHES[this.readyAt === null ? 0 : 1])));
    // (So much of the way goes by as it is drawn now.)
    this.along = Math.min(1, this.along + (1 - this.along) * Math.min(1, (speed * dt) / Math.max(1e-3, was)));
    if (this.left < ARRIVAL.at && this.readyAt !== null) this.whiteAt = this.time;
  }

  /** What there is to see now; `frame`: how long a picture shows, s (the wall is drawn out by as much at least, or its folds would seem to stand or go back). */
  view(frame = 1 / 60): TripView {
    const { time, p } = this;
    ringsOf(this.tunnel, this.where, this.sway, this.seed, this.rings);
    const right = cross(this.ahead, this.up);
    const { since, straight } = this;
    const here = new Float64Array(12);
    placeAlong(this.tunnel, this.along, here);
    const [side, over] = [6, 9].map((o) => [here[o]!, here[o + 1]!, here[o + 2]!] as Vec3) as [Vec3, Vec3];
    straighten(this.rings, this.ahead, side, over, straight);
    const top = unit([dot(this.up, side), dot(this.up, over), 0]);
    const i = ringAt(this.left);
    const last = [0, 1, 2].map((j) => this.rings[4 * Math.floor(i) + j]! * (1 - (i % 1)) + this.rings[4 * Math.floor(i) + 4 + j]! * (i % 1)) as unknown as Vec3;
    // The tunnel's mouth, coming as fast as its wall goes by (from far away before that: no bend shows so far); nothing of it round the stars; then the bands, from overhead and underfoot on (as fast as the films have them).
    const until = since === null ? Infinity : MOUTH.goes - since / p.slitPace;
    const past = since === null ? 0 : since - SLIT.bands;
    const edge = since === null || past > 4 ? WHOLE : until > 0 ? p.speed * until + 50 * Math.max(0, until - 2) ** 2 : past < 0 ? RINGS.from : -0.8 + 9 * past + 11 * past ** 2;
    const open = since === null || until > 0 ? 0 : 1 - this.closed;
    // (Aside at first, at the wall going by: then into the tunnel.)
    const aside = (this.calm ? 0 : ASIDE) * (1 - smooth(ENTRY.turnsFrom, ENTRY.turnsTo, time));
    const [c, s] = [Math.cos(aside), Math.sin(aside)];
    this.eye.set([0, 1, 2].map((j) => right[j]! * c + this.ahead[j]! * s), 0);
    this.eye.set(this.up, 3);
    this.eye.set([0, 1, 2].map((j) => this.ahead[j]! * c - right[j]! * s), 6);
    const end = [0, 3, 6].map((o) => last[0] * this.eye[o]! + last[1] * this.eye[o + 1]! + last[2] * this.eye[o + 2]!) as [number, number, number];
    this.lit.fill(0);
    this.bands
      .map((b) => ({ ...b, far: b.goes * (time - b.at) }))
      // (Nor any with the tunnel's mouth, as bright a ring going by.)
      .filter((b) => b.far > -4 && b.far < 70 + 3 * b.long && (this.slit === null || Math.abs(b.at - this.slit - MOUTH.goes) > 1 / FLASHES))
      .sort((a, b) => Math.abs(a.far) - Math.abs(b.far))
      .slice(0, BANDS)
      .forEach((b, k) => this.lit.set([b.far, b.long, b.bright * (1 - 0.85 * smooth(11, 26, b.far)) * (1 - smooth(45, 75, b.far))], 3 * k));
    const { held, back, drawn, gone, turnsTo } = ENTRY;
    const out = this.whiteAt === null ? 0 : smooth(ARRIVAL.held, ARRIVAL.held + ARRIVAL.out, time - this.whiteAt);
    return {
      rings: this.rings,
      eye: this.eye,
      time,
      gone: this.gone,
      left: this.left,
      travelled: this.travelled,
      goes: this.goes,
      // (Only once it is near: seen from far round the bends, it was a comet beside the tube.)
      light: this.readyAt === null ? 0 : 1 - smooth(14, 30, this.left),
      seen: this.readyAt === null ? 0 : this.seen,
      end,
      flood: this.readyAt === null ? 0 : 5 * (1 - smooth(ARRIVAL.at, ARRIVAL.from, this.left)) ** 2,
      // (A long exposure while the eye looks at its wall.)
      drawn: p.speed * Math.max(p.exposure, 1.15 * frame) + (this.calm ? 0 : 1.5 * (1 - smooth(ENTRY.turnsFrom, turnsTo, time))),
      bands: this.lit,
      // (For who asks for less motion, none of it: the white goes straight to the tunnel.)
      picture: this.calm ? 0 : 1 - smooth(drawn, gone, time),
      smear: this.calm ? 0 : smooth(BREAKS, drawn, time),
      closer: Math.exp(RUSHES * Math.min(time, gone)),
      turned: this.calm ? 0 : ASIDE - aside,
      streaks: this.calm ? 0 : smooth(back, drawn, time) * (1 - smooth(turnsTo - 0.4, turnsTo + 0.7, time)),
      slit: since === null || since < 0 || since > SLIT.gone ? -1 : since,
      which: ((this.seed + 7919 * this.times) % 1_000_003) * 2,
      edge,
      rim: until > 0 ? smooth(45, 20, edge) : 0,
      open,
      flat: [1 + (MOUTH.wide - 1) * open * smooth(0.3, 2.6, since ?? 0), 1 + (MOUTH.high - 1) * open * smooth(0.3, 2.6, since ?? 0)],
      top: [top[0], top[1]],
      // (The dark between them is their own; then it is the night, clearer than through the tunnel's haze.)
      night: since === null ? 1 : 1 - 0.95 * smooth(-0.4, 0.5, since) * (1 - smooth(3.2, 4.8, since)) + 0.9 * smooth(3.6, 5, since) * (1 - this.closed),
      white: this.whiteAt !== null ? 1 : Math.max(1 - smooth(held, back, time), this.readyAt === null ? 0 : 1 - smooth(ARRIVAL.at, ARRIVAL.at + 2.2, this.left)),
      there: 1 - out,
    };
  }
}

/** A trip's seed, from the two gates' addresses. */
export function seedOf(from: string, to: string): number {
  let h = 2166136261;
  for (const c of `${from}>${to}`) h = Math.imul(h ^ c.charCodeAt(0), 16777619);
  return h >>> 0;
}
