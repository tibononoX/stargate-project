// The system's worlds held beside the page's own (docs/ONE_SYSTEM_PLAN.md phases 4 to 6; what is made, held and let go of: systemWorlds.ts): each made by a
// worker of its own, unseen (globe.ts makeAhead), then placed aside and kept (holdAhead), then given a scene of its own on the graphics card (glTrial.ts
// sceneAside), a part of it a beat; its land drawn in the page's world's frame while its own pull does not hold the ship (`others`); its frame the page's
// where it does (`enter`), the world left held in its turn, nothing of either made again.
import type { WeatherKind } from '@stargate/shared';
import { flyerOf } from './flight.ts';
import { aimHeld, flatAt, highestLand, holdAhead, holdOwn, makeAhead, planet, RADIUS, type Ahead, type HeldWorld } from './globe.ts';
import type { OtherWorld, TrialRenderer, TrialView, WorldScene } from './glTrial.ts';
import type { Heavens, V3 } from './heavens.ts';
import { heightAt } from './land.ts';
import { wayOnPlanet } from './otherWorld.ts';
import { placeKept, SEED, within, worldOf, type WorldAsked } from './planet.ts';
import { bodiesOf, craftFrom, latLonUnder, outOfLand, type Body } from './space.ts';
import { detailPx, LAND_PX, stageOf, worldsWanted, type Near, type Stage } from './systemWorlds.ts';
import { airAhead, COLORS, ENV, exposureHere, faceTo, globeAt, heavensFor, homeDust, homeGroundAsk, homeGroundReady, kindAhead, moonGroundsOf, placedAt, skyAt, skyFrom, skyPlaced, type GlobeNow } from './world.ts';

/** A world held: which, its seed (its map's ways are by it), as it is made, then as it is kept; its scene, or what makes it; the sky it was last drawn under. */
export type Held = {
  readonly id: string;
  readonly name: string;
  readonly asked: WorldAsked;
  readonly seed: number;
  readonly ahead: Ahead | null;
  /** Whether its air's light and its land's programs are there, asked for with it. */
  readonly ready: () => boolean;
  world: HeldWorld | null;
  scene: WorldScene | null;
  making: (() => WorldScene | null) | null;
  sky: { at: number; up: V3; sky: ReturnType<typeof skyAt>; globe: GlobeNow } | null;
};
/** The moment the sky is worked out for and how (CameraTrial's clock and weather). */
export type Moment = { beat: number; weather: WeatherKind };
/** Another world's sky is worked out again so often, ms, and as the ship goes so far round it (radians); all in it goes on every beat (skyPlaced). */
const SKY_AGAIN = { after: 500, round: 0.02 } as const;

/** Where a world of the system is come down on, the ship where it is (`at`, from the page's world's middle, in its land's frame): under it, as its ground is turned now. */
export function landUnder(b: Body, at: V3, heavens: Heavens): [latitude: number, longitude: number] | null {
  const from = at.map((c, i) => c - b.at[i]!);
  if (b.kind === 'moon') {
    const ground = moonGroundsOf(heavens).get(b.key);
    return ground ? latLonUnder(from, ground[2], ground[0]) : null;
  }
  const q = heavens.planets.find((p) => p.index === b.index);
  return q ? latLonUnder(from, q.axis, q.meridian) : null;
}

export class HeldWorlds {
  readonly held = new Map<string, Held>();
  constructor(
    private readonly r: TrialRenderer,
    private readonly gateIndex: number,
    private readonly nameOf: (b: Body) => string,
    private readonly note: (what: string, about: Record<string, unknown>) => void = () => undefined,
  ) {}

