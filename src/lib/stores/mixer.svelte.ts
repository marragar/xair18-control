// Estado de la conexion y de las tiras (specs 002 y 012).

import { LatestSender } from "../latest";
import { errorMessage, mixerClient, type UnlistenFn } from "../mixer-client";
import { stripTitle } from "../strips";
import type {
  BusLevel,
  ChannelState,
  FxSendState,
  InsertState,
  MixerEvent,
  MixerInfo,
  Nudge,
  ParamValue,
  SendState,
} from "../types";
import { history } from "./history.svelte";
import { settings } from "./settings.svelte";

/** Controles que se arrastran. */
type Control = "fader" | "pan" | "send" | "fxsend" | "fxparam";

const SHORT_ASSIST = "GainAssist no ha podido compensarlo todo: hay un nivel o un umbral al tope.";
const LOCKED = "Modo concierto: eso está bloqueado. Sal del modo para cambiarlo.";
const NOTICE_MS = 3500;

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
  /** Lo mismo para los envios a efectos, por `tira:efecto` (spec 028). */
  fxSends = $state<Record<string, FxSendState>>({});
  /** Algoritmo de cada procesador, por su numero (spec 036). */
  effects = $state<Record<number, number>>({});
  /** Parametros leidos de cada procesador, por numero (spec 037). */
  fxParams = $state<Record<number, Record<number, ParamValue>>>({});

  /** El insert de cada tira que tiene, ya leido (spec 029). */
  inserts = $state<Record<string, InsertState>>({});

  /** Al soltar lo que se arrastraba, ya enviado (spec 061). */
  onRelease: (id: string) => void = () => {};
  /** Lo que hay que hacer para deshacer un cambio de `id` (spec 061). */
  wrapRestore: (id: string, key: string, restore: () => void) => () => void = (_, __, r) => r;
  /** El arrastre en curso, y cuantos ha habido. */
  #gesture: number | null = null;
  #gestures = 0;
  /** Si el arrastre en curso ha llegado a mover algo. */
  #moved = false;

  /** Aviso de que lo leido en otros stores ya no vale (spec 058). */
  onReread: () => void = () => {};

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
    this.#forgetRead();
    history.clear();
  }

  #forgetRead(): void {
    this.sends = {};
    this.fxSends = {};
    this.effects = {};
    this.fxParams = {};
    this.inserts = {};
  }

  /** Vuelve a leerlo todo, por ejemplo al cargar una escena (spec 043). */
  async refresh(): Promise<void> {
    const session = this.connected;
    const channels = await mixerClient.getStrips();
    if (this.connected !== session) return;
    this.channels = channels;
    this.#forgetRead();
    this.#dragging.clear();
    this.generation++;
  }

  strip(id: string): ChannelState | undefined {
    return this.channels.find((c) => c.id === id);
  }

  send(id: string, bus: number): SendState | undefined {
    return this.sends[sendKey(id, bus)];
  }

  fxSend(id: string, fx: number): FxSendState | undefined {
    return this.fxSends[sendKey(id, fx)];
  }

  async loadChannelFxSends(id: string): Promise<void> {
    await this.#loadFx(() => mixerClient.getChannelFxSends(id));
  }

  async loadFxSends(fx: number): Promise<void> {
    await this.#loadFx(() => mixerClient.getFxSends(fx));
  }

  async #loadFx(read: () => Promise<FxSendState[]>): Promise<void> {
    const session = this.connected;
    try {
      const sends = await read();
      if (this.connected !== session) return;
      for (const send of sends) {
        const key = sendKey(send.id, send.fx);
        if (!this.#dragging.has(`fxsend:${key}`)) this.fxSends[key] = send;
      }
    } catch (e) {
      this.error = errorMessage(e);
    }
  }

  setFxSendLevel(id: string, fx: number, value: number): void {
    const key = sendKey(id, fx);
    const send = this.fxSends[key];
    if (!send) return;
    const before = send.level;
    history.record({
      key: `fxsend:${key}`,
      label: `envío del ${stripTitle(id)} al efecto ${fx}`,
      after: value,
      current: () => this.fxSends[key]?.level,
      restore: this.wrapRestore(id, `fxsend:${key}`, () => this.setFxSendLevel(id, fx, before)),
      continuous: true,
    });
    send.level = value;
    const gesture = this.gesture();
    void this.#latest(`fxsend:${key}`, async () => {
      const db = await mixerClient.setFxSendLevel(id, fx, value, gesture);
      if (send.level === value) send.db = db;
    });
  }

  async setFxSendTap(id: string, fx: number, tap: number): Promise<void> {
    if (this.locked()) return;
    const send = this.fxSend(id, fx);
    if (!send) return;
    const before = send.tap;
    send.tap = tap;
    try {
      await mixerClient.setFxSendTap(id, fx, tap);
    } catch (e) {
      send.tap = before;
      this.error = errorMessage(e);
    }
  }

  async loadEffects(): Promise<void> {
    const session = this.connected;
    try {
      const effects = await mixerClient.getEffects();
      if (this.connected !== session) return;
      for (const { fx, effect } of effects) this.effects[fx] = effect;
    } catch (e) {
      this.error = errorMessage(e);
    }
  }

  async setEffect(fx: number, effect: number): Promise<void> {
    if (this.locked()) return;
    try {
      // Se apunta cuando ya esta mandado: al verlo se piden sus parametros.
      await mixerClient.setEffect(fx, effect);
      this.#loaded(fx, effect);
    } catch (e) {
      this.error = errorMessage(e);
    }
  }

  /** Los parametros del anterior no valen para el algoritmo nuevo. */
  #loaded(fx: number, effect: number): void {
    if (this.effects[fx] === effect) return;
    delete this.fxParams[fx];
    this.effects[fx] = effect;
  }

  async loadEffectParams(fx: number): Promise<void> {
    const session = this.connected;
    const effect = this.effects[fx];
    try {
      const params = await mixerClient.getEffectParams(fx);
      if (this.connected !== session || this.effects[fx] !== effect) return;
      this.fxParams[fx] = Object.fromEntries(params.map((p) => [p.param, p.value]));
    } catch (e) {
      this.error = errorMessage(e);
    }
  }

  /**
   * Spec 082. Poner el delay al tempo es cosa del directo: tambien vale en modo
   * concierto. Devuelve si se ha mandado.
   */
  async setDelayTime(fx: number, param: number, level: number): Promise<boolean> {
    const value: ParamValue = { type: "level", value: level };
    try {
      await mixerClient.setEffectParam(fx, param, value);
    } catch (e) {
      this.error = errorMessage(e);
      return false;
    }
    const params = this.fxParams[fx];
    if (params) params[param] = value;
    return true;
  }

  setEffectParam(fx: number, param: number, value: ParamValue): void {
    if (this.locked()) return;
    const params = this.fxParams[fx];
    if (!params) return;
    params[param] = value;
    void this.#latest(`fxparam:${fx}:${param}`, () => mixerClient.setEffectParam(fx, param, value));
  }

  async loadInserts(): Promise<void> {
    const session = this.connected;
    try {
      const inserts = await mixerClient.getInserts();
      if (this.connected !== session) return;
      for (const insert of inserts) this.inserts[insert.id] = insert;
    } catch (e) {
      this.error = errorMessage(e);
    }
  }

  async setInsertSlot(id: string, slot: number): Promise<void> {
    await this.#setInsert(id, "slot", slot, () => mixerClient.setInsertSlot(id, slot));
  }

  async setInsertOn(id: string, on: boolean): Promise<void> {
    await this.#setInsert(id, "on", on, () => mixerClient.setInsertOn(id, on));
  }

  async #setInsert<K extends "slot" | "on">(
    id: string,
    key: K,
    value: InsertState[K],
    write: () => Promise<void>,
  ): Promise<void> {
    if (this.locked()) return;
    const insert = this.inserts[id];
    if (!insert) return;
    const before = insert[key];
    insert[key] = value;
    try {
      await write();
    } catch (e) {
      insert[key] = before;
      this.error = errorMessage(e);
    }
  }

  /** `id` es la tira impar de la pareja. */
  async setStereoLink(id: string, linked: boolean): Promise<void> {
    if (this.locked()) return;
    const session = this.connected;
    try {
      await mixerClient.setStereoLink(id, linked);
      this.#showLink(id, linked);
      // Al enlazar, la mesa puede copiar ajustes de una tira a otra y no se lo
      // cuenta a quien lo ha pedido: se vuelve a leer todo.
      const channels = await mixerClient.getStrips();
      if (this.connected !== session) return;
      this.channels = channels;
      this.sends = {};
      this.fxSends = {};
      this.inserts = {};
      // El procesado tambien puede haber cambiado, y con el lo que se deshace.
      this.onReread();
      history.clear();
    } catch (e) {
      this.error = errorMessage(e);
    }
  }

  /** El enlace vale para las dos tiras de la pareja. */
  #showLink(odd: string, linked: boolean): void {
    const even = odd.replace(/\d+$/, (n) => String(Number(n) + 1));
    for (const id of [odd, even]) {
      const strip = this.strip(id);
      if (strip) strip.linked = linked;
    }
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

  /** Envios que se han escrito sin pasar por aqui (spec 066). */
  showSends(id: string, levels: BusLevel[]): void {
    for (const { bus, level, db } of levels) {
      const send = this.sends[sendKey(id, bus)];
      if (send) {
        send.level = level;
        send.db = db;
      }
    }
  }

  setSendLevel(id: string, bus: number, value: number): void {
    const key = sendKey(id, bus);
    const send = this.sends[key];
    if (!send) return;
    // Una copia exacta no se toca (spec 060). Aqui y no solo en los mandos,
    // porque a un envio se llega desde varias pantallas.
    if (settings.values.links.some((l) => l.bus === bus && l.mode === "exact")) {
      this.#warn(`El bus ${bus} es una copia. Suelta el enlace en Herramientas para tocarlo.`);
      return;
    }
    const before = send.level;
    history.record({
      key: `send:${key}`,
      label: `envío del ${stripTitle(id)} al bus ${bus}`,
      after: value,
      current: () => this.sends[key]?.level,
      restore: this.wrapRestore(id, `send:${key}`, () => this.setSendLevel(id, bus, before)),
      continuous: true,
    });
    send.level = value;
    const gesture = this.gesture();
    void this.#latest(`send:${key}`, async () => {
      const set = await mixerClient.setSendLevel(id, bus, value, gesture);
      // Si entretanto se ha vuelto a mover, esta respuesta ya no cuenta.
      if (send.level === value) {
        send.level = set.level;
        send.db = set.db;
      }
    });
  }

  /**
   * Spec 073: en concierto no se cambia nada que no sean faders, mutes, solos y
   * envios. Es el unico sitio por el que se escribe, asi que se comprueba aqui
   * ademas de desactivar los controles.
   */
  locked(): boolean {
    if (!settings.values.concert) return false;
    this.#warn(LOCKED);
    return true;
  }

  /** Es un aviso, no un fallo: se quita solo. */
  #warn(message: string): void {
    this.error = message;
    setTimeout(() => {
      if (this.error === message) this.error = null;
    }, NOTICE_MS);
  }

  /** Spec 100. `null` si no se ha podido. */
  async moreOfMe(bus: number, own: string[], up: boolean): Promise<Nudge | null> {
    try {
      const nudge = await mixerClient.moreOfMe(bus, own, up);
      for (const { id, level, db } of nudge.sends) {
        const send = this.sends[sendKey(id, bus)];
        if (send && !this.#dragging.has(`send:${sendKey(id, bus)}`)) {
          send.level = level;
          send.db = db;
        }
      }
      this.error = null;
      return nudge;
    } catch (e) {
      this.error = errorMessage(e);
      return null;
    }
  }

  async setSendTap(id: string, bus: number, tap: number): Promise<void> {
    if (this.locked()) return;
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
    this.#gesture ??= ++this.#gestures;
  }

  endDrag(control: Control, id: string): void {
    const key = `${control}:${id}`;
    if (!this.#dragging.delete(key)) return;
    this.#gesture = null;
    if (!this.#moved) return;
    this.#moved = false;
    void this.idle(key).then(() => this.onRelease(id.split(":")[0]));
  }

  /** Cuando no quede nada de este control por enviar. */
  idle(key: string): Promise<void> {
    return this.#sender.idle(key);
  }

  /** Lo que no se arrastra (una flecha, un doble toque) es un gesto por vez. */
  gesture(): number {
    if (this.#gesture !== null) this.#moved = true;
    return this.#gesture ?? ++this.#gestures;
  }

  /** Actualiza la UI al instante y envia a la mesa. */
  setFader(id: string, value: number): void {
    const ch = this.strip(id);
    if (ch) {
      const before = ch.fader;
      // Ahora, que es cuando se sabe con quien se esta moviendo.
      const restore = this.wrapRestore(id, `fader:${id}`, () => this.setFader(id, before));
      this.#record(ch, "fader", value, restore, true);
      ch.fader = value;
    }
    const gesture = this.gesture();
    void this.#latest(`fader:${id}`, async () => {
      const db = await mixerClient.setFader(id, value, gesture);
      const strip = this.strip(id);
      if (strip && strip.fader === value) strip.db = db;
    });
  }

  setPan(id: string, value: number): void {
    if (this.locked()) return;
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
    if (this.locked()) return;
    const ch = this.strip(id);
    if (!ch || ch.gain === null || Number.isNaN(db)) return;
    const value = Math.min(60, Math.max(-12, db));
    const before = ch.gain;
    this.#record(ch, "gain", value, (gain) => gain !== null && this.setGain(id, gain), true);
    ch.gain = value;
    void this.#latest(`gain:${id}`, async () => {
      try {
        const sent = await mixerClient.setGain(id, value, settings.values.gainAssist);
        if (ch.gain === value) {
          ch.gain = sent.db;
          history.settle(`gain:${id}`, sent.db);
        }
        if (sent.short) this.#warn(SHORT_ASSIST);
      } catch (e) {
        ch.gain = before;
        history.drop(`gain:${id}`);
        throw e;
      }
    });
  }

  async setPhantom(id: string, on: boolean): Promise<void> {
    if (this.locked()) return;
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
    if (this.locked()) return;
    this.#recordChoice(id, "name", name, (before) => this.setName(id, before));
    await this.#optimistic(id, "name", name, () => mixerClient.setName(id, name));
  }

  async setColor(id: string, color: number): Promise<void> {
    if (this.locked()) return;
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
    if (event.kind === "insertslot") {
      const insert = this.inserts[event.id];
      if (insert) insert.slot = event.slot;
      return;
    }
    if (event.kind === "inserton") {
      const insert = this.inserts[event.id];
      if (insert) insert.on = event.on;
      return;
    }
    if (event.kind === "fxtype") {
      this.#loaded(event.fx, event.effect);
      return;
    }
    if (event.kind === "fxparam") {
      const params = this.fxParams[event.fx];
      if (params && !this.#dragging.has(`fxparam:${event.fx}:${event.param}`)) {
        params[event.param] = event.value;
      }
      return;
    }
    if (event.kind === "fxsend") {
      const key = sendKey(event.id, event.fx);
      const send = this.fxSends[key];
      if (send && !this.#dragging.has(`fxsend:${key}`)) {
        send.level = event.level;
        send.db = event.db;
      }
      return;
    }
    if (event.kind === "fxtap") {
      const send = this.fxSend(event.id, event.fx);
      if (send) send.tap = event.tap;
      return;
    }
    // Las salidas las lleva su propio store.
    if (event.kind === "route") return;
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
      case "link":
        // El aviso llega con la tira impar.
        this.#showLink(event.id, event.linked);
        break;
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
