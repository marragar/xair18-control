// Que ha cambiado en la mesa desde la escena (spec 085).

import { errorMessage, mixerClient } from "../mixer-client";
import { stripTitle } from "../strips";
import type { Difference, Scene } from "../types";
import { mixer } from "./mixer.svelte";
import { scenes } from "./scenes.svelte";
import { settings } from "./settings.svelte";

interface Reference {
  /** null = el momento que se ha marcado a mano. */
  scene: Scene | null;
  at: Date;
  ready: boolean;
}

/** Con este nombre llegan las salidas, que no son de ninguna tira. */
export const OUTPUTS = "routing";

export interface StripDifferences {
  id: string;
  items: Difference[];
}

class DifferencesStore {
  reference = $state.raw<Reference | null>(null);
  /** Lo encontrado al comparar; null si aun no se ha comparado. */
  strips = $state.raw<StripDifferences[] | null>(null);
  comparing = $state(false);
  result = $state("");
  problem = $state("");
  /** Solo vale la ultima lectura pedida. */
  #turn = 0;

  constructor() {
    scenes.onEnter = () => this.#forget();
    scenes.onSettled = (scene) => {
      // El movil de un musico no puede devolver nada: no hace falta leer.
      if (settings.values.lockedBus > 0) this.#forget();
      else void this.remember(scene);
    };
  }

  #forget(): void {
    this.#turn++;
    this.reference = null;
    this.strips = null;
    this.result = "";
    this.problem = "";
  }

  /** El estado de ahora pasa a ser con el que se compara. */
  async remember(scene: Scene | null): Promise<void> {
    this.#forget();
    const turn = this.#turn;
    const reference = { scene, at: new Date(), ready: false };
    this.reference = reference;
    try {
      const missing = await mixerClient.rememberDesk();
      if (turn !== this.#turn) return;
      this.reference = { ...reference, ready: true };
      if (missing) {
        this.result = `La mesa no ha contestado a ${missing === 1 ? "1 valor" : `${missing} valores`}: no se comparan.`;
      }
    } catch (e) {
      if (turn !== this.#turn) return;
      this.reference = null;
      this.problem = `No se ha podido leer la mesa: ${errorMessage(e)}`;
    }
  }

  async compare(): Promise<void> {
    if (!this.reference?.ready || this.comparing) return;
    const turn = this.#turn;
    this.comparing = true;
    this.result = "";
    this.problem = "";
    try {
      const found = await mixerClient.getDifferences();
      if (turn === this.#turn) this.strips = byStrip(found);
    } catch (e) {
      if (turn === this.#turn) this.problem = errorMessage(e);
    } finally {
      this.comparing = false;
    }
  }

  /** Devuelve esas tiras a como estaban y vuelve a leer la mesa. */
  async restore(ids: string[]): Promise<void> {
    const turn = this.#turn;
    this.result = "";
    this.problem = "";
    await scenes.work("restore", async () => {
      try {
        const { failed } = await mixerClient.restoreStrips(ids);
        if (turn === this.#turn) this.#restored(ids, failed);
      } catch (e) {
        this.problem = errorMessage(e);
      }
      if (mixer.connected) await scenes.reread();
    });
  }

  #restored(ids: string[], failed: number): void {
    const only = ids.length === 1 ? ids[0] : "";
    if (failed) {
      this.problem = `No todo ha llegado a la mesa (${failed === 1 ? "falta 1 valor" : `faltan ${failed} valores`}). Vuelve a comparar.`;
      return;
    }
    this.strips = this.strips?.filter(({ id }) => !ids.includes(id)) ?? null;
    this.result =
      only === OUTPUTS
        ? "Las salidas vuelven a estar como antes."
        : `${only ? `El ${stripTitle(only)}` : "Todo"} vuelve a estar como antes.`;
  }
}

/** En el orden de la mesa, y las salidas al final. */
function byStrip(found: Difference[]): StripDifferences[] {
  const groups = new Map<string, Difference[]>();
  for (const item of found) groups.set(item.id, [...(groups.get(item.id) ?? []), item]);
  const position = (id: string) =>
    id === OUTPUTS ? mixer.channels.length : mixer.channels.findIndex((strip) => strip.id === id);
  return [...groups]
    .map(([id, items]) => {
      // Con otro efecto cargado, sus parametros no se comparan uno a uno.
      const replaced = items.some((item) => item.control === "effect");
      return { id, items: replaced ? items.filter((i) => i.control !== "fxparam") : items };
    })
    .sort((a, b) => position(a.id) - position(b.id));
}

export const differences = new DifferencesStore();
