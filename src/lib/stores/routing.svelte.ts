// Specs 055 a 057: que sale por cada salida. Se lee al ir a verlo.

import { errorMessage, mixerClient, type UnlistenFn } from "../mixer-client";
import { outputName } from "../routes";
import type { MixerInfo, OutputKind } from "../types";
import { history } from "./history.svelte";
import { mixer } from "./mixer.svelte";
import { params } from "./params.svelte";

class RoutingStore {
  /** Senal de cada salida ya leida, por `tipo:numero`. */
  #sources = $state<Record<string, number>>({});
  #reading: Promise<void> = Promise.resolve();
  #listening: Promise<UnlistenFn> | null = null;
  #session: MixerInfo | null = null;
  /** Sube cada vez que se olvida lo leido. */
  #epoch = 0;

  constructor() {
    params.onReset(() => this.#reset());
  }

  get(kind: OutputKind, number: number): number | undefined {
    return this.#sources[`${kind}:${number}`];
  }

  /** Lee las salidas de un tipo. Devuelve como desistir si ya no se van a ver. */
  load(kind: OutputKind): () => void {
    let wanted = true;
    this.#reading = this.#reading.then(() => (wanted ? this.#read(kind) : undefined));
    return () => (wanted = false);
  }

  async set(kind: OutputKind, number: number, source: number): Promise<void> {
    const before = this.get(kind, number);
    if (before === undefined || before === source || mixer.locked()) return;
    const key = `${kind}:${number}`;
    history.record({
      key: `route:${key}`,
      label: `la salida ${outputName(kind, number)}`,
      after: source,
      current: () => this.get(kind, number),
      restore: () => void this.set(kind, number, before),
    });
    this.#sources[key] = source;
    try {
      await mixerClient.setRoute(kind, number, source);
    } catch (e) {
      this.#sources[key] = before;
      history.drop(`route:${key}`);
      mixer.error = errorMessage(e);
    }
  }

  async #read(kind: OutputKind): Promise<void> {
    this.#listening ??= mixerClient.onMixerEvent((e) => {
      if (e.kind === "route") this.#sources[`${e.output}:${e.number}`] = e.source;
    });
    if (this.#session !== mixer.connected) {
      this.#session = mixer.connected;
      this.#reset();
    }
    const epoch = this.#epoch;
    try {
      const routes = await mixerClient.getRoutes(kind);
      // Si entretanto se ha cambiado de mesa o de escena, lo leido ya no vale.
      if (mixer.connected !== this.#session || epoch !== this.#epoch) return;
      for (const { number, source } of routes) this.#sources[`${kind}:${number}`] = source;
    } catch (e) {
      mixer.error = errorMessage(e);
    }
  }

  #reset(): void {
    this.#epoch++;
    this.#sources = {};
  }
}

export const routing = new RoutingStore();
