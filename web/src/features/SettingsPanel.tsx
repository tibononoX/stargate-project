// The settings (the owner's request): a window over the game, opened from the right-hand button column, with a
// tab for each kind: Display (the frame rate limit, lib/frameClock.ts, kept in the browser with the other
// settings, lib/settings.ts; the counter; the performance log and its overlay, features/SessionLogPanel.tsx), Sound
// (the volume, the chat's bell, the planets' soundscapes: lib/ambience/, docs/SOUND_PLAN.md), Your planet (the planet editor, features/PlanetEditor.tsx),
// Experimental (what is still being tried: the character, docs/CHARACTER_PLAN.md) and, for the super admin only, Accounts (who is an admin, features/AccountsPanel.tsx). Esc closes it.
// For admins, a link to the tools (hub/Hub.tsx) in its header.
import { useEffect, useState } from 'react';
import { createPortal } from 'react-dom';
import { DEFAULT_FPS_LIMIT, FPS_LIMITS, evenLimits } from '../lib/settings.ts';
import { screenRate } from '../lib/frameClock.ts';
import { useMe, useStore } from '../lib/store.ts';
import { AccountsPanel } from './AccountsPanel.tsx';
import { canSeeAsPlayer, editedPlanet } from '../lib/rights.ts';
import { PlanetEditor } from './PlanetEditor.tsx';
import { HelpTip } from './HelpTip.tsx';
import { useKeyName } from './useKeyName.ts';
import { VOLUME_STEP, gainOf, sliderPosition, volumeShown } from '../lib/volume.ts';
import { rangeFill } from './rangeFill.ts';
import { useMasterVolume, VolumeSlider } from './VolumeControl.tsx';
import { SessionLogPanel } from './SessionLogPanel.tsx';

const TABS = [
  { key: 'display', label: 'Display' },
  { key: 'sound', label: 'Sound' },
  { key: 'planet', label: 'Your planet' },
  { key: 'experimental', label: 'Experimental' },
  { key: 'accounts', label: 'Accounts' },
] as const;
type Tab = (typeof TABS)[number]['key'];

export function SettingsPanel() {
  const open = useStore((s) => s.ui.panels.settings);
  const close = useStore((s) => s.closePanel);
  const [tab, setTab] = useState<Tab>('display');
  const me = useMe();
  const superAdmin = me?.superAdmin === true;
  const tabs = TABS.filter((t) => t.key !== 'accounts' || superAdmin);
  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') close('settings');
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [open, close]);
  if (!open) return null;

  return createPortal(
    <section className={tab === 'display' || tab === 'sound' || tab === 'experimental' ? 'auth-card settingsWindow' : 'auth-card settingsWindow wide'} role="dialog" aria-label="Settings">
      <header className="settingsHeader">
        <h1>Settings</h1>
        {canSeeAsPlayer(me) && (
          <a className="settingsHub" href="/">
            Tools
          </a>
        )}
        <button type="button" className="closeChat" onClick={() => close('settings')} aria-label="Close the settings">
          X
        </button>
      </header>
      <nav className="settingsTabs" role="tablist">
        {tabs.map((t) => (
          <button key={t.key} type="button" role="tab" aria-selected={tab === t.key} className={tab === t.key ? 'settingsTab active' : 'settingsTab'} onClick={() => setTab(t.key)}>
            {t.label}
          </button>
        ))}
      </nav>
      <div className="settingsBody" role="tabpanel">
        {tab === 'display' ? <DisplaySettings /> : tab === 'sound' ? <SoundSettings /> : tab === 'experimental' ? <ExperimentalSettings /> : tab === 'accounts' && superAdmin ? <AccountsPanel /> : <YourPlanet />}
      </div>
    </section>,
    document.body,
  );
}

