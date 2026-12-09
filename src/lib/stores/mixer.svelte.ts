// Estado de la conexion y de las entradas (spec 002).

import { errorMessage, mixerClient, type UnlistenFn } from "../mixer-client";
import type { ChannelState, MixerEvent, MixerInfo } from "../types";

class MixerStore {
  connected = $state<MixerInfo | null>(null);
  connecting = $state(false);
  error = $state<string | null>(null);
  channels = $state<ChannelState[]>([]);

  /** Canales que el usuario esta arrastrando (RF-7). */
  #dragging = new Set<number>();
  /** Envio de fader en curso por canal y ultimo valor pendiente. */
  #inFlight = new Set<number>();
  #pending = new Map<number, number>();
  #unlisten: UnlistenFn | null = null;

  async connect(info: MixerInfo): Promise<void> {
    this.connecting = true;
    this.error = null;
    try {
      await mixerClient.connect(info.ip);
      this.#unlisten ??= await mixerClient.onMixerEvent((e) => this.#apply(e));
      this.channels = await mixerClient.getInputChannels();
      this.connected = info;
    } catch (e) {
      this.error = errorMessage(e);
      await this.disconnect();
    } finally {
      this.connecting = false;
    }
  }

  async disconnect(): Promise<void> {
    this.#unlisten?.();
    this.#unlisten = null;
    await mixerClient.disconnect().catch(() => {});
    this.connected = null;
    this.channels = [];
  }

  beginDrag(channel: number): void {
    this.#dragging.add(channel);
  }

  endDrag(channel: number): void {
    this.#dragging.delete(channel);
  }

  /**
   * Actualiza la UI al instante y envia a la mesa. Si ya hay un envio en
   * curso para ese canal, solo se guarda el ultimo valor (sin cola).
   */
  setFader(channel: number, value: number): void {
    const ch = this.#find(channel);
    if (ch) ch.fader = value;
    if (this.#inFlight.has(channel)) {
      this.#pending.set(channel, value);
      return;
    }
    void this.#send(channel, value);
  }

  async toggleMute(channel: number): Promise<void> {
    try {
      const muted = await mixerClient.toggleMute(channel);
      const ch = this.#find(channel);
      if (ch) ch.muted = muted;
    } catch (e) {
      this.error = errorMessage(e);
    }
  }

  async #send(channel: number, value: number): Promise<void> {
    this.#inFlight.add(channel);
    try {
      const db = await mixerClient.setFader(channel, value);
      const ch = this.#find(channel);
      if (ch && ch.fader === value) ch.db = db;
    } catch (e) {
      this.error = errorMessage(e);
    } finally {
      this.#inFlight.delete(channel);
    }
    const next = this.#pending.get(channel);
    if (next !== undefined) {
      this.#pending.delete(channel);
      await this.#send(channel, next);
    }
  }

  #apply(event: MixerEvent): void {
    const ch = this.#find(event.channel);
    if (!ch) return;
    if (event.kind === "fader") {
      if (this.#dragging.has(event.channel)) return;
      ch.fader = event.fader;
      ch.db = event.db;
    } else {
      ch.muted = event.muted;
    }
  }

  #find(channel: number): ChannelState | undefined {
    return this.channels.find((c) => c.channel === channel);
  }
}

export const mixer = new MixerStore();
