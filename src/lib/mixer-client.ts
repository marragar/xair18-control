// Unico modulo que habla con el backend (invoke/listen). Los componentes y
// stores nunca llaman a Tauri directamente (CLAUDE.md, regla 6).

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ChannelState, MixerEvent, MixerInfo } from "./types";

export type { UnlistenFn };

const MIXER_EVENT = "mixer-event";

export const mixerClient = {
  discoverMixers(timeoutMs = 2000): Promise<MixerInfo[]> {
    return invoke("discover_mixers", { timeoutMs });
  },

  /** Pregunta a una IP concreta (spec 052). null = no hay mesa alli. */
  findMixer(ip: string, timeoutMs = 2000): Promise<MixerInfo | null> {
    return invoke("find_mixer", { ip, timeoutMs });
  },

  connect(ip: string): Promise<void> {
    return invoke("connect_mixer", { ip });
  },

  disconnect(): Promise<void> {
    return invoke("disconnect_mixer");
  },

  getInputChannels(): Promise<ChannelState[]> {
    return invoke("get_input_channels");
  },

  /** Devuelve los dB resultantes (null = -inf). */
  setFader(channel: number, value: number): Promise<number | null> {
    return invoke("set_fader", { channel, value });
  },

  toggleMute(channel: number): Promise<boolean> {
    return invoke("toggle_mute", { channel });
  },

  onMixerEvent(handler: (event: MixerEvent) => void): Promise<UnlistenFn> {
    return listen<MixerEvent>(MIXER_EVENT, (e) => handler(e.payload));
  },
};

/** Los comandos devuelven el error como string. */
export function errorMessage(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}
