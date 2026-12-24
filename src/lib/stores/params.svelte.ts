// Parametros de procesado de las tiras (spec 022). Se leen al ir a verlos.

import { LatestSender } from "../latest";
import { blockOf } from "../presets";
import { errorMessage, mixerClient, type UnlistenFn } from "../mixer-client";
import type { MixerEvent, MixerInfo, ParamBlock, Setting } from "../types";
import { stripTitle } from "../strips";
import { history, type Change } from "./history.svelte";
import { mixer } from "./mixer.svelte";

/** Como llamar a cada bloque al deshacer. */
const BLOCK_NAMES: Record<string, string> = {
  lowcut: "low-cut",
  usb: "trim de USB",
  "usb.input": "fuente de entrada",
  polarity: "polaridad",
  gate: "gate",
  comp: "compresor",
  eq: "EQ",
  geq: "EQ gráfico",
  automix: "automezcla",
};

function keyOf(id: string, param: string): string {
  return `${id}:${param}`;
}

/** Lo que puede variar una posicion por el redondeo de la mesa. */
const TOLERANCE = 0.0075;
const APPLY_ATTEMPTS = 3;

class ParamsStore {
  /** Aviso con lo leido de una tira, por si hay que recordarlo (spec 074). */
  onFirstRead: (id: string, settings: Setting[]) => void = () => {};
  #resetListeners: (() => void)[] = [];
  /** Lo ya leido, por `tira:parametro`. */
  #values = $state<Record<string, Setting>>({});
  /** Lo ultimo que se sabe que tiene la mesa, para volver atras si falla. */
  #confirmed = new Map<string, Setting>();
  #dragging = new Set<string>();
  /** Turno del ultimo cambio de cada parametro, de aqui o de la mesa. */
  #changed = new Map<string, number>();
  #turn = 0;
  /** Lecturas en fila: la mesa descarta las consultas en rafaga. */
  #reading: Promise<void> = Promise.resolve();
  #session: MixerInfo | null = null;
  /** Sube cada vez que se olvida lo leido. */
  #epoch = 0;
  #listening: Promise<UnlistenFn> | null = null;
  #sender = new LatestSender((e) => (mixer.error = errorMessage(e)));

  constructor() {
    mixer.onReread = () => this.reset();
  }

