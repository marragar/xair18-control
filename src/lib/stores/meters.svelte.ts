// Niveles de los medidores (specs 030 y 034). Solo se piden los bloques que
// alguien esta ensenando: quien los pinta llama a `watch` al montarse.

import { mixerClient, type UnlistenFn } from "../mixer-client";
import type { MeterBlock, Meters, MixerInfo } from "../types";
import { mixer } from "./mixer.svelte";
import { settings } from "./settings.svelte";

/** Sin lecturas durante este tiempo, los niveles se dan por perdidos. */
const LOST_MS = 1500;
const PEAK_HOLD_MS = 2000;
/** Nivel desde el que se avisa de saturacion, y cuanto dura el aviso. */
const CLIP_DB = -0.5;
const CLIP_HOLD_MS = 5000;

export interface MeterReading {
  /** dB, uno por barra. */
  levels: number[];
  /** Lo mas alto de cada barra; null si no se quieren picos. */
  peaks: number[] | null;
  clipped: boolean;
}

/** Que puede estar bajando el nivel de una tira. */
export type Reducer = "gate" | "comp";

/** Lo que se recuerda de un punto entre lecturas. */
interface Held {
  peaks: { db: number; at: number }[];
  /** Ultima vez que saturo. */
  clip: number;
}

class MetersStore {
  /** Ultima lectura de cada bloque. Se sustituye entera, unas 20 veces por segundo. */
  #blocks = $state.raw<Partial<Record<MeterBlock, Record<string, MeterReading>>>>({});
  /** Por punto: los identificadores no se repiten entre bloques. */
  #held = new Map<string, Held>();
  #session: MixerInfo | null = null;
  #lost: Partial<Record<MeterBlock, ReturnType<typeof setTimeout>>> = {};
  /** Cuantos componentes ensenan cada bloque. */
  #watchers = new Map<MeterBlock, number>();
  #listening: Promise<UnlistenFn> | null = null;
  #queued = false;

  /** Lectura de un punto; null si no llegan niveles. */
  reading(block: MeterBlock, id: string): MeterReading | null {
    return this.#blocks[block]?.[id] ?? null;
  }

  /** dB que baja el gate o el compresor de una tira; null si no se sabe. */
  reduction(by: Reducer, id: string): number | null {
    const db = this.reading("dynamics", `${by}:${id}`)?.levels[0];
    // Sin confirmar si la mesa lo manda en negativo.
    return db === undefined ? null : Math.abs(db);
  }

  clearPeaks(): void {
    this.#held.clear();
  }

  /** Pide un bloque hasta que se llame a la funcion devuelta. */
  watch(block: MeterBlock): () => void {
    this.#listening ??= mixerClient.onMeters((m) => this.#receive(m));
    this.#count(block, 1);
    return () => this.#count(block, -1);
  }

  #count(block: MeterBlock, by: number): void {
    const count = (this.#watchers.get(block) ?? 0) + by;
    if (count > 0) this.#watchers.set(block, count);
    else this.#watchers.delete(block);
    // Al cambiar de pantalla unos sueltan y otros piden: se manda una sola vez.
    if (this.#queued) return;
    this.#queued = true;
    queueMicrotask(() => {
      this.#queued = false;
      void this.#send();
    });
  }

  async #send(): Promise<void> {
    if (!mixer.connected) return;
    // Sin medidores se puede seguir mezclando: un fallo aqui no se ensena.
    await mixerClient.watchMeters([...this.#watchers.keys()]).catch(() => {});
  }

  #receive({ block, levels }: Meters): void {
    if (this.#session !== mixer.connected) {
      this.#session = mixer.connected;
      this.clearPeaks();
    }
    const now = performance.now();
    const readings: Record<string, MeterReading> = {};
    for (const id in levels) readings[id] = this.#hold(id, levels[id], now);
    this.#blocks = { ...this.#blocks, [block]: readings };
    clearTimeout(this.#lost[block]);
    this.#lost[block] = setTimeout(() => {
      this.#blocks = { ...this.#blocks, [block]: undefined };
    }, LOST_MS);
  }

  #hold(id: string, levels: number[], now: number): MeterReading {
    const mode = settings.values.peakHold;
    let held = this.#held.get(id);
    if (!held) {
      held = { peaks: levels.map((db) => ({ db, at: now })), clip: -Infinity };
      this.#held.set(id, held);
    }
    levels.forEach((db, i) => {
      const peak = held.peaks[i];
      const expired = mode !== "siempre" && now - peak.at >= PEAK_HOLD_MS;
      if (db >= peak.db || expired) held.peaks[i] = { db, at: now };
      if (db >= CLIP_DB) held.clip = now;
    });
    return {
      levels,
      peaks: mode === "no" ? null : held.peaks.map((p) => p.db),
      clipped: held.clip > -Infinity && (mode === "siempre" || now - held.clip < CLIP_HOLD_MS),
    };
  }
}

export const meters = new MetersStore();
