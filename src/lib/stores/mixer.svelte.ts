// Estado de la conexion y de las tiras (specs 002 y 012).

import { errorMessage, mixerClient, type UnlistenFn } from "../mixer-client";
import type { ChannelState, MixerEvent, MixerInfo } from "../types";

/** Controles que se arrastran. */
type Control = "fader" | "pan";

class MixerStore {
  connected = $state<MixerInfo | null>(null);
  connecting = $state(false);
  error = $state<string | null>(null);
  channels = $state<ChannelState[]>([]);

  /** Controles que el usuario esta arrastrando, como `fader:ch1` (RF-7). */
  #dragging = new Set<string>();
  /** Envios continuos en curso por clave y ultimo envio pendiente. */
  #inFlight = new Set<string>();
  #pending = new Map<string, () => Promise<void>>();
  #unlisten: UnlistenFn | null = null;

  async connect(info: MixerInfo): Promise<void> {
    this.connecting = true;
    this.error = null;
    try {
      await mixerClient.connect(info.ip);
      this.#unlisten ??= await mixerClient.onMixerEvent((e) => this.#apply(e));
      this.channels = await mixerClient.getStrips();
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

  strip(id: string): ChannelState | undefined {
    return this.channels.find((c) => c.id === id);
  }

  beginDrag(control: Control, id: string): void {
    this.#dragging.add(`${control}:${id}`);
  }

  endDrag(control: Control, id: string): void {
    this.#dragging.delete(`${control}:${id}`);
  }

  /** Actualiza la UI al instante y envia a la mesa. */
  setFader(id: string, value: number): void {
    const ch = this.strip(id);
    if (ch) ch.fader = value;
    void this.#latest(`fader:${id}`, async () => {
      const db = await mixerClient.setFader(id, value);
      const strip = this.strip(id);
      if (strip && strip.fader === value) strip.db = db;
    });
  }

  setPan(id: string, value: number): void {
    const ch = this.strip(id);
    if (ch) ch.pan = value;
    void this.#latest(`pan:${id}`, () => mixerClient.setPan(id, value));
  }

  async toggleMute(id: string): Promise<void> {
    try {
      const muted = await mixerClient.toggleMute(id);
      const ch = this.strip(id);
      if (ch) ch.muted = muted;
    } catch (e) {
      this.error = errorMessage(e);
    }
  }

  /** Ganancia en dB, dentro de lo que admite la mesa. */
  setGain(id: string, db: number): void {
    const ch = this.strip(id);
    if (!ch || ch.gain === null || Number.isNaN(db)) return;
    const value = Math.min(60, Math.max(-12, db));
    const before = ch.gain;
    ch.gain = value;
    void this.#latest(`gain:${id}`, async () => {
      try {
        const sent = await mixerClient.setGain(id, value);
        if (ch.gain === value) ch.gain = sent;
      } catch (e) {
        ch.gain = before;
        throw e;
      }
    });
  }

  async setPhantom(id: string, on: boolean): Promise<void> {
    await this.#optimistic(id, "phantom", on, () => mixerClient.setPhantom(id, on));
  }

  async toggleSolo(id: string): Promise<void> {
    const on = !this.strip(id)?.solo;
    await this.#optimistic(id, "solo", on, () => mixerClient.setSolo(id, on));
  }

  /** Tiras con el solo puesto. */
  get solos(): number {
    return this.channels.filter((c) => c.solo).length;
  }

  async clearSolos(): Promise<void> {
    try {
      await mixerClient.clearSolos();
      for (const ch of this.channels) if (ch.solo) ch.solo = false;
    } catch (e) {
      this.error = errorMessage(e);
    }
  }

  async setName(id: string, name: string): Promise<void> {
    await this.#optimistic(id, "name", name, () => mixerClient.setName(id, name));
  }

  async setColor(id: string, color: number): Promise<void> {
    await this.#optimistic(id, "color", color, () => mixerClient.setColor(id, color));
  }

  /** Cambia la pantalla y, si la mesa no lo acepta, vuelve atras. */
  async #optimistic<K extends keyof ChannelState>(
    id: string,
    key: K,
    value: ChannelState[K],
    send: () => Promise<void>,
  ): Promise<void> {
    const ch = this.strip(id);
    if (!ch) return;
    const before = ch[key];
    ch[key] = value;
    try {
      await send();
    } catch (e) {
      ch[key] = before;
      this.error = errorMessage(e);
    }
  }

  /**
   * Para controles que se arrastran: si ya hay un envio en curso con la misma
   * clave, solo se guarda el ultimo (sin cola).
   */
  async #latest(key: string, send: () => Promise<void>): Promise<void> {
    if (this.#inFlight.has(key)) {
      this.#pending.set(key, send);
      return;
    }
    this.#inFlight.add(key);
    try {
      await send();
    } catch (e) {
      this.error = errorMessage(e);
    } finally {
      this.#inFlight.delete(key);
    }
    const next = this.#pending.get(key);
    if (next) {
      this.#pending.delete(key);
      await this.#latest(key, next);
    }
  }

  #apply(event: MixerEvent): void {
    const ch = this.strip(event.id);
    if (!ch) return;
    switch (event.kind) {
      case "fader":
        if (this.#dragging.has(`fader:${event.id}`)) return;
        ch.fader = event.fader;
        ch.db = event.db;
        break;
      case "mute":
        ch.muted = event.muted;
        break;
      case "link": {
        // El aviso llega con el bus impar; vale para los dos.
        const even = this.strip(`bus${Number(event.id.slice(3)) + 1}`);
        ch.linked = event.linked;
        if (even) even.linked = event.linked;
        break;
      }
      case "gain":
        // Con el routing cambiado el aviso es de un previo que no es de la tira.
        if (ch.gain !== null) ch.gain = event.gain;
        break;
      case "phantom":
        if (ch.phantom !== null) ch.phantom = event.on;
        break;
      case "solo":
        ch.solo = event.on;
        break;
      case "name":
        ch.name = event.name;
        break;
      case "color":
        ch.color = event.color;
        break;
      case "pan":
        if (this.#dragging.has(`pan:${event.id}`)) return;
        ch.pan = event.pan;
        break;
    }
  }
}

export const mixer = new MixerStore();
