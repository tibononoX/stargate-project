// The other players' characters on this planet (lib/character/others.ts), each a layer of the scene's canvas as one's own is
// (features/CharacterLayer.tsx), in order of depth among them, his player's name over his head. For those who have
// theirs on; the server says who and what they do.
import { useEffect, useRef, useSyncExternalStore, type RefObject } from 'react';
import { pointOf } from '../lib/character/anim/body.ts';
import { bodyLeft } from '../lib/character/boots.ts';
import { PersonRenderer } from '../lib/character/glPerson.ts';
import { modelFor } from '../lib/character/models.ts';
import { BONE } from '../lib/character/rig/skeleton.ts';
import { wayOf, type CharacterGate } from '../lib/character/crossing.ts';
import { boundless, isBehind, seen, type Ground } from '../lib/character/ground.ts';
import { onOthers, otherAt, otherIds, otherMoved, otherNews, otherTold, type Other } from '../lib/character/others.ts';
import { HORIZON_RADIUS, shineOn, type Shine } from '../lib/gateShine.ts';
import { useStore, serverNow } from '../lib/store.ts';
import { ROLE_CLASS } from './Chat.tsx';
import { cast, characterLight, lightKey, uncast, type Casters, type CharacterAir, type CharacterSun } from '../lib/character/light.ts';
import { lookFor, tellCues, type Around } from './CharacterLayer.tsx';
import { useGlCanvas } from './useGlCanvas.ts';

/** The planet as one's own character has it now. */
export type Surroundings = { ground: Ground; through: CharacterGate; gravity: number; light: { r: number; g: number; b: number } | null; air: CharacterAir | null; sun: CharacterSun | null; shine: Shine | null; flicker: RefObject<number>; around: Around; burst: RefObject<number> };

/** Longer than this between two beats (the page was hidden): he is put where he is by then, s. */
const LONGEST = 0.25;
const BREATH = 90;
/** His name, this far over his head, m. */
const NAME_UP = 0.16;

/** Each stands about in their own way. */
const seedOf = (id: string) => [...id].reduce((s, c) => (Math.imul(s, 31) + c.charCodeAt(0)) >>> 0, 7);

export function OtherCharacters({ here, casters, onLost }: { here: RefObject<Surroundings>; casters: RefObject<Casters>; onLost?: () => void }) {
  const ids = useSyncExternalStore(onOthers, otherIds);
  return ids.map((id) => <OtherCharacter key={id} id={id} here={here} casters={casters} {...(onLost ? { onLost } : {})} />);
}

function OtherCharacter({ id, here, casters, onLost }: { id: string; here: RefObject<Surroundings>; casters: RefObject<Casters>; onLost?: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  const tag = useRef<HTMLSpanElement>(null);
  const player = useStore((s) => s.world.players.find((p) => p.id === id));
  const him = useRef<{ o: Other; news: number; from: Ground; free: Ground; last: number; by: PersonRenderer; drawn: number; key: string } | null>(null);
  useGlCanvas(
    holder,
    PersonRenderer.create,
    (r, now) => {
      const l = here.current;
      const news = otherNews(id);
      const model = news && modelFor(news.state.figure);
      if (!model) return;
      const g = l.ground;
      let h = him.current;
      // The vortex has him.
      if (h && news.caught !== undefined) {
        const left = bodyLeft(now - news.caught);
        r.fade(left);
        if (tag.current) tag.current.style.visibility = 'hidden';
        if (left === 0) uncast(casters.current, id);
        him.current = { ...h, last: now };
        return;
      }
      r.fade(1);
      const free = h?.from === g ? h.free : boundless(g);
      const dt = h ? Math.max(0, (now - h.last) / 1000) : 0;
      if (!h || dt > LONGEST) h = { o: otherAt(news.state, free, model, seedOf(id)), news: news.news, from: g, free, last: now, by: r, drawn: -Infinity, key: '' };
      else if (h.news !== news.news) h = { ...h, o: otherTold(h.o, news.state, free, model), news: news.news };
      const still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
      const o = otherMoved(h.o, free, g, dt > LONGEST ? 0 : dt, l.gravity, wayOf(l.through), still, { ...l.around, burst: (now - l.burst.current) / 1000, look: lookFor(l.through, h.o.m, casters.current, id) });
      const m = o.shown;
      if (dt > 0 && dt <= LONGEST) tellCues(o.w, m, g, l.around, id, news.state.figure);
      const lit = characterLight(l.light, l.air, l.sun, g.eye.distance - m.z, shineOn(l.shine, m, l.flicker.current, serverNow()));
      const key = [m.x, m.y, m.z, m.facing].map((v) => v.toFixed(3)).join() + lightKey(lit, l.through.filled);
      let drawn = h.by === r && h.from === g ? h.drawn : -Infinity;
      if (!o.w.atRest || key !== h.key || drawn === -Infinity || (!still && now - drawn >= BREATH)) {
        const done = r.draw({ model, skin: o.w.skin, ground: { x: m.x, y: g.earth(m.x, m.z), z: m.z }, eye: g.eye, view: g.view, dpr: window.devicePixelRatio || 1, cover: g.cover, light: lit, filled: l.through.filled });
        drawn = done ? now : -Infinity;
        cast(casters.current, id, { model, skin: o.w.skin, at: m, facing: m.facing });
        if (tag.current) {
          const [x, y, z] = pointOf(o.w, BONE.head, [0, 1.8 + NAME_UP, 0]);
          const at = seen(g.eye, { x, y, z });
          // (None once he is through the gate, or while its event horizon or its iris hides him behind it.)
          tag.current.style.visibility = done && !(l.through.filled && m.z < 0 && (!isBehind(m) || Math.abs(x) < HORIZON_RADIUS)) ? 'visible' : 'hidden';
          tag.current.style.transform = `translate(${at.x.toFixed(1)}px, ${at.y.toFixed(1)}px) translate(-50%, -100%)`;
        }
      }
      him.current = { o, news: h.news, from: g, free, last: now, by: r, drawn, key };
    },
    'other characters',
    onLost,
  );
  useEffect(() => () => uncast(casters.current, id), [casters, id]);
  return (
    <>
      <div ref={holder} className="scene-layer scene-character" aria-hidden="true" />
      <span ref={tag} className={`characterName ${player ? ROLE_CLASS[player.role] : ''}`} style={{ visibility: 'hidden' }}>
        {player?.name}
      </span>
    </>
  );
}