function DisplaySettings() {
  const fpsLimit = useStore((s) => s.settings.fpsLimit);
  const fpsCounter = useStore((s) => s.settings.fpsCounter);
  const browserAnimations = useStore((s) => s.settings.browserAnimations);
  const graphicsCard = useStore((s) => s.settings.graphicsCard);
  const setSettings = useStore((s) => s.setSettings);
  // The screen's rate as the game's clock has seen it, and the limits that divide it (each beat then as far from the last).
  const rate = screenRate();
  const even = evenLimits(rate);
  const limits = [...new Set([...FPS_LIMITS.filter((f) => f !== null), ...even, ...(fpsLimit === null ? [] : [fpsLimit])])].sort((a, b) => a - b);
  return (
    <div className="form">
      <label className="settingsRow">
        <span>
          Frame rate limit
          <HelpTip label="Frame rate limit">
            The most frames a second the game draws (the counter in the top left corner shows how many it does). Lower
            spares your graphics card and battery; above your screen&apos;s own rate it changes nothing. The ones marked
            &ldquo;even&rdquo; divide your screen&apos;s rate, so each frame stays on screen as long as the last: the
            smoothest. Others can&apos;t be even (60 on a 144 Hz screen shows each frame for 2 or 3 of its refreshes).
          </HelpTip>
        </span>
        <select value={fpsLimit === null ? 'none' : String(fpsLimit)} onChange={(e) => setSettings({ fpsLimit: e.target.value === 'none' ? null : Number(e.target.value) })}>
          {[...limits, null].map((fps) => (
            <option key={fps ?? 'none'} value={fps === null ? 'none' : String(fps)}>
              {fps === null
                ? 'No limit'
                : `${fps} fps${fps === DEFAULT_FPS_LIMIT ? ' (default)' : ''}${even.includes(fps) ? `, even on your ${rate} Hz screen` : ''}`}
            </option>
          ))}
        </select>
      </label>
      <label className="settingsRow">
        <span>
          Let the browser run the animations
          <HelpTip label="Let the browser run the animations">
            The stars, glows and the land&apos;s small motions (and the rain, snow and embers, if the graphics card
            doesn&apos;t draw them) are then moved by the browser itself, at your screen&apos;s own rate (they no
            longer keep to the limit above; the counter then shows the frames your browser draws). Much lighter for
            the processor in Firefox, a little more work for the graphics card. Worth trying if the game stutters.
          </HelpTip>
        </span>
        <input type="checkbox" checked={browserAnimations} onChange={(e) => setSettings({ browserAnimations: e.target.checked })} />
      </label>
      <label className="settingsRow">
        <span>
          Draw the landscape with the graphics card
          <HelpTip label="Draw the landscape with the graphics card">
            Your graphics card (WebGL2) draws the whole scene, the gate with it: far less work for the browser. Off, or if
            your browser can&apos;t, the browser draws it itself, a simpler picture: the old flat drawing of the gate, no clouds, only a grey sky when it is
            overcast, no aurora, smoke or puddles, no waves on the sea, and a plain grid of symbols for the DHD
            and the SGC&apos;s keyboard.
          </HelpTip>
        </span>
        <input type="checkbox" checked={graphicsCard} onChange={(e) => setSettings({ graphicsCard: e.target.checked })} />
      </label>
      <label className="settingsRow">
        <span>Show the frame rate counter</span>
        <input type="checkbox" checked={fpsCounter} onChange={(e) => setSettings({ fpsCounter: e.target.checked })} />
      </label>
      <SessionLogPanel />
    </div>
  );
}

/**
 * The sound: the master volume (the gate page's slider, which phones don't show: every sound under it), the chat's
 * bell, the soundscapes and their share of the master. Each slider on an audio taper (lib/volume.ts).
 */
