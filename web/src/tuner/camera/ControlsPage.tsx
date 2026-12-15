// Play in 3D's Options > Controls (docs/jumper-plan/10-flying.md, phase 1; the owner, 2026-12-14: "Make a dedicated keybinding section in the options, move
// keybinds there and add a "Flight" category alongside a "On foot" one. Bindings should be editable, with controller axis selectable (I have a gamepad and a
// virpil hotas to test). It should have editable axis curves, invert setting, deadzone and saturation to fine tune everything (like DCS World has)"). On foot:
// a key each, then the use key, the address book's and the flashlight's (`foot`, kept with the settings as before). Flight: each way of going and turning
// bound to axes and to pairs of keys or buttons, each axis tuned and drawn live; power; how long keys take to give all, how far the mouse goes as a stick.
// The devices connected, live. Kept in this browser (bindsKept.ts).
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { HelpTip } from '../../features/HelpTip.tsx';
import { rangeFill } from '../../features/rangeFill.ts';
import { onBeat } from '../../lib/frameClock.ts';
import { FLIGHT } from './jumperFly.ts';
import { AXES, BUTTONS, LEAVE_HOLD, codeName, deadOf, DEFAULT_BINDS, FOOT, NAMES, WAYS, bindName, deviceName, freed, joined, keysIn, movedAxis, padsNow, pressedButton, rawOf, sourceName, tuned, tuning, type AxisBind, type AxisSource, type Binds, type FlightAxis, type MouseSource, type PadNow, type Press, type Tuning } from './binds.ts';
import { bindsNow, setBinds, useBinds } from './bindsKept.ts';
import { connectHid, hidHere, hidStart, readDirectly } from './hid.ts';

/** What is being bound: a key on foot; an axis, a pair (its first way, then its second), or a press of flight. */
type Asking = { what: 'foot'; action: (typeof FOOT)[number] } | { what: 'axis'; action: FlightAxis } | { what: 'pair'; action: FlightAxis; minus?: Press } | { what: 'press'; action: (typeof BUTTONS)[number] };
/** How far the mouse goes before it is taken as an axis, px. */
const MOUSE_MOVED = 120;

const flightWith = (b: Binds, action: FlightAxis, binds: AxisBind[]): Binds => ({ ...b, axes: { ...b.axes, [action]: binds } });

