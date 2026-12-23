// Niveles de los medidores (spec 030). Solo se piden los bloques que alguien
// esta ensenando: quien los pinta llama a `watch` al montarse.

import { mixerClient, type UnlistenFn } from "../mixer-client";
import type { MeterBlock, Meters } from "../types";
import { mixer } from "./mixer.svelte";

/** Sin lecturas durante este tiempo, los niveles se dan por perdidos (RF-5). */
const LOST_MS = 1500;

class MetersStore {
  /** Ultima lectura de cada bloque. Se sustituye entera, unas 20 veces por segundo. */
  #blocks = $state.raw<Partial<Record<MeterBlock, Meters["levels"]>>>({});
  #lost: Partial<Record<MeterBlock, ReturnType<typeof setTimeout>>> = {};
  /** Cuantos componentes ensenan cada bloque. */
  #watchers = new Map<MeterBlock, number>();
  #listening: Promise<UnlistenFn> | null = null;
  #queued = false;

  /** dB de un punto (uno o dos valores); null si no llegan. */
  levels(block: MeterBlock, id: string): number[] | null {
    return this.#blocks[block]?.[id] ?? null;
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
    this.#blocks = { ...this.#blocks, [block]: levels };
    clearTimeout(this.#lost[block]);
    this.#lost[block] = setTimeout(() => {
      this.#blocks = { ...this.#blocks, [block]: undefined };
    }, LOST_MS);
  }
}

export const meters = new MetersStore();
