// Spec 079: medir dos canales, uno detras de otro, y ver donde chocan.

import { clashBand, hasSignal } from "../clashes";
import { errorMessage, mixerClient } from "../mixer-client";
import type { MixerInfo } from "../types";
import { meters } from "./meters.svelte";
import { mixer } from "./mixer.svelte";

/** Lo que se espera a que lleguen niveles del canal nuevo. */
const SETTLE_MS = 1500;
const MEASURE_MS = 5000;
const SAMPLE_MS = 100;

class Cancelled extends Error {}

export interface Clash {
  a: string;
  b: string;
  /** dB por banda de cada uno. */
  levels: [number[], number[]];
  /** Banda donde mas chocan; null si apenas se pisan. */
  band: number | null;
}

class ClashStore {
  a = $state("ch1");
  b = $state("ch2");
  /** El canal que se esta midiendo; "" si ninguno. */
  listening = $state("");
  result = $state.raw<Clash | null>(null);
  message = $state("");

  #session: MixerInfo | null = null;
  #run = 0;

  get measuring(): boolean {
    return this.listening !== "";
  }

  /** Lo medido en otra mesa no vale. */
  sync(): void {
    if (this.#session === mixer.connected) return;
    this.#session = mixer.connected;
    this.result = null;
    this.message = "";
  }

  cancel(): void {
    this.#run++;
  }

  async start(): Promise<void> {
    const { a, b } = this;
    if (this.measuring || a === b) return;
    const run = ++this.#run;
    const session = mixer.connected;
    const wait = async (ms: number) => {
      for (let left = ms; left > 0; left -= SAMPLE_MS) {
        await new Promise((done) => setTimeout(done, SAMPLE_MS));
        if (run !== this.#run || mixer.connected !== session) throw new Cancelled();
      }
    };
    this.result = null;
    this.message = "";
    this.listening = a;
    const unwatch = meters.watch("rta");
    try {
      const first = await this.#measure(a, wait);
      this.listening = b;
      const second = await this.#measure(b, wait);
      this.result = { a, b, levels: [first, second], band: clashBand(first, second) };
    } catch (e) {
      this.message = e instanceof Cancelled ? "Medición cancelada." : errorMessage(e);
    } finally {
      unwatch();
      this.listening = "";
    }
  }

  /** Media en potencia de lo que da el analizador de `id`. */
  async #measure(id: string, wait: (ms: number) => Promise<void>): Promise<number[]> {
    await mixerClient.setAnalyzer(id);
    await wait(SETTLE_MS);
    const sum: number[] = [];
    let count = 0;
    for (let left = MEASURE_MS; left > 0; left -= SAMPLE_MS) {
      await wait(SAMPLE_MS);
      const levels = meters.reading("rta", "rta")?.levels;
      if (!levels) continue;
      levels.forEach((db, i) => (sum[i] = (sum[i] ?? 0) + 10 ** (db / 10)));
      count++;
    }
    if (!count) throw new Error("No llegan los niveles de la mesa.");
    const average = sum.map((power) => 10 * Math.log10(power / count));
    if (!hasSignal(average)) {
      const number = id.replace(/\D/g, "");
      throw new Error(`No llega señal del canal ${number}. Que toque mientras se mide.`);
    }
    return average;
  }
}

export const clashes = new ClashStore();