export function ControlsPage({ foot, others }: { /** The keys kept with the settings: the use key, the address book's, the flashlight's. */ foot: ReactNode; /** Those three keys: none on foot may be one. */ others: readonly string[] }) {
  const b = useBinds();
  const [asking, setAsking] = useState<Asking | null>(null);
  /** A key pressed that another action of the part has: pressed again, it is taken. */
  const [taken, setTaken] = useState<{ code: string; from: string } | null>(null);
  const [open, setOpen] = useState<string | null>(null);

  // (While asking: the next key, the mouse moved far enough, a device's axis moved or its button pressed. Esc, or a click elsewhere, asks no more.)
  useEffect(() => {
    if (!asking) return;
    let before = padsNow();
    let mouse = { x: 0, y: 0 };
    const done = () => {
      setAsking(null);
      setTaken(null);
    };
    const got = (p: Press | AxisSource | MouseSource) => {
      const now = bindsNow();
      if (asking.what === 'axis') {
        if (p.kind !== 'axis' && p.kind !== 'mouse') return;
        setBinds(flightWith(now, asking.action, [...now.axes[asking.action], { kind: 'axis', from: p, tune: tuning({ dead: deadOf(p) }) }]));
        return done();
      }
      if (p.kind === 'axis' || p.kind === 'mouse') return;
      if (asking.what === 'pair') {
        if (!asking.minus) return setAsking({ ...asking, minus: p });
        setBinds(flightWith(now, asking.action, [...now.axes[asking.action], { kind: 'keys', minus: asking.minus, plus: p }]));
        return done();
      }
      if (asking.what === 'press') {
        setBinds({ ...now, buttons: { ...now.buttons, [asking.action]: [...now.buttons[asking.action], p] } });
        return done();
      }
    };
    const key = (e: KeyboardEvent) => {
      // (Before the menu's own Esc, and the game's keys.)
      e.preventDefault();
      e.stopImmediatePropagation();
      if (e.repeat) return;
      if (e.code === 'Escape') return done();
      const now = bindsNow();
      if (asking.what === 'foot') {
        if (others.includes(e.code)) return setTaken({ code: e.code, from: 'the keys below' });
        const had = keysIn(now, 'foot', asking.action).get(e.code);
        // (Another's: pressed again, the two swap.)
        if (had && taken?.code !== e.code) return setTaken({ code: e.code, from: NAMES[had as keyof typeof NAMES] });
        const foot = { ...now.foot, [asking.action]: e.code };
        if (had) foot[had as (typeof FOOT)[number]] = now.foot[asking.action];
        setBinds({ ...now, foot });
        return done();
      }
      if (asking.what === 'axis') return;
      const had = keysIn(now, 'flight', asking.action).get(e.code);
      if (had && taken?.code !== e.code) return setTaken({ code: e.code, from: NAMES[had as keyof typeof NAMES] });
      if (had) setBinds(freed(now, 'flight', e.code, asking.action));
      setTaken(null);
      got({ kind: 'key', code: e.code });
    };
    const moved = (e: MouseEvent) => {
      if (asking.what !== 'axis') return;
      mouse = { x: mouse.x + e.movementX, y: mouse.y + e.movementY };
      if (Math.abs(mouse.x) > MOUSE_MOVED || Math.abs(mouse.y) > MOUSE_MOVED) got({ kind: 'mouse', axis: Math.abs(mouse.x) > Math.abs(mouse.y) ? 'x' : 'y' });
    };
    const stop = onBeat(() => {
      const now = padsNow();
      // (A device read directly tells all of itself at its first report: where it stands then is where it was. A browser's gamepad comes by a press: that press.)
      before = joined(before, now.filter((p) => readDirectly(p.id)));
      const a = asking.what === 'axis' ? movedAxis(before, now) : null;
      if (a) return got(a);
      const p = asking.what === 'pair' || asking.what === 'press' ? pressedButton(before, now) : null;
      if (p) {
        // (Its press taken as the first way: the next one must be pressed anew.)
        before = now;
        got(p);
      }
      before = joined(before, now);
    }, 'binding');
    window.addEventListener('keydown', key, true);
    window.addEventListener('mousemove', moved);
    return () => {
      stop();
      window.removeEventListener('keydown', key, true);
      window.removeEventListener('mousemove', moved);
    };
  }, [asking, taken, others]);

  const ask = (a: Asking) => {
    setTaken(null);
    setAsking(asking && JSON.stringify(asking) === JSON.stringify(a) ? null : a);
  };
  const askingNow = (a: Partial<Asking>) => !!asking && Object.entries(a).every(([k, v]) => (asking as Record<string, unknown>)[k] === v);
  const waiting = (what: string) => (taken ? `${codeName(taken.code)} is ${taken.from}’s: press it again to take it` : what);

  return (
    <>
      <h2 className="camera-controls-part">On foot</h2>
      {FOOT.map((action) => (
        <div key={action} className="camera-menu-key">
          <span>{NAMES[action]}</span>
          <button type="button" aria-label={`${NAMES[action]}: ${codeName(b.foot[action])}`} onClick={() => ask({ what: 'foot', action })}>
            {askingNow({ what: 'foot', action }) ? waiting('Press a key…') : codeName(b.foot[action])}
          </button>
        </div>
      ))}
      {foot}
      <button type="button" onClick={() => setBinds({ ...b, foot: DEFAULT_BINDS.foot })}>
        Reset the keys on foot
      </button>

      <h2 className="camera-controls-part">
        Flight
        <HelpTip label="Flight">
          Flying the puddle jumper, from either pilot’s seat. Each way of going and turning can have axes (a controller’s, a stick’s, a throttle’s, or the
          mouse as a stick) and pairs of keys or buttons, one each way; the strongest of them wins. Click + Axis, then move the axis you want (or the mouse);
          + Keys, then press the key or button for each way in turn. Each axis is tuned: click it. Keys held give all of their way in the time set below,
          and give it back as they are let go, so a tap is a touch. A key another flight action has is taken from it if you press it again. Esc, or a click
          elsewhere, binds nothing. Kept in this browser.
        </HelpTip>
      </h2>
      <label>
        <span>
          Keys to full <output>{b.ramp.toFixed(2)} s</output>
          <HelpTip label="Keys to full">How long a key or a button held takes to give all of its way, and to give it back once let go: 0 at once.</HelpTip>
        </span>
        <input type="range" className="ui-range" min={0} max={1} step={0.05} value={b.ramp} style={rangeFill(b.ramp)} onChange={(e) => setBinds({ ...b, ramp: e.target.valueAsNumber })} />
      </label>
      <label>
        <span>
          Mouse stick <output>{Math.round(b.mouse)} px</output>
          <HelpTip label="Mouse stick">
            The mouse as a stick, for the axes bound to it: how far it goes from the middle of its circle to all of its way. A point in a circle in the middle
            of the view shows where it is, coming back to the middle as it rests (below).
          </HelpTip>
        </span>
        <input type="range" className="ui-range" min={50} max={800} step={10} value={b.mouse} style={rangeFill(b.mouse, 50, 800)} onChange={(e) => setBinds({ ...b, mouse: e.target.valueAsNumber })} />
      </label>
      <label>
        <span>
          Mouse stick returns in <output>{b.recenter ? `${b.recenter.toFixed(1)} s` : 'never'}</output>
          <HelpTip label="Mouse stick returns in">
            In flight, the mouse as a stick comes back to the middle by itself as the mouse rests, most of the way in this time: the jumper stops turning
            once you stop moving the mouse. 0: it stays where you leave it.
          </HelpTip>
        </span>
        <input type="range" className="ui-range" min={0} max={3} step={0.1} value={b.recenter} style={rangeFill(b.recenter, 0, 3)} onChange={(e) => setBinds({ ...b, recenter: e.target.valueAsNumber })} />
      </label>
      {AXES.map((action) => (
        <div key={action} className="camera-controls-action">
          <span className="camera-controls-name">{NAMES[action]}</span>
          {b.axes[action].map((bind, i) => {
            const id = `${action} ${i}`;
            return (
              <div key={id} className="camera-controls-bind">
                <button type="button" aria-expanded={bind.kind === 'axis' ? open === id : undefined} onClick={() => bind.kind === 'axis' && setOpen(open === id ? null : id)} title={bind.kind === 'axis' ? 'Tune it' : `${WAYS[action][0]} / ${WAYS[action][1]}`}>
                  {bindName(bind)}
                </button>
                <button type="button" className="camera-controls-drop" aria-label={`Take ${bindName(bind)} off ${NAMES[action]}`} onClick={() => setBinds(flightWith(b, action, b.axes[action].filter((_, k) => k !== i)))}>
                  ×
                </button>
                {bind.kind === 'axis' && open === id && <Tune bind={bind} throttle={action === 'throttle'} onChange={(tune) => setBinds(flightWith(b, action, b.axes[action].map((x, k) => (k === i ? { ...bind, tune } : x))))} />}
              </div>
            );
          })}
          <div className="camera-controls-add">
            <button type="button" onClick={() => ask({ what: 'axis', action })}>
              {askingNow({ what: 'axis', action }) ? 'Move an axis or the mouse…' : '+ Axis'}
            </button>
            <button type="button" onClick={() => ask({ what: 'pair', action })}>
              {askingNow({ what: 'pair', action }) ? waiting(`${(asking as { minus?: Press }).minus ? WAYS[action][1] : WAYS[action][0]}: press a key or button…`) : '+ Keys'}
            </button>
          </div>
        </div>
      ))}
      {/* (Its reverse only once a throttle has its full range one way.) */}
      {BUTTONS.filter((action) => action !== 'reverse' || b.axes.throttle.some((x) => x.kind === 'axis' && x.tune.full)).map((action) => (
        <div key={action} className="camera-controls-action">
          <span className="camera-controls-name">
            {NAMES[action]}
            <HelpTip label={NAMES[action]}>
              {action === 'power'
                ? 'In either pilot’s seat: its power on, or off. Off in the air, it falls as it was going until it is powered again.'
                : action === 'reverse'
                  ? 'A throttle with its full range one way (Tune it, Full range): ahead, or back, each press, in hover; the HUD says REVERSE while it is back. In flight mode the jumper only goes ahead. Bind a key or a button: none by default.'
                : action === 'mode'
                  ? `In either pilot’s seat, powered: hover, its pods in, its speeds low near the ground; or flight, its pods out (from ${FLIGHT.high.from} m over the land), on ahead at its least speed by itself, faster with its throttle, its speeds growing with its altitude over the sea, alike on every world, up to its world’s orbital speed, never under ${FLIGHT.high.from} m. In flight its throttle is a setting: its keys move it while held and it stays where they leave it; a throttle’s own lever sets it where it stands.`
                : action === 'lights'
                  ? 'In either pilot’s seat, powered: its headlight on, or off. It lights the land ahead of it as his flashlight does, far brighter; his flashlight is out while it is on.'
                  : action === 'ramp'
                    ? 'In either pilot’s seat: its ramp raised, or lowered, as looking at it and pressing the interaction key does.'
                    : action === 'leave'
                      ? `In any seat of it: held ${LEAVE_HOLD} s, you stand up, once it has landed (its key’s mark among the hints fills as you hold it).`
                  : 'Held while flying: the mouse looks round (through his eyes) or round the jumper (the far view), its stick left where it is. Let go, the view comes back ahead.'}
            </HelpTip>
          </span>
          {b.buttons[action].map((p, i) => (
            <div key={i} className="camera-controls-bind">
              <span>{sourceName(p)}</span>
              <button type="button" className="camera-controls-drop" aria-label={`Take ${sourceName(p)} off ${NAMES[action]}`} onClick={() => setBinds({ ...b, buttons: { ...b.buttons, [action]: b.buttons[action].filter((_, k) => k !== i) } })}>
                ×
              </button>
            </div>
          ))}
          <div className="camera-controls-add">
            <button type="button" onClick={() => ask({ what: 'press', action })}>
              {askingNow({ what: 'press', action }) ? waiting('Press a key or button…') : '+ Key or button'}
            </button>
          </div>
        </div>
      ))}
      <button type="button" onClick={() => setBinds({ ...b, axes: DEFAULT_BINDS.axes, buttons: DEFAULT_BINDS.buttons, ramp: DEFAULT_BINDS.ramp, mouse: DEFAULT_BINDS.mouse, recenter: DEFAULT_BINDS.recenter })}>
        Reset flight
      </button>
      <Devices />
    </>
  );
}

