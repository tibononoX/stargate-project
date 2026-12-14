// Play in 3D's gate dialled by hand (the owner's request, 2026-12-12; docs/DHD_PLAN.md, "Used by hand in Play in 3D"), among the canon gates of the address book (gates.ts).
// The game's own rules run here, on the page (../dialler.ts): nothing is sent, nobody else sees it. What they give goes where the server's answers go in
// the game, its store (lib/store.ts: the planets, which one is here, its gate), so that what the game draws from it is the game's own: the address book
// (features/AddressBook.tsx), what is lit on the DHD. Once Play in 3D is played together, the server fills it instead.
import { useEffect, useMemo, useRef, useState } from 'react';
import { api, type Planet } from '../../lib/api.ts';
import { lookOf } from '../../lib/dhd/look.ts';
import { afterPress, dialEnded, planetInfo, pressedSoFar } from '../../lib/state.ts';
import { useStore } from '../../lib/store.ts';
import { Dialler } from '../dialler.ts';
import type { Part } from './dhdUse.ts';
import type { Arrival } from './voyage.ts';
import { KEYS } from './gateWorld.ts';
import { anyGate, canonGates, saidOf, worldOf } from './gates.ts';
import { ENV, GATE, SEED } from './planet.ts';

/** Whoever comes out of a gate finds it open behind them for so long, ms (voyage.ts). */
const OPEN_BEHIND = 6000;

/** `itself`: it dials by itself as it opens (`?dial`); `arrival`: the trip one comes out of its gate from. */
export function useDialling(itself: boolean, arrival: Arrival | null = null) {
  const [dialler, setDialler] = useState<Dialler | null>(null);
  const gate = useStore((s) => s.world.gate);
  const selected = useStore((s) => s.ui.selected);
  /** What is to be said of it, until it is (CameraTrial.tsx). */
  const news = useRef<string | null>(null);

  useEffect(() => {
    let here: Planet = worldOf(SEED, ENV);
    let planets: Planet[] = [here];
    useStore.setState((s) => ({ planets, world: { ...s.world, planetId: here.id } }));
    const d = new Dialler(
      'dhd',
      (now) => {
        const was = useStore.getState().world.gate;
        if (was) news.current = saidOf(was, now, here, planets) ?? news.current;
        useStore.setState((s) => ({ world: { ...s.world, gate: now }, ui: was && dialEnded(was, now) ? { ...s.ui, selected: '' } : s.ui }));
      },
      GATE.poo,
      GATE.address,
    );
    useStore.setState((s) => ({ world: { ...s.world, gate: d.gate } }));
    setDialler(d);
    /** Its wormhole open from where one came: by the address book's own planet, if it has it. */
    const behind = () => {
      if (!arrival) return;
      const { address, poo } = arrival.from;
      const from = planets.find((p) => p !== here && p.address === address);
      d.openFrom(from ? planetInfo(from) : { id: -1, address, poo, dialMode: 'dhd', hasIris: false });
    };
    behind();
    let shuts: ReturnType<typeof setTimeout> | undefined;
    arrival?.onOut(() => (shuts = setTimeout(() => d.shutFrom(), OPEN_BEHIND)));
    let left = false;
    api.planets().then(
      (all) => {
        if (left) return;
        ({ here, planets } = canonGates(all, here));
        useStore.setState((s) => ({ planets, world: { ...s.world, planetId: here.id } }));
        // (A gate that is gone answers nobody, as the server has it. In 3D every world's dials with its DHD, and none has an iris yet.)
        d.among({ ...planetInfo(here), dialMode: 'dhd', hasIris: false }, planets.filter((p) => p !== here && !p.gone).map(planetInfo));
        behind();
        if (itself) d.dial(anyGate(here, planets) ?? undefined);
      },
      () => {
        if (left) return;
        news.current = 'The address book did not come: no gate to dial.';
        // (As it did before there was one: to Abydos.)
        if (itself) d.dial();
      },
    );
    return () => {
      left = true;
      clearTimeout(shuts);
      d.dispose();
    };
  }, [itself, arrival]);

  const look = useMemo(() => lookOf(KEYS, gate, null, selected), [gate, selected]);
  /** The world its wormhole goes to, or comes from. */
  const to = useStore((s) => (gate?.peer == null ? null : (s.planets.find((p) => p.id === gate.peer) ?? null)));
  /** A part of the DHD pressed. */
  const press = (part: Part) => {
    if (!dialler) return;
    if (part === 'dome') return void dialler.red();
    const { glyph } = KEYS[part]!;
    const before = pressedSoFar(dialler.gate, false);
    if (dialler.press(glyph.id).kind === 'done') useStore.getState().setUi((ui) => afterPress(ui, glyph.letter, before, false));
  };
  /** Dialled by itself, to the address picked or to another (the debug's button); shut, or given up. */
  const byItself = () => {
    if (!dialler) return;
    const { planets, world } = useStore.getState();
    const here = planets.find((p) => p.id === world.planetId);
    if (dialler.gate.phase === 'idle') dialler.dial(selected || (here && anyGate(here, planets)) || undefined);
    else dialler.close();
  };
  return { dialler, gate, look, to, news, press, byItself };
}
