// Spec 078: el pico de cada canal en la prueba de sonido y la ganancia propuesta.

import { errorMessage, mixerClient } from "../mixer-client";
import type { GainAdvice, Meters, MixerInfo } from "../types";
import { meters } from "./meters.svelte";
import { mixer } from "./mixer.svelte";

/** Tras cambiar la ganancia, lo que tardan en dejar de llegar niveles de antes. */
const SETTLE_MS = 500;
/** Subidas menores del pico no cambian nada. */
const RISE_DB = 0.5;

class GainGuideStore {
  /** Pico en dB de cada entrada, con la ganancia que tiene ahora. */
  peaks = $state.raw<Record<string, number>>({});
  advice = $state.raw<Record<string, GainAdvice>>({});
  applying = $state(false);

  /** Con que ganancia se esta midiendo cada una, y desde cuando. */
  #measured = new Map<string, { gain: number; from: number }>();
  #session: MixerInfo | null = null;
  #turn = 0;

  /** Mide hasta que se llame a la funcion devuelta. */
  start(): () => void {
    if (this.#session !== mixer.connected) {
      this.#session = mixer.connected;
      this.reset();
    }
    const unwatch = meters.watch("strips");
    const listening = mixerClient.onMeters((frame) => this.#receive(frame));
    return () => {
      unwatch();
      void listening.then((unlisten) => unlisten());
    };
  }

  /** Olvida los picos y vuelve a medir. */
  reset(): void {
    this.#turn++;
    this.peaks = {};
    this.advice = {};
    this.#measured.clear();
  }

  #receive({ block, levels }: Meters): void {
    if (block !== "strips") return;
    const now = performance.now();
    const peaks = { ...this.peaks };
    let changed = false;
    for (const { id, gain } of mixer.channels) {
      if (gain === null || !id.startsWith("ch")) continue;
      let at = this.#measured.get(id);
      if (at?.gain !== gain) {
        // El pico de antes no vale con otra ganancia.
        if (at) {
          delete peaks[id];
          changed = true;
        }
        at = { gain, from: at ? now + SETTLE_MS : now };
        this.#measured.set(id, at);
      }
      const db = levels[id]?.[0];
      if (db === undefined || now < at.from) continue;
      if (peaks[id] === undefined || db > peaks[id] + RISE_DB) {
        peaks[id] = db;
        changed = true;
      }
    }
    if (!changed) return;
    this.peaks = peaks;
    void this.#advise();
  }

  async #advise(): Promise<void> {
    const turn = ++this.#turn;
    const readings = Object.entries(this.peaks).map(([id, peak]) => ({
      id,
      peak,
      gain: this.#measured.get(id)?.gain ?? 0,
    }));
    try {
      const advice = await mixerClient.adviseGains(readings);
      if (turn === this.#turn) this.advice = Object.fromEntries(advice.map((a) => [a.id, a]));
    } catch (e) {
      mixer.error = errorMessage(e);
    }
  }

  async apply(id: string): Promise<void> {
    const advice = this.advice[id];
    const gain = mixer.strip(id)?.gain;
    if (advice?.kind !== "change" || gain === null || gain === undefined) return;
    // Ya no vale: hasta que se vuelva a medir no se puede aplicar dos veces.
    const { [id]: _, ...rest } = this.advice;
    this.advice = rest;
    mixer.setGain(id, gain + advice.delta);
    await mixer.idle(`gain:${id}`);
  }

  /** De una en una: la mesa no contesta bien a las rafagas. */
  async applyAll(ids: string[]): Promise<void> {
    if (this.applying || mixer.locked()) return;
    this.applying = true;
    try {
      for (const id of ids) await this.apply(id);
    } finally {
      this.applying = false;
    }
  }
}

export const gainGuide = new GainGuideStore();
