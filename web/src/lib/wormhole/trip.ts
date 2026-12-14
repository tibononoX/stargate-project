// A trip through the wormhole, moment by moment (the owner's request, 2026-12-12, after a clip of "The Ark of Truth"; docs/WORMHOLE_PLAN.md): the flash as one
// steps in, one's last view bleached, breaking up into streaks; the eye turning into the tunnel; the tunnel, along the tube of the way dialled
// (tunnel.ts), every turn of it made, bands of light running through its wall both ways, the eye leaning into its bends; its mouth opening on the dark, the stars
// that close in to a slit (slit.ts), a band of cloud above and one below, the way's bends wider meanwhile, still followed; the light at the end between them, or the tunnel
// again while the world isn't there; all white, then the world one comes out on.
// It lasts as long as its way's turns take, and hides that world's loading: how long that takes isn't known when one steps in. What is left of the way is always drawn
// as long as it should still take (`expect`), every bend of it there, opened if need be; nobody arrives before that world is there (`ready`), nor later than it takes to see
// the end come.
// The same trip for the same address, whoever makes it. Pure: given the same calls it goes the same way.
import { seededRandom } from '@stargate/shared';
import kept from '../../defaults/wormhole.ts';
import { saved } from '../saved.ts';
import { SLIT } from './slit.ts';
import { RINGS, ROWS, aheadOf, cross, dot, less, placeAlong, ringAt, ringsOf, scaled, tunnelOf, unit, type Along, type Sway, type Tunnel } from './tunnel.ts';
import type { Vec3 } from '../galaxy/system.ts';

