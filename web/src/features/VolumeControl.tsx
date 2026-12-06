// The game's master volume (Settings > Sound), one control wherever it is (the owner's request, 2026-12-06): over the gate
// page and over the scene viewer's render. A speaker that mutes every sound, left of its slider; muted, the slider shows 0,
// and moving it unmutes; the level said under it, in the middle, only while it is used. The slider on the audio taper
// (lib/volume.ts); all of it kept in this browser (lib/settings.ts).
import type { CSSProperties } from 'react';
import { heardVolume, muteToggled } from '../lib/settings.ts';
import { useStore } from '../lib/store.ts';
import { VOLUME_STEP, gainOf, sliderPosition, volumeShown } from '../lib/volume.ts';
import { rangeFill } from './rangeFill.ts';

/** The master volume as it is heard (0 muted), and how it is set. */
export function useMasterVolume() {
  const heard = useStore((s) => heardVolume(s.settings));
  const setSettings = useStore((s) => s.setSettings);
  return {
    heard,
    set: (volume: number) => setSettings({ volume, muted: false }),
    toggle: () => setSettings(muteToggled(useStore.getState().settings)),
  };
}

/** Its slider. */
export function VolumeSlider() {
  const { heard, set } = useMasterVolume();
  const at = sliderPosition(heard);
  return <input type="range" className="ui-range" aria-label="Master volume" title="Master volume" min={0} max={1} step={VOLUME_STEP} value={at} style={rangeFill(at)} onChange={(e) => set(gainOf(e.target.valueAsNumber))} />;
}

export function VolumeControl({ className = '', style }: { className?: string; style?: CSSProperties }) {
  const { heard, toggle } = useMasterVolume();
  const muted = heard === 0;
  return (
    <div className={`volumeControl ${className}`} style={style}>
      <button type="button" className="volumeMute" onClick={toggle} aria-pressed={muted} aria-label="Mute" title={muted ? 'Unmute' : 'Mute'}>
        <svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
          <path d="M4 9.5v5h3.5L12 18.5v-13L7.5 9.5z" fill="currentColor" />
          <path d={muted ? 'M16 9.5l5 5M21 9.5l-5 5' : 'M15.5 9a4.2 4.2 0 0 1 0 6M18 6.3a8 8 0 0 1 0 11.4'} />
        </svg>
      </button>
      <VolumeSlider />
      <output>{volumeShown(heard)}%</output>
    </div>
  );
}
