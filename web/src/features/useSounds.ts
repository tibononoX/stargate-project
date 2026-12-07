// Plays the game's sounds from what the server says: its cues (DHD, chevrons, gate, iris, travel; with another player's
// step through the wormhole, the ripple it makes), the ring roll while the ring turns, the looped wormhole and SGC alarms from the gate's state, and the chat
// notification when an unread count goes up (if the player left it on).
import { useEffect } from 'react';
import { audio } from '../lib/audio.ts';
import { touchHorizon } from '../lib/eventHorizon.ts';
import { onCue } from '../lib/socket.ts';
import { heardVolume } from '../lib/settings.ts';
import { CHAT_NOTIFICATION, cueSound, loopsFor, ringRoll } from '../lib/sounds.ts';
import { currentPlanet, serverNow, useStore } from '../lib/store.ts';

export function useSounds() {
  const gate = useStore((s) => s.world.gate);
  const alarm = useStore((s) => currentPlanet(s)?.alarm ?? false);
  const volume = useStore((s) => heardVolume(s.settings));

  useEffect(() => audio.setVolume(volume), [volume]);

  useEffect(
    () =>
      onCue((cue) => {
        const { planetId, you } = useStore.getState().world;
        if (cue.planetId !== planetId) return;
        audio.play(cueSound(cue.name, cue.n), cue.due === undefined ? cue.delayMs : Math.max(0, cue.due - serverNow()));
        // Another player stepping through: the event horizon ripples where they do.
        if (cue.at && cue.by !== you?.id) touchHorizon(cue.at.x, cue.at.y);
      }),
    [],
  );

  useEffect(() => audio.setLoops(loopsFor(gate, alarm)), [gate, alarm]);
  // The gate's state to the soundscape (its hush, its startle and kawoosh) and to the wormhole's hum (its iris).
  useEffect(() => audio.setGate(gate), [gate]);

  useEffect(() => {
    const roll = ringRoll(gate, serverNow());
    if (roll) audio.playRoll(roll.id, roll.key, roll.durationMs);
    else audio.stopRoll();
  }, [gate]);

  useEffect(
    () =>
      useStore.subscribe((s, prev) => {
        if (!s.settings.chatSound) return;
        if (s.ui.unread.global > prev.ui.unread.global || s.ui.unread.planet > prev.ui.unread.planet) audio.play(CHAT_NOTIFICATION);
      }),
    [],
  );

  // Leaving the gate page (login, signup) silences it.
  useEffect(
    () => () => {
      audio.setLoops([]);
      audio.stopRoll();
      audio.setGate(null);
    },
    [],
  );
}