  /**
   * This beat (`near`: the worlds from where the ship is, systemWorlds.ts worldsNear; `at`: where it is, m, from the page's world's middle in its land's
   * frame): one begun, one placed aside, a part of a scene made, each at most; those past the budget let go of; each aimed where the ship is over it.
   */
  step(near: readonly Near[], at: V3, heavens: Heavens, { beat, weather }: Moment): void {
    const { make, scenes, leave } = worldsWanted(near, [...this.held.values()].map((h) => ({ id: h.id, whole: !!h.world, scene: !!h.scene })));
    for (const id of leave) this.leave(id);
    if (make) this.begin(make, at, heavens);
    for (const h of this.held.values()) {
      // (Its scene let go of past where it is wanted: its world kept, whole.)
      if ((h.scene || h.making) && !scenes.includes(h.id)) this.sceneGone(h);
    }
    for (const n of near) {
      const h = this.held.get(n.id);
      const under = h && landUnder(n.b, at, heavens);
      if (!h || !under) continue;
      const [way, high] = [wayOnPlanet(h.seed, under[0], under[1]), Math.max(0, n.near - 1) * n.b.radius];
      // (Made ahead, its land round its gate comes first, by itself, its heights from there: globe.ts makeAhead.)
      if (h.world) aimHeld(h.world.planet, way, high);
      else h.ahead?.aim(way, high);
    }
    // (One thing a beat: none of it is waited for.)
    for (const h of this.held.values())
      if (!h.world && h.ahead?.ready() && h.ready()) {
        h.world = holdAhead(h.ahead, () => faceTo(planet().place.facing));
        within(h.world, homeGroundAsk);
        return this.note('held', { id: h.id, name: h.name });
      }
    for (const id of scenes) {
      const h = this.held.get(id);
      if (!h?.world || h.scene) continue;
      within(h.world, () => {
        h.making ??= this.r.sceneAside(globeAt(beat, weather));
        h.scene = h.making();
      });
      if (h.scene) h.making = null;
      return;
    }
  }
  private begin({ b, id, near, heading }: Near, at: V3, heavens: Heavens) {
    const under = landUnder(b, at, heavens);
    const gates = b.kind === 'planet' && b.index === this.gateIndex;
    const degrees = (v: number) => Math.round((v * 180_000) / Math.PI) / 1000;
    const asked: WorldAsked = gates || !under ? { body: gates ? null : b.kind === 'moon' ? id : String(b.index), land: null } : { body: b.kind === 'moon' ? id : String(b.index), land: [degrees(under[0]), degrees(under[1])] };
    const [air, land] = [airAhead(asked), this.r.landAhead(kindAhead(asked))];
    this.held.set(id, { id, name: this.nameOf(b), asked, seed: worldOf(asked).seed, ahead: makeAhead(asked), ready: () => air() && land(), world: null, scene: null, making: null, sky: null });
    this.note('approach', { to: id, near, heading, asked });
  }
  private sceneGone(h: Held) {
    const scene = h.scene;
    h.scene = null;
    h.making = null;
    if (scene) this.r.letGo(scene);
  }
  private leave(id: string) {
    const h = this.held.get(id)!;
    this.sceneGone(h);
    (h.world?.leave ?? h.ahead?.stop)?.();
    this.held.delete(id);
    this.note('let go', { id, name: h.name });
  }
  /** All of them let go of, as the page is taken down. */
  dispose() {
    for (const id of [...this.held.keys()]) this.leave(id);
  }

  /** Whether a world's frame may take the ship: held, its scene whole, its own ground baked for its disc (drawn so from far out: world.ts homeGround). */
  whole(id: string): boolean {
    const h = this.held.get(id);
    return !!h?.world && !!h.scene && within(h.world, homeGroundReady);
  }
  /**
   * Over to a world held, its frame the page's from now on (docs/ONE_SYSTEM_PLAN.md phase 6): it placed, its scene the page's, the world left held as `own` in
   * its turn, with its scene. A few milliseconds, nothing made. The ship is the page's to put where it is from there.
   */
  enter(id: string, own: { id: string; name: string }): void {
    const h = this.held.get(id)!;
    const was = exposureHere();
    const world = holdOwn();
    const left: Held = { ...own, asked: world.asked, seed: SEED, ahead: null, ready: () => true, world, scene: null, making: null, sky: null };
    placeKept(h.world!.kept);
    left.scene = this.r.enter(h.scene!, [was, exposureHere()]);
    this.held.delete(id);
    this.held.set(own.id, left);
  }

