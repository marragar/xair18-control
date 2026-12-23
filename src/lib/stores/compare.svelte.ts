// Comparar como estaba el procesado de una tira antes y ahora (spec 074).

import { stripTitle } from "../strips";
import { params } from "./params.svelte";

export type Side = "before" | "now";

interface Comparison {
  /** Lo que suena. */
  side: Side;
  /** Los valores del otro lado. */
  other: Record<string, number>;
}

class CompareStore {
  #strips = $state<Record<string, Comparison>>({});
  busy = $state(false);

  constructor() {
    params.onFirstRead = (id, settings) => {
      const comparison = (this.#strips[id] ??= { side: "now", other: {} });
      for (const { param, value } of settings) comparison.other[param] ??= value;
    };
    params.onReset = () => (this.#strips = {});
  }

  side(id: string): Side {
    return this.#strips[id]?.side ?? "now";
  }

  /** Si los dos lados suenan distinto. */
  differs(id: string): boolean {
    const comparison = this.#strips[id];
    return !!comparison && params.differences(id, comparison.other).length > 0;
  }

  /** Cambia lo que suena; lo de ahora mismo queda guardado en su lado. */
  async listen(id: string, side: Side): Promise<void> {
    const comparison = this.#strips[id];
    if (!comparison || comparison.side === side || this.busy) return;
    const target = comparison.other;
    const back: Comparison = { side: comparison.side, other: target };
    this.#strips[id] = { side, other: this.#values(id) };
    this.busy = true;
    try {
      await params.apply(id, target, `comparar antes y ahora en el ${stripTitle(id)}`, {
        key: `compare:${id}`,
        label: "",
        after: side,
        current: () => this.side(id),
        restore: () => (this.#strips[id] = back),
      });
    } finally {
      this.busy = false;
    }
  }

  /** Lo que suena pasa a ser el "antes". */
  mark(id: string): void {
    this.#strips[id] = { side: "now", other: this.#values(id) };
  }

  #values(id: string): Record<string, number> {
    return Object.fromEntries(params.of(id).map((s) => [s.param, s.value]));
  }
}

export const compare = new CompareStore();
