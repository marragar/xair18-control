// Estado de la conexion y de las tiras (specs 002 y 012).

import { LatestSender } from "../latest";
import { errorMessage, mixerClient, type UnlistenFn } from "../mixer-client";
import { stripTitle } from "../strips";
import type { ChannelState, MixerEvent, MixerInfo, SendState } from "../types";
import { history } from "./history.svelte";

/** Controles que se arrastran. */
type Control = "fader" | "pan" | "send";

/** Como llamar a cada cosa al deshacerla. */
const FIELD_NAMES = {
  fader: "fader",
  pan: "paneo",
  gain: "ganancia",
  muted: "mute",
  phantom: "48 V",
  name: "nombre",
  color: "color",
};

function sendKey(id: string, bus: number): string {
  return `${id}:${bus}`;
}

class MixerStore {
  connected = $state<MixerInfo | null>(null);
  connecting = $state(false);
  error = $state<string | null>(null);
  channels = $state<ChannelState[]>([]);
  /** Envios ya leidos, por `tira:bus`. Se piden cuando se van a ver. */
  sends = $state<Record<string, SendState>>({});
  /** Sube cada vez que cambia la mesa entera: la pantalla se monta de nuevo. */
  generation = $state(0);

  /** Controles que el usuario esta arrastrando, como `fader:ch1` (RF-7). */
  #dragging = new Set<string>();
  /** Mutes a medio cambiar, por tira. */
  #muting = new Map<string, Promise<void>>();
  #sender = new LatestSender((e) => (this.error = errorMessage(e)));
  #unlisten: UnlistenFn | null = null;