  /**
   * The worlds whose land is drawn now in the page's world's frame: an airless one near enough, or seen close enough, that its ball no longer is (LAND_PX; a
   * planet's ball is enough wherever another's pull holds the ship, a haze hides its ground: measured, docs/ONE_SYSTEM_PLAN.md), its scene whole. Each seen
   * by the same eye (`eye`: where it is, m, from the page's world's middle in its land's frame, its ways) as it has it.
   */
  others(near: readonly Near[], eye: { at: V3; ahead: V3; up: V3 }, heavens: Heavens, perRadian: number, moment: Moment, now: number): OtherWorld[] {
    return near.flatMap((n) => {
      const h = this.held.get(n.id);
      const { world, scene } = h ?? {};
      if (!h || !world || !scene || n.b.kind !== 'moon') return [];
      const off = Math.hypot(...eye.at.map((c, i) => c - n.b.at[i]!));
      const airless = within(world, () => ENV.atmosphere.pressure <= 0.003);
      if (!airless || detailPx(n.b.radius, off, perRadian, within(world, highestLand) || undefined) < LAND_PX) return [];
      const out = { of: 'home', at: outOfLand(heavens, eye.at.map((c, i) => c - n.b.at[i]!)), ahead: outOfLand(heavens, eye.ahead), up: outOfLand(heavens, eye.up) };
      return [{ id: n.id, off, scene, within: (f) => within(world, f), view: (own) => viewFrom(h, out, own, moment, now) }];
    });
  }

  /** For the debug panel: each held, how it is drawn now, what it has made. */
  told(near: readonly Near[], perRadian: number): { name: string; stage: Stage | null; made: string }[] {
    return [...this.held.values()].map((h) => {
      const n = near.find((x) => x.id === h.id);
      const p = h.ahead?.progress();
      const tiles = (h.world?.planet ?? h.ahead?.made())?.lod.slots.filter(Boolean).length ?? 0;
      return { name: h.name, stage: n ? stageOf(n.b.radius, n.near * n.b.radius, perRadian) : null, made: h.scene ? `its scene, ${tiles} tiles` : h.world ? `held, ${tiles} tiles` : `coming, ${p ? ((performance.now() - p.since) / 1000).toFixed(1) : '0'} s` };
    });
  }
}

/** What a world held draws the page's view as: the same eye from its own middle, under its own sky; nothing of what stands near the eye. In that world (planet.ts within). */
function viewFrom(h: Held, eye: { of: string; at: V3; ahead: V3; up: V3 }, own: TrialView, { beat, weather }: Moment, now: number): TrialView {
  const heavens = heavensFor(beat);
  const f = flyerOf(craftFrom(heavens, bodiesOf(heavens, RADIUS), eye));
  const { x, z } = flatAt(f.up);
  if (!h.sky || now - h.sky.at > SKY_AGAIN.after || Math.hypot(...f.up.map((c, i) => c - h.sky!.up[i]!)) > SKY_AGAIN.round) h.sky = { at: now, up: f.up, sky: skyAt(beat, weather, { up: f.up, was: h.sky?.sky ?? skyAt(beat, weather) }), globe: globeAt(beat, weather) };
  const globe = placedAt(h.sky.globe, beat);
  const ground = Math.max(planet().sea, heightAt(x, z));
  const land = f.up.map((c) => c * (RADIUS + f.y)) as unknown as V3;
  const sky = { ...skyPlaced(h.sky.sky, beat, f.up), ...skyFrom(heavens, land, f.up) };
  return {
    ...own,
    others: undefined,
    rocks: undefined,
    jumper: null,
    model: null,
    skin: null,
    torch: null,
    eye: { x, y: f.y, z, yaw: f.yaw, pitch: f.pitch, roll: f.roll, level: own.eye.level },
    who: { x, y: -9999, z },
    round: { x, y: ground, z },
    aloft: { up: f.up, y: f.y, high: f.y - ground, space: 1, globe },
    globe,
    sky,
    light: sky.light,
    wind: sky.wind,
    colors: COLORS,
    dust: homeDust(),
    origin: null,
  };
}
