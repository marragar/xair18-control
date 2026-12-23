// El simbolo de cada tira (spec 103): el elegido en este dispositivo o, si no, el
// que sugiere su nombre, que es de la mesa y lo ven todos.

import { guessSymbol, SYMBOLS, type SymbolId } from "../symbols";
import type { ChannelState } from "../types";
import { mixer } from "./mixer.svelte";
import { settings } from "./settings.svelte";

/** `auto`: segun el nombre. */
export type SymbolChoice = SymbolId | "auto" | "none";

function keyOf(id: string): string {
  return `${mixer.connected?.name ?? ""}/${id}`;
}

export function symbolChoice(id: string): SymbolChoice {
  const saved = settings.values.symbols[keyOf(id)];
  if (saved === "none") return "none";
  // Puede ser un simbolo de una version posterior.
  return saved in SYMBOLS ? (saved as SymbolId) : "auto";
}

export function symbolOf(strip: ChannelState): SymbolId | null {
  const choice = symbolChoice(strip.id);
  if (choice === "auto") return guessSymbol(strip.name);
  return choice === "none" ? null : choice;
}

export function chooseSymbol(id: string, choice: SymbolChoice): void {
  const { [keyOf(id)]: _, ...others } = settings.values.symbols;
  settings.set("symbols", choice === "auto" ? others : { ...others, [keyOf(id)]: choice });
}