/** An axis tuned as DCS World's are, its curve drawn, where the axis is now on it. */
function Tune({ bind, throttle, onChange }: { bind: Extract<AxisBind, { kind: 'axis' }>; /** The throttle's: its full range may be had. */ throttle: boolean; onChange: (t: Tuning) => void }) {
  const t = bind.tune;
  const dot = useRef<SVGCircleElement>(null);
  useEffect(() => {
    if (bind.from.kind === 'mouse') return;
    const source = bind.from;
    return onBeat(() => {
      const raw = rawOf(source, { keys: new Set(), mouse: { x: 0, y: 0 }, pads: padsNow() });
      const out = tuned(raw, t);
      dot.current?.setAttribute('cx', (50 + raw * 50).toFixed(1));
      dot.current?.setAttribute('cy', (50 - out * 50).toFixed(1));
    }, 'tuning');
  }, [bind.from, t]);
  const curve = Array.from({ length: 41 }, (_, i) => {
    const v = i / 20 - 1;
    return `${(50 + v * 50).toFixed(1)},${(50 - tuned(v, { ...t, invert: false }) * 50).toFixed(1)}`;
  }).join(' ');
  const slider = (label: string, key: 'dead' | 'satX' | 'satY' | 'curve', min: number, max: number, help: string) => (
    <label>
      <span>
        {label} <output>{Math.round(t[key] * 100)}</output>
        <HelpTip label={label}>{help}</HelpTip>
      </span>
      <input type="range" className="ui-range" min={min} max={max} step={0.01} value={t[key]} style={rangeFill(t[key], min, max)} onChange={(e) => onChange({ ...t, [key]: e.target.valueAsNumber })} />
    </label>
  );
  return (
    <div className="camera-controls-tune">
      <svg viewBox="0 0 100 100" aria-hidden="true">
        <path d="M0 50H100M50 0V100" />
        <polyline points={curve} />
        <circle ref={dot} cx={50} cy={50} r={3} />
      </svg>
      <div>
        <label className="camera-controls-check">
          <input type="checkbox" checked={t.invert} onChange={(e) => onChange({ ...t, invert: e.target.checked })} />
          <span>
            Invert
            <HelpTip label="Invert">The axis the other way round.</HelpTip>
          </span>
        </label>
        {throttle && (
          <label className="camera-controls-check">
            <input type="checkbox" checked={!!t.full} onChange={(e) => onChange({ ...t, full: e.target.checked })} />
            <span>
              Full range
              <HelpTip label="Full range">
                A throttle&apos;s lever with its whole way one way: none at its bottom, all at its top (its dead zone at the bottom), ahead; Throttle reverse
                (below, once this is on) turns it to back, in hover. In flight mode it sets the throttle where the lever stands.
              </HelpTip>
            </span>
          </label>
        )}
        {slider('Dead zone', 'dead', 0, 0.5, t.full ? 'Nothing near the bottom of its way, as a share of it: a lever pulled right back gives none.' : 'Nothing round the axis’s middle, as a share of its way to its end: a stick’s rest is never quite its middle.')}
        {slider('Saturation X', 'satX', 0.05, 1, 'How far along the axis it gives the most it gives: under 100 the end of its way is reached before the stick’s.')}
        {slider('Saturation Y', 'satY', 0, 1, 'The most it gives, at the end of its way: under 100 never all of it.')}
        {slider('Curve', 'curve', -1, 1, 'Straight at 0; over it soft round the middle for fine control and steep at the ends; under it the other way.')}
      </div>
    </div>
  );
}

