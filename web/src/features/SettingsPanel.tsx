// The settings (the owner's request): a window over the game, opened from the right-hand button column, with a
// tab for each kind: Display (the frame rate limit, lib/frameClock.ts, kept in the browser with the other
// settings, lib/settings.ts; the counter; the performance log and its overlay, features/SessionLogPanel.tsx), Sound
// (the volume, the chat's bell, the planets' soundscapes: lib/ambience/, docs/SOUND_PLAN.md), Your planet (the planet editor, features/PlanetEditor.tsx) and, for the super admin
// only, Accounts (who is an admin, features/AccountsPanel.tsx). Esc closes it.
import { useEffect, useState } from 'react';
import { createPortal } from 'react-dom';
import { DEFAULT_FPS_LIMIT, FPS_LIMITS } from '../lib/settings.ts';
import { useMe, useStore } from '../lib/store.ts';
import { AccountsPanel } from './AccountsPanel.tsx';
import { editedPlanet } from '../lib/rights.ts';
import { PlanetEditor } from './PlanetEditor.tsx';
import { HelpTip } from './HelpTip.tsx';
import { VOLUME_STEP, gainOf, sliderPosition, volumeShown } from '../lib/volume.ts';
import { rangeFill } from './rangeFill.ts';
import { SessionLogPanel } from './SessionLogPanel.tsx';

const TABS = [
  { key: 'display', label: 'Display' },
  { key: 'sound', label: 'Sound' },
  { key: 'planet', label: 'Your planet' },
  { key: 'accounts', label: 'Accounts' },
] as const;
type Tab = (typeof TABS)[number]['key'];

export function SettingsPanel() {
  const open = useStore((s) => s.ui.panels.settings);
  const close = useStore((s) => s.closePanel);
  const [tab, setTab] = useState<Tab>('display');
  const superAdmin = useMe()?.superAdmin === true;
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
    <section className={tab === 'display' || tab === 'sound' ? 'auth-card settingsWindow' : 'auth-card settingsWindow wide'} role="dialog" aria-label="Settings">
      <header className="settingsHeader">
        <h1>Settings</h1>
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
        {tab === 'display' ? <DisplaySettings /> : tab === 'sound' ? <SoundSettings /> : tab === 'accounts' && superAdmin ? <AccountsPanel /> : <YourPlanet />}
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
  return (
    <div className="form">
      <label className="settingsRow">
        <span>
          Frame rate limit
          <HelpTip label="Frame rate limit">
            The most frames a second the game draws (the counter in the top left corner shows how many it does). Lower
            spares your graphics card and battery; above your screen&apos;s own rate it changes nothing.
          </HelpTip>
        </span>
        <select value={fpsLimit === null ? 'none' : String(fpsLimit)} onChange={(e) => setSettings({ fpsLimit: e.target.value === 'none' ? null : Number(e.target.value) })}>
          {FPS_LIMITS.map((fps) => (
            <option key={fps ?? 'none'} value={fps === null ? 'none' : String(fps)}>
              {fps === null ? 'No limit' : fps === DEFAULT_FPS_LIMIT ? `${fps} fps (default)` : `${fps} fps`}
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
            The sky (its stars, sun, moons and lights), the land, the sea, the clouds, the aurora, the gas giant and the
            falling rain, snow and embers are drawn by your graphics card (WebGL2), with far less work for the browser.
            Off, the browser draws a plainer landscape itself: no clouds, aurora, smoke or puddles, no waves on the
            sea. If your browser can&apos;t use the graphics card, you get that one anyway.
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
  const volume = useStore((s) => s.settings.volume);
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
            sounds about a quarter as loud; at the bottom, silence.
          </HelpTip>
        </span>
        <input type="range" className="ui-range" min={0} max={1} step={VOLUME_STEP} value={sliderPosition(volume)} style={rangeFill(sliderPosition(volume))} onChange={(e) => setSettings({ volume: gainOf(e.target.valueAsNumber) })} />
        <output>{volumeShown(volume)} %</output>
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
            lightning, the hush of its snow; quieter and duller under a thin air, none without air. Made by the game
            in your browser as you listen, from the planet&apos;s own rules: every player there hears the same. Off,
            only the gate&apos;s own sounds play.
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

function YourPlanet() {
  const me = useMe();
  return <PlanetEditor id={editedPlanet(me, 0)} />;
}