  /** Olvida lo leido: la mesa ha cambiado entera. */
  reset(): void {
    this.#epoch++;
    this.#values = {};
    this.#confirmed.clear();
    this.#changed.clear();
    this.#dragging.clear();
    for (const listener of this.#resetListeners) listener();
  }

  onReset(listener: () => void): void {
    this.#resetListeners.push(listener);
  }

  get(id: string, param: string): Setting | undefined {
    return this.#values[keyOf(id, param)];
  }

  /** Todo lo leido de una tira. */
  of(id: string): Setting[] {
    const prefix = keyOf(id, "");
    return Object.keys(this.#values)
      .filter((key) => key.startsWith(prefix))
      .map((key) => this.#values[key]);
  }

  /** Los parametros de `values` que ahora tienen otro valor. */
  differences(id: string, values: Record<string, number>): string[] {
    return Object.keys(values).filter((param) => {
      const now = this.get(id, param);
      if (!now || now.value === values[param]) return false;
      // Un paso de la mesa: en lo logaritmico, relativo al valor.
      const logarithmic = /\.(freq|q|hold|release)$/.test(param);
      const apart = logarithmic
        ? Math.abs(Math.log(values[param] / now.value) / Math.log(now.max / now.min))
        : Math.abs(values[param] - now.value) / (now.max - now.min);
      return apart > (logarithmic ? TOLERANCE : 0.001);
    });
  }

  /** Lee los bloques que falten. */
  async ensure(id: string, blocks: ParamBlock[]): Promise<void> {
    const known = new Set(this.of(id).map((s) => blockOf(s.param)));
    for (const block of blocks) if (!known.has(block)) this.load(id, block);
    await this.#reading;
  }

  /**
   * Deja una tira con esos valores, como un solo cambio. La mesa no confirma y
   * puede perder mensajes: se vuelve a leer y se repite lo que falte. `extra` es otro cambio que se deshace a
   * la vez.
   */
  async apply(
    id: string,
    values: Record<string, number>,
    label: string,
    extra?: Change,
  ): Promise<void> {
    await this.applyMany({ [id]: values }, label, extra);
  }

  /** Como `apply`, con varias tiras a la vez. Si ha llegado todo. */
  async applyMany(
    wanted: Record<string, Record<string, number>>,
    label: string,
    extra?: Change,
  ): Promise<boolean> {
    if (mixer.locked()) return false;
    const ids = Object.keys(wanted);
    await Promise.all(
      ids.map((id) => {
        const blocks = new Set(Object.keys(wanted[id]).map(blockOf));
        return this.ensure(id, [...blocks].filter((b) => b !== undefined));
      }),
    );
    const pending = () =>
      ids.flatMap((id) => this.differences(id, wanted[id]).map((param) => ({ id, param })));
    let missing = pending();
    if (!missing.length) return true;
    // El aviso de un intento anterior ya no vale.
    mixer.error = null;
    const session = mixer.connected;
    for (let attempt = 0; attempt < APPLY_ATTEMPTS && missing.length; attempt++) {
      const sent: Promise<void>[] = [];
      const send = () => {
        for (const { id, param } of missing) sent.push(this.set(id, param, wanted[id][param]));
      };
      if (attempt > 0) history.quietly(send);
      else {
        history.group(`apply:${++this.#turn}`, label, () => {
          if (extra) history.record(extra);
          send();
        });
      }
      await Promise.all(sent);
      // Cada bloque de cada tira, una vez.
      const again = new Map<string, [string, ParamBlock]>();
      for (const { id, param } of missing) {
        const block = blockOf(param);
        if (block) again.set(`${id}:${block}`, [id, block]);
      }
      for (const [id, block] of again.values()) this.load(id, block);
      await this.#reading;
      if (mixer.connected !== session) return false;
      missing = pending();
    }
    if (missing.length) mixer.error = "No todo ha llegado a la mesa. Vuelve a intentarlo.";
    return !missing.length;
  }

  /** Lee un bloque. Devuelve como desistir si ya no se va a ver. */
  load(id: string, block: ParamBlock): () => void {
    let wanted = true;
    this.#reading = this.#reading.then(() => (wanted ? this.#read(id, block) : undefined));
    return () => (wanted = false);
  }

  async #read(id: string, block: ParamBlock): Promise<void> {
    this.#listening ??= mixerClient.onMixerEvent((e) => this.#apply(e));
    if (this.#session !== mixer.connected) {
      this.#session = mixer.connected;
      this.reset();
    }
    const epoch = this.#epoch;
    const started = this.#turn;
    try {
      const settings = await mixerClient.getParams(id, block);
      // Si entretanto se ha cambiado de mesa o de escena, lo leido ya no vale.
      if (mixer.connected !== this.#session || epoch !== this.#epoch) return;
      for (const setting of settings) {
        // Si ha cambiado mientras se leia, lo leido puede ser lo de antes.
        const changed = this.#changed.get(keyOf(id, setting.param)) ?? 0;
        if (changed <= started) this.#received(id, setting);
      }
      this.onFirstRead(id, settings);
    } catch (e) {
      mixer.error = errorMessage(e);
    }
  }

  /** Valor en su unidad; fuera de rango se queda en el extremo. */
  async set(id: string, param: string, value: number): Promise<void> {
    const now = this.get(id, param);
    if (!now || Number.isNaN(value) || mixer.locked()) return;
    const next = Math.min(now.max, Math.max(now.min, value));
    if (next === now.value) return;
    this.#record(id, now);
    now.value = next;
    await this.#send(id, param, () => mixerClient.setParam(id, param, next));
  }

  /** Al arrastrar: posicion 0..1. */
  setPosition(id: string, param: string, position: number): void {
    const now = this.get(id, param);
    if (!now || position === now.position || mixer.locked()) return;
    this.#record(id, now, position);
    now.position = position;
    void this.#send(id, param, () => mixerClient.setParamPosition(id, param, position));
  }

  /**
   * Se compara la posicion y no el valor: la mesa solo tiene 71 pasos en el Q y
   * 200 en las frecuencias, y al releerlas no vuelve justo lo enviado. Si aun no
   * se sabe la posicion, llega con la respuesta.
   */
  #record(id: string, now: Setting, position = now.position): void {
    const { param } = now;
    const before = now.value;
    history.record({
      key: keyOf(id, param),
      label: `${BLOCK_NAMES[param] ?? BLOCK_NAMES[param.split(".")[0]] ?? param} del ${stripTitle(id)}`,
      after: position,
      current: () => this.get(id, param)?.position,
      restore: () => void this.set(id, param, before),
      continuous: true,
      tolerance: TOLERANCE,
    });
  }

  drag(id: string, param: string, on: boolean): void {
    if (on) this.#dragging.add(keyOf(id, param));
    else this.#dragging.delete(keyOf(id, param));
  }

  #send(id: string, param: string, send: () => Promise<Setting>): Promise<void> {
    const key = keyOf(id, param);
    this.#changed.set(key, ++this.#turn);
    return this.#sender.send(key, async () => {
      try {
        const sent = await send();
        this.#confirmed.set(key, sent);
        history.settle(key, sent.position);
        // Hay algo mas nuevo esperando: la pantalla ya va por ahi.
        if (this.#sender.waiting(key) && !this.#dragging.has(key)) return;
        // Mientras se arrastra, el mando sigue al dedo y no a la respuesta.
        const position = this.#dragging.has(key) ? this.#values[key]?.position : undefined;
        this.#values[key] = { ...sent, position: position ?? sent.position };
      } catch (e) {
        const before = this.#confirmed.get(key);
        if (before) this.#values[key] = { ...before };
        history.drop(key);
        throw e;
      }
    });
  }

  #received(id: string, setting: Setting): void {
    const key = keyOf(id, setting.param);
    this.#confirmed.set(key, setting);
    // Con algo a medio enviar, lo que llega puede ser anterior a eso.
    if (this.#dragging.has(key) || this.#sender.busy(key)) return;
    this.#values[key] = { ...setting };
  }

  #apply(event: MixerEvent): void {
    // Lo que nadie ha leido todavia se ignora: se pide al verlo.
    if (event.kind !== "param" || !this.get(event.id, event.param)) return;
    const { param, value, position, min, max } = event;
    this.#changed.set(keyOf(event.id, param), ++this.#turn);
    this.#received(event.id, { param, value, position, min, max });
  }
}

export const params = new ParamsStore();
