// Parametros de procesado de las tiras (spec 022). Se leen al ir a verlos.

import { LatestSender } from "../latest";
import { errorMessage, mixerClient, type UnlistenFn } from "../mixer-client";
import type { MixerEvent, MixerInfo, ParamBlock, Setting } from "../types";
import { mixer } from "./mixer.svelte";

function keyOf(id: string, param: string): string {
  return `${id}:${param}`;
}

class ParamsStore {
  /** Lo ya leido, por `tira:parametro`. */
  #values = $state<Record<string, Setting>>({});
  /** Lo ultimo que se sabe que tiene la mesa, para volver atras si falla. */
  #confirmed = new Map<string, Setting>();
  #dragging = new Set<string>();
  #session: MixerInfo | null = null;
  #listening: Promise<UnlistenFn> | null = null;
  #sender = new LatestSender((e) => (mixer.error = errorMessage(e)));

  get(id: string, param: string): Setting | undefined {
    return this.#values[keyOf(id, param)];
  }

  async load(id: string, block: ParamBlock): Promise<void> {
    this.#listening ??= mixerClient.onMixerEvent((e) => this.#apply(e));
    if (this.#session !== mixer.connected) {
      this.#session = mixer.connected;
      this.#values = {};
      this.#confirmed.clear();
    }
    const session = this.#session;
    try {
      const settings = await mixerClient.getParams(id, block);
      // Si entretanto se ha cambiado de mesa, lo leido ya no vale.
      if (mixer.connected !== session) return;
      for (const setting of settings) this.#received(id, setting);
    } catch (e) {
      mixer.error = errorMessage(e);
    }
  }

  /** Valor en su unidad; fuera de rango se queda en el extremo. */
  set(id: string, param: string, value: number): void {
    const now = this.get(id, param);
    if (!now || Number.isNaN(value)) return;
    const next = Math.min(now.max, Math.max(now.min, value));
    now.value = next;
    this.#send(id, param, () => mixerClient.setParam(id, param, next));
  }

  /** Al arrastrar: posicion 0..1. */
  setPosition(id: string, param: string, position: number): void {
    const now = this.get(id, param);
    if (!now) return;
    now.position = position;
    this.#send(id, param, () => mixerClient.setParamPosition(id, param, position));
  }

  drag(id: string, param: string, on: boolean): void {
    if (on) this.#dragging.add(keyOf(id, param));
    else this.#dragging.delete(keyOf(id, param));
  }

  #send(id: string, param: string, send: () => Promise<Setting>): void {
    const key = keyOf(id, param);
    void this.#sender.send(key, async () => {
      try {
        const sent = await send();
        this.#confirmed.set(key, sent);
        // Mientras se arrastra, el mando sigue al dedo y no a la respuesta.
        const position = this.#dragging.has(key) ? this.#values[key]?.position : undefined;
        this.#values[key] = { ...sent, position: position ?? sent.position };
      } catch (e) {
        const before = this.#confirmed.get(key);
        if (before) this.#values[key] = { ...before };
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
    this.#received(event.id, { param, value, position, min, max });
  }
}

export const params = new ParamsStore();
