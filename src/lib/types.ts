// Espejo de los DTOs de src-tauri/src/dto.rs. Si cambias uno, cambia el otro.

export interface MixerInfo {
  ip: string;
  name: string;
  model: string;
  firmware: string;
}

export interface ChannelState {
  channel: number;
  /** Normalizado 0..1. */
  fader: number;
  /** dB; null = -inf. */
  db: number | null;
  muted: boolean;
}

export type MixerEvent =
  | { kind: "fader"; channel: number; fader: number; db: number | null }
  | { kind: "mute"; channel: number; muted: boolean };