function SoundSettings() {
  const { heard } = useMasterVolume();
  const chatSound = useStore((s) => s.settings.chatSound);
  const ambience = useStore((s) => s.settings.ambience);
  const ambienceVolume = useStore((s) => s.settings.ambienceVolume);
  const setSettings = useStore((s) => s.setSettings);
  return (
    <div className="form">
      <label className="settingsRow">
        <span>
          Master volume
          <HelpTip label="Master volume">
            Every sound of the game follows it: the gate&apos;s, the chat&apos;s bell and the planets&apos; ambient
            sound. It moves in steps of loudness, as the ear hears them: halfway is a tenth of the full sound, which
            sounds about a quarter as loud; at the bottom, silence. Muted (the speaker over the gate), it shows 0: move
            it to hear the game again.
          </HelpTip>
        </span>
        <VolumeSlider />
        <output>{volumeShown(heard)} %</output>
      </label>
      <label className="settingsRow">
        <span>Chat notification sound</span>
        <input type="checkbox" checked={chatSound} onChange={(e) => setSettings({ chatSound: e.target.checked })} />
      </label>
      <label className="settingsRow">
        <span>
          The planets&apos; ambient sound
          <HelpTip label="The planets' ambient sound">
            Each planet sounds like the place it is: its wind in what grows there, its rain, its thunder after the
            lightning, the hush of its snow, its waters, its animals; quieter and duller under a thin air, none without air. Made by the game
            in your browser as you listen, from the planet&apos;s own rules: every player there hears the same. With the
            experimental character on, its steps on that ground, its gear and its breath too, and those of the other
            players&apos; near it. Off, only the gate&apos;s own sounds (its DHD&apos;s and the SGC keyboard&apos;s with them) and the
            chat&apos;s bell play.
          </HelpTip>
        </span>
        <input type="checkbox" checked={ambience} onChange={(e) => setSettings({ ambience: e.target.checked })} />
      </label>
      <label className="settingsRow">
        <span>
          Ambient sound volume
          <HelpTip label="Ambient sound volume">
            The planets&apos; ambient sound, under the master volume: at its top as loud as the master lets it, at its
            bottom silent.
          </HelpTip>
        </span>
        <input type="range" className="ui-range" min={0} max={1} step={VOLUME_STEP} value={sliderPosition(ambienceVolume)} style={rangeFill(sliderPosition(ambienceVolume))} disabled={!ambience} onChange={(e) => setSettings({ ambienceVolume: gainOf(e.target.valueAsNumber) })} />
        <output>{volumeShown(ambienceVolume)} %</output>
      </label>
    </div>
  );
}

/** What is still being tried, each off unless turned on. */
function ExperimentalSettings() {
  const character = useStore((s) => s.settings.character);
  const figure = useStore((s) => s.settings.figure);
  const useKey = useKeyName(useStore((s) => s.settings.useKey));
  const graphicsCard = useStore((s) => s.settings.graphicsCard);
  const setSettings = useStore((s) => s.setSettings);
  return (
    <div className="form">
      <p className="settingsNote">Unfinished features you can try. They may change, or go.</p>
      <label className="settingsRow">
        <span>A character to walk about in front of the gate</span>
        <input type="checkbox" checked={character} onChange={(e) => setSettings({ character: e.target.checked })} />
      </label>
      <label className="settingsRow">
        <span>Your character</span>
        <select value={figure} disabled={!character} onChange={(e) => setSettings({ figure: e.target.value === 'woman' ? 'woman' : 'man' })}>
          <option value="man">Man</option>
          <option value="woman">Woman</option>
        </select>
      </label>
      {character && !graphicsCard && <p className="settingsNote">Your character only shows while the graphics card draws the landscape: turn that on under Display.</p>}
      <p className="settingsNote">
        Keyboard: W, A, S, D to run (by the keys&apos; place: Z, Q, S, D on a French keyboard). Tap Left Alt to walk, and again
        to run. Hold Shift to sprint; it ends the walking too. Space to jump (higher if you hold it, and on lighter worlds), C
        to crouch. By the DHD, {useKey} opens it and puts it away.
        <br />
        Climbing: jump facing a platform&apos;s side, or the side of Earth&apos;s ramp, to get up on it; on the ramp, jump at the
        rail to vault it. While you hold on to the rail from outside, go sideways along it, towards it or jump to climb over,
        crouch or go back to let go.
        <br />
        Controller: the left stick to run (tilt it less to go slower, press it to sprint until you let it go), the left bumper to walk
        or run, A or Cross to jump, B or Circle to crouch, X or Square to use the DHD. Press one
        of its buttons first, so that your browser sees it.
        <br />
        Walk into an open event horizon to travel, as a click on it does: you come out at the same place of the other
        gate. You can go a few metres behind the gate, round it or through it while it is empty; walking into an open one from
        behind kills. So does the vortex that bursts out as a gate opens: stand clear of it, or only your boots are left. The players on the same planet who have turned this on see your character, with your name, and you see
        theirs.
      </p>
    </div>
  );
}

function YourPlanet() {
  const me = useMe();
  return <PlanetEditor id={editedPlanet(me, 0)} />;
}