  async connect(info: MixerInfo): Promise<void> {
    this.connecting = true;
    this.error = null;
    try {
      await mixerClient.connect(info.ip);
      this.#unlisten ??= await mixerClient.onMixerEvent((e) => this.#apply(e));
      this.channels = await mixerClient.getStrips();
      // Un objeto nuevo por sesion: los demas stores lo comparan para saber si
      // lo que tienen leido es de antes, tambien al volver a la misma mesa.
      this.connected = { ...info };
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
    this.sends = {};
    history.clear();
  }

  /** Vuelve a leerlo todo, por ejemplo al cargar una escena (spec 043). */
  async refresh(): Promise<void> {
    const session = this.connected;
    const channels = await mixerClient.getStrips();
    if (this.connected !== session) return;
    this.channels = channels;
    this.sends = {};
    this.#dragging.clear();
    this.generation++;
  }

  strip(id: string): ChannelState | undefined {
    return this.channels.find((c) => c.id === id);
  }

  send(id: string, bus: number): SendState | undefined {
    return this.sends[sendKey(id, bus)];
  }

  async loadChannelSends(id: string): Promise<void> {
    await this.#load(() => mixerClient.getChannelSends(id));
  }

  async loadBusSends(bus: number): Promise<void> {
    await this.#load(() => mixerClient.getBusSends(bus));
  }

  async #load(read: () => Promise<SendState[]>): Promise<void> {
    const session = this.connected;
    try {
      const sends = await read();
      // Si entretanto se ha cambiado de mesa, lo leido ya no vale.
      if (this.connected !== session) return;
      for (const send of sends) {
        const key = sendKey(send.id, send.bus);
        if (!this.#dragging.has(`send:${key}`)) this.sends[key] = send;
      }
    } catch (e) {
      this.error = errorMessage(e);
    }
  }

  setSendLevel(id: string, bus: number, value: number): void {
    const key = sendKey(id, bus);
    const send = this.sends[key];
    if (!send) return;
    const before = send.level;
    history.record({
      key: `send:${key}`,
      label: `envío del ${stripTitle(id)} al bus ${bus}`,
      after: value,
      current: () => this.sends[key]?.level,
      restore: () => this.setSendLevel(id, bus, before),
      continuous: true,
    });
    send.level = value;
    void this.#latest(`send:${key}`, async () => {
      const db = await mixerClient.setSendLevel(id, bus, value);
      if (send.level === value) send.db = db;
    });
  }

  async setSendTap(id: string, bus: number, tap: number): Promise<void> {
    const send = this.send(id, bus);
    if (!send) return;
    const before = send.tap;
    const key = `tap:${sendKey(id, bus)}`;
    history.record({
      key,
      label: `punto de envío del ${stripTitle(id)} al bus ${bus}`,
      after: tap,
      current: () => this.send(id, bus)?.tap,
      restore: () => void this.setSendTap(id, bus, before),
    });
    send.tap = tap;
    try {
      await mixerClient.setSendTap(id, bus, tap);
    } catch (e) {
      send.tap = before;
      history.drop(key);
      this.error = errorMessage(e);
    }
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
    if (ch) {
      this.#record(ch, "fader", value, (before) => this.setFader(id, before), true);
      ch.fader = value;
    }
    void this.#latest(`fader:${id}`, async () => {
      const db = await mixerClient.setFader(id, value);
      const strip = this.strip(id);
      if (strip && strip.fader === value) strip.db = db;
    });
  }

  setPan(id: string, value: number): void {
    const ch = this.strip(id);
    if (ch) {
      this.#record(ch, "pan", value, (before) => before !== null && this.setPan(id, before), true);
      ch.pan = value;
    }
    void this.#latest(`pan:${id}`, () => mixerClient.setPan(id, value));
  }

  /**
   * Cambia la pantalla al instante. La mesa lee el mute y lo invierte: dos
   * seguidos van en fila, para que el segundo vea lo que ha hecho el primero.
   */
  async toggleMute(id: string): Promise<void> {
    const strip = this.strip(id);
    if (strip) {
      this.#record(strip, "muted", !strip.muted, () => void this.toggleMute(id));
      strip.muted = !strip.muted;
    }
    const turn = (this.#muting.get(id) ?? Promise.resolve()).then(async () => {
      const last = () => this.#muting.get(id) === turn;
      try {
        const muted = await mixerClient.toggleMute(id);
        if (!last()) return;
        const ch = this.strip(id);
        if (ch) ch.muted = muted;
        history.settle(`muted:${id}`, muted);
      } catch (e) {
        const ch = this.strip(id);
        if (ch) ch.muted = !ch.muted;
        history.drop(`muted:${id}`);
        this.error = errorMessage(e);
      } finally {
        if (last()) this.#muting.delete(id);
      }
    });
    this.#muting.set(id, turn);
    await turn;
  }

  /** Ganancia en dB, dentro de lo que admite la mesa. */
  setGain(id: string, db: number): void {
    const ch = this.strip(id);
    if (!ch || ch.gain === null || Number.isNaN(db)) return;
    const value = Math.min(60, Math.max(-12, db));
    const before = ch.gain;
    this.#record(ch, "gain", value, (gain) => gain !== null && this.setGain(id, gain), true);
    ch.gain = value;
    void this.#latest(`gain:${id}`, async () => {
      try {
        const sent = await mixerClient.setGain(id, value);
        if (ch.gain === value) {
          ch.gain = sent;
          history.settle(`gain:${id}`, sent);
        }
      } catch (e) {
        ch.gain = before;
        history.drop(`gain:${id}`);
        throw e;
      }
    });
  }

  async setPhantom(id: string, on: boolean): Promise<void> {
    this.#recordChoice(id, "phantom", on, (before) => this.setPhantom(id, before === true));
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
    this.#recordChoice(id, "name", name, (before) => this.setName(id, before));
    await this.#optimistic(id, "name", name, () => mixerClient.setName(id, name));
  }

  async setColor(id: string, color: number): Promise<void> {
    this.#recordChoice(id, "color", color, (before) => this.setColor(id, before));
    await this.#optimistic(id, "color", color, () => mixerClient.setColor(id, color));
  }

  /** Apunta un cambio para poder deshacerlo. Se llama antes de hacerlo. */
  #record<K extends keyof typeof FIELD_NAMES>(
    ch: ChannelState,
    key: K,
    after: NonNullable<ChannelState[K]>,
    restore: (before: ChannelState[K]) => void,
    continuous = false,
  ): void {
    const before = ch[key];
    if (before === after) return;
    history.record({
      key: `${key}:${ch.id}`,
      label: `${FIELD_NAMES[key]} del ${stripTitle(ch.id)}`,
      after,
      current: () => this.strip(ch.id)?.[key] ?? undefined,
      restore: () => restore(before),
      continuous,
    });
  }

  #recordChoice<K extends "phantom" | "name" | "color">(
    id: string,
    key: K,
    after: NonNullable<ChannelState[K]>,
    restore: (before: ChannelState[K]) => Promise<void>,
  ): void {
    const ch = this.strip(id);
    if (ch) this.#record(ch, key, after, (before) => void restore(before));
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
      history.drop(`${key}:${id}`);
      this.error = errorMessage(e);
    }
  }

  /** Para controles que se arrastran: sin cola, solo se manda lo ultimo. */
  #latest(key: string, send: () => Promise<void>): Promise<void> {
    return this.#sender.send(key, send);
  }

  #apply(event: MixerEvent): void {
    // Los envios que nadie ha leido todavia se ignoran: se piden al verlos.
    if (event.kind === "send") {
      const key = sendKey(event.id, event.bus);
      const send = this.sends[key];
      if (send && !this.#dragging.has(`send:${key}`)) {
        send.level = event.level;
        send.db = event.db;
      }
      return;
    }
    if (event.kind === "tap") {
      const send = this.send(event.id, event.bus);
      if (send) send.tap = event.tap;
      return;
    }
    if (event.kind === "scene" || event.kind === "scenename") return;
    const ch = this.strip(event.id);
    if (!ch) return;
    switch (event.kind) {
      case "fader":
        if (this.#dragging.has(`fader:${event.id}`)) return;
        ch.fader = event.fader;
        ch.db = event.db;
        break;
      case "mute":
        // Al invertirlo se lee antes: ese aviso trae el valor viejo.
        if (this.#muting.has(event.id)) return;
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