/** The trip's numbers, as the owner has them (the tool's sliders: src/tuner/wormhole). Lengths in the tube's radii. */
export const WORMHOLE_DEFAULTS = {
  /** How fast the wall goes by, radii a second. */
  speed: 25,
  /** The least time in the tunnel itself, s, however soon the world is there and however straight its way; the most its turns may make it last, s (past that, the smallest are eased). */
  least: 10,
  most: 15,
  /** The sharpest the tube bends, its bend's radius; how long it runs straight between its bends, in all. */
  tightest: 16,
  straights: 90,
  /** Its own sway: how far, over how long. */
  swayFar: 1.2,
  swayLong: 60,
  /** How soon the eye turns after a bend, s; how far it leans into the sharpest, degrees, as a flier does; how much it trembles, degrees. */
  turns: 0.16,
  leans: 24,
  trembles: 0.2,
  /** How wide the view is, degrees, up and down. */
  wide: 72,
  /** The bands of light: from one passing the eye to the next, s at least and at most; how bright, how long; how fast they come at the eye, how fast they leave it behind, radii a second. */
  apartLeast: 0.7,
  apartMost: 1.3,
  bright: 1,
  long: 2,
  comes: 22,
  overtakes: 18,
  /** Its wall at rest: how much it glows, how thick it is, how much finer its clouds are along it than round it. */
  glow: 0.34,
  thick: 0.62,
  ribs: 1.2,
  /** How much the wall is drawn out by the speed: a camera's exposure, s. */
  exposure: 0.018,
  /** The stars outside it, how bright; the specks of light rushing past one, how bright. */
  stars: 0.9,
  specks: 0.6,
  /**
   * The stars that close in to a slit (slit.ts): the soonest the first may come, s after one stepped in (0: never: else it comes so as to lead to the end, at the latest
   * `MOUTH.late`); how fast, of the show's pace; how bright, how thick.
   */
  slitAt: 5,
  slitPace: 1.3,
  slitBright: 1,
  slitThick: 1,
  /** How many of them go on streaming past between the bands, of the first ones. */
  stream: 1,
  /**
   * The bands above and below that come with them: how long they last at least, s; how many times wider the way's bends are drawn meanwhile (they are still its own);
   * how wide; how bright; how pale a blue (0: the tunnel's own, 1: season 1's steel blue).
   */
  bandsLast: 5,
  bandsBends: 1.6,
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
/** When it turns white, followed ahead by so many seconds at most, by steps of so long (voyageRun.ts STEP, a picture's at 60 a second). */
const [FOLLOWS, FOLLOWED] = [60, 1 / 60];
/** How far ahead the eye looks for where the tube goes, radii. */
const LOOKS = 7;
/** How soon it leans into a bend, and back, s. */
const LEANS = 0.45;
/** How fast the stars outside go by, of the wall's own pace. */
const STARS_PACE = 0.9;
/**
 * Round the stars that close in: the tunnel's mouth comes into sight so long before the first of them, and goes by so long after it, s (they spring from its rim); the tube
 * flatter, so wide and so high (of its radius), so that a band of cloud is left above and one below; it closes round one again in so long, s; the first come at the latest so
 * long after one stepped in, s; the bands stay to the end if it comes within so long of their time, s.
 */
export const MOUTH = { comes: 3.4, goes: 0.4, wide: 1.7, high: 0.95, closes: 1.6, late: 14, stays: 4.5 } as const;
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
  /** The eye's right, up and ahead, in the galaxy's axes as the rings are; its right and up as they would be were it not leaning into a bend; how far it leans, radians. */
  eye: Float32Array;
  level: Float32Array;
  lean: number;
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
  /** The light's own streaks, running into the tunnel; the specks of light rushing past one. */
  streaks: number;
  specks: number;
  /**
   * The stars that close in to a slit: how long since the first, s at the show's pace (below 0: none); how many of them go on streaming past between the bands; which stars
   * they are, others for each address and each time.
   */
  slit: number;
  stream: number;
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
  /** How much of the way is behind, 0 to 1; how much is left of the tube, radii, as long as it is drawn where its bends have their own width (`widens`); how much has gone by. */
  along = 0;
  left: number;
  gone = 0;
  /** When the world was there, when all was white at the end (s), if they are. */
  readyAt: number | null = null;
  whiteAt: number | null = null;
  private due: number;
  /** How long its way takes at its own pace, s, every turn of it made. */
  private readonly needs: number;
  /**
   * When the first of the stars closing in comes, s (null: never); whether that is sure (the first is, but its moment moves with the end till it comes into sight); when the
   * tube began to close again after them; how many times they came.
   */
  private slit: number | null;
  private comes = false;
  private closes: number | null = null;
  private times = 0;
  private bands: Band[];
  private ahead: Vec3;
  private up: Vec3;
  /** How far the eye leans into the bend, radians (to the right above 0). */
  private lean = 0;
  private readonly travelled = new Float32Array(3);
  private readonly goes = new Float32Array(3);
  private readonly rings = new Float32Array(4 * ROWS * RINGS.many);
  private readonly eye = new Float32Array(9);
  private readonly level = new Float32Array(6);
  private readonly lit = new Float32Array(3 * BANDS);

  /**
   * `way`: the way through the galaxy (system.ts wormholeWay); `seed`: its address's; `expected`: how long the world should take to be there, s; `calm`: for who asks
   * for less motion: slower, no band of light passing, no stars closing in, no sway, no leaning.
   */
  constructor(
    way: readonly Vec3[],
    private readonly seed: number,
    expected: number,
    private readonly params: WormholeParams = WORMHOLE,
    private readonly calm = false,
  ) {
    const { speed, least, most, tightest, straights } = this.p;
    this.due = expected;
    this.tunnel = tunnelOf(way, { tightest, runs: straights, most: speed * (calm ? least : Math.max(least, most)) });
    this.needs = this.tunnel.long / speed;
    this.slit = !calm && params.slitAt > 0 ? params.slitAt : null;
    if (this.slit !== null) this.slit = this.firstSlit();
    this.left = speed * this.goneIn(ENTRY.turnsFrom, this.arrives());
    this.bands = calm ? [] : bandsOf(params, seed, 200);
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
    return { u: this.along, left: Math.max(0.5, this.left * this.widens), gone: this.gone };
  }
  private get sway(): Sway {
    return { far: this.p.swayFar, long: this.p.swayLong };
  }
  private tubeAhead(): Vec3 {
    return aheadOf(this.tunnel, this.where, this.sway, this.seed, LOOKS);
  }
  /** The eye turned a little after where the tube goes, leaning into the bend as a flier does: the more the faster it turns (`leans` at the sharpest the tube bears). */
  private look(dt: number): void {
    const was = this.ahead;
    const to = unit(this.tubeAhead());
    this.ahead = unit(less(to, scaled(less(to, this.ahead), Math.exp(-dt / this.p.turns))));
    this.up = unit(less(this.up, scaled(this.ahead, dot(this.up, this.ahead))));
    if (dt <= 0 || this.calm) return;
    const turning = dot(less(this.ahead, was), cross(this.ahead, this.up)) / dt;
    const most = (this.p.leans * Math.PI) / 180;
    const leans = most * Math.max(-1.25, Math.min(1.25, turning / (this.p.speed / this.p.tightest)));
    this.lean += (leans - this.lean) * (1 - Math.exp(-dt / LEANS));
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
  /**
   * When all turns white at the end, the trip's time, as soon as the world is there (null till then): what is heard of it begins before (sound.ts), its flash heard as it is
   * seen (the owner, 2026-12-13: "The white flash at the end is supposed to be when you exit the arrival gate, synced"). Followed ahead as the steps will take it, the end
   * caught up with as they catch it up: its plan is not always kept (a world there just as the tube should have closed round one again has its bends drawn wider to the end,
   * and the white came a fifth of a second after the plan).
   */
  get whiteFrom(): number | null {
    if (this.whiteAt !== null || this.readyAt === null) return this.whiteAt;
    const { speed } = this.p;
    const [to, span] = [this.arrives(), this.wider];
    let [time, left] = [this.time, this.left];
    for (let k = 0; k < FOLLOWS / FOLLOWED; k++) {
      time += FOLLOWED;
      if (time < ENTRY.turnsFrom) continue;
      const widens = this.widensAt(time);
      left = Math.max(0, left - (speed * FOLLOWED) / widens + (speed * this.goneIn(time, to, span) - left) * (1 - Math.exp(-FOLLOWED / STRETCHES[1])));
      if (left * widens < ARRIVAL.at) return time;
    }
    return to - ARRIVAL.at / speed;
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
    return 1 - smooth(0.45, 1.15, aside);
  }

  /** From the first star to the bands' time being over, s. */
  private get passage(): number {
    return SLIT.bands / this.params.slitPace + this.params.bandsLast;
  }
  /** How long since the first of the stars closing in, s at the show's pace (below 0: before it; null: none sure to come). */
  private get since(): number | null {
    return this.slit === null || !this.comes ? null : (this.time - this.slit) * this.params.slitPace;
  }
  /** Nobody arrives before they are through: the first time, or once they are sure to come. */
  private get slitDone(): number {
    return this.slit === null || (!this.comes && this.times > 0) || this.closes !== null ? 0 : this.slit + SLIT.ends / this.params.slitPace;
  }
  /** The first time they come so as to lead to the end, as in the show, if it is near enough; never sooner than asked. */
  private firstSlit(): number {
    return Math.min(Math.max(this.params.slitAt, ENTRY.turnsTo + 1, this.ending() - this.passage), Math.max(this.params.slitAt, MOUTH.late));
  }
  /** How far the tube has closed round one again after them, 0 to 1. */
  private get closed(): number {
    return this.closes === null ? 0 : smooth(0, MOUTH.closes, this.time - this.closes);
  }
  /** How many times wider the way's bends are drawn now (1: their own width): round the stars and the bands, so that one sees where they go; still the way's own. */
  private get widens(): number {
    return this.widensAt(this.time);
  }
  /** So at `time`, as far as is known now. */
  private widensAt(time: number): number {
    if (this.slit === null || (!this.comes && this.times > 0)) return 1;
    const into = smooth(-1.2, 0.8, time - this.slit);
    const out = this.closes === null ? 0 : smooth(0, 1.4 * MOUTH.closes, time - this.closes);
    return 1 + (this.params.bandsBends - 1) * into * (1 - out);
  }
  /** While their bends are so: from the moment they widen till the tube is round again, or the end, s (as far as is known). */
  private get wider(): [number, number] | null {
    if (this.slit === null || (!this.comes && this.times > 0)) return null;
    const over = this.slit + this.passage;
    const end = this.closes ?? (this.ending() - over > MOUTH.stays ? over : Infinity);
    return [this.slit - 0.2, end + 0.7 * MOUTH.closes];
  }
  /** How much of the tube goes by between those two moments, s at its own pace: less of it while its bends are wider. */
  private goneIn(from: number, to: number, span = this.wider): number {
    const all = Math.max(0, to - from);
    if (!span) return all;
    const overlap = Math.max(0, Math.min(to, span[1]) - Math.max(from, span[0]));
    return all - (1 - 1 / this.params.bandsBends) * overlap;
  }
  /** On with the stars that close in: when the first come, whether the next do, when the tube closes again, when they come again. */
  private slitOn(): void {
    if (this.slit === null) return;
    const { slitPace, slitAgain } = this.params;
    if (!this.comes) {
      if (this.times === 0) this.slit = this.firstSlit();
      if (this.time < this.slit - MOUTH.comes) return;
      // (Again only while there is time for all of it: never to hold up one's arrival. The first always come.)
      if (this.times === 0 || (this.readyAt === null && this.arrives() - this.time > MOUTH.comes + SLIT.ends / slitPace)) this.comes = true;
      else this.slit += 1;
    } else if (this.closes === null) {
      // (The end soon: the bands stay, the light at the end between them, as in the show. Waited for too long: the tunnel again.)
      const over = this.slit + this.passage;
      if (this.time > over && (this.arrives() - this.time > MOUTH.stays || (this.readyAt === null && this.time > over + MOUTH.stays))) this.closes = this.time;
    } else if (this.time > this.closes + MOUTH.closes) {
      this.slit = this.time + Math.max(MOUTH.comes + 1, slitAgain);
      [this.comes, this.closes] = [false, null];
      this.times++;
    }
  }
  /** When one should arrive, as far as is known, they apart: once the way is gone all along, every turn of it made, and the world there. */
  private ending(): number {
    const least = Math.max(ENTRY.turnsTo + this.params.least, ENTRY.turnsFrom + this.needs + (this.slit === null ? 0 : (1 - 1 / this.params.bandsBends) * (this.passage + 1)));
    if (this.readyAt !== null) return Math.max(least, this.readyAt + ARRIVAL.comes);
    return Math.max(least, this.due + ARRIVAL.comes, this.time + HOLDS);
  }
  private arrives(): number {
    return Math.max(this.ending(), this.slitDone);
  }
  /** When one should be all white at the end, s, as far as is known now. */
  get endsAt(): number {
    return this.whiteAt ?? this.arrives();
  }
  /** When the first of the stars closing in come, s, as far as is known now (null: none, or they came already). */
  get starsAt(): number | null {
    return this.times === 0 ? this.slit : null;
  }

  /** On by `dt` seconds. */
  step(dt: number): void {
    const { speed } = this.p;
    this.time += dt;
    this.gone += speed * dt;
    this.slitOn();
    const here = new Float64Array(12);
    placeAlong(this.tunnel, this.along, here);
    for (let j = 0; j < 3; j++) {
      this.goes[j] = here[3 + j]!;
      this.travelled[j] = this.travelled[j]! + here[3 + j]! * speed * STARS_PACE * dt;
    }
    this.look(dt);
    if (this.whiteAt !== null || this.time < ENTRY.turnsFrom) return;
    const widens = this.widens;
    const should = speed * this.goneIn(this.time, this.arrives());
    const was = this.left;
    const went = (speed * dt) / widens;
    this.left = Math.max(0, was - went + (should - was) * (1 - Math.exp(-dt / STRETCHES[this.readyAt === null ? 0 : 1])));
    // (So much of the way goes by as it is drawn now.)
    this.along = Math.min(1, this.along + (1 - this.along) * Math.min(1, went / Math.max(1e-3, was)));
    if (this.left * widens < ARRIVAL.at && this.readyAt !== null) this.whiteAt = this.time;
  }

  /** What there is to see now; `frame`: how long a picture shows, s (the wall is drawn out by as much at least, or its folds would seem to stand or go back). */
  view(frame = 1 / 60): TripView {
    const { time, p, since } = this;
    const far = this.left * this.widens;
    ringsOf(this.tunnel, this.where, this.sway, this.seed, this.rings);
    const across = cross(this.ahead, this.up);
    const here = new Float64Array(12);
    placeAlong(this.tunnel, this.along, here);
    const [side, over] = [6, 9].map((o) => [here[o]!, here[o + 1]!, here[o + 2]!] as Vec3) as [Vec3, Vec3];
    const top = unit([dot(this.up, side), dot(this.up, over), 0]);
    const i = ringAt(far);
    const last = [0, 1, 2].map((j) => this.rings[4 * Math.floor(i) + j]! * (1 - (i % 1)) + this.rings[4 * Math.floor(i) + 4 + j]! * (i % 1)) as unknown as Vec3;
    // The tunnel's mouth, coming as fast as its wall goes by (from far away before that: no bend shows so far); nothing of it round the stars; then the bands, from overhead and underfoot on (as fast as the films have them).
    const until = since === null ? Infinity : MOUTH.goes - since / p.slitPace;
    const past = since === null ? 0 : since - SLIT.bands;
    const edge = since === null || past > 4 ? WHOLE : until > 0 ? p.speed * until + 50 * Math.max(0, until - 2) ** 2 : past < 0 ? RINGS.from : -0.8 + 9 * past + 11 * past ** 2;
    const open = since === null || until > 0 ? 0 : 1 - this.closed;
    // Leaning into the bend; a slight tremble, more in the bends (none for who asks for less motion).
    const [cl, sl] = [Math.cos(this.lean), Math.sin(this.lean)];
    const up = [0, 1, 2].map((j) => this.up[j]! * cl + across[j]! * sl) as unknown as Vec3;
    const right = [0, 1, 2].map((j) => across[j]! * cl - this.up[j]! * sl) as unknown as Vec3;
    const shake = this.calm ? 0 : ((p.trembles * Math.PI) / 180) * (0.6 + 0.8 * Math.min(1, Math.abs(this.lean) / 0.3));
    const phase = (this.seed % 97) * 0.37;
    const [dx, dy] = [shake * (0.6 * Math.sin(33.3 * time + phase) + 0.4 * Math.sin(55.9 * time + 2 * phase)), shake * (0.6 * Math.sin(25.8 * time + 3 * phase) + 0.4 * Math.sin(45.9 * time + phase))];
    const ahead = unit([0, 1, 2].map((j) => this.ahead[j]! + right[j]! * dx + up[j]! * dy) as unknown as Vec3);
    // (Aside at first, at the wall going by: then into the tunnel.)
    const aside = (this.calm ? 0 : ASIDE) * (1 - smooth(ENTRY.turnsFrom, ENTRY.turnsTo, time));
    const [c, s] = [Math.cos(aside), Math.sin(aside)];
    this.eye.set([0, 1, 2].map((j) => right[j]! * c + ahead[j]! * s), 0);
    this.eye.set(up, 3);
    this.eye.set([0, 1, 2].map((j) => ahead[j]! * c - right[j]! * s), 6);
    this.level.set(across, 0);
    this.level.set(this.up, 3);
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
      level: this.level,
      lean: this.lean,
      time,
      gone: this.gone,
      left: far,
      travelled: this.travelled,
      goes: this.goes,
      // (Only once it is near: seen from far round the bends, it was a comet beside the tube.)
      light: this.readyAt === null ? 0 : 1 - smooth(14, 30, far),
      seen: this.readyAt === null ? 0 : this.seen,
      end,
      flood: this.readyAt === null ? 0 : 5 * (1 - smooth(ARRIVAL.at, ARRIVAL.from, far)) ** 2,
      // (A long exposure while the eye looks at its wall.)
      drawn: p.speed * Math.max(p.exposure, 1.15 * frame) + (this.calm ? 0 : 1.5 * (1 - smooth(ENTRY.turnsFrom, turnsTo, time))),
      bands: this.lit,
      // (For who asks for less motion, none of it: the white goes straight to the tunnel.)
      picture: this.calm ? 0 : 1 - smooth(drawn, gone, time),
      smear: this.calm ? 0 : smooth(BREAKS, drawn, time),
      closer: Math.exp(RUSHES * Math.min(time, gone)),
      turned: this.calm ? 0 : ASIDE - aside,
      streaks: this.calm ? 0 : smooth(back, drawn, time) * (1 - smooth(turnsTo - 0.4, turnsTo + 0.7, time)),
      specks: this.calm ? 0 : p.specks * smooth(turnsTo - 0.6, turnsTo + 0.4, time) * (1 - 0.6 * open),
      slit: since === null || since < 0 || (since > SLIT.gone && this.closed >= 1) ? -1 : since,
      stream: since === null || since < SLIT.bands ? 0 : p.stream * (1 - this.closed),
      which: ((this.seed + 7919 * this.times) % 1_000_003) * 2,
      edge,
      rim: until > 0 ? smooth(45, 20, edge) : 0,
      open,
      flat: [1 + (MOUTH.wide - 1) * open * smooth(0.3, 2.6, since ?? 0), 1 + (MOUTH.high - 1) * open * smooth(0.3, 2.6, since ?? 0)],
      top: [top[0], top[1]],
      // (The dark between them is their own; then it is the night, clearer than through the tunnel's haze.)
      night: since === null ? 1 : 1 - 0.95 * smooth(-0.4, 0.5, since) * (1 - smooth(3.2, 4.8, since)) + 0.9 * smooth(3.6, 5, since) * (1 - this.closed),
      white: this.whiteAt !== null ? 1 : Math.max(1 - smooth(held, back, time), this.readyAt === null ? 0 : 1 - smooth(ARRIVAL.at, ARRIVAL.at + 2.2, far)),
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