/** The devices connected, their axes and buttons as they are: what each one's numbers are, to bind them. */
function Devices() {
  const [pads, setPads] = useState<PadNow[]>([]);
  const [said, setSaid] = useState('');
  useEffect(() => hidStart(), []);
  useEffect(
    () =>
      onBeat(() => {
        const now = padsNow().filter((p) => !p.aside).map((p) => ({ ...p, axes: p.axes.map((v) => Math.round(v * 50) / 50) }));
        setPads((was) => (JSON.stringify(was) === JSON.stringify(now) ? was : now));
      }, 'devices'),
    [],
  );
  return (
    <section className="camera-controls-devices" aria-label="Devices">
      <h2 className="camera-controls-part">
        Devices
        <HelpTip label="Devices">
          The controllers, sticks and throttles the browser sees, their axes and the buttons held, live. A device appears once one of its buttons has been
          pressed since the page opened. A controller laid out as the browser’s standard (an Xbox one) is bound as any such controller.
        </HelpTip>
      </h2>
      {hidHere() && (
        <div className="camera-menu-key">
          <span>
            Read a device directly
            <HelpTip label="Read a device directly">
              The browser shows a stick or a throttle with many buttons only in part (some of its buttons do nothing). Read directly, all of its buttons are
              there by their own numbers, its axes, and each hat as four buttons after them. Click, then pick the device in the browser’s list: it is read
              so from then on, here and each time the page opens. What you bound to it before goes on as it was; the buttons it lacked can be bound now. Chrome,
              Edge and the desktop app.
            </HelpTip>
          </span>
          <button type="button" onClick={() => void connectHid().then((got) => setSaid(got ? '' : 'None picked'))}>
            {said || 'Pick…'}
          </button>
        </div>
      )}
      {pads.length === 0 && <p>None yet: press a button on one.</p>}
      {pads.map((p, k) => (
        <div key={`${p.id} ${k}`} className="camera-controls-device">
          <strong>{p.standard ? `${deviceName(p.id)} (standard)` : deviceName(p.id)}</strong>
          {p.axes.map((v, i) => (
            <div key={i} className="camera-controls-axis">
              <span>Axis {i + 1}</span>
              <meter min={-1} max={1} value={v} />
              <output>{v.toFixed(2)}</output>
            </div>
          ))}
          <p>Buttons held: {p.buttons.flatMap((b, i) => (b.pressed || b.value > 0.5 ? [i + 1] : [])).join(', ') || 'none'}</p>
        </div>
      ))}
    </section>
  );
}
